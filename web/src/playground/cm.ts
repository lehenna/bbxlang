/** CodeMirror setup for bbxlang: syntax, completions, hover docs and the theme. */
import { autocompletion, closeBrackets, startCompletion, type Completion, type CompletionContext } from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { json } from "@codemirror/lang-json";
import { bracketMatching, HighlightStyle, indentOnInput, syntaxHighlighting } from "@codemirror/language";
import { lintGutter } from "@codemirror/lint";
import { highlightSelectionMatches, searchKeymap } from "@codemirror/search";
import { RangeSetBuilder, type Extension } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  drawSelection,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  hoverTooltip,
  keymap,
  lineNumbers,
  ViewPlugin,
  type ViewUpdate,
} from "@codemirror/view";
import { tags as t } from "@lezer/highlight";
import type { ComponentInfo } from "bbxlang";

// ── Syntax ────────────────────────────────────────────────────────────────
// Highlighting comes from bbxlang itself (`tokens()`): the editor, the docs,
// the VS Code extension and `highlight()` always agree. Classes are
// `bbx-hl-<kind>`, colored by the --ed-* variables (see the theme below).
type Tokenize = typeof import("@bbxlang/html/editor").tokens;
const engine: Promise<Tokenize> = import("@bbxlang/html/editor").then((m) => m.tokens);
const marks = new Map<string, Decoration>();
const mark = (kind: string) => {
  let m = marks.get(kind);
  if (!m) marks.set(kind, (m = Decoration.mark({ class: `bbx-hl-${kind}` })));
  return m;
};

function decorate(tokenize: Tokenize, doc: string): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  for (const token of tokenize(doc)) builder.add(token.start, token.end, mark(token.kind));
  return builder.finish();
}

export const bbxHighlight = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet = Decoration.none;
    tokenize: Tokenize | null = null;
    constructor(view: EditorView) {
      engine.then((tokenize) => {
        this.tokenize = tokenize;
        this.decorations = decorate(tokenize, view.state.doc.toString());
        view.dispatch({});
      });
    }
    update(update: ViewUpdate) {
      if (this.tokenize && update.docChanged) this.decorations = decorate(this.tokenize, update.state.doc.toString());
    }
  },
  { decorations: (plugin) => plugin.decorations },
);

// ── Completions ───────────────────────────────────────────────────────────
function tagCompletions(components: ComponentInfo[]): Completion[] {
  return components.map((c) => ({
    label: c.name,
    type: c.group === "logic" ? "keyword" : "type",
    detail: c.group,
    info: c.doc,
    apply(view, _c, from, to) {
      const closing = view.state.sliceDoc(from - 1, from) === "/";
      const isVoid = c.void === "always";
      // closeBrackets may already have typed the `]`: replace it.
      const end = view.state.sliceDoc(to, to + 1) === "]" ? to + 1 : to;
      const required = c.attrs.some((a) => a.required);
      let insert: string;
      let anchor: number;
      if (closing || isVoid) {
        insert = required && !closing ? `${c.name} ]` : `${c.name}]`;
        anchor = from + (required && !closing ? c.name.length + 1 : insert.length);
      } else {
        // [name]|[/name], or [name |][/name] when it needs attributes.
        insert = required ? `${c.name} ][/${c.name}]` : `${c.name}][/${c.name}]`;
        anchor = from + c.name.length + 1;
      }
      view.dispatch({ changes: { from, to: end, insert }, selection: { anchor } });
    },
  }));
}

function dataKeys(data: unknown, path: string[]): string[] {
  let cur = data;
  for (const seg of path) {
    if (cur && typeof cur === "object") cur = (cur as Record<string, unknown>)[seg];
    else return [];
  }
  return cur && typeof cur === "object" && !Array.isArray(cur) ? Object.keys(cur) : [];
}

