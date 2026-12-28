import { createElement, type ReactNode } from "react";
import { compile, type Template } from "@bbxlang/html";
import type { Action } from "@bbxlang/html/runtime";
import { BbxView, type BbxLink } from "./view.js";

/** What `bbx-components.tsx` exports. */
export interface BbxApp {
  /** What your app draws, by name. */
  components?: object;
  /** Draws the links, such as `Link` of `next/link`. */
  link?: BbxLink;
}

export interface SheetOptions {
  /** Component libraries, by file name. */
  libraries?: Record<string, string>;
  /** A function, so that a component of the app can itself import a `.bbx`. */
  app?: () => BbxApp;
}

/** Functions are never data, so a document can still have data called `actions`. */
function isActions(value: unknown): value is Record<string, Action> {
  const all = value && typeof value === "object" ? Object.values(value) : [];
  return all.length > 0 && all.every((action) => typeof action === "function");
}

/**
 * A document as a component: its props are its data, and `actions`, what its buttons
 * and forms do. It has no hooks, so it is a server component unless a client one
 * imports it: there, its actions are server functions. Importing a `.bbx` calls this.
 */
export function createSheet(source: string, { libraries, app = () => ({}) }: SheetOptions = {}) {
  let template: Template | undefined;
  return function Sheet(props: Record<string, unknown>): ReactNode {
    const { actions, ...rest } = props;
    const own = isActions(actions) ? { actions } : undefined;
    const data = own ? rest : props;
    const { components = {}, link } = app();
    template ??= compile(source, { components: libraries });
    const view = template.renderView(data, { keep: Object.keys(components), links: link ? "component" : "html" });
    return createElement(BbxView, { view, components, link, ...own });
  };
}
