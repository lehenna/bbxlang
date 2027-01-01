# Map

Where things are. Rules: [AGENTS.md](../AGENTS.md) and [standards.md](standards.md).

BBCode-style markup language with a Rust parser, checker, formatter and HTML renderer, shipped as crates and npm
packages. Rust workspace with WebAssembly, TypeScript npm workspaces, Astro website on Sillar UI, VS Code extension.

## Tree

```text
crates/
  bbxlang/               the language, no HTML; src/catalog.rs (official components), theme/ (default theme)
  bbxlang-html/          HTML renderer: src/writer.rs and src/writer/; tests/security.rs
  wasm/                  wasm-bindgen bindings (features language, html)
packages/
  bbxlang/               CLI, project and Vite plugin
  html/                  renderer, runtime, editor; styles/bbxlang.css
  react/  astro/         framework packages
web/                     website: src/docs/{en,es}, src/i18n, src/ui (only Sillar UI imports), playground
editors/vscode/          extension (not a workspace)
conformance/             shared fixtures for parser and renderer
examples/                next and astro apps, demo.html
scripts/                 gen-*.mjs, build-package.mjs, version.mjs
docs/                    Markdown reference
```

## I want to… → touch

| Change | Touch |
|---|---|
| Official component | `crates/bbxlang/src/catalog.rs`, `crates/bbxlang-html/src/writer/`, `conformance/`, then the `gen-*` scripts |
| Renderer output | `crates/bbxlang-html/src/` (escaping, URL or CSS: a test in `tests/security.rs`) |
| Default theme | `crates/bbxlang/theme/`, then `node scripts/gen-theme.mjs` |
| Host TypeScript types | `packages/bbxlang/src/host-types.ts` |
| Website docs page | `web/src/docs/en/`, `web/src/docs/es/` and its Markdown twin in `docs/` |
| Website UI or text | `web/src/components/`, `web/src/pages/`, `web/src/i18n/es.ts` |
| VS Code extension | `editors/vscode/` |
| Release | `scripts/version.mjs`, `CHANGELOG.md`, `RELEASING.md` |

## Commands

```sh
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
npm run build && npm test
npm test -w web && npm run build -w web
```

Building the packages needs `rustup target add wasm32-unknown-unknown` and `wasm-bindgen-cli` 0.2.132.

## Gotchas

- Generated: `packages/react/src/catalog.ts` (`gen-react-types.mjs`), `docs/components.md` (`gen-components.mjs`),
  the theme variables in `packages/html/styles/bbxlang.css` (`gen-theme.mjs`), `conformance/boxes.json`
  (`gen-boxes.mjs`, needs Chrome). Build the packages before running them.
- Every crate and package shares one version (`node scripts/version.mjs --check`).
- Publishing is by hand; a push to `main` deploys the website.

## Standards and releases

`scripts/check-standards.mjs` (configured in `scripts/standards.json`) enforces [standards.md](standards.md): run by
`.github/workflows/standards.yml` and the `.githooks/commit-msg` hook. Publishing: [releasing.md](releasing.md).
