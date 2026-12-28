// Writes the theme variables of packages/html/styles/bbxlang.css from
// crates/bbxlang/theme/tokens.json,
// the single source of the default theme (native renderers read the JSON).
// Usage: node scripts/gen-theme.mjs [--check]
import { readFileSync, writeFileSync } from "node:fs";

const tokens = JSON.parse(readFileSync(new URL("../crates/bbxlang/theme/tokens.json", import.meta.url), "utf8"));
const cssPath = new URL("../packages/html/styles/bbxlang.css", import.meta.url);

// token group → variable name
const groups = {
  color: (name) => `--bbx-${name}`,
  font: (name) => `--bbx-font-${name}`,
  space: (name) => `--bbx-space-${name}`,
  text: (name) => `--bbx-text-${name}`,
  chart: (name) => `--bbx-chart-${name}`,
  highlight: (name) => `--bbx-hl-${name}`,
};

// For what the browser draws: `color-scheme: var(--bbx-scheme)`.
const light = ["  --bbx-scheme: light;"];
const dark = ["  --bbx-scheme: dark;"];
for (const [group, variable] of Object.entries(groups)) {
  for (const [name, value] of Object.entries(tokens[group])) {
    const both = typeof value === "string" ? { light: value, dark: value } : value;
    light.push(`  ${variable(name)}: ${both.light};`);
    if (both.dark !== both.light) dark.push(`  ${variable(name)}: ${both.dark};`);
  }
  if (group === "color") light.push(`  --bbx-radius: ${tokens.radius};`);
}

const block = `/* tokens:start — generated from theme/tokens.json by scripts/gen-theme.mjs */
/* Light by default. Set the scheme on any element (or <html>) with
   data-bbx-scheme="light" | "dark"; without it, the system preference wins.
   Every rule has zero specificity: override any variable on any container,
   for example with a tournament's own colors. */
:where(:root, [data-bbx-scheme="light"]) {
${light.join("\n")}
}

@media (prefers-color-scheme: dark) {
  :where(:root:not([data-bbx-scheme="light"])) {
${dark.map((line) => "  " + line).join("\n")}
  }
}

:where([data-bbx-scheme="dark"]) {
${dark.join("\n")}
}
/* tokens:end */`;

const css = readFileSync(cssPath, "utf8");
const start = css.indexOf("/* tokens:start");
const end = css.indexOf("/* tokens:end */");
if (start < 0 || end < 0) throw new Error("bbxlang.css: tokens markers not found");
const next = css.slice(0, start) + block + css.slice(end + "/* tokens:end */".length);
if (process.argv.includes("--check")) {
  if (next !== css) {
    console.error("packages/html/styles/bbxlang.css is out of date: run node scripts/gen-theme.mjs");
    process.exit(1);
  }
  console.log("theme variables up to date");
} else {
  writeFileSync(cssPath, next);
  console.log("packages/html/styles/bbxlang.css theme variables written");
}
