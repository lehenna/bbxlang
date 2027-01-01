/**
 * Every screen writes its texts once, in English, through `translator()`. Other
 * languages are dictionaries keyed by that text, shared with Sillar UI so its own
 * texts follow the same language.
 */
import { addMessages, translate } from "@sillarui/core";
import { stripBase, url } from "../site";
import { es } from "./es";

export const LANGS = ["en", "es"] as const;
export type Lang = (typeof LANGS)[number];
export const DEFAULT_LANG: Lang = "en";
export const LANG_NAMES: Record<Lang, string> = { en: "English", es: "Español" };

addMessages("es", es);

export type Translate = (text: string, params?: Record<string, string | number>) => string;

export const translator =
  (lang: Lang): Translate =>
  (text, params = {}) =>
    translate(text, lang).replace(/\{(\w+)\}/g, (hole, name: string) => String(params[name] ?? hole));

/** `/docs/` → `/es/docs/` for Spanish, under the site base. Paths start with `/`. */
export function localePath(lang: Lang, path = "/"): string {
  return url(lang === DEFAULT_LANG ? path : `/${lang}${path}`);
}

/** The same page in another language. `pathname` may include the site base. */
export function switchLang(pathname: string, to: Lang): string {
  const bare = stripBase(pathname).replace(/^\/es(?=\/|$)/, "") || "/";
  return localePath(to, bare);
}
