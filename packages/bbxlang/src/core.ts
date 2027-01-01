/**
 * What every bbxlang package built on WebAssembly shares: the error, the
 * template and the one-shot functions of the language. Loads no WebAssembly.
 * Internal: renderers of this repository use it, and it may change in any version.
 */

import type { ComponentInfo, Deps, Diagnostic, Document, LintOptions, LintRule, Options, RenderOptions, StyleProperty, Token, Tree, UserComponent } from "./types.js";

/** Thrown by `compile` and `format` when the document has errors. */
export class BbxError extends Error {
  readonly diagnostics: Diagnostic[];

  constructor(diagnostics: Diagnostic[]) {
    const errors = diagnostics.filter((d) => d.severity === "error");
    const first = errors[0];
    const where = first ? `${first.range.start.line}:${first.range.start.column} ` : "";
    const more = errors.length > 1 ? ` (and ${errors.length - 1} more)` : "";
    super(first ? `${where}${first.message}${first.hint ? ` (${first.hint})` : ""}${more}` : "bbxlang error");
    this.name = "BbxError";
    this.diagnostics = diagnostics;
  }
}

/** Data crosses into WebAssembly as JSON: fast, and `Date`/`toJSON` just work. */
export function json(data: unknown): string {
  return JSON.stringify(data ?? null) ?? "null";
}

/** What every WebAssembly module exports. Structured values cross as JSON. */
export interface WasmTemplate {
  ok(): boolean;
  renderText(data: string): string;
  renderTree(data: string): string;
  components(): string;
  deps(): string;
  diagnostics(): string;
  free(): void;
}

export interface LanguageModule<T> {
  compile(source: string, options: string): T;
  renderText(source: string, data: string, options: string): string;
  renderTree(source: string, data: string, options: string): string;
  deps(source: string, options: string): string;
}

/** A compiled document: evaluate it as many times as you like. */
export class Template<T extends WasmTemplate = WasmTemplate> {
  /** @internal */
  protected readonly inner: T;

  /** @internal */
  constructor(inner: T) {
    this.inner = inner;
  }

  /** Renders plain text (previews, excerpts, search, emails). */
  renderText(data?: unknown): string {
    return this.inner.renderText(json(data));
  }

  /**
   * The view tree: the document evaluated against `data`, platform-neutral.
   * Build any output from it (native views, PDF, …); text and HTML come from it too.
   */
  renderTree(data?: unknown): Tree {
    return JSON.parse(this.inner.renderTree(json(data))) as Tree;
  }

  /** The user components it can use: its own `[component]` definitions and the host's `components`. */
  components(): UserComponent[] {
    return JSON.parse(this.inner.components()) as UserComponent[];
  }

  /**
   * What it needs from the host: the data paths it reads (`teams[].name`), their
   * top-level keys and the actions it calls. Follows `[each]` and user components.
   */
  deps(): Deps {
    return JSON.parse(this.inner.deps()) as Deps;
  }

  /** Warnings found while compiling. */
  get diagnostics(): Diagnostic[] {
    return JSON.parse(this.inner.diagnostics()) as Diagnostic[];
  }
}

/** The functions of the language over one WebAssembly module. */
export function language<T extends WasmTemplate, R extends Template<T>>(wasm: LanguageModule<T>, wrap: (inner: T) => R) {
  return {
    /** Compiles a document to evaluate it many times. Throws `BbxError` if it has errors. */
    compile(source: string, options?: object): R {
      const inner = wasm.compile(source, json(options));
      if (!inner.ok()) {
        const diagnostics = JSON.parse(inner.diagnostics()) as Diagnostic[];
        inner.free();
        throw new BbxError(diagnostics);
      }
      return wrap(inner);
    },
    /** Renders plain text whatever the errors. `components`, `lang` and `messages` apply from `options`. */
    renderText(source: string, data?: unknown, options?: RenderOptions): string {
      return wasm.renderText(source, json(data), options ? json(options) : "");
    },
    /**
     * What a document needs from the host, without rendering it, whatever the errors:
     * the data paths it reads, their top-level keys and the actions it calls.
     * `components`, `lang` and `messages` apply from `options`.
     */
    deps(source: string, options?: RenderOptions): Deps {
      return JSON.parse(wasm.deps(source, options ? json(options) : "")) as Deps;
    },
    /** The view tree whatever the errors. `components`, `lang` and `messages` apply from `options`. */
    renderTree(source: string, data?: unknown, options?: RenderOptions): Tree {
      return JSON.parse(wasm.renderTree(source, json(data), options ? json(options) : "")) as Tree;
    },
  };
}

/** What the modules with the tools export. */
export interface ToolsModule {
  check(source: string, options: string): string;
  lint(source: string, options: string): string;
  fix(source: string, options: string): string;
  format(source: string): string;
  parse(source: string): string;
  tokens(source: string): string;
  components(): string;
  styleProperties(): string;
  lintRules(): string;
}

/** The tools of the language over one WebAssembly module. `index.ts` says what each does. */
export function tools(wasm: ToolsModule) {
  return {
    check: (source: string, options?: Options) => JSON.parse(wasm.check(source, json(options))) as Diagnostic[],
    lint: (source: string, options?: LintOptions) => JSON.parse(wasm.lint(source, json(options))) as Diagnostic[],
    fix: (source: string, options?: LintOptions) => wasm.fix(source, json(options)),
    format(source: string): string {
      const result = JSON.parse(wasm.format(source)) as { ok: boolean; output?: string; diagnostics: Diagnostic[] };
      if (!result.ok || result.output === undefined) throw new BbxError(result.diagnostics);
      return result.output;
    },
    parse: (source: string) => JSON.parse(wasm.parse(source)) as { ast: Document; diagnostics: Diagnostic[] },
    tokens: (source: string) => JSON.parse(wasm.tokens(source)) as Token[],
    components: JSON.parse(wasm.components()) as ComponentInfo[],
    styleProperties: JSON.parse(wasm.styleProperties()) as StyleProperty[],
    lintRules: JSON.parse(wasm.lintRules()) as LintRule[],
  };
}
