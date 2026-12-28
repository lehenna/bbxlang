/** Options of `renderView`. */
export interface ViewOptions {
  /**
   * What your app draws: host components, by name, and official ones
   * (`["site-filters", "field", "audio"]`). A host that is not here shows its
   * fallback.
   */
  keep?: readonly string[];
  /**
   * `"html"` (default): links are part of the HTML around them; listen to clicks on
   * the container. `"component"`: always a node, to draw them with the link of a
   * router.
   */
  links?: "html" | "component";
  /** Your page already has the CSS of the styles (`css`): the view goes without it. */
  withoutCss?: boolean;
}

/** `version` of the view. It changes only when its shape does. */
export type ViewVersion = 1;

/**
 * A document evaluated against data, for a web framework. `html` when nothing in
 * it needs a node, else `children`.
 */
export type View = {
  version: ViewVersion;
  /** The CSS of its `[style]`s, when it has some. `key` is the same for the same text. */
  css?: { key: string; text: string };
} & ({ html: string; children?: undefined } | { children: ViewNode[]; html?: undefined });

/** HTML attributes, not escaped. `true`: without a value, such as `disabled`. */
export type ViewAttrs = Record<string, string | true>;

export type ViewNode = ViewText | ViewElement | ViewHtml | ViewUse;

/** Text, not escaped. */
export type ViewText = string;

/** An element, by its parts. Its key, if any, is `attrs.key`. */
export type ViewElement = [tag: string, attrs: ViewAttrs | 0, ...children: ViewNode[]];

/** An element whose content is safe HTML. */
export interface ViewHtml {
  tag: string;
  attrs?: ViewAttrs;
  key?: string;
  html: string;
}

/** A component your app draws. */
export interface ViewUse {
  use: string;
  /** Valid props only, by their types. */
  props?: Record<string, unknown>;
  /** What the first tag of an official component would have: its classes, `data-bbx-*`… */
  attrs?: ViewAttrs;
  key?: string;
  /** Its content. In `tabs`, one `{ use: "tab" }` for each tab. */
  children?: ViewNode[];
}
