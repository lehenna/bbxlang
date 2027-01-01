// @ts-check
import { defineConfig } from "astro/config";
import react from "@astrojs/react";

export default defineConfig({
  // The custom domain set in the GitHub Pages settings of the repository.
  site: process.env.SITE_URL ?? "https://bbxlang.lehenna.com",
  base: process.env.SITE_BASE ?? "/",
  trailingSlash: "always",
  integrations: [react()],
  devToolbar: { enabled: false },
  vite: {
    // The packages of this repository embed their WebAssembly module.
    optimizeDeps: { exclude: ["bbxlang", "@bbxlang/html"] },
    // The playground imports the repository examples (../examples).
    server: { fs: { allow: [".."] } },
  },
});
