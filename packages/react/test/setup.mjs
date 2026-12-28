// A browser (jsdom), and the React of the `REACT` variable for everything.
import { registerHooks } from "node:module";
import { JSDOM } from "jsdom";

if (process.env.REACT === "18") {
  const home = new URL("../../../tests/react-18/", import.meta.url).href;
  registerHooks({
    resolve(specifier, context, next) {
      const react = /^react(-dom)?($|\/)/.test(specifier) && !context.parentURL?.startsWith(home);
      return next(specifier, react ? { ...context, parentURL: `${home}package.json` } : context);
    },
  });
}

const { window } = new JSDOM("<!DOCTYPE html><body></body>", { url: "https://site.test/shop?page=1", pretendToBeVisual: true });
for (const name of ["window", "document", "location", "HTMLElement", "HTMLInputElement", "HTMLSelectElement", "MutationObserver", "Node", "Event", "MouseEvent", "FormData", "addEventListener", "removeEventListener"]) {
  Object.defineProperty(globalThis, name, { value: name === "window" ? window : name.endsWith("Listener") ? window[name].bind(window) : window[name], configurable: true, writable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
