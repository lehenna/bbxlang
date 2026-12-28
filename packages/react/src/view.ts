import { createElement, Fragment, type ComponentType, type ReactNode } from "react";
import type { View, ViewAttrs, ViewElement, ViewHtml, ViewNode, ViewUse } from "@bbxlang/html";
import type { HydrateOptions } from "@bbxlang/html/runtime";
import { BbxActions } from "./actions.js";
import { Html } from "./html.js";
import { camel, toProps } from "./props.js";
import { Tabs, type Part } from "./tabs.js";
import { Countdown, Time } from "./time.js";
import type { BbxHtmlAttributes } from "./types.js";

/** What `link` gets: the attributes of the `<a>`, all of them to be passed on. */
export type BbxLinkProps = BbxHtmlAttributes & { href: string; children?: ReactNode };
export type BbxLink = ComponentType<any>;

export interface BbxViewProps extends HydrateOptions {
  /** From `renderView` of `@bbxlang/html`. */
  view: View;
  /**
   * What your app draws, by name: the same names as in `keep`. Use `BbxComponents`
   * to check their props.
   */
  components?: object;
  /** Draws the links of the view, such as the one of your router. Ask for them with `links: "component"`. */
  link?: BbxLink;
  className?: string;
}

/** The version of the view that this package knows. */
const VERSION = 1;

interface Context {
  components: Record<string, ComponentType<Record<string, unknown>> | undefined>;
  link: BbxLink | undefined;
}

/**
 * Shows a view, in a `<div>`. It has no hooks, so it works in a server component.
 * There, its `actions` are server functions. For those of the browser, put
 * `BbxActions` around it, from a client component.
 */
export function BbxView({ view, components = {}, link, className, actions, locale, onError, onNavigate, onPrefetch }: BbxViewProps): ReactNode {
  if (view.version !== VERSION) warn(`the view is version ${view.version} and this package reads version ${VERSION}: install the same version of @bbxlang/react and @bbxlang/html`);
  const context: Context = { components: components as Context["components"], link };
  const props: { className?: string } = className === undefined ? {} : { className };
  const shown = view.html === undefined ? createElement("div", props, ...nodes(view.children, context)) : createElement(Html, { tag: "div", props, html: view.html });
  const page = !actions && !locale && !onError && !onNavigate && !onPrefetch ? shown : createElement(BbxActions, { actions, locale, onError, onNavigate, onPrefetch, withoutEvent: serverActions(actions) }, shown);
  if (!view.css) return page;
  // React 19 moves it to the head, once for each `href`. React 18 leaves it here.
  const style = createElement("style", { href: `bbx-${view.css.key}`, precedence: "bbx" }, view.css.text);
  return createElement(Fragment, null, style, page);
}

/** The names of those that run on the server. Only a server component can tell. */
function serverActions(actions: HydrateOptions["actions"] = {}): string[] | undefined {
  const names = Object.keys(actions).filter((name) => (actions[name] as { $$typeof?: symbol }).$$typeof === Symbol.for("react.server.reference"));
  return names.length ? names : undefined;
}

const nodes = (list: readonly ViewNode[] | undefined, context: Context): ReactNode[] => (list ?? []).map((node) => draw(node, context));

function draw(node: ViewNode, context: Context): ReactNode {
  if (typeof node === "string") return node;
  if (Array.isArray(node)) return element(node, context);
  if ("use" in node) return use(node, context);
  if ("html" in node) return html(node, context);
  return createElement(Fragment, null, ...nodes((node as { children?: ViewNode[] }).children, context));
}

/** Not `{ key: undefined }`, which would be a key. */
const keyed = (key: unknown): { key?: string } => (key === undefined ? {} : { key: String(key) });

function element([tag, attrs, ...children]: ViewElement, context: Context): ReactNode {
  const props = toProps(tag, attrs);
  const key = keyed(attrs ? attrs.key : undefined);
  switch (tag) {
    case "a":
      return createElement(context.link ?? "a", { ...props, ...key }, ...nodes(children, context));
    case "time":
      if ("data-bbx-format" in props) return createElement(Time, { props, ...key }, ...nodes(children, context));
      if ("data-bbx-countdown" in props) return createElement(Countdown, { props, ...key }, ...nodes(children, context));
      break;
    case "div":
      if ("data-bbx-tabs" in props) return tabs(props, key, children, context);
      break;
    case "textarea":
      return createElement(tag, { ...props, ...key, defaultValue: children.join("") });
    case "select":
      return select(props, key, children, context);
  }
  return createElement(tag, { ...props, ...key }, ...nodes(children, context));
}

function html(node: ViewHtml, context: Context): ReactNode {
  const props = toProps(node.tag, node.attrs);
  const key = keyed(node.key);
  // A link may be a server component, which `Html` could not get.
  if (node.tag === "a" && context.link) return createElement(context.link, { ...props, ...key, dangerouslySetInnerHTML: { __html: node.html } });
  if (node.tag === "time" && "data-bbx-format" in props) return createElement(Time, { props, html: node.html, ...key });
  if (node.tag === "time" && "data-bbx-countdown" in props) return createElement(Countdown, { props, html: node.html, ...key });
  return createElement(Html, { tag: node.tag, props, html: node.html, ...key });
}

function use(node: ViewUse, context: Context): ReactNode {
  const { components } = context;
  const component = Object.hasOwn(components, node.use) ? components[node.use] : undefined;
  const children = nodes(node.children, context);
  if (!component) {
    warn(`"${node.use}" is in \`keep\`, but not in \`components\`: only its content is shown`);
    return createElement(Fragment, keyed(node.key), ...children);
  }
  const props: Record<string, unknown> = {};
  for (const [name, value] of Object.entries(node.props ?? {})) props[camel(name)] = value;
  if (node.attrs) props.html = toProps("", node.attrs);
  return createElement(component, { ...props, ...keyed(node.key) }, ...children);
}

/** React chooses the option from the `<select>`. */
function select(props: object, key: object, children: ViewNode[], context: Context): ReactNode {
  const many = "multiple" in props;
  const all: ViewAttrs[string][] = [];
  const options = children.map((option) => {
    if (!Array.isArray(option) || !option[1] || !option[1].selected) return option;
    const { selected: _, ...attrs } = option[1];
    all.push(attrs.value ?? "");
    return [option[0], attrs, ...option.slice(2)] as ViewElement;
  });
  return createElement("select", { ...props, ...key, ...(all.length ? { defaultValue: many ? all : all[0] } : {}) }, ...nodes(options, context));
}

/** Its header and its panels, for a component that remembers which one is open. */
function tabs(props: object, key: object, children: ViewNode[], context: Context): ReactNode {
  const [list, ...panels] = children;
  const [, attrs, ...buttons] = list as ViewElement;
  return createElement(Tabs, {
    props,
    ...key,
    list: toProps("div", attrs),
    tabs: buttons.map((button) => part(button, context)),
    panels: panels.map((panel) => part(panel, context)),
  });
}

function part(node: ViewNode, context: Context): Part {
  if (Array.isArray(node)) {
    const [tag, attrs, ...children] = node;
    return { ...keyed(attrs ? attrs.key : undefined), props: toProps(tag, attrs), children: createElement(Fragment, null, ...nodes(children, context)) };
  }
  const { tag, attrs, key, html } = node as ViewHtml;
  return { ...keyed(key), props: toProps(tag, attrs), html };
}

const warned = new Set<string>();

/** Once for each message, in development. */
function warn(message: string) {
  if (process.env.NODE_ENV === "production" || warned.has(message)) return;
  warned.add(message);
  console.warn(`[bbxlang] ${message}`);
}
