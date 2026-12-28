import type { ProjectDocument } from "bbxlang/project";

/** The name of the module where an app says what it draws. */
export const APP = "bbx-components";

/** The JavaScript of an imported `.bbx`. */
export function toModule(source: string, { libraries, modules }: ProjectDocument): string {
  const app = modules[APP];
  return [
    `import { createSheet } from "@bbxlang/react/sheet";`,
    ...(app ? [`import * as app from ${JSON.stringify(app)};`] : []),
    `export default createSheet(${JSON.stringify(source)}, { libraries: ${JSON.stringify(libraries)}${app ? ", app: () => app" : ""} });`,
    "",
  ].join("\n");
}
