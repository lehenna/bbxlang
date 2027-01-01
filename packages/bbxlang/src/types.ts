/** Types shared by the API. They mirror the JSON produced by the Rust crate. */

export type Severity = "error" | "warning" | "info" | "hint";

export interface Span {
  start: number;
  end: number;
}

/** 1-based line and column (UTF-16 code units, as JS editors expect). */
export interface Position {
  line: number;
  column: number;
  offset: number;
}

export interface Edit {
  span: Span;
  text: string;
}

export interface Diagnostic {
  /** `BBX1xx` syntax, `BBX2xx` checks, `BBX3xx` user components, or a lint rule name such as `img-alt`. */
  code: string;
  severity: Severity;
  message: string;
  /** How to fix it, e.g. "did you mean `title`?". */
  hint?: string;
  span: Span;
  range: { start: Position; end: Position };
  /** Automatic fix, applied by `fix()` and `bbxlang lint --fix`. */
  fix?: { message: string; edits: Edit[] };
  /** The component library it is in (a key of `components`); absent when it is in the document. */
  file?: string;
}

export interface Options {
  /** Actions the host provides. When given, unknown `action=` names are errors. */
  actions?: string[];
  /** Sample data. When given, `{{paths}}` missing from it are reported. */
  data?: unknown;
  /**
   * Component libraries: a name (such as a file name) → a source with
   * `[component]` definitions the document can use. Their diagnostics have
   * that name as `file`.
   */
  components?: Record<string, string>;
  /** Language of the built-in texts (`"es"`, `"es-MX"`). English by default. */
  lang?: string;
  /**
   * Your own built-in texts, by `component.attribute`: `{ "copy.label": "Copy it" }`.
   * They win over those of `lang`.
   */
  messages?: Partial<Record<MessageKey, string>>;
}

/** A text that components show when the document does not give its own. */
export type MessageKey =
  | "bracket.loser-label"
  | "bracket.round-label"
  | "bracket.winner-label"
  | "breadcrumbs.label"
  | "copy.done"
  | "copy.label"
  | "filters.submit"
  | "modal.close"
  | "page-header.back-label"
  | "pagination.label"
  | "pagination.next-label"
  | "pagination.prev-label"
  | "quote.wrote"
  | "spoiler.title"
  | "standings.name-label"
  | "standings.rank-label"
  | "youtube.title";

/** Options of `renderText`, `renderTree` and `deps`. */
export type RenderOptions = Pick<Options, "components" | "lang" | "messages">;

/** A form field an action receives. */
export interface FieldDep {
  name: string;
  /** The field's `type`: `text`, `number`, `checkbox`, … */
  type: string;
  required: boolean;
}

/** An action a document calls. */
export interface ActionDep {
  /** `cart.add`. */
  name: string;
  /**
   * What calls it: `button` (with its `value`), `form` (with its fields' values),
   * `field` (with the new value) or `pagination` (with the page number).
   */
  type: "button" | "form" | "field" | "pagination";
  /** The fields whose values it receives: a form's, or the field itself. */
  fields: FieldDep[];
}

/** What a document needs from the host (`deps`, `Template.deps()`). */
export interface Deps {
  /** Every data path it reads, normalized and sorted: `teams`, `teams[].name`. Indexes are `[]`. */
  values: string[];
  /** The top-level keys of those paths, sorted: `teams`. */
  roots: string[];
  /** Every action it calls, by name and kind. */
  actions: ActionDep[];
}

/** A user component (`[component]`), as `Template.components()` lists it. */
export interface UserComponent {
  name: string;
  doc?: string;
  props: {
    name: string;
    type: AttrType;
    required: boolean;
    default?: unknown;
    doc?: string;
  }[];
  /** The library it comes from (a key of `components`); absent when it is in the document. */
  file?: string;
  /** Its content has blocks. */
  block: boolean;
  /** The platform draws it: the view tree has it as a `host` node. */
  host?: true;
}

export type Level = "off" | "info" | "warn" | "error";

export interface LintOptions extends Options {
  /** Rule levels, e.g. `{ "img-alt": "error", "each-empty": "warn" }`. */
  rules?: Record<string, Level>;
}

// ── AST ────────────────────────────────────────────────────────────────

export type Segment = string | number;

export type Expr =
  | { kind: "path"; segments: Segment[]; span: Span }
  | { kind: "literal"; value: unknown; span: Span }
  | { kind: "not"; expr: Expr; span: Span }
  | { kind: "binary"; op: "||" | "&&" | "==" | "!=" | "<" | "<=" | ">" | ">="; left: Expr; right: Expr; span: Span };

export type Part = { kind: "text"; value: string } | { kind: "expr"; expr: Expr };

export type AttrValue =
  | { kind: "flag" }
  | { kind: "text"; value: string; quoted: boolean }
  | { kind: "template"; parts: Part[] }
  | { kind: "expr"; expr: Expr };

export interface Attr {
  name: string;
  value: AttrValue;
  span: Span;
  valueSpan: Span;
}

export interface ElementNode {
  type: "element";
  name: string;
  nameSpan: Span;
  default?: Attr;
  attrs: Attr[];
  children: Node[];
  selfClosing: boolean;
  /** Written without its optional closing tag (`[slot]`, a user component): no content. */
  open?: boolean;
  closed: boolean;
  openSpan: Span;
  span: Span;
}

export interface IfNode {
  type: "if";
  branches: { cond: Expr; children: Node[]; span: Span }[];
  else?: Node[];
  span: Span;
}

