#!/usr/bin/env node
/**
 * bbxlang command line.
 *
 *   bbxlang check  <files…> [--components lib]   errors and warnings
 *   bbxlang lint   <files…> [--fix]          check + lint rules
 *   bbxlang fmt    <files…> [--check]        format in place (or only verify)
 *   bbxlang render <file> [--data d.json] [--classes c.json] [--components lib] [--text | --tree]
 *   bbxlang deps   <file> [--components lib]   data paths, roots and actions it needs (JSON)
 *   bbxlang types  [libs…] [--out hosts.ts] [--check]   TypeScript of the host components
 *   bbxlang ast    <file>
 *
 * HTML (`render`, `highlight --html`) needs `@bbxlang/html` installed.
 *
 * Directories are searched for `.bbx` files. `--components` (repeatable) is a
 * component library file or a directory of them. Options come from
 * `bbxlang.config.json` in the current directory:
 *   { "actions": ["cart.add"], "rules": { "img-alt": "error" }, "data": "sample.json", "components": ["components/"] }
 */

import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { check, deps, fix, format, hostTypes, lint, parse, renderText, renderTree, tokens, version } from "./index.js";
import type { Diagnostic, LintOptions, TokenKind } from "./types.js";

const HELP = `bbxlang ${version}: BBCode on steroids

Usage:
  bbxlang check  <files or dirs…>              Report errors and warnings
  bbxlang lint   <files or dirs…> [--fix]      check + lint rules (and fix them)
  bbxlang fmt    <files or dirs…> [--check]    Format files (or only check they are formatted)
  bbxlang render <file> [--data data.json] [--classes classes.json] [--text | --tree]
  bbxlang deps   <file>                        Data paths, roots and actions it needs, as JSON
  bbxlang types  [files or dirs…] [--out hosts.ts] [--check]
                                               TypeScript props of the host components of your libraries
  bbxlang ast    <file>                        Print the AST as JSON
  bbxlang highlight <file> [--html]            Print it with colors (or as HTML spans)

HTML output (render, highlight --html) needs the package @bbxlang/html.

check, lint, render and deps take --components <file or dir> (repeatable):
component libraries the documents can use.

Options are read from ./bbxlang.config.json:
  { "actions": ["cart.add"], "rules": { "img-alt": "error" }, "data": "sample.json", "components": ["components/"] }
`;

const color = process.stdout.isTTY && !process.env.NO_COLOR;
const paint = (code: number, text: string) => (color ? `\x1b[${code}m${text}\x1b[0m` : text);
// 256-color ANSI codes per token kind (terminal highlighting).
const TOKEN_COLORS: Record<TokenKind, string> = {
  punctuation: "38;5;244",
  tag: "38;5;117",
  keyword: "1;38;5;177",
  attribute: "38;5;221",
  string: "38;5;150",
  delimiter: "38;5;211",
  variable: "38;5;255",
  number: "38;5;216",
  constant: "38;5;216",
  operator: "38;5;211",
  comment: "3;38;5;242",
  escape: "38;5;80",
};
const paintToken = (kind: TokenKind, text: string) => (color ? `\x1b[${TOKEN_COLORS[kind]}m${text}\x1b[0m` : text);
const SEVERITY_COLORS = { error: 31, warning: 33, info: 36, hint: 90 } as const;

/** `bbxlang.config.json`; its `components` are paths, returned apart. */
function config(): { options: LintOptions; libraries: string[] } {
  if (!existsSync("bbxlang.config.json")) return { options: {}, libraries: [] };
  const raw = JSON.parse(readFileSync("bbxlang.config.json", "utf8")) as Omit<LintOptions, "components"> & {
    data?: unknown;
    components?: string | string[];
  };
  if (typeof raw.data === "string") raw.data = JSON.parse(readFileSync(raw.data, "utf8"));
  const { components, ...options } = raw;
  return { options, libraries: components === undefined ? [] : [components].flat() };
}

/** Component libraries by path (relative to the current directory). */
function libraries(paths: string[]): Record<string, string> {
  const found: Record<string, string> = {};
  for (const path of paths) {
    for (const file of statSync(path).isDirectory() ? files([path]) : [path]) {
      found[relative(".", file).replaceAll("\\", "/")] = readFileSync(file, "utf8");
    }
  }
  return found;
}

