import { existsSync, readdirSync, readFileSync } from "node:fs";
import * as React from "react";
import { hydrateRoot, createRoot } from "react-dom/client";
import * as testUtils from "react-dom/test-utils";

export const h = React.createElement;
export const act = React.act ?? testUtils.act;

const root = new URL("../../../", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");
const list = (path, end) => readdirSync(new URL(path, root)).filter((name) => name.endsWith(end));

/** Documents with everything the language has: conformance cases, examples and the docs of the web. */
export const documents = [
  ...list("conformance/", "").filter((name) => existsSync(new URL(`conformance/${name}/sheet.bbx`, root))).map((name) => {
    const library = `conformance/${name}/library.bbx`;
    const components = existsSync(new URL(library, root)) ? { "library.bbx": read(library) } : {};
    return { name, source: read(`conformance/${name}/sheet.bbx`), data: JSON.parse(read(`conformance/${name}/data.json`)), components };
  }),
  ...list("examples/", ".bbx").map((name) => ({ name, source: read(`examples/${name}`), data: JSON.parse(read(name === "library.bbx" ? "examples/library.json" : "examples/shop.json")), components: {} })),
  ...list("web/src/docs/en/", ".bbx").map((name) => ({ name: `docs/${name}`, source: read(`web/src/docs/en/${name}`), data: {}, components: {} })),
  // The docs show most components as code: this draws all of their examples.
  ...list("web/src/docs/en/", ".bbx").flatMap((name) =>
    [...read(`web/src/docs/en/${name}`).matchAll(/\[code=bbx[^\]]*\]([\s\S]*?)\[\/code\]/g)].map(([, source], i) => ({ name: `docs/${name} code ${i + 1}`, source, data: {}, components: {} })),
  ),
];

/** What React says is wrong while `run` runs. */
export async function complaints(run) {
  const said = [];
  const { error, warn } = console;
  console.error = (...args) => said.push(args.map(String).join(" "));
  console.warn = console.error;
  try {
    await run();
  } finally {
    Object.assign(console, { error, warn });
  }
  return said;
}

export async function mount(element, html) {
  const container = document.createElement("div");
  document.body.append(container);
  let app;
  if (html === undefined) {
    app = createRoot(container);
    await act(async () => app.render(element));
  } else {
    container.innerHTML = html;
    await act(async () => { app = hydrateRoot(container, element); });
  }
  return {
    container,
    $: (selector) => container.querySelector(selector),
    update: (next) => act(async () => app.render(next)),
    unmount: async () => { await act(async () => app.unmount()); container.remove(); },
  };
}

const style = (css) => css.split(";").map((part) => part.replace(/\s*:\s*/, ":").trim()).filter(Boolean).join(";");

/** A DOM as text, whatever the order of attributes and how styles are spaced. */
export function dump(node) {
  if (node.nodeType === 3) return JSON.stringify(node.data);
  if (node.nodeType !== 1) return "";
  const attrs = [...node.attributes].map(({ name, value }) => `${name}=${name === "style" ? style(value) : value}`).sort();
  node.normalize();
  return `<${[node.localName, ...attrs].join(" ")}>${[...node.childNodes].map(dump).join("")}</>`;
}

export function parse(html) {
  const box = document.createElement("div");
  box.innerHTML = html;
  return dump(box);
}
