/**
 * bbxlang, the language: BBCode on steroids.
 *
 * ```ts
 * import { check, compile, format, lint } from "bbxlang";
 *
 * const template = compile("Hola [b]{{user.name}}[/b]");
 * template.renderText({ user: { name: "Ada" } }); // "Hola Ada"
 * template.renderTree({ user: { name: "Ada" } }); // the view tree, for any output
 * ```
 *
 * HTML is in `@bbxlang/html`. Everything runs synchronously: the WebAssembly
 * module is embedded and instantiated on import, in Node, Deno, Bun, browsers
 * and bundlers alike.
 */

import { write as writeHostTypes } from "./host-types.js";
import * as wasm from "./wasm/bbxlang.js";
import { bytes } from "./wasm/bytes.js";
import { language, Template as BaseTemplate, tools } from "./core.js";
import type { ComponentInfo, Deps, Diagnostic, Document, LintOptions, LintRule, Options, RenderOptions, StyleProperty, Token, Tree } from "./types.js";

export type * from "./types.js";
export { BbxError } from "./core.js";

wasm.initSync({ module: bytes });

/** A compiled document: evaluate it as many times as you like. */
export class Template extends BaseTemplate<wasm.Template> {
  /** The parsed document. */
  get ast(): Document {
    return JSON.parse(this.inner.ast()) as Document;
  }
}

const api = language(wasm, (inner: wasm.Template) => new Template(inner));
const tool = tools(wasm);

/** Compiles a document to evaluate it many times. Throws `BbxError` if it has errors. */
export const compile: (source: string, options?: Options) => Template = api.compile;

/** Renders plain text whatever the errors. */
export const renderText: (source: string, data?: unknown, options?: RenderOptions) => string = api.renderText;

/**
 * The view tree whatever the errors: the document evaluated against `data`,
 * platform-neutral (`[if]`/`[each]` resolved, props validated). Text and
 * HTML are built from it; build any other output from it too.
 */
export const renderTree: (source: string, data?: unknown, options?: RenderOptions) => Tree = api.renderTree;

/**
 * What a document needs from the host, without rendering it: the data paths it
 * reads (`values`, normalized: `teams[].name`), their top-level keys (`roots`)
 * and the actions it calls (`actions`, with the fields of each form).
 * Follows `[each]` and the props of user components. Never throws.
 */
export const deps: (source: string, options?: RenderOptions) => Deps = api.deps;

/** Syntax and semantic diagnostics, sorted by position. */
export const check: (source: string, options?: Options) => Diagnostic[] = tool.check;

/** `check` plus the lint rules (accessibility and quality advice). */
export const lint: (source: string, options?: LintOptions) => Diagnostic[] = tool.lint;

/** Applies every automatic fix. */
export const fix: (source: string, options?: LintOptions) => string = tool.fix;

/** Formats a document. Throws `BbxError` when it has syntax errors. */
export const format: (source: string) => string = tool.format;

/** Parses a document into a JSON AST (for custom renderers). Never throws. */
export const parse: (source: string) => { ast: Document; diagnostics: Diagnostic[] } = tool.parse;

/**
 * TypeScript with `BbxHosts`, the props of every host component of some libraries
 * (name → source), as adapters such as `@bbxlang/react` give them.
 * Throws `BbxError` if a library has errors.
 */
export function hostTypes(libraries: Record<string, string>): string {
  return writeHostTypes(compile("", { components: libraries }).components());
}

/** Every official component, with its attributes and docs. */
export const components: ComponentInfo[] = tool.components;

/** Every property of a `[style]`: how it is written and its words. */
export const styleProperties: StyleProperty[] = tool.styleProperties;

/** Every lint rule with its default level. */
export const lintRules: LintRule[] = tool.lintRules;

/** Splits bbxlang source into tokens for editors and custom highlighters. Never throws. */
export const tokens: (source: string) => Token[] = tool.tokens;

export const version: string = wasm.version();
