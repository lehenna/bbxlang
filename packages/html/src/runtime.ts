/**
 * Browser runtime for bbxlang HTML: connects `action=` to your functions, makes
 * `[tabs]` switch, opens `[modal]`s in older browsers, copies `[copy]` values and
 * shows `[time format=…]` in the reader's language and time zone. Tiny and
 * dependency-free; it never needs WebAssembly.
 *
 * ```ts
 * import { hydrate } from "@bbxlang/html/runtime";
 *
 * hydrate(document.body, {
 *   actions: {
 *     "cart.add": (id) => cart.add(id),
 *     "profile.save": async (form) => api.save(form), // form = { email: "…" }
 *   },
 * });
 * ```
 *
 * The contract is only `data-*` attributes, so any framework or language can
 * implement it:
 * - `data-bbx-action="name"` on a button (click), a form (submit) or a field (change)
 * - a form without it is one of the browser: `onNavigate` gets where it leads
 * - `data-bbx-value="<json>"`: the value passed to the action
 * - `data-bbx-tabs`, `data-bbx-tab="i"`, `data-bbx-panel="i"`: tabs
 * - `data-bbx-opens="id"` on a button: `showModal()` on the `<dialog id>` (browsers
 *   with invoker commands do it themselves, from `commandfor`/`command`)
 * - `data-bbx-copy="text"` (and `data-bbx-done`): copies the text on click and sets
 *   `data-bbx-copied` for a moment
 * - `<time datetime data-bbx-format="date|time|datetime|relative">`: its text, localized
 * - `<time datetime data-bbx-countdown>` (and `data-bbx-done`): how much is left, each second
 */

/** Called with the button's `value`, the form's data or the field's new value. */
export type Action = (value: unknown, event: Event) => unknown;

export interface HydrateOptions {
  actions?: Record<string, Action>;
  /** Language of `[time format=…]` (a BCP 47 tag such as `es-MX`). The browser's by default. */
  locale?: string;
  /** Called when an action is missing or throws. Defaults to `console.error`. */
  onError?: (error: unknown, action: string) => void;
  /**
   * Called instead of the browser when a click on a link, or a form that is not of an
   * action (`method="get"`, such as a search), would open another page of your site in
   * this tab: `(href) => router.push(href)`. `href` has no origin (`/shop?page=2`), and
   * `element` is the `<a>` or the `<form>`. If it returns a promise, `element` has
   * `aria-busy="true"` until it ends, and `onError` gets its error, as `"navigate"`.
   */
  onNavigate?: (href: string, event: Event, element: HTMLAnchorElement | HTMLFormElement) => unknown;
  /** Called once per link of your site, when the pointer or the focus stays on it for a moment. */
  onPrefetch?: (href: string) => void;
}

const BUSY = "aria-busy";

/** How long tells aiming at a link from crossing it, in milliseconds. */
const REACHED = 80;

/** Wires actions and tabs under `root`, and localizes its dates. Returns a function that undoes it. */
export function hydrate(root: ParentNode & EventTarget = document, options: HydrateOptions = {}): () => void {
  for (const time of Array.from(root.querySelectorAll?.("time[data-bbx-format]") ?? [])) formatTime(time as HTMLTimeElement, options.locale);
  const stops = Array.from(root.querySelectorAll?.("time[data-bbx-countdown]") ?? [], (time) => startCountdown(time as HTMLTimeElement, options.locale));
  const stop = listen(root, () => options);
  return () => {
    for (const end of stops) end();
    stop();
  };
}

/** Calls an action by its name, and tells `onError` if it is missing or fails. `element` is busy until it ends. */
export function callAction(options: HydrateOptions, name: string, value?: unknown, event?: Event, element?: Element): unknown {
  const actions = options.actions ?? {};
  return run(options, name, element, () => {
    if (!Object.hasOwn(actions, name)) throw new Error(`no action named "${name}"`);
    return actions[name]!(value, event as Event);
  });
}

/** What each busy element waits for: of two navigations of a form, the last one. */
const waits = new WeakMap<Element, unknown>();