export function bbxCompletion(getComponents: () => ComponentInfo[], getData: () => unknown) {
  let cache: { list: ComponentInfo[]; tags: Completion[] } | null = null;
  return (ctx: CompletionContext) => {
    const list = getComponents();
    if (!cache || cache.list !== list) cache = { list, tags: tagCompletions(list) };
    const line = ctx.state.doc.lineAt(ctx.pos);
    const before = line.text.slice(0, ctx.pos - line.from);

    // {{ data.paths }}
    const expr = /\{\{\s*([\w.]*)$/.exec(before);
    if (expr) {
      const parts = expr[1].split(".");
      const partial = parts.pop() ?? "";
      const keys = dataKeys(getData(), parts);
      return {
        from: ctx.pos - partial.length,
        options: keys.map((k) => ({ label: k, type: "property" })),
        validFor: /^\w*$/,
      };
    }

    // [tag  or  [/tag
    const tag = /\[\/?([a-z0-9*]*)$/i.exec(before);
    if (tag) {
      return { from: ctx.pos - tag[1].length, options: cache.tags, validFor: /^[a-z0-9*]*$/i };
    }

    // attribute values: [tag … name=val
    const val = /\[([a-z0-9]+)\b[^\]]*\s([a-z-]+)=([\w-]*)$/i.exec(before);
    if (val) {
      const comp = list.find((c) => c.name === val[1].toLowerCase());
      const attr = comp?.attrs.find((a) => a.name === val[2]);
      if (attr?.type.kind === "enum") {
        return {
          from: ctx.pos - val[3].length,
          options: attr.type.values.map((v) => ({ label: v, type: "enum" })),
          validFor: /^[\w-]*$/,
        };
      }
      return null;
    }

    // attribute names: [tag … na
    const attr = /\[([a-z0-9]+)\b[^\]]*\s([a-z-]*)$/i.exec(before);
    if (attr) {
      const comp = list.find((c) => c.name === attr[1].toLowerCase());
      if (!comp) return null;
      return {
        from: ctx.pos - attr[2].length,
        options: comp.attrs.map((a) => ({
          label: a.name,
          type: "property",
          detail: a.type.kind === "enum" ? a.type.values.join(" | ") : a.type.kind,
          info: a.doc,
          apply:
            a.type.kind === "bool"
              ? a.name
              : (view: EditorView, _c: Completion, from: number, to: number) => {
                  view.dispatch({ changes: { from, to, insert: `${a.name}=` }, selection: { anchor: from + a.name.length + 1 } });
                  if (a.type.kind === "enum") setTimeout(() => startCompletion(view));
                },
          boost: a.required ? 1 : 0,
        })),
        validFor: /^[a-z-]*$/i,
      };
    }
    return null;
  };
}

// ── Hover docs ────────────────────────────────────────────────────────────
export function bbxHover(getComponents: () => ComponentInfo[]) {
  return hoverTooltip((view, pos) => {
    const line = view.state.doc.lineAt(pos);
    const text = line.text;
    const i = pos - line.from;
    const re = /\[\/?([a-z0-9*]+)/gi;
    let m: RegExpExecArray | null;
    while ((m = re.exec(text))) {
      const start = m.index + m[0].length - m[1].length;
      const end = m.index + m[0].length;
      if (i < start || i > end) continue;
      const comp = getComponents().find((c) => c.name === m![1].toLowerCase());
      if (!comp) return null;
      return {
        pos: line.from + start,
        end: line.from + end,
        above: true,
        create() {
          const dom = document.createElement("div");
          dom.className = "cm-bbx-doc";
          const h = document.createElement("strong");
          h.textContent = `[${comp.name}]`;
          const p = document.createElement("p");
          p.textContent = comp.doc;
          dom.append(h, p);
          if (comp.attrs.length) {
            const ul = document.createElement("ul");
            for (const a of comp.attrs) {
              const li = document.createElement("li");
              const code = document.createElement("code");
              code.textContent = a.name + (a.required ? "*" : "");
              li.append(code, " ", a.type.kind === "enum" ? a.type.values.join(" | ") : a.type.kind);
              ul.append(li);
            }
            dom.append(ul);
          }
          return { dom };
        },
      };
    }
    return null;
  });
}

// ── Theme ─────────────────────────────────────────────────────────────────
// JSON (the data tab) uses the same colors.
const highlight = HighlightStyle.define([
  { tag: t.propertyName, color: "var(--ed-attribute)" },
  { tag: t.string, color: "var(--ed-string)" },
  { tag: [t.number, t.bool, t.null], color: "var(--ed-number)" },
  { tag: [t.brace, t.squareBracket, t.separator, t.punctuation], color: "var(--ed-punctuation)" },
]);

const theme = EditorView.theme(
  {
    "&": { height: "100%", backgroundColor: "transparent", color: "var(--fg-2)", fontSize: "13.5px" },
    ".bbx-hl-punctuation": { color: "var(--ed-punctuation)" },
    ".bbx-hl-tag": { color: "var(--ed-tag)" },
    ".bbx-hl-keyword": { color: "var(--ed-keyword)", fontWeight: "600" },
    ".bbx-hl-attribute": { color: "var(--ed-attribute)" },
    ".bbx-hl-string": { color: "var(--ed-string)" },
    ".bbx-hl-delimiter, .bbx-hl-operator": { color: "var(--ed-delimiter)" },
    ".bbx-hl-variable": { color: "var(--ed-variable)" },
    ".bbx-hl-number, .bbx-hl-constant": { color: "var(--ed-number)" },
    ".bbx-hl-comment": { color: "var(--ed-comment)", fontStyle: "italic" },
    ".bbx-hl-escape": { color: "var(--ed-attribute)" },
    ".cm-scroller": { fontFamily: "var(--mono)", lineHeight: "1.7", overscrollBehavior: "contain" },
    ".cm-content": { padding: "14px 0 40vh", caretColor: "var(--accent)" },
    ".cm-line": { padding: "0 18px 0 6px" },
    ".cm-gutters": { backgroundColor: "transparent", border: "none", color: "var(--muted-2)" },
    ".cm-lineNumbers .cm-gutterElement": { padding: "0 6px 0 14px", minWidth: "36px" },
    ".cm-activeLine": { backgroundColor: "color-mix(in srgb, var(--fg) 3%, transparent)" },
    ".cm-activeLineGutter": { backgroundColor: "transparent", color: "var(--fg-2)" },
    ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--accent)", borderLeftWidth: "2px" },
    "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection": {
      backgroundColor: "color-mix(in srgb, var(--accent) 22%, transparent) !important",
    },
    ".cm-selectionMatch": { backgroundColor: "color-mix(in srgb, var(--fg) 8%, transparent)" },
    ".cm-matchingBracket": { backgroundColor: "color-mix(in srgb, var(--fg) 10%, transparent)", outline: "none" },
    ".cm-gutter-lint": { width: "14px" },
    ".cm-lint-marker": { width: "8px", height: "8px", borderRadius: "99px", content: "none" },
    ".cm-lint-marker-error": { content: "none", backgroundColor: "var(--err)" },
    ".cm-lint-marker-warning": { content: "none", backgroundColor: "var(--warn)" },
    ".cm-lint-marker-info": { content: "none", backgroundColor: "var(--muted)" },
    ".cm-lintRange-error": { backgroundImage: "none", textDecoration: "underline wavy var(--err) 1px", textUnderlineOffset: "4px" },
    ".cm-lintRange-warning": { backgroundImage: "none", textDecoration: "underline wavy var(--warn) 1px", textUnderlineOffset: "4px" },
    ".cm-lintRange-info, .cm-lintRange-hint": { backgroundImage: "none", textDecoration: "underline dotted var(--muted) 1px", textUnderlineOffset: "4px" },
    ".cm-tooltip": {
      backgroundColor: "var(--surface)",
      border: "1px solid color-mix(in srgb, var(--fg) 10%, transparent)",
      borderRadius: "12px",
      boxShadow: "0 20px 60px rgba(0,0,0,0.5)",
      overflow: "hidden",
      color: "var(--fg-2)",
    },
    ".cm-tooltip-lint": { padding: "4px" },
    ".cm-diagnostic": { padding: "8px 12px", borderLeft: "none", fontFamily: "var(--sans)", fontSize: "13px" },
    ".cm-diagnostic-error": { borderLeft: "none" },
    ".cm-diagnosticAction": {
      backgroundColor: "var(--fg)",
      color: "var(--bg)",
      borderRadius: "99px",
      padding: "2px 10px",
      font: "600 12px var(--sans)",
    },
    ".cm-diagnosticSource": { display: "none" },
    ".cm-tooltip-autocomplete > ul": { fontFamily: "var(--mono)", fontSize: "13px", maxHeight: "16em" },
    ".cm-tooltip-autocomplete > ul > li": { padding: "4px 10px !important", lineHeight: "1.5" },
    ".cm-tooltip-autocomplete > ul > li[aria-selected]": { backgroundColor: "color-mix(in srgb, var(--fg) 10%, transparent)", color: "var(--fg)" },
    ".cm-completionDetail": { color: "var(--muted)", fontStyle: "normal", marginLeft: "1em" },
    ".cm-completionMatchedText": { textDecoration: "none", color: "var(--accent)" },
    ".cm-completionIcon": { display: "none" },
    ".cm-completionInfo": { padding: "8px 12px", fontFamily: "var(--sans)", fontSize: "13px", maxWidth: "300px" },
    ".cm-panels": { backgroundColor: "var(--surface)", color: "var(--fg-2)", borderColor: "color-mix(in srgb, var(--fg) 10%, transparent)" },
    ".cm-panel input, .cm-panel button": { fontFamily: "var(--sans)" },
    ".cm-searchMatch": { backgroundColor: "color-mix(in srgb, var(--accent) 24%, transparent)" },
  },
  { dark: true },
);

export function baseExtensions(): Extension[] {
  return [
    lineNumbers(),
    highlightActiveLineGutter(),
    lintGutter(),
    history(),
    drawSelection(),
    indentOnInput(),
    bracketMatching(),
    closeBrackets(),
    highlightActiveLine(),
    highlightSelectionMatches(),
    syntaxHighlighting(highlight),
    theme,
    EditorView.lineWrapping,
    keymap.of([...defaultKeymap, ...historyKeymap, ...searchKeymap, indentWithTab]),
  ];
}

export function bbxExtensions(getComponents: () => ComponentInfo[], getData: () => unknown): Extension[] {
  return [
    bbxHighlight,
    autocompletion({ override: [bbxCompletion(getComponents, getData)], icons: false }),
    bbxHover(getComponents),
  ];
}

export function jsonExtensions(): Extension[] {
  return [json(), autocompletion({ icons: false })];
}
