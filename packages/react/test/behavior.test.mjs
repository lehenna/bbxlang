import assert from "node:assert/strict";
import { test } from "node:test";
import { renderToString } from "react-dom/server";
import * as React from "react";

import { renderView } from "../../html/dist/index.js";
import { hydrate } from "../../html/dist/runtime.js";
import { BbxActions, BbxView, useBbxAction } from "../dist/index.js";
import { act, complaints, h, mount } from "./helpers.mjs";

const click = async (target, init = {}) => {
  const event = new window.MouseEvent("click", { bubbles: true, cancelable: true, button: 0, ...init });
  await act(async () => { target.dispatchEvent(event); });
  return event;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const view = (source, data, options) => renderView(source, data, options);

test("actions: a button, a form and a field, with the latest functions", async () => {
  const calls = [];
  const source = `[button action=add value={{id}}]Add[/button]
    [form action=save][field name=email value=a@b.c][field name=ok type=checkbox value=true][button]Go[/button][/form]
    [field name=sort type=select options="a,b" action=sort]`;
  const show = (tag, id) => h(BbxView, { view: view(source, { id }), actions: { add: (value) => calls.push([tag, value]), save: (form) => calls.push([tag, form]), sort: (value) => calls.push([tag, value]) } });
  const page = await mount(show("one", 1));
  await click(page.$("button[data-bbx-action=add]"));
  await page.update(show("two", 2));
  await click(page.$("button[data-bbx-action=add]"));
  await act(async () => { page.$("form").dispatchEvent(new window.Event("submit", { bubbles: true, cancelable: true })); });
  page.$("select").value = "b";
  await act(async () => { page.$("select").dispatchEvent(new window.Event("change", { bubbles: true })); });
  assert.deepEqual(calls, [["one", 1], ["two", 2], ["two", { email: "a@b.c", ok: true }], ["two", "b"]]);
  await page.unmount();
});

test("fields with several values: a list in the form, and when one changes", async () => {
  const calls = [];
  const source = `[form action=save][field name=mods type=checkboxes options="hd, hr, dt" value={{mods}} action=mods]
    [field name=tags type=select multiple options="a, b, c" value="a, c"][field name=on type=switch][field name=logo type=file][/form]`;
  const data = { mods: ["hd", "dt"] };
  const actions = { save: (form) => calls.push(form), mods: (value) => calls.push(value) };
  const page = await mount(h(BbxView, { view: view(source, data), actions }));
  await click(page.$("input[value=hr]"));
  const form = page.$("form");
  await act(async () => { form.dispatchEvent(new window.Event("submit", { bubbles: true, cancelable: true })); });
  assert.deepEqual(calls.at(-1), { mods: ["hd", "hr", "dt"], tags: ["a", "c"], on: false, logo: null });
  assert.deepEqual(calls[0], ["hd", "hr", "dt"]);
  await page.unmount();
});

test("countdown: how much is left, each second, and then its text", async () => {
  const at = (ms) => new Date(Date.now() + ms).toISOString();
  const source = '[countdown={{to}} done=Started]';
  const page = await mount(h(BbxView, { view: view(source, { to: at(2 * 86_400_000 + 3_600_500) }), locale: "en" }));
  assert.match(page.$("time").textContent, /^2d 1h 0m [01]s$/);
  await page.update(h(BbxView, { view: view(source, { to: at(900) }), locale: "en" }));
  assert.equal(page.$("time").textContent, "1s");
  await act(() => wait(2100));
  assert.equal(page.$("time").textContent, "Started");
  await page.unmount();

  const box = document.createElement("div");
  box.innerHTML = `<time datetime="${at(5000)}" data-bbx-countdown>x</time><time datetime="nope" data-bbx-countdown>text</time>`;
  const stop = hydrate(box, { locale: "en" });
  assert.match(box.firstChild.textContent, /^[45]s$/);
  assert.equal(box.lastChild.textContent, "text");
  stop();
  const text = box.firstChild.textContent;
  await wait(1100);
  assert.equal(box.firstChild.textContent, text);
});

test("icons: an app draws all of them", async () => {
  const icon = ({ name }) => h("i", { "data-name": name });
  const page = await mount(h(BbxView, { view: view("[icon=mine][button href=/a icon=trophy]x[/button][stat=a value=1 icon=users]", {}, { keep: ["icon"] }), components: { icon } }));
  assert.deepEqual([...page.container.querySelectorAll("i")].map((one) => one.dataset.name), ["mine", "trophy", "users"]);
  assert.equal(page.$("svg"), null);
  await page.unmount();
});

test("actions inside actions: each runs once, and the inner one adds to the outer", async () => {
  const calls = [];
  const errors = [];
  const inner = h(BbxView, { view: view("[button action=a]A[/button][button action=b]B[/button][button action=c]C[/button]"), actions: { b: () => calls.push("inner b") } });
  const page = await mount(h(BbxActions, { actions: { a: () => calls.push("a"), b: () => calls.push("outer b") }, onError: (error, name) => errors.push(name) }, inner));
  for (const name of "abc") await click(page.$(`[data-bbx-action=${name}]`));
  assert.deepEqual(calls, ["a", "inner b"]);
  assert.deepEqual(errors, ["c"]);
  await page.unmount();
});

test("hydrate inside hydrate: the page has its own, then those of the site, and one error if nobody has it", () => {
  const calls = [];
  const errors = [];
  const box = document.createElement("div");
  box.innerHTML = '<section><button data-bbx-action="save"></button><button data-bbx-action="like"></button><button data-bbx-action="nope"></button></section>';
  document.body.append(box);
  const onError = (_, name) => errors.push(name);
  const stops = [
    hydrate(document, { actions: { save: () => calls.push("site save"), like: () => calls.push("site like") }, onError }),
    hydrate(box.firstChild, { actions: { save: () => calls.push("page save") }, onError }),
  ];
  for (const button of box.querySelectorAll("button")) button.click();
  assert.deepEqual(calls, ["page save", "site like"]);
  assert.deepEqual(errors, ["nope"]);
  stops[1]();
  box.querySelector("button").click();
  assert.equal(calls.at(-1), "site save");
  stops[0]();
  box.remove();
});

test("useBbxAction: always the same function, with the latest action", async () => {
  const calls = [];
  const functions = new Set();
  const Player = ({ songId, html, children }) => {
    const play = useBbxAction("play");
    functions.add(play);
    return h("button", { ...html, onClick: () => play(songId) }, children);
  };
  const components = { "x-player": Player };
  const libraries = { "x.bbx": "[component name=x-player host][prop name=song-id type=int][/component]" };
  const show = (tag) => h(BbxActions, { actions: { play: (id) => calls.push([tag, id]) } }, h(BbxView, { view: view("[x-player song-id=7]Play[/x-player]", {}, { components: libraries, keep: ["x-player"] }), components }));
  const page = await mount(show("one"));
  await page.update(show("two"));
  await click(page.$("button"));
  assert.deepEqual(calls, [["two", 7]]);
  assert.equal(functions.size, 1);
  await page.unmount();
});

test("an action that fails or is missing goes to onError; one that waits is busy", async () => {
  const errors = [];
  let end;
  const actions = { fail: async () => { throw new Error("no"); }, wait: () => new Promise((done) => { end = done; }) };
  const page = await mount(h(BbxView, { view: view("[button action=fail]a[/button][button action=wait]b[/button][button action=toString]c[/button]"), actions, onError: (error, name) => errors.push(name) }));
  await click(page.$("[data-bbx-action=fail]"));
  await click(page.$("[data-bbx-action=toString]"));
  assert.deepEqual(errors, ["fail", "toString"]);
  const wait = page.$("[data-bbx-action=wait]");
  await click(wait);
  assert.equal(wait.getAttribute("aria-busy"), "true");
  await act(async () => end());
  assert.equal(wait.getAttribute("aria-busy"), null);
  await page.unmount();
});

test("what the reader did stays when the view changes", async () => {
  const source = `[if {{alert}}][alert]{{alert}}[/alert][/if]
    [tabs][tab title=One]{{n}}[/tab][tab title=Two][field name=q value=first][field name=s type=select options="a,b"][field name=t type=textarea][/tab][/tabs]
    [details title=More]{{n}}[/details]`;
  const show = (data) => h(BbxView, { view: view(source, data), actions: {} });
  const page = await mount(show({ n: 1 }));
  const input = page.$("input");
  await click(page.$("[data-bbx-tab='1']"));
  input.focus();
  input.value = "written";
  page.$("select").value = "b";
  page.$("textarea").value = "long";
  page.$("details").open = true;
  await page.update(show({ n: 2, alert: "New" }));
  assert.equal(page.$("input"), input);
  assert.equal(document.activeElement, input);
  assert.deepEqual([input.value, page.$("select").value, page.$("textarea").value, page.$("details").open], ["written", "b", "long", true]);
  assert.deepEqual([...page.container.querySelectorAll("[data-bbx-panel]")].map((panel) => panel.hidden), [true, false]);
  assert.deepEqual([...page.container.querySelectorAll("[data-bbx-tab]")].map((tab) => tab.getAttribute("aria-selected")), ["false", "true"]);
  assert.match(page.container.textContent, /New/);
  assert.match(page.$("[data-bbx-panel]").textContent, /2/);
  await page.unmount();
});

test("the value of a field is the first one, until its form is reset", async () => {
  const show = (value) => h(BbxView, { view: view("[form][field name=q value={{value}}][field name=t type=textarea value={{value}}][/form]", { value }) });
  const page = await mount(show("one"));
  await page.update(show("two"));
  assert.deepEqual([page.$("input").value, page.$("textarea").value], ["one", "one"]);
  page.$("form").reset();
  assert.deepEqual([page.$("input").value, page.$("textarea").value], ["two", "two"]);
  await page.unmount();
});

test("items move with their state", async () => {
  const show = (ids) => h(BbxView, { view: view("[each {{items}} as=i][field name={{i.id}}][/each]", { items: ids.map((id) => ({ id })) }) });
  const page = await mount(show(["a", "b"]));
  const a = page.$("[name=a]");
  a.value = "written";
  await page.update(show(["c", "b", "a"]));
  assert.equal(page.$("[name=a]"), a);
  assert.deepEqual([...page.container.querySelectorAll("input")].map((input) => input.name), ["c", "b", "a"]);
  await page.unmount();
});

test("inert HTML changes only if its text does", async () => {
  const show = (n, text) => h(BbxView, { view: view("[card title=A][copy=x]x[/copy]{{text}}[/card][field name=q value={{n}}]", { n, text }) });
  const page = await mount(show(1, "a"));
  const copy = page.$("[data-bbx-copy]");
  await page.update(show(2, "a"));
  assert.equal(page.$("[data-bbx-copy]"), copy);
  await page.update(show(2, "b"));
  assert.match(page.$(".bbx-card").textContent, /b/);
  await page.unmount();
});

test("time: the text of the author when it hydrates, then the one of the reader", async () => {
  const at = "2026-03-01T12:00:00Z";
  const element = h(BbxView, { view: view(`[time at="${at}" format=date]first[/time][time at="${at}" format=date]the [b]first[/b][/time][time at=nope format=date]kept[/time]`), locale: "es" });
  const html = renderToString(element);
  assert.match(html, /first/);
  const said = await complaints(async () => {
    const page = await mount(element, html);
    const times = [...page.container.querySelectorAll("time")];
    const text = new Date(at).toLocaleString("es", { dateStyle: "medium" });
    assert.deepEqual(times.map((time) => time.textContent), [text, text, "kept"]);
    assert.equal(times[0].title, new Date(at).toLocaleString("es"));
    await page.unmount();
  });
  assert.deepEqual(said, []);
});

test("onNavigate and onPrefetch: links of the site, and only plain clicks", async () => {
  const went = [];
  const near = [];
  const source = `[url=/a?b=1#c]in[/url][url=https://other.test/]out[/url][url=/new newtab]tab[/url][url=#here]hash[/url][pagination page=2 pages=3 href="?page={page}"]`;
  const page = await mount(h(BbxView, { view: view(source), onNavigate: (href) => went.push(href), onPrefetch: (href) => near.push(href) }));
  const links = [...page.container.querySelectorAll("a")];
  // jsdom cannot navigate: whatever is left to the browser stops here.
  const stop = (event) => { event.left = !event.defaultPrevented; event.preventDefault(); };
  document.body.addEventListener("click", stop);
  const left = [];
  for (const link of links.slice(0, 4)) left.push((await click(link)).left);
  assert.deepEqual(left, [false, true, true, true]);
  for (const init of [{ ctrlKey: true }, { metaKey: true }, { shiftKey: true }, { button: 1 }]) assert.equal((await click(links[0], init)).left, true);
  await click(links.at(-1));
  assert.deepEqual(went, ["/a?b=1#c", "/shop?page=3"]);
  const over = (target) => target.dispatchEvent(new window.MouseEvent("pointerover", { bubbles: true }));
  // Crossing them asks for nothing; staying does, once.
  for (const link of links) over(link);
  over(page.container.firstChild.firstChild);
  await wait(120);
  assert.deepEqual(near, []);
  for (const link of [links[0], links[1], links[2], links[0]]) {
    over(link);
    await wait(50);
    over(link.firstChild.parentNode);
    await wait(60);
  }
  assert.deepEqual(near, ["/a?b=1#c"]);
  document.body.removeEventListener("click", stop);
  await page.unmount();
});

/** Sends a form as the browser does, and tells whether it was left to it. */
async function submit(form, submitter) {
  let left;
  const last = (event) => { left = !event.defaultPrevented; event.preventDefault(); };
  await act(async () => {
    // After the listener that `listen` adds while the event goes up.
    const add = () => window.addEventListener("submit", last, { once: true });
    document.addEventListener("submit", add, { once: true });
    form.requestSubmit(submitter);
  });
  return left;
}

test("onNavigate: search forms go where the browser would", async () => {
  const went = [];
  const box = document.createElement("div");
  document.body.append(box);
  const stop = hydrate(document, { onNavigate: (href, event, element) => { went.push([href, event.type, element.localName]); } });
  const fields = '<input name="q" value="a b&c"><input name="empty"><input name="off" value="x" disabled><input type="checkbox" name="no"><input name="action" value="1">';
  const sent = "q=a+b%26c&empty=&action=1";
  for (const [form, expected] of [
    [`<form action="/search?old=1#top">${fields}`, `/search?${sent}#top`],
    [`<form method="GET" target="_self">${fields}`, `/shop?${sent}`],
    [`<form action="https://site.test/x">${fields}`, `/x?${sent}`],
    ['<form action="/none?old=1">', "/none"],
    ['<form action="/a"><button name="go" value="1">', "/a?go=1"],
    ['<form method="post" action="/a"><button formmethod="get" formaction="/b">', "/b"],
    ['<form action="/a"><button formmethod="post">', null],
    ['<form action="/a"><button formtarget="_blank">', null],
    ['<form action="/a" target="_blank"><button formtarget="_self">', "/a"],
    ['<form action="https://other.test/">', null],
    ['<form action="https://site.test.evil.test/">', null],
    ['<form action="http://[">', null],
    ['<form action="/a" method="post">', null],
    ['<form action="/a" method="dialog">', null],
    ['<form action="/a" target="other">', null],
  ]) {
    box.innerHTML = form;
    went.length = 0;
    const left = await submit(box.firstChild, box.querySelector("button") ?? undefined);
    assert.deepEqual(went, expected === null ? [] : [[expected, "submit", "form"]], form);
    assert.equal(left, expected === null, form);
  }
  // Prevented by who draws it, also further out than the root.
  went.length = 0;
  box.innerHTML = '<form action="/a">';
  const prevent = (event) => event.preventDefault();
  document.addEventListener("submit", prevent);
  assert.equal(await submit(box.firstChild), false);
  document.removeEventListener("submit", prevent);
  assert.deepEqual(went, []);
  stop();
  assert.equal(await submit(box.firstChild), true);
  box.remove();
});

test("onNavigate: the form of a document, and one with its own handler in React", async () => {
  const went = [];
  const page = await mount(h(BbxActions, { onNavigate: (href) => went.push(href), actions: { save: () => went.push("save") } },
    h(BbxView, { view: view("[form][field name=q value=x][/form][form action=save][field name=q][/form]") }),
    h("form", { id: "own", action: "/own", onSubmit: (event) => { event.preventDefault(); went.push("own"); } })));
  for (const form of page.container.querySelectorAll("form")) assert.equal(await submit(form), false);
  assert.deepEqual(went, ["/shop?q=x", "save", "own"]);
  await page.unmount();
});

test("onNavigate: its element is busy until the page arrives, and errors go to onError", async () => {
  const ends = [];
  const errors = [];
  const page = await mount(h(BbxView, { view: view("[url=/a]a[/url][form][field name=q][/form]"), onError: (error, name) => errors.push([error.message, name]), onNavigate: () => new Promise((end, fail) => ends.push([end, fail])) }));
  const [link, form] = [page.$("a"), page.$("form")];
  await click(link);
  assert.equal(link.getAttribute("aria-busy"), "true");
  await act(async () => ends[0][1](new Error("offline")));
  assert.equal(link.getAttribute("aria-busy"), null);
  assert.deepEqual(errors, [["offline", "navigate"]]);
  // A filter changes again before its page arrives: it waits for the last one.
  await submit(form);
  await submit(form);
  await act(async () => ends[1][0]());
  assert.equal(form.getAttribute("aria-busy"), "true");
  await act(async () => ends[2][0]());
  assert.equal(form.getAttribute("aria-busy"), null);
  await page.unmount();
});

test("tabs that come and go: the open one stays, or the first one is", async () => {
  const source = "[tabs][if {{a}}][tab title=A]a[/tab][/if][each {{l}} as=t][tab title={{t.id}}]{{t.id}}[field name={{t.id}}][/tab][/each][/tabs]";
  const show = (a, ...ids) => h(BbxView, { view: view(source, { a, l: ids.map((id) => ({ id })) }) });
  const state = () => [...page.container.querySelectorAll("[data-bbx-tab]")].map((tab, i) => {
    const panel = page.container.querySelectorAll("[data-bbx-panel]")[i];
    assert.equal(tab.getAttribute("aria-selected") === "true", !panel.hidden);
    return panel.hidden ? tab.textContent : `*${tab.textContent}`;
  }).join(" ");
  const page = await mount(show(false, "x", "y"));
  assert.equal(state(), "*x y");
  await click(page.$("[data-bbx-tab='1']"));
  const input = page.$("[name=y]");
  input.value = "written";
  await page.update(show(true, "z", "x", "y"));
  assert.equal(state(), "A z x *y");
  assert.equal(page.$("[name=y]"), input);
  await page.update(show(true, "x"));
  assert.equal(state(), "*A x");
  await page.unmount();
});

test("link: every link of the view", async () => {
  const seen = [];
  const Link = ({ children, ...props }) => (seen.push(props.href), h("a", { ...props, "data-mine": "" }, children));
  const page = await mount(h(BbxView, { view: view("[p][url=/a]a [b]b[/b][/url][/p][card title=A href=/c]x[/card]", {}, { links: "component" }), link: Link }));
  assert.equal(page.container.querySelectorAll("a").length, page.container.querySelectorAll("a[data-mine]").length);
  assert.ok(seen.includes("/a"));
  assert.match(page.$("a").innerHTML, /a <strong>b<\/strong>/);
  await page.unmount();
});

test("official components get their props, and the attributes of their first tag", async () => {
  let got;
  const Field = ({ html, children, ...props }) => ((got = { html, ...props }), h("input", { ...html, name: props.name }));
  const Audio = ({ html, src }) => h("audio", { ...html, src });
  const components = { field: Field, audio: Audio };
  const calls = [];
  const source = `[form action=save][field name=q label=Search required class=wide][button]Go[/button][/form][audio src=/a.mp3]`;
  const said = await complaints(async () => {
    const page = await mount(h(BbxView, { view: view(source, {}, { keep: ["field", "audio"] }), components, actions: { save: (form) => calls.push(form) } }));
    assert.equal(got.label, "Search");
    assert.equal(got.required, true);
    assert.match(got.html.className, /bbx-field.*wide/);
    page.$("input").value = "x";
    await act(async () => { page.$("form").dispatchEvent(new window.Event("submit", { bubbles: true, cancelable: true })); });
    assert.deepEqual(calls, [{ q: "x" }]);
    await page.unmount();
  });
  assert.deepEqual(said, []);
});

test("a component that is not there shows its content, and says so once", async () => {
  const element = () => h(BbxView, { view: { version: 1, children: [{ use: "constructor", children: ["inside"] }, { new: 1, children: [" and more"] }] } });
  const said = await complaints(async () => {
    const page = await mount(element());
    await page.update(element());
    assert.equal(page.container.textContent, "inside and more");
    await page.unmount();
  });
  assert.equal(said.length, 1);
  assert.match(said[0], /constructor/);
});

test("a view from somewhere else sets no handlers", async () => {
  const page = await mount(h(BbxView, { view: { version: 1, children: [["b", { onclick: "x()", onClick: "x()", class: "a" }, "b"]] } }));
  assert.equal(page.$("b").outerHTML, '<b class="a">b</b>');
  await page.unmount();
});

test("StrictMode: one call for each click", async () => {
  const calls = [];
  const page = await mount(h(React.StrictMode, null, h(BbxView, { view: view("[button action=a]A[/button]"), actions: { a: () => calls.push(1) } })));
  await click(page.$("button"));
  assert.equal(calls.length, 1);
  await page.unmount();
  document.body.replaceChildren();
});

test("styles: the CSS goes with the view, and once in React 19", async () => {
  const source = "[style] a { gap: md; } [/style][box style=a]x[/box]";
  const shown = view(source);
  const page = await mount(h(React.Fragment, null, h(BbxView, { view: shown }), h(BbxView, { view: view(source, { other: 1 }) })));
  const css = [...document.querySelectorAll("style")].filter((style) => style.textContent === shown.css.text);
  assert.equal(css.length, process.env.REACT === "18" ? 2 : 1);
  assert.ok(shown.css.text.includes(page.$(".bbx-box").classList[1]));
  await page.unmount();
  const kept = [];
  const custom = await mount(h(BbxView, { view: view("[style] a { gap: md; } [/style][audio src=/a.mp3 style=a]", null, { keep: ["audio"] }), components: { audio: (props) => kept.push(props) && null } }));
  assert.ok(!("style" in kept[0]));
  assert.match(kept[0].html.className, /^bbx-audio a-/);
  await custom.unmount();
});
