# The web view

`renderView` (JavaScript, `@bbxlang/html`) and `render_view` (Rust,
`bbxlang-html`) give a document to a web framework: **nodes for what your app
draws or has state, HTML for the rest**. It is plain JSON, so a server can make
it and a client show it.

It is the same markup as `render`, class by class. For platforms without HTML,
use the [view tree](tree.md). For React, [`@bbxlang/react`](react.md) shows it.

```ts
import { renderView } from "@bbxlang/html";

renderView(source, data, {
  components,                         // component libraries, as in render
  classes,
  origin: "https://site.com",         // your site: its absolute links become paths
  keep: ["site-filters", "field"],    // what your app draws
  links: "html",                      // or "component"
  withoutCss: false,                  // true: your page already has css(source)
});
```

```rust
let view = bbxlang_html::ViewOptions { keep: vec!["site-filters".into()], ..Default::default() };
template.render_view(&data, &view);                       // a compiled template
bbxlang_html::render_view(source, &data, &options, &view);
```

## Shape

```ts
type View = { version: 1; css?: { key: string; text: string } } & ({ html: string } | { children: ViewNode[] });

type ViewNode =
  | string                                                  // text, not escaped
  | [tag: string, attrs: Attrs | 0, ...children: ViewNode[]] // its key is attrs.key
  | { tag: string; attrs?: Attrs; key?: string; html: string }
  | { use: string; props?: object; attrs?: Attrs; key?: string; children?: ViewNode[] };

type Attrs = Record<string, string | true>;                 // true: no value (`disabled`)
```

- **`html`** at the top: nothing in the document needs a node.
- **`css`**: the CSS of its [styles](styles.md), when it has some. It is the same for
  any data; `key` changes with it, to put it once in the page.
- **`{ html }`**: an element whose content your framework sets at once
  (`innerHTML`) and never looks into. It is as safe as the output of `render`.
- **`{ use }`**: a component your app draws, with its validated props and its
  content.
- **`key`**: the [key of the view tree](tree.md#keys), for the elements that are
  nodes.

A bracket of 2,500 elements without anything of the app in it is one string:
the framework creates, compares and hydrates nothing inside.

## What is a node

- What is in `keep`.
- What has state in the browser: `field`, `form`, `tabs`, `details`, `spoiler`,
  `modal`, `video`, `audio`, `youtube`, and `time` with `format`.
- Links, only with `links: "component"`.
- Whatever has one of these inside.

Buttons with an `action`, `[copy]`, buttons that open a `[modal]` and links stay in
the HTML. Listen to events on the container, as `hydrate` does: `listen` and
`callAction`, in `@bbxlang/html/runtime`, are what an adapter needs for that, and
`timeText` writes the dates.

## `keep`

- **Host components**: the app gets their props. A
  [host](user-components.md#host-components) that is not in `keep` shows its
  fallback.
- **Official components**, by their catalog name (`url`, not `link`): `props`
  are the ones of the catalog, and `attrs` those of the first tag it would have
  (classes included), to keep its look and its `data-bbx-*`.
- `icon` is also each icon inside of another component: `{ use: "icon", props: { name } }`.
- `tabs` has one `{ use: "tab" }` for each tab, with its `title`.

## Nesting

Frameworks build exactly the elements they are given, but browsers do not:
reading HTML, they end a `<p>` when a `<div>` starts. The page would not match,
and hydration would fail. So the view changes the tag that cannot be there:

| In the document | In the view |
| --- | --- |
| A block, or a component of the app, inside `[p]` | The paragraph is `<div class="bbx-p">`. |
| A link in a link, a button in a button | The inner one is a `<span>`. |
| A form in a form, a list item in an item, a heading directly in a heading, a row or a cell out of a table | The inner one is a `<div>`. |
| Text or other tags out of the cells of a `[table]` | In a cell. |
| Rows directly in a `[table]` | In a `<tbody>`, like browsers do. |

`render` writes them as they are. The lint rule `html-nesting` finds them.

## Versioning

`version` changes only when this shape does. An adapter checks it, and shows the
`children` of what it does not know.
