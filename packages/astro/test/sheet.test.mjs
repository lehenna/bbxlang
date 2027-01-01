import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { experimental_AstroContainer as AstroContainer } from "astro/container";
import { createComponent, render as html, renderSlot, spreadAttributes, unescapeHTML } from "astro/runtime/server/index.js";

import { render } from "../../html/dist/index.js";
import bbx from "../dist/index.js";
import { createSheet } from "../dist/sheet.js";

const root = new URL("../../../", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");
const container = await AstroContainer.create();
const show = (Sheet, props = {}) => container.renderToString(Sheet, { props });
const withoutStyles = (page) => page.replace(/<style>.*?<\/style>/gs, "");

const documents = [
  ...readdirSync(new URL("conformance/", root)).filter((name) => existsSync(new URL(`conformance/${name}/sheet.bbx`, root))).map((name) => {
    const library = `conformance/${name}/library.bbx`;
    return { name, source: read(`conformance/${name}/sheet.bbx`), data: JSON.parse(read(`conformance/${name}/data.json`)), libraries: existsSync(new URL(library, root)) ? { "library.bbx": read(library) } : {} };
  }),
  ...["classic", "components", "shop", "showcase"].map((name) => ({ name, source: read(`examples/${name}.bbx`), data: JSON.parse(read("examples/shop.json")), libraries: {} })),
  ...readdirSync(new URL("web/src/docs/en/", root)).map((name) => ({ name, source: read(`web/src/docs/en/${name}`), data: {}, libraries: {} })),
];

test("a document is the same HTML as in render", async () => {
  assert.ok(documents.length > 30);
  for (const { name, source, data, libraries } of documents) {
    if (name === "nesting") continue; // The view fixes what a browser would move: see docs/view.md
    assert.equal(withoutStyles(await show(createSheet(source, { libraries }), data)), render(source, data, { components: libraries }), name);
  }
});

test("components and links of the app, with their props and their content", async () => {
  const libraries = { "x.bbx": "[component name=x-user host][prop name=user-id type=int]fallback[/component]" };
  const User = createComponent((result, { userId }, slots) => html`<i>${userId}:${renderSlot(result, slots.default)}</i>`);
  const Audio = createComponent((_result, props) => html`<audio${spreadAttributes(props.html)} data-mine></audio>`);
  const Link = createComponent((result, { href }, slots) => html`<a href="${href}" data-mine>${renderSlot(result, slots.default)}</a>`);
  const source = "[x-user user-id={{id}}][b]{{name}}[/b] [url=/a]A[/url][/x-user][audio src=/a.mp3][url=/b][b]B[/b][/url]";
  const page = await show(createSheet(source, { libraries, app: () => ({ components: { "x-user": User, audio: Audio }, link: Link }) }), { id: 7, name: "<Ada>" });
  assert.match(page, /^<i>7:<strong>&lt;Ada&gt;<\/strong> <a href="\/a" data-mine(="true")?>A<\/a><\/i><audio [^>]*src="\/a\.mp3"[^>]*data-mine[^>]*><\/audio><a href="\/b" data-mine(="true")?><strong>B<\/strong><\/a>$/);
  assert.match(await show(createSheet(source, { libraries })), /fallback|<a href="\/a">/);
});

test("the script goes only with a document that needs it, and each style once", async () => {
  const runtime = createComponent(() => html`${unescapeHTML("<!--runtime-->")}`);
  assert.doesNotMatch(await show(createSheet("[b]Hi[/b] [url=/a]A[/url]", { runtime })), /runtime/);
  assert.match(await show(createSheet("[button action=a]A[/button]", { runtime })), /<!--runtime-->$/);
  const Styled = createSheet("[style]a { gap: md; }[/style][box style=a]A[/box]");
  const { renderComponent } = await import("astro/runtime/server/index.js");
  const twice = createComponent((result) => html`${renderComponent(result, "S", Styled, {})}${renderComponent(result, "S", Styled, {})}`);
  assert.equal((await show(twice)).match(/<style>/g).length, 1);
});

test("actions as props: an error that says where they go, unless they are data", async () => {
  const Sheet = createSheet("[each {{actions}} as=a]{{a}}[/each]");
  await assert.rejects(show(Sheet, { actions: { save() {} } }), /<script>/);
  assert.match(await show(Sheet, { actions: ["one"] }), /one/);
});

test("the integration turns a `.bbx` into a component, and leaves `?raw` alone", () => {
  let vite;
  bbx().hooks["astro:config:setup"]({ config: { root: new URL("examples/astro/", root) }, updateConfig: (config) => { ({ vite } = config); } });
  const [documents, actions] = vite.plugins;
  const file = fileURLToPath(new URL("examples/astro/src/sheets/songs.bbx", root));
  const watched = [];
  const context = { addWatchFile: (path) => watched.push(path), warn: assert.fail, error: (error) => { throw Object.assign(new Error(error.message), error); } };
  const { code } = documents.transform.call(context, read("examples/astro/src/sheets/songs.bbx"), file);
  assert.match(code, /import \* as app from "\.\.\/bbx-components\.ts";/);
  assert.equal(watched.length, 2);
  assert.equal(documents.transform.call(context, "", `${file}?raw`), undefined);
  assert.throws(() => documents.transform.call(context, "[b]Hi\n[button action=nope]", file), (error) => error.loc.line === 1 && /src\/sheets\/songs\.bbx:1:1 /.test(error.message));
  assert.match(actions.load(actions.resolveId("virtual:bbxlang/actions")), /^export \* from ".*examples\/astro\/src\/bbx-actions\.ts";$/);
});

test("built-in texts of the app, and `bbx` for one use", async () => {
  const Sheet = createSheet("[copy]c[/copy]{{bbx}}", { app: () => ({ lang: "es" }) });
  assert.match(await show(Sheet), /title="Copiar"/);
  assert.match(await show(Sheet, { bbx: { lang: "en" } }), /title="Copy"/);
  assert.match(await show(Sheet, { bbx: "data" }), /data$/);
});
