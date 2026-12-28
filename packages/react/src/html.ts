"use client";

import { createElement, useMemo, type ReactNode } from "react";

/**
 * An element whose content is HTML. React 19 writes it again if it gets another
 * object, even with the same text, and that would lose the selection, a copied
 * mark or an image that is loading: here the object changes only with its text.
 */
export function Html({ tag, props, html }: { tag: string; props?: object; html: string }): ReactNode {
  const content = useMemo(() => ({ __html: html }), [html]);
  return createElement(tag, { ...props, dangerouslySetInnerHTML: content });
}