export interface EachNode {
  type: "each";
  list: Expr;
  as: string;
  index: string;
  /** `key=`: the field that identifies each item. */
  key?: { field: string; span: Span };
  children: Node[];
  empty?: Node[];
  span: Span;
}

export type Node =
  | { type: "text"; value: string; span: Span }
  | { type: "value"; expr: Expr; span: Span }
  | { type: "comment"; value: string; span: Span }
  | ElementNode
  | IfNode
  | EachNode;

export interface Document {
  children: Node[];
  span: Span;
}

// ── Catalog ────────────────────────────────────────────────────────────

export type AttrType =
  | { kind: "text" | "url" | "color" | "length" | "space" | "size" | "int" | "number" | "bool" | "action" | "ident" | "style" | "any" | "options" }
  | { kind: "enum"; values: string[] };

export interface ComponentInfo {
  name: string;
  doc: string;
  group: string;
  void: "never" | "always" | "optional" | { withAttr: string };
  raw: boolean;
  defaultAttr: string | null;
  contentAttr: string | null;
  /** `default`: the value used when the attribute is absent (also in the view tree). */
  attrs: { name: string; type: AttrType; required: boolean; default?: string; doc: string }[];
  parents: string[];
  block: boolean;
}

export interface LintRule {
  name: string;
  level: Level;
  doc: string;
  fixable: boolean;
}

/** What a piece of source is. */
export type TokenKind =
  | "punctuation"
  | "tag"
  | "keyword"
  | "attribute"
  | "string"
  | "delimiter"
  | "variable"
  | "number"
  | "constant"
  | "operator"
  | "comment"
  | "escape";

/** A classified piece of source; `start`/`end` are string indexes. Text between tokens is plain text. */
export interface Token {
  kind: TokenKind;
  start: number;
  end: number;
}

/** Version of the view tree format (`Tree.version`). */
export type TreeVersion = 2;

/**
 * The view tree: a document evaluated against data, before any output format.
 * `[if]`/`[each]` are resolved, `{{values}}` are text, aliases point to their
 * component and every prop is validated by its type (unsafe values are gone)
 * with defaults applied.
 */
export interface Tree {
  version: TreeVersion;
  /**
   * The styles that its elements use, by key. An element has theirs in its
   * `style` prop, separated by spaces: the last one wins.
   */
  styles?: Record<string, StyleRule[]>;
  children: TreeNode[];
}

/** What a style sets, always or only sometimes. They apply in order; those with a `state`, over the rest. */
export interface StyleRule {
  state?: "hover" | "focus" | "active" | "disabled" | "checked";
  /** Only in windows at least this wide, in pixels. */
  minWidth?: number;
  /** Only in windows at most this wide, in pixels. */
  maxWidth?: number;
  /** Properties of CSS, without shorthands. */
  set: Record<string, StyleValue>;
}

/** `{ px: 16 }`. */
export type StyleLength = { px: number } | { rem: number } | { em: number } | { "%": number } | { vw: number } | { vh: number };

/** `alpha` goes from 0 to 1; absent, it is 1. */
export type StyleColor = ({ theme: string } | { rgb: [number, number, number] } | { current: true }) & { alpha?: number };

export type StyleTrack = StyleLength | { fr: number } | { minmax: [StyleTrack, StyleTrack] } | { repeat: number | "auto-fill" | "auto-fit"; tracks: StyleTrack[] } | "auto" | "min-content" | "max-content";

export type StyleValue =
  /** A word of CSS: `"flex"`. */
  | string
  | number
  | StyleLength
  /** From the theme. The radius `sm` is half of it, and `lg` one and a half. */
  | { space: string }
  | { text: string }
  | { radius: "none" | "sm" | "md" | "lg" | "full" }
  | { font: string }
  | StyleColor
  /** `grid-column-start`, …. */
  | { at: number }
  | { span: number }
  | { auto: true }
  /** `grid-template-columns`. Empty: `none`, like the next ones. */
  | StyleTrack[]
  | { x: StyleLength; y: StyleLength; blur: StyleLength; spread: StyleLength; color: StyleColor; inset?: true }[]
  | ({ translate: [StyleLength, StyleLength] } | { scale: [number, number] } | { rotate: number })[]
  /** Times in milliseconds. */
  | { property: string; duration: number; delay: number; easing: string }[];

/** A property of a `[style]`. */
export interface StyleProperty {
  name: string;
  /** What it sets, for a shorthand. */
  parts?: string[];
  /** Words it accepts. */
  values?: string[];
  /** How it is written. */
  hint: string;
}

/** More kinds may come: show the `children` of the nodes you do not know. */
export type TreeNode =
  /** Plain text, not escaped. */
  | { type: "text"; value: string }
  /** A newline written in the text. */
  | { type: "break" }
  | TreeElement
  | TreeHost;

export interface TreeElement {
  type: "element";
  /** Component name from the catalog (`components`). */
  name: string;
  /**
   * What identifies it among its siblings: the same place of the template, and
   * the same item of an `[each]`, has the same key with other data. Absent when
   * its siblings never change place.
   */
  key?: string;
  /** Valid props only, plus defaults. Absent: not set or invalid. */
  props?: Record<string, unknown>;
  children?: TreeNode[];
}

/** A use of a `[component … host]`: your platform draws it. */
export interface TreeHost {
  type: "host";
  /** Name of the component. */
  name: string;
  /** Like the key of an element. */
  key?: string;
  /**
   * Valid props only, plus defaults, by the types of its definition. Absent: not
   * given, invalid or `null`; a `required` one is always here.
   */
  props?: Record<string, unknown>;
  /** The content it was given. */
  children?: TreeNode[];
}
