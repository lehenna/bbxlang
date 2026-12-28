# bbxlang in Next.js

A page written in bbxlang and evaluated on the server, with React components in it.

| File | What it shows |
| --- | --- |
| `sheets/site.bbx` | A library: declares the host component `site-search` and its fallback. |
| `sheets/songs.bbx` | The page, as an author writes it. |
| `app/page.tsx` | Server component: imports `songs.bbx` and gives it its data and its action `send`, a server function. No WebAssembly in the browser. |
| `app/songs/[id]/page.tsx` | Another page, with its own `send`. |
| `next.config.ts` | `withBbx`, which makes those imports work. |
| `bbx-components.tsx` | What this site draws in its documents. |
| `app/site-actions.tsx` | Client component: the actions and links that every page shares, with `BbxActions`. |
| `app/site-search.tsx` | The host component: it filters while the reader writes. |
| `app/hosts.ts` | The props of the host components, written by `bbxlang types` from the library. |
| `app/audio-player.tsx` | It replaces the official `[audio]`. |

From the root of the repository:

```sh
npm install
npm run build
npm run dev -w bbxlang-example-next
npm run types -w bbxlang-example-next # after changing the props in sheets/site.bbx
```
