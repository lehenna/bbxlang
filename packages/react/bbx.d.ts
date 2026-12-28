/** A document, as a component: its props are its data, and `actions`, what its buttons and forms do. */
declare module "*.bbx" {
  const Sheet: (data: { actions?: { [name: string]: (value: any, event: Event) => unknown } | {} | null; [name: string]: unknown }) => import("react").ReactNode;
  export default Sheet;
}
