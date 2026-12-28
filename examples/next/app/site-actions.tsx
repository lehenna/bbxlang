"use client";

import { BbxActions } from "@bbxlang/react";
import { useRouter } from "next/navigation";
import { useState, type ReactNode } from "react";

/** What every page shares, in the browser. Each page gives its own to its document. */
export function SiteActions({ children }: { children: ReactNode }) {
  const router = useRouter();
  const [notice, setNotice] = useState("");
  return (
    <BbxActions
      actions={{
        "favorites.add": (id) => setNotice(`Added ${id}`),
      }}
      onNavigate={(href) => router.push(href)}
      onPrefetch={(href) => router.prefetch(href)}
    >
      {children}
      <p className="notice" role="status">{notice}</p>
    </BbxActions>
  );
}
