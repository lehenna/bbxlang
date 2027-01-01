// `node packages/html/bench/view.mjs` (after `npm run build`): what a page weighs
// as HTML, as a view and as a view with every element as a node, and how long it
// takes. A framework creates and hydrates one element per node.
import { gzipSync } from "node:zlib";

import { compile } from "../dist/index.js";

const list = (n, item) => Array.from({ length: n }, (_, i) => item(i));
const PAGES = {
  bracket: [
    `[bracket][each {{rounds}} as=r][round title={{r.name}}][each {{r.matches}} as=m]
      [matchup a={{m.a}} b={{m.b}} a-score={{m.x}} b-score={{m.y}} href={{m.href}} status={{m.status}}][/matchup]
    [/each][/round][/each][/bracket]`,
    { rounds: list(8, (r) => ({ id: r, name: `Round ${r}`, matches: list(2 ** (7 - r), (i) => ({ id: i, a: `Team ${i}`, b: `Team ${i + 1}`, x: i % 7, y: i % 5, href: `/m/${r}-${i}`, status: "Final" })) })) },
  ],
  shop: [
    `[form action=filter][field name=q label=Search][/form][grid cols=3][each {{items}} as=p]
      [card title={{p.name}} image={{p.image}} footer={{p.price}}]{{p.text}} [badge]{{p.tag}}[/badge]
      [button action=cart.add value={{p.id}}]Add[/button][/card]
    [/each][/grid]`,
    { items: list(200, (i) => ({ id: i, name: `Product ${i}`, image: `/p/${i}.webp`, price: `${i} €`, text: "A fine product.", tag: "New" })) },
  ],
  players: [
    `[table][each {{songs}} as=s][tr][td]{{s.name}}[/td][td][audio src={{s.src}}][/td][td][url={{s.href}}]Open[/url][/td][/tr][/each][/table]`,
    { songs: list(300, (i) => ({ id: i, name: `Song ${i}`, src: `/s/${i}.mp3`, href: `/songs/${i}` })) },
  ],
};

const count = (node) => {
  if (typeof node === "string") return 0;
  const children = Array.isArray(node) ? node.slice(2) : (node.children ?? []);
  return 1 + children.reduce((n, child) => n + count(child), 0);
};
const weigh = (text) => `${(text.length / 1024).toFixed(0)} / ${(gzipSync(text).length / 1024).toFixed(1)}`;
const time = (run) => {
  for (let i = 0; i < 20; i++) run();
  const start = performance.now();
  for (let i = 0; i < 50; i++) run();
  return `${((performance.now() - start) / 50).toFixed(2)} ms`;
};

const rows = {};
for (const [name, [source, data]] of Object.entries(PAGES)) {
  const template = compile(source);
  const html = template.render(data);
  const options = { keep: ["audio", "field"] };
  const view = template.renderView(data, options);
  rows[name] = {
    elements: html.match(/<[a-z]/g).length,
    nodes: (view.children ?? []).reduce((n, node) => n + count(node), 0),
    "HTML (KB / gzip)": weigh(html),
    "view (KB / gzip)": weigh(JSON.stringify(view)),
    render: time(() => template.render(data)),
    renderView: time(() => template.renderView(data, options)),
  };
}
console.table(rows);
