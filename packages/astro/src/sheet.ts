import { createComponent, maybeRenderHead, render, renderComponent, unescapeHTML } from "astro/runtime/server/index.js";
import { compile, type RenderOptions, type Template, type ViewAttrs, type ViewNode } from "@bbxlang/html";

/** The language of the built-in texts, and your own ones. */
export type BbxTexts = Pick<RenderOptions, "lang" | "messages">;

/** What `bbx-components.ts` exports. Its `lang` and `messages` are those of every document. */
export interface BbxApp extends BbxTexts {
  /** What your app draws, by name: Astro components, or those of a framework of your site. */
  components?: object;
  /** Draws the links. It gets the attributes of the `<a>`. */
  link?: unknown;
}

export interface SheetOptions {
  /** Component libraries, by file name. */
  libraries?: Record<string, string>;
  /** A function, so that a component of the app can itself import a `.bbx`. */
  app?: () => BbxApp;
  /** Drawn after a document that needs the script of `@bbxlang/html/runtime`. */
  runtime?: unknown;
}

const VOID = new Set(["area", "br", "col", "embed", "hr", "img", "input", "link", "source", "track", "wbr"]);
const ESCAPES: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };
const escape = (text: string) => text.replace(/[&<>"]/g, (char) => ESCAPES[char]!);

/** `site-name` → `siteName`. */
const camel = (name: string) => name.replace(/-+(.)/g, (_, letter: string) => letter.toUpperCase());

/** Without `key`, which is for frameworks that compare views. */
function clean(attrs: ViewAttrs | 0 | undefined): ViewAttrs {
  const { key: _, ...rest } = attrs || {};
  return rest;
}

function open(tag: string, attrs: ViewAttrs | 0 | undefined): string {
  let html = `<${tag}`;
  for (const [name, value] of Object.entries(clean(attrs))) html += value === true ? ` ${name}` : ` ${name}="${escape(value)}"`;
  return `${html}>`;
}

/** The styles that each page already has. */
const styled = new WeakMap<object, Set<string>>();

/** What `hydrate` works on. */
const LIVE = /\sdata-bbx-(?:action|tabs|opens|copy|format|countdown)\b/;

/** Astro draws on the server, and a function cannot go from there to the browser. */
function noFunctions(actions: unknown) {
  if (actions && typeof actions === "object" && Object.values(actions).some((action) => typeof action === "function"))
    throw new Error("[bbxlang] In Astro, the actions of a document go in a <script> of the page, with `hydrate`: https://bbxlang.lehenna.com/docs/astro/");
}

/** `bbx` is the texts of one use, and any other value is data with that name. */
function isTexts(value: unknown): value is BbxTexts {
  if (!value || typeof value !== "object") return false;
  const names = Object.keys(value);
  return names.length > 0 && names.every((name) => name === "lang" || name === "messages");
}

/**
 * A document as an Astro component: its props are its data. `bbx` sets the language of
 * its built-in texts: `bbx={{ lang: Astro.currentLocale }}`. Importing a `.bbx` calls this.
 */
export function createSheet(source: string, { libraries, app = () => ({}), runtime }: SheetOptions = {}) {
  /** One for each language. */
  const templates = new Map<string, Template>();
  return createComponent((result: any, props: Record<string, unknown>) => {
    noFunctions(props.actions);
    const data = { ...props };
    const here = isTexts(data.bbx) ? data.bbx : undefined;
    if (here) delete data.bbx;
    const { components = {}, link, lang, messages } = app();
    const texts: BbxTexts = { ...(lang && { lang }), ...(messages && { messages }), ...here };
    const key = JSON.stringify(texts);
    const template = templates.get(key) ?? compile(source, { components: libraries, ...texts });
    templates.set(key, template);
    const view = template.renderView(data, { keep: Object.keys(components), links: link ? "component" : "html" });

    /** Text and components, in order: HTML goes together, as most of a document is. */
    const parts: unknown[] = [];
    let html = "";
    let live = false;
    const flush = () => {
      live ||= LIVE.test(html);
      if (html) parts.push(unescapeHTML(html));
      html = "";
    };
    const component = (name: string, Component: unknown, props: object, children: () => void) => {
      flush();
      const outside = parts.splice(0);
      children();
      flush();
      const inside = parts.splice(0);
      parts.push(...outside, renderComponent(result, name, Component as never, props, { default: () => inside as never }));
    };
    const draw = (node: ViewNode): void => {
      if (typeof node === "string") html += escape(node);
      else if (Array.isArray(node)) {
        const [tag, attrs, ...children] = node;
        if (tag === "a" && link) return component("link", link, clean(attrs), () => children.forEach(draw));
        html += open(tag, attrs);
        children.forEach(draw);
        if (!VOID.has(tag)) html += `</${tag}>`;
      } else if ("use" in node) {
        const children = () => (node.children ?? []).forEach(draw);
        const props: Record<string, unknown> = {};
        for (const [name, value] of Object.entries(node.props ?? {})) props[camel(name)] = value;
        if (node.attrs) {
          props.html = clean(node.attrs);
          live ||= LIVE.test(open("", node.attrs));
        }
        component(node.use, (components as Record<string, unknown>)[node.use], props, children);
      } else if (node.tag === "a" && link) component("link", link, clean(node.attrs), () => (html += node.html));
      else html += `${open(node.tag, node.attrs)}${node.html}</${node.tag}>`;
    };

    if (view.css) {
      const keys = styled.get(result) ?? new Set();
      styled.set(result, keys);
      if (!keys.has(view.css.key)) html += `<style>${view.css.text}</style>`;
      keys.add(view.css.key);
    }
    if (view.html !== undefined) html += view.html;
    else view.children.forEach(draw);
    flush();
    return render`${maybeRenderHead()}${parts}${live && runtime ? renderComponent(result, "Runtime", runtime as never, {}) : ""}`;
  });
}
