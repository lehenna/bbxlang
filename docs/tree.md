# The view tree

`render_tree` (Rust), `renderTree` (JavaScript) and `bbxlang render --tree`
return the **view tree**: a document evaluated against data, before any output
format. Plain text (`render_text`) and HTML (`bbxlang-html`, `@bbxlang/html`) are
built from it.
Component libraries apply through `render_tree_with` (Rust) or the
`components` option of `renderTree` (JavaScript).
Any other output, such as native views on iOS, Android or desktop, PDF or
email, can be built from it with exactly the same meaning.

In Rust, `Template::render_tree` returns a `Tree<'_>` that borrows text from
the template and the data, so building it barely allocates; `Tree::into_owned`
detaches it, and the top-level `render_tree` returns an owned tree. Walk it
with `Tree::children()`, which yields `Node::Text`, `Node::Break`,
`Node::Element` and `Node::Host`; `Node::children()` works for any of them. An
`Element` has `name`, `props` (`get`, `iter`), `text`,
`flag`, `key()`, `children()` and its catalog `component()`. Serialized, it is the JSON
below.

## Shape

```json
{
  "version": 2,
  "children": [
    { "type": "element", "name": "card", "props": { "title": "Ada" },
      "children": [
        { "type": "text", "value": "Line one" },
        { "type": "break" },
        { "type": "text", "value": "Line two" }
      ] }
  ]
}
```

| Node | Fields | Meaning |
| --- | --- | --- |
| `text` | `value` | Plain text. **Not escaped**: each output format escapes it. Adjacent text is always merged. |
| `break` | | A newline written in the text (classic BBCode line break). Layout newlines next to blocks are already gone. |
| `element` | `name`, `key?`, `props?`, `children?` | An official component. `name` is its catalog name. |
| `host` | `name`, `key?`, `props?`, `children?` | A [host component](user-components.md#host-components), for the platform to draw. |

More kinds of nodes may come. **A renderer shows the `children` of a node it
does not know**, and of a `host` it has nothing for.

Unknown tags are not elements: like in HTML output, they are text, exactly as written.

## Guarantees

- `[if]`, `[elseif]`, `[else]`, `[each]` and `[empty]` are resolved; `{{values}}` are text.
- Aliases point to their component: `[link]` is `url`, `[li]` is `*`, `[strike]` is `s`.
- Every prop is validated by its type in the catalog (`components`). Invalid or unsafe values (`javascript:` URLs, unknown options, bad colors or sizes) are **absent**, never passed on.
- Defaults are applied (`default` in the catalog), so a renderer never guesses them.
- `[tabs]` contains only its `[tab]` elements, also those from an `[if]`, an `[each]` or a component.
- `[code]`, `[icode]`, `[raw]` and `[noparse]` contain one text node with their content as written.
- Void components (`img`, `video`, `audio`, `youtube`, `field`, `hr`, `br`, `divider`) have no children: content such as `[img]url[/img]` became a prop.

## Keys

`key` identifies an element or a host among its siblings, for renderers that
update a view instead of writing it once. The same place of the template has the
same key whatever the data, so what comes after an `[if]` keeps its identity
when the condition changes.

In an `[each]`, the key comes from the item: the field given with `key=`
(`[each {{maps}} as=map key=code]`, or a path such as `key=map.code`), else its
`id`, else its position. Items move with their state only if they have one of
the first two. Items with a repeated key still get one of their own.

- Keys are unique among siblings, not in the whole tree.
- In a list, all the elements and hosts have a key or none has: a list without
  `[if]`, `[each]`, `[slot]` or user components never changes, and its position is
  enough. Text and breaks have none.
- Treat a key as opaque: how it is written may change between versions.

## Props

Props keep the values written by the author, normalized by type:

| Type | In the tree |
| --- | --- |
| `text` | String. |
| `url` | String, already checked (relative, `https:`, `http:`, `mailto:`, `tel:`, safe `data:` images). |
| `color` | String: a theme color (`primary`, `success`, …), `#hex`, `rgb()`/`hsl()`… or a CSS color name. Map theme colors to your platform's tokens. |
| `length`, `space`, `size` | String: a theme token (`xs`…`xl`, `2xl`) or a length (`16px`, `2rem`, `50%`), as written. |
| `int`, `number` | Number. |
| `bool` | Boolean. |
| enum | One of the allowed strings. |
| `ident`, `action` | String. Actions are names the host implements. |
| `any` | Any JSON value (button and field `value`). |
| `options` | Array of `{ "value": string, "label": string }`. |
| `style` | String: the keys of its [styles](#styles), separated by spaces. |

Special cases: `youtube`'s `id` is the 11-character video id (also when written
as a URL); `email`'s `address` is a valid address; a `button` without `type`
gets `button` when it has an `action`, else `submit`.

## Styles

When elements have [styles](styles.md), the tree has them in `styles`, by key:

```json
{
  "version": 2,
  "styles": {
    "row-0fb5n4rmnq8e": [
      { "set": { "display": "flex", "row-gap": { "space": "md" }, "column-gap": { "space": "md" } } },
      { "state": "hover", "set": { "background-color": { "theme": "primary", "alpha": 0.1 } } },
      { "maxWidth": 640, "set": { "flex-direction": "column" } }
    ]
  },
  "children": [{ "type": "element", "name": "box", "props": { "style": "row-0fb5n4rmnq8e" } }]
}
```

To draw an element: take the rules of its keys in order, leave out those whose
`state`, `minWidth` or `maxWidth` do not apply, and set their properties. The last
one wins, and those with a `state` win over the rest. Under them go the styles of
the [default theme](theme.md#styles-of-the-theme) for that component, and over
them, its props.

- Shorthands are already split, and values have a type: `{ "px": 16 }`,
  `{ "space": "md" }`, `{ "theme": "primary" }`, `{ "rgb": [255, 0, 0] }`. TypeScript
  has them all in `StyleValue`; Rust, in `bbxlang::styles::Value`.
- Boxes are `border-box`, and `display` is `block` by default.
- `color` and the text properties go down to the content; the rest do not.
- In Rust, `Tree::style(key)` gives a style and `Tree::styles()` all of them.

## User components

Uses of user components (`[component]`) are expanded: the tree holds what
their content renders, never the component itself, so renderers need nothing
to support them. The exception are those defined with `host`, which stay as
`host` nodes with their props and the content they were given. See [user-components.md](user-components.md).

## Compiled templates

`render` on a compiled template of `bbxlang-html` does not build the whole tree. When
compiling, the HTML of whatever does not depend on data is written once, by
the same tree code, and each render only fills in the rest. Elements whose
props come from data only as text keep their static HTML with holes; the
others are resolved like in the tree. The result is always the HTML of the
tree (`crates/bbxlang-html/tests/plan.rs` checks it on the docs and on random templates).
Your own [renderers](renderers.md) use `render_tree`.

HTML and text come from the tree with every host replaced by its fallback, and
without keys. `bbxlang_html::render_tree`, which takes a view tree, shows the
children of its hosts.

For web frameworks, the HTML package has a [web view](view.md): this tree, already
as elements and HTML.

## Conformance

[`conformance/`](../conformance) has documents, data and the tree, text and HTML
they give. A renderer for another platform can start from its `tree.json` files:
see [Write a renderer](renderers.md) and [what each component does](platforms.md).

## Versioning

`version` changes only when the shape of the tree or the meaning of a prop
changes in a breaking way. New components and new props do not change it:
renderers should ignore what they do not know.
