import { stripBase, url } from "../site";

export const LANGS = ["en", "es"] as const;
export type Lang = (typeof LANGS)[number];
export const DEFAULT_LANG: Lang = "en";
export const LANG_NAMES: Record<Lang, string> = { en: "English", es: "Español" };

/** `/docs` → `/es/docs` for Spanish, under the site base. Paths always start with `/`. */
export function localePath(lang: Lang, path = "/"): string {
  const p = path.startsWith("/") ? path : `/${path}`;
  return url(lang === DEFAULT_LANG ? p : `/${lang}${p === "/" ? "/" : p}`);
}

/** The same page in another language. `pathname` may include the site base. */
export function switchLang(pathname: string, to: Lang): string {
  const bare = stripBase(pathname).replace(/^\/es(?=\/|$)/, "") || "/";
  return localePath(to, bare);
}

export function langFromPath(pathname: string): Lang {
  return /^\/es(\/|$)/.test(stripBase(pathname)) ? "es" : "en";
}

const en = {
  meta: {
    title: "bbxlang — BBCode on steroids",
    description:
      "bbxlang is a markup language for user content: every BBCode post is valid, plus values, logic, components and actions, rendered to safe HTML from one Rust core.",
  },
  nav: { docs: "Docs", playground: "Playground", github: "GitHub", theme: "Toggle theme", lang: "Language", menu: "Menu", home: "bbxlang home" },
  hero: {
    chip: "Open source · MIT",
    title: "BBCode on steroids.",
    lead: "A markup language for content people write and apps render. Every BBCode post is already valid bbxlang. Add data, logic, components and actions, and get safe HTML anywhere.",
    start: "Get started",
    playground: "Open the playground",
    copy: "Copy",
    copied: "Copied",
    file: "post.bbx",
    result: "Result",
  },
  philosophy: {
    kicker: "Philosophy",
    meta: "Manifesto // why",
    title: "Markup for people. Rules for machines.",
    lead: "BBCode won the forums because anyone could write it. It lost the modern web because it could not do much else. bbxlang keeps what made it great, the brackets that every moderator, gamer and blogger already knows, and adds only what real apps need, without giving authors a way to break the page.",
    more: "Read the full philosophy",
    items: [
      { icon: "feather", title: "Familiar first", text: "If you know [b] and [url=…], you know bbxlang. There is one new idea, {{values}}, and it looks like everything else." },
      { icon: "shield", title: "Safe by construction", text: "There is no raw HTML. Every value is escaped and every URL, color and size goes through an allow-list. Untrusted input stays harmless." },
      { icon: "layers", title: "Logic-less on purpose", text: "Conditions and loops, but no arithmetic and no function calls. Your data does the work, so templates stay short and easy to review." },
      { icon: "plug", title: "Explicit actions", text: "Interactivity is declared, not scripted. A button names an action, and your code decides what it does." },
      { icon: "sparkle", title: "Errors that teach", text: "Every problem has a line, a column and a hint, like “did you mean [card]?”. Most lint rules fix themselves." },
      { icon: "box", title: "One core, everywhere", text: "One Rust crate parses, checks, lints, formats and renders. The same engine runs in Node, the browser and the CLI." },
    ],
  },
  language: {
    kicker: "Language",
    meta: "Syntax // tour",
    title: "One new idea. Everything else is BBCode.",
    lead: "Start with the posts you already have. Add values, then logic, then components, only where you need them.",
    docs: "Language guide",
    steps: [
      { title: "Classic BBCode", text: "Bold, links, quotes, lists, code. Valid from day one." },
      { title: "Values", text: "{{paths}} insert your data, always escaped." },
      { title: "Logic", text: "[if] and [each] with a tiny, readable expression syntax." },
      { title: "Components", text: "Cards, alerts, tabs, forms and actions with semantic HTML." },
    ],
  },
  tooling: {
    kicker: "Toolchain",
    meta: "Developer experience // dx",
    title: "A complete toolchain in one crate.",
    lead: "Parser, checker, linter with autofix, formatter and renderer. The same diagnostics in your editor, your CI and your app.",
    docs: "Tooling guide",
    tools: [
      { cmd: "check", text: "Errors and warnings with line, column and hints." },
      { cmd: "lint --fix", text: "Accessibility and style rules, with autofix." },
      { cmd: "fmt", text: "Consistent, idempotent formatting for every file." },
      { cmd: "render", text: "Safe HTML from a template and JSON data." },
    ],
    stats: [
      { value: "50 MB/s", label: "parsing speed" },
      { value: "30 µs", label: "to render 100 products" },
      { value: "< 3 KB", label: "browser runtime (gzip)" },
      { value: "0", label: "panics on random input" },
    ],
  },
  install: {
    kicker: "Install",
    meta: "Get started // install",
    title: "Ready in one command.",
    lead: "Use it from JavaScript or TypeScript through WebAssembly, from Rust as a crate, or from the command line.",
  },
  closing: { title: "Write your first .bbx", lead: "No install needed. The playground runs the real engine in your browser.", playground: "Open the playground", docs: "Read the docs" },
  footer: { tagline: "BBCode on steroids. A safe markup language for user content.", product: "Product", community: "Community", license: "MIT License" },
  docs: {
    title: "Documentation",
    onThisPage: "On this page",
    prev: "Previous",
    next: "Next",
    edit: "Edit this page",
    result: "Result",
    copy: "Copy code",
    tryIt: "Try it in the playground",
  },
  playground: {
    title: "Playground",
    meta: "Write bbxlang and see it render live, with diagnostics, formatting, autofix and shareable links.",
    format: "Format",
    formatTitle: "Format (Ctrl/⌘ S)",
    fixAll: "Fix all",
    fixAllTitle: "Apply every automatic fix",
    reset: "Reset",
    resetTitle: "Restore the example",
    share: "Share",
    preview: "Preview",
    html: "HTML",
    problems: "Problems",
    template: "Template",
    data: "Data",
    copyHtml: "Copy HTML",
    loading: "Loading the bbxlang engine…",
    noProblems: "No problems",
    noProblemsHint: "Errors, warnings and lint advice show up here.",
    invalidJson: "Invalid JSON in data",
    fix: "Fix",
    renderedIn: "Rendered in",
    line: "Ln",
    col: "Col",
    toast: {
      dataFormatted: "Data formatted",
      fixJson: "Fix the JSON first",
      already: "Already formatted",
      formatted: "Formatted",
      fixSyntax: "Fix syntax errors before formatting",
      nothing: "Nothing to fix",
      fixed: "Fixes applied",
      linkCopied: "Link copied",
      linkReady: "Link ready in the address bar",
      htmlCopied: "HTML copied",
      reset: "Example restored",
    },
  },
  notFound: { title: "Page not found", text: "This page does not exist, or it moved.", home: "Back home" },
};

