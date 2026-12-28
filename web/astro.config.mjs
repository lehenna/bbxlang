// @ts-check
import { defineConfig } from "astro/config";
import react from "@astrojs/react";

export default defineConfig({
  // GitHub Pages: https://lehenna.github.io/bbxlang/. With a custom domain, set
  // `site` to it and remove `base`.
  site: "https://lehenna.github.io",
  base: "/bbxlang",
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
