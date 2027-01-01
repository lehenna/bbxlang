import { hydrate } from "@bbxlang/html/runtime";
import bbxCss from "@bbxlang/html/bbxlang.css?raw";
import { useEffect, useRef } from "react";

// The default bbxlang theme, scoped to the shadow root; it follows the site theme.
const themeCss =
  bbxCss.replace(/@media \(prefers-color-scheme: dark\)\s*\{\s*:root\s*\{[^}]*\}\s*\}/, "").replace(/:root/g, ":host") +
  `
:host {
  display: block;
  min-height: 100%;
  padding: clamp(20px, 4vw, 40px);
  box-sizing: border-box;
  font: 15px/1.6 "Plus Jakarta Sans Variable", ui-sans-serif, system-ui, sans-serif;
  color: var(--bbx-fg);
  background: var(--bbx-bg);
  /* Site tokens inherit into the shadow root, so the preview follows the theme. */
  --bbx-primary: var(--accent);
  --bbx-fg: var(--fg);
  --bbx-bg: var(--surface);
  --bbx-surface: var(--bg-2);
  --bbx-border: var(--line);
  --bbx-muted: var(--muted);
  --bbx-font-mono: "JetBrains Mono Variable", ui-monospace, monospace;
  --bbx-radius: 12px;
  transition: background-color .3s, color .3s;
}
.bbx-button--primary { color: var(--on-accent); }
.bbx-card__image { aspect-ratio: 5 / 3; object-fit: cover; }
video, iframe { max-width: 100%; }
.root > :first-child { margin-top: 0; }
.root > :last-child { margin-bottom: 0; }
h1, h2, h3 { letter-spacing: -0.02em; }
img { max-width: 100%; }
`;

interface Props {
  html: string;
  /** Of its `[style]`s. */
  css: string;
  theme: "light" | "dark";
  onAction: (name: string, value: unknown) => void;
}

export function Preview({ html, css, theme, onAction }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const root = useRef<HTMLDivElement | null>(null);
  const cb = useRef(onAction);
  cb.current = onAction;

  useEffect(() => {
    const shadow = host.current!.shadowRoot ?? host.current!.attachShadow({ mode: "open" });
    const style = document.createElement("style");
    style.textContent = themeCss;
    const div = document.createElement("div");
    div.className = "root";
    shadow.replaceChildren(style, div);
    root.current = div;

    // Every action exists: it is logged instead of run.
    const actions = new Proxy({} as Record<string, (v: unknown) => void>, {
      get: (_t, name) => (typeof name === "string" ? (value: unknown) => cb.current(name, value) : undefined),
    });
    const undo = hydrate(shadow, { actions, locale: document.documentElement.lang, onError: (e) => console.warn(e) });

    // Links open in a new tab instead of leaving the playground.
    const onClick = (e: Event) => {
      const a = (e.target as Element | null)?.closest?.("a[href]") as HTMLAnchorElement | null;
      if (!a) return;
      e.preventDefault();
      window.open(a.href, "_blank", "noopener,noreferrer");
    };
    shadow.addEventListener("click", onClick);
    return () => {
      undo();
      shadow.removeEventListener("click", onClick);
    };
  }, []);

  useEffect(() => {
    if (root.current) root.current.innerHTML = (css && `<style>${css}</style>`) + html;
  }, [html, css]);

  return <div ref={host} className="pg-preview" data-theme={theme} />;
}
