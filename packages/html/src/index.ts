/**
 * Renders bbxlang (BBCode on steroids) as safe HTML.
 *
 * ```ts
 * import { compile } from "@bbxlang/html";
 *
 * compile("Hola [b]{{user.name}}[/b]").render({ user: { name: "Ada" } });
 * // "Hola <strong>Ada</strong>"
 * ```
 *
 * URLs, colors and sizes are validated while rendering. `compile` only throws
 * on syntax errors: `check` and `lint`, in `bbxlang`, also report unknown tags,
 * attributes and values. The language is inside this module, so rendering
 * loads a single one. An editor, which needs both, has them in a single module too:
 * `@bbxlang/html/editor`.
 */

import * as wasm from "./wasm/bbxlang.js";
import { bytes } from "./wasm/bytes.js";
import type { Deps, RenderOptions as LanguageOptions, Tree } from "bbxlang";
import { html, type HighlightOptions, type RenderOptions, type Template } from "./api.js";
import type { View, ViewOptions } from "./view.js";

export type * from "bbxlang";
export { BbxError } from "bbxlang/core";
export { Template, type HighlightOptions, type RenderOptions } from "./api.js";
export type * from "./view.js";

wasm.initSync({ module: bytes });

const api = html(wasm);

/** Compiles a document for repeated rendering. Throws `BbxError` if it has syntax errors. */
export const compile: (source: string, options?: RenderOptions) => Template = api.compile;

/**
 * Renders HTML whatever the errors: broken markup is recovered and unsafe
 * values are dropped. Use it for user content that must always show.
 */
export const render: (source: string, data?: unknown, options?: RenderOptions) => string = api.render;

/**
 * The document for a web framework, whatever the errors: nodes for what your app
 * draws (`keep`) or has state, HTML for the rest. It is plain JSON.
 */
export const renderView: (source: string, data?: unknown, options?: RenderOptions & ViewOptions) => View = api.renderView;

/**
 * The CSS of the `[style]`s of a document, and of the `components` it uses,
 * whatever the errors. It does not depend on the data: keep it with the source.
 * The CSS of several documents can go one after another in a page.
 */
export const css: (source: string, options?: LanguageOptions) => string = api.css;

/** Renders plain text whatever the errors. */
export const renderText: (source: string, data?: unknown, options?: LanguageOptions) => string = api.renderText;

/**
 * The view tree whatever the errors: the document evaluated against `data`,
 * platform-neutral (`[if]`/`[each]` resolved, props validated). HTML and
 * text are built from it; build any other output from it too.
 */
export const renderTree: (source: string, data?: unknown, options?: LanguageOptions) => Tree = api.renderTree;

/**
 * What a document needs from the host, without rendering it: the data paths it
 * reads (`values`, normalized: `teams[].name`), their top-level keys (`roots`)
 * and the actions it calls (`actions`, with the fields of each form).
 * Follows `[each]` and the props of user components. Never throws.
 */
export const deps: (source: string, options?: LanguageOptions) => Deps = api.deps;

/**
 * Highlights bbxlang source as escaped HTML: `<span class="bbx-hl-tag">`…
 * Colors come from `--bbx-hl-*` variables in `bbxlang.css`, or inline with
 * `options.colors`. Wrap the result in `<pre class="bbx-code"><code>`.
 */
export const highlight: (source: string, options?: HighlightOptions) => string = api.highlight;

/**
 * Every `bbx-*` class each component's HTML can have, without the prefix, by
 * component name: what you can style, or map to your own with `classes`.
 */
export const slots: Readonly<Record<string, readonly string[]>> = api.slots;

export const version: string = api.version;
