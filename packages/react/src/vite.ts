/// <reference path="../bbx.d.ts" preserve="true" />
import { createPlugin, type BbxPlugin } from "bbxlang/vite";
import { APP, toModule } from "./module.js";

/**
 * Lets a React app with Vite import `.bbx` files as components:
 *
 * ```ts
 * // vite.config.ts
 * import { bbx } from "@bbxlang/react/vite";
 *
 * export default defineConfig({ plugins: [bbx(), react()] });
 * ```
 */
export const bbx = (): BbxPlugin => createPlugin("bbxlang-react", [APP], toModule);
