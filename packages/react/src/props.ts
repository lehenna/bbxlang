import type { ViewAttrs } from "@bbxlang/html";
import type { BbxHtmlAttributes } from "./types.js";

/** HTML attributes that React calls something else. The rest are the same. */
const NAMES: Record<string, string> = {
  class: "className",
  for: "htmlFor",
  colspan: "colSpan",
  rowspan: "rowSpan",
  datetime: "dateTime",
  allowfullscreen: "allowFullScreen",
  referrerpolicy: "referrerPolicy",
  playsinline: "playsInline",
  tabindex: "tabIndex",
  "stroke-width": "strokeWidth",
  "stroke-linecap": "strokeLinecap",
  "stroke-linejoin": "strokeLinejoin",
};

/** `site-name` → `siteName`. */
export const camel = (name: string): string => name.replace(/-+(.)/g, (_, letter: string) => letter.toUpperCase());

/** Declarations of a `style` attribute, for React. */
function style(css: string): Record<string, string> {
  const styles: Record<string, string> = {};
  // A `;` or a `:` inside of parentheses or quotes is part of the value.
  for (const [, name, value] of css.matchAll(/([\w-]+)\s*:\s*((?:\([^)]*\)|"[^"]*"|'[^']*'|[^;"'(])+)/g)) {
    styles[name!.startsWith("--") ? name! : camel(name!)] = value!.trim();
  }
  return styles;
}

/**
 * Attributes of the view → props of React. Fields are uncontrolled: what the reader
 * writes stays when the view changes. A view never has event handlers, and they
 * are not set if it comes from somewhere else.
 */
export function toProps(tag: string, attrs: ViewAttrs | 0 | undefined): BbxHtmlAttributes {
  const props: Record<string, unknown> = {};
  if (!attrs) return props;
  for (const [name, value] of Object.entries(attrs)) {
    if (/^on/i.test(name) || name === "key") continue;
    if (name === "style") props.style = style(String(value));
    else if (name === "checked") props.defaultChecked = true;
    else if (name === "value" && tag === "input" && attrs.type !== "checkbox" && attrs.type !== "radio") props.defaultValue = value;
    else props[NAMES[name] ?? name] = value === true && name.includes("-") ? "" : value;
  }
  return props;
}
