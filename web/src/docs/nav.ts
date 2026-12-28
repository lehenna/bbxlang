import type { Lang } from "../i18n/ui";

type L = Record<Lang, string>;
export interface DocPage {
  /** URL segment after /docs/ ("" is the introduction). Also the file name in src/docs/<lang>/ ("index" for ""). */
  slug: string;
  title: L;
  description: L;
}
export interface DocGroup {
  title: L;
  pages: DocPage[];
}

export const groups: DocGroup[] = [
  {
    title: { en: "Getting started", es: "Primeros pasos" },
    pages: [
      {
        slug: "",
        title: { en: "Introduction", es: "Introducción" },
        description: {
          en: "What bbxlang is, what it is for, and how its pieces fit together.",
          es: "Qué es bbxlang, para qué sirve y cómo encajan sus piezas.",
        },
      },
      {
        slug: "philosophy",
        title: { en: "Philosophy", es: "Filosofía" },
        description: {
          en: "The ideas behind bbxlang, and the trade-offs it makes on purpose.",
          es: "Las ideas detrás de bbxlang y las decisiones que toma a propósito.",
        },
      },
      {
        slug: "installation",
        title: { en: "Installation", es: "Instalación" },
        description: {
          en: "Install bbxlang for JavaScript, TypeScript, Rust or the command line, and render your first template.",
          es: "Instala bbxlang para JavaScript, TypeScript, Rust o la línea de comandos, y renderiza tu primera plantilla.",
        },
      },
      {
        slug: "react",
        title: { en: "React", es: "React" },
        description: {
          en: "Show documents in React, Next.js and Vite, with your own components, actions and links.",
          es: "Muestra documentos en React, Next.js y Vite, con tus propios componentes, acciones y enlaces.",
        },
      },
      {
        slug: "astro",
        title: { en: "Astro", es: "Astro" },
        description: {
          en: "Import documents in Astro as components, without JavaScript unless they need it.",
          es: "Importa documentos en Astro como componentes, sin JavaScript salvo que lo necesiten.",
        },
      },
    ],
  },
  {
    title: { en: "Language", es: "Lenguaje" },
    pages: [
      {
        slug: "syntax",
        title: { en: "Syntax", es: "Sintaxis" },
        description: {
          en: "Tags, attributes, comments and escapes: classic BBCode with a few careful additions.",
          es: "Etiquetas, atributos, comentarios y escapes: BBCode clásico con algunas adiciones cuidadosas.",
        },
      },
      {
        slug: "values",
        title: { en: "Values and expressions", es: "Valores y expresiones" },
        description: {
          en: "Insert data with {{paths}}, and compare it with a small, safe expression language.",
          es: "Inserta datos con {{rutas}} y compáralos con un lenguaje de expresiones pequeño y seguro.",
        },
      },
      {
        slug: "logic",
        title: { en: "Conditions and loops", es: "Condiciones y bucles" },
        description: {
          en: "Show content conditionally with [if], and repeat it for every item of a list with [each].",
          es: "Muestra contenido según condiciones con [if] y repítelo por cada elemento de una lista con [each].",
        },
      },
      {
        slug: "components",
        title: { en: "Components", es: "Componentes" },
        description: {
          en: "Every built-in tag: text, layout, blocks, tables, media and forms, with live examples.",
          es: "Todas las etiquetas incluidas: texto, maquetación, bloques, tablas, multimedia y formularios, con ejemplos en vivo.",
        },
      },
      {
        slug: "actions",
        title: { en: "Actions and forms", es: "Acciones y formularios" },
        description: {
          en: "Connect buttons, forms and fields to your code with plain, explicit action names.",
          es: "Conecta botones, formularios y campos con tu código mediante nombres de acción simples y explícitos.",
        },
      },
      {
        slug: "user-components",
        title: { en: "Your own components", es: "Componentes propios" },
        description: {
          en: "Reusable pieces with typed props and a slot, defined in plain bbxlang: [component], [prop] and [slot].",
          es: "Piezas reutilizables con props tipadas y un slot, definidas en bbxlang: [component], [prop] y [slot].",
        },
      },
      {
        slug: "styles",
        title: { en: "Styles", es: "Estilos" },
        description: {
          en: "Your own look, written like CSS and the same on every platform: [style] and style=.",
          es: "Tu propio aspecto, escrito como CSS e igual en todas las plataformas: [style] y style=.",
        },
      },
      {
        slug: "theme",
        title: { en: "Theme and classes", es: "Tema y clases" },
        description: {
          en: "The default theme, light and dark, design tokens, and mapping every class to your own design system.",
          es: "El tema por defecto, claro y oscuro, los tokens de diseño y cómo asociar cada clase a tu propio sistema de diseño.",
        },
      },
    ],
  },
  {
    title: { en: "Component catalog", es: "Catálogo de componentes" },
    pages: [
      {
        slug: "pages",
        title: { en: "Parts of a page", es: "Partes de una página" },
        description: {
          en: "The title of a page, covers, section titles, empty states and calls to action: [page-header], [hero], [section-header] and [empty-state].",
          es: "El título de una página, portadas, títulos de sección, estados vacíos y llamadas a la acción: [page-header], [hero], [section-header] y [empty-state].",
        },
      },
      {
        slug: "content",
        title: { en: "Lists and facts", es: "Listas y datos" },
        description: {
          en: "Figures, facts, people, timelines, messages and progress: [stats], [facts], [items], [timeline], [message] and [badge].",
          es: "Cifras, datos, personas, cronologías, mensajes y progreso: [stats], [facts], [items], [timeline], [message] y [badge].",
        },
      },
      {
        slug: "icons",
        title: { en: "Icons", es: "Iconos" },
        description: {
          en: "158 icons drawn as SVG, alone or inside of other components, and how to use those of your app: [icon].",
          es: "158 iconos dibujados como SVG, solos o dentro de otros componentes, y cómo usar los de tu app: [icon].",
        },
      },
      {
        slug: "media",
        title: { en: "Media", es: "Multimedia" },
        description: {
          en: "Files, songs, galleries, carousels, logos and streams: [file], [track], [gallery], [carousel], [logos] and [twitch].",
          es: "Archivos, canciones, galerías, carruseles, logos y directos: [file], [track], [gallery], [carousel], [logos] y [twitch].",
        },
      },
      {
        slug: "navigation",
        title: { en: "Navigation", es: "Navegación" },
        description: {
          en: "Menus, breadcrumbs, page links that work without JavaScript, and steps of a process: [menu], [breadcrumbs], [pagination] and [steps].",
          es: "Menús, migas de pan, enlaces de página que funcionan sin JavaScript y pasos de un proceso: [menu], [breadcrumbs], [pagination] y [steps].",
        },
      },
      {
        slug: "identity",
        title: { en: "People and teams", es: "Personas y equipos" },
        description: {
          en: "Pictures, initials, names and flags: [avatar], [avatar-group], [user] and [flag].",
          es: "Imágenes, iniciales, nombres y banderas: [avatar], [avatar-group], [user] y [flag].",
        },
      },
      {
        slug: "competition",
        title: { en: "Matches and results", es: "Partidos y resultados" },
        description: {
          en: "Show who plays whom and how it ended: [matchup], [scoreboard] and [score].",
          es: "Muestra quién juega contra quién y cómo terminó: [matchup], [scoreboard] y [score].",
        },
      },
      {
        slug: "bracket",
        title: { en: "Brackets", es: "Cuadros de eliminación" },
        description: {
          en: "Elimination brackets drawn from your data with [bracket], [round] and [matchup], without JavaScript.",
          es: "Cuadros de eliminación dibujados con tus datos con [bracket], [round] y [matchup], sin JavaScript.",
        },
      },
      {
        slug: "standings",
        title: { en: "Standings", es: "Clasificaciones" },
        description: {
          en: "Ranking tables from a list: ranks, pictures, links, qualifying rows and your own row, with [standings].",
          es: "Tablas de clasificación a partir de una lista: posiciones, imágenes, enlaces, filas que clasifican y tu propia fila, con [standings].",
        },
      },
      {
        slug: "data",
        title: { en: "Data and dates", es: "Datos y fechas" },
        description: {
          en: "Dates in the reader's language with [time], and where to go for tables and charts.",
          es: "Fechas en el idioma del lector con [time], y dónde encontrar tablas y gráficos.",
        },
      },
      {
        slug: "datagrid",
        title: { en: "Data grids", es: "Tablas de datos" },
        description: {
          en: "Turn any list of objects into a table with [datagrid]: pick columns, read nested keys, align numbers.",
          es: "Convierte cualquier lista de objetos en una tabla con [datagrid]: elige columnas, lee claves anidadas, alinea números.",
        },
      },
      {
        slug: "chart",
        title: { en: "Charts", es: "Gráficos" },
        description: {
          en: "Bar, line, area and pie charts drawn as SVG on the server, with no JavaScript: [chart].",
          es: "Gráficos de barras, líneas, áreas y circulares dibujados como SVG en el servidor, sin JavaScript: [chart].",
        },
      },
      {
        slug: "interactive",
        title: { en: "Interactive pieces", es: "Piezas interactivas" },
        description: {
          en: "A copy-to-clipboard button with [copy], and what the small runtime adds to the HTML.",
          es: "Un botón para copiar al portapapeles con [copy], y lo que el pequeño runtime añade al HTML.",
        },
      },
      {
        slug: "modal",
        title: { en: "Modals", es: "Ventanas modales" },
        description: {
          en: "Dialogs opened by a button, built on <dialog>: they open and close without JavaScript in current browsers, with [modal].",
          es: "Diálogos que abre un botón, sobre <dialog>: se abren y cierran sin JavaScript en los navegadores actuales, con [modal].",
        },
      },
    ],
  },
  {
    title: { en: "Tooling and reference", es: "Herramientas y referencia" },
    pages: [
      {
        slug: "tooling",
        title: { en: "Check, lint and format", es: "Validar, revisar y formatear" },
        description: {
          en: "Diagnostics, lint rules with autofix, the formatter, the CLI and editor support.",
          es: "Diagnósticos, reglas del linter con autocorrección, el formateador, la CLI y el soporte para editores.",
        },
      },
      {
        slug: "api",
        title: { en: "JavaScript and Rust API", es: "API de JavaScript y Rust" },
        description: {
          en: "Every function of the npm package and the crate, the entry points and their sizes.",
          es: "Todas las funciones del paquete de npm y del crate, los puntos de entrada y sus tamaños.",
        },
      },
      {
        slug: "renderers",
        title: { en: "Write a renderer", es: "Escribe un renderer" },
        description: {
          en: "Draw documents on any platform from the view tree: native views, PDF, a terminal or another framework.",
          es: "Dibuja documentos en cualquier plataforma desde el árbol de vista: vistas nativas, PDF, una terminal u otro framework.",
        },
      },
      {
        slug: "security",
        title: { en: "Security", es: "Seguridad" },
        description: {
          en: "What the renderer guarantees, its limits, and what stays your responsibility.",
          es: "Lo que garantiza el renderizador, sus límites y lo que sigue siendo tu responsabilidad.",
        },
      },
    ],
  },
];

export const pages: DocPage[] = groups.flatMap((g) => g.pages);
