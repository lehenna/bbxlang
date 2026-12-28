// bbxlang for VS Code: diagnostics, formatting, "fix all", tag completion and
// customizable colors. Everything comes from the bbxlang package (the same
// engine as the CLI and the website), so the editor never disagrees with it.

"use strict";

const vscode = require("vscode");

/** @type {import("../../packages/bbxlang/dist/index.js")} */
let bbx;

const KINDS = [
  "punctuation",
  "tag",
  "keyword",
  "attribute",
  "string",
  "delimiter",
  "variable",
  "number",
  "constant",
  "operator",
  "comment",
  "escape",
];

// The bbxlang palette: lime on dark, deep green on light.
const PALETTE = {
  dark: {
    punctuation: "#6b7a6f",
    tag: "#c6ff3d",
    keyword: "#f0abfc",
    attribute: "#7dd3fc",
    string: "#fde68a",
    delimiter: "#a3e635",
    variable: "#e7efe9",
    number: "#fdba74",
    constant: "#fdba74",
    operator: "#a3e635",
    comment: "#56635a",
    escape: "#5eead4",
  },
  light: {
    punctuation: "#7b8a7f",
    tag: "#3f6212",
    keyword: "#a21caf",
    attribute: "#0369a1",
    string: "#a16207",
    delimiter: "#4d7c0f",
    variable: "#1c2a20",
    number: "#c2410c",
    constant: "#c2410c",
    operator: "#4d7c0f",
    comment: "#94a39a",
    escape: "#0f766e",
  },
};

const SEVERITY = {
  error: vscode.DiagnosticSeverity.Error,
  warning: vscode.DiagnosticSeverity.Warning,
  info: vscode.DiagnosticSeverity.Information,
  hint: vscode.DiagnosticSeverity.Hint,
};

const isBbx = (document) => document.languageId === "bbx";
const config = () => vscode.workspace.getConfiguration("bbxlang");

const readText = async (uri) => Buffer.from(await vscode.workspace.fs.readFile(uri)).toString("utf8");

/**
 * Component libraries named by `components` in `bbxlang.config.json` (files
 * or directories of `.bbx` files), keyed by their path in the workspace,
 * without the document itself. Open documents are read as they are edited.
 */
async function libraries(folder, paths, document) {
  const found = {};
  const own = document.uri.toString();
  const visit = async (uri) => {
    const stat = await vscode.workspace.fs.stat(uri);
    if (stat.type & vscode.FileType.Directory) {
      for (const [name] of await vscode.workspace.fs.readDirectory(uri)) {
        if (name !== "node_modules" && !name.startsWith(".")) await visit(vscode.Uri.joinPath(uri, name));
      }
    } else if (uri.path.endsWith(".bbx") && uri.toString() !== own) {
      const open = vscode.workspace.textDocuments.find((d) => d.uri.toString() === uri.toString());
      found[vscode.workspace.asRelativePath(uri, false)] = open ? open.getText() : await readText(uri);
    }
  };
  for (const path of [paths].flat()) {
    try {
      await visit(vscode.Uri.joinPath(folder.uri, path));
    } catch {
      // A missing library: nothing to add.
    }
  }
  return found;
}

/** Lint options: `bbxlang.config.json` at the workspace root, like the CLI. */
async function lintOptions(document) {
  const folder = vscode.workspace.getWorkspaceFolder(document.uri);
  if (!folder) return {};
  try {
    const raw = JSON.parse(await readText(vscode.Uri.joinPath(folder.uri, "bbxlang.config.json")));
    if (typeof raw.data === "string") {
      raw.data = JSON.parse(await readText(vscode.Uri.joinPath(folder.uri, raw.data)));
    }
    raw.components = raw.components ? await libraries(folder, raw.components, document) : undefined;
    return raw;
  } catch {
    return {};
  }
}

/**
 * The user components a document can use, read from its own top-level
 * `[component]` definitions and the libraries: `{ name, doc, host, props }`.
 */
