/**
 * The browser side of Sillar UI: behaviors, and the theme preference. The client
 * router swaps the page when the language changes, so both are set up again.
 */
import { mountLive } from "@sillarui/core";
import "@sillarui/core/auto";
import { apply, read, watch } from "@sillarui/preferences";


/** The rendered bbxlang components follow the site's theme, not the system's. */
const followTheme = () => {
  const root = document.documentElement;
  root.dataset.bbxScheme = root.dataset.theme;
};

export function startUi() {
  followTheme();
  watch(followTheme);
  document.addEventListener("astro:after-swap", () => {
    apply(read());
    mountLive(document.body);
  });
}