function run(options: HydrateOptions, name: string, element: Element | undefined, call: () => unknown): unknown {
  const failed = (error: unknown) => {
    if (options.onError) options.onError(error, name);
    else console.error(`[bbxlang] action "${name}":`, error);
  };
  try {
    const result = call();
    if (!result || typeof (result as PromiseLike<unknown>).then !== "function") return result;
    if (element) {
      waits.set(element, result);
      element.setAttribute(BUSY, "true");
    }
    return Promise.resolve(result)
      .catch(failed)
      .finally(() => element && waits.get(element) === result && element.removeAttribute(BUSY));
  } catch (error) {
    return failed(error);
  }
}

/** Events that a listener already took: of two roots, one inside the other, only one answers. */
const taken = new WeakSet<Event>();

/** What has listeners now. */
const roots = new Set<EventTarget>();

/**
 * The listeners of `hydrate`, for adapters: one of each on `root`, whatever it has
 * now or later. `options` is read on every event.
 */
export function listen(root: EventTarget, options: () => HydrateOptions): () => void {
  const call = (element: Element, value: unknown, event: Event) => {
    const name = element.getAttribute("data-bbx-action")!;
    const current = options();
    if (Object.hasOwn(current.actions ?? {}, name)) taken.add(event);
    // The root around may have it, and that one tells if nobody does.
    else if ([...roots].some((other) => other !== root && (other as Node).contains?.(root as Node))) return;
    callAction(current, name, value, event, element);
  };

  const navigate = (href: string, event: Event, element: HTMLAnchorElement | HTMLFormElement) => {
    event.preventDefault();
    reach(null);
    const current = options();
    run(current, "navigate", element, () => current.onNavigate!(href, event, element));
  };

  const onClick = (event: Event) => {
    if (taken.has(event)) return;
    const find = (selector: string) => (event.target as Element | null)?.closest?.(selector);
    const tab = find("[data-bbx-tab]");
    if (tab) return selectTab(tab);
    const opener = find("[data-bbx-opens]");
    if (opener) {
      const dialog = document.getElementById(opener.getAttribute("data-bbx-opens")!) as HTMLDialogElement | null;
      if (dialog && !dialog.open && !("commandForElement" in opener)) dialog.showModal();
      return;
    }
    const copy = find("[data-bbx-copy]");
    if (copy) {
      taken.add(event);
      return copyValue(copy, options().onError);
    }
    const button = find("button[data-bbx-action]");
    if (button) {
      if (!(button as HTMLButtonElement).disabled && !button.getAttribute(BUSY)) call(button, parseValue(button.getAttribute("data-bbx-value")), event);
      return;
    }
    const link = options().onNavigate && (find("a[href]") as HTMLAnchorElement | null);
    if (!link || !opensHere(event as MouseEvent, link)) return;
    taken.add(event);
    navigate(siteHref(link)!, event, link);
  };

  const onSubmit = (event: Event) => {
    if (taken.has(event)) return;
    const form = (event.target as Element | null)?.closest?.("form") as HTMLFormElement | null;
    if (!form) return;
    if (!form.hasAttribute("data-bbx-action")) {
      if (!options().onNavigate) return;
      taken.add(event);
      // Decided after every other listener: those of a framework, which may be further
      // out than `root`, can prevent it.
      const decide = (last: Event) => {
        removeEventListener("submit", decide);
        const href = last === event && !event.defaultPrevented && options().onNavigate && formHref(form, (event as SubmitEvent).submitter);
        if (href) navigate(href, event, form);
      };
      return addEventListener("submit", decide);
    }
    event.preventDefault();
    if (!form.getAttribute(BUSY)) call(form, formValues(form), event);
  };

  const onChange = (event: Event) => {
    if (taken.has(event)) return;
    const field = event.target as HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement | null;
    if (!field?.getAttribute?.("data-bbx-action") || field.tagName === "FORM" || field.tagName === "BUTTON") return;
    call(field, fieldValue(field), event);
  };

  const seen = new Set<string>();
  let reached: string | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const reach = (href: string | null) => {
    if (href === reached) return;
    reached = href;
    clearTimeout(timer);
    if (href === null || seen.has(href)) return;
    timer = setTimeout(() => {
      seen.add(href);
      options().onPrefetch?.(href);
    }, REACHED);
  };
  const onReach = (event: Event) => {
    const link = options().onPrefetch && ((event.target as Element | null)?.closest?.("a[href]") as HTMLAnchorElement | null);
    reach(link && !link.target && !link.hasAttribute("download") ? siteHref(link) : null);
  };

  const events: [string, (event: Event) => void][] = [["click", onClick], ["submit", onSubmit], ["change", onChange], ["pointerover", onReach], ["focusin", onReach]];
  for (const [name, listener] of events) root.addEventListener(name, listener);
  roots.add(root);
  return () => {
    roots.delete(root);
    reach(null);
    for (const [name, listener] of events) root.removeEventListener(name, listener);
  };
}

