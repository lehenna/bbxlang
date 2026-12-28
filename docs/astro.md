# Astro

`@bbxlang/astro` lets Astro import a `.bbx` as a component. It is drawn at build time
or on the server, without React.

```sh
npm install @bbxlang/html @bbxlang/astro
```

```js
// astro.config.mjs
import bbx from "@bbxlang/astro";

export default defineConfig({ integrations: [bbx()] });
```

```astro
---
// src/pages/index.astro
import "@bbxlang/html/bbxlang.css"; // optional default theme
import Songs from "../sheets/songs.bbx";
---

<Songs songs={await getSongs()} />
```

Its props are its data. A page gets **no JavaScript** unless one of its documents has
something that moves (actions, tabs, `[copy]`, dates in the reader's language): then
it gets about 2 KB (gzip), once. [`examples/astro`](../examples/astro) is a complete site.

## Your components

`bbx-components.ts`, in `src/` or next to `package.json`, says what your site draws in every
document. It is optional:

```ts
import Player from "./components/Player.astro";

export const components = { "song-player": Player };
export { default as link } from "./components/Link.astro"; // optional: draws the links
```

- A [host component](user-components.md#host-components) gets its props in camelCase,
  already validated, and its content in `<slot />`.
- One that replaces an **official component** also gets `html`, the attributes of its
  first tag: `<audio {...Astro.props.html}>` keeps its look.
- For one of React or another framework that needs the browser, write an `.astro`
  around it: `<Search client:load {...Astro.props} />`.

## Actions

A document only names them, `[button action=save]`. The page that uses it says what
they do, in a `<script>`, with [`hydrate`](language.md#7-actions):

```astro
<div id="songs"><Songs songs={await getSongs()} /></div>

<script>
  import { hydrate } from "@bbxlang/html/runtime";

  hydrate(document.querySelector("#songs"), {
    actions: { save: (id) => favorites.add(id) }, // only here
  });
</script>
```

Another page can have its own `save`, also with the same document.

**On the server**, call an [Astro action](https://docs.astro.build/en/guides/actions/)
from there. It needs an adapter, like any other:

```ts
import { actions } from "astro:actions";

hydrate(document.querySelector("#songs"), {
  actions: { save: (id) => actions.saveSong({ id }) }, // runs on the server
});
```

**Those of the whole site** go in `bbx-actions.ts`, in `src/` or next to `package.json`.
It is optional, and exports the options of `hydrate`. The ones of the page go first:

```ts
export const actions = { "cart.add": (id) => cart.add(id) };
export const locale = "en"; // optional
```

With `<ClientRouter />`, a script runs only once, so connect them each time a page is shown:

```ts
document.addEventListener("astro:page-load", () => {
  const root = document.querySelector("#songs");
  if (root) hydrate(root, { actions });
});
```

## Libraries and errors

The `components` of [`bbxlang.config.json`](tooling.md) are the libraries that documents
can use, and its `actions`, the ones that exist. An error in a document stops the
build, with its file, line and column. In development, editing a document or a library
updates the page.

`import source from "./songs.bbx?raw"` still gives its text. Documents that users
write, or that live in a database, go through `render` of `@bbxlang/html`.