export type Dict = typeof en;

const es: Dict = {
  meta: {
    title: "bbxlang — BBCode con esteroides",
    description:
      "bbxlang es un lenguaje de marcado para contenido de usuarios: todo post BBCode es válido, y suma valores, lógica, componentes y acciones, con HTML seguro desde un núcleo en Rust.",
  },
  nav: { docs: "Docs", playground: "Playground", github: "GitHub", theme: "Cambiar tema", lang: "Idioma", menu: "Menú", home: "Inicio de bbxlang" },
  hero: {
    chip: "Código abierto · MIT",
    title: "BBCode con esteroides.",
    lead: "Un lenguaje de marcado para el contenido que escriben las personas y renderizan las apps. Todo post BBCode ya es bbxlang válido. Suma datos, lógica, componentes y acciones, y obtén HTML seguro en cualquier lugar.",
    start: "Empezar",
    playground: "Abrir el playground",
    copy: "Copiar",
    copied: "Copiado",
    file: "post.bbx",
    result: "Resultado",
  },
  philosophy: {
    kicker: "Filosofía",
    meta: "Manifiesto // por qué",
    title: "Marcado para personas. Reglas para máquinas.",
    lead: "BBCode conquistó los foros porque cualquiera podía escribirlo, y se quedó atrás en la web moderna porque no podía hacer mucho más. bbxlang conserva lo que lo hizo grande, los corchetes que ya conoce cualquier moderador, gamer o blogger, y añade solo lo que las apps reales necesitan, sin darle a nadie la forma de romper la página.",
    more: "Leer la filosofía completa",
    items: [
      { icon: "feather", title: "Primero, lo familiar", text: "Si conoces [b] y [url=…], ya conoces bbxlang. Hay una sola idea nueva, {{valores}}, y se ve como todo lo demás." },
      { icon: "shield", title: "Seguro por diseño", text: "No existe el HTML crudo. Cada valor se escapa y cada URL, color o tamaño pasa por una lista permitida. La entrada no confiable sigue siendo inofensiva." },
      { icon: "layers", title: "Sin lógica, a propósito", text: "Condiciones y bucles, pero sin aritmética ni llamadas a funciones. Tus datos hacen el trabajo y las plantillas quedan cortas y fáciles de revisar." },
      { icon: "plug", title: "Acciones explícitas", text: "La interactividad se declara, no se programa. Un botón nombra una acción y tu código decide qué hace." },
      { icon: "sparkle", title: "Errores que enseñan", text: "Cada problema trae línea, columna y una pista, como “¿quisiste decir [card]?”. Casi todas las reglas se corrigen solas." },
      { icon: "box", title: "Un núcleo, en todas partes", text: "Un solo crate de Rust analiza, valida, revisa, formatea y renderiza. El mismo motor corre en Node, en el navegador y en la CLI." },
    ],
  },
  language: {
    kicker: "Lenguaje",
    meta: "Sintaxis // recorrido",
    title: "Una idea nueva. Todo lo demás es BBCode.",
    lead: "Empieza con los posts que ya tienes. Añade valores, luego lógica y luego componentes, solo donde los necesites.",
    docs: "Guía del lenguaje",
    steps: [
      { title: "BBCode clásico", text: "Negritas, enlaces, citas, listas, código. Válido desde el primer día." },
      { title: "Valores", text: "Las {{rutas}} insertan tus datos, siempre escapados." },
      { title: "Lógica", text: "[if] y [each] con una sintaxis de expresiones pequeña y legible." },
      { title: "Componentes", text: "Tarjetas, alertas, pestañas, formularios y acciones con HTML semántico." },
    ],
  },
  tooling: {
    kicker: "Herramientas",
    meta: "Experiencia de desarrollo // dx",
    title: "Toda la cadena de herramientas en un crate.",
    lead: "Parser, validador, linter con autocorrección, formateador y renderizador. Los mismos diagnósticos en tu editor, en tu CI y en tu app.",
    docs: "Guía de herramientas",
    tools: [
      { cmd: "check", text: "Errores y avisos con línea, columna y pistas." },
      { cmd: "lint --fix", text: "Reglas de accesibilidad y estilo, con autocorrección." },
      { cmd: "fmt", text: "Formato consistente e idempotente en todos los archivos." },
      { cmd: "render", text: "HTML seguro a partir de una plantilla y datos JSON." },
    ],
    stats: [
      { value: "50 MB/s", label: "velocidad de análisis" },
      { value: "30 µs", label: "para renderizar 100 productos" },
      { value: "< 3 KB", label: "runtime del navegador (gzip)" },
      { value: "0", label: "panics con entradas aleatorias" },
    ],
  },
  install: {
    kicker: "Instalación",
    meta: "Empezar // instalar",
    title: "Listo con un comando.",
    lead: "Úsalo desde JavaScript o TypeScript con WebAssembly, desde Rust como crate o desde la línea de comandos.",
  },
  closing: { title: "Escribe tu primer .bbx", lead: "Sin instalar nada. El playground ejecuta el motor real en tu navegador.", playground: "Abrir el playground", docs: "Leer la documentación" },
  footer: { tagline: "BBCode con esteroides. Un lenguaje de marcado seguro para contenido de usuarios.", product: "Producto", community: "Comunidad", license: "Licencia MIT" },
  docs: {
    title: "Documentación",
    onThisPage: "En esta página",
    prev: "Anterior",
    next: "Siguiente",
    edit: "Editar esta página",
    result: "Resultado",
    copy: "Copiar código",
    tryIt: "Probar en el playground",
  },
  playground: {
    title: "Playground",
    meta: "Escribe bbxlang y míralo renderizar en vivo, con diagnósticos, formato, autocorrección y enlaces para compartir.",
    format: "Formatear",
    formatTitle: "Formatear (Ctrl/⌘ S)",
    fixAll: "Corregir todo",
    fixAllTitle: "Aplicar todas las correcciones automáticas",
    reset: "Restablecer",
    resetTitle: "Volver al ejemplo",
    share: "Compartir",
    preview: "Vista previa",
    html: "HTML",
    problems: "Problemas",
    template: "Plantilla",
    data: "Datos",
    copyHtml: "Copiar HTML",
    loading: "Cargando el motor de bbxlang…",
    noProblems: "Sin problemas",
    noProblemsHint: "Aquí aparecen errores, avisos y sugerencias del linter.",
    invalidJson: "JSON no válido en los datos",
    fix: "Corregir",
    renderedIn: "Renderizado en",
    line: "Lín",
    col: "Col",
    toast: {
      dataFormatted: "Datos formateados",
      fixJson: "Corrige primero el JSON",
      already: "Ya está formateado",
      formatted: "Formateado",
      fixSyntax: "Corrige los errores de sintaxis antes de formatear",
      nothing: "Nada que corregir",
      fixed: "Correcciones aplicadas",
      linkCopied: "Enlace copiado",
      linkReady: "Enlace listo en la barra de direcciones",
      htmlCopied: "HTML copiado",
      reset: "Ejemplo restablecido",
    },
  },
  notFound: { title: "Página no encontrada", text: "Esta página no existe o cambió de lugar.", home: "Volver al inicio" },
};

export const ui: Record<Lang, Dict> = { en, es };
export const t = (lang: Lang): Dict => ui[lang];
