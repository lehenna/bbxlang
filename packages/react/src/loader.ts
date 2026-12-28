/**
 * Turns a `.bbx` into a module whose default export is a React component. It is a
 * webpack loader, which Turbopack runs too: `withBbx` of `@bbxlang/react/next` adds it.
 */

import { readDocument } from "bbxlang/project";
import { APP, toModule } from "./module.js";

/** The part of the loader context used here. */
export interface LoaderContext {
  resourcePath: string;
  addDependency(file: string): void;
  addContextDependency?(directory: string): void;
  addMissingDependency?(file: string): void;
  emitWarning?(warning: Error): void;
}

/** An error about a document: where it is in this file says nothing. */
function problem(message: string): Error {
  const error = new Error(message);
  error.name = "bbxlang";
  error.stack = "";
  return error;
}

export default function loader(this: LoaderContext, source: string): string {
  const document = readDocument(this.resourcePath, source, [APP]);
  for (const file of document.files) this.addDependency(file);
  for (const folder of document.folders) this.addContextDependency?.(folder);
  for (const file of document.missing) this.addMissingDependency?.(file);
  if (document.errors.length) throw problem(document.describe(document.errors));
  if (document.warnings.length) this.emitWarning?.(problem(document.describe(document.warnings)));
  return toModule(source, document);
}
