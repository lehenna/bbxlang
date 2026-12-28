# Write a renderer

A renderer draws documents somewhere: native views, a PDF, a terminal, another
framework. The language does the rest: it reads the document, evaluates it with your
data, checks every value and gives a [view tree](tree.md). There is no syntax to
parse, no expression to evaluate and no unsafe URL to look for.

| You are making | Start from |
| --- | --- |
| An adapter for a web framework (Astro, Angular, Vue…) | The [web view](view.md): the markup is already made. |
| Anything else | The [view tree](tree.md), as in this page. |

## The smallest one

A renderer is one function that goes through the nodes:

```rust
use bbxlang::{Children, Node};

fn nodes(children: Children, out: &mut String) {
    for node in children {
        match node {
            Node::Text(text) => escape(text, out),
            Node::Break => out.push('\n'),
            Node::Element(it) => match it.name {
                "b" => { /* … */ }
                "url" => { /* it.text("href") */ }
                _ => nodes(it.children(), out),
            },
            other => nodes(other.children(), out),
        }
    }
}

let template = bbxlang::compile(source)?;
nodes(template.render_tree(&data).children(), &mut out);
```

[`crates/bbxlang/examples/markdown.rs`](../crates/bbxlang/examples/markdown.rs) is a
complete one, to Markdown, in about 100 lines:

```sh
cargo run -p bbxlang --example markdown -- sheet.bbx data.json
```

In JavaScript, and in any language that reads JSON, the tree is the same:

```ts
import { renderTree, type TreeNode } from "bbxlang";

function draw(node: TreeNode) {
  switch (node.type) {
    case "text": return node.value;
    case "break": return "\n";
    case "element": if (node.name === "b") return bold(node.children?.map(draw));
  }
  return "children" in node ? node.children?.map(draw) : undefined;
}

renderTree(source, data).children.map(draw);
```

## The rules

1. **Show the content of what you do not know**: a component, a kind of node, a host
   without a view. A document never loses its text because a renderer is older.
2. **Escape the text for your format.** In the tree it is as the reader must see it.
3. **A missing prop is not an error.** It was not written, or its value was not valid.
   Defaults are already there, so do not make up others.
4. **Do not go around the validation.** Take a URL only from a prop of type `url`,
   never from text. What is inside an `any` prop is not checked, except the links of
   `[standings]` and `[datagrid]`.
5. **Check `version`** if you read JSON made somewhere else.

## Order of work

Each step is useful without the next ones.

1. Text, breaks and the blocks: `p`, `h1`–`h6`, `list`, `quote`, `code`.
2. Layout: `row`, `column`, `grid`, `box`, `card`.
3. Links, buttons and actions, then `form` and `field`.
4. What has state: `tabs`, `details`, `spoiler`, `modal`.
5. The components made of data: `standings`, `datagrid`, `chart`, `pagination`.

[platforms.md](platforms.md) says what each of them must do.
[components.md](components.md) has all their props, and `bbxlang::catalog::COMPONENTS`
(`components` in npm) the same as data. Its `block` says if a component goes apart
or inside of a line, also for those you do not know yet.

## Actions

[platforms.md](platforms.md#actions) has the whole contract. This is all of it that a
renderer needs, in TypeScript:

```ts
type Action = (value: unknown, native?: unknown) => unknown;

/** The functions of a screen, inside of those of the app. */
interface Scope {
  actions: Record<string, Action>;
  onError?: (error: unknown, name: string) => void;
  outer?: Scope;
}

/** The closest one that has what `pick` looks for. */
function closest<T>(scope: Scope | undefined, pick: (scope: Scope) => T | undefined): T | undefined {
  for (let at = scope; at; at = at.outer) {
    const found = pick(at);
    if (found !== undefined) return found;
  }
}

async function call(scope: Scope, name: string, value: unknown, native: unknown, busy: (on: boolean) => void) {
  const action = closest(scope, ({ actions }) => (Object.hasOwn(actions, name) ? actions[name] : undefined));
  busy(true);
  try {
    if (!action) throw new Error(`no action named "${name}"`);
    await action(value, native);
  } catch (error) {
    (closest(scope, ({ onError }) => onError) ?? console.error)(error, name);
  } finally {
    busy(false);
  }
}
```

- `scope` is read on each call, so it always has the last functions of the app.
- `native` is what your platform has: a press, a gesture, or nothing. Say it in your guide,
  and do not add there what every action needs: that goes in `value`.
- `busy` marks the view. A button or a form that is busy does not get to `call`.

Try these before you say that it is done:

1. A button with `value=7` gives the number `7`, and one without `value`, nothing.
2. A form gives an object with a boolean for a `checkbox` and a number for a `number`.
3. Two screens with the same document and a different `save`: each calls its own.
4. An action that only the app has is called from a screen that has others.
5. A name that nobody has, and `toString`, go once to the error handler.
6. Pressed twice while it works, it is called once. After it fails, it can be pressed again.
7. When the app changes a function without a new document, the new one is called.
8. A function on a server gets only `value`.

`packages/react/test/behavior.test.mjs` and `sheet.test.mjs` have most of them for React.

## Host components

A `host` node is a place for a component of the app, by name:

```rust
Node::Host(it) => match app.views.get(it.name) {
    Some(view) => view.draw(it.props, it.children()),
    None => nodes(it.children(), out),
},
```

It has all its `required` props, or it would not be a host node. Let the app say
which names it draws. `Template::render_keeping(&data, &names)` keeps only
those: the rest are the fallback that their library wrote.

## Views that change

For a view that stays on the screen, evaluate the document again with the new data
and compare it with the one before:

- Compile once; `render_tree` is cheap. [`deps`](tooling.md#data-dependencies) says
  which data the document reads, to do nothing when something else changes.
- Two elements are the same if their parent, `key` and `name` are the same. Without
  keys, use the position. See [Keys](tree.md#keys).
- What the reader did stays with the element: the open tab, what is written in a
  field, the scroll, the focus. The data only gives the first value.

## Styles and the theme

What an element looks like comes from three places. The last one wins:

1. The [default theme](theme.md#styles-of-the-theme): `bbxlang::theme::styles()`.
2. Its [styles](styles.md), in `style`: `Tree::style(key)`.
3. Its props, such as `color`, `bg`, `gap` or `pad`.

Values are already read, so there is no CSS to parse. `bbxlang::theme::TOKENS` has
what `md` or `primary` are, in light and dark. Boxes follow the rules of CSS for
flexbox and grid: [`tests/boxes.rs`](../crates/bbxlang/tests/boxes.rs) shows how to
give them to [Taffy](https://github.com/DioxusLabs/taffy).

`class` is for the CSS of a web page: leave it out.

## Test it

[`conformance/`](../conformance) has documents with their data and their tree. Keep
the result of your renderer next to them, and compare it in each change.
`conformance/boxes.json` has the position of every box of `boxes.bbx` in Chrome.
