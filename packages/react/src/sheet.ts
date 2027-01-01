import { createElement, type ReactNode } from "react";
import { compile, type RenderOptions, type Template } from "@bbxlang/html";
import type { Action } from "@bbxlang/html/runtime";
import { BbxView, type BbxLink } from "./view.js";

/** The language of the built-in texts, and your own ones. */
export type BbxTexts = Pick<RenderOptions, "lang" | "messages">;

/** What `bbx-components.tsx` exports. Its `lang` and `messages` are those of every document. */
export interface BbxApp extends BbxTexts {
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

/** `bbx` is the texts of one use, and any other value is data with that name. */
function isTexts(value: unknown): value is BbxTexts {
  if (!value || typeof value !== "object") return false;
  const names = Object.keys(value);
  return names.length > 0 && names.every((name) => name === "lang" || name === "messages");
}

/**
 * A document as a component: its props are its data, and `actions`, what its buttons
 * and forms do. It has no hooks, so it is a server component unless a client one
 * imports it: there, its actions are server functions. `bbx` sets the language of its
 * built-in texts: `bbx={{ lang: "es" }}`. Importing a `.bbx` calls this.
 */
export function createSheet(source: string, { libraries, app = () => ({}) }: SheetOptions = {}) {
  /** One for each language. */
  const templates = new Map<string, Template>();
  return function Sheet(props: Record<string, unknown>): ReactNode {
    const data = { ...props };
    const own = isActions(data.actions) ? { actions: data.actions } : undefined;
    if (own) delete data.actions;
    const here = isTexts(data.bbx) ? data.bbx : undefined;
    if (here) delete data.bbx;
    const { components = {}, link, lang, messages } = app();
    const texts: BbxTexts = { ...(lang && { lang }), ...(messages && { messages }), ...here };
    const key = JSON.stringify(texts);
    const template = templates.get(key) ?? compile(source, { components: libraries, ...texts });
    templates.set(key, template);
    const view = template.renderView(data, { keep: Object.keys(components), links: link ? "component" : "html" });
    return createElement(BbxView, { view, components, link, ...own });
  };
}
