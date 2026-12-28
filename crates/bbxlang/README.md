# bbxlang

**BBCode on steroids**: this crate is the language. Parser, checker, linter,
formatter and a platform-neutral view tree. To render HTML, use
[`bbxlang-html`](https://crates.io/crates/bbxlang-html).

```rust
let problems = bbxlang::lint(source, &bbxlang::LintOptions::default());
let pretty = bbxlang::format(source)?;

let template = bbxlang::compile("Hi [b]{{name}}[/b]")?;
let data = serde_json::json!({ "name": "Ada" });
let text = template.render_text(&data); // "Hi Ada"
let tree = template.render_tree(&data); // build any output from it
```

The features `check`, `lint` and `fmt` are on by default. With
`default-features = false` only parsing and evaluation remain.

## Links

- [Documentation](https://lehenna.github.io/bbxlang/docs/) and [playground](https://lehenna.github.io/bbxlang/playground/)
- [Repository](https://github.com/Lehenna/bbxlang), [changelog](https://github.com/Lehenna/bbxlang/blob/main/CHANGELOG.md) and [migration from 0.3.0](https://github.com/Lehenna/bbxlang/blob/main/docs/migration.md)

MIT © 2026 Lehenna and the bbxlang contributors.
