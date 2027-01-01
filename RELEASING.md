# Releasing bbxlang

Every crate and npm package shares the same version number, and they are
released together: `bbxlang` and `bbxlang-html` on crates.io, `bbxlang`,
`@bbxlang/html`, `@bbxlang/react` and `@bbxlang/astro` on npm. The website deploys by itself on every push to `main`.

## One-time setup

1. **GitHub:** create the repository `Lehenna/bbxlang` and push `main`.
   - Settings → Pages → Source: **GitHub Actions** (the `Pages` workflow deploys `web/`).
   - Settings → Code security → enable **Private vulnerability reporting** (used by `SECURITY.md`).
   - Settings → General → set the website to `https://bbxlang.lehenna.com/`.
2. **crates.io:** sign in with GitHub at <https://crates.io>, verify your email,
   create an API token (Account Settings → API Tokens, scopes
   `publish-new` and `publish-update`) and run `cargo login`.
3. **npm:** create an account at <https://www.npmjs.com> with two-factor
   authentication on, then run `npm login`. The account must be able to publish
   in the `@bbxlang` organization.
4. **Tools:** `rustup target add wasm32-unknown-unknown` and
   `cargo install wasm-bindgen-cli --version 0.2.132`.

## Every release

1. Update the version in **all** of these:
   - `node scripts/version.mjs 0.4.0` sets it in every `Cargo.toml` and `package.json`; then run `cargo check` and `npm install` so the lockfiles follow
   - the versions shown in `README.md`, the crate READMEs and `web/src/docs/*/installation.bbx`, if the minor version changed
   - `CHANGELOG.md`: move "Unreleased" to a new section with the date, and update the links at the bottom
   - `SECURITY.md`: the supported versions table, if the minor version changed
2. Check everything:

   ```sh
   cargo fmt --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo test -p bbxlang --no-default-features
   node scripts/version.mjs --check
   cargo publish --dry-run -p bbxlang -p bbxlang-html
   npm run build && npm test
   npm pack --dry-run -w bbxlang -w @bbxlang/html -w @bbxlang/react -w @bbxlang/astro
   ```

3. Commit, tag and push:

   ```sh
   git commit -am "chore(release): new version 0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

4. Publish the crates, then the npm packages. The language always goes first:

   ```sh
   cargo publish -p bbxlang
   cargo publish -p bbxlang-html
   npm publish -w bbxlang           # prepublishOnly builds and tests first
   npm publish -w @bbxlang/html
   npm publish -w @bbxlang/react
   npm publish -w @bbxlang/astro
   ```

   A crate version can never be deleted (only yanked), and an npm version can
   only be unpublished within 72 hours. Double-check before publishing.

5. Create a GitHub release from the tag, with the changelog section as notes.

## Later: publishing from CI

Once the packages exist, crates.io and npm support **trusted publishing**
from GitHub Actions (no long-lived tokens). Configure it in the crate settings
on crates.io and the package settings on npm, then a workflow on tag push can
run `cargo publish` and `npm publish --provenance`.

## The VS Code extension

`editors/vscode` has its own version and is published separately with
[`vsce`](https://code.visualstudio.com/api/working-with-extensions/publishing-extension)
under the Marketplace publisher named in its `package.json`.
