# Languages

Some components show a text of their own when the document does not give one: the `Copy` of
`[copy]`, the `Close` of `[modal]`, the "wrote:" after the author of `[quote]`. They are in
English, and your app chooses another language or its own words:

```js
render(source, data, { lang: "es" }); // or "es-MX", …
render(source, data, { messages: { "copy.label": "Copy the code" } });
```

```rust
let options = bbxlang_html::Options::from(bbxlang::Options {
    lang: Some("es".into()),
    ..Default::default()
});
let html = bbxlang_html::render_with(source, &data, &options);
```

- `lang` and `messages` are options of `compile`, `render`, `renderView`, `renderText` and `renderTree`.
- Spanish is included. A language without a translation is English.
- `messages` wins over `lang`, and what the author writes (`[modal close=…]`) wins over both.
- The texts are escaped like any value.

## Messages

| Message | English | Spanish |
|---|---|---|
| `quote.wrote` | ` wrote:` | ` escribió:` |
| `spoiler.title` | Spoiler | Spoiler |
| `youtube.title` | YouTube video | Vídeo de YouTube |
| `page-header.back-label` | Back | Volver |
| `breadcrumbs.label` | Breadcrumbs | Ruta de navegación |
| `pagination.label` | Pagination | Paginación |
| `pagination.prev-label` | Previous | Anterior |
| `pagination.next-label` | Next | Siguiente |
| `filters.submit` | Apply | Aplicar |
| `standings.rank-label` | # | # |
| `standings.name-label` | Name | Nombre |
| `bracket.round-label` | Round {number} | Ronda {number} |
| `bracket.winner-label` | Winner of #{number} | Ganador de #{number} |
| `bracket.loser-label` | Loser of #{number} | Perdedor de #{number} |
| `modal.close` | Close | Cerrar |
| `copy.label` | Copy | Copiar |
| `copy.done` | Copied | Copiado |

`quote.wrote` is what follows the name, with its space. In HTML it goes in
`data-bbx-wrote`, which `bbxlang.css` shows: with your own CSS, show that attribute.

## In React and Astro

`renderView` takes the options above, so a `BbxView` shows them. An imported `.bbx` takes
them from `bbx-components`, for every document, or from its `bbx` prop:

```ts
// bbx-components.ts
export const lang = "es";
export const messages = { "copy.label": "Copiar el código" };
```

```tsx
<Welcome user={user} bbx={{ lang: locale }} />
```

A `bbx` value that is not `{ lang?, messages? }` is data, as any other prop.

Dates and countdowns are formatted in the browser with the `locale` of `hydrate` or
`BbxActions`, which is the reader's by default.
