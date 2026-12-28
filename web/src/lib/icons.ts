/** 16×16 stroke icons, shared by the Astro pages and the playground. */
export const ICONS = {
  arrow: "M3 8h10M9 4l4 4-4 4",
  external: "M6.5 3.5h-3v9h9v-3M9 3h4v4M13 3L7.5 8.5",
  book: "M2.5 3.5c2-.8 3.8-.6 5.5.6 1.7-1.2 3.5-1.4 5.5-.6v9c-2-.8-3.8-.6-5.5.6-1.7-1.2-3.5-1.4-5.5-.6zM8 4.1v9",
  play: "M5 3.2v9.6L12.5 8z",
  copy: "M5.5 5.5h7v7h-7zM3.5 10.5v-7h7",
  check: "M3.5 8.5l3 3 6-7",
  moon: "M13 9.5A5.5 5.5 0 116.5 3a4.5 4.5 0 006.5 6.5z",
  sun: "M8 5.5a2.5 2.5 0 110 5 2.5 2.5 0 010-5zM8 1.5v1.5M8 13v1.5M1.5 8H3M13 8h1.5M3.4 3.4l1 1M11.6 11.6l1 1M3.4 12.6l1-1M11.6 4.4l1-1",
  globe: "M8 1.75a6.25 6.25 0 110 12.5 6.25 6.25 0 010-12.5zM1.75 8h12.5M8 1.75c1.6 1.7 2.4 3.8 2.4 6.25S9.6 12.55 8 14.25C6.4 12.55 5.6 10.45 5.6 8S6.4 3.45 8 1.75z",
  menu: "M2.5 4.5h11M2.5 8h11M2.5 11.5h11",
  close: "M4 4l8 8M12 4l-8 8",
  chevron: "M4 6l4 4 4-4",
  left: "M10 3L5 8l5 5",
  right: "M6 3l5 5-5 5",
  format: "M3 4h10M3 8h6M3 12h8",
  wand: "M3 13l7-7M9 3v2M12 6h2M12 3l-1 1M5 3v1.5M3.5 4.5H5",
  share: "M8 2v8M5 5l3-3 3 3M3 9v4h10V9",
  reset: "M2.5 8a5.5 5.5 0 105.5-5.5H5M7 .5l-2 2 2 2",
  bolt: "M9 1.5L3.5 9H8l-1 5.5L12.5 7H8z",
  code: "M5.5 4.5L2 8l3.5 3.5M10.5 4.5L14 8l-3.5 3.5",
  braces: "M5.5 2.5C4 2.5 4 3.5 4 5s-.5 3-2 3c1.5 0 2 1.5 2 3s0 2.5 1.5 2.5M10.5 2.5c1.5 0 1.5 1 1.5 2.5s.5 3 2 3c-1.5 0-2 1.5-2 3s0 2.5-1.5 2.5",
  eye: "M1.5 8S4 3.5 8 3.5 14.5 8 14.5 8 12 12.5 8 12.5 1.5 8 1.5 8zM8 6.25a1.75 1.75 0 110 3.5 1.75 1.75 0 010-3.5z",
  alert: "M8 2l6.5 11.5h-13zM8 6.5v3M8 11.5v.01",
  shield: "M8 1.5l5 2v4c0 3.2-2.1 5.6-5 7-2.9-1.4-5-3.8-5-7v-4z",
  feather: "M13 3c-4 0-8 3-8.5 8.5L3 13M5 10.5h5M6.5 8h4.5",
  gauge: "M2.5 11a5.5 5.5 0 1111 0M8 11l2.5-3.5",
  sparkle: "M8 2l1.4 4.6L14 8l-4.6 1.4L8 14l-1.4-4.6L2 8l4.6-1.4z",
  plug: "M6 1.5v3M10 1.5v3M4 4.5h8v3a4 4 0 01-8 0zM8 11.5v3",
  layers: "M8 2L1.5 5.5 8 9l6.5-3.5zM1.5 8.5L8 12l6.5-3.5M1.5 11.5L8 15l6.5-3.5",
  terminal: "M2 3h12v10H2zM4.5 6l2 2-2 2M8 10h3.5",
  box: "M8 1.5l6 3v7l-6 3-6-3v-7zM2 4.5l6 3 6-3M8 7.5v7",
  heart: "M8 13.5S2 10 2 6a3 3 0 016-1 3 3 0 016 1c0 4-6 7.5-6 7.5z",
  npm: "M2 4h12v6H8v2H5v-2H2zM5 6v4M8 6v3M11 6v4",
  crate: "M2 5l6-3 6 3v6l-6 3-6-3zM2 5l6 3 6-3M8 8v6",
} as const;

export type IconName = keyof typeof ICONS | "github";

export const GITHUB =
  "M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z";

/** The SVG markup of an icon, for static HTML. */
export function iconSvg(name: IconName, cls = "ic"): string {
  if (name === "github") return `<svg class="${cls}" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="${GITHUB}"/></svg>`;
  return `<svg class="${cls}" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${ICONS[name]}"/></svg>`;
}
