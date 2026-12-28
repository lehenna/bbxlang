/** A document, as an Astro component: its props are its data. */
declare module "*.bbx" {
  const Sheet: (data: { [name: string]: unknown }) => any;
  export default Sheet;
}
