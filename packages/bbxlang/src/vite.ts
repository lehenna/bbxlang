/**
 * The part of a Vite plugin that every integration shares: it reads an imported `.bbx`,
 * tells its errors where they are and watches its libraries.
 */

import { readDocument, type ProjectDocument } from "./project.js";

/** The part of the context of a Vite plugin used here. */
export interface PluginContext {
  addWatchFile(file: string): void;
  warn(message: string): void;
  error(error: { message: string; id: string; loc: { file: string; line: number; column: number } }): never;
}

export interface BbxPlugin {
  name: string;
  enforce: "pre";
  transform(this: PluginContext, source: string, id: string): { code: string; map: null } | undefined;
}

/** `toModule` writes the JavaScript of a document. `modules` are those of `readDocument`. */
export function createPlugin(name: string, modules: readonly string[], toModule: (source: string, document: ProjectDocument) => string): BbxPlugin {
  return {
    name,
    enforce: "pre",
    transform(source, id) {
      // `?raw` and `?url` stay what they are in Vite.
      if (!id.endsWith(".bbx")) return;
      const document = readDocument(id, source, modules);
      for (const file of document.files) this.addWatchFile(file);
      const [error] = document.errors;
      if (error) {
        const { line, column } = error.range.start;
        this.error({ message: document.describe(document.errors), id, loc: { file: error.file ?? id, line, column } });
      }
      if (document.warnings.length) this.warn(document.describe(document.warnings));
      return { code: toModule(source, document), map: null };
    },
  };
}
