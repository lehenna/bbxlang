import { setDiagnostics, type Diagnostic as CmDiagnostic } from "@codemirror/lint";
import type { Text } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import type { ComponentInfo, Diagnostic } from "bbxlang";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Dict, Lang } from "../i18n/ui";
import { highlightHtml } from "./html";
import { baseExtensions, bbxExtensions, jsonExtensions } from "./cm";
import { Editor } from "./Editor";
import { example } from "./example";
import { Icon } from "./icons";
import { Preview } from "./Preview";
import { encode, load, save } from "./share";
import "./playground.css";

type Bbx = typeof import("@bbxlang/html/editor");
type LeftTab = "template" | "data";
type RightTab = "preview" | "html" | "problems";
type Mobile = "template" | "data" | "preview" | "problems";
type Theme = "light" | "dark";

interface Props {
  lang: Lang;
  t: Dict["playground"];
  nav: Dict["nav"];
  links: { home: string; docs: string; other: string; otherLang: string; repo: string };
  logo: { w: number; h: number; d: string };
}

interface ActionLog {
  id: number;
  name: string;
  value: string;
}

// ── Helpers ─────────────────────────────────────────────────────────────────
/** bbxlang spans are UTF-8 byte offsets; CodeMirror wants UTF-16 indexes. */
function byteToIndex(s: string, byte: number): number {
  let bytes = 0;
  for (let i = 0; i < s.length; i++) {
    if (bytes >= byte) return i;
    const c = s.codePointAt(i)!;
    bytes += c < 0x80 ? 1 : c < 0x800 ? 2 : c < 0x10000 ? 3 : 4;
    if (c > 0xffff) i++;
  }
  return s.length;
}

function posOf(doc: Text, p: { line: number; column: number }) {
  const line = doc.line(Math.min(Math.max(p.line, 1), doc.lines));
  return Math.min(line.from + Math.max(p.column - 1, 0), line.to);
}

function applyFix(view: EditorView, d: Diagnostic) {
  if (!d.fix) return;
  const src = view.state.doc.toString();
  view.dispatch({
    changes: d.fix.edits.map((e) => ({ from: byteToIndex(src, e.span.start), to: byteToIndex(src, e.span.end), insert: e.text })),
  });
}

function useMedia(query: string) {
  const [match, setMatch] = useState(() => matchMedia(query).matches);
  useEffect(() => {
    const m = matchMedia(query);
    const on = () => setMatch(m.matches);
    m.addEventListener("change", on);
    return () => m.removeEventListener("change", on);
  }, [query]);
  return match;
}

/** The site theme (html[data-theme]), shared with the landing and the docs. */
function useSiteTheme(): [Theme, () => void] {
  const read = () => (document.documentElement.dataset.theme === "dark" ? "dark" : "light");
  const [theme, setTheme] = useState<Theme>(read);
  useEffect(() => {
    const on = () => setTheme(read());
    addEventListener("bbx-theme", on);
    return () => removeEventListener("bbx-theme", on);
  }, []);
  const toggle = useCallback(() => {
    const next = read() === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    try {
      localStorage.setItem("bbx-theme", next);
    } catch {
      /* storage disabled */
    }
    setTheme(next);
  }, []);
  return [theme, toggle];
}

function formatTime(ms: number) {
  return ms < 1 ? `${Math.max(1, Math.round(ms * 1000))} µs` : `${ms.toFixed(1)} ms`;
}