function userComponents(text, libs) {
  const literal = (attr) => (attr && attr.value.kind === "text" ? attr.value.value.trim() : undefined);
  const attr = (element, name) => element.attrs.findLast((a) => a.name === name);
  const flag = (a) => a !== undefined && (a.value.kind === "flag" || literal(a) === "" || literal(a) === "true");
  const list = [];
  for (const source of [text, ...Object.values(libs ?? {})]) {
    for (const node of bbx.parse(source).ast.children) {
      if (node.type !== "element" || node.name !== "component") continue;
      const name = literal(attr(node, "name") ?? node.default);
      if (!name || list.some((c) => c.name === name)) continue;
      const props = node.children
        .filter((child) => child.type === "element" && child.name === "prop")
        .map((prop) => ({
          name: literal(attr(prop, "name") ?? prop.default),
          type: literal(attr(prop, "type")) ?? "text",
          required: flag(attr(prop, "required")),
          doc: literal(attr(prop, "doc")),
        }))
        .filter((prop) => prop.name);
      list.push({ name, doc: literal(attr(node, "doc")), host: flag(attr(node, "host")), props });
    }
  }
  return list;
}

/** The styles a document can use: its own and those of the libraries, by name. */
function styleNames(text, libs) {
  const found = new Map();
  for (const [file, source] of [[undefined, text], ...Object.entries(libs ?? {})]) {
    for (const [, css] of source.matchAll(/\[style\]([^]*?)(?:\[\/style\]|$)/gi)) {
      // Without comments and declarations, what is before a `{` or a `,` is a name.
      const rules = css.replace(/\/\*[^]*?(\*\/|$)/g, "").replace(/\{[^{}]*\}/g, "{}");
      for (const [, name] of rules.matchAll(/([a-z][\w-]*)(?::[a-z]+)?\s*[,{]/g)) {
        if (!found.has(name)) found.set(name, file);
      }
    }
  }
  return found;
}

function toRange(d) {
  return new vscode.Range(d.range.start.line - 1, d.range.start.column - 1, d.range.end.line - 1, d.range.end.column - 1);
}

// ── Diagnostics ────────────────────────────────────────────────────────

function diagnostics(context) {
  const collection = vscode.languages.createDiagnosticCollection("bbxlang");
  const timers = new Map();

  const run = async (document) => {
    if (!isBbx(document)) return;
    if (!config().get("lint.enable", true)) {
      collection.delete(document.uri);
      return;
    }
    const found = bbx.lint(document.getText(), await lintOptions(document));
    collection.set(
      document.uri,
      // A library's own problems show in that library, not here.
      found.filter((d) => d.file === undefined).map((d) => {
        const item = new vscode.Diagnostic(toRange(d), d.hint ? `${d.message}\n${d.hint}` : d.message, SEVERITY[d.severity]);
        item.source = "bbxlang";
        item.code = d.code;
        return item;
      }),
    );
  };
  const schedule = (document) => {
    clearTimeout(timers.get(document.uri.toString()));
    timers.set(document.uri.toString(), setTimeout(() => run(document), 150));
  };

  context.subscriptions.push(
    collection,
    vscode.workspace.onDidOpenTextDocument(run),
    vscode.workspace.onDidChangeTextDocument((event) => schedule(event.document)),
    vscode.workspace.onDidCloseTextDocument((document) => collection.delete(document.uri)),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration("bbxlang")) vscode.workspace.textDocuments.forEach(run);
    }),
  );
  vscode.workspace.textDocuments.forEach(run);
}

// ── Formatting and fixes ───────────────────────────────────────────────

const FIX_ALL = vscode.CodeActionKind.SourceFixAll.append("bbxlang");
const wholeDocument =(document) => new vscode.Range(document.positionAt(0), document.positionAt(document.getText().length));

