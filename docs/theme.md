# Theme and classes

bbxlang renders semantic HTML with `bbx-*` classes. Three ways to style it,
which can be combined. For looks that also work out of the web, use
[styles](styles.md).

1. **The default theme**, `@bbxlang/html/bbxlang.css` (optional).
2. **Your own CSS** for the `bbx-*` classes.
3. **Your own classes**, added to each `bbx-*` class with the `classes` option.

## Default theme

- Every rule has zero specificity (`:where()`): any host CSS wins.
- Variables (`--bbx-primary`, `--bbx-space-md`, …) can be overridden on
  `:root` or on any container, to theme part of a page.
- Light by default, dark when the system prefers it. `data-bbx-scheme="dark"`
  or `"light"` on `<html>` or any container forces a scheme.

### Tokens

`crates/bbxlang/theme/tokens.json` is the single source of the default theme. It ships as
`bbxlang/tokens.json` (npm) and `bbxlang::theme::TOKENS` (Rust), for
renderers that do not use CSS (native apps, PDF, email).

```json
{ "version": 1, "color": { "primary": { "light": "#4f46e5", "dark": "#818cf8" }, "success": "#16a34a" }, "space": { "md": "1rem" } }
```

A value is either one string or `{ "light", "dark" }`. The variables block of
`packages/html/styles/bbxlang.css` is generated from it:

```sh
node scripts/gen-theme.mjs          # write
node scripts/gen-theme.mjs --check  # CI: fails when out of date
```

| Group | Variable |
| --- | --- |
| `color.<name>` | `--bbx-<name>` |
| `radius` | `--bbx-radius` |
| `screen.<name>` | Widths of `@media` in [styles](styles.md); no variable. |
| `font.<name>` | `--bbx-font-<name>` |
| `space.<name>` | `--bbx-space-<name>` |
| `text.<name>` | `--bbx-text-<name>` |
| `highlight.<name>` | `--bbx-hl-<name>` |
| `chart.<n>` | `--bbx-chart-<n>` (series colors of `[chart]`, 1–6) |

### Styles of the theme

How each component looks is written once, in [bbxlang's own styles](styles.md):
`crates/bbxlang/theme/theme.bbx`. The CSS has them, and other renderers get them
from `bbxlang::theme::styles()` (Rust), with a style for each slot:

| Style | For |
| --- | --- |
| `card` | The component. |
| `card__title` | A part of it. |
| `alert--error` | It, with that option. |
| `step--done__marker` | A part of one with that option. |

What only a web page has, such as tables, list markers and the controls of the
browser, is CSS in `bbxlang.css`. After a change in `theme.bbx`:

```sh
BBX_UPDATE=1 cargo test -p bbxlang-html --test theme
```

Two variables have no token: `--bbx-on-primary`, the text on the primary color (white by default),
for a light one; and `--bbx-bracket-column`, the width of a round of `[bracket]` (`15rem`).

## Host classes

```ts
render(source, data, { classes: { button: "btn", "button--primary": "btn-primary" } });
compile(source, { classes });
```

```rust
let options = bbxlang_html::Options { classes: bbxlang_html::Classes::new([("button", "btn")]), ..Default::default() };
bbxlang_html::render_with(source, &data, &options);
bbxlang_html::compile_with(source, &options)?;
```

- A **slot** is a `bbx-*` class without the prefix: blocks (`card`), elements
  (`card__title`) and modifiers (`alert--warning`, `align-center`).
- The host's classes are written right after the slot's class, never instead
  of it.
- Only the host sets them; documents cannot. Slots that are not lowercase
  identifiers and classes that are not valid class names are ignored, so
  they can never break out of the attribute.
- Compiled templates bake them into their precompiled HTML; the differential
  test (`crates/bbxlang-html/tests/plan.rs`) runs with and without classes.
- Highlighting spans (`bbx-hl-*`) are not slots; they have their own options.

### Slots of each component

`slots` in `@bbxlang/html` (`bbxlang_html::SLOTS` in Rust) lists the slots of
every component. `crates/bbxlang-html/tests/slots.rs` renders every component with every
value of its attributes and checks that the list is exactly the set of
classes found in the HTML. See the list in [components.md](components.md).
