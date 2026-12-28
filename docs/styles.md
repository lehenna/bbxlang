# Styles

Your own look, written in the document or in a component library, and the same
on every platform. If you know CSS, you know most of it:

```bbx
[style]
match-row {
  display: flex;
  align-items: center;
  gap: md;
  padding: sm md;
  background: surface;
  border: 1px solid border;
  border-radius: md;
}
match-row:hover { border-color: primary; }
live { background: error / 10%; }

@media (max-width: sm) {
  match-row { flex-direction: column; }
}
[/style]

[box style="match-row {{match.state}}"]…[/box]
```

`[style]` goes at the top level. Any component takes `style=`, with up to four
names.

## If you come from CSS

| CSS | bbxlang |
| --- | --- |
| Selectors, specificity, `!important` | Only names. In `style="a b"`, `b` wins. |
| A class name works anywhere | The styles of a document work only in it. Those of a [library](user-components.md#libraries) work in every document and library that is given with it. |
| `var(--space)`, `var(--primary)` | Names of the [theme](theme.md#tokens): `md`, `primary`. |
| `color-mix(…)` | `primary / 10%`: that color, 10% opaque. |
| `flex-start`, `flex-end` | `start`, `end`. |
| `color: inherit` | `color: currentColor`. |
| `box-sizing` | Always `border-box`: a size includes padding and border. |
| `:hover`, `:focus`, `:active`, `:disabled`, `:checked` | The same. They win over any style without a state. |
| `@media (max-width: 640px)` | The same, also with names: `sm` 640px, `md` 768px, `lg` 1024px, `xl` 1280px. |
| `float`, `calc()`, `url()`, `::before`, `:has()`, `@keyframes` | They do not exist. |

- `display` is `block` until you set it. `gap` and `align-items` need `flex` or
  `grid`, like in CSS.
- An element is a block until its style, or its component, says `display`: `gap` in a
  `[box]` needs `display: flex`. `check` warns when a property does nothing (`BBX404`).
- The color of the text is `text`, or `fg` as in the theme.
- On the web, where there is a `gap` the margins that browsers give to headings, paragraphs and
  lists are not added to it. A `margin` of yours is.
- Attributes such as `color=` and `pad=` win over the styles.
- Dark mode needs nothing: the colors of the theme change with it.
- `:hover` never applies on touch screens.
- `a, b { … }` sets the same in both.
- A name has lowercase letters, digits, `-` and `_`.

## Properties

A closed list: what every platform can draw. `styleProperties` (npm
`bbxlang`) and `bbxlang::styles::PROPERTIES` (Rust) have it with the values of
each.

| For | Properties |
| --- | --- |
| Layout | `display` (`block`, `flex`, `inline-flex`, `grid`, `none`), `flex-direction`, `flex-wrap`, `flex`, `align-*`, `justify-*`, `place-items`, `gap`, `grid-template-columns`, `grid-template-rows`, `grid-auto-flow`, `grid-column`, `grid-row`, `position`, `inset`, `top`, `right`, `bottom`, `left`, `z-index`, `overflow` |
| Size and space | `width`, `height`, `min-*`, `max-*`, `aspect-ratio`, `padding`, `margin` |
| Box | `background`, `border`, `border-radius`, `outline`, `box-shadow`, `opacity`, `object-fit`, `cursor`, `transform`, `transition` |
| Text | `color`, `font-family` (`mono`), `font-size`, `font-weight`, `font-style`, `font-variant-numeric`, `line-height`, `letter-spacing`, `text-align`, `text-transform`, `text-decoration`, `text-overflow`, `white-space`, `overflow-wrap` |

Sizes are `px`, `rem`, `em`, `%`, `vw` and `vh`; `fr` and `minmax()` in grids.

What you write wrong says so: `check` gives `BBX401` with a suggestion, and
that property is ignored. A name that does not exist is `BBX402`.

## Styles and data

`style="match-row {{match.state}}"` takes the style with that name. A value
that is not the name of a style adds nothing, so data can only choose among
the styles you wrote.

## Styles in documents of other people

A document cannot change the page around it. Its styles cannot use
`position: absolute`, `top` and the like, `z-index`, `transform`, negative
margins or very large shadows (`BBX403`): only libraries, which are yours, can.

It can still make itself large. To keep what overflows inside, give its
container `contain: paint` in your CSS.

## On the web

`@bbxlang/html` turns styles into plain CSS: a class for each style, without
JavaScript. It does not depend on the data, so keep it with the source.

```ts
import { compile, css, render } from "@bbxlang/html";

const page = `<style>${css(source, { components })}</style>${render(source, data, { components })}`;

const template = compile(source, { components });
template.css(); // the same
```

```rust
let css = bbxlang_html::css(source, &options);
let css = template.css();
```

- Classes have a hash (`match-row-qk140bdc9z9m`): the CSS of several documents can
  go together, in any order.
- Only what the document can use is written.
- `[style]` outputs nothing in `render`: without its CSS, a document has no
  styles.
- [`renderView`](view.md) has the CSS in `css`, and [`BbxView`](react.md) puts it
  in the page.

`class=` still exists for the CSS of your site. It is only for the web: the lint
rule `portable` finds it.

## On other platforms

The [view tree](tree.md#styles) has the styles with their values already read.
Flexbox, grid and sizes are those of CSS, so a layout engine such as
[Taffy](https://github.com/DioxusLabs/taffy) gives the same boxes:
`conformance/boxes.bbx` has layouts that are compared in Chrome and in Taffy, to
one pixel.

- **The same**: positions, sizes, spaces, colors, borders and `@media`.
- **The text** needs the same font to break lines in the same place.
- **It can differ**: how letters are smoothed, and the controls of the system.
- Known difference: Taffy 0.17 does not take the height of a flex item that
  grows from its `aspect-ratio`. Give it to a box inside of the item.
