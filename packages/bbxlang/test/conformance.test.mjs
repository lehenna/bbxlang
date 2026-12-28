// The cases in conformance/, through WebAssembly.
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

import { renderText, renderTree } from "../dist/index.js";

const root = new URL("../../../conformance/", import.meta.url);

for (const entry of readdirSync(root, { withFileTypes: true }).filter((entry) => entry.isDirectory())) {
  test(`conformance: ${entry.name}`, () => {
    const file = (name) => new URL(`${entry.name}/${name}`, root);
    const read = (name) => readFileSync(file(name), "utf8");
    const source = read("sheet.bbx");
    const data = JSON.parse(read("data.json"));
    const components = existsSync(file("library.bbx")) ? { "library.bbx": read("library.bbx") } : {};
    assert.deepEqual(renderTree(source, data, { components }), JSON.parse(read("tree.json")));
    assert.equal(renderText(source, data, { components }), read("text.txt"));
  });
}
