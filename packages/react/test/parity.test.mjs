import assert from "node:assert/strict";
import { test } from "node:test";
import { version } from "react";
import { renderToStaticMarkup, renderToString } from "react-dom/server";

import { render, renderView } from "../../html/dist/index.js";
import { BbxView } from "../dist/index.js";
import { complaints, documents, dump, h, mount, parse } from "./helpers.mjs";

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;");
const attributes = (attrs) => Object.entries(attrs || {}).filter(([name]) => name !== "key").map(([name, value]) => ` ${name}="${value === true ? "" : escape(value)}"`).join("");
const VOID = new Set(["br", "hr", "img", "input", "source"]);

/** The HTML of a view, with nothing of React. */
function toHtml(node) {
  if (typeof node === "string") return escape(node);
  if (Array.isArray(node)) return VOID.has(node[0]) ? `<${node[0]}${attributes(node[1])}>` : `<${node[0]}${attributes(node[1])}>${node.slice(2).map(toHtml).join("")}</${node[0]}>`;
  if (node.tag) return `<${node.tag}${attributes(node.attrs)}>${node.html}</${node.tag}>`;
  return (node.children ?? []).map(toHtml).join("");
}
const htmlOf = (view) => view.html ?? view.children.map(toHtml).join("");

/** A `[countdown]` changes each second, and these tests want nothing to change. */
const stopTime = async (t) => {
  t.mock.timers.enable({ apis: ["Date", "setInterval"], now: Date.now() });
  // Node 22 avisa en el siguiente turno de que los relojes falsos son experimentales: que no caiga en `complaints`.
  await new Promise(setImmediate);
};

test(`this is React ${process.env.REACT}`, () => assert.equal(version.split(".")[0], process.env.REACT));

test("every document: the same page as `render`, and it hydrates", async (t) => {
  await stopTime(t);
  assert.ok(documents.length > 60, `${documents.length} documents`);
  let same = 0;
  for (const { name, source, data, components } of documents) {
    for (const links of ["html", "component"]) {
      // The CSS is in a `<style>`, which `render` does not have.
      const view = renderView(source, data, { components, links, withoutCss: true });
      const element = h(BbxView, { view });
      let markup;
      const said = await complaints(async () => {
        markup = renderToStaticMarkup(element);
        const page = await mount(element, renderToString(element));
        assert.equal(page.container.querySelectorAll("*").length, count(markup), name);
        await page.unmount();
      });
      assert.deepEqual(said, [], name);
      assert.equal(parse(markup), parse(`<div>${htmlOf(view)}</div>`), name);
      if (links === "html" && parse(markup) === parse(`<div>${render(source, data, { components })}</div>`)) same++;
    }
  }
  // The others have markup that browsers move, which the view corrects.
  assert.ok(same / documents.length > 0.9, `${same} of ${documents.length} are the DOM of render`);
});

function count(html) {
  const box = document.createElement("div");
  box.innerHTML = html;
  return box.querySelectorAll("*").length;
}

test("the same view again touches nothing", async (t) => {
  await stopTime(t);
  for (const { name, source, data, components } of documents) {
    const view = () => h(BbxView, { view: renderView(source, data, { components, withoutCss: true }) });
    const page = await mount(view());
    const observer = new MutationObserver(() => {});
    observer.observe(page.container, { subtree: true, childList: true, attributes: true, characterData: true });
    await page.update(view());
    assert.equal(observer.takeRecords().length, 0, name);
    const before = dump(page.container);
    await page.unmount();
    const fresh = await mount(view());
    assert.equal(dump(fresh.container), before, name);
    await fresh.unmount();
  }
});
