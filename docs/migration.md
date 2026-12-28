# Migrating to separate packages

Until 0.3.0, `bbxlang` was both the language and its HTML output. Now
`bbxlang` is only the language, and HTML has its own package. Templates do not
change, and the HTML is identical, except that relative links no longer have
`rel="nofollow noopener noreferrer"`: only imports do.

## JavaScript

```sh
npm install @bbxlang/html          # to render
npm install bbxlang                # also, if you use check, lint, format or the CLI
```

| Before | Now |
| --- | --- |
| `import { render, compile, highlight } from "bbxlang"` | `from "@bbxlang/html"` |
| `import { render, compile } from "bbxlang/render"` | `from "@bbxlang/html"` |
| `import { hydrate, formValues } from "bbxlang/runtime"` | `from "@bbxlang/html/runtime"` |
| `import "bbxlang/bbxlang.css"` | `import "@bbxlang/html/bbxlang.css"` |
| `import { check, lint, fix, format, parse, tokens, components } from "bbxlang"` | the same |
| `import tokens from "bbxlang/tokens.json"` | the same |
| `components.find((c) => c.name === "card").slots` | `slots.card`, with `import { slots } from "@bbxlang/html"` |

`renderText`, `renderTree`, `deps` and `BbxError` are in both packages. Import
them from the one you already load: each has its own WebAssembly module.

### `compile` checks less

`compile` of `@bbxlang/html` throws on syntax errors only, as `bbxlang/render`
did, and has no `actions` or `data` options. If you relied on it to reject
unknown tags, values or actions, call `check` first, ideally when the template
is saved or in your tests:

```ts
import { check } from "bbxlang";

const errors = check(source, { actions, data }).filter((d) => d.severity === "error");
```

`compile` of `bbxlang` still reports them all, and its `Template` has
`renderText`, `renderTree`, `deps` and `ast`, but not `render`.

### CLI

`check`, `lint`, `fmt`, `ast`, `deps`, `render --text` and `render --tree` do not
change. `render` as HTML and `highlight --html` need `@bbxlang/html` installed in
the same project.

## The view tree is version 2

Only if you read `renderTree` or `render_tree`:

- Elements may have a `key` ([Keys](tree.md#keys)). Nothing to do if you write
  the view once.
- There may be `host` nodes, if one of your libraries defines
  [host components](user-components.md#host-components). Show their `children`, or
  draw them.
- In Rust, `Node` is `#[non_exhaustive]`: add an arm such as
  `node => write(node.children())`.

## Rust

```toml
bbxlang-html = "0.8"
bbxlang = "0.8" # only for lint and format; bbxlang-html re-exports it
```

| Before | Now |
| --- | --- |
| `bbxlang::{compile, compile_with, render, render_with}` | `bbxlang_html::{…}` |
| `bbxlang::Template` (with `render`) | `bbxlang_html::Template`; it derefs to `bbxlang::Template` |
| `bbxlang::{highlight, highlight_with, HighlightOptions}` | `bbxlang_html::{…}` |
| `bbxlang::highlight::tokens(source)` | `bbxlang::tokens(source)` |
| `bbxlang::theme::Classes` | `bbxlang_html::Classes` |
| `bbxlang::Options { classes, components, .. }` | `bbxlang_html::Options { classes, language }`, where `language` is a `bbxlang::Options` |
| `Component::slots` in the catalog | `bbxlang_html::slots(name)`, `bbxlang_html::SLOTS` |
| `check`, `lint`, `fix`, `format`, `parse`, `deps`, `render_text`, `render_tree` | the same, in `bbxlang` |

The features `lint` and `fmt` belong to `bbxlang`; `bbxlang-html` only has
`check`, on by default.
