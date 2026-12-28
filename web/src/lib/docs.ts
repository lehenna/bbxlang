/**
 * The documentation is written in bbxlang itself (src/docs/<lang>/*.bbx) and
 * rendered at build time by the real engine. A little post-processing adds:
 * - syntax highlighting and a copy button to [code=…] blocks;
 * - live examples: [code=bbx-live] shows the code and, under it, its rendered result;
 * - ids and anchors on headings, and the "On this page" table of contents;
 * - props tables: a line [!-- props: name --] becomes the table of that
 *   component's attributes, generated from the catalog, so it never drifts.
 */
import { components, lint } from "bbxlang";
import { css, render, slots as slotsOf } from "@bbxlang/html";
import type { ComponentInfo } from "bbxlang";
import type { Lang } from "../i18n/ui";
import { highlightCode } from "./highlight";
import { iconSvg } from "./icons";
import { withBase } from "../site";
import iconSource from "../../../crates/bbxlang/src/icons.rs?raw";

const sources = import.meta.glob<string>("../docs/*/*.bbx", { query: "?raw", import: "default", eager: true });

/** Data available to every live example in the docs. */
export function sampleData(lang: Lang) {
  const es = lang === "es";
  return {
    user: { name: "Ada", isAdmin: true, isMember: true, nickname: "", banned: false },
    cart: { count: 3, total: 54, items: [{ title: es ? "Cuaderno" : "Notebook" }] },
    products: [
      { id: 1, name: es ? "Cuaderno" : "Notebook", price: 12, stock: 8, image: "/demo/notebook.svg", description: es ? "A5, hojas punteadas." : "A5, dotted pages." },
      { id: 2, name: es ? "Lámpara de escritorio" : "Desk lamp", price: 39, stock: 0, image: "/demo/lamp.svg", description: es ? "Luz cálida, brazo ajustable." : "Warm light, adjustable arm." },
      { id: 3, name: es ? "Auriculares" : "Headphones", price: 59, stock: 3, image: "/demo/headphones.svg", description: es ? "Inalámbricos, 30 h de batería." : "Wireless, 30 hours of battery." },
    ],
    tasks: es ? ["Analizar", "Validar", "Renderizar"] : ["Parse", "Check", "Render"],
    tags: ["rust", "wasm", "bbcode"],
    page: { page: 3, pages: 12 },
    teams: [
      { id: 1, rank: 1, name: "Northwind", image: "/demo/notebook.svg", href: "#northwind", played: 6, wins: 5, points: 15, country: "MX" },
      { id: 2, rank: 2, name: "Blue Comets", image: "/demo/headphones.svg", href: "#comets", played: 6, wins: 4, points: 12, country: "ES" },
      { id: 3, rank: 3, name: "Paper Tigers", image: "/demo/lamp.svg", href: "#tigers", played: 6, wins: 2, points: 6, country: "AR" },
      { id: 4, rank: 4, name: "Night Owls", played: 6, wins: 1, points: 3, country: "CL" },
    ],
    me: { teamId: 2 },
    matches: [
      { a: "Northwind", b: "Night Owls", aScore: 5, bScore: 1, winner: "a", round: es ? "Semifinal" : "Semifinal" },
      { a: "Blue Comets", b: "Paper Tigers", aScore: 3, bScore: 5, winner: "b", round: es ? "Semifinal" : "Semifinal" },
    ],
    visits: [
      { label: es ? "Lun" : "Mon", value: 12 },
      { label: es ? "Mar" : "Tue", value: 19 },
      { label: es ? "Mié" : "Wed", value: 9 },
      { label: es ? "Jue" : "Thu", value: 24 },
      { label: es ? "Vie" : "Fri", value: 17 },
    ],
    when: { at: "2026-12-21T18:00:00Z", label: es ? "21 dic 2026, 18:00 UTC" : "Dec 21, 2026, 18:00 UTC" },
    empty: [],
    evil: '<img src=x onerror="alert(1)">',
  };
}

export interface Heading {
  id: string;
  text: string;
  level: 2 | 3;
}

const unescape = (s: string) =>
  s.replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&#x27;/g, "'").replace(/&amp;/g, "&");
const stripTags = (s: string) => s.replace(/<[^>]+>/g, "");
const slugify = (s: string) =>
  s
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");

const ICONS = /^\[!-- icons --\]\r?$/gm;

/** Every icon with its name. The list is the one of the crate. */
function iconsTable(): string {
  const names = [...iconSource.matchAll(/^ {4}"([a-z0-9-]+)",$/gm)].map((m) => m[1]);
  if (names.length < 100) throw new Error("[!-- icons --]: no icons in icons.rs");
  return `[items variant=cards cols=4]${names.map((name) => `[item icon=${name}][icode]${name}[/icode][/item]`).join("")}[/items]`;
}

const PROPS = /^\[!-- props: ([a-z*-]+) --\]\r?$/gm;

/** Plain catalog text as bbxlang: `code` becomes [icode], brackets are escaped. */
function catalogText(text: string): string {
  return text
    .split("`")
    .map((part, i) => (i % 2 ? `[icode]${part}[/icode]` : part.replace(/\[/g, "[[").replace(/\]/g, "]]")))
    .join("");
}

