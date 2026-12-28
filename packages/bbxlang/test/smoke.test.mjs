// `npm test` (after `npm run build`): the published API, end to end.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { BbxError, check, compile, components, deps, fix, format, hostTypes, lint, lintRules, parse, renderText, renderTree, tokens, version } from "../dist/index.js";

const cli = fileURLToPath(new URL("../dist/cli.js", import.meta.url));

test("compiled templates evaluate many times", () => {
  const template = compile("[each {{items}} as=i]{{i}},[empty]none[/each]");
  assert.equal(template.renderText({ items: [1, 2] }), "1,2,");
  assert.equal(template.renderText({ items: [] }), "none");
  assert.equal(template.renderText(), "none");
  assert.deepEqual(template.diagnostics, []);
  assert.equal(template.ast.children[0].type, "each");
  // Dates and other JSON-able values work.
  assert.equal(compile("{{d}}").renderText({ d: new Date(0) }), "1970-01-01T00:00:00.000Z");
  assert.equal(renderText("[h1]Hi[/h1][b]{{n}}[/b]", { n: 2 }), "Hi\n2");
});

test("compile throws BbxError with diagnostics", () => {
  assert.throws(
    () => compile("[card titel=x]y[/card]"),
    (error) => {
      assert.ok(error instanceof BbxError);
      assert.equal(error.diagnostics[0].code, "BBX202");
      assert.match(error.message, /^1:7 `\[card\]` has no `titel` attribute \(did you mean `title`\?\)/);
      return true;
    },
  );
});

test("check, lint, fix and format", () => {
  const diagnostics = check("[button action=cart.ad]x[/button]", { actions: ["cart.add"] });
  assert.equal(diagnostics[0].code, "BBX207");
  assert.equal(diagnostics[0].hint, "did you mean `cart.add`?");
  assert.deepEqual(check("{{user.nmae}}", { data: { user: { name: "x" } } }).map((d) => d.hint), ["did you mean `name`?"]);

  assert.deepEqual(lint("[img]/a.png[/img]").map((d) => d.code), ["img-alt"]);
  assert.deepEqual(lint("[img]/a.png[/img]", { rules: { "img-alt": "off" } }), []);
  assert.equal(fix("[img]/a.png[/img]"), '[img alt=""]/a.png[/img]');

  assert.equal(format("[CARD title=x]\nhi\n[/CARD]"), "[card title=x]\n  hi\n[/card]\n");
  assert.throws(() => format("[b]x"), BbxError);
});

test("parse, catalog and metadata", () => {
  const { ast, diagnostics } = parse("[b]x");
  assert.equal(ast.children[0].name, "b");
  assert.equal(diagnostics[0].range.start.line, 1);
  assert.ok(components.some((c) => c.name === "card" && c.attrs.some((a) => a.name === "title")));
  assert.ok(lintRules.some((r) => r.name === "img-alt"));
  assert.match(version, /^\d+\.\d+\.\d+/);
});

test("cli: check, lint --fix, fmt --check", () => {
  const dir = mkdtempSync(join(tmpdir(), "bbx-"));
  const file = join(dir, "post.bbx");
  writeFileSync(file, "[img]/a.png[/img]\n");
  const run = (...args) => {
    try {
      return { code: 0, out: execFileSync(process.execPath, [cli, ...args], { cwd: dir, encoding: "utf8" }) };
    } catch (error) {
      return { code: error.status, out: error.stdout };
    }
  };
  assert.equal(run("check", file).code, 0);
  assert.match(run("lint", file).out, /img-alt/);
  run("lint", file, "--fix");
  assert.equal(readFileSync(file, "utf8"), '[img alt=""]/a.png[/img]\n');
  writeFileSync(file, "[b]broken");
  assert.equal(run("check", file).code, 1);
  writeFileSync(file, "[CARD]x[/CARD]");
  assert.equal(run("fmt", "--check", file).code, 1);
  assert.equal(run("fmt", file).code, 0);
  assert.equal(readFileSync(file, "utf8"), "[card]x[/card]\n");
});

test("splits source into tokens", () => {
  // Offsets are string indexes, also after non-ASCII text.
  const source = "ñé 😀 [i]";
  assert.deepEqual(tokens(source).map((t) => source.slice(t.start, t.end)), ["[", "i", "]"]);
});

