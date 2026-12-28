# bbxlang website

Landing page, documentation and playground for bbxlang, built with [Astro](https://astro.build) and a little React (only the playground). English at `/`, Spanish at `/es/`. Light and dark themes.

```sh
# in the root of the repository
npm install && npm run build   # the packages the site uses

# here
npm run dev        # http://localhost:4321/bbxlang/
npm run build      # static site in dist/
```

- `src/components/Landing.astro`: the landing. Every example on it is rendered by the real bbxlang engine at build time, and follows the site theme.
- `src/docs/<lang>/*.bbx`: the documentation, **written in bbxlang**. `src/docs/nav.ts` lists the pages; `src/lib/docs.ts` renders them, adds highlighting, anchors and the table of contents. `[code=bbx-live]` shows a block of code with its rendered result. The build fails if a page has an error.
- `src/playground/`: the playground (CodeMirror 6, live preview in a shadow root, lint, format, autofix, share links). `example.ts` holds its single example, which uses every feature; keep it lint-clean.
- `src/i18n/ui.ts`: every interface string, in English and Spanish.
- `src/lib/icons.ts`: the icon set, shared by Astro and React.
- `scripts/logo.mjs`: builds the logo from geometry (`npm run logo`) into `src/components/logo-path.json`, `public/logo.svg` and `public/favicon.svg`. `scripts/logo-source.png` is the original artwork it was measured from.
- `src/site.ts`: repository and package links, and the base-path helpers.

Deployed to GitHub Pages at <https://lehenna.github.io/bbxlang/> by `.github/workflows/pages.yml` on every push to `main`. The site is served under `/bbxlang/` (`base` in `astro.config.mjs`): build internal links with `localePath()` or `url()` from `src/site.ts`, never a bare `/path`. With a custom domain, set `site` to it and remove `base`.

`bbxlang` and `@bbxlang/html` are linked from `../packages` (npm workspaces), so the site always documents the code in the same commit.