// ── Component ───────────────────────────────────────────────────────────────
export default function Playground({ lang, t, nav, links, logo }: Props) {
  const initial = example[lang];
  const [bbxlang, setBbx] = useState<Bbx | null>(null);
  const [source, setSource] = useState("");
  const [dataText, setDataText] = useState("");
  const [left, setLeft] = useState<LeftTab>("template");
  const [right, setRight] = useState<RightTab>("preview");
  const [mobile, setMobile] = useState<Mobile>("template");
  const [theme, toggleTheme] = useSiteTheme();
  const [split, setSplit] = useState(() => Number(localStorage.getItem("bbx-split")) || 0.5);
  const [cursor, setCursor] = useState({ line: 1, col: 1 });
  const [toast, setToast] = useState<string | null>(null);
  const [logs, setLogs] = useState<ActionLog[]>([]);
  const isMobile = useMedia("(max-width: 800px)");

  const views = useRef<{ template?: EditorView; data?: EditorView }>({});
  const dataRef = useRef<unknown>({});
  const componentsRef = useRef<ComponentInfo[]>([]);
  const toastTimer = useRef<number>(0);
  const logId = useRef(0);

  // Load the engine (lazy WebAssembly) and the saved or shared state.
  useEffect(() => {
    Promise.all([import("@bbxlang/html/editor"), load(lang)]).then(([mod, state]) => {
      componentsRef.current = mod.components;
      setSource(state?.source ?? initial.source);
      setDataText(state?.data ?? initial.data);
      setBbx(mod);
    });
  }, [lang, initial]);

  const flash = useCallback((msg: string) => {
    setToast(msg);
    clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2200);
  }, []);

  // ── Compile ─────────────────────────────────────────────────────────────
  const result = useMemo(() => {
    if (!bbxlang) return null;
    let data: unknown = dataRef.current;
    let dataError: string | null = null;
    try {
      data = dataText.trim() ? JSON.parse(dataText) : {};
      dataRef.current = data;
    } catch (e) {
      dataError = (e as Error).message;
    }
    const t0 = performance.now();
    const html = bbxlang.render(source, data);
    const css = bbxlang.css(source);
    const ms = performance.now() - t0;
    const diags = bbxlang.lint(source, { data });
    return { html, css, ms, diags, dataError };
  }, [bbxlang, source, dataText]);

  const counts = useMemo(() => {
    const c = { error: 0, warning: 0, info: 0 };
    for (const d of result?.diags ?? []) c[d.severity === "error" ? "error" : d.severity === "warning" ? "warning" : "info"]++;
    if (result?.dataError) c.error++;
    return c;
  }, [result]);
  const problemCount = counts.error + counts.warning + counts.info;
  const fixable = result?.diags.some((d) => d.fix) ?? false;
  const changed = source !== initial.source || dataText !== initial.data;

  // Push diagnostics into the editor.
  useEffect(() => {
    const view = views.current.template;
    if (!view || !result) return;
    const doc = view.state.doc;
    const cm: CmDiagnostic[] = result.diags.map((d) => {
      const from = posOf(doc, d.range.start);
      const to = Math.max(from, posOf(doc, d.range.end));
      return {
        from,
        to,
        severity: d.severity === "hint" ? "hint" : d.severity,
        message: d.hint ? `${d.message} — ${d.hint}` : d.message,
        source: d.code,
        actions: d.fix ? [{ name: d.fix.message, apply: (v) => applyFix(v, d) }] : [],
      };
    });
    view.dispatch(setDiagnostics(view.state, cm));
  }, [result]);

  // Persist locally. Editing a shared link drops its now-stale hash.
  const loaded = useRef<string | null>(null);
  useEffect(() => {
    if (!bbxlang) return;
    const key = source + "\u0000" + dataText;
    if (loaded.current === null) loaded.current = key;
    else if (key !== loaded.current && location.hash) history.replaceState(null, "", location.pathname + location.search);
    const timer = setTimeout(() => save(lang, { source, data: dataText }), 400);
    return () => clearTimeout(timer);
  }, [bbxlang, source, dataText, lang]);

  // ── Commands ────────────────────────────────────────────────────────────
  const onFormat = useCallback(() => {
    if (!bbxlang) return;
    const onData = isMobile ? mobile === "data" : left === "data";
    if (onData) {
      try {
        setDataText(JSON.stringify(JSON.parse(dataText), null, 2) + "\n");
        flash(t.toast.dataFormatted);
      } catch {
        flash(t.toast.fixJson);
      }
      return;
    }
    try {
      const out = bbxlang.format(source);
      if (out === source) flash(t.toast.already);
      else {
        setSource(out);
        flash(t.toast.formatted);
      }
    } catch {
      flash(t.toast.fixSyntax);
    }
  }, [bbxlang, source, dataText, left, mobile, isMobile, flash, t]);

  const onFixAll = useCallback(() => {
    if (!bbxlang) return;
    const out = bbxlang.fix(source, { data: dataRef.current });
    setSource(out);
    flash(out === source ? t.toast.nothing : t.toast.fixed);
  }, [bbxlang, source, flash, t]);

  const onReset = useCallback(() => {
    loaded.current = null;
    setSource(initial.source);
    setDataText(initial.data);
    setLogs([]);
    history.replaceState(null, "", location.pathname);
    flash(t.toast.reset);
  }, [initial, flash, t]);

  const onShare = useCallback(async () => {
    const hash = await encode({ source, data: dataText });
    history.replaceState(null, "", `#code=${hash}`);
    try {
      await navigator.clipboard.writeText(location.href);
      flash(t.toast.linkCopied);
    } catch {
      flash(t.toast.linkReady);
    }
  }, [source, dataText, flash, t]);

  const goTo = (d: Diagnostic) => {
    const view = views.current.template;
    if (!view) return;
    setLeft("template");
    if (isMobile) setMobile("template");
    const pos = posOf(view.state.doc, d.range.start);
    requestAnimationFrame(() => {
      view.dispatch({ selection: { anchor: pos }, scrollIntoView: true });
      view.focus();
    });
  };

  const onAction = useCallback((name: string, value: unknown) => {
    const id = ++logId.current;
    const shown = value === undefined ? "" : JSON.stringify(value);
    setLogs((l) => [...l.slice(-3), { id, name, value: shown }]);
    setTimeout(() => setLogs((l) => l.filter((x) => x.id !== id)), 3600);
  }, []);

  // ⌘S / Ctrl+S formats.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        onFormat();
      }
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, [onFormat]);

  // ── Split drag ──────────────────────────────────────────────────────────
  const body = useRef<HTMLDivElement>(null);
  const onDrag = (e: React.PointerEvent) => {
    e.preventDefault();
    const rect = body.current!.getBoundingClientRect();
    const move = (ev: PointerEvent) => setSplit(Math.min(0.78, Math.max(0.22, (ev.clientX - rect.left) / rect.width)));
    const up = () => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", up);
      document.body.classList.remove("pg-dragging");
      setSplit((r) => (localStorage.setItem("bbx-split", String(r)), r));
    };
    document.body.classList.add("pg-dragging");
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
  };

  // ── Extensions (stable) ─────────────────────────────────────────────────
  const bbxExt = useMemo(() => [...baseExtensions(), ...bbxExtensions(() => componentsRef.current, () => dataRef.current)], []);
  const jsonExt = useMemo(() => [...baseExtensions(), ...jsonExtensions()], []);

  // ── Layout ──────────────────────────────────────────────────────────────
  const showLeft = !isMobile || mobile === "template" || mobile === "data";
  const leftTab: LeftTab = isMobile ? (mobile === "data" ? "data" : "template") : left;
  const rightTab: RightTab = isMobile ? (mobile === "problems" ? "problems" : right === "html" && mobile === "preview" ? "html" : "preview") : right;

  const problems = (
    <div className="pg-problems">
      {result?.dataError && (
        <button className="pg-problem" onClick={() => (isMobile ? setMobile("data") : setLeft("data"))}>
          <span className="pg-sev error" />
          <span className="pg-problem-main">
            <span className="pg-problem-msg">{t.invalidJson}</span>
            <span className="pg-problem-hint">{result.dataError}</span>
          </span>
          <span className="pg-problem-meta">data.json</span>
        </button>
      )}
      {result?.diags.map((d, i) => (
        <div className="pg-problem" key={i} role="button" tabIndex={0} onClick={() => goTo(d)} onKeyDown={(e) => e.key === "Enter" && goTo(d)}>
          <span className={`pg-sev ${d.severity}`} />
          <span className="pg-problem-main">
            <span className="pg-problem-msg">{d.message}</span>
            {d.hint && <span className="pg-problem-hint">{d.hint}</span>}
          </span>
          <span className="pg-problem-meta">
            <code>{d.code}</code> {d.range.start.line}:{d.range.start.column}
          </span>
          {d.fix && (
            <button
              className="pg-fix"
              title={d.fix.message}
              onClick={(e) => {
                e.stopPropagation();
                const v = views.current.template;
                if (v) applyFix(v, d);
              }}
            >
              <Icon name="wand" />
              {t.fix}
            </button>
          )}
        </div>
      ))}
      {problemCount === 0 && (
        <div className="pg-empty">
          <Icon name="check" />
          <p>{t.noProblems}</p>
          <span>{t.noProblemsHint}</span>
        </div>
      )}
    </div>
  );

  return (
    <div className="pg">
      {/* ── Top bar ── */}
      <header className="pg-top">
        <a href={links.home} className="pg-logo" aria-label={nav.home}>
          <svg viewBox={`0 0 ${logo.w} ${logo.h}`} fill="currentColor" aria-hidden="true">
            <path fillRule="evenodd" d={logo.d} />
          </svg>
        </a>
        <span className="pg-title">{t.title}</span>
        <a className="pg-btn pg-nav" href={links.docs}>
          <Icon name="book" />
          <span>{nav.docs}</span>
        </a>
        <div className="pg-spacer" />
        <div className="pg-group">
          <button className="pg-btn" onClick={onFormat} disabled={!bbxlang} title={t.formatTitle}>
            <Icon name="format" />
            <span>{t.format}</span>
          </button>
          <button className="pg-btn" onClick={onFixAll} disabled={!fixable} title={t.fixAllTitle}>
            <Icon name="wand" />
            <span>{t.fixAll}</span>
          </button>
          <button className="pg-btn" onClick={onReset} disabled={!bbxlang || !changed} title={t.resetTitle}>
            <Icon name="reset" />
            <span>{t.reset}</span>
          </button>
        </div>
        <button className="pg-btn pg-btn-solid" onClick={onShare} disabled={!bbxlang}>
          <Icon name="share" />
          <span>{t.share}</span>
        </button>
        <div className="pg-sep" />
        <a className="pg-lang" href={links.other} hrefLang={links.otherLang} aria-label={`${nav.lang}: ${links.otherLang.toUpperCase()}`}>
          <Icon name="globe" />
          {links.otherLang.toUpperCase()}
        </a>
        <button className="pg-icon" onClick={toggleTheme} aria-label={nav.theme} title={nav.theme}>
          <Icon name={theme === "dark" ? "sun" : "moon"} />
        </button>
        <a className="pg-icon pg-gh" href={links.repo} target="_blank" rel="noopener" aria-label="GitHub">
          <Icon name="github" />
        </a>
      </header>

      {/* ── Panes ── */}
      <div className="pg-body" ref={body} style={{ "--split": split } as React.CSSProperties}>
        <section className="pg-pane pg-left" hidden={!showLeft}>
          <div className="pg-tabs" role="tablist">
            <button role="tab" aria-selected={leftTab === "template"} onClick={() => setLeft("template")}>
              <Icon name="code" />
              template.bbx
            </button>
            <button role="tab" aria-selected={leftTab === "data"} onClick={() => setLeft("data")}>
              <Icon name="braces" />
              data.json
              {result?.dataError && <span className="pg-dot error" />}
            </button>
          </div>
          <div className="pg-pane-body">
            {bbxlang ? (
              <>
                <Editor
                  label={t.template}
                  value={source}
                  extensions={bbxExt}
                  onChange={setSource}
                  onReady={(v) => (views.current.template = v)}
                  onCursor={(line, col) => setCursor({ line, col })}
                  hidden={leftTab !== "template"}
                />
                <Editor
                  label={t.data}
                  value={dataText}
                  extensions={jsonExt}
                  onChange={setDataText}
                  onReady={(v) => (views.current.data = v)}
                  onCursor={(line, col) => setCursor({ line, col })}
                  hidden={leftTab !== "data"}
                />
              </>
            ) : (
              <div className="pg-skeleton" aria-label={t.loading}>
                {[62, 40, 78, 30, 55, 70, 45].map((w, i) => (
                  <span key={i} style={{ width: `${w}%`, animationDelay: `${i * 80}ms` }} />
                ))}
              </div>
            )}
          </div>
        </section>

        {!isMobile && <div className="pg-divider" onPointerDown={onDrag} role="separator" aria-orientation="vertical" />}

        <section className="pg-pane pg-right" hidden={isMobile && showLeft}>
          <div className="pg-tabs" role="tablist">
            <button role="tab" aria-selected={rightTab === "preview"} onClick={() => (setRight("preview"), isMobile && setMobile("preview"))}>
              <Icon name="eye" />
              {t.preview}
            </button>
            <button role="tab" aria-selected={rightTab === "html"} onClick={() => (setRight("html"), isMobile && setMobile("preview"))}>
              <Icon name="code" />
              {t.html}
            </button>
            <button role="tab" aria-selected={rightTab === "problems"} onClick={() => (setRight("problems"), isMobile && setMobile("problems"))}>
              <Icon name="alert" />
              {t.problems}
              {problemCount > 0 && <span className={`pg-count ${counts.error ? "error" : ""}`}>{problemCount}</span>}
            </button>
            <div className="pg-spacer" />
            {rightTab === "html" && result && (
              <button className="pg-icon" onClick={() => navigator.clipboard.writeText(result.html).then(() => flash(t.toast.htmlCopied))} aria-label={t.copyHtml} title={t.copyHtml}>
                <Icon name="copy" />
              </button>
            )}
          </div>
          <div className="pg-pane-body">
            {result ? (
              <>
                <div className="pg-preview-wrap" hidden={rightTab !== "preview"}>
                  <Preview html={result.html} css={result.css} theme={theme} onAction={onAction} />
                  <div className="pg-logs" aria-live="polite">
                    {logs.map((l) => (
                      <div className="pg-log" key={l.id}>
                        <Icon name="bolt" />
                        <code>{l.name}</code>
                        {l.value && <span>{l.value}</span>}
                      </div>
                    ))}
                  </div>
                </div>
                {rightTab === "html" && (
                  <pre className="pg-html">
                    <code dangerouslySetInnerHTML={{ __html: highlightHtml(result.html) }} />
                  </pre>
                )}
                {rightTab === "problems" && problems}
              </>
            ) : (
              <div className="pg-loading">
                <div className="pg-spinner" />
                <span>{t.loading}</span>
              </div>
            )}
          </div>
        </section>
      </div>

      {/* ── Status bar (desktop) / tab bar (mobile) ── */}
      {isMobile ? (
        <nav className="pg-mobile" aria-label="Views">
          {(
            [
              ["template", t.template, "code"],
              ["data", t.data, "braces"],
              ["preview", t.preview, "eye"],
              ["problems", t.problems, "alert"],
            ] as const
          ).map(([id, label, icon]) => (
            <button key={id} aria-pressed={mobile === id} onClick={() => setMobile(id)}>
              <Icon name={icon} />
              <span>{label}</span>
              {id === "problems" && problemCount > 0 && <i className={`pg-badge ${counts.error ? "error" : ""}`}>{problemCount}</i>}
            </button>
          ))}
        </nav>
      ) : (
        <footer className="pg-status">
          <button className="pg-status-item" onClick={() => setRight("problems")}>
            <span className="pg-dot error" /> {counts.error}
            <span className="pg-dot warning" /> {counts.warning}
            {counts.info > 0 && (
              <>
                <span className="pg-dot info" /> {counts.info}
              </>
            )}
          </button>
          {result && (
            <span className="pg-status-item">
              {t.renderedIn} {formatTime(result.ms)}
            </span>
          )}
          <div className="pg-spacer" />
          <span className="pg-status-item">
            {t.line} {cursor.line}, {t.col} {cursor.col}
          </span>
          <span className="pg-status-item">{leftTab === "data" ? "JSON" : "bbxlang"}</span>
          {bbxlang && <span className="pg-status-item">v{bbxlang.version}</span>}
        </footer>
      )}

      <div className={`pg-toast ${toast ? "show" : ""}`} role="status">
        {toast}
      </div>
    </div>
  );
}