function formatting(context) {
  context.subscriptions.push(
    vscode.languages.registerDocumentFormattingEditProvider("bbx", {
      provideDocumentFormattingEdits(document) {
        try {
          const output = bbx.format(document.getText());
          return output === document.getText() ? [] : [vscode.TextEdit.replace(wholeDocument(document), output)];
        } catch {
          // Syntax errors: the diagnostics already say why.
          return [];
        }
      },
    }),
    vscode.languages.registerCodeActionsProvider(
      "bbx",
      {
        async provideCodeActions(document, _range, context) {
          // Asked for explicitly (fix all on save, Source Action menu), or from
          // the light bulb when there is a bbxlang problem under the cursor.
          if (context.only ? !context.only.contains(FIX_ALL) : !context.diagnostics.some((d) => d.source === "bbxlang")) return [];
          const output = bbx.fix(document.getText(), await lintOptions(document));
          if (output === document.getText()) return [];
          const action = new vscode.CodeAction("Fix all bbxlang problems", FIX_ALL);
          action.edit = new vscode.WorkspaceEdit();
          action.edit.replace(document.uri, wholeDocument(document), output);
          return [action];
        },
      },
      { providedCodeActionKinds: [FIX_ALL] },
    ),
  );
}

// ── Completion ─────────────────────────────────────────────────────────

function completion(context) {
  const tags = bbx.components.map((component) => {
    const item = new vscode.CompletionItem(component.name, vscode.CompletionItemKind.Property);
    item.detail = component.group;
    const attrs = component.attrs.map((a) => `\`${a.name}\`${a.required ? " (required)" : ""}: ${a.doc}`).join("\n\n");
    item.documentation = new vscode.MarkdownString(`${component.doc}${attrs ? `\n\n${attrs}` : ""}`);
    return item;
  });
  const closing = (name) => {
    const item = new vscode.CompletionItem(`/${name}`, vscode.CompletionItemKind.Property);
    item.insertText = `/${name}]`;
    item.sortText = "0";
    return item;
  };

  // In `[style]`: properties, and the words of each.
  context.subscriptions.push(
    vscode.languages.registerCompletionItemProvider(
      "bbx",
      {
        provideCompletionItems(document, position) {
          const text = document.getText(new vscode.Range(new vscode.Position(0, 0), position));
          const style = text.toLowerCase().lastIndexOf("[style]");
          if (style < 0 || text.toLowerCase().includes("[/style]", style)) return undefined;
          const css = text.slice(style + 7).replace(/\/\*[^]*?(\*\/|$)/g, "");
          const line = css.slice(Math.max(css.lastIndexOf("{"), css.lastIndexOf("}"), css.lastIndexOf(";")) + 1);
          // Out of `{ … }`, or in the one of `@media`, there are names.
          if (!/(^|[{},])\s*[a-z][\w-]*(:[a-z]+)?\s*\{[^{}]*$/.test(css)) return undefined;
          const colon = line.indexOf(":");
          if (colon < 0) {
            return bbx.styleProperties.map((property) => {
              const item = new vscode.CompletionItem(property.name, vscode.CompletionItemKind.Property);
              item.documentation = property.hint;
              item.insertText = new vscode.SnippetString(`${property.name}: $0;`);
              return item;
            });
          }
          const property = bbx.styleProperties.find(({ name }) => name === line.slice(0, colon).trim());
          return property?.values?.map((value) => new vscode.CompletionItem(value, vscode.CompletionItemKind.Value));
        },
      },
      " ",
      ":",
    ),
  );

  // In `style=`: the names of the styles.
  context.subscriptions.push(
    vscode.languages.registerCompletionItemProvider(
      "bbx",
      {
        async provideCompletionItems(document, position) {
          const before = document.lineAt(position).text.slice(0, position.character);
          const written = before.match(/\sstyle=(?:"(?:[^"]*\s)?)?([\w-]*)$/);
          if (!written) return undefined;
          const { components: libs } = await lintOptions(document);
          const range = new vscode.Range(position.translate(0, -written[1].length), position);
          return [...styleNames(document.getText(), libs)].map(([name, file]) => {
            const item = new vscode.CompletionItem(name, vscode.CompletionItemKind.Class);
            item.detail = file ?? "in this document";
            item.range = range;
            return item;
          });
        },
      },
      "=",
      '"',
      " ",
    ),
  );

  context.subscriptions.push(
    vscode.languages.registerCompletionItemProvider(
      "bbx",
      {
        async provideCompletionItems(document, position) {
          const before = document.lineAt(position).text.slice(0, position.character);
          if (!/\[\/?[\w.:-]*$/.test(before)) return undefined;
          // Suggest closing the innermost open tag first.
          const text = document.getText(new vscode.Range(new vscode.Position(0, 0), position));
          const stack = [];
          for (const match of text.matchAll(/\[(\/?)([A-Za-z][\w.:-]*)(?=[\s=\]/])[^\]]*?(\/?)\]/g)) {
            const [, close, name, selfClosing] = match;
            if (selfClosing) continue;
            if (close) {
              const at = stack.lastIndexOf(name.toLowerCase());
              if (at >= 0) stack.length = at;
            } else {
              stack.push(name.toLowerCase());
            }
          }
          const open = stack.length ? [closing(stack[stack.length - 1])] : [];
          if (before.endsWith("[/")) return open;
          const { components: libs } = await lintOptions(document);
          const own = userComponents(document.getText(), libs).map((component) => {
            const item = new vscode.CompletionItem(component.name, vscode.CompletionItemKind.Class);
            item.detail = component.host ? "your component, drawn by the platform" : "your component";
            const props = component.props
              .map((p) => `\`${p.name}\` (${p.type}${p.required ? ", required" : ""})${p.doc ? `: ${p.doc}` : ""}`)
              .join("\n\n");
            item.documentation = new vscode.MarkdownString(`${component.doc ?? ""}${props ? `\n\n${props}` : ""}`);
            return item;
          });
          return [...open, ...own, ...tags];
        },
      },
      "[",
      "/",
    ),
  );
}

