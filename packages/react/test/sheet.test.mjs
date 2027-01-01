import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { renderToStaticMarkup } from "react-dom/server";

import loader from "../dist/loader.js";
import { withBbx } from "../dist/next.js";
import { createSheet } from "../dist/sheet.js";
import { bbx } from "../dist/vite.js";
import { act, h, mount } from "./helpers.mjs";

/** Runs the loader on `sheets/page.bbx` of a project with these files. */
function load(files) {
  const project = mkdtempSync(join(tmpdir(), "bbx-"));
  const said = { dependencies: [], warnings: [] };
  const name = (path) => path.slice(project.length + 1).replaceAll("\\", "/");
  try {
    for (const [path, text] of Object.entries({ "package.json": "{}", ...files })) {
      mkdirSync(dirname(join(project, path)), { recursive: true });
      writeFileSync(join(project, path), text);
    }
    const context = {
      resourcePath: join(project, "sheets", "page.bbx"),
      addDependency: (path) => said.dependencies.push(name(path)),
      addContextDependency: (path) => said.dependencies.push(`${name(path)}/`),
      emitWarning: (warning) => said.warnings.push(warning.message),
    };
    return { ...said, code: loader.call(context, files["sheets/page.bbx"]) };
  } finally {
    rmSync(project, { recursive: true });
  }
}

test("createSheet: props are the data, with the components and the link of the app", () => {
  const libraries = { "x.bbx": "[component name=x-user host][prop name=user-id type=int]fallback[/component]" };
  const app = { components: { "x-user": ({ userId }) => h("i", null, userId) }, link: ({ href, children }) => h("a", { href, "data-mine": "" }, children) };
  const Sheet = createSheet("[b]{{name}}[/b][x-user user-id={{id}}][url=/a]A[/url]", { libraries, app: () => app });
  assert.equal(renderToStaticMarkup(h(Sheet, { name: "<Ada>", id: 7 })), '<div><strong>&lt;Ada&gt;</strong><i>7</i><a href="/a" data-mine="">A</a></div>');
  assert.match(renderToStaticMarkup(h(createSheet("[x-user]", { libraries }))), /fallback/);
});

test("createSheet: `actions` with functions are what it does, and any other is data", async () => {
  const calls = [];
  const Sheet = createSheet("[button action=save value=7]{{name}}[/button][each {{actions}} as=a]{{a}}[/each]");
  // What a server component sees in a server function.
  const remote = Object.assign((...args) => calls.push(args), { $$typeof: Symbol.for("react.server.reference") });
  const local = (value, event) => calls.push([value, event.type]);
  for (const save of [local, remote]) {
    const page = await mount(h(Sheet, { name: "Save", actions: { save } }));
    assert.equal(page.container.textContent, "Save");
    await act(async () => page.$("button").click());
    await page.unmount();
  }
  assert.deepEqual(calls, [[7, "click"], [7]]);
  assert.match(renderToStaticMarkup(h(Sheet, { name: "x", actions: ["one", "two"] })), /onetwo/);
});

test("loader: libraries of the configuration, and bbx-components of the project", () => {
  const page = "[x-hi]\u2028\"quoted\" [button action=add]Add[/button]";
  const { code, dependencies, warnings } = load({
    "bbxlang.config.json": '{ "actions": ["add"], "components": ["sheets"] }',
    "sheets/page.bbx": page,
    "sheets/lib/hi.bbx": "[component name=x-hi]Hi[/component]",
    "src/bbx-components.tsx": "",
  });
  assert.match(code, /import \* as app from "\.\.\/src\/bbx-components\.tsx";/);
  assert.ok(code.includes(`createSheet(${JSON.stringify(page)}, { libraries: {"sheets/lib/hi.bbx":"[component name=x-hi]Hi[/component]"}, app: () => app })`));
  assert.deepEqual(dependencies, ["bbxlang.config.json", "sheets/lib/hi.bbx", "sheets/", "sheets/lib/"]);
  assert.deepEqual(warnings, []);
});

test("loader: without configuration nor components", () => {
  const { code } = load({ "sheets/page.bbx": "Hi" });
  assert.equal(code, 'import { createSheet } from "@bbxlang/react/sheet";\nexport default createSheet("Hi", { libraries: {} });\n');
});

test("loader: errors say where they are, and warnings do not stop it", () => {
  assert.throws(() => load({ "sheets/page.bbx": "Hi\n[b]open" }), /^bbxlang: sheets\/page\.bbx:2:1 .*\[BBX104\]$/);
  const { warnings } = load({ "sheets/page.bbx": "[nope]x[/nope]" });
  assert.match(warnings.join(), /sheets\/page\.bbx:1:2 .*\[BBX201\]/);
});

test("withBbx keeps the configuration of the app", () => {
  const mine = { webpack: (options) => ({ ...options, mine: true }), turbopack: { root: "/x", rules: { "*.svg": {} } }, poweredByHeader: false };
  const config = withBbx(mine);
  assert.equal(config.poweredByHeader, false);
  assert.equal(config.turbopack.root, "/x");
  assert.deepEqual(Object.keys(config.turbopack.rules), ["*.svg", "*.bbx"]);
  const options = config.webpack({ module: { rules: [] } }, { defaultLoaders: { babel: "babel" } });
  assert.equal(options.mine, true);
  assert.ok(options.module.rules[0].test.test("a.bbx"));
});

test("bbx: the same module, in Vite", () => {
  const { transform } = bbx();
  const errors = [];
  const context = { addWatchFile() {}, warn() {}, error: (error) => { errors.push(error); throw new Error(error.message); } };
  const file = join(tmpdir(), "page.bbx");
  assert.match(transform.call(context, "Hi", file).code, /createSheet\("Hi", /);
  assert.equal(transform.call(context, "Hi", `${file}?raw`), undefined);
  assert.throws(() => transform.call(context, "Hi\n [b]open", file), /page\.bbx:2:2 .*BBX104/);
  assert.deepEqual(errors[0].loc, { file, line: 2, column: 2 });
});

test("createSheet: built-in texts of the app, and `bbx` for one use", () => {
  const Sheet = createSheet("[copy]c[/copy]{{bbx}}", { app: () => ({ lang: "es" }) });
  assert.match(renderToStaticMarkup(h(Sheet)), /title="Copiar"/);
  assert.match(renderToStaticMarkup(h(Sheet, { bbx: { lang: "en" } })), /title="Copy"/);
  assert.match(renderToStaticMarkup(h(Sheet, { bbx: { messages: { "copy.label": "Take it" } } })), /title="Take it"/);
  assert.match(renderToStaticMarkup(h(Sheet, { bbx: "data" })), /data<\/div>/);
});
