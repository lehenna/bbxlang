[![bbxlang](assets/logo.svg)](https://bbxlang.lehenna.com/)

**BBCode on steroids.** A markup language with a parser, checker, linter, formatter and safe HTML renderer, for Rust and JavaScript.

[![crates.io](https://img.shields.io/badge/crates.io-bbxlang-e6822a?logo=rust&logoColor=white)![npm](https://img.shields.io/badge/npm-bbxlang-cb3837?logo=npm&logoColor=white)![docs.rs](https://img.shields.io/badge/docs.rs-bbxlang-1f6feb?logo=docsdotrs&logoColor=white)![MIT license](https://img.shields.io/badge/license-MIT-4d7c0f)](https://crates.io/crates/bbxlang)

**[Website](https://bbxlang.lehenna.com/)** · **[Documentation](https://bbxlang.lehenna.com/docs/)** · **[Playground](https://bbxlang.lehenna.com/playground/)**

The website and documentation are also available in [Spanish](https://bbxlang.lehenna.com/es/).

[![The bbxlang playground: a template on the left and its rendered store on the right](assets/screenshots/playground.png)](https://bbxlang.lehenna.com/playground/)

---

bbxlang is to BBCode what TypeScript is to JavaScript: every BBCode post is
already a valid `.bbx` file, and the new parts look and feel like BBCode. If
you know `[b]`, `[url=…]` and `[list]`, you already know bbxlang.

```bbx
[!-- Plain BBCode works as is --]
[b]Hello[/b] [url=https://example.com]docs[/url]

[!-- The one new idea: {{values}} --]
Hi [b]{{user.name}}[/b], you have {{cart.count}} items.

[if {{user.isAdmin}}]
  [alert type=warning]Admin mode[/alert]
[/if]

[each {{products}} as=p]
  [card title={{p.name}}]
    [img alt={{p.name}}]{{p.image}}[/img]
    [button action=cart.add value={{p.id}}]Add to cart[/button]
  [/card]
[empty]
  No products yet.
[/each]
```

bbxlang is the **language**; drawing it is up to a **renderer**, in its own
package. Everything is Rust, compiled to WebAssembly for npm:

| | Rust | npm |
| --- | --- | --- |
| **The language**: parser, checker, linter (with autofix), formatter, CLI, plain text and a platform-neutral [view tree](https://github.com/Lehenna/bbxlang/blob/main/docs/tree.md) | `bbxlang` | `bbxlang` |
| **HTML**: safe renderer, browser runtime and default theme | `bbxlang-html` | `@bbxlang/html` |
| **React**: documents with your own components in them, also from the server | | `@bbxlang/react` |
| **Astro**: documents as components, without JavaScript unless they need it | | `@bbxlang/astro` |

- **Familiar.** Classic BBCode tags, `[tag=value]`, `name=value` attributes. Nothing to unlearn.
- **Safe by default.** All text and values are escaped. URLs, colors and sizes go through allow-lists. No raw HTML.
- **Fast.** Templates compile once and render many times. A 14 KB post parses at about 50 MB/s, and a compiled template with 100 products renders in about 30 µs.
- **Helpful.** Errors come with line and column, a hint, and "did you mean `[card]`?".
- **Agnostic.** Actions are plain `data-bbx-`* attributes. Use the tiny runtime (under 3 KB gzipped) or wire them yourself in any framework.

## Quick start

### JavaScript / TypeScript

```sh
npm install @bbxlang/html
```

```ts
import { compile } from "@bbxlang/html";
import { hydrate } from "@bbxlang/html/runtime";
import "@bbxlang/html/bbxlang.css"; // optional default theme

const template = compile(source); // throws BbxError on syntax errors
el.innerHTML = template.render({ user: { name: "Ada" }, products });

hydrate(el, {
  actions: {
    "cart.add": (id) => cart.add(id),
    "newsletter.subscribe": (form) => api.subscribe(form), // { email: "…", terms: true }
  },
});
```

The packages are synchronous and work in browsers, Node 18+, Deno and Bun.
See the [API reference](https://bbxlang.lehenna.com/docs/api/).

### CLI

```sh
npx bbxlang check posts/            # errors and warnings
npx bbxlang lint posts/ --fix       # lint rules, with autofix
npx bbxlang fmt posts/              # format in place (--check for CI)
npx bbxlang render post.bbx --data data.json --text
```

`render` without `--text` prints HTML, with `@bbxlang/html` installed in the project.

### Rust

```toml
[dependencies]
bbxlang = "0.8"      # check, lint, format
bbxlang-html = "0.8" # compile, render
serde_json = "1" # template data is a serde_json::Value
```

```rust
let template = bbxlang_html::compile(source)?;
let html = template.render(&serde_json::json!({ "user": { "name": "Ada" } }));

let problems = bbxlang::lint(source, &bbxlang::LintOptions::default());
let pretty = bbxlang::format(source)?;
```

API reference on docs.rs: [bbxlang](https://docs.rs/bbxlang) and [bbxlang-html](https://docs.rs/bbxlang-html). The minimum supported Rust
version is 1.88 (edition 2024).

## Use only what you need

| npm import | What you get | Size (gzip) |
| --- | --- | --- |
| `bbxlang` | `check`, `lint`, `fix`, `format`, `parse`, `tokens`, `renderText`, `renderTree`, the catalog and the CLI | ~240 KB |
| `@bbxlang/html` | `compile`, `render`, `highlight`, `renderText`, `renderTree` | ~285 KB |
| `@bbxlang/html/runtime` | `hydrate` for actions and tabs, no WebAssembly | < 3 KB |
| `@bbxlang/react` | `BbxView`, `BbxActions` and `useBbxAction`, no WebAssembly | < 5 KB |

`@bbxlang/html` has the language inside its module, so rendering loads a single
one; only an editor with a live preview needs both. Rendering on the server and
hydrating in the browser only ships the runtime to the client.

In Rust, the tools are Cargo features of `bbxlang` (`check`, `lint`, `fmt`, all
on by default), and `bbxlang-html` turns on only `check`:

```toml
bbxlang-html = { version = "0.8", default-features = false } # parse + render
```

Without `check` (always, in `@bbxlang/html`), `compile` reports syntax errors
only. The HTML is just as safe: URLs, colors and sizes are validated while
rendering.

Coming from 0.3.0, where one package did everything? See
[Migrating to separate packages](https://github.com/Lehenna/bbxlang/blob/main/docs/migration.md).

## Documentation

The full guide, in English and Spanish, with live examples, is at
**[bbxlang.lehenna.com/docs](https://bbxlang.lehenna.com/docs/)**.
The repository also has a [Markdown reference](docs/README.md):

- [Language guide](https://github.com/Lehenna/bbxlang/blob/main/docs/language.md): "if you know BBCode, you know bbxlang"
- [Components](https://github.com/Lehenna/bbxlang/blob/main/docs/components.md): every built-in tag and attribute
- [Your own components](https://github.com/Lehenna/bbxlang/blob/main/docs/user-components.md): `[component]`, `[prop]` and `[slot]`, and component libraries
- [View tree](https://github.com/Lehenna/bbxlang/blob/main/docs/tree.md): the platform-neutral result to build native views, PDF or anything else from
- [Web view](https://github.com/Lehenna/bbxlang/blob/main/docs/view.md): the document for React and other web frameworks, with your own components in it
- [React](https://github.com/Lehenna/bbxlang/blob/main/docs/react.md): documents in React, Next.js and Vite, with your components, actions and links
- [Astro](https://github.com/Lehenna/bbxlang/blob/main/docs/astro.md): documents as components of Astro
- [Write a renderer](https://github.com/Lehenna/bbxlang/blob/main/docs/renderers.md) and [what each component does](https://github.com/Lehenna/bbxlang/blob/main/docs/platforms.md): for platforms that do not exist yet
- [Styles](https://github.com/Lehenna/bbxlang/blob/main/docs/styles.md): `[style]`, written like CSS and the same on every platform
- [Theme and classes](https://github.com/Lehenna/bbxlang/blob/main/docs/theme.md): design tokens, light and dark, and mapping `bbx-*` classes to your design system
- [Tooling](https://github.com/Lehenna/bbxlang/blob/main/docs/tooling.md): check, lint, format, syntax highlighting, diagnostic codes, the CLI
- [Security](https://github.com/Lehenna/bbxlang/blob/main/docs/security.md): what the renderer guarantees
- [VS Code](https://github.com/Lehenna/bbxlang/tree/main/editors/vscode): highlighting, diagnostics, formatting and completion for `.bbx`

## Repository layout

| Path | What it is |
| --- | --- |
| `crates/bbxlang/` | The language: parser, checker, linter, formatter, evaluation and view tree |
| `crates/bbxlang-html/` | The HTML renderer |
| `crates/wasm/` | WebAssembly bindings, one module per npm package (not published) |
| `packages/bbxlang/` | npm `bbxlang`: TypeScript API and CLI |
| `packages/html/` | npm `@bbxlang/html`: TypeScript API, runtime and default theme |
| `packages/react/` | npm `@bbxlang/react`: the web view in React |
| `packages/astro/` | npm `@bbxlang/astro`: documents as components of Astro |
| `web/` | The website (Astro): landing, documentation written in bbxlang, playground |
| `editors/vscode/` | The VS Code extension |
| `docs/` | Markdown reference |
| `examples/` | Example templates, a small demo page, a Next.js app (`next/`) and an Astro site (`astro/`) |
| `tests/react-18/` | The oldest React supported, installed for the tests of `packages/react` |

## Contributing

Contributions are welcome: bug reports, documentation fixes, new lint rules or
components. Read [CONTRIBUTING.md](https://github.com/Lehenna/bbxlang/blob/main/CONTRIBUTING.md) to set up the project, and
[SECURITY.md](https://github.com/Lehenna/bbxlang/blob/main/SECURITY.md) to report a vulnerability privately.

## License

[MIT](https://github.com/Lehenna/bbxlang/blob/main/LICENSE) © 2026 bbxlang contributors.
