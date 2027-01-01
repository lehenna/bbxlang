// `npm test` (after `npm run build` here and in ../bbxlang): the published API, end to end.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import * as language from "bbxlang";

import * as html from "../dist/index.js";

const { BbxError, compile, highlight, render } = html;
const cli = fileURLToPath(new URL("../../bbxlang/dist/cli.js", import.meta.url));
const examples = fileURLToPath(new URL("../../../examples/", import.meta.url));

test("renders classic BBCode and values", () => {
  assert.equal(render("[b]Hola[/b] {{user.name}}", { user: { name: "Ada <3" } }), "<strong>Hola</strong> Ada &lt;3");
  assert.equal(render("[url=javascript:alert(1)]x[/url]"), '<a rel="nofollow noopener noreferrer">x</a>');
});

test("compiled templates render many times", () => {
  const template = compile("[each {{items}} as=i]{{i}},[empty]none[/each]");
  assert.equal(template.render({ items: [1, 2] }), "1,2,");
  assert.equal(template.render({ items: [] }), "none");
  assert.equal(template.render(), "none");
  assert.deepEqual(template.diagnostics, []);
  // Dates and other JSON-able values work.
  assert.equal(compile("{{d}}").render({ d: new Date(0) }), "1970-01-01T00:00:00.000Z");
});

test("host classes are added to bbx-* slots", () => {
  const options = { classes: { card: "ot-card", "card__title": "ot-title", button: "ot-button", nope: "x\"" } };
  const html = render("[card title=Hi]x[/card][button]Go[/button]", null, options);
  assert.ok(html.includes('<article class="bbx-card ot-card">'), html);
  assert.ok(html.includes('class="bbx-card__title ot-title"'), html);
  assert.ok(html.includes('class="bbx-button ot-button bbx-button--primary"'), html);
  assert.equal(compile("[card title=Hi]x[/card][button]Go[/button]", options).render(), html);
});

test("user components, from the document and from libraries", () => {
  const library = `[component name=user-chip doc="A user"]
  [prop name=name required]
  [prop name=tone type=enum values="neutral, success" default=neutral]
  [badge type={{tone}}]{{name}}[/badge]
[/component]`;
  const source = `[component name=x-row][prop name=label][b]{{label}}[/b]: [slot][/component]
[x-row label=Ref][user-chip name={{user}} tone=success][/x-row]`;
  const options = { components: { "chips.bbx": library } };
  const template = compile(source, options);
  assert.equal(
    template.render({ user: "Ada" }),
    '<strong>Ref</strong>: <span class="bbx-badge bbx-badge--success">Ada</span>',
  );
  assert.equal(render(source, { user: "Ada" }, options), template.render({ user: "Ada" }));
});

test("new components render from data", () => {
  const html = render("[standings rows={{rows}} columns='pts: Pts' highlight=2][chart data={{rows}}]", {
    rows: [{ id: 1, name: "A", pts: 9 }, { id: 2, name: "B", pts: 3, href: "javascript:alert(1)" }],
  });
  assert.match(html, /<th class="bbx-standings__value" scope="col">Pts<\/th>/);
  assert.match(html, /bbx-standings__row--highlight/);
  assert.ok(!html.includes("javascript:"));
  assert.match(render("[button opens=r]x[/button][modal id=r]y[/modal]"), /commandfor="r" command="show-modal" data-bbx-opens="r"/);
});

test("compile reports syntax errors only; unsafe values never render", () => {
  assert.throws(() => compile("[b]x"), (error) => error instanceof BbxError && error instanceof language.BbxError && error.diagnostics[0].code === "BBX104");
  // Unknown attributes are reported by `check`, in `bbxlang`.
  assert.throws(() => language.compile("[card titel=x]y[/card]"), BbxError);
  assert.equal(compile("[card titel=x]y[/card]").render(), render("[card titel=x]y[/card]"));
  assert.ok(!render("[url={{u}}]x[/url]", { u: "javascript:alert(1)" }).includes("javascript:"));
});

test("the language inside is the same", () => {
  const data = JSON.parse(readFileSync(examples + "shop.json", "utf8"));
  for (const name of ["classic.bbx", "shop.bbx", "showcase.bbx"]) {
    const source = readFileSync(examples + name, "utf8");
    assert.equal(compile(source).render(data), render(source, data), name);
    assert.equal(html.renderText(source, data), language.renderText(source, data), name);
    assert.deepEqual(html.renderTree(source, data), language.renderTree(source, data), name);
    assert.deepEqual(compile(source).renderTree(data), language.renderTree(source, data), name);
    assert.deepEqual(html.deps(source), language.deps(source), name);
    assert.deepEqual(compile(source).deps(), language.deps(source), name);
  }
  assert.equal(html.version, language.version);
});

test("slots has every component of the catalog", () => {
  assert.deepEqual(Object.keys(html.slots), language.components.map((c) => c.name));
  assert.deepEqual(html.slots.quote, ["quote", "quote__author"]);
});

test("highlights bbxlang source", () => {
  assert.equal(highlight("[b]<{{x}}"), '<span class="bbx-hl-punctuation">[</span><span class="bbx-hl-tag">b</span><span class="bbx-hl-punctuation">]</span>&lt;<span class="bbx-hl-delimiter">{{</span><span class="bbx-hl-variable">x</span><span class="bbx-hl-delimiter">}}</span>');
  assert.equal(highlight("[b]", { colors: { tag: "#c6ff3d", punctuation: "x;y" } }).includes('style="color:#c6ff3d"'), true);
  assert.match(render("[code=bbx][b][/code]"), /bbx-hl-tag/);
});

