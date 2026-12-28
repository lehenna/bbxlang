/** The HTML API over one WebAssembly module. `index.ts` says what each function does. */

import type { RenderOptions as LanguageOptions, TokenKind } from "bbxlang";
import { json, language, Template as BaseTemplate, type LanguageModule, type WasmTemplate } from "bbxlang/core";
import type { View, ViewOptions } from "./view.js";

/** Options of `compile` and `render`. */
export interface RenderOptions extends LanguageOptions {
  /**
   * Extra classes, per slot: a `bbx-*` class without its prefix (`slots`).
   * They are added after the `bbx-*` class, never instead of it.
   * `{ "button": "btn", "button--primary": "btn-primary", "card__title": "title" }`.
   * Invalid slots or class names are ignored. Set by the host, never by authors.
   */
  classes?: Record<string, string>;
  /**
   * The address of your site, such as `https://site.com` (only its origin counts). Links
   * that have exactly that origin are written as paths (`/es/a`), without the `rel` of
   * outside links: for data with whole addresses, on any host. Plain text, the view tree
   * and the props of your own components keep them as they are.
   */
  origin?: string;
}

export interface HighlightOptions {
  /** Inline colors by token kind, for places without `bbxlang.css` (emails…). Invalid colors are ignored. */
  colors?: Partial<Record<TokenKind, string>>;
  /** Class prefix, `"bbx-hl-"` by default. */
  prefix?: string;
}

/** What the WebAssembly modules of this package export, besides the language. */
export interface HtmlTemplate extends WasmTemplate {
  render(data: string): string;
  css(): string;
  renderView(data: string, options: string): string;
}

export interface HtmlModule extends LanguageModule<HtmlTemplate> {
  render(source: string, data: string, options: string): string;
  renderView(source: string, data: string, options: string): string;
  css(source: string, options: string): string;
  highlight(source: string, options: string): string;
  slots(): string;
  version(): string;
}

/** A compiled document: render it as many times as you like. */
export class Template extends BaseTemplate<HtmlTemplate> {
  /** Renders safe HTML. Missing values render as nothing. */
  render(data?: unknown): string {
    return this.inner.render(json(data));
  }

  /**
   * The CSS of its `[style]`s, and of the `components` it uses: what any data can
   * need, so it never changes. Empty when it uses none.
   */
  css(): string {
    return this.inner.css();
  }

  /**
   * The document for a web framework: nodes for what your app draws (`keep`) or
   * has state, HTML for the rest. `@bbxlang/react` and other adapters show it.
   */
  renderView(data?: unknown, options?: ViewOptions): View {
    return JSON.parse(this.inner.renderView(json(data), options ? json(options) : "")) as View;
  }
}

export function html(wasm: HtmlModule) {
  const optional = (options: unknown) => (options ? json(options) : "");
  return {
    ...language(wasm, (inner: HtmlTemplate) => new Template(inner)),
    render: (source: string, data?: unknown, options?: RenderOptions) => wasm.render(source, json(data), optional(options)),
    renderView: (source: string, data?: unknown, options?: RenderOptions & ViewOptions) => JSON.parse(wasm.renderView(source, json(data), optional(options))) as View,
    css: (source: string, options?: LanguageOptions) => wasm.css(source, optional(options)),
    highlight: (source: string, options?: HighlightOptions) => wasm.highlight(source, optional(options)),
    slots: Object.fromEntries(JSON.parse(wasm.slots()) as [string, string[]][]) as Readonly<Record<string, readonly string[]>>,
    version: wasm.version(),
  };
}
