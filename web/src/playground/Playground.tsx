import { setDiagnostics, type Diagnostic as CmDiagnostic } from "@codemirror/lint";
import type { Text } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import type { ComponentInfo, Diagnostic } from "bbxlang";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { translator, type Lang } from "../i18n";
import { Button, IconButton, LanguageMenu, ThemeToggle, watch } from "../ui/react";
import { SoundMenu } from "../components/SoundMenu";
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

/** The problem counters have no bucket for hints. */
const COUNTED_AS = { error: "error", warning: "warning", info: "info", hint: "info" } as const;

/** A small screen shows one pane, so the chosen mobile view picks both tabs. */
function mobileTabs(mobile: Mobile, right: RightTab): { leftTab: LeftTab; rightTab: RightTab } {
  const leftTab = mobile === "data" ? "data" : "template";
  if (mobile === "problems") return { leftTab, rightTab: "problems" };
  if (mobile === "preview" && right === "html") return { leftTab, rightTab: "html" };
  return { leftTab, rightTab: "preview" };
}
type Theme = "light" | "dark";

interface Props {
  lang: Lang;
  links: { home: string; docs: string; repo: string; languages: { label: string; href: string; current: boolean }[] };
  logo: { w: number; h: number; d: string };
}

interface ActionLog {
  id: number;
  name: string;
  value: string;
}

// ── Helpers ─────────────────────────────────────────────────────────────────
function utf8Size(codePoint: number): number {
  if (codePoint < 0x80) return 1;
  if (codePoint < 0x800) return 2;
  if (codePoint < 0x10000) return 3;
  return 4;
}

