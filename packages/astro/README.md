<p align="center">
  <a href="https://lehenna.github.io/bbxlang/">
    <img src="https://raw.githubusercontent.com/Lehenna/bbxlang/main/assets/logo.svg" alt="bbxlang" width="160">
  </a>
</p>

Imports **bbxlang** (BBCode on steroids) documents in Astro as components, with your own
components in them. For Astro 7.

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
import Songs from "../sheets/songs.bbx";
---

<Songs songs={await getSongs()} />
```

- Its props are its data. It is drawn at build time or on the server.
- A page has no JavaScript unless a document of it needs some: then, about 2 KB (gzip).
- `src/bbx-components.ts` says what your site draws.
- What the actions do goes in a `<script>` of each page, and those of the whole site, in `src/bbx-actions.ts`.
- An error in a document stops the build with its file, line and column.

[Guide](https://github.com/Lehenna/bbxlang/blob/main/docs/astro.md) · [Example](https://github.com/Lehenna/bbxlang/tree/main/examples/astro) · [Documentation of the language](https://lehenna.github.io/bbxlang/docs/)

MIT © 2026 Lehenna and the bbxlang contributors.
