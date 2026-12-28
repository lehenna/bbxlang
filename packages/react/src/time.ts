"use client";

import { createElement, useContext, useSyncExternalStore, type ReactNode } from "react";
import { countdownText, timeText } from "@bbxlang/html/runtime";
import { ScopeContext } from "./actions.js";
import { Html } from "./html.js";

const never = () => () => {};
const none = () => null;

/** `[time format=…]`: the text of the author, and then the date of the reader. */
export function Time({ props, html, children }: { props: Record<string, unknown>; html?: string; children?: ReactNode }): ReactNode {
  const { locale } = useContext(ScopeContext);
  const read = (format: string) => () => timeText(String(props.dateTime ?? ""), format, locale);
  const text = useSyncExternalStore(never, read(String(props["data-bbx-format"])), none);
  const title = useSyncExternalStore(never, read("full"), none);
  const all = { ...props, title: props.title ?? title ?? undefined };
  if (text === null && html !== undefined) return createElement(Html, { tag: "time", props: all, html });
  return createElement("time", all, text ?? children);
}

const everySecond = (changed: () => void) => {
  const timer = setInterval(changed, 1000);
  return () => clearInterval(timer);
};

/** `[countdown]`: the date, and then how much is left, each second. */
export function Countdown({ props, html, children }: { props: Record<string, unknown>; html?: string; children?: ReactNode }): ReactNode {
  const { locale } = useContext(ScopeContext);
  const to = String(props.dateTime ?? "");
  const done = props["data-bbx-done"];
  const read = () => countdownText(to, typeof done === "string" ? done : null, locale);
  const text = useSyncExternalStore(everySecond, read, none);
  const title = useSyncExternalStore(never, () => timeText(to, "full", locale), none);
  const all = { ...props, title: props.title ?? title ?? undefined };
  if (text === null && html !== undefined) return createElement(Html, { tag: "time", props: all, html });
  return createElement("time", all, text ?? children);
}