/** bbxlang spans are UTF-8 byte offsets; CodeMirror wants UTF-16 indexes. */
function byteToIndex(s: string, byte: number): number {
  let bytes = 0;
  for (let i = 0; i < s.length; i++) {
    if (bytes >= byte) return i;
    const c = s.codePointAt(i)!;
    bytes += utf8Size(c);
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

/** The site theme (html[data-theme]), which Sillar's toggle changes. */
function useSiteTheme(): Theme {
  const read = (): Theme => (document.documentElement.dataset.theme === "dark" ? "dark" : "light");
  const [theme, setTheme] = useState<Theme>(read);
  useEffect(() => watch(() => setTheme(read())), []);
  return theme;
}

function formatTime(ms: number) {
  return ms < 1 ? `${Math.max(1, Math.round(ms * 1000))} µs` : `${ms.toFixed(1)} ms`;
}

// ── Component ───────────────────────────────────────────────────────────────
export default function Playground({ lang, links, logo }: Props) {
  const t = useMemo(() => translator(lang), [lang]);
  const initial = example[lang];
  const [bbxlang, setBbx] = useState<Bbx | null>(null);
  const [source, setSource] = useState("");
  const [dataText, setDataText] = useState("");
  const [left, setLeft] = useState<LeftTab>("template");
  const [right, setRight] = useState<RightTab>("preview");
  const [mobile, setMobile] = useState<Mobile>("template");
  const theme = useSiteTheme();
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
    const html = bbxlang.render(source, data, { lang });
    const css = bbxlang.css(source);
    const ms = performance.now() - t0;
    const diags = bbxlang.lint(source, { data });
    return { html, css, ms, diags, dataError };
  }, [bbxlang, source, dataText, lang]);

  const counts = useMemo(() => {
    const c = { error: 0, warning: 0, info: 0 };
    for (const d of result?.diags ?? []) c[COUNTED_AS[d.severity]]++;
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
        flash(t("Data formatted"));
      } catch {
        flash(t("Fix the JSON first"));
      }
      return;
    }
    try {
      const out = bbxlang.format(source);
      if (out === source) flash(t("Already formatted"));
      else {
        setSource(out);
        flash(t("Formatted"));
      }
    } catch {
      flash(t("Fix syntax errors before formatting"));
    }
  }, [bbxlang, source, dataText, left, mobile, isMobile, flash, t]);

  const onFixAll = useCallback(() => {
    if (!bbxlang) return;
    const out = bbxlang.fix(source, { data: dataRef.current });
    setSource(out);
    flash(out === source ? t("Nothing to fix") : t("Fixes applied"));
  }, [bbxlang, source, flash, t]);

  const onReset = useCallback(() => {
    loaded.current = null;
    setSource(initial.source);
    setDataText(initial.data);
    setLogs([]);
    history.replaceState(null, "", location.pathname);
    flash(t("Example restored"));
  }, [initial, flash, t]);

  const onShare = useCallback(async () => {
    const hash = await encode({ source, data: dataText });
    history.replaceState(null, "", `#code=${hash}`);
    try {
      await navigator.clipboard.writeText(location.href);
      flash(t("Link copied"));
    } catch {
      flash(t("Link ready in the address bar"));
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
  const { leftTab, rightTab } = isMobile ? mobileTabs(mobile, right) : { leftTab: left, rightTab: right };

  const problems = (
    <div className="pg-problems">
      {result?.dataError && (
        <button className="pg-problem" onClick={() => (isMobile ? setMobile("data") : setLeft("data"))}>
          <span className="pg-sev error" />
          <span className="pg-problem-main">
            <span className="pg-problem-msg">{t("Invalid JSON in data")}</span>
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
              data-tip={d.fix.message}
              onClick={(e) => {
                e.stopPropagation();
                const v = views.current.template;
                if (v) applyFix(v, d);
              }}
            >
              <Icon name="wand" />
              {t("Fix")}
            </button>
          )}
        </div>
      ))}
      {problemCount === 0 && (
        <div className="pg-empty">
          <Icon name="check" />
          <p>{t("No problems")}</p>
          <span>{t("Errors, warnings and lint advice show up here.")}</span>
        </div>
      )}
    </div>
  );

  return (
    <div className="pg">
      {/* ── Top bar ── */}
      <header className="pg-top">
        <a href={links.home} className="pg-logo" aria-label={t("bbxlang home")}>
          <svg viewBox={`0 0 ${logo.w} ${logo.h}`} fill="currentColor" aria-hidden="true">
            <path fillRule="evenodd" d={logo.d} />
          </svg>
        </a>
        <span className="pg-title">{t("Playground")}</span>
        <a className="pg-btn pg-nav" href={links.docs}>
          <Icon name="book" />
          <span>{t("Docs")}</span>
        </a>
        <div className="pg-spacer" />
        <div className="pg-group">
          <Button variant="ghost" size="sm" onClick={onFormat} disabled={!bbxlang} data-tip={t("Format (Ctrl/⌘ S)")}>
            <Icon name="format" />
            <span>{t("Format")}</span>
          </Button>
          <Button variant="ghost" size="sm" onClick={onFixAll} disabled={!fixable} data-tip={t("Apply every automatic fix")}>
            <Icon name="wand" />
            <span>{t("Fix all")}</span>
          </Button>
          <Button variant="ghost" size="sm" onClick={onReset} disabled={!bbxlang || !changed} data-tip={t("Restore the example")}>
            <Icon name="reset" />
            <span>{t("Reset")}</span>
          </Button>
        </div>
        <Button variant="accent" size="sm" onClick={onShare} disabled={!bbxlang}>
          <Icon name="share" />
          <span>{t("Share")}</span>
        </Button>
        <div className="pg-sep" />
        <LanguageMenu items={links.languages} label={t("Language")} />
        <ThemeToggle aria-label={t("Toggle theme")} />
        <SoundMenu lang={lang} />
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
                  label={t("Template")}
                  value={source}
                  extensions={bbxExt}
                  onChange={setSource}
                  onReady={(v) => (views.current.template = v)}
                  onCursor={(line, col) => setCursor({ line, col })}
                  hidden={leftTab !== "template"}
                />
                <Editor
                  label={t("Data")}
                  value={dataText}
                  extensions={jsonExt}
                  onChange={setDataText}
                  onReady={(v) => (views.current.data = v)}
                  onCursor={(line, col) => setCursor({ line, col })}
                  hidden={leftTab !== "data"}
                />
              </>
            ) : (
              <div className="pg-skeleton" aria-label={t("Loading the bbxlang engine…")}>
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
              {t("Preview")}
            </button>
            <button role="tab" aria-selected={rightTab === "html"} onClick={() => (setRight("html"), isMobile && setMobile("preview"))}>
              <Icon name="code" />
              {t("HTML")}
            </button>
            <button role="tab" aria-selected={rightTab === "problems"} onClick={() => (setRight("problems"), isMobile && setMobile("problems"))}>
              <Icon name="alert" />
              {t("Problems")}
              {problemCount > 0 && <span className={`pg-count ${counts.error ? "error" : ""}`}>{problemCount}</span>}
            </button>
            <div className="pg-spacer" />
            {rightTab === "html" && result && (
              <button className="pg-icon" onClick={() => navigator.clipboard.writeText(result.html).then(() => flash(t("HTML copied")))} aria-label={t("Copy HTML")} data-tip={t("Copy HTML")}>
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
                <span>{t("Loading the bbxlang engine…")}</span>
              </div>
            )}
          </div>
        </section>
      </div>

      {/* ── Status bar (desktop) / tab bar (mobile) ── */}
      {isMobile ? (
        <nav className="pg-mobile" aria-label={t("Views")}>
          {(
            [
              ["template", t("Template"), "code"],
              ["data", t("Data"), "braces"],
              ["preview", t("Preview"), "eye"],
              ["problems", t("Problems"), "alert"],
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
              {t("Rendered in")} {formatTime(result.ms)}
            </span>
          )}
          <div className="pg-spacer" />
          <span className="pg-status-item">
            {t("Ln")} {cursor.line}, {t("Col")} {cursor.col}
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
