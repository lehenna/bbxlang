/**
 * Highlighting for static code blocks (build time). bbxlang uses the engine's
 * own highlighter (`bbx-hl-*` classes); other languages get a light pass
 * (`tk-*` classes).
 */
import { highlight as bbxHighlight } from "@bbxlang/html";

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const span = (cls: string, s: string) => `<span class="${cls}">${esc(s)}</span>`;

/** bbxlang source as highlighted HTML. */
export const highlight = (src: string): string => bbxHighlight(src);

const KEYWORDS =
  /\b(import|from|export|const|let|var|await|async|function|return|if|else|new|fn|use|pub|mut|impl|match|for|in|of|type|interface|true|false|null|undefined)\b/g;

/** Light highlighting for JS/TS, Rust, shell, TOML and JSON snippets. */
export function highlightCode(src: string, lang = ""): string {
  if (lang === "bbx" || lang === "bbxlang") return highlight(src);
  // Tokenize strings and comments first so keywords inside them stay untouched.
  const re = /("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`[^`]*`)|(\/\/[^\n]*|(?:^|\s)#[^\n]*)/gm;
  let out = "";
  let last = 0;
  const plain = (s: string) => esc(s).replace(KEYWORDS, '<span class="tk-kw">$1</span>');
  for (const m of src.matchAll(re)) {
    out += plain(src.slice(last, m.index));
    if (m[1]) out += span("tk-str", m[1]);
    else if (lang === "json" || lang === "") out += plain(m[2]);
    else out += span("tk-com", m[2]);
    last = m.index! + m[0].length;
  }
  return out + plain(src.slice(last));
}
