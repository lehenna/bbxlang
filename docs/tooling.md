# Tooling

The language lives in one crate and is exposed the same way in Rust, in
JavaScript (`bbxlang`) and on the command line (`npx bbxlang`). HTML is in
`bbxlang-html` (Rust) and `@bbxlang/html` (JavaScript).

| | Rust | JavaScript | CLI |
| --- | --- | --- | --- |
| HTML | `bbxlang_html::{compile, render, highlight}` | `compile`, `render`, `highlight` of `@bbxlang/html` | `bbxlang render`, with `@bbxlang/html` installed |
| Text and view tree | `compile`, `render_text`, `render_tree` | `compile`, `renderText`, `renderTree` | `bbxlang render --text \| --tree` |
| Check | `check` | `check` | `bbxlang check` |
| Lint | `lint`, `fix` | `lint`, `fix` | `bbxlang lint [--fix]` |
| Format | `format` | `format` | `bbxlang fmt [--check]` |
| AST | `parse` | `parse` | `bbxlang ast` |
| Data dependencies | `deps`, `Template::deps` | `deps`, `template.deps()` | `bbxlang deps` |
| Catalog | `catalog::COMPONENTS`, `lint::RULES` | `components`, `lintRules` | |

## Optional parts

Evaluating documents is the core. The tools are optional:

- **Rust:** Cargo features of `bbxlang`: `check`, `lint` (includes `check`) and `fmt`, all on by default. `bbxlang-html` turns on `check` only; with `default-features = false`, nothing.
- **npm:** `bbxlang` has the tools. `@bbxlang/html` has the language without them, in a single module with the renderer; `@bbxlang/html/runtime` has no WebAssembly.
- **An editor with a preview** needs both: `@bbxlang/html/editor` has everything of the two in one module (except `hostTypes` and `template.ast`), 40% smaller than loading them. Import it instead of them, and only in the editor.

Without `check` (always, in `@bbxlang/html`; not in its `editor`), `compile` fails only on syntax
errors: call `check` from `bbxlang` when you save a template, or in your tests. Rendering does not change: invalid or unsafe values are always
dropped while rendering.

## Diagnostics

Each problem has a code, a severity, a message, an optional hint and fix, and
a position. Lines are 1-based. Columns are 1-based and count UTF-16 units, as
editors do.

```
post.bbx:3:2 warning unknown tag `[crad]` [BBX201]
  │ [crad title="Hi"]
  │  ^^^^
  └ did you mean `card`?
```

Rendering never fails: broken markup is shown as text, and the problems are
reported next to the output. `compile` refuses errors so you notice them
early, while `render` is lossy and always produces something.

### Syntax (BBX1xx)

| Code | Meaning |
| --- | --- |
| BBX101 | A quoted value is missing its closing quote. |
| BBX102 | `{{` without `}}`. |
| BBX103 | Invalid expression, such as arithmetic, `?:`, `=` or a function call. |
| BBX104 | A tag is never closed. |
| BBX105 | A closing tag has no opening tag, so it is shown as text. |
| BBX106 | Malformed attribute. |
| BBX107 | `[!--` without `--]`. |
| BBX108 | `[else]`, `[elseif]` or `[empty]` outside its `[if]` or `[each]`. |
| BBX109 | `[if]`, `[elseif]` or `[each]` without a `{{value}}`. |
| BBX110 | Nesting deeper than 128 levels. |
| BBX111 | `[tag` without `]`, so it is shown as text (warning). |
| BBX112 | The same attribute is written twice. |

### Checks (BBX2xx)

