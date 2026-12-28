# bbxlang in Astro

Pages written in bbxlang and drawn at build time, with Astro components in them.

| File | What it shows |
| --- | --- |
| `src/pages/index.astro` | Imports `songs.bbx` and gives it its data. |
| `src/pages/party.astro` | The same document, whose button does something else here. |
| `src/pages/plain.astro` | A document without anything interactive: the page has no JavaScript. |
| `src/pages/landing.astro` | A whole page in one document: menu, hero, features and prices, with its own styles. |
| `src/sheets/site.bbx` | A library: declares the host component `song-player` and its fallback. |
| `src/bbx-components.ts` | What this site draws in its documents. |
| `src/bbx-actions.ts` | What the actions do in every page that does not say otherwise. |

From the root of the repository:

```sh
npm install
npm run build
npm run dev -w bbxlang-example-astro
```
