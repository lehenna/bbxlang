"use client";

import { createElement, useState, type ReactNode } from "react";
import { Html } from "./html.js";

export interface Part {
  key?: string;
  props: Record<string, unknown>;
  children?: ReactNode;
  /** Instead of `children`. */
  html?: string;
}

const show = (tag: string, { html, children }: Part, props: Record<string, unknown>) =>
  html === undefined ? createElement(tag, props, children) : createElement(Html, { tag, props, html, key: props.key as string });

/** `[tabs]`: the open tab stays when the view changes. */
export function Tabs({ props, list, tabs, panels }: { props: object; list: object; tabs: Part[]; panels: Part[] }): ReactNode {
  // By key: others may come and go before it.
  const id = (i: number) => panels[i]?.key ?? i;
  const [chosen, choose] = useState(() => id(0));
  const open = Math.max(0, panels.findIndex((_, i) => id(i) === chosen));
  return createElement(
    "div",
    props,
    createElement(
      "div",
      list,
      tabs.map((tab, i) => show("button", tab, { ...tab.props, key: id(i), "aria-selected": i === open, onClick: () => choose(id(i)) })),
    ),
    panels.map((panel, i) => show("div", panel, { ...panel.props, key: id(i), hidden: i !== open })),
  );
}
