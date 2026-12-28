# React

`@bbxlang/react` shows a document in React 18.2 or later, with your own components
in it. Documents stay what they are: text that anyone can write, without code.

```sh
npm install @bbxlang/html @bbxlang/react
```

```tsx
import { renderView } from "@bbxlang/html";
import { BbxView } from "@bbxlang/react";
import "@bbxlang/html/bbxlang.css"; // optional default theme

const components = { "site-search": SiteSearch, audio: AudioPlayer };
const view = renderView(source, data, { components: libraries, keep: Object.keys(components) });

<BbxView view={view} components={components} />;
```

`renderView` gives the [web view](view.md), which is plain JSON. Make it on the
server and the browser gets no WebAssembly: only about 3 KB (gzip) of listeners,
or 4.7 KB if `BbxView` runs there too.

In Next.js, [import the `.bbx`](#in-nextjs) instead: it does all of this for you.
[`examples/next`](../examples/next) is a complete Next.js app.

## `BbxView`

It has no hooks, so it works in server and client components.

| Prop | What it is |
| --- | --- |
| `view` | What `renderView` returned. |
| `components` | What your app draws, by name: the same names as in `keep`. |
| `link` | Your router's link, for every link of the view. Needs `links: "component"` in `renderView`. |
| `className` | Class of the `<div>` around the document. |
| `actions`, `locale`, `onError`, `onNavigate`, `onPrefetch` | Those of `BbxActions`, which it adds for you. |

In a server component, `actions` are [server functions](#actions-of-a-page). Those of the
browser, and the other functions, go in a `BbxActions` of a client component.

The CSS of the document's [styles](styles.md) goes with it: React 19 puts it in the
head, once for each document; React 18, before the content. If your page already
has it, or its Content Security Policy forbids `<style>`, pass
`withoutCss: true` to `renderView` and serve `css(source)` yourself.

## `BbxActions`

Put it around your documents, once is enough, to connect them to your app:

```tsx
"use client";

export function SiteActions({ children }) {
  const router = useRouter();
  return (
    <BbxActions
      actions={{ "cart.add": (id) => cart.add(id), "profile.save": async (form) => api.save(form) }}
      onNavigate={(href) => router.push(href)}
      onPrefetch={(href) => router.prefetch(href)}
    >
      {children}
    </BbxActions>
  );
}
```

- **`actions`**: like in `hydrate`, `(value, event)`. A button or a form is `aria-busy`
  while its promise is pending, and cannot be sent twice.
- **`onNavigate(href, event, element)`**: a link or a search form that leads to another page of
  your site: see [Navigation](#navigation).
- **`onPrefetch(href)`**: once per link, when the pointer or the focus stays on it for a moment.
- **`onError(error, action)`**: a missing action, or one that fails.
- **`locale`**: language of `[time format=…]`; the browser's by default. On a server that
  knows it, pass it to `BbxView`.
- Any other prop goes to its `<div>`, which has no box (`display: contents`).

One inside another adds its actions to those outside.

### Navigation

`onNavigate` is called instead of loading the page, with the address and its origin removed
(`/shop?page=2`), for:

- a plain click on a link, also the ones of `[pagination]` or `[standings]`;
- a form with `method="get"` (the default) and no action: `[form]` without `action`, or a
  `<form>` of your components. The address is the one that the browser would open, with its fields.

New tabs, other targets, downloads, other sites, `#anchors`, POST forms and forms whose
`onSubmit` calls `preventDefault` stay as they are.

`element` is the `<a>` or the `<form>`, to do something else for some of them:

```tsx
const [pending, start] = useTransition();

<BbxActions
  aria-busy={pending}
  onNavigate={(href, _, element) =>
    start(() => (element.localName === "form" ? router.replace(href, { scroll: false }) : router.push(href)))
  }
>
```

With a router whose functions return a promise, return it: the link or the form has
`aria-busy="true"` until it ends, to show it with CSS (`form[aria-busy]`), and an error goes to
`onError` with the name `"navigate"`. `hydrate` does the same without React.

## `useBbxAction`

Calls an action from your own component: `const add = useBbxAction("cart.add")`,
then `add(id)`. It is always the same function, and it returns what the action does.

## Your components

A [host component](user-components.md#host-components) gets its props in camelCase
(`page-size` → `pageSize`), already validated, and its content as `children`.

One that replaces an **official component** gets the props of the
[catalog](components.md), and `html`: the attributes its first tag would have, for
React. Spread them to keep its classes and its behavior:

```tsx
import type { BbxComponents, BbxOfficialProps } from "@bbxlang/react";

function AudioPlayer({ src, html }: BbxOfficialProps<"audio">) {
  return <Player {...html} src={src} />;
}

const components: BbxComponents<{ "site-search": { q?: string } }> = {
  "site-search": SiteSearch,
  audio: AudioPlayer,
};
```

- `icon` draws `[icon]` and the icons of every other component, with any `name`: also those
  that are only in your app.
- A `field` of yours takes part in its form if it draws a control with its `name`.
- A name in `keep` without a component shows its content, and warns in development.
- In a server component they can be `async`.
- With `link`, pass on every prop you do not use: some links get their content in
  `dangerouslySetInnerHTML`.

### Their types

`bbxlang types` writes the props of your host components from the libraries that
declare them, so both cannot disagree:

```sh
npm install -D bbxlang
npx bbxlang types sheets/site.bbx --out app/hosts.ts
```

```ts
import type { BbxHosts } from "./hosts";

const components: BbxComponents<BbxHosts> = { "site-search": SiteSearch, audio: AudioPlayer };
```

A prop is always there if it is `required` or has a `default`. One of type `any` is
`unknown`, as nothing checked it. If the data is yours, say what it is:
`BbxComponents<BbxHosts & { "site-filters": { filters: Filter[] } }>`.

With the libraries in `bbxlang.config.json`, `bbxlang types --out app/hosts.ts --check`
fails in CI when the file is out of date. `hostTypes(libraries)` of `bbxlang` gives
the same text to your own scripts.

## In Next.js

Import a `.bbx` and use it as a component. Its props are its data:

```tsx
// next.config.ts
import { withBbx } from "@bbxlang/react/next";

export default withBbx({});

// app/page.tsx
import Songs from "../sheets/songs.bbx";

export default async function Page() {
  return <Songs songs={await getSongs()} />;
}
```

It is a **server component**: the page arrives as HTML, and the browser gets neither
the document nor WebAssembly. Only what needs the browser is a client component: tabs
and times of `@bbxlang/react`, and those of yours that say `"use client"`.

**`bbx-components.tsx`**, next to `package.json` or in `src/`, says what your app draws
in every document. It is optional, and must not say `"use client"` itself:

```tsx
// bbx-components.tsx
import type { BbxComponents } from "@bbxlang/react";

export const components: BbxComponents<BbxHosts> = { "site-search": SiteSearch, audio: AudioPlayer };
export { default as link } from "next/link"; // optional: draws the links
```

**`bbxlang.config.json`** is the one of the [command line](tooling.md): its `components`
are the libraries that documents can use, and its `actions`, the ones that exist.

- An error in a document stops the build, and in development it shows its file and
  line. Editing a document or a library updates the page.
- It works with Turbopack and webpack. For another tool with webpack loaders, use
  `@bbxlang/react/loader`, and `/// <reference types="@bbxlang/react/bbx" />` for the types.
- **Import documents from server components.** A client component can import one too, but
  then the browser evaluates it, and downloads about 375 KB (gzip) more. Pass
  the document as its `children` instead.
- The import is for the documents of your app. Those that users write, or that live in a
  database, go through `renderView`.

### Actions of a page

A document only names them, `[button action=save]`. The page that uses it says what
they do, so two pages can have a `save` each, also with the same document:

```tsx
// app/songs/page.tsx
import Songs from "../../sheets/songs.bbx";

async function save(id: string) {
  "use server";
  await db.favorites.add(id); // on the server
  revalidatePath("/songs");
}

export default async function Page() {
  return <Songs songs={await getSongs()} actions={{ save }} />;
}
```

- In a server component, `actions` are **server functions**. They get the `value`, or what
  the form has, and not the event. Check it, as in any other request.
- For those of the browser, put a `BbxActions` around the document, in a client component
  of that page. If a client component imports the document, its `actions` takes them too.
- An action that the page does not give is looked for in the `BbxActions` around, such as
  the one of `layout.tsx`.
- To call a server function from a client component, give it only the value,
  `{ save: (id) => save(id) }`, or with what it needs of the event:
  `{ save: (id, event) => save(id, { quick: (event as MouseEvent).shiftKey }) }`.
  [Why](platforms.md#what-a-function-gets).

For the rest of the page:

1. **What every page shares goes in a `BbxActions`** of a client component, around the
   pages (in `layout.tsx`), with `onNavigate={(href) => router.push(href)}` if there is no `link`.
2. **Filters and searches live in the URL**: a host component calls
   `router.replace("/?q=…")`, and the page is evaluated again with the new data.
   Focus, tabs and what was written stay.
3. **After an action that changes data**, call `router.refresh()`, or
   `revalidatePath` in a server action.

## In Vite

The same import, `bbx-components.tsx` and `bbxlang.config.json` work with the plugin:

```ts
// vite.config.ts
import { bbx } from "@bbxlang/react/vite";

export default defineConfig({ plugins: [bbx(), react()] });
```

For the types, add `/// <reference types="@bbxlang/react/bbx" />` to a `.d.ts` of your
`src/`. An app that runs only in the browser evaluates its documents there, with
about 375 KB (gzip) of WebAssembly. To avoid it, make the view on your server with
`renderView` and give it to `BbxView`.

In Astro, use [`@bbxlang/astro`](astro.md): it does not need React.
