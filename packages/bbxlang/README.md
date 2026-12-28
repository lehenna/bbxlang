<p align="center">
  <a href="https://lehenna.github.io/bbxlang/">
    <img src="https://raw.githubusercontent.com/Lehenna/bbxlang/main/assets/logo.svg" alt="bbxlang" width="160">
  </a>
</p>

<p align="center">
  <a href="https://lehenna.github.io/bbxlang/docs/"><strong>Documentation</strong></a> ·
  <a href="https://lehenna.github.io/bbxlang/playground/"><strong>Playground</strong></a> ·
  <a href="https://github.com/Lehenna/bbxlang">GitHub</a>
</p>

**BBCode on steroids**: this package is the language, compiled from Rust to
WebAssembly. Parser, checker, linter, formatter, command line and a
platform-neutral view tree. Synchronous; works in browsers, Node, Deno and Bun.

To render HTML, use [`@bbxlang/html`](https://www.npmjs.com/package/@bbxlang/html).
It includes the language: install `bbxlang` too only for these tools.

```sh
npm install bbxlang
```

```ts
import { check, lint, fix, format, renderText, renderTree } from "bbxlang";

check("[crad]Hi[/crad]"); // unknown tag `[crad]`, did you mean `card`?
format(source);
renderText("Hi [b]{{name}}[/b]", { name: "Ada" }); // "Hi Ada"
renderTree("Hi [b]{{name}}[/b]", { name: "Ada" }); // build any output from it
```

- `check(source, { actions?, data?, components? })` and `lint(source, { rules? })` return diagnostics with line and column. `fix(source)` applies autofixes.
- `format(source)` returns the formatted source. It throws `BbxError` (with `.diagnostics`) on syntax errors.
- `compile(source, options?)` returns a `Template` with `renderText(data)`, `renderTree(data)`, `deps()`, `components()` and `ast`. It throws `BbxError` on any error.
- `renderText` and `renderTree` are also one-shot functions that never throw.
- `deps(source)` lists the data, actions and form fields a document needs.
- `hostTypes(libraries)` writes the TypeScript props of your host components, as `bbxlang types` does.
- `parse(source)`, `tokens(source)`, `components` and `lintRules` are for editors and custom tools.
- `bbxlang/tokens.json` has the default theme's design tokens.

## CLI

```sh
npx bbxlang check posts/
npx bbxlang lint posts/ --fix
npx bbxlang fmt posts/ --check
npx bbxlang render post.bbx --data data.json --text
npx bbxlang types components/ --out hosts.ts
```

`render` without `--text` or `--tree` prints HTML, with `@bbxlang/html` installed
in the same project.

## Links

- [Documentation](https://lehenna.github.io/bbxlang/docs/) and [playground](https://lehenna.github.io/bbxlang/playground/)
- [Repository](https://github.com/Lehenna/bbxlang), [changelog](https://github.com/Lehenna/bbxlang/blob/main/CHANGELOG.md) and [migration from 0.3.0](https://github.com/Lehenna/bbxlang/blob/main/docs/migration.md)

MIT © 2026 Lehenna and the bbxlang contributors.
