/** Links used across the site. */
export const REPO = "https://github.com/Lehenna/bbxlang";
export const NPM = "https://www.npmjs.com/package/bbxlang";
export const CRATE = "https://crates.io/crates/bbxlang";

/**
 * The path the site is served under, without a trailing slash: "" at a domain
 * root, "/bbxlang" on GitHub Pages (`base` in astro.config.mjs).
 */
export const BASE = import.meta.env.BASE_URL.replace(/\/+$/, "");

/** `/docs/` → `/bbxlang/docs/`. Paths start with `/`. */
export const url = (path: string): string => `${BASE}${path}`;

/** The same path without the base, for code that reasons about site paths. */
export const stripBase = (pathname: string): string =>
  BASE && pathname.startsWith(BASE) ? pathname.slice(BASE.length) || "/" : pathname;

/** Adds the base to root-relative links and media (`href="/…"`, `src="/…"`) in rendered HTML. */
export const withBase = (html: string): string =>
  BASE ? html.replace(/\b(href|src|poster)="\/(?!\/)/g, `$1="${BASE}/`) : html;
