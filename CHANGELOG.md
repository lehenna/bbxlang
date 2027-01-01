# Changelog

All notable changes to bbxlang are listed here. The crates
(`bbxlang` and `bbxlang-html`) and the npm packages (`bbxlang`,
`@bbxlang/html`, `@bbxlang/react` and `@bbxlang/astro`) share version numbers.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project uses [Semantic Versioning](https://semver.org/). Before 1.0,
a minor version (0.x.0) may contain breaking changes.

## [Unreleased]

## [0.8.1] - 2027-01-01

### Added

- **Languages**: the `lang` and `messages` options set the built-in texts of components
  (`Copy`, `Close`, `Previous`, the "wrote:" of `[quote]`…). English by default, Spanish included.
  Imported `.bbx` files take them from `bbx-components` or from their `bbx` prop.
  In Rust, code that lists every field of `bbxlang::Options` needs `..Default::default()`.

### Changed

- The website moved to <https://bbxlang.lehenna.com>, rebuilt on Sillar UI, with a language menu
  that changes the page in place. Package links point to the new address.
- The minimum supported Rust version is 1.88, which is what the code already needs: it did not build with the declared 1.85.
- Development needs Node.js 26; the published packages still support Node.js 18 or newer.
- Dependencies updated to their latest releases, `wasm-bindgen` 0.2.132 among them.

## [0.8.0] - 2026-12-25

bbxlang is now a library of components: a page needs none of its own.

### Added

- **Parts of a page**: `[page-header]`, `[hero]` (with `size=sm`, a call to action),
  `[section-header]`, `[empty-state]`, `[feature]`, `[price-card]` and `[testimonial]`.
- **Lists and facts**: `[stats]` with `[stat]`, `[facts]` with `[fact]`, `[items]` with `[item]`,
  `[timeline]` with `[event]`, `[message]` (a chat, or comments with `variant=plain`), `[progress]`,
  `[accordion]`, `[rating]` and `[countdown]`.
- **Icons**: `[icon=trophy]`, 158 of them as SVG from [Tabler Icons](https://tabler.io/icons) (MIT),
  and an `icon` attribute in 15 components. With `icon` in `keep`, an app draws all of them.
- **Media**: `[file]`, `[track]`, `[gallery]`, `[carousel]`, `[logos]` with `[logo]`, and `[twitch]`.
- **Navigation**: `[menu]` with `[menu-item]`, `[breadcrumbs]` with `[crumb]`, and the range of
  results in `[pagination]` (`from`, `to`, `total`, `range`).
- **Forms**: `[filters]`, a search form for a page; `[button-group]`; the types `checkboxes`, `switch` and
  `file` of `[field]`, and its `help`, `error`, `multiple` and `accept`; `size` and `label` in `[button]`.
- **`[bracket]`** draws the lines between its matches, also with double elimination: `winner-to` and
  `loser-to` in `[matchup]`, `side` in `[round]`. A side that is not known says where it comes from
  (“Winner of #3”). `[bracket matches={{matches}}]` makes it from a list.
- **`[matchup]`**: `number`, `title`, `size=lg`, and a flag, link, label, color and source for each side.
- **`[standings]`**: `zones`, and `sub`, `flag` and `badge` in each row.
- `variant`, `href` and `type=primary` in `[badge]`; `sub`, `badge` and `icon` in `[card]`; `group` in
  `[details]`; `ratio` in `[box]`; the types `donut` and `ranking` of `[chart]`; `[tooltip]`.
- `--bbx-on-primary`, the text on the primary color. The controls of the browser follow the dark theme.
- `countdownText` and `startCountdown` in `@bbxlang/html/runtime`.
- In Rust, `bbxlang::icons`, `tree::bracket` and `Element::needs_content`, for renderers.

### Changed

- **A component that has nothing to show is not drawn**: `[badge]` without content, and
  `[pagination]` with 0 pages. An empty title, sub or label has no tag, as if it was missing.
- **The new names are taken.** A component of yours called `page-header`, `section-header`,
  `empty-state`, `price-card`, `button-group` or `menu-item` has to change its name. Tags that were
  shown as text, such as `[file]`, `[item]` or `[message]`, are components now: write `[[file]]`.
- The HTML of `[bracket]` is another: `bbx-bracket__matches` is gone, each match is in a
  `bbx-bracket__match`, and `--bbx-space-lg` is not the space between rounds any more.
- `time` in `[matchup]`, when it is a date with its hour, is shown as the reader writes it.
- The closing tag of `[media-card]`, `[matchup]` and `[bracket]` is optional.
- The background of a `[badge]` is made from its text color: `color=` changes both.
- `@bbxlang/html` is larger to download where it runs in the browser: about 285 KB (gzip), from 240,
  icons included. A page rendered on the server only gets the runtime, still under 3 KB.
- In the default theme, a grid, row, card, form or matchup right after another has space above.

### Fixed

- A compiled template did not choose the option of a `select` or `radio` when the options were
  written in the document and `value` came from the data. `render` did.

## [0.7.0] - 2026-12-25

What apps had to write around bbxlang to use it in a site.

### Added

- **`origin`**, an option of `render`, `renderView` and `compile` (`bbxlang_html::Options::origin`
  in Rust): the address of your site. Links with exactly that origin are written as paths,
  without the `rel` of outside links, in every component. See
  [docs/security.md](docs/security.md#links-to-your-own-site).
- **`@bbxlang/html/editor`**: rendering and the tools of `bbxlang` (`lint`, `format`…) in one
  WebAssembly module, for editors with a preview: 40% less to download than the two
  packages. `@bbxlang/html` does not change.
- `onNavigate` also gets the `<a>` or the `<form>`, and can return a promise: the element is
  `aria-busy` until it ends, and `onError` gets its error. See
  [docs/react.md](docs/react.md#navigation).
- `bbxlang_html::Template::with_options` and `render_tree_with`, which take `Options`.

### Changed

- **`onNavigate` also takes the GET forms of your site** that have no action, such as a
  search: `[form]` without `action`, or a `<form>` of yours. Before, they loaded the whole page.
- `onPrefetch` waits for the pointer or the focus to stay on a link for a moment (80 ms), so
  crossing it asks for nothing.
- `bbxlang_html::Options` has a new field: add `..Default::default()` if you write all of them.

### Fixed

- A `[tab]` inside `[if]`, `[each]` or a component of yours was dropped. Now it is one more tab
  of its `[tabs]`, in every output, and `check` accepts it.
- In React, the open tab stays open when others appear or go before it.

## [0.6.0] - 2026-12-25

The page that uses a document says what its actions do, in the browser or on
the server.

### Added

- **Each page gives its actions to its document**: `<Songs actions={{ save }} />` in Next.js and
  in React with Vite. In a server component they are server functions, which get the value and
  not the event. See [docs/react.md](docs/react.md#actions-of-a-page).
- How to do the same in Astro, with a `<script>` of the page and with Astro actions. See
  [docs/astro.md](docs/astro.md#actions). Functions given as `actions` from the frontmatter are
  an error that says so.
- The contract of actions for any platform: what they get in a browser, on a server and in another
  renderer. See [docs/platforms.md](docs/platforms.md#actions) and
  [docs/renderers.md](docs/renderers.md#actions).

### Changed

- With a `hydrate` or `BbxActions` inside another, an action that the inner one does not have
  is no longer an error if the outer one has it, and is told once, by the outer one, if nobody does.

## [0.5.0] - 2026-12-25

Documents are imported like any other component, in Next.js, Vite and Astro,
and laying out a page takes fewer styles.

### Added

- **Import `.bbx` files in Next.js**: `import Songs from "./songs.bbx"` is a server
  component whose props are its data. `withBbx` of `@bbxlang/react/next` sets it up, for
  Turbopack and webpack, and `bbx-components.tsx` says what your app draws. Errors in a
  document stop the build with its file and line. See [docs/react.md](docs/react.md#in-nextjs).
- **`@bbxlang/astro`** (npm, new): imports `.bbx` files in Astro as components, without
  React, with your own in `bbx-components.ts` and your actions in `bbx-actions.ts`. A page
  has no JavaScript unless a document needs it. See [docs/astro.md](docs/astro.md) and
  `examples/astro`.
- **Import `.bbx` files in React with Vite**: `bbx()` of `@bbxlang/react/vite`.
- `bbxlang/project` (`readDocument`) and `bbxlang/vite` (`createPlugin`), to write the same
  for another framework.
- **`[button href=/start]`**: a link that looks like a button, with `newtab`. An unsafe
  `href` is dropped, and the button then does nothing.
- **`[header]`, `[nav]`, `[section]` and `[footer]`**: the parts of a page, for screen readers
  and search engines.
- `check` warns when a property of a style does nothing where it is used, such as `gap`
  without `display: flex` (`BBX404`).
- `text` as a color of styles: the same as `fg`.
- `@bbxlang/react/sheet` (`createSheet`) and `@bbxlang/react/loader`, the parts it is made of.

### Changed

- On the web, headings, paragraphs, lists and alerts do not add their margins to the `gap` of what
  contains them, nor to the padding of a box or a card that they start or end. Give them
  a `margin` with a style to have it back.
- The content of a wide `[button]` is centered.

## [0.4.0] - 2026-12-24

bbxlang is now only the language, and HTML is a renderer in its own package.
The HTML is identical, except for the `rel` of relative links.
[docs/migration.md](docs/migration.md)
lists which import replaces which.

### Added

- **`@bbxlang/react`** (npm): `BbxView` shows a web view with your components, in
  server or client components; `BbxActions` connects actions and the links of your
  router; `useBbxAction` calls an action from your components. React 18.2 or later.
  See [docs/react.md](docs/react.md) and `examples/next`.
- `hydrate`: `onNavigate` and `onPrefetch`, for the links of your site. The runtime
  also exports `listen`, `callAction` and `timeText`, for adapters.
- **`bbxlang-html`** (crates.io) and **`@bbxlang/html`** (npm): `render`,
  `compile`, `highlight`, host classes, the browser runtime
  (`@bbxlang/html/runtime`) and the theme (`@bbxlang/html/bbxlang.css`).
- `slots` (`SLOTS` in Rust), in the HTML package: the `bbx-*` classes of every
  component.
- Rust: `compile_lossy`, a template whatever the errors, and
  `Template::source`.
- `bbxlang/core`, without WebAssembly: what npm renderers share.
- **Host components**: `[component name=site-filters host]` in a library is drawn
  by the platform. The view tree keeps its uses as `host` nodes, with validated
  props and the content they were given; HTML and text show the content of the
  definition. New error `BBX306` for `host` in a document.
- **Keys** in the view tree: elements and hosts of lists that change have a
  `key` that follows the template and the item, for renderers that update.
  `[each {{maps}} as=map key=code]` chooses the field; by default, `id`.
- `conformance/`: documents with the tree, the text, the HTML and the view they
  give, run by every package.
- **Web view**: `renderView` (`render_view` in Rust) of the HTML package, for
  frameworks such as React. What the app draws (`keep`: host components and
  official ones) and what has state are nodes; the rest is HTML inside them.
  Markup that browsers would move, and so break hydration, is corrected. See
  [docs/view.md](docs/view.md).
- **Styles**: `[style] match-row { display: flex; gap: md; } [/style]`, used with
  `style="match-row {{state}}"` on any component. The syntax of CSS with a closed
  list of properties, checked by type, for looks that are the same on every
  platform. See [docs/styles.md](docs/styles.md).
  - `css(source)` and `Template.css()` in the HTML package; `css` in the web view
    (`withoutCss` leaves it out), which `BbxView` puts in the page; `styles` in the
    view tree.
  - `BBX401`, `BBX402` and `BBX403`; lint rules `unused-style` (`warn`) and
    `portable` (`off`); formatter, highlighting and VS Code completion.
  - `styleProperties` (`bbxlang::styles::PROPERTIES` in Rust).
- `bbxlang::theme::styles()`: the default theme as styles, for renderers without
  CSS. Tokens have the widths of screens (`screen`).
- **`bbxlang types`** and `hostTypes(libraries)`: TypeScript with the props of your host
  components, for `BbxComponents<BbxHosts>`. With `--check`, for CI.
- Guides to [write a renderer](docs/renderers.md), with a runnable one to Markdown
  (`cargo run -p bbxlang --example markdown`), and [what each component
  does](docs/platforms.md) out of the web. `Template::render_keeping`: the tree with
  only the hosts that a platform draws.
- VS Code: the names of the styles in `style=`.
- `conformance/boxes.bbx`: layouts compared in Chrome and in Taffy.
- Lint rule `html-nesting` (`warn`): blocks in `[p]`, links in links, text out of
  the cells of a `[table]` and the like, which browsers move.

### Changed

- The theme is written in bbxlang's own styles. It looks the same, except that
  square avatars are a bit less round, alerts let the background of their
  container through, and sizes always include padding and border. The internal
  variables `--bbx-tone` and `--bbx-avatar` are gone.
- **Breaking:** `[style]` and `style=` are now part of the language.
- Relative links (`[url=/shop]`) have no `rel="nofollow noopener noreferrer"`: they
  stay in your site. With `newtab` they have `rel="noopener"`. `//host` is still
  external.
- **Breaking:** the view tree is `version: 2`, with `key` and `host` nodes. In
  Rust, `Node` is `#[non_exhaustive]` and has `children()`.
- **Breaking:** `bbxlang` no longer renders HTML. `render`, `highlight`,
  `escape` and `classes` moved to the HTML package, and so did
  `Template.render`. It keeps `renderText`, `renderTree`, `deps`, `tokens` and
  all the tools.
- **Breaking:** `compile` of `@bbxlang/html` throws on syntax errors only, like
  the old `bbxlang/render`. Call `check` from `bbxlang` for the rest.
- **Breaking:** the CLI needs `@bbxlang/html` installed next to it to print
  HTML: `bbxlang render` without `--text` or `--tree`, and
  `bbxlang highlight --html`.

### Removed

- **Breaking:** the entries `bbxlang/render`, `bbxlang/runtime` and
  `bbxlang/bbxlang.css`, replaced by `@bbxlang/html`.
- **Breaking:** `slots` in the catalog (`components`): use `slots` of the HTML
  package.

## [0.3.0] - 2026-12-21

### Added

- **Data dependencies**: `deps(source)` (Rust `bbxlang::deps` /
  `deps_with`, `Template::deps`; JS `deps` in `bbxlang` and
  `bbxlang/render`, `template.deps()`; CLI `bbxlang deps <file>`) returns
  `{ values, roots, actions }`: every data path a template reads, normalized
  (`teams[].name`) and followed through `[each]` aliases and the props of
  user components; their top-level keys; and every static action with the
  calling component as `type` and, for forms, their fields
  (`{ name, type, required }`).
- `{{first}}` and `{{last}}` inside `[each]`: true for the first and the
  last item.
- New components, with catalog entries, `bbx-*` slots, theme styles, view
  tree props and plain-text output:
  - navigation: `[pagination]` (links from `href="?page={page}"`, or buttons
    calling an `action`), `[steps]` / `[step]`;
  - identity: `[avatar]` (initials fallback), `[avatar-group]`, `[user]`,
    `[flag]` (emoji from a country code, or an image);
  - blocks: `[media-card]`;
  - competition: `[matchup]`, `[scoreboard]` / `[score]`, `[bracket]` /
    `[round]`, `[standings]`;
  - data: `[datagrid]`, `[time]`, `[chart]` (bar, line, area and pie, drawn
    as SVG on the server);
  - interactive: `[modal]` (a `<dialog>` opened by `[button opens=id]`,
    with `commandfor` so it works without JavaScript) and `[copy]`.
- `[button opens=…]` opens a `[modal]`.
- Runtime: opens modals in browsers without `commandfor`, copies
  `[copy]` values to the clipboard and shows `[time format=…]` in the
  reader's locale and time zone (`hydrate(root, { locale })`). Still under
  2 KB gzipped.
- Checks: `[flag code]` and `[user flag]` must be two-letter country codes,
  `[time at]` an ISO 8601 date, and `[pagination href]` must contain
  `{page}` and be a safe URL.
- Theme tokens `chart.1`–`chart.6` (`--bbx-chart-1`…`--bbx-chart-6`).
- Documentation: a page per component group and for the larger components, in
  English and Spanish, with props tables generated from the catalog;
  `scripts/gen-components.mjs --check` runs in CI so `docs/components.md`
  cannot drift from the catalog.

### Changed

- Catalog defaults are typed in the view tree: an integer default is a
  number, not a string.

### Breaking

- Inside `[each]`, `{{first}}` and `{{last}}` now refer to the loop
  position and shadow data roots with those names. Rename such roots or read
  them outside the loop.
- Tags that used to be unknown (and were rendered as text) are now components:
  `pagination`, `steps`, `step`, `avatar`, `avatar-group`, `user`,
  `flag`, `media-card`, `matchup`, `scoreboard`, `score`, `bracket`,
  `round`, `standings`, `datagrid`, `time`, `chart`, `modal`, `copy`.
- A user component can no longer be named like an official one (`media-card`,
  `avatar-group`): such a definition is an error (`BBX301`)
  instead of being silently ignored.

## [0.2.0] - 2026-12-21

First public release.

### Added

- The bbxlang language: classic BBCode, `{{values}}` and expressions, `[if]`,
  `[each]` with `[empty]`, components (`[card]`, `[alert]`, `[grid]`, `[tabs]`,
  `[table]`, media and more), forms and named actions.
- Rust crate: `parse`, `compile`, `render`, `render_text`, `check`, `lint`,
  `fix`, `format`, `highlight`, and the component and lint rule catalogs.
  `check`, `lint` and `fmt` are optional Cargo features.
- Safe HTML renderer: escaping everywhere, allow-listed URLs, colors and sizes,
  no raw HTML, nesting and loop limits, no panics on any input.
- npm package: the same API compiled to WebAssembly, a render-only entry
  (`bbxlang/render`), a WebAssembly-free runtime (`bbxlang/runtime`), a default
  theme (`bbxlang/bbxlang.css`) and the `bbxlang` CLI (`check`, `lint`, `fmt`,
  `render`, `ast`, `highlight`).
- VS Code extension, website with documentation in English and Spanish, and a
  playground.
- **View tree** (`render_tree` / `renderTree`, also on `Template`, and
  `bbxlang render --tree`): the document evaluated against data as stable,
  versioned JSON (`version: 1`), before any output format. `[if]`/`[each]`
  are resolved, aliases point to their component and every prop is validated
  by its type, with defaults. HTML and plain text are now built from it, so
  any other renderer (native views, PDF, …) gets exactly the same semantics.
  See `docs/tree.md`. In Rust, `Template::render_tree` returns a `Tree<'_>`
  that borrows from the template and the data (`Tree::into_owned` detaches
  it); read it with `Tree::children` and `Element` (`name`, `props`,
  `prop`, `children`, `component`).
- **User components**: `[component name=user-card]` defines a reusable piece
  with typed `[prop]`s (`type`, `required`, `default`, `enum` `values`) and a
  `[slot]` for the content of each use, which keeps the data where it is
  written. A component sees only its props. Uses are validated like official
  components and expanded in the tree, the HTML and the text; compiled
  templates compile each component once. Libraries come from the
  `components` option (their diagnostics have a `file`), and
  `Template.components()` lists them with their props for editors. New codes
  `BBX301`–`BBX305`. See `docs/user-components.md`.
- Rendering limits for user components, safe for user content: at most 32
  nested, and an expansion budget per render (8 MiB of component and slot
  source, plus 16 bytes per expansion); past it, further uses render nothing.
  A document of 1 KB that defines components using each other twice can no
  longer expand to gigabytes. `check` warns (`BBX305`) about a component or a
  document that goes past either limit, instead of cutting it silently.
- `render_text_with` and `render_tree_with` in Rust; `renderText` and
  `renderTree` take `options` (`components`) in JavaScript.
- CLI: `--components <file or dir>` (repeatable) for `check`, `lint` and
  `render`, and `components` in `bbxlang.config.json`. A library's own
  problems are reported once, with its path.
- `[slot]` and uses of user components have an optional closing tag
  (`void: "optional"` in the catalog, `open` in the AST). Opening and
  closing tags of the same name pair up like brackets, so a component can
  contain itself (`[x-box]a [x-box]b[/x-box] c[/x-box]`).
- **Host classes** (`classes` option of `render`/`compile`, `render_with` in
  Rust, `bbxlang render --classes`): a map from slot (a `bbx-*` class without
  its prefix, such as `card__title` or `button--primary`) to the host's own
  classes, added after the `bbx-*` class. Set by the host only; invalid
  slots and class names are ignored. Compiled templates include them in their
  precompiled HTML. See `docs/theme.md`.
- `slots` in the catalog: every `bbx-*` class a component's HTML can have.
  A test renders every component with every attribute value and checks the
  list.
- **Design tokens**: `theme/tokens.json` (`bbxlang/tokens.json`,
  `bbxlang::theme::TOKENS`) defines the default theme, with light and dark
  values; the variables of `bbxlang.css` are generated from it.
- `data-bbx-scheme="dark"` / `"light"` on any element forces the theme's
  color scheme there; without it, the system preference applies.
- Attribute defaults in the catalog (`default` in `components`): `alert`
  `type=info`, `badge` `type=neutral`, `button` `variant=primary`,
  `field` `type=text`.

[Unreleased]: https://github.com/Lehenna/bbxlang/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/Lehenna/bbxlang/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/Lehenna/bbxlang/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Lehenna/bbxlang/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Lehenna/bbxlang/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Lehenna/bbxlang/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Lehenna/bbxlang/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Lehenna/bbxlang/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Lehenna/bbxlang/releases/tag/v0.2.0