/** The attributes of a component as a bbxlang table, from the catalog. */
export function propsTable(name: string, lang: Lang): string {
  const component = (components as ComponentInfo[]).find((c) => c.name === name);
  if (!component) throw new Error(`[!-- props: ${name} --]: no component named ${name}`);
  const es = lang === "es";
  const type = (t: ComponentInfo["attrs"][number]["type"]) =>
    t.kind === "enum" ? (t.values ?? []).map((v) => `[icode]${v}[/icode]`).join(" ") : t.kind;
  const rows = component.attrs.map(
    (a) =>
      `  [tr][td][icode]${a.name}[/icode]${a.required ? " *" : ""}[/td][td]${type(a.type)}[/td][td]${a.default === undefined ? "" : `[icode]${a.default}[/icode]`}[/td][td]${catalogText(a.doc)}[/td][/tr]`,
  );
  const head = es ? ["Atributo", "Tipo", "Por defecto", "Descripción"] : ["Attribute", "Type", "Default", "Description"];
  const table = rows.length
    ? `[table]\n  [tr]${head.map((h) => `[th]${h}[/th]`).join("")}[/tr]\n${rows.join("\n")}\n[/table]`
    : `[p]${es ? "Sin atributos propios." : "No attributes of its own."}[/p]`;
  const required = rows.some((r) => r.includes(" *[/td]")) ? (es ? " [small]* obligatorio[/small]" : " [small]* required[/small]") : "";
  const names = slotsOf[component.name] ?? [];
  const slots = names.length
    ? `\n[p][small]${es ? "Slots para [icode]classes[/icode]" : "Slots for [icode]classes[/icode]"}: ${names.map((s) => `[icode]${s}[/icode]`).join(" ")}[/small]${required}[/p]`
    : required ? `\n[p]${required}[/p]` : "";
  return table + slots;
}

export function docSource(lang: Lang, slug: string): string {
  const src = sources[`../docs/${lang}/${slug || "index"}.bbx`];
  if (src === undefined) throw new Error(`Missing doc: src/docs/${lang}/${slug || "index"}.bbx`);
  return src;
}

/** With the CSS of its `[style]`s, if it has some. */
function styled(code: string, data: unknown): string {
  const styles = css(code);
  return (styles && `<style>${styles}</style>`) + render(code, data);
}

export function renderDoc(lang: Lang, slug: string, labels: { result: string; copy: string }) {
  const source = docSource(lang, slug).replace(PROPS, (_m, name: string) => propsTable(name, lang)).replace(ICONS, iconsTable);
  const data = sampleData(lang);

  // Docs must stay clean: fail the build on errors, so a typo never ships.
  const errors = lint(source, { data }).filter((d) => d.severity === "error");
  if (errors.length) {
    const e = errors[0];
    throw new Error(`src/docs/${lang}/${slug || "index"}.bbx:${e.range.start.line}:${e.range.start.column} ${e.message} [${e.code}]`);
  }

  let html = render(source, data);

  // Headings (before live examples are inserted, so their headings stay out of the TOC).
  const toc: Heading[] = [];
  const used = new Set<string>();
  html = html.replace(/<h([23])((?: [^>]*)?)>([\s\S]*?)<\/h\1>/g, (_m, lvl: string, attrs: string, inner: string) => {
    const text = unescape(stripTags(inner)).trim();
    let id = /id="([^"]+)"/.exec(attrs)?.[1] ?? slugify(text);
    if (!/id="/.test(attrs)) {
      let n = 2;
      const base = id;
      while (used.has(id)) id = `${base}-${n++}`;
      attrs += ` id="${id}"`;
    }
    used.add(id);
    toc.push({ id, text, level: Number(lvl) as 2 | 3 });
    return `<h${lvl}${attrs}><a class="anchor" href="#${id}" aria-hidden="true" tabindex="-1">#</a>${inner}</h${lvl}>`;
  });

  // Code blocks.
  html = html.replace(/<pre class="bbx-code"><code(?: class="language-([\w-]+)")?>([\s\S]*?)<\/code><\/pre>/g, (_m, lang: string | undefined, body: string) => {
    // [code=bbx] arrives highlighted by the engine: keep only the text.
    const code = unescape(body.replace(/<[^>]+>/g, "")).replace(/^\n+|\s+$/g, "");
    const live = lang?.endsWith("-live");
    const kind = (lang ?? "").replace(/-live$/, "");
    const block =
      `<div class="code${live ? " code-live" : ""}">` +
      (kind ? `<span class="code-lang">${kind}</span>` : "") +
      `<button class="code-copy" type="button" data-copy-from aria-label="${labels.copy}" title="${labels.copy}">${iconSvg("copy")}</button>` +
      `<pre><code>${highlightCode(code, kind)}</code></pre></div>`;
    if (!live) return block;
    return (
      `<figure class="live">${block}<div class="live-out"><span class="live-label">${iconSvg("eye")}${labels.result}</span>` +
      `<div class="bbx-frame live-frame">${styled(code, data)}</div></div></figure>`
    );
  });

  return { html: withBase(html), toc };
}
