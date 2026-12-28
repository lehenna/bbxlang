"use client";

import { createContext, createElement, useCallback, useContext, useEffect, useMemo, useRef, type HTMLAttributes, type ReactNode } from "react";
import { callAction, listen, type Action, type HydrateOptions } from "@bbxlang/html/runtime";

export interface BbxActionsProps extends HydrateOptions, Omit<HTMLAttributes<HTMLDivElement>, "children" | "onError"> {
  children?: ReactNode;
  /** Names of `actions` that get only the value: the server functions, which cannot get an event. `BbxView` finds them. */
  withoutEvent?: readonly string[] | undefined;
}

interface Scope {
  /** The latest options, with those of the `BbxActions` around. */
  options: () => HydrateOptions;
  locale: string | undefined;
}

export const ScopeContext = createContext<Scope>({ options: () => ({}), locale: undefined });

const defined = (options: HydrateOptions) => Object.fromEntries(Object.entries(options).filter(([, value]) => value !== undefined)) as HydrateOptions;

function valueOnly(actions: Record<string, Action> | undefined, names: readonly string[]) {
  if (!actions || !names.length) return actions;
  return Object.fromEntries(Object.entries(actions).map(([name, action]) => [name, names.includes(name) ? (value: unknown) => (action as (value: unknown) => unknown)(value) : action]));
}

/**
 * Connects what bbxlang draws inside it to your app: `action=`, `[copy]`, `[modal]`
 * and, with `onNavigate`, links and search forms. One inside another adds to it. It is a `<div>`
 * without a box of its own.
 */
export function BbxActions({ actions, locale, onError, onNavigate, onPrefetch, withoutEvent = [], children, style, ...rest }: BbxActionsProps): ReactNode {
  const root = useRef<HTMLDivElement>(null);
  const outer = useContext(ScopeContext);
  const latest = useRef<HydrateOptions>({});
  const language = locale ?? outer.locale;

  const { options: around } = outer;
  const scope = useMemo<Scope>(
    () => ({
      locale: language,
      options: () => {
        const outside = around();
        const own = latest.current;
        return { ...outside, ...own, actions: { ...outside.actions, ...own.actions } };
      },
    }),
    [around, language],
  );

  // Before any event of the new render, and without listening again.
  useEffect(() => {
    latest.current = defined({ actions: valueOnly(actions, withoutEvent), locale, onError, onNavigate, onPrefetch });
  });
  useEffect(() => listen(root.current!, scope.options), [scope]);

  return createElement(ScopeContext.Provider, { value: scope }, createElement("div", { ...rest, ref: root, style: { display: "contents", ...style } }, children));
}

/**
 * An action of the nearest `BbxActions`, for your own components:
 * `const add = useBbxAction("cart.add"); add(id)`. It is always the same function,
 * and returns what the action does. Errors go to `onError`.
 */
export function useBbxAction(name: string): (value?: unknown, event?: Event) => unknown {
  const { options } = useContext(ScopeContext);
  return useCallback((value, event) => callAction(options(), name, value, event), [options, name]);
}
