import type { Metadata } from "next";
import type { ReactNode } from "react";
import "@bbxlang/html/bbxlang.css";
import "./site.css";
import { SiteActions } from "./site-actions";

export const metadata: Metadata = { title: "bbxlang in Next.js" };

export default function Layout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <SiteActions>
          <main>{children}</main>
        </SiteActions>
      </body>
    </html>
  );
}
