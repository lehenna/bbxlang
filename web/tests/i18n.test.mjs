import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const src = fileURLToPath(new URL("../src/", import.meta.url));
const files = (dir) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(dir, e.name)) : [join(dir, e.name)]));
const code = files(src).filter((f) => /\.(astro|tsx?)$/.test(f));
const read = (f) => readFileSync(f, "utf8");
const { es } = await import("../src/i18n/es.ts");

const literals = (text, pattern) => [...text.matchAll(pattern)].map((m) => JSON.parse(`"${m[1]}"`));

test("every text on a screen has a Spanish translation", () => {
  const texts = [
    ...code.flatMap((f) => literals(read(f), /\bt\("((?:\\.|[^"\\])*)"\)/g)),
    ...literals(read(join(src, "docs/nav.ts")), /(?:title|description): "((?:\\.|[^"\\])*)"/g),
  ];
  assert.ok(texts.length > 150, "the texts were not found");
  // These read the same in Spanish.
  const same = new Set(["Playground", "Docs", "HTML", "Col", "React", "Astro"]);
  assert.deepEqual([...new Set(texts)].filter((text) => !(text in es) && !same.has(text)), []);
});

test("every documentation page exists in every language", () => {
  const pages = (lang) => readdirSync(join(src, "docs", lang)).sort();
  assert.deepEqual(pages("es"), pages("en"));
});

test("Sillar UI is imported only from src/ui", () => {
  const outside = code.filter((f) => !/[\\/](ui|i18n)[\\/]/.test(f) && /from "@sillarui\/(astro|react|core|preferences)/.test(read(f)));
  assert.deepEqual(outside, []);
});
