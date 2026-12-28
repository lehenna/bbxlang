// The cases in conformance/, through WebAssembly.
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

import { compile, render, renderView } from "../dist/index.js";

const root = new URL("../../../conformance/", import.meta.url);

for (const entry of readdirSync(root, { withFileTypes: true }).filter((entry) => entry.isDirectory())) {
  test(`conformance: ${entry.name}`, () => {
    const file = (name) => new URL(`${entry.name}/${name}`, root);
    const read = (name) => readFileSync(file(name), "utf8");
    const source = read("sheet.bbx");
    const data = JSON.parse(read("data.json"));
    const components = existsSync(file("library.bbx")) ? { "library.bbx": read("library.bbx") } : {};
    const options = { components, ...(existsSync(file("html.options.json")) ? JSON.parse(read("html.options.json")) : {}) };
    assert.equal(render(source, data, options), read("page.html"));
    const view = existsSync(file("view.options.json")) ? JSON.parse(read("view.options.json")) : {};
    assert.deepEqual(renderView(source, data, { ...options, ...view }), JSON.parse(read("view.json")));
    assert.equal(compile(source, options).render(data), read("page.html"));
  });
}
