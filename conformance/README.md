# Conformance cases

What every implementation and renderer of bbxlang must give. Each folder has:

| File | What it is |
| --- | --- |
| `sheet.bbx` | The document. |
| `data.json` | Its data. |
| `library.bbx` | Its component library, in some cases. |
| `tree.json` | The [view tree](../docs/tree.md). |
| `text.txt` | The plain text. |
| `page.html` | The HTML of `bbxlang-html`, with the options of `html.options.json` if there is one. |
| `page.css` | The CSS of its styles, in the cases that have them. |
| `view.json` | Its [web view](../docs/view.md), with the options of `view.options.json` if there is one. |

The crates (`tests/conformance.rs`) and the npm packages run them, each for
what it produces. A renderer for another platform starts from `tree.json`: see
[Write a renderer](../docs/renderers.md).

After a change that should give something else, write the new results and
review them like code:

```sh
BBX_UPDATE=1 cargo test --workspace --test conformance
```