| Code | Meaning |
| --- | --- |
| BBX201 | Unknown tag (warning, with a suggestion). |
| BBX202 | Unknown attribute. |
| BBX203 | Invalid value: a bad color, length, number or option. |
| BBX204 | Unsafe URL, such as `javascript:`. |
| BBX205 | A required attribute or content is missing. |
| BBX206 | A tag is in the wrong place, such as `[tab]` outside `[tabs]`. |
| BBX207 | Unknown action (only when you pass `actions`). |
| BBX208 | `action` must be written as plain text, not as `{{value}}`. |
| BBX209 | Unknown data path (warning, only when you pass sample `data`). |
| BBX301 | Invalid `[component]` or `[prop]`: a name without `-`, a nested definition, an `enum` without `values`, a default of the wrong type, a reserved or uppercase prop of a `host`. |
| BBX302 | Two components with the same name. |
| BBX303 | A component uses itself, directly or through others. |
| BBX304 | A `{{value}}` inside a component that is not one of its props. |
| BBX305 | A component, or the document, goes past a rendering limit (32 components deep, or the expansion budget): part of it never shows. |
| BBX306 | `host` in a document: only component libraries can define [host components](user-components.md#host-components). |
| BBX401 | Something wrong in a `[style]`: a property, a value, a name or the syntax. That part is ignored. |
| BBX402 | `style=` names a style that does not exist. |
| BBX403 | A document uses what only the [styles of libraries](styles.md#styles-in-documents-of-other-people) can. |
| BBX404 | A property of a style does nothing in that element, such as `gap` without `display: flex`. |

Pass what you know to make checks stricter:

```ts
check(source, {
  actions: ["cart.add", "profile.update"], // unknown actions become errors
  data: sampleData,                        // unknown {{paths}} become warnings
});
```

## Lint rules

`lint` runs `check` plus these rules. Levels are `off`, `info`, `warn` and
`error`.

| Rule | Default | Autofix | What it checks |
| --- | --- | --- | --- |
| `img-alt` | warn | ✓ | Images need `alt` text (`alt=""` for decorative images). |
| `empty-tag` | warn | ✓ | Formatting tags with nothing inside, such as `[b][/b]`. |
| `heading-order` | info | | Headings should not skip levels. |
| `duplicate-id` | warn | | Every `id` must be unique. |
| `button-text` | warn | | Buttons need visible text. |
| `field-label` | warn | | Fields need a `label` or at least a `placeholder`. |
| `max-depth` | warn | | More than 32 nested tags. |
| `prefer-https` | info | ✓ | Links and media should use `https://`. |
| `html-nesting` | warn | | What HTML does not allow, and browsers move: blocks in `[p]`, links in links, buttons in buttons, text or tags out of the cells of a `[table]`. |
| `unused-style` | warn | | A style that nothing uses. |
| `portable` | off | | `class=`, which only works on the web: use [styles](styles.md). |
| `each-empty` | off | | `[each]` without `[empty]`. |

```ts
lint(source, { rules: { "img-alt": "error", "each-empty": "warn" } });
const fixed = fix(source); // applies every autofix
```

## Formatter

`format` indents nested block tags by two spaces, normalizes tag names to
lowercase, trims trailing whitespace and keeps at most one blank line. Text,
`[code]` blocks and comments are kept exactly as written. It is idempotent and
refuses to format a file with syntax errors.

## CLI

```
bbxlang check  <files or dirs…>              Report errors and warnings
bbxlang lint   <files or dirs…> [--fix]      check + lint rules (and fix them)
bbxlang fmt    <files or dirs…> [--check]    Format files (or only check they are formatted)
bbxlang render <file> [--data data.json] [--classes classes.json] [--text | --tree]
bbxlang ast    <file>                        Print the AST as JSON
bbxlang deps   <file>                        Data paths, roots and actions it needs (JSON)
bbxlang types  [files or dirs…] [--out hosts.ts] [--check]
                                             TypeScript props of the host components of your libraries
bbxlang highlight <file> [--html]            Print it with colors (or as HTML spans)
```

`types` takes the libraries themselves, or those of `bbxlang.config.json`. It writes
`interface BbxHosts` ([React](react.md#their-types)); with `--check` it only says if the
file of `--out` is out of date.

`check`, `lint`, `render` and `deps` take `--components <file or dir>` (repeatable):
component libraries the documents can use. A library's own problems are
reported once, with its path; a library that is also checked is checked
without itself.

Directories are searched for `.bbx` files. The exit code is 1 when there are
errors, or when `fmt --check` finds unformatted files. Options are read from
`bbxlang.config.json` in the current directory:

```json
{ "actions": ["cart.add"], "rules": { "img-alt": "error" }, "data": "sample.json", "components": ["components/"] }
```

## Data dependencies

`deps(source)` (Rust `bbxlang::deps` / `Template::deps`, JS `deps` in both
`bbxlang` and `@bbxlang/html`, CLI `bbxlang deps`) lists what a template
needs before it is rendered:

```json
{
  "values": ["teams", "teams[].country", "teams[].name"],
  "roots": ["teams"],
  "actions": [{ "name": "team.join", "type": "form", "fields": [{ "name": "code", "type": "text", "required": true }] }]
}
```

- `values`: every data path read, sorted, list indexes normalized to `[]`.
  `[each]` aliases and the props of user components are followed back to the data.
  `index`, `first` and `last` are not data.
- `roots`: their top-level keys.
- `actions`: every static `action=`, `type` being the calling component
  (`button`, `form`, `field`, `pagination`…), with a form's fields.

## Syntax highlighting

`highlight(source, options?)` returns escaped HTML with one `<span class="bbx-hl-<kind>">` per token, and
`tokens(source)` returns the pieces (`{ kind, start, end }`) for editors. The first is in
`@bbxlang/html` (Rust `bbxlang_html::highlight`), the second in `bbxlang` (string indexes; in Rust `bbxlang::tokens`, byte spans).
`[code=bbx]` blocks are highlighted automatically when a document is rendered.

Colors are CSS variables in `bbxlang.css` (`--bbx-hl-tag`, `--bbx-hl-keyword`, …) with light and dark defaults;
override any of them. Without a stylesheet, pass `{ colors: { tag: "#c6ff3d" } }` and they are written inline
(invalid colors are dropped).

Kinds: `punctuation`, `tag`, `keyword` (`if`, `elseif`, `else`, `each`, `empty`), `attribute`, `string`
(attribute values), `delimiter` (`{{ }}`), `variable`, `number`, `constant` (`true`, `false`, `null`),
`operator`, `comment`, `escape` (`[[ ]]`).

`bbxlang highlight file.bbx` prints a file with colors in the terminal; `--html` prints the HTML (needs `@bbxlang/html`).

## Editors

`editors/vscode` is a VS Code extension built on the same engine: highlighting (your theme, the bbxlang palette
or your own colors with `bbxlang.colors`), diagnostics while you type, formatting, fix all and completion of tags and [styles](styles.md).
See [its README](../editors/vscode/README.md) to build and install it. Web editors can use `tokens`, `lint` and
`components` from `bbxlang` for colors, diagnostics and completion.
