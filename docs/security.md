# Security

bbxlang is meant for content written by users, such as forum posts, comments and
CMS pages. The renderer is safe by construction: it never copies input into
HTML without going through an escaper or an allow-list.

## What is guaranteed

- **No raw HTML.** `<script>` in a post is shown as text. bbxlang has no tag that outputs HTML as is.
- **Everything is escaped.** Text, `{{values}}` and attribute values are HTML-escaped, with `& < > " '`. Attributes are always quoted.
- **URLs are allow-listed.** `href` and `src` accept relative URLs and `https:`, `http:`, `mailto:`, `tel:`, plus `data:` only for base64 PNG, JPEG, GIF, WebP and AVIF images. URLs with quotes, spaces, `<`, `>`, backslashes or control characters are rejected. Everything else, such as `javascript:` or `data:text/html`, is dropped and reported as BBX204.
- **CSS is allow-listed.** `color`, `bg`, `size`, `width`, `pad` and similar values must be a valid color, length or theme keyword. Anything else, such as `red;background:url(…)` or `expression(…)`, produces no `style` at all.
- **Enum attributes are allow-listed.** A value that is not in the list, such as `[alert type={{x}}]` with an unexpected `x`, is replaced by the default (`info`), or dropped when there is none.
- **Styles are typed.** Each value of a `[style]` is read as its type and written again: no text of the author reaches the CSS. There is no `url()`, and the styles of a document cannot leave it (`position: absolute`, `z-index`, `transform` and the like are only for libraries). Its class names have a hash of their content, so it cannot restyle `bbx-*` or other documents.
- **Host classes are validated.** The `classes` option only adds valid class names, after the `bbx-*` ones; anything else is ignored.
- **User components are typed.** Props of `[component]`s are validated by their type like official attributes, and a component only sees its props.
- **Host components are defined by you.** Only component libraries can define them, and a document cannot define them again: the props your code receives have the types you chose. A `url` is always safe; an `any` is data as it came, so do not use it as a link or as HTML.
- **No event handlers.** No attribute name comes from input, so `onclick` and friends cannot appear.
- **Links are polite.** External links, `//host` included, get `rel="nofollow noopener noreferrer"`. YouTube embeds use `youtube-nocookie.com` and only accept a valid video id.
- **Actions are explicit.** `action` names must be plain text in the source, never `{{values}}`, so data cannot pick which function runs. Pass `actions` to `check` to reject unknown names.

Dynamic values get the same treatment as static ones: a URL or color that
arrives through `{{…}}` is validated when the template renders.

## Links to your own site

Data shared by several clients often has whole addresses, which are outside links for
bbxlang. Say which site is yours, and they are not:

```ts
render("[url={{href}}]Ada[/url]", { href: "https://site.com/es/ada" }, { origin: "https://site.com" });
// <a href="/es/ada">Ada</a>
```

```rust
let options = bbxlang_html::Options { origin: Some("https://site.com".into()), ..Default::default() };
```

- `renderView` and `compile` have it too, and it works in every link: `[url]`, `[button href]`,
  `[pagination]`, cards, `[standings]`…
- The origin must be exactly the same: `https://site.com.evil.com`, `http://site.com` and
  another port are still outside. So is `https://site.com//evil.com`, which as a path would
  be another site. URLs are validated first, like always.
- Any address of the site does: only its origin counts. One that is not `http(s)://…` is ignored.
- Only links change. Images, plain text, the view tree and the props of your
  [host components](user-components.md#host-components) keep the whole address.

## Limits

- Nesting is limited to 128 levels; deeper tags are shown as text.
- `[each]` renders at most 10,000 items.
- Expressions are limited to 64 levels of nesting.
- User components render at most 32 inside one another, and one render expands components and `[slot]`s up to a budget of 8 MiB of their source (plus 16 bytes each). Past it, further uses render nothing, so a post that defines components using each other twice cannot grow exponentially. `check` warns (BBX305) when a component or a document goes past either limit. A component that uses itself is an error and renders nothing.
- The parser, checker, renderer and formatter never panic. This is checked with property tests over random input.

## What is not covered

- **Size.** A document can be as large as it wants, also with styles. Give its container `contain: paint` so that nothing shows out of it.
- **Your actions.** bbxlang only tells your code which action was clicked and with what value. Validate those values on the server like any other input.
- **Your CSS.** `class=` lets authors pick from your stylesheet's classes. If some of your classes should not be used in posts, check the `class` attribute or remove it before rendering.
- **Size of output.** Limit the length of input you accept, as with any user content.

Found a way around these guarantees? Please report it privately, as described
in [SECURITY.md](../SECURITY.md).