/** Path, query and hash of a link, if it goes to another page of this site. */
function siteHref(link: HTMLAnchorElement): string | null {
  const { origin, pathname, search, hash } = link;
  if (origin !== location.origin) return null;
  if (hash && pathname === location.pathname && search === location.search) return null;
  return pathname + search + hash;
}

/**
 * Where a form leads: the same address that the browser would open, if it is a page of
 * this site in this tab. The button that sent it can say otherwise than the form.
 */
function formHref(form: HTMLFormElement, submitter: HTMLElement | null): string | null {
  const attr = (name: string) => submitter?.getAttribute(`form${name}`) ?? form.getAttribute(name) ?? "";
  if (/^(post|dialog)$/i.test(attr("method")) || !/^(_self)?$/i.test(attr("target"))) return null;
  let url: URL;
  try {
    url = new URL(attr("action") || location.pathname, document.baseURI);
  } catch {
    return null;
  }
  if (url.origin !== location.origin) return null;
  const query = new URLSearchParams();
  for (const [name, value] of new FormData(form, submitter)) query.append(name, typeof value === "string" ? value : value.name);
  url.search = query.toString();
  return url.pathname + url.search + url.hash;
}

/** A click that would open the link in this tab, and nobody handled. */
function opensHere(event: MouseEvent, link: HTMLAnchorElement): boolean {
  return (
    !event.defaultPrevented &&
    event.button === 0 &&
    !(event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) &&
    (!link.target || link.target === "_self") &&
    !link.hasAttribute("download") &&
    siteHref(link) !== null
  );
}

function parseValue(raw: string | null): unknown {
  if (raw === null) return undefined;
  try {
    return JSON.parse(raw);
  } catch {
    return raw;
  }
}

function fieldValue(field: HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement): unknown {
  if (field instanceof HTMLInputElement) {
    if (field.type === "checkbox") {
      // One with a value is an option of a group: the value is all that are chosen.
      if (!field.hasAttribute("value")) return field.checked;
      const group = field.closest("fieldset") ?? field.form;
      const boxes = Array.from(group?.querySelectorAll<HTMLInputElement>("input[type=checkbox][value]") ?? [field]);
      return boxes.filter((box) => box.name === field.name && box.checked).map((box) => box.value);
    }
    if (field.type === "file") return field.multiple ? Array.from(field.files ?? []) : field.files?.[0] ?? null;
    if (field.type === "number" || field.type === "range") return field.value === "" ? null : field.valueAsNumber;
  }
  if (field instanceof HTMLSelectElement && field.multiple) {
    return Array.from(field.selectedOptions, (option) => option.value);
  }
  return field.value;
}

/** `{ name: value }` of a form: checkboxes are booleans, groups of them lists, numbers are numbers and files `File`s. */
export function formValues(form: HTMLFormElement): Record<string, unknown> {
  const values: Record<string, unknown> = {};
  for (const element of Array.from(form.elements)) {
    const field = element as HTMLInputElement;
    if (!field.name || field.disabled || field.tagName === "BUTTON" || field.tagName === "FIELDSET") continue;
    if (field.type === "radio") {
      if (field.checked) values[field.name] = field.value;
      else if (!(field.name in values)) values[field.name] = null;
      continue;
    }
    values[field.name] = fieldValue(field);
  }
  return values;
}

function selectTab(tab: Element) {
  const tabs = tab.closest("[data-bbx-tabs]");
  if (!tabs) return;
  const index = tab.getAttribute("data-bbx-tab");
  for (const other of Array.from(tabs.querySelectorAll(":scope > [role=tablist] > [data-bbx-tab]"))) {
    other.setAttribute("aria-selected", String(other === tab));
  }
  for (const panel of Array.from(tabs.querySelectorAll(":scope > [data-bbx-panel]"))) {
    (panel as HTMLElement).hidden = panel.getAttribute("data-bbx-panel") !== index;
  }
}

