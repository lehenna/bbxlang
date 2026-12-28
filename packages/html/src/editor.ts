/**
 * For editors with a preview: what `@bbxlang/html` has, and the tools of `bbxlang`
 * (`lint`, `format`, …), in a single WebAssembly module. Load it instead of both, which
 * have the language twice. Each function is the one with its name there, except
 * `compile`, which also throws on semantic errors, like the one of `bbxlang`.
 */

import type * as Language from "bbxlang";
import { tools } from "bbxlang/core";
import { html } from "./api.js";
import type * as Html from "./index.js";
import * as wasm from "./wasm-editor/bbxlang.js";
import { bytes } from "./wasm-editor/bytes.js";

export type * from "./index.js";
export { BbxError } from "bbxlang/core";
export { Template } from "./api.js";

wasm.initSync({ module: bytes });

const api = html(wasm);
const tool = tools(wasm);

export const compile: (source: string, options?: Html.RenderOptions & Language.Options) => Html.Template = api.compile;
export const render: typeof Html.render = api.render;
export const renderView: typeof Html.renderView = api.renderView;
export const css: typeof Html.css = api.css;
export const renderText: typeof Html.renderText = api.renderText;
export const renderTree: typeof Html.renderTree = api.renderTree;
export const deps: typeof Html.deps = api.deps;
export const highlight: typeof Html.highlight = api.highlight;
export const slots: typeof Html.slots = api.slots;
export const version: string = api.version;

export const check: typeof Language.check = tool.check;
export const lint: typeof Language.lint = tool.lint;
export const fix: typeof Language.fix = tool.fix;
export const format: typeof Language.format = tool.format;
export const parse: typeof Language.parse = tool.parse;
export const tokens: typeof Language.tokens = tool.tokens;
export const components: typeof Language.components = tool.components;
export const styleProperties: typeof Language.styleProperties = tool.styleProperties;
export const lintRules: typeof Language.lintRules = tool.lintRules;
