<p align="center">
  <a href="https://bbxlang.lehenna.com/">
    <img src="https://raw.githubusercontent.com/Lehenna/bbxlang/main/assets/logo.svg" alt="bbxlang" width="160">
  </a>
</p>

<p align="center">
  <a href="https://bbxlang.lehenna.com/docs/"><strong>Documentation</strong></a> ·
  <a href="https://bbxlang.lehenna.com/playground/"><strong>Playground</strong></a> ·
  <a href="https://github.com/Lehenna/bbxlang">GitHub</a>
</p>

Renders **bbxlang** (BBCode on steroids) as safe HTML, with a tiny browser
runtime and an optional theme. Compiled from Rust to WebAssembly, synchronous;
works in browsers, Node, Deno and Bun.

```sh
npm install @bbxlang/html
```

```ts
import { compile } from "@bbxlang/html";
import { hydrate } from "@bbxlang/html/runtime";
import "@bbxlang/html/bbxlang.css"; // optional default theme

const template = compile(`
Hi [b]{{user.name}}[/b]!
[each {{products}} as=p]
  [card title={{p.name}}]
    [button action=cart.add value={{p.id}}]Add to cart[/button]
  [/card]
[/each]`);

el.innerHTML = template.render({ user: { name: "Ada" }, products });
hydrate(el, { actions: { "cart.add": (id) => cart.add(id) } });
```

- `compile(source, { components?, classes?, origin?, lang?, messages? })` returns a `Template` with `render(data)`, `renderText(data)`, `renderTree(data)`, `deps()` and `components()`. It throws `BbxError` (with `.diagnostics`) on syntax errors.
- `render(source, data?, options?)` is a one-shot render for user content. It never throws; broken markup is recovered.
- `renderView(source, data?, { keep, links, …options })` gives the document to a web framework as JSON: nodes for what your app draws or has state, HTML for the rest. [`@bbxlang/react`](https://www.npmjs.com/package/@bbxlang/react) shows it ([docs](https://github.com/Lehenna/bbxlang/blob/main/docs/view.md)).
- `lang: "es"` shows the built-in texts (`Copy`, `Close`, "wrote:"…) in Spanish, and `messages` sets your own: see [languages](https://github.com/Lehenna/bbxlang/blob/main/docs/languages.md).
- `classes` adds your own classes to each `bbx-*` class; `slots` lists them by component.
- `origin: "https://site.com"` says which site is yours: its absolute links are written as paths, without the `rel` of outside links.
- `highlight(source, { colors?, prefix? })` returns highlighted bbxlang source. `[code=bbx]` blocks are highlighted automatically.
- `hydrate(root, { actions, onError })` from `@bbxlang/html/runtime` wires buttons, forms, fields and tabs, and links and search forms with `onNavigate`. It returns a function that undoes it.

Text and values are always escaped, and URLs, colors and sizes are validated
while rendering. Unknown tags, values and actions are reported by `check` and
`lint`, in [`bbxlang`](https://www.npmjs.com/package/bbxlang).

An editor with a preview needs both packages: `@bbxlang/html/editor` has them in one
WebAssembly module, 40% smaller than the two.

`@bbxlang/html/runtime` loads no WebAssembly, so pages rendered on the server only
ship the runtime (under 3 KB gzipped) to the browser.

## Links

- [Documentation](https://bbxlang.lehenna.com/docs/) and [playground](https://bbxlang.lehenna.com/playground/)
- [Repository](https://github.com/Lehenna/bbxlang), [changelog](https://github.com/Lehenna/bbxlang/blob/main/CHANGELOG.md) and [migration from 0.3.0](https://github.com/Lehenna/bbxlang/blob/main/docs/migration.md)

MIT © 2026 Lehenna and the bbxlang contributors.
