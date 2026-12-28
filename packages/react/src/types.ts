import type { ComponentType, CSSProperties, ReactNode } from "react";
import type { BbxProps } from "./catalog.js";

/** Attributes of an element, ready for React: `<audio {...html}>`. */
export type BbxHtmlAttributes = { className?: string; style?: CSSProperties; id?: string } & Record<string, unknown>;

/** What a host component gets: its props, in camelCase, and its content. */
export type BbxHostProps<Props = Record<string, unknown>> = Props & { children?: ReactNode };

/** What a component that replaces an official one gets. */
export type BbxOfficialProps<Name extends keyof BbxProps> = BbxProps[Name] & {
  /** What its first tag would have in HTML: classes, `data-bbx-*`… Spread it to keep its look. */
  html: BbxHtmlAttributes;
  children?: ReactNode;
};

/** A component; in a server component, it can be `async`. */
export type BbxComponent<Props> = ComponentType<Props> | ((props: Props) => ReactNode | Promise<ReactNode>);

/**
 * What your app draws, by name. `Hosts` has the props of your host components:
 *
 * ```ts
 * const components: BbxComponents<{ "site-filters": { filters: Filter[]; q?: string } }> = {
 *   "site-filters": SiteFilters,
 *   audio: AudioPlayer,
 * };
 * ```
 */
export type BbxComponents<Hosts extends object = {}> = {
  [Name in keyof BbxProps]?: BbxComponent<BbxOfficialProps<Name>>;
} & {
  [Name in keyof Hosts]?: BbxComponent<BbxHostProps<Hosts[Name]>>;
};
