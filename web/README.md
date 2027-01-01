# bbxlang website

Landing page, documentation and playground for bbxlang, built with [Astro](https://astro.build) and a little React (only the playground). Built with [Sillar UI](https://github.com/lehenna/sillarui) and its `bbxlang` style. English at `/`, Spanish at `/es/`. Dark first, light on demand.

```sh
# in the root of the repository
npm install && npm run build   # the packages the site uses

# here
npm run dev        # http://localhost:4321/
npm test           # translations and imports
npm run build      # static site in dist/
```

- `src/components/Landing.astro`: the landing. Every example on it is rendered by the real bbxlang engine at build time, and follows the site theme.
- `src/docs/<lang>/*.bbx`: the documentation, **written in bbxlang**. `src/docs/nav.ts` lists the pages; `src/lib/docs.ts` renders them, adds highlighting, anchors and the table of contents. `[code=bbx-live]` shows a block of code with its rendered result. The build fails if a page has an error.
- `src/playground/`: the playground (CodeMirror 6, live preview in a shadow root, lint, format, autofix, share links). `example.ts` holds its single example, which uses every feature; keep it lint-clean.
- `src/i18n/`: screens write English through `translator(lang)`; `es.ts` is the Spanish dictionary, keyed by the English text.
- `src/ui/`: the only imports of Sillar UI.
- `src/lib/icons.ts`: the icon set, shared by Astro and React.
- `scripts/logo.mjs`: builds the logo from geometry (`npm run logo`) into `src/components/logo-path.json`, `public/logo.svg` and `public/favicon.svg`. `scripts/logo-source.png` is the original artwork it was measured from.
- `src/site.ts`: repository and package links, and the base-path helpers.

Deployed to GitHub Pages at <https://bbxlang.lehenna.com> (the custom domain of the repository's Pages settings) by `.github/workflows/pages.yml` on every push to `main`. `SITE_URL` and `SITE_BASE` override the address; build internal links with `localePath()` or `url()`.

`bbxlang` and `@bbxlang/html` are linked from `../packages` (npm workspaces), so the site always documents the code in the same commit.
