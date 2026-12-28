# bbxlang-html

Renders [bbxlang](https://crates.io/crates/bbxlang) (BBCode on steroids) as safe
HTML: every value is escaped, and unsafe URLs, colors and sizes never reach the
page.

```rust
let template = bbxlang_html::compile("Hi [b]{{name}}[/b]")?;
let html = template.render(&serde_json::json!({ "name": "Ada" })); // "Hi <strong>Ada</strong>"

let html = bbxlang_html::render(user_post, &data); // never fails, for user content
```

The HTML uses `bbx-*` classes, styled by `bbxlang.css` in the npm package
`@bbxlang/html`; `Classes` adds your own.

## Links

- [Documentation](https://lehenna.github.io/bbxlang/docs/) and [playground](https://lehenna.github.io/bbxlang/playground/)
- [Repository](https://github.com/Lehenna/bbxlang), [changelog](https://github.com/Lehenna/bbxlang/blob/main/CHANGELOG.md) and [migration from 0.3.0](https://github.com/Lehenna/bbxlang/blob/main/docs/migration.md)

MIT © 2026 Lehenna and the bbxlang contributors.