// ── Colors ─────────────────────────────────────────────────────────────
// With `bbxlang.palette: "theme"` the TextMate grammar and your color theme
// decide. "bbxlang" uses the palette above. `bbxlang.colors` overrides any kind
// in either mode. Colors come from the same tokenizer the website uses.

function colors(context) {
  let types = new Map();

  const dispose = () => {
    for (const type of types.values()) type.dispose();
    types = new Map();
  };

  const rebuild = () => {
    dispose();
    const settings = config();
    const custom = settings.get("colors", {});
    const mode = settings.get("palette", "theme");
    const kind = vscode.window.activeColorTheme.kind;
    const light = kind === vscode.ColorThemeKind.Light || kind === vscode.ColorThemeKind.HighContrastLight;
    const base = mode === "bbxlang" ? PALETTE[light ? "light" : "dark"] : {};
    for (const name of KINDS) {
      const color = custom[name] ?? base[name];
      if (!color) continue;
      types.set(
        name,
        vscode.window.createTextEditorDecorationType({
          color,
          fontStyle: name === "comment" ? "italic" : undefined,
          fontWeight: name === "keyword" ? "600" : undefined,
        }),
      );
    }
    vscode.window.visibleTextEditors.forEach(paint);
  };

  const paint = (editor) => {
    if (!editor || !isBbx(editor.document) || types.size === 0) return;
    const document = editor.document;
    const ranges = new Map([...types.keys()].map((name) => [name, []]));
    for (const token of bbx.tokens(document.getText())) {
      ranges.get(token.kind)?.push(new vscode.Range(document.positionAt(token.start), document.positionAt(token.end)));
    }
    for (const [name, type] of types) editor.setDecorations(type, ranges.get(name));
  };

  let timer;
  context.subscriptions.push(
    { dispose },
    vscode.window.onDidChangeVisibleTextEditors((editors) => editors.forEach(paint)),
    vscode.window.onDidChangeActiveColorTheme(rebuild),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration("bbxlang.colors") || event.affectsConfiguration("bbxlang.palette")) rebuild();
    }),
    vscode.workspace.onDidChangeTextDocument((event) => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        vscode.window.visibleTextEditors.filter((editor) => editor.document === event.document).forEach(paint);
      }, 30);
    }),
  );
  rebuild();
}

async function activate(context) {
  // `npm run vendor` copies the engine here (see vendor.mjs).
  bbx = await import("./vendor/bbxlang/index.js");
  diagnostics(context);
  formatting(context);
  completion(context);
  colors(context);
}

function deactivate() {}

module.exports = { activate, deactivate };