/** The libraries without `file` itself, so a library is checked like any document. */
function without(libraries: Record<string, string>, file: string): Record<string, string> {
  const own = relative(".", file).replaceAll("\\", "/");
  return Object.fromEntries(Object.entries(libraries).filter(([name]) => name !== own));
}

function files(paths: string[]): string[] {
  const found: string[] = [];
  const visit = (path: string) => {
    if (statSync(path).isDirectory()) {
      for (const entry of readdirSync(path)) {
        if (entry !== "node_modules" && !entry.startsWith(".")) visit(join(path, entry));
      }
    } else if (path.endsWith(".bbx") || paths.includes(path)) {
      found.push(path);
    }
  };
  for (const path of paths.length ? paths : ["."]) visit(path);
  return found;
}

function report(file: string, source: string, diagnostics: Diagnostic[]): number {
  const lines = source.split("\n");
  let errors = 0;
  for (const d of diagnostics) {
    if (d.severity === "error") errors++;
    const where = `${relative(".", file)}:${d.range.start.line}:${d.range.start.column}`;
    console.log(`${paint(1, where)} ${paint(SEVERITY_COLORS[d.severity], d.severity)} ${d.message} ${paint(90, `[${d.code}]`)}`);
    const line = lines[d.range.start.line - 1];
    if (line !== undefined) {
      const width = Math.max(1, Math.min(d.range.end.line === d.range.start.line ? d.range.end.column - d.range.start.column : 1, line.length));
      console.log(`  ${paint(90, "│")} ${line}`);
      console.log(`  ${paint(90, "│")} ${" ".repeat(d.range.start.column - 1)}${paint(SEVERITY_COLORS[d.severity], "^".repeat(width))}`);
    }
    if (d.hint) console.log(`  ${paint(90, "└")} ${paint(32, d.hint)}`);
  }
  return errors;
}

/** The part of `@bbxlang/html` used here: it depends on this package, not the other way round. */
interface HtmlRenderer {
  render(source: string, data?: unknown, options?: object): string;
  highlight(source: string): string;
}

/** `@bbxlang/html`, next to this package or in the current project. */
async function html(): Promise<HtmlRenderer> {
  const name: string = "@bbxlang/html";
  const missing = (error: unknown) => ["ERR_MODULE_NOT_FOUND", "MODULE_NOT_FOUND"].includes((error as { code?: string }).code ?? "");
  try {
    return (await import(name)) as HtmlRenderer;
  } catch (error) {
    if (!missing(error)) throw error;
  }
  let path: string;
  try {
    path = createRequire(join(process.cwd(), "_.js")).resolve(name);
  } catch (error) {
    if (!missing(error)) throw error;
    throw new MissingHtml();
  }
  return (await import(pathToFileURL(path).href)) as HtmlRenderer;
}

class MissingHtml extends Error {}

