/** Sillar UI ships its Astro components as source, without type declarations. */
declare module "@sillarui/astro/*.astro" {
  const component: (props: Record<string, unknown>) => unknown;
  export default component;
}
