<p align="center">
  <a href="https://lehenna.github.io/bbxlang/">
    <img src="https://raw.githubusercontent.com/Lehenna/bbxlang/main/assets/logo.svg" alt="bbxlang" width="160">
  </a>
</p>

Shows **bbxlang** (BBCode on steroids) in React, with your own components in it.
For React 18.2 and later, with or without Server Components.

```sh
npm install @bbxlang/html @bbxlang/react
```

```tsx
import { renderView } from "@bbxlang/html";
import { BbxView } from "@bbxlang/react";

const components = { "site-search": SiteSearch, audio: AudioPlayer };
const view = renderView(source, data, { components: libraries, keep: Object.keys(components) });

<BbxView view={view} components={components} actions={{ "cart.add": (id) => cart.add(id) }} />;
```

In Next.js, import the document. It is a server component, and its props are its data:

```tsx
// next.config.ts
import { withBbx } from "@bbxlang/react/next";

export default withBbx({});

// app/page.tsx
import Songs from "../sheets/songs.bbx";

export default async function Page() {
  return <Songs songs={await getSongs()} actions={{ save }} />; // `save` is a server function
}
```

- `BbxView` shows a view. It has no hooks: it works in server and client components.
- `BbxActions` connects `action=`, `[copy]`, `[modal]` and the links of your router to everything inside it.
- `useBbxAction(name)` calls an action from your own components.
- `BbxComponents` has the types of the props of every component.

What has no state and is not yours stays as HTML, so a bracket of thousands of
elements costs React almost nothing. Fields, focus, tabs and open details survive
updates. It adds about 3 KB (gzip) to a page whose view is made on the server.

- [Guide](https://github.com/Lehenna/bbxlang/blob/main/docs/react.md) and [Next.js example](https://github.com/Lehenna/bbxlang/tree/main/examples/next)
- [Documentation of the language](https://lehenna.github.io/bbxlang/docs/)

MIT © 2026 Lehenna and the bbxlang contributors.
