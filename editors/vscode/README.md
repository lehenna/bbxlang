# bbxlang for VS Code

Support for [bbxlang](https://github.com/Lehenna/bbxlang) (`.bbx` files), powered by the same engine as the CLI and the website:

- **Highlighting** that follows your color theme, or the bbxlang palette, or your own colors.
- **Diagnostics** while you type: syntax errors, unknown tags and attributes, lint advice.
- **Format Document** (`Shift+Alt+F`) with the official formatter.
- **Fix all** from the light bulb, the *Source Action…* menu or on save.
- **Tag completion** after `[`, with docs for every component, and `[/` closes the open tag. In `[style]`, properties and their values; in `style=`, the names of your styles and those of your libraries.

## Your own colors

By default your color theme colors `.bbx` files. To use the bbxlang palette (lime on dark, green on light):

```jsonc
// settings.json
"bbxlang.palette": "bbxlang"
```

Change any kind of token, with or without the palette:

```jsonc
"bbxlang.colors": {
  "tag": "#c6ff3d",
  "keyword": "#f0abfc",
  "attribute": "#7dd3fc",
  "string": "#fde68a",
  "delimiter": "#a3e635",
  "variable": "#e7efe9",
  "comment": "#56635a"
}
```

Kinds: `punctuation`, `tag`, `keyword` (`if`, `else`, `each`…), `attribute`, `string` (attribute values), `delimiter` (`{{ }}`), `variable`, `number`, `constant` (`true`, `false`, `null`), `operator`, `comment`, `escape` (`[[ ]]`). They are the same kinds as `highlight()` in the npm package and the `--bbx-hl-*` CSS variables, so the editor and your site can share one palette.

Prefer theme rules? The grammar uses standard TextMate scopes (`entity.name.tag.bbx`, `keyword.control.bbx`, `entity.other.attribute-name.bbx`, `variable.other.bbx`…), so `editor.tokenColorCustomizations` works too.

## Settings

| Setting | Default | |
| --- | --- | --- |
| `bbxlang.palette` | `"theme"` | `"theme"` or `"bbxlang"` |
| `bbxlang.colors` | `{}` | Colors per kind of token |
| `bbxlang.lint.enable` | `true` | Diagnostics while you type |

Lint rules, actions, sample data and component libraries come from `bbxlang.config.json` at the workspace root, like the CLI:

```json
{ "rules": { "img-alt": "error" }, "data": "sample.json", "components": ["components/"] }
```

Tag completion includes your own components (`[component]` definitions in the document and in those libraries), with their props.

Fix all on save:

```jsonc
"[bbx]": { "editor.codeActionsOnSave": { "source.fixAll.bbxlang": "explicit" } }
```

## Build

```sh
cd ../.. && npm install && npm run build   # the packages (the extension uses bbxlang)
cd editors/vscode && npm install && npm run package
```

Install the `.vsix` with *Extensions → … → Install from VSIX*. To try it without packaging, open this folder in VS Code and press `F5`.