test("renderTree gives the platform-neutral view tree", () => {
  const tree = renderTree("[each {{items}} as=p][badge type={{p.kind}}]{{p.name}}[/badge][/each]\n[link=javascript:x]y[/link]", {
    items: [{ name: "A", kind: "success" }, { name: "B", kind: "evil" }],
  });
  assert.equal(tree.version, 2);
  assert.deepEqual(tree.children, [
    { type: "element", name: "badge", key: "0:#0.0", props: { type: "success" }, children: [{ type: "text", value: "A" }] },
    { type: "element", name: "badge", key: "0:#1.0", props: { type: "neutral" }, children: [{ type: "text", value: "B" }] },
    // A newline next to [each] is a space.
    { type: "text", value: " " },
    { type: "element", name: "url", key: "2", children: [{ type: "text", value: "y" }] },
  ]);
  const template = compile("[button action=cart.add value={{id}}]Add[/button]");
  assert.deepEqual(template.renderTree({ id: 7 }).children[0].props, {
    action: "cart.add",
    value: 7,
    variant: "primary",
    type: "button",
  });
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
  assert.equal(template.renderText({ user: "Ada" }), "Ref: Ada");
  assert.equal(renderText(source, { user: "Ada" }, options), "Ref: Ada");
  const chip = template.components().find((c) => c.name === "user-chip");
  assert.equal(chip.file, "chips.bbx");
  assert.deepEqual(chip.props.map((p) => [p.name, p.type.kind, p.required]), [["name", "text", true], ["tone", "enum", false]]);
  const [problem] = check("[user-chip]", options);
  assert.equal(problem.code, "BBX205");
});

test("component libraries: renderText, renderTree and the cli", () => {
  const library = "[component name=x-link][prop name=href type=url][prop name=label][url={{href}}]{{label}}[/url][/component]";
  const source = '[x-link href="https://a.b" label=hi]';
  const components = { "lib.bbx": library };
  assert.equal(renderText(source, {}, { components }), "hi (https://a.b)");
  assert.deepEqual(renderTree(source, {}, { components }).children[0], {
    type: "element",
    name: "url",
    key: "0.2",
    props: { href: "https://a.b" },
    children: [{ type: "text", value: "hi" }],
  });

  const dir = mkdtempSync(join(tmpdir(), "bbx-"));
  writeFileSync(join(dir, "lib.bbx"), library + "\n[component name=bad]x[/component]\n");
  writeFileSync(join(dir, "page.bbx"), source + "\n");
  const run = (...args) => {
    try {
      return { code: 0, out: execFileSync(process.execPath, [cli, ...args], { cwd: dir, encoding: "utf8" }) };
    } catch (error) {
      return { code: error.status, out: error.stdout };
    }
  };
  // Without the library, the tag is unknown; with it, only the library's own error shows, once.
  assert.match(run("check", "page.bbx").out, /unknown component/);
  const checked = run("check", "page.bbx", "--components", "lib.bbx");
  assert.equal(checked.code, 1);
  assert.equal(checked.out.match(/BBX301/g)?.length, 1, checked.out);
  assert.match(checked.out, /lib\.bbx:2:/);
  assert.doesNotMatch(checked.out, /unknown component/);
  assert.match(run("render", "page.bbx", "--components", "lib.bbx", "--tree").out, /"href": "https:\/\/a\.b"/);
  assert.match(run("render", "page.bbx", "--components", ".", "--text").out, /hi \(https:\/\/a\.b\)/);
});

