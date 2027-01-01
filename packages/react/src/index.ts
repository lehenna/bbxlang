/**
 * Shows bbxlang in React.
 *
 * ```tsx
 * import { renderView } from "@bbxlang/html";
 * import { BbxView } from "@bbxlang/react";
 *
 * const components = { "site-filters": SiteFilters, audio: AudioPlayer };
 * const view = renderView(source, data, { components: libraries, keep: Object.keys(components) });
 *
 * <BbxView view={view} components={components} />
 * ```
 *
 * The view is plain JSON: make it on the server and no WebAssembly reaches the
 * browser.
 */

export { BbxActions, useBbxAction } from "./actions.js";
export type { BbxActionsProps } from "./actions.js";
export { BbxView } from "./view.js";
export type { BbxLink, BbxLinkProps, BbxViewProps } from "./view.js";
export type { BbxComponent, BbxComponents, BbxHtmlAttributes, BbxHostProps, BbxOfficialProps } from "./types.js";
export type { BbxProps } from "./catalog.js";
export type { Action } from "@bbxlang/html/runtime";
export type { View } from "@bbxlang/html";
export type { BbxTexts } from "./sheet.js";
