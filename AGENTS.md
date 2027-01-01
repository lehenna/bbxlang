# Rules for working on bbxlang

These rules apply to every change, by a person or an agent. [CONTRIBUTING.md](CONTRIBUTING.md) explains the setup.

## Code

- **Simple:** the most direct solution. Nothing "just in case".
- **Early returns and negated guards:** no `else` after `return`, no nested `if` when two guards do, no chained ternaries.
- **Clean:** names that say what things are; short functions. Search before writing: a second copy is a bug.
- **Decoupled:** abstract at the boundaries behind small interfaces declared by their consumer, wired in one place.
  The language (`crates/bbxlang`) knows nothing about HTML or any other output.
- **SOLID:** one reason to change per unit; add features by adding code; substitutable implementations; small
  interfaces; the domain never depends on infrastructure.
- **Safe:** the renderer never panics and never emits unescaped input. Escaping, URL and CSS changes need a test in
  `crates/bbxlang-html/tests/security.rs`.
- **Language:** everything is written in English: identifiers, comments, documentation, logs, errors and interface
  texts. Other languages exist only as i18n translations of the English text. Comments say why, not what.

## Layout

| Folder | What goes there |
|---|---|
| `crates/` | Rust: the language, the HTML renderer and the WebAssembly bindings |
| `packages/` | npm packages: `bbxlang`, `@bbxlang/html`, `@bbxlang/react`, `@bbxlang/astro` |
| `web/` | Website: landing, documentation and playground |
| `editors/vscode/` | VS Code extension |
| `docs/` | Markdown reference |
| `examples/`, `conformance/`, `tests/` | Examples and shared tests |

## UI and UX (website)

Built with [Sillar UI](https://github.com/lehenna/sillarui) (`@sillarui/*`) and its `bbxlang` style, imported from
`web/src/ui` only; a test checks it. A missing piece is added to the library, not patched here.

- Keyboard and focus on everything; every control has a name. Color never carries meaning alone.
- No `title` tooltips or other unstyleable native controls.
- Screens write English through `translator(lang)`; Spanish lives in `web/src/i18n/es.ts`; a test fails when a text
  has no translation. Documentation pages exist in `web/src/docs/en/` and `web/src/docs/es/`.
- The language menu changes the page without reloading, so page scripts run on `astro:page-load`.
- Dark first and switchable. Motion on `transform` and `opacity`, honoring reduced motion.
- The site is served at <https://bbxlang.lehenna.com>. Build links with `localePath()` or `url()`.

## Theme

- **Concept:** brackets that hold what people write. **Motif:** a closing bracket under titles.
  **Palette:** ink and paper with lime, and the syntax colors in code.
- The logo (`web/src/components/logo-path.json`, built by `npm run logo -w web`) and the illustration
  (`web/src/assets/brackets.svg`) are single sources.

## Commits

`type(scope): short description`, imperative, lowercase, in English. One logical change per commit. A version is
`chore(release): new version <version>`. No `Co-Authored-By` lines and no session or tool links; the author is the
person who owns the change. Never rewrite `main` or a published tag without being asked.

## Before committing

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run build && npm test
npm test -w web && npm run build -w web
```
