"use client";

import { useRouter } from "next/navigation";
import { useTransition } from "react";

export function SiteSearch({ q, total }: { q?: string; total?: number }) {
  const router = useRouter();
  const [pending, start] = useTransition();
  return (
    <label className="search">
      Search
      <input type="search" defaultValue={q} onChange={(event) => { const { value } = event.target; start(() => router.replace(`/?q=${encodeURIComponent(value)}`, { scroll: false })); }} />
      <output>{pending ? "…" : `${total} songs`}</output>
    </label>
  );
}