async function main(argv: string[]): Promise<number> {
  const [command, ...rest] = argv;
  const flags = new Set(rest.filter((arg) => arg.startsWith("--")));
  const valueOf = (flag: string) => {
    const i = rest.indexOf(flag);
    return i >= 0 ? rest[i + 1] : undefined;
  };
  const valued = new Set(["--data", "--classes", "--components", "--out"]);
  const positional = rest.filter((arg, i) => !arg.startsWith("--") && !valued.has(rest[i - 1]));
  const settings = config();
  const libraryPaths = [...settings.libraries, ...rest.filter((_, i) => rest[i - 1] === "--components")];
  const libs = libraries(libraryPaths);

  switch (command) {
    case "check":
    case "lint": {
      let errors = 0;
      let count = 0;
      const checked = files(positional);
      const checkedNames = new Set(checked.map((file) => relative(".", file).replaceAll("\\", "/")));
      // A library's own problems, reported once, unless it is checked itself.
      const inLibraries = new Map<string, Diagnostic>();
      for (const file of checked) {
        const options = { ...settings.options, components: without(libs, file) };
        let source = readFileSync(file, "utf8");
        if (command === "lint" && flags.has("--fix")) {
          const fixed = fix(source, options);
          if (fixed !== source) writeFileSync(file, fixed);
          source = fixed;
        }
        const diagnostics = command === "lint" ? lint(source, options) : check(source, options);
        const own = diagnostics.filter((d) => d.file === undefined);
        for (const d of diagnostics) {
          if (d.file !== undefined && !checkedNames.has(d.file)) {
            inLibraries.set(`${d.file}:${d.span.start}:${d.span.end}:${d.code}`, d);
          }
        }
        count += own.length;
        errors += report(file, source, own);
      }
      for (const d of inLibraries.values()) {
        count++;
        errors += report(d.file!, libs[d.file!] ?? "", [d]);
      }
      if (count === 0) console.log(paint(32, "✓ no problems"));
      return errors > 0 ? 1 : 0;
    }
    case "fmt": {
      let failed = 0;
      for (const file of files(positional)) {
        const source = readFileSync(file, "utf8");
        try {
          const output = format(source);
          if (output === source) continue;
          if (flags.has("--check")) {
            console.log(`${relative(".", file)} is not formatted`);
            failed++;
          } else {
            writeFileSync(file, output);
            console.log(`formatted ${relative(".", file)}`);
          }
        } catch (error) {
          failed++;
          const diagnostics = (error as { diagnostics?: Diagnostic[] }).diagnostics;
          if (diagnostics) report(file, source, diagnostics);
          else throw error;
        }
      }
      return failed > 0 ? 1 : 0;
    }
    case "render": {
      const file = positional[0];
      if (!file) break;
      const dataPath = valueOf("--data");
      const data = dataPath ? JSON.parse(readFileSync(dataPath, "utf8")) : undefined;
      const source = readFileSync(file, "utf8");
      const components = without(libs, file);
      if (flags.has("--tree")) {
        console.log(JSON.stringify(renderTree(source, data, { components }), null, 2));
        return 0;
      }
      const classesPath = valueOf("--classes");
      const classes = classesPath ? JSON.parse(readFileSync(classesPath, "utf8")) : undefined;
      const output = flags.has("--text") ? renderText(source, data, { components }) : (await html()).render(source, data, { classes, components });
      process.stdout.write(output + "\n");
      return 0;
    }
    case "deps": {
      const file = positional[0];
      if (!file) break;
      const source = readFileSync(file, "utf8");
      console.log(JSON.stringify(deps(source, { components: without(libs, file) }), null, 2));
      return 0;
    }
    case "types": {
      // The libraries of the configuration, unless some are given.
      const sources = positional.length ? libraries(positional) : libs;
      if (Object.keys(sources).length === 0) {
        console.error("No libraries: name their files, or set `components` in bbxlang.config.json");
        return 2;
      }
      let output: string;
      try {
        output = hostTypes(sources);
      } catch (error) {
        const diagnostics = (error as { diagnostics?: Diagnostic[] }).diagnostics;
        if (!diagnostics) throw error;
        for (const d of diagnostics) report(d.file ?? "", sources[d.file ?? ""] ?? "", [d]);
        return 1;
      }
      const out = valueOf("--out");
      if (flags.has("--out") && (!out || out.startsWith("--"))) {
        console.error("--out needs a file");
        return 2;
      }
      if (!out) {
        process.stdout.write(output);
        return 0;
      }
      const current = existsSync(out) ? readFileSync(out, "utf8").replaceAll("\r\n", "\n") : undefined;
      if (current === output) return 0;
      if (flags.has("--check")) {
        console.log(`${out} is out of date: run bbxlang types without --check`);
        return 1;
      }
      writeFileSync(out, output);
      console.log(`wrote ${out}`);
      return 0;
    }
    case "ast": {
      const file = positional[0];
      if (!file) break;
      console.log(JSON.stringify(parse(readFileSync(file, "utf8")), null, 2));
      return 0;
    }
    case "highlight": {
      const file = positional[0];
      if (!file) break;
      const source = readFileSync(file, "utf8");
      if (flags.has("--html")) {
        process.stdout.write(`<pre class="bbx-code"><code class="language-bbx">${(await html()).highlight(source)}</code></pre>\n`);
        return 0;
      }
      let out = "";
      let last = 0;
      for (const token of tokens(source)) {
        out += source.slice(last, token.start) + paintToken(token.kind, source.slice(token.start, token.end));
        last = token.end;
      }
      process.stdout.write(out + source.slice(last));
      return 0;
    }
    case "--version":
    case "-v":
      console.log(version);
      return 0;
  }
  console.log(HELP);
  return command && command !== "--help" && command !== "-h" ? 2 : 0;
}

main(process.argv.slice(2)).then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    if (!(error instanceof MissingHtml)) throw error;
    console.error("HTML needs the package @bbxlang/html: npm install @bbxlang/html (or use --text or --tree)");
    process.exitCode = 1;
  },
);
