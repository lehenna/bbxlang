# Contributing to bbxlang

Thanks for your interest in bbxlang! Bug reports, documentation fixes, new
lint rules, components and translations are all welcome.

bbxlang was created by Lehenna and is maintained with its contributors. By
contributing, you agree that your contributions are licensed under the
[MIT License](LICENSE) of the project.

## Before you start

- **Bugs:** open an issue with a minimal `.bbx` example, the output you got
  and the output you expected.
- **Security problems:** do not open an issue; follow [SECURITY.md](SECURITY.md).
- **New features** (tags, attributes, syntax): open an issue first. bbxlang is
  small on purpose (no arithmetic, no functions, no raw HTML), and every
  addition has to stay safe and easy to review. The
  [philosophy page](https://bbxlang.lehenna.com/docs/philosophy/)
  explains why.

## Setup

You need:

- Rust 1.88 or newer, with `rustup target add wasm32-unknown-unknown` for the npm packages
- `cargo install wasm-bindgen-cli --version 0.2.132` (it must match `Cargo.lock`)
- Node.js 26 or newer for development (`.node-version`)

```sh
# Rust crates
cargo test --workspace          # unit, render, security, tooling and no-panic tests
cargo test -p bbxlang --no-default-features
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
cargo bench                     # criterion benchmarks

# npm packages (workspaces: everything from the root)
npm install && npm run build && npm test

# Website (needs the packages built first)
npm run web                     # http://localhost:4321/

# Demo page
node examples/serve.mjs         # http://localhost:4173/examples/demo.html
```

## Where things live

- `crates/bbxlang/`: the language. It knows nothing about HTML or any other
  output. `src/syntax/` is the parser; `src/check.rs`, `src/lint.rs` and
  `src/fmt.rs` are the tools; `src/tree/` evaluates documents.
- `crates/bbxlang/src/catalog.rs`: every component and its attributes. After
  changing it, run `npm run build`, then `node scripts/gen-components.mjs` to
  regenerate `docs/components.md` and `node scripts/gen-react-types.mjs` for the
  props of `@bbxlang/react`.
- `crates/bbxlang-html/`: the HTML renderer. Any change here needs a test in
  `tests/security.rs` if it touches escaping, URLs or CSS, and a new component
  needs its classes in `src/slots.rs`.
- `crates/wasm/`: the WebAssembly bindings of both npm packages.
- `packages/bbxlang/src/`: the TypeScript API and CLI. `packages/html/src/`: the
  HTML API and the browser runtime. `packages/react/src/`: the web view in React;
  its tests run in the newest and in the oldest React it supports.
  `packages/astro/src/`: the same in Astro. Both read documents with
  `packages/bbxlang/src/project.ts`.
- `web/src/docs/<lang>/*.bbx`: the website documentation, written in bbxlang.
  Update English and Spanish together. Interface texts are written in English and
  translated in `web/src/i18n/es.ts`; `npm test -w web` checks both.

## Pull requests

- Keep each pull request focused on one change.
- Add or update tests. CI runs `cargo fmt --check`, clippy (pedantic, no
  warnings), the tests with and without default features, and the npm builds
  and tests.
- Update the documentation (`docs/`, `web/src/docs/`, READMEs) when behavior
  changes, and add a line to `CHANGELOG.md` under "Unreleased".
- The renderer must never panic and never emit unescaped input. If you are
  not sure, ask in the pull request.