function copyValue(button: Element, onError: HydrateOptions["onError"] = (error) => console.error("[bbxlang] copy:", error)) {
  const title = button.getAttribute("title");
  const done = button.getAttribute("data-bbx-done");
  navigator.clipboard.writeText(button.getAttribute("data-bbx-copy") ?? "").then(() => {
    button.setAttribute("data-bbx-copied", "");
    if (done) button.setAttribute("title", done);
    setTimeout(() => {
      button.removeAttribute("data-bbx-copied");
      if (title !== null) button.setAttribute("title", title);
    }, 1500);
  }, (error) => onError(error, "copy"));
}

const UNITS: [number, Intl.RelativeTimeFormatUnit][] = [[60, "second"], [60, "minute"], [24, "hour"], [7, "day"], [4.35, "week"], [12, "month"], [Infinity, "year"]];

/** Shows a `<time>` in the reader's language and time zone, with the full date as its tooltip. */
export function formatTime(time: HTMLTimeElement, locale?: string) {
  const text = timeText(time.dateTime, time.getAttribute("data-bbx-format"), locale);
  if (text === null) return;
  if (!time.title) time.title = timeText(time.dateTime, "full", locale)!;
  time.textContent = text;
}

const TIME_STYLES = new Map<string | null, Intl.DateTimeFormatOptions>([
  ["date", { dateStyle: "medium" }],
  ["time", { timeStyle: "short" }],
]);

/** The text of `[time at=… format=…]` in the language and time zone of the reader. `null`: not a date. */
export function timeText(at: string, format: string | null, locale?: string): string | null {
  const date = new Date(at);
  if (Number.isNaN(date.getTime())) return null;
  if (format === "full") return date.toLocaleString(locale);
  if (format === "relative") {
    let value = (date.getTime() - Date.now()) / 1000;
    let unit: Intl.RelativeTimeFormatUnit = "second";
    for (const [size, name] of UNITS) {
      unit = name;
      if (Math.abs(value) < size) break;
      value /= size;
    }
    return new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(Math.round(value), unit);
  }
  return date.toLocaleString(locale, TIME_STYLES.get(format) ?? { dateStyle: "medium", timeStyle: "short" });
}

/** Shows how much is left until the date of a `<time>`, each second. Returns a function that stops it. */
export function startCountdown(time: HTMLTimeElement, locale?: string): () => void {
  let timer: ReturnType<typeof setInterval> | undefined;
  const stop = () => clearInterval(timer);
  const show = () => {
    const text = countdownText(time.dateTime, time.getAttribute("data-bbx-done"), locale);
    if (text === null) return stop();
    if (time.textContent !== text) time.textContent = text;
    if (Date.parse(time.dateTime) <= Date.now()) stop();
  };
  if (Number.isNaN(Date.parse(time.dateTime))) return stop;
  if (!time.title) time.title = timeText(time.dateTime, "full", locale)!;
  timer = setInterval(show, 1000);
  show();
  return stop;
}

/** The text of `[countdown]`: `2d 4h 10m 5s`, and `done` once it is over. `null`: not a date. */
export function countdownText(to: string, done: string | null, locale?: string): string | null {
  const end = Date.parse(to);
  if (Number.isNaN(end)) return null;
  const left = Math.max(0, Math.ceil((end - Date.now()) / 1000));
  if (left === 0 && done) return done;
  const parts: [number, string][] = [
    [Math.floor(left / 86400), "day"],
    [Math.floor(left / 3600) % 24, "hour"],
    [Math.floor(left / 60) % 60, "minute"],
    [left % 60, "second"],
  ];
  const first = parts.findIndex(([value]) => value > 0);
  return parts
    .slice(first < 0 ? -1 : first)
    // Some browsers write `26dd.` in the Spanish of America.
    .map(([value, unit]) => new Intl.NumberFormat(locale, { style: "unit", unit, unitDisplay: "narrow" }).format(value).replace(/dd\.$/, "d"))
    .join(" ");
}
