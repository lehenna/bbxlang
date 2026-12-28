/** Single-pass highlighter for the rendered HTML tab. */
const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const span = (cls: string, s: string) => `<span class="${cls}">${esc(s)}</span>`;

export function highlightHtml(src: string): string {
  let out = "";
  let last = 0;
  for (const m of src.matchAll(/<(\/?)([a-z0-9]+)([^>]*)>/gi)) {
    out += esc(src.slice(last, m.index));
    last = m.index! + m[0].length;
    let attrs = "";
    let rest = m[3];
    const selfClose = rest.endsWith("/");
    if (selfClose) rest = rest.slice(0, -1);
    for (const a of rest.matchAll(/(\s+)([^\s=]+)(?:=("[^"]*"|'[^']*'|\S+))?/g)) {
      attrs += a[1] + span("tk-attr", a[2]) + (a[3] !== undefined ? span("tk-p", "=") + span("tk-str", a[3]) : "");
    }
    out += span("tk-p", "<" + m[1]) + span("tk-tag", m[2]) + attrs + span("tk-p", (selfClose ? "/" : "") + ">");
  }
  return out + esc(src.slice(last));
}

