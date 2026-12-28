/**
 * Reads a `.bbx` for a build tool, with what its project says: the libraries and the
 * actions of `bbxlang.config.json`. Every integration uses it, so all of them find the
 * same files and tell the same errors. It needs Node.js.
 */

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { check } from "./index.js";
import type { Diagnostic } from "./types.js";

export interface ProjectDocument {
  /** The libraries it can use, by path from the project. */
  libraries: Record<string, string>;
  /** Module next to the project's `package.json`, or in `src/`, by the name asked for: what to `import` from the document. */
  modules: Record<string, string>;
  /** Files whose change means reading it again. */
  files: string[];
  /** Folders of libraries, where a new file means the same. */
  folders: string[];
  /** Files that do not exist, and would be in `modules`. */
  missing: string[];
  errors: Diagnostic[];
  warnings: Diagnostic[];
  /** The diagnostics as text, one for each line, with their file, line and column. */
  describe(diagnostics: Diagnostic[]): string;
}

const CONFIG = "bbxlang.config.json";
const slashes = (path: string) => path.replaceAll("\\", "/");

/** The folder of the project: the closest one with `bbxlang.config.json` or `package.json`. */
function projectOf(file: string): string {
  for (let folder = dirname(file); ; folder = dirname(folder)) {
    if (existsSync(join(folder, CONFIG)) || existsSync(join(folder, "package.json"))) return folder;
    if (folder === dirname(folder)) return dirname(file);
  }
}

/** `modules`: names to look for, without extension, such as `bbx-components`. */
export function readDocument(file: string, source: string, modules: readonly string[] = []): ProjectDocument {
  file = resolve(file);
  const project = projectOf(file);
  const nameOf = (path: string) => slashes(relative(project, path));
  const found: ProjectDocument = { libraries: {}, modules: {}, files: [], folders: [], missing: [], errors: [], warnings: [], describe: () => "" };

  let config: { actions?: string[]; components?: string | string[] } = {};
  const configFile = join(project, CONFIG);
  if (existsSync(configFile)) {
    found.files.push(configFile);
    config = JSON.parse(readFileSync(configFile, "utf8"));
  }

  const add = (path: string) => {
    if (statSync(path).isDirectory()) {
      found.folders.push(path);
      for (const entry of readdirSync(path, { withFileTypes: true })) {
        if (entry.isDirectory() ? entry.name !== "node_modules" && !entry.name.startsWith(".") : entry.name.endsWith(".bbx")) add(join(path, entry.name));
      }
    } else if (path !== file) {
      found.files.push(path);
      found.libraries[nameOf(path)] = readFileSync(path, "utf8");
    }
  };
  for (const path of [config.components ?? []].flat()) add(resolve(project, path));

  for (const name of modules) {
    const paths = ["", "src"].flatMap((folder) => ["tsx", "ts", "jsx", "js"].map((end) => join(project, folder, `${name}.${end}`)));
    const path = paths.find((path) => existsSync(path));
    if (!path) {
      found.missing.push(...paths);
      continue;
    }
    const from = slashes(relative(dirname(file), path));
    found.modules[name] = from.startsWith(".") ? from : `./${from}`;
  }

  // `data` of the configuration is a sample for the command line: here it is whatever the app gives.
  for (const diagnostic of check(source, { actions: config.actions, components: found.libraries })) {
    if (diagnostic.severity === "error") found.errors.push(diagnostic);
    else if (diagnostic.severity === "warning") found.warnings.push(diagnostic);
  }
  found.describe = (diagnostics) =>
    diagnostics.map(({ file: library, range, message, hint, code }) => `${library ?? nameOf(file)}:${range.start.line}:${range.start.column} ${message}${hint ? ` (${hint})` : ""} [${code}]`).join("\n");
  return found;
}
