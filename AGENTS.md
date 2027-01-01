# Rules for working on bbxlang

These rules apply to every change, by a person or an agent. [CONTRIBUTING.md](CONTRIBUTING.md) explains the setup.

Read [docs/standards.md](docs/standards.md) (shared base: code, architecture, design, experience, git and how
Claude's agents work) and [docs/map.md](docs/map.md) (where things are). This file holds what is particular to this
project and **wins over the base**.

## Code

- **Decoupled:** abstract at the boundaries behind small interfaces declared by their consumer, wired in one place.
  The language (`crates/bbxlang`) knows nothing about HTML or any other output.
- **Safe:** the renderer never panics and never emits unescaped input. Escaping, URL and CSS changes need a test in
  `crates/bbxlang-html/tests/security.rs`.
- **Language:** everything is written in English: identifiers, comments, documentation, logs, errors and interface
  texts. Other languages exist only as i18n translations of the English text. Comments say why, not what.

## UI and UX (website)

Built with [Sillar UI](https://github.com/lehenna/sillarui) (`@sillarui/*`) and its `bbxlang` style, imported from
`web/src/ui` only; a test checks it. A missing piece is added to the library, not patched here.

- Screens write English through `translator(lang)`; Spanish lives in `web/src/i18n/es.ts`; a test fails when a text
  has no translation. Documentation pages exist in `web/src/docs/en/` and `web/src/docs/es/`.
- The language menu changes the page without reloading, so page scripts run on `astro:page-load`.
- Dark first and switchable.
- The site is served at <https://bbxlang.lehenna.com>. Build links with `localePath()` or `url()`.

## Theme

- **Concept:** brackets that hold what people write. **Motif:** a closing bracket under titles.
  **Palette:** ink and paper with lime, and the syntax colors in code.
- The logo (`web/src/components/logo-path.json`, built by `npm run logo -w web`) and the illustration
  (`web/src/assets/brackets.svg`) are single sources.

## Differences from the base

- The language is a library: its safety rule above applies to every output.
- Spanish exists only as i18n translations of the English text.

## Before committing

```sh
node scripts/check-standards.mjs   # shared rules: commits, versions, language, styling, lint
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run build && npm test
npm test -w web && npm run build -w web
```
