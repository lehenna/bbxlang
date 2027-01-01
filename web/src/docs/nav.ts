export interface DocPage {
  /** URL segment after /docs/ ("" is the introduction). Also the file name in src/docs/<lang>/ ("index" for ""). */
  slug: string;
  title: string;
  description: string;
}
export interface DocGroup {
  title: string;
  pages: DocPage[];
}

export const groups: DocGroup[] = [
  {
    title: "Getting started",
    pages: [
      {
        slug: "",
        title: "Introduction",
        description: "What bbxlang is, what it is for, and how its pieces fit together.",
      },
      {
        slug: "philosophy",
        title: "Philosophy",
        description: "The ideas behind bbxlang, and the trade-offs it makes on purpose.",
      },
      {
        slug: "installation",
        title: "Installation",
        description: "Install bbxlang for JavaScript, TypeScript, Rust or the command line, and render your first template.",
      },
      {
        slug: "react",
        title: "React",
        description: "Show documents in React, Next.js and Vite, with your own components, actions and links.",
      },
      {
        slug: "astro",
        title: "Astro",
        description: "Import documents in Astro as components, without JavaScript unless they need it.",
      },
    ],
  },
  {
    title: "The language",
    pages: [
      {
        slug: "syntax",
        title: "Syntax",
        description: "Tags, attributes, comments and escapes: classic BBCode with a few careful additions.",
      },
      {
        slug: "values",
        title: "Values and expressions",
        description: "Insert data with {{paths}}, and compare it with a small, safe expression language.",
      },
      {
        slug: "logic",
        title: "Conditions and loops",
        description: "Show content conditionally with [if], and repeat it for every item of a list with [each].",
      },
      {
        slug: "components",
        title: "Components",
        description: "Every built-in tag: text, layout, blocks, tables, media and forms, with live examples.",
      },
      {
        slug: "actions",
        title: "Actions and forms",
        description: "Connect buttons, forms and fields to your code with plain, explicit action names.",
      },
      {
        slug: "user-components",
        title: "Your own components",
        description: "Reusable pieces with typed props and a slot, defined in plain bbxlang: [component], [prop] and [slot].",
      },
      {
        slug: "styles",
        title: "Styles",
        description: "Your own look, written like CSS and the same on every platform: [style] and style=.",
      },
      {
        slug: "theme",
        title: "Theme and classes",
        description: "The default theme, light and dark, design tokens, and mapping every class to your own design system.",
      },
    ],
  },
  {
    title: "Component catalog",
    pages: [
      {
        slug: "pages",
        title: "Parts of a page",
        description: "The title of a page, covers, section titles, empty states and calls to action: [page-header], [hero], [section-header] and [empty-state].",
      },
      {
        slug: "content",
        title: "Lists and facts",
        description: "Figures, facts, people, timelines, messages and progress: [stats], [facts], [items], [timeline], [message] and [badge].",
      },
      {
        slug: "icons",
        title: "Icons",
        description: "158 icons drawn as SVG, alone or inside of other components, and how to use those of your app: [icon].",
      },
      {
        slug: "media",
        title: "Media",
        description: "Files, songs, galleries, carousels, logos and streams: [file], [track], [gallery], [carousel], [logos] and [twitch].",
      },
      {
        slug: "navigation",
        title: "Navigation",
        description: "Menus, breadcrumbs, page links that work without JavaScript, and steps of a process: [menu], [breadcrumbs], [pagination] and [steps].",
      },
      {
        slug: "identity",
        title: "People and teams",
        description: "Pictures, initials, names and flags: [avatar], [avatar-group], [user] and [flag].",
      },
      {
        slug: "competition",
        title: "Matches and results",
        description: "Show who plays whom and how it ended: [matchup], [scoreboard] and [score].",
      },
      {
        slug: "bracket",
        title: "Brackets",
        description: "Elimination brackets drawn from your data with [bracket], [round] and [matchup], without JavaScript.",
      },
      {
        slug: "standings",
        title: "Standings",
        description: "Ranking tables from a list: ranks, pictures, links, qualifying rows and your own row, with [standings].",
      },
      {
        slug: "data",
        title: "Data and dates",
        description: "Dates in the reader's language with [time], and where to go for tables and charts.",
      },
      {
        slug: "datagrid",
        title: "Data grids",
        description: "Turn any list of objects into a table with [datagrid]: pick columns, read nested keys, align numbers.",
      },
      {
        slug: "chart",
        title: "Charts",
        description: "Bar, line, area and pie charts drawn as SVG on the server, with no JavaScript: [chart].",
      },
      {
        slug: "interactive",
        title: "Interactive pieces",
        description: "A copy-to-clipboard button with [copy], and what the small runtime adds to the HTML.",
      },
      {
        slug: "modal",
        title: "Modals",
        description: "Dialogs opened by a button, built on <dialog>: they open and close without JavaScript in current browsers, with [modal].",
      },
    ],
  },
  {
    title: "Tooling and reference",
    pages: [
      {
        slug: "tooling",
        title: "Check, lint and format",
        description: "Diagnostics, lint rules with autofix, the formatter, the CLI and editor support.",
      },
      {
        slug: "api",
        title: "JavaScript and Rust API",
        description: "Every function of the npm package and the crate, the entry points and their sizes.",
      },
      {
        slug: "renderers",
        title: "Write a renderer",
        description: "Draw documents on any platform from the view tree: native views, PDF, a terminal or another framework.",
      },
      {
        slug: "security",
        title: "Security",
        description: "What the renderer guarantees, its limits, and what stays your responsibility.",
      },
    ],
  },
];

export const pages: DocPage[] = groups.flatMap((g) => g.pages);
