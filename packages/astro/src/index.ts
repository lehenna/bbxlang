import type { AstroIntegration } from "astro";
import type { ProjectDocument } from "bbxlang/project";
import { createPlugin } from "bbxlang/vite";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const APP = "bbx-components";
const ACTIONS = "bbx-actions";
/** What `Runtime.astro` imports: the `bbx-actions` of the app, if it has one. */
const OPTIONS = "virtual:bbxlang/actions";

/** The JavaScript of an imported `.bbx`. */
function toModule(source: string, { libraries, modules }: ProjectDocument): string {
  const app = modules[APP];
  return [
    `import { createSheet } from "@bbxlang/astro/sheet";`,
    `import Runtime from "@bbxlang/astro/Runtime.astro";`,
    ...(app ? [`import * as app from ${JSON.stringify(app)};`] : []),
    `export default createSheet(${JSON.stringify(source)}, { libraries: ${JSON.stringify(libraries)}, runtime: Runtime${app ? ", app: () => app" : ""} });`,
    "",
  ].join("\n");
}

/**
 * Lets Astro import `.bbx` files as components, drawn on the server or at build time:
 *
 * ```js
 * // astro.config.mjs
 * import bbx from "@bbxlang/astro";
 *
 * export default defineConfig({ integrations: [bbx()] });
 * ```
 */
export default function bbx(): AstroIntegration {
  let root: URL;
  return {
    name: "@bbxlang/astro",
    hooks: {
      "astro:config:setup"({ config, updateConfig }) {
        root = config.root;
        updateConfig({
          vite: {
            plugins: [
              createPlugin("bbxlang-astro", [APP], toModule) as never,
              {
                name: "bbxlang-astro-actions",
                resolveId: (id: string) => (id === OPTIONS ? `\0${OPTIONS}` : undefined),
                load(id: string) {
                  if (id !== `\0${OPTIONS}`) return;
                  const paths = ["src/", ""].flatMap((folder) => ["ts", "js"].map((end) => fileURLToPath(new URL(`${folder}${ACTIONS}.${end}`, root))));
                  const file = paths.find((path) => existsSync(path));
                  return file ? `export * from ${JSON.stringify(file.replaceAll("\\", "/"))};` : "export {};";
                },
              },
            ],
            // They have `.astro` and virtual modules, which only Vite can read.
            ssr: { noExternal: ["@bbxlang/astro"] },
            optimizeDeps: { exclude: ["@bbxlang/astro"] },
          },
        });
      },
      "astro:config:done"({ injectTypes }) {
        injectTypes({ filename: "bbx.d.ts", content: '/// <reference types="@bbxlang/astro/bbx" />\n' });
      },
    },
  };
}
