import bbx from "@bbxlang/astro";
import { defineConfig } from "astro/config";

export default defineConfig({ integrations: [bbx()], devToolbar: { enabled: false } });
