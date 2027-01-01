/** Dark until the person chooses: runs before the first paint. */
import { headScript } from "@sillarui/preferences";

export const themeHead = `if(!document.cookie.includes("prefs="))document.cookie="prefs=theme.dark; Path=/; Max-Age=31536000; SameSite=Lax";${headScript()}`;