test("hostTypes: the props of host components, and the cli", () => {
  const library = `[component name=site-filters host doc="Filter   bar */"]
  [prop name=filters type=any required]
  [prop name=page-size type=int default=20 doc="Rows"]
  [prop name=tone type=enum values="a, b"]
  [prop name=choices type=options]
[/component]
[component name=my-card][slot][/component]
[component name=a-clock host][/component]`;
  const expected = `// Generated by \`bbxlang types\`. Do not edit by hand.

/** The props of each host component: what the documents of this app can ask it to draw. */
export interface BbxHosts {
  "a-clock": {};
  /** Filter bar *\\/ */
  "site-filters": {
    filters: unknown;
    /** Rows */
    pageSize: number;
    tone?: "a" | "b";
    choices?: { value: string; label: string }[];
  };
}
`;
  assert.equal(hostTypes({ "lib.bbx": library }), expected);
  assert.throws(() => hostTypes({ "lib.bbx": "[component name=bad]x[/component]" }), /not a valid component name/);

  const dir = mkdtempSync(join(tmpdir(), "bbx-"));
  writeFileSync(join(dir, "lib.bbx"), library);
  writeFileSync(join(dir, "bad.bbx"), "[component name=bad]x[/component]");
  const run = (...args) => spawnSync(process.execPath, [cli, "types", ...args], { cwd: dir, encoding: "utf8" });
  assert.equal(run("lib.bbx").stdout, expected);
  assert.equal(run().status, 2);
  assert.equal(run("lib.bbx", "--out").status, 2);
  assert.equal(run("bad.bbx").status, 1);
  assert.match(run("bad.bbx").stdout, /bad\.bbx:1:.*BBX301/);
  writeFileSync(join(dir, "bbxlang.config.json"), '{ "components": "lib.bbx" }');
  assert.equal(run("--out", "hosts.ts", "--check").status, 1);
  assert.equal(run("--out", "hosts.ts").status, 0);
  assert.equal(readFileSync(join(dir, "hosts.ts"), "utf8"), expected);
  assert.equal(run("--out", "hosts.ts", "--check").status, 0);
});

test("deps lists data paths, roots and actions", () => {
  const source = '[each {{teams}} as=t][user name={{t.name}} flag={{t.country}}][if {{last}}].[/if][/each][form action=team.join][field name=code required][/form][pagination page={{page.n}} pages={{page.total}} action=page.go]';
  const expected = {
    values: ["page.n", "page.total", "teams", "teams[].country", "teams[].name"],
    roots: ["page", "teams"],
    actions: [
      { name: "page.go", type: "pagination", fields: [] },
      { name: "team.join", type: "form", fields: [{ name: "code", type: "text", required: true }] },
    ],
  };
  assert.deepEqual(deps(source), expected);
  assert.deepEqual(compile(source).deps(), expected);
});

test("has no HTML: that is @bbxlang/html", async () => {
  const api = await import("../dist/index.js");
  assert.ok(!("render" in api) && !("highlight" in api));
  assert.ok(!("render" in api.Template.prototype));
  assert.ok(!("slots" in components[0]));
});

test("host components stay in the tree, with keys", () => {
  const components = { "app.bbx": "[component name=x-player host][prop name=src type=url required][/component]" };
  const source = "[each {{songs}} as=s key=code][x-player src={{s.src}}]{{s.name}}[/x-player][/each]";
  const songs = [{ code: "a", src: "/a.mp3", name: "A" }, { code: "b", src: "javascript:alert(1)", name: "B" }];
  assert.deepEqual(renderTree(source, { songs }, { components }).children, [
    { type: "host", name: "x-player", key: "0:a.0", props: { src: "/a.mp3" }, children: [{ type: "text", value: "A" }] },
    { type: "text", value: "B" },
  ]);
  assert.equal(compile("x", { components }).components()[0].host, true);
  assert.equal(check("x[component name=x-a host][/component]")[0].code, "BBX306");
});

test("styles: in the tree, with their properties", async () => {
  const { styleProperties, format, lint } = await import("../dist/index.js");
  const source = "[style] a { padding: sm; } [/style][box style=a]x[/box]";
  const tree = renderTree(source);
  const key = tree.children[0].props.style;
  assert.deepEqual(tree.styles[key], [{ set: { "padding-top": { space: "sm" }, "padding-right": { space: "sm" }, "padding-bottom": { space: "sm" }, "padding-left": { space: "sm" } } }]);
  const [found] = check("[style] a { paddin: sm; } [/style][box style=a]x[/box]");
  assert.deepEqual([found.code, found.hint], ["BBX401", "did you mean `padding`?"]);
  assert.equal(lint("[style] a { gap: 0; } [/style]x")[0].code, "unused-style");
  assert.equal(format("[style]a{gap:0}[/style]"), "[style]\na { gap: 0; }\n[/style]\n");
  const display = styleProperties.find((property) => property.name === "display");
  assert.deepEqual(display.values, ["block", "flex", "inline-flex", "grid", "none"]);
});
