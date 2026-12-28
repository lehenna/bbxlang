# User components

Reusable pieces with typed props and a slot, written in bbxlang itself.

```bbx
[component name=product-card doc="A product with its price."]
  [prop name=product type=any required]
  [prop name=compact type=bool]
  [card title={{product.name}} footer="{{product.price}} €"]
    [if {{!compact}}]{{product.description}}[/if]
    [slot]
  [/card]
[/component]

[each {{products}} as=p][product-card product={{p}}]#{{p.id}}[/product-card][/each]
```

## Rules

- **Definitions**: `[component name=…]` at the top level of a document, or in
  a library (below). The name is lowercase letters, digits and `-`, starts with
  a letter, has at least one `-` and is not an official component's
  (`media-card`, `avatar-group`). A definition renders nothing; uses can
  come before or after it.
- **Props**: `[prop name=… type=… required default=… values=… doc=…]`, direct
  children of the definition. Types are the catalog's (`text` by default,
  `url`, `color`, `length`, `space`, `size`, `int`, `number`, `bool`, `ident`,
  `options`, `any`) or `enum` with `values="a, b"`. `default` is a literal of
  the prop's type. `[prop=title]` is `[prop name=title]`.
- **Uses**: `[product-card product={{p}}]…[/product-card]`. Each attribute is
  a prop; `[x-y=…]` sets the first prop. Values are validated by type like
  official attributes: written in the source, an invalid value is an error
  (`BBX203`); from data, the prop's default is used (else `null`).
- **Isolation**: inside a component only its props exist. Document data and
  `[each]` variables around the use are not visible. `check` warns about any
  other `{{value}}` (`BBX304`).
- **Slot**: `[slot]` shows the content of the use, evaluated where it is
  written (its data and variables, not the component's props).
  `[slot]…[/slot]` shows its own content when the use gives none (only blank
  text or comments).
- **Optional closing tags**: `[slot]` and uses of a component have content
  only when they have a closing tag. Opening and closing tags of the same name
  pair up like brackets, so `[user-chip name=Ada]` needs no `[/user-chip]`
  and a component can contain itself
  (`[x-box]a [x-box]b[/x-box] c[/x-box]`). An opening tag left without a pair
  has no content; the AST marks it `open`.
- **Nesting**: components can use other components and pass their slot on.
  A component that uses itself, directly or not, is an error (`BBX303`) and
  renders nothing.
- **Limits**: rendering stops 32 components deep, and one render expands
  components and filled slots up to a budget of 8 MiB of their source (plus 16
  bytes each); past it, further uses render nothing. This keeps a document that
  defines components using each other several times from growing
  exponentially. `check` warns (`BBX305`) about a component or a document
  that goes past either limit.
- **Rendering**: uses are expanded in the view tree, the HTML and the text
  (except [host components](#host-components) in the tree).
  Compiled templates compile each component once; expanding a use costs about
  as much as rendering its content inline.

## Libraries

The `components` option maps a name (any label, such as a file name) to a
source with only definitions. Every document compiled or rendered with it can
use them:

```ts
compile(page, { components: { "cards.bbx": cards } });
render(post, data, { components });
renderText(post, data, { components });
renderTree(post, data, { components });
```

```rust
let mut options = bbxlang_html::Options::default();
options.language.components.insert("cards.bbx".into(), cards);
bbxlang_html::compile_with(page, &options)?;
bbxlang_html::render_with(post, &data, &options);
bbxlang::render_text_with(post, &data, &options.language); // also render_tree_with
```

Diagnostics of a library have its name in `file`, with lines and columns in
that library. Two components with the same name, in the document or in
libraries, are an error (`BBX302`).

## Host components

A component with `host` is drawn by the platform: a React component, a native
view, whatever has logic of its own. The document only says where it goes, and
with which props.

```bbx
[component name=site-filters host doc="The filter bar of a list."]
  [prop name=filters type=any required]
  [prop name=q]
  [form action=filter][field name=q label=Search value={{q}}][/form]
[/component]
```

- **In the view tree**, a use is a `host` node with its props and, as children,
  the content it was given. Inside another component too.
- **On the web**, [`renderView`](view.md) gives your framework the hosts it draws, by
  name, inside the HTML of the rest.
- **Its content is the fallback**: what HTML, plain text and any platform that
  does not draw it show. Without content, it is `[slot]`.
- **Props** arrive by their type, with defaults. An invalid or `null` one is
  left out. When a `required` one is missing, that use shows the fallback, so a
  host never gets fewer props than it asked for.
- **`any` is not checked inside.** For a link, use a prop of type `url`.
- **Only libraries can define hosts.** In a document it is an error (`BBX306`) and
  `host` is ignored; a document cannot define again a host of a library either
  (`BBX302`). Otherwise whoever writes documents could change the types of the
  props your code trusts. A source with only definitions is accepted, so `check`
  works on libraries.
- Props cannot be called `children`, `html`, `key` or `ref`, and are lowercase
  (`BBX301`).
- `deps` lists the whole path of every value given to a host, besides what the
  fallback reads.

## For editors

`Template.components()` (`Template::components` in Rust) lists every
component a template can use: `{ name, doc?, props: [{ name, type, required,
default?, doc? }], file?, block, host? }`, with `type` shaped like the catalog's
attribute types.

## Diagnostics

| Code | Problem |
| --- | --- |
| BBX301 | Invalid `[component]` or `[prop]`: name without `-`, nested definition, `enum` without `values`, default of the wrong type, reserved or uppercase prop of a `host`. |
| BBX302 | Two components with the same name, or a document defining a host of a library. |
| BBX303 | A component uses itself. |
| BBX304 | A `{{value}}` inside a component that is not a prop. |
| BBX305 | A component, or the document, goes past a rendering limit (32 deep, or the expansion budget): part of it never shows. |
| BBX306 | `host` in a document: only libraries can define host components. |

Uses report unknown props (`BBX202`), invalid values (`BBX203`) and missing
required props (`BBX205`), like official components. `[slot]` outside a
component is a warning (`BBX206`) and shows its own content.