test("cli: render and highlight --html use this package", () => {
  const run = (...args) => execFileSync(process.execPath, [cli, ...args], { encoding: "utf8" });
  const out = run("render", join(examples, "shop.bbx"), "--data", join(examples, "shop.json"));
  assert.match(out, /<h1>Hola Ada<\/h1>/);
  assert.match(out, /data-bbx-action="cart.add" data-bbx-value="1"/);
  assert.match(run("highlight", join(examples, "shop.bbx"), "--html"), /<pre class="bbx-code">.*bbx-hl-tag/s);
});

test("exports only rendering", () => {
  assert.deepEqual(Object.keys(html).sort(), ["BbxError", "Template", "compile", "css", "deps", "highlight", "render", "renderText", "renderTree", "renderView", "slots", "version"]);
});

test("renderView: HTML, and nodes for what the app draws", () => {
  assert.deepEqual(html.renderView("[b]a[/b] {{x}}", { x: "<" }), { version: 1, html: "<strong>a</strong> &lt;" });
  const source = "[box][audio src=/a.mp3][/box]";
  const expected = {
    version: 1,
    children: [["div", { class: "bbx-box" }, { use: "audio", props: { src: "/a.mp3" }, attrs: { class: "bbx-audio", src: "/a.mp3", controls: true, preload: "metadata" } }]],
  };
  assert.deepEqual(html.renderView(source, null, { keep: ["audio"] }), expected);
  assert.deepEqual(compile(source).renderView(null, { keep: ["audio"] }), expected);
  assert.throws(() => html.renderView("x", null, { links: "other" }), /invalid options/);
});

test("origin: links of the site become paths", () => {
  const source = "[url={{u}}]x[/url]";
  const options = { origin: "https://site.com" };
  for (const run of [(u) => render(source, { u }, options), (u) => compile(source, options).render({ u }), (u) => html.renderView(source, { u }, options).html]) {
    assert.equal(run("https://site.com/es/a?b=1"), '<a href="/es/a?b=1">x</a>');
    assert.equal(run("https://site.com.evil.com/a"), '<a href="https://site.com.evil.com/a" rel="nofollow noopener noreferrer">x</a>');
    assert.equal(run("javascript:alert(1)"), '<a rel="nofollow noopener noreferrer">x</a>');
  }
  // Text is read out of the site.
  assert.match(html.renderText(source, { u: "https://site.com/a" }, options), /https:\/\/site\.com\/a/);
});

test("editor: both APIs, in one module", async () => {
  const editor = await import("../dist/editor.js");
  const { hostTypes: _, ...tools } = language;
  assert.deepEqual(Object.keys(editor).sort(), [...new Set([...Object.keys(html), ...Object.keys(tools)])].sort());
  const data = JSON.parse(readFileSync(examples + "shop.json", "utf8"));
  for (const name of ["classic.bbx", "shop.bbx", "showcase.bbx"]) {
    const source = readFileSync(examples + name, "utf8");
    assert.equal(editor.render(source, data), render(source, data), name);
    assert.deepEqual(editor.renderView(source, data), html.renderView(source, data), name);
    assert.equal(editor.compile(source).render(data), render(source, data), name);
    assert.deepEqual(editor.lint(source), language.lint(source), name);
    assert.equal(editor.format(source), language.format(source), name);
    assert.deepEqual(editor.tokens(source), language.tokens(source), name);
  }
  assert.deepEqual(editor.components, language.components);
  assert.throws(() => editor.format("[b]x"), BbxError);
  assert.throws(() => editor.compile("[card titel=x]y[/card]"), BbxError);
});

test("css: the styles of a document, whatever its data", () => {
  const source = "[style] a { gap: md; } b { gap: 0; } [/style][box style=\"a {{x}}\"]x[/box]";
  const css = html.css(source);
  assert.match(css, /^\.a-\w{12},\S+\{box-sizing:border-box;gap:var\(--bbx-space-md\)\}/);
  assert.equal(compile(source).css(), css);
  assert.equal(html.css("[b]x[/b]"), "");
  assert.ok(css.includes(render(source, { x: "b" }).match(/b-\w+-1/)[0]));
  const view = html.renderView(source, null);
  assert.equal(view.css.text, css);
  assert.equal(view.css.key.length, 12);
  assert.equal(html.renderView(source, null, { withoutCss: true }).css, undefined);
  const components = { "a.bbx": "[style] x { gap: 9px; } [/style][component name=x-a][box style=x]a[/box][/component]" };
  assert.match(html.css("[x-a]", { components }), /gap:9px/);
});

test("built-in texts: in the language of the host, or its own ones", () => {
  const source = "[quote=Ada]q[/quote][copy]c[/copy]";
  assert.match(render(source), /title="Copy"/);
  assert.match(render(source, null, { lang: "es" }), /data-bbx-wrote=" escribió:"/);
  const template = compile(source, { lang: "es", messages: { "copy.label": "Copiar texto" } });
  assert.match(template.render(), /title="Copiar texto"/);
  assert.match(template.render(), /data-bbx-done="Copiado"/);
  assert.match(JSON.stringify(template.renderTree()), /Copiar texto/);
});
