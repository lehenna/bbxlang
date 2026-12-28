//! Official components: classic BBCode tags plus the bbxlang extensions.
//!
//! Static tables: no parsing or allocation at startup.

use serde::Serialize;

use crate::ast::{AttrValue, Element};

/// Attribute value type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "values", rename_all = "camelCase")]
pub enum Ty {
    /// Free text.
    Text,
    /// Safe URL (`https:`, `mailto:`, relative, …).
    Url,
    /// `#hex`, `rgb()`, `hsl()`, a CSS color name or a theme color (`primary`, …).
    Color,
    /// `16px`, `2rem`, `50%`, a bare number (pixels) or `auto`.
    Length,
    /// `none xs sm md lg xl` or a length.
    Space,
    /// `xs sm md lg xl 2xl`, classic `1`–`7`, a percentage (`150`) or a length.
    Size,
    /// Whole number.
    Int,
    /// Any number.
    Number,
    /// `true`/`false`, or just the name (`required`).
    Bool,
    Enum(&'static [&'static str]),
    /// Action name: `cart.add`. Never a `{{value}}`.
    Action,
    /// Identifier: letters, digits, `_` and `-`.
    Ident,
    /// Names of styles: `card live`.
    Style,
    /// Any JSON value (text, number, `{{object}}` …).
    Any,
    /// `"a, b, c"` or `{{list}}` of strings or `{ value, label }`.
    Options,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct AttrSpec {
    pub name: &'static str,
    #[serde(rename = "type")]
    pub ty: Ty,
    pub required: bool,
    /// Value used when the attribute is absent (also in the view tree).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<&'static str>,
    pub doc: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Void {
    /// Has content and a closing tag.
    Never,
    /// Never has content: `[hr]`, `[field …]`.
    Always,
    /// Void when this attribute is given (`[img src=…]`), else `[img]…[/img]`.
    WithAttr(&'static str),
    /// Has content only when a `[/tag]` follows (before the next `[tag`):
    /// `[slot]` or `[slot]…[/slot]`. Uses of user components work the same.
    Optional,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    pub name: &'static str,
    pub doc: &'static str,
    pub group: &'static str,
    pub void: Void,
    /// Content is not parsed (`[code]`, `[raw]`).
    pub raw: bool,
    /// Attribute set by `[tag=value]`.
    pub default_attr: Option<&'static str>,
    /// Attribute taken from the content when absent: `[img]url[/img]`.
    pub content_attr: Option<&'static str>,
    pub attrs: &'static [AttrSpec],
    /// Allowed parents (empty: anywhere).
    pub parents: &'static [&'static str],
    pub block: bool,
}

impl Component {
    pub fn attr(&self, name: &str) -> Option<&'static AttrSpec> {
        self.attrs.iter().chain(GLOBAL_ATTRS).find(|spec| spec.name == name)
    }

    pub fn attr_names(&self) -> impl Iterator<Item = &'static str> {
        self.attrs.iter().chain(GLOBAL_ATTRS).map(|spec| spec.name)
    }
}

/// Docs are only for tooling (editors, `components()`): the render-only build
/// leaves them out.
const fn doc_text(doc: &'static str) -> &'static str {
    if cfg!(feature = "check") { doc } else { "" }
}

const fn a(name: &'static str, ty: Ty, doc: &'static str) -> AttrSpec {
    AttrSpec {
        name,
        ty,
        required: false,
        default: None,
        doc: doc_text(doc),
    }
}

/// Optional attribute with a default value.
const fn def(name: &'static str, ty: Ty, default: &'static str, doc: &'static str) -> AttrSpec {
    AttrSpec {
        name,
        ty,
        required: false,
        default: Some(default),
        doc: doc_text(doc),
    }
}

const fn req(name: &'static str, ty: Ty, doc: &'static str) -> AttrSpec {
    AttrSpec {
        name,
        ty,
        required: true,
        default: None,
        doc: doc_text(doc),
    }
}

/// Attributes every component accepts.
pub static GLOBAL_ATTRS: &[AttrSpec] = &[
    a("id", Ty::Ident, "Element id."),
    a("class", Ty::Text, "Extra CSS classes."),
    a("color", Ty::Color, "Text color."),
    a("bg", Ty::Color, "Background color."),
    a(
        "style",
        Ty::Style,
        "Styles of a `[style]`, by name: `style=\"card live\"`. The last one wins.",
    ),
];

const STATUS: &[&str] = &["info", "success", "warning", "error"];
const BADGE: &[&str] = &["neutral", "primary", "info", "success", "warning", "error"];
const BADGE_VARIANTS: &[&str] = &["soft", "solid", "outline"];
const RATIOS: &[&str] = &["1/1", "4/3", "3/2", "16/9", "21/9", "3/4", "2/3", "9/16"];
const TEXT_ALIGN: &[&str] = &["left", "center", "right", "justify"];
const ITEMS: &[&str] = &["start", "center", "end", "stretch", "baseline"];
const JUSTIFY: &[&str] = &["start", "center", "end", "between", "around", "evenly"];
const LIST_TYPES: &[&str] = &["1", "a", "A", "i", "I", "disc", "circle", "square", "none"];
const FIELD_TYPES: &[&str] = &[
    "text",
    "email",
    "number",
    "password",
    "textarea",
    "select",
    "checkbox",
    "radio",
    "date",
    "time",
    "url",
    "tel",
    "search",
    "color",
    "range",
    "hidden",
    "switch",
    "checkboxes",
    "file",
];
const BUTTON_VARIANTS: &[&str] = &["primary", "secondary", "danger", "ghost", "link"];
const BUTTON_TYPES: &[&str] = &["button", "submit", "reset"];
const WEIGHTS: &[&str] = &["normal", "medium", "bold"];
const SIZES: &[&str] = &["xs", "sm", "md", "lg", "xl"];
const MENU_VARIANTS: &[&str] = &["tabs", "pills", "list"];
const ITEM_VARIANTS: &[&str] = &["lines", "cards"];
const MESSAGE_VARIANTS: &[&str] = &["bubble", "plain"];
const ENDS: &[&str] = &["start", "end"];
const TRENDS: &[&str] = &["up", "down"];
const MATCH_SIZES: &[&str] = &["md", "lg"];
const BRACKET_SIDES: &[&str] = &["upper", "lower", "final"];
const USER_SIZES: &[&str] = &["sm", "md", "lg"];
const MODAL_SIZES: &[&str] = &["sm", "md", "lg"];
const SHAPES: &[&str] = &["circle", "square"];
const SIDES: &[&str] = &["a", "b"];
const DIRECTIONS: &[&str] = &["horizontal", "vertical"];
const DIRECTIONS_MEDIA: &[&str] = &["vertical", "horizontal"];
const STEP_STATUS: &[&str] = &["todo", "current", "done", "error"];
const TIME_FORMATS: &[&str] = &["date", "time", "datetime", "relative"];
const CHART_TYPES: &[&str] = &["bar", "line", "area", "pie", "donut", "ranking"];

const ALIGN: AttrSpec = a("align", Ty::Enum(TEXT_ALIGN), "Text alignment.");

const ICON: AttrSpec = a(
    "icon",
    Ty::Ident,
    "Icon before it, by its name: `trophy`. See `[icon]`.",
);

const LABEL: AttrSpec = a("label", Ty::Text, "Accessible name, to tell it from others.");

const fn inline(name: &'static str, doc: &'static str) -> Component {
    Component {
        name,
        doc: doc_text(doc),
        group: "text",
        void: Void::Never,
        raw: false,
        default_attr: None,
        content_attr: None,
        attrs: &[],
        parents: &[],
        block: false,
    }
}

const fn block(name: &'static str, group: &'static str, doc: &'static str, attrs: &'static [AttrSpec]) -> Component {
    Component {
        name,
        doc: doc_text(doc),
        group,
        void: Void::Never,
        raw: false,
        default_attr: None,
        content_attr: None,
        attrs,
        parents: &[],
        block: true,
    }
}

/// A block that needs its closing tag only when it has content.
const fn open_block(
    name: &'static str,
    group: &'static str,
    doc: &'static str,
    attrs: &'static [AttrSpec],
) -> Component {
    let mut component = block(name, group, doc, attrs);
    component.void = Void::Optional;
    component
}

const fn heading(name: &'static str, doc: &'static str) -> Component {
    block(name, "text", doc, &[ALIGN])
}

pub static COMPONENTS: &[Component] = &[
    // ── Classic BBCode ────────────────────────────────────────────────
    inline("b", "Bold text."),
    inline("i", "Italic text."),
    inline("u", "Underlined text."),
    inline("s", "Strikethrough text."),
    inline("sub", "Subscript."),
    inline("sup", "Superscript."),
    inline("mark", "Highlighted text."),
    inline("kbd", "Keyboard key."),
    inline("small", "Small print."),
    Component {
        default_attr: Some("color"),
        attrs: &[],
        ..inline("color", "Colored text: `[color=red]…[/color]`.")
    },
    Component {
        default_attr: Some("size"),
        attrs: &[req(
            "size",
            Ty::Size,
            "`xs`–`2xl`, classic `1`–`7`, a percentage or a length.",
        )],
        ..inline("size", "Text size: `[size=lg]…[/size]`.")
    },
    Component {
        default_attr: Some("font"),
        attrs: &[req("font", Ty::Enum(&["sans", "serif", "mono"]), "Font family.")],
        ..inline("font", "Font family: `[font=mono]…[/font]`.")
    },
    Component {
        default_attr: Some("href"),
        content_attr: Some("href"),
        attrs: &[
            req("href", Ty::Url, "Link target."),
            a("newtab", Ty::Bool, "Open in a new tab."),
            a("title", Ty::Text, "Tooltip."),
        ],
        ..inline("url", "Link: `[url]https://…[/url]` or `[url=https://…]text[/url]`.")
    },
    Component {
        default_attr: Some("address"),
        content_attr: Some("address"),
        attrs: &[req("address", Ty::Text, "Email address.")],
        ..inline("email", "Email link: `[email]ada@example.com[/email]`.")
    },
    Component {
        void: Void::WithAttr("src"),
        default_attr: Some("src"),
        content_attr: Some("src"),
        attrs: &[
            req("src", Ty::Url, "Image URL."),
            a("alt", Ty::Text, "Alternative text."),
            a("width", Ty::Length, "Width."),
            a("height", Ty::Length, "Height."),
            a("title", Ty::Text, "Tooltip."),
        ],
        ..inline("img", "Image: `[img]url[/img]` or `[img src=url alt=\"…\"]`.")
    },
    Component {
        default_attr: Some("author"),
        attrs: &[a("author", Ty::Text, "Who said it.")],
        ..block("quote", "text", "Quotation: `[quote=Ada]…[/quote]`.", &[])
    },
    Component {
        raw: true,
        default_attr: Some("lang"),
        attrs: &[a("lang", Ty::Ident, "Language, for syntax highlighting.")],
        ..block("code", "text", "Code block; its content is shown as is.", &[])
    },
    Component {
        raw: true,
        ..inline("icode", "Inline code; its content is shown as is.")
    },
    Component {
        raw: true,
        ..inline("raw", "Text shown exactly as written, without parsing tags.")
    },
    Component {
        raw: true,
        ..inline("noparse", "Same as `[raw]` (classic name).")
    },
    Component {
        default_attr: Some("type"),
        attrs: &[a(
            "type",
            Ty::Enum(LIST_TYPES),
            "`1` numbered, `a`/`i` lettered or roman, bullets by default.",
        )],
        ..block(
            "list",
            "text",
            "List of `[*]` items: `[list][*] one [*] two[/list]`.",
            &[],
        )
    },
    Component {
        parents: &["list"],
        ..block("*", "text", "List item. Closes itself at the next `[*]`.", &[])
    },
    block("center", "text", "Centered block.", &[]),
    block("left", "text", "Left-aligned block.", &[]),
    block("right", "text", "Right-aligned block.", &[]),
    Component {
        default_attr: Some("title"),
        attrs: &[a("title", Ty::Text, "Label shown instead of “Spoiler”.")],
        ..block("spoiler", "text", "Hidden content revealed on click.", &[])
    },
    Component {
        void: Void::Always,
        ..block("hr", "text", "Horizontal rule.", &[])
    },
    Component {
        void: Void::Always,
        ..inline("br", "Line break.")
    },
    // ── Text ──────────────────────────────────────────────────────────
    heading("h1", "Heading level 1."),
    heading("h2", "Heading level 2."),
    heading("h3", "Heading level 3."),
    heading("h4", "Heading level 4."),
    heading("h5", "Heading level 5."),
    heading("h6", "Heading level 6."),
    block("p", "text", "Paragraph.", &[ALIGN]),
    Component {
        attrs: &[
            a("size", Ty::Size, "Text size."),
            a("weight", Ty::Enum(WEIGHTS), "Font weight."),
            a("muted", Ty::Bool, "Secondary text color."),
        ],
        ..inline("text", "Styled inline text: `[text size=sm muted]…[/text]`.")
    },
    // ── Layout ────────────────────────────────────────────────────────
    block(
        "row",
        "layout",
        "Horizontal layout.",
        &[
            a("gap", Ty::Space, "Space between items."),
            a("align", Ty::Enum(ITEMS), "Vertical alignment of items."),
            a("justify", Ty::Enum(JUSTIFY), "Horizontal distribution of items."),
            a("wrap", Ty::Bool, "Wrap items onto new lines."),
        ],
    ),
    block(
        "column",
        "layout",
        "Vertical layout.",
        &[
            a("gap", Ty::Space, "Space between items."),
            a("align", Ty::Enum(ITEMS), "Horizontal alignment of items."),
            a("justify", Ty::Enum(JUSTIFY), "Vertical distribution of items."),
        ],
    ),
    block(
        "grid",
        "layout",
        "Grid of equal columns that stacks on small screens: `[grid cols=3]`.",
        &[
            a("cols", Ty::Int, "Number of columns (1–12)."),
            a("gap", Ty::Space, "Space between cells."),
        ],
    ),
    block(
        "box",
        "layout",
        "Generic container.",
        &[
            a("pad", Ty::Space, "Inner spacing."),
            a("width", Ty::Length, "Maximum width."),
            a(
                "ratio",
                Ty::Enum(RATIOS),
                "Width to height, such as `16/9`: what it contains fills it.",
            ),
            ALIGN,
        ],
    ),
    block(
        "header",
        "layout",
        "Top of a page or of a section: its title, its logo, its menu.",
        &[],
    ),
    block(
        "nav",
        "layout",
        "Menu of links: `[nav label=Main][row]…[/row][/nav]`.",
        &[LABEL],
    ),
    block(
        "section",
        "layout",
        "Part of a page, usually with its own heading.",
        &[LABEL],
    ),
    block(
        "footer",
        "layout",
        "End of a page or of a section: links, rights, contact.",
        &[],
    ),
    Component {
        default_attr: Some("title"),
        ..open_block(
            "page-header",
            "layout",
            "Title of a page, with a lead, a picture and a link back. Its content is its actions: `[page-header title=Teams sub=\"32 teams\"][button href=/new]New team[/button][/page-header]`.",
            &[
                a("title", Ty::Text, "Title of the page (`h1`)."),
                a("sub", Ty::Text, "Lead, under the title."),
                a("image", Ty::Url, "Picture or logo, before the title."),
                ICON,
                a("back", Ty::Url, "Link to the page before, above the title."),
                def("back-label", Ty::Text, "Back", "Text of that link."),
            ],
        )
    },
    Component {
        default_attr: Some("title"),
        ..open_block(
            "hero",
            "layout",
            "Cover of a page, or a call to action in a small one: `[hero title=… sub=… image=…]`. Its content is its actions.",
            &[
                a("title", Ty::Text, "Title (`h1`; `h2` when small)."),
                a("sub", Ty::Text, "Text under the title."),
                a("image", Ty::Url, "Picture behind it, darkened."),
                a("logo", Ty::Url, "Logo over the title."),
                def("size", Ty::Enum(USER_SIZES), "md", "`sm`, `md` (default) or `lg`."),
            ],
        )
    },
    Component {
        default_attr: Some("title"),
        ..open_block(
            "section-header",
            "layout",
            "Title of a part of a page or of a card, with its actions beside it: `[section-header=Staff badge=4][button …][/section-header]`.",
            &[
                a("title", Ty::Text, "Title (`h2`)."),
                a("sub", Ty::Text, "Text under the title."),
                ICON,
                a(
                    "badge",
                    Ty::Text,
                    "Small label after the title: how many there are, a status, …",
                ),
                a("badge-type", Ty::Enum(BADGE), "Color of the badge."),
            ],
        )
    },
    Component {
        void: Void::Always,
        ..block("divider", "layout", "Separator line.", &[])
    },
    // ── Blocks ────────────────────────────────────────────────────────
    block(
        "card",
        "blocks",
        "Card with an optional title, image and footer.",
        &[
            a("title", Ty::Text, "Card title."),
            a("image", Ty::Url, "Cover image."),
            a("footer", Ty::Text, "Footer text."),
            a("sub", Ty::Text, "Text under the title."),
            ICON,
            a("badge", Ty::Text, "Small label beside the title."),
            a("badge-type", Ty::Enum(BADGE), "Color of the badge."),
        ],
    ),
    Component {
        default_attr: Some("type"),
        ..block(
            "alert",
            "blocks",
            "Message box: `[alert type=warning]…[/alert]`.",
            &[
                def(
                    "type",
                    Ty::Enum(STATUS),
                    "info",
                    "`info` (default), `success`, `warning` or `error`.",
                ),
                a("title", Ty::Text, "Title."),
                ICON,
            ],
        )
    },
    Component {
        default_attr: Some("type"),
        attrs: &[
            def("type", Ty::Enum(BADGE), "neutral", "Color of the badge."),
            a(
                "variant",
                Ty::Enum(BADGE_VARIANTS),
                "`soft` (default), `solid` or `outline`.",
            ),
            ICON,
            a("href", Ty::Url, "Makes it a link."),
            a("newtab", Ty::Bool, "Open `href` in a new tab."),
        ],
        ..inline(
            "badge",
            "Small label: `[badge type=success]New[/badge]`. Without text it shows nothing. `color=` tints all of it.",
        )
    },
    Component {
        default_attr: Some("title"),
        ..block(
            "details",
            "blocks",
            "Collapsible section.",
            &[
                req("title", Ty::Text, "Summary shown when closed."),
                a("open", Ty::Bool, "Start open."),
                a(
                    "group",
                    Ty::Ident,
                    "Of those with the same group, only one is open at a time.",
                ),
                ICON,
            ],
        )
    },
    block(
        "accordion",
        "blocks",
        "`[details]` joined in one box, for questions and answers.",
        &[],
    ),
    block("tabs", "blocks", "Tabs: contains `[tab title=…]` elements.", &[]),
    Component {
        default_attr: Some("title"),
        parents: &["tabs"],
        ..block(
            "tab",
            "blocks",
            "One tab of a `[tabs]`.",
            &[req("title", Ty::Text, "Tab label.")],
        )
    },
    block(
        "table",
        "blocks",
        "Table of `[tr]` rows.",
        &[a("striped", Ty::Bool, "Alternate row colors.")],
    ),
    Component {
        parents: &["table"],
        ..block("thead", "blocks", "Table header rows.", &[])
    },
    Component {
        parents: &["table"],
        ..block("tbody", "blocks", "Table body rows.", &[])
    },
    Component {
        parents: &["table", "thead", "tbody"],
        ..block("tr", "blocks", "Table row.", &[])
    },
    Component {
        parents: &["tr"],
        ..block(
            "th",
            "blocks",
            "Header cell.",
            &[
                a("colspan", Ty::Int, "Columns spanned."),
                a("rowspan", Ty::Int, "Rows spanned."),
                ALIGN,
            ],
        )
    },
    Component {
        parents: &["tr"],
        ..block(
            "td",
            "blocks",
            "Cell.",
            &[
                a("colspan", Ty::Int, "Columns spanned."),
                a("rowspan", Ty::Int, "Rows spanned."),
                ALIGN,
            ],
        )
    },
    Component {
        default_attr: Some("title"),
        ..open_block(
            "empty-state",
            "blocks",
            "What to show when there is nothing yet: `[empty-state title=\"No teams yet\" icon=users]`. Its content is its actions.",
            &[
                a("title", Ty::Text, "What is missing."),
                a("sub", Ty::Text, "Why, or what to do."),
                ICON,
            ],
        )
    },
    block(
        "stats",
        "blocks",
        "Row of `[stat]`s.",
        &[a(
            "cols",
            Ty::Int,
            "Number of columns (1–12). As many as fit by default.",
        )],
    ),
    Component {
        default_attr: Some("label"),
        ..open_block(
            "stat",
            "blocks",
            "A figure with its name: `[stat=Teams value={{count}}]`. Without a value it shows nothing.",
            &[
                a("label", Ty::Text, "What it is."),
                a("value", Ty::Text, "The figure."),
                a("sub", Ty::Text, "Text under the value: a change, a unit, …"),
                ICON,
                a(
                    "trend",
                    Ty::Enum(TRENDS),
                    "`up` or `down`: colors `sub`, with an arrow.",
                ),
                a("href", Ty::Url, "Makes it a link."),
            ],
        )
    },
    block(
        "facts",
        "blocks",
        "List of names and values: contains `[fact]`s.",
        &[def(
            "direction",
            Ty::Enum(DIRECTIONS_MEDIA),
            "vertical",
            "`vertical` (default, one per line) or `horizontal` (one after the other).",
        )],
    ),
    Component {
        default_attr: Some("label"),
        parents: &["facts"],
        ..block(
            "fact",
            "blocks",
            "One of the `[facts]`: `[fact=Format]4v4[/fact]`. Without content it shows nothing.",
            &[req("label", Ty::Text, "What it is."), ICON],
        )
    },
    block(
        "items",
        "blocks",
        "List of rows: people, teams, files, … Contains `[item]`s.",
        &[
            def(
                "variant",
                Ty::Enum(ITEM_VARIANTS),
                "lines",
                "`lines` (default, a line between rows) or `cards`.",
            ),
            a("cols", Ty::Int, "Number of columns (1–12), one on small screens."),
        ],
    ),
    Component {
        default_attr: Some("title"),
        parents: &["items"],
        ..open_block(
            "item",
            "blocks",
            "A row of `[items]`: `[item title=Ada sub=Captain image=… href=…]`. Its content (badges, buttons) goes at its end.",
            &[
                a("title", Ty::Text, "Its name."),
                a("sub", Ty::Text, "Text under the name."),
                a("image", Ty::Url, "Picture."),
                ICON,
                a("href", Ty::Url, "Link of the name."),
                a(
                    "shape",
                    Ty::Enum(SHAPES),
                    "Of the picture: `circle` (default) or `square`.",
                ),
            ],
        )
    },
    block(
        "timeline",
        "blocks",
        "Dates of a schedule, or what happened: contains `[event]`s.",
        &[],
    ),
    Component {
        default_attr: Some("title"),
        parents: &["timeline"],
        ..open_block(
            "event",
            "blocks",
            "A moment of a `[timeline]`: `[event title=Finals time=2026-12-21T18:00:00Z]`. Its content is a description.",
            &[
                a("title", Ty::Text, "What happens."),
                a(
                    "time",
                    Ty::Text,
                    "When: any text, or an ISO 8601 date, shown in the reader's time zone.",
                ),
                ICON,
                a("status", Ty::Enum(STEP_STATUS), "`todo`, `current`, `done` or `error`."),
            ],
        )
    },
    Component {
        default_attr: Some("author"),
        ..block(
            "message",
            "blocks",
            "A message of a chat, or a comment with `variant=plain`: `[message author=Ada time=…]Hi![/message]`. A message inside another is an answer.",
            &[
                a("author", Ty::Text, "Who wrote it."),
                a("avatar", Ty::Url, "Picture of the author (else, the initials)."),
                a("href", Ty::Url, "Link of the author."),
                a("badge", Ty::Text, "Small label after the author, such as a role."),
                a(
                    "time",
                    Ty::Text,
                    "When: any text, or an ISO 8601 date, shown in the reader's time zone.",
                ),
                def(
                    "side",
                    Ty::Enum(ENDS),
                    "start",
                    "`start` (default) or `end`, for those of the reader.",
                ),
                def(
                    "variant",
                    Ty::Enum(MESSAGE_VARIANTS),
                    "bubble",
                    "`bubble` (default) or `plain`.",
                ),
            ],
        )
    },
    Component {
        void: Void::Always,
        ..block(
            "progress",
            "blocks",
            "Progress bar: `[progress value=12 max=32 label=\"Teams\"]`.",
            &[
                req("value", Ty::Number, "How much there is."),
                def("max", Ty::Number, "100", "How much is all of it."),
                a("label", Ty::Text, "What it measures."),
                a("text", Ty::Text, "Text at the end (the percentage by default)."),
                def("type", Ty::Enum(BADGE), "primary", "Color of the bar."),
            ],
        )
    },
    Component {
        default_attr: Some("title"),
        ..block(
            "feature",
            "blocks",
            "A tile that explains one thing, or leads to it: `[feature title=Brackets icon=bracket]…[/feature]`.",
            &[
                a("title", Ty::Text, "Title."),
                ICON,
                a("href", Ty::Url, "Page of the whole tile."),
            ],
        )
    },
    Component {
        default_attr: Some("title"),
        ..block(
            "price-card",
            "blocks",
            "A plan and its price: `[price-card title=Team price=\"9 €\" per=month]…[/price-card]`. Its content is what it has, and its button.",
            &[
                a("title", Ty::Text, "Name of the plan."),
                a("price", Ty::Text, "Its price."),
                a("per", Ty::Text, "Each what: `month`, `player`, …"),
                a("badge", Ty::Text, "Small label: `Popular`."),
                a("featured", Ty::Bool, "Make it stand out."),
            ],
        )
    },
    Component {
        default_attr: Some("author"),
        ..block(
            "testimonial",
            "blocks",
            "What somebody says of you: `[testimonial author=Ada sub=\"Captain of A\"]…[/testimonial]`.",
            &[
                a("author", Ty::Text, "Who said it."),
                a("sub", Ty::Text, "Who they are."),
                a("avatar", Ty::Url, "Picture (else, the initials)."),
            ],
        )
    },
    // ── Media ─────────────────────────────────────────────────────────
    Component {
        void: Void::WithAttr("src"),
        default_attr: Some("src"),
        content_attr: Some("src"),
        ..block(
            "video",
            "media",
            "Video player: `[video]url[/video]`.",
            &[
                req("src", Ty::Url, "Video URL."),
                a("poster", Ty::Url, "Preview image."),
                a("width", Ty::Length, "Width."),
            ],
        )
    },
    Component {
        void: Void::WithAttr("src"),
        default_attr: Some("src"),
        content_attr: Some("src"),
        ..block(
            "audio",
            "media",
            "Audio player: `[audio]url[/audio]`.",
            &[req("src", Ty::Url, "Audio URL.")],
        )
    },
    Component {
        void: Void::WithAttr("id"),
        default_attr: Some("id"),
        content_attr: Some("id"),
        ..block(
            "youtube",
            "media",
            "YouTube video: `[youtube]dQw4w9WgXcQ[/youtube]` or a YouTube URL.",
            &[
                req("id", Ty::Text, "Video id or URL."),
                a("title", Ty::Text, "Accessible title."),
            ],
        )
    },
    Component {
        void: Void::Always,
        default_attr: Some("channel"),
        ..block(
            "twitch",
            "media",
            "Twitch channel or video: `[twitch=channel]` or its URL. The player needs the `origin` option of the host; without it, it is a link.",
            &[
                req("channel", Ty::Text, "Name of the channel, or a `twitch.tv` URL."),
                a("title", Ty::Text, "Accessible title."),
            ],
        )
    },
    Component {
        void: Void::Always,
        default_attr: Some("name"),
        attrs: &[
            req("name", Ty::Ident, "Name of the icon: `trophy`, `calendar`, `users`."),
            a("size", Ty::Size, "Size: that of the text by default."),
            a("label", Ty::Text, "What it means, when no text says it."),
        ],
        ..inline_in("icon", "media", "Icon of the built-in set: `[icon=trophy]`.")
    },
    Component {
        void: Void::Always,
        default_attr: Some("name"),
        ..block(
            "file",
            "media",
            "A file to download: `[file=rules.pdf href=/rules.pdf size=\"2 MB\"]`.",
            &[
                a("name", Ty::Text, "Name of the file."),
                a("href", Ty::Url, "Where it is."),
                a("size", Ty::Text, "Its size: any text, or a number of bytes."),
                a("image", Ty::Url, "Preview, instead of the icon."),
                ICON,
            ],
        )
    },
    Component {
        default_attr: Some("title"),
        ..open_block(
            "track",
            "media",
            "A song: `[track title=… artist=… image=… audio=…]`. Its content (badges, facts, buttons) goes under it.",
            &[
                a("title", Ty::Text, "Title."),
                a("artist", Ty::Text, "Who plays it."),
                a("sub", Ty::Text, "One more line: the album, the difficulty, …"),
                a("image", Ty::Url, "Cover."),
                a("audio", Ty::Url, "Audio to listen to."),
                a("href", Ty::Url, "Link of the title."),
                a("badge", Ty::Text, "Small label over the cover."),
            ],
        )
    },
    block(
        "gallery",
        "media",
        "Grid of `[img]`s, all of the same shape.",
        &[
            a("cols", Ty::Int, "Number of columns (1–12). As many as fit by default."),
            a("ratio", Ty::Enum(RATIOS), "Shape of the pictures (`4/3` by default)."),
        ],
    ),
    block(
        "carousel",
        "media",
        "What it contains in a row that scrolls sideways: cards, pictures, …",
        &[
            LABEL,
            def(
                "size",
                Ty::Enum(USER_SIZES),
                "md",
                "Width of each one: `sm`, `md` (default) or `lg` (one at a time).",
            ),
        ],
    ),
    block(
        "logos",
        "media",
        "Logos of sponsors or partners: contains `[logo]`s.",
        &[LABEL],
    ),
    Component {
        void: Void::Always,
        default_attr: Some("image"),
        parents: &["logos"],
        ..block(
            "logo",
            "media",
            "One of the `[logos]`: `[logo=url name=Acme href=…]`. Without a picture, its name.",
            &[
                a("image", Ty::Url, "The logo."),
                a("name", Ty::Text, "Whose it is."),
                a("href", Ty::Url, "Its site."),
            ],
        )
    },
    // ── Forms ─────────────────────────────────────────────────────────
    block(
        "form",
        "forms",
        "Form. On submit calls `action` with `{ name: value }` of its fields.",
        &[a("action", Ty::Action, "Action called on submit.")],
    ),
    block(
        "filters",
        "forms",
        "Bar of `[field]`s that filter a page: sends them in its address (`?role=captain`), without JavaScript. A `select` shows everything with `placeholder=\"All\"`.",
        &[
            a("href", Ty::Url, "Page to open (this one by default)."),
            def("submit", Ty::Text, "Apply", "Text of the button."),
            a("clear", Ty::Text, "Text of a link to `href` without filters."),
            LABEL,
        ],
    ),
    Component {
        void: Void::Always,
        ..block(
            "field",
            "forms",
            "Form field: `[field name=email type=email label=\"Email\" required]`.",
            &[
                req("name", Ty::Ident, "Key of the value in the form data."),
                def(
                    "type",
                    Ty::Enum(FIELD_TYPES),
                    "text",
                    "Kind of field (`text` by default).",
                ),
                a("label", Ty::Text, "Visible label."),
                a("placeholder", Ty::Text, "Hint shown when empty."),
                a("value", Ty::Any, "Initial value."),
                a(
                    "options",
                    Ty::Options,
                    "Choices for `select`, `radio` and `checkboxes`: `\"a, b, c\"` or `{{list}}`.",
                ),
                a("required", Ty::Bool, "Must be filled in."),
                a("disabled", Ty::Bool, "Cannot be changed."),
                a("min", Ty::Number, "Minimum (number, range, date)."),
                a("max", Ty::Number, "Maximum (number, range, date)."),
                a("step", Ty::Number, "Step (number, range)."),
                a("rows", Ty::Int, "Visible lines (textarea)."),
                a("action", Ty::Action, "Action called with the new value on change."),
                a("help", Ty::Text, "Text under the field."),
                a("error", Ty::Text, "What is wrong with its value, instead of `help`."),
                a("multiple", Ty::Bool, "More than one (`select`, `file`)."),
                a("accept", Ty::Text, "Files it takes: `image/*, .pdf` (`file`)."),
            ],
        )
    },
    Component {
        attrs: &[
            a("href", Ty::Url, "Page to open: the button is a link."),
            a("newtab", Ty::Bool, "Open `href` in a new tab."),
            a("action", Ty::Action, "Action called on click."),
            a("value", Ty::Any, "Value passed to the action."),
            def("variant", Ty::Enum(BUTTON_VARIANTS), "primary", "Look of the button."),
            a("type", Ty::Enum(BUTTON_TYPES), "HTML type (automatic by default)."),
            a("disabled", Ty::Bool, "Cannot be clicked."),
            a("opens", Ty::Ident, "`id` of a `[modal]` to open on click."),
            ICON,
            a("size", Ty::Enum(USER_SIZES), "`sm`, `md` (default) or `lg`."),
            a("label", Ty::Text, "What it does, when it is only an icon."),
        ],
        ..inline(
            "button",
            "Button. With `href=` opens a page, with `action=` calls it on click, else submits its form: `[button href=/start]Start[/button]`.",
        )
    },
    block("button-group", "forms", "`[button]`s joined in one.", &[LABEL]),
    open_block(
        "media-card",
        "blocks",
        "Card with a picture, a linked title, a subtitle and a badge, for lists of things: `[media-card title=… image=… href=…]`.",
        &[
            a("title", Ty::Text, "Title."),
            a("sub", Ty::Text, "Subtitle, under the title."),
            a("image", Ty::Url, "Picture."),
            a("href", Ty::Url, "Link of the title (the whole card, with the theme)."),
            a("badge", Ty::Text, "Small label over the picture."),
            def(
                "layout",
                Ty::Enum(DIRECTIONS_MEDIA),
                "vertical",
                "`vertical` (default, picture on top) or `horizontal` (picture on the side).",
            ),
        ],
    ),
    // ── Navigation ────────────────────────────────────────────────────
    Component {
        void: Void::Always,
        ..block(
            "pagination",
            "navigation",
            "Page links: `[pagination page=2 pages=12 href=\"?page={page}\"]`. Works without JavaScript; with `action=` the pages are buttons.",
            &[
                req("page", Ty::Int, "Current page, from 1."),
                req("pages", Ty::Int, "Number of pages."),
                a(
                    "href",
                    Ty::Text,
                    "Link of every page, with `{page}` where its number goes: `?page={page}`.",
                ),
                a("prev", Ty::Url, "Link of the previous page (else built from `href`)."),
                a("next", Ty::Url, "Link of the next page (else built from `href`)."),
                a(
                    "action",
                    Ty::Action,
                    "Action called with the page number, instead of links.",
                ),
                def(
                    "around",
                    Ty::Int,
                    "1",
                    "Pages shown on each side of the current one (0–5).",
                ),
                def("label", Ty::Text, "Pagination", "Accessible name of the navigation."),
                def(
                    "prev-label",
                    Ty::Text,
                    "Previous",
                    "Accessible name of the previous link.",
                ),
                def("next-label", Ty::Text, "Next", "Accessible name of the next link."),
                a("from", Ty::Int, "First result of this page, for the text of `range`."),
                a("to", Ty::Int, "Last result of this page."),
                a("total", Ty::Int, "Number of results. With 0, it shows nothing."),
                a("range", Ty::Text, "That text: `{from}–{to} / {total}` by default."),
            ],
        )
    },
    block(
        "menu",
        "navigation",
        "Links between the views of a page: contains `[menu-item]`s.",
        &[
            def(
                "variant",
                Ty::Enum(MENU_VARIANTS),
                "tabs",
                "`tabs` (default), `pills` (all in one box) or `list` (one under the other).",
            ),
            LABEL,
        ],
    ),
    Component {
        default_attr: Some("href"),
        parents: &["menu"],
        ..block(
            "menu-item",
            "navigation",
            "A link of a `[menu]`: `[menu-item href=/teams current={{view == \"teams\"}}]Teams[/menu-item]`.",
            &[
                a("href", Ty::Url, "Page it opens."),
                a("current", Ty::Bool, "It is the open one."),
                ICON,
                a("badge", Ty::Text, "Small label after it, such as how many there are."),
            ],
        )
    },
    block(
        "breadcrumbs",
        "navigation",
        "Where this page is: contains `[crumb]`s, the page itself the last.",
        &[def(
            "label",
            Ty::Text,
            "Breadcrumbs",
            "Accessible name of the navigation.",
        )],
    ),
    Component {
        default_attr: Some("href"),
        parents: &["breadcrumbs"],
        ..block(
            "crumb",
            "navigation",
            "One of the `[breadcrumbs]`: `[crumb=/teams]Teams[/crumb]`. Without `href`, the current page.",
            &[a("href", Ty::Url, "Page it opens.")],
        )
    },
    block(
        "steps",
        "navigation",
        "Numbered steps of a process: contains `[step title=…]` elements.",
        &[def(
            "direction",
            Ty::Enum(DIRECTIONS),
            "horizontal",
            "`horizontal` (default; vertical on small screens) or `vertical`.",
        )],
    ),
    Component {
        default_attr: Some("title"),
        parents: &["steps"],
        ..block(
            "step",
            "navigation",
            "One step of a `[steps]`; its content is a description.",
            &[
                req("title", Ty::Text, "Name of the step."),
                def(
                    "status",
                    Ty::Enum(STEP_STATUS),
                    "todo",
                    "`todo` (default), `current`, `done` or `error`.",
                ),
            ],
        )
    },
    // ── Identity ──────────────────────────────────────────────────────
    Component {
        void: Void::Always,
        default_attr: Some("src"),
        attrs: &[
            a(
                "src",
                Ty::Url,
                "Image URL. Without it, the initials of `name` are shown.",
            ),
            a(
                "name",
                Ty::Text,
                "Who it is: the image's alternative text and the initials.",
            ),
            def(
                "size",
                Ty::Enum(SIZES),
                "md",
                "`xs`, `sm`, `md` (default), `lg` or `xl`.",
            ),
            def("shape", Ty::Enum(SHAPES), "circle", "`circle` (default) or `square`."),
            a("href", Ty::Url, "Makes it a link."),
        ],
        ..inline("avatar", "Picture of a person or team: `[avatar=url name=Ada]`.")
    },
    Component {
        attrs: &[
            a("more", Ty::Int, "People not shown, as a last `+N` bubble."),
            def(
                "size",
                Ty::Enum(SIZES),
                "md",
                "Size of the `+N` bubble, like its avatars'.",
            ),
        ],
        ..inline(
            "avatar-group",
            "Overlapping `[avatar]`s: `[avatar-group more=3][avatar …][avatar …][/avatar-group]`.",
        )
    },
    Component {
        void: Void::Always,
        default_attr: Some("name"),
        attrs: &[
            req("name", Ty::Text, "Name shown."),
            a("avatar", Ty::Url, "Picture (else, the initials)."),
            a("href", Ty::Url, "Link of the name."),
            a("flag", Ty::Text, "Country, as a two-letter code: `MX`."),
            a("sub", Ty::Text, "Second line: a rank, a role, …"),
            def(
                "size",
                Ty::Enum(USER_SIZES),
                "sm",
                "Size of the picture: `sm` (default), `md` or `lg`.",
            ),
        ],
        ..inline("user", "A person: picture, name, flag and a second line.")
    },
    Component {
        void: Void::WithAttr("code"),
        default_attr: Some("code"),
        content_attr: Some("code"),
        attrs: &[
            req("code", Ty::Text, "Two-letter country code (ISO 3166-1): `MX`, `es`."),
            a("src", Ty::Url, "An image of the flag, instead of the emoji."),
            a("title", Ty::Text, "Accessible name (the code by default)."),
        ],
        ..inline("flag", "Country flag: `[flag=MX]`, an emoji or an image.")
    },
    // ── Competition ───────────────────────────────────────────────────
    open_block(
        "matchup",
        "competition",
        "A match between two sides: names, pictures, scores and the winner. Its content goes under it.",
        &[
            a("a", Ty::Text, "First side."),
            a("b", Ty::Text, "Second side."),
            a("a-score", Ty::Text, "Score of the first side."),
            a("b-score", Ty::Text, "Score of the second side."),
            a("a-image", Ty::Url, "Picture of the first side."),
            a("b-image", Ty::Url, "Picture of the second side."),
            a("winner", Ty::Enum(SIDES), "`a` or `b`."),
            a("status", Ty::Text, "Short status: `Live`, `Final`, …"),
            a("time", Ty::Text, "When it is played, as text."),
            a("live", Ty::Bool, "Being played now."),
            a("href", Ty::Url, "Link of the match."),
            a("number", Ty::Text, "Its number: `12`."),
            a("title", Ty::Text, "Text beside the number: the round, the format, …"),
            a(
                "size",
                Ty::Enum(MATCH_SIZES),
                "`md` (default) or `lg`, for its own page.",
            ),
            a("a-flag", Ty::Text, "Country of the first side, as a two-letter code."),
            a("b-flag", Ty::Text, "Country of the second side."),
            a("a-href", Ty::Url, "Link of the first side."),
            a("b-href", Ty::Url, "Link of the second side."),
            a("a-label", Ty::Text, "Small label of the first side: `Red`, `Home`, …"),
            a("b-label", Ty::Text, "Small label of the second side."),
            a("a-color", Ty::Color, "Color of the first side."),
            a("b-color", Ty::Color, "Color of the second side."),
            a(
                "a-from",
                Ty::Text,
                "Where the first side comes from, while it is not known. In a `[bracket]`, `W3` is the winner of match 3 and `L3` its loser.",
            ),
            a("b-from", Ty::Text, "Where the second side comes from."),
            a(
                "winner-to",
                Ty::Text,
                "In a `[bracket]`, number of the match of its winner.",
            ),
            a(
                "loser-to",
                Ty::Text,
                "In a `[bracket]`, number of the match of its loser.",
            ),
        ],
    ),
    block(
        "scoreboard",
        "competition",
        "Result of a match, large, with a `[score]` row per game: `[scoreboard a=… b=… a-score=5 b-score=3]`.",
        &[
            a("a", Ty::Text, "First side."),
            a("b", Ty::Text, "Second side."),
            a("a-score", Ty::Text, "Total of the first side."),
            a("b-score", Ty::Text, "Total of the second side."),
            a("a-image", Ty::Url, "Picture of the first side."),
            a("b-image", Ty::Url, "Picture of the second side."),
            a("winner", Ty::Enum(SIDES), "`a` or `b`."),
            a("title", Ty::Text, "Title above it: the round, the format, …"),
        ],
    ),
    Component {
        parents: &["scoreboard"],
        ..block(
            "score",
            "competition",
            "One game of a `[scoreboard]`: both scores, its content in the middle.",
            &[
                a("a", Ty::Text, "Score of the first side."),
                a("b", Ty::Text, "Score of the second side."),
                a("winner", Ty::Enum(SIDES), "`a` or `b`."),
            ],
        )
    },
    open_block(
        "bracket",
        "competition",
        "Elimination bracket: `[round]`s side by side, each with its `[matchup]`s, and the lines between them. Or from data: `[bracket matches={{matches}}]`.",
        &[
            a(
                "matches",
                Ty::Any,
                "`{{list}}` of matches, each with a `round` and the attributes of `[matchup]` (`aScore` or `a-score`), and `side` as in `[round]`.",
            ),
            def(
                "round-label",
                Ty::Text,
                "Round {number}",
                "Title of a round of `matches` that is only a number.",
            ),
            def(
                "winner-label",
                Ty::Text,
                "Winner of #{number}",
                "A side that is still the winner of another match.",
            ),
            def(
                "loser-label",
                Ty::Text,
                "Loser of #{number}",
                "A side that is still the loser of another match.",
            ),
            a(
                "row",
                Ty::Length,
                "Height for each match: more when they have content (`7rem` by default).",
            ),
        ],
    ),
    Component {
        default_attr: Some("title"),
        parents: &["bracket"],
        ..block(
            "round",
            "competition",
            "One round of a `[bracket]`.",
            &[
                a("title", Ty::Text, "Name of the round."),
                a(
                    "side",
                    Ty::Enum(BRACKET_SIDES),
                    "In a double elimination: `upper` (default), `lower` or `final`.",
                ),
            ],
        )
    },
    Component {
        void: Void::Always,
        ..block(
            "standings",
            "competition",
            "Ranking table from data: `[standings rows={{teams}} columns=\"wins: W, points: Pts\" top=4]`.",
            &[
                req(
                    "rows",
                    Ty::Any,
                    "`{{list}}` of `{ id, rank, name, sub, image, flag, href, badge, … }`; the other keys are the columns.",
                ),
                a(
                    "columns",
                    Ty::Options,
                    "Value columns: `\"key: Label, …\"` or `{{list}}` of `{ value, label }`.",
                ),
                a("highlight", Ty::Any, "`id` of the row to highlight (yours)."),
                a("top", Ty::Int, "The first N rows are marked as qualifying."),
                a(
                    "zones",
                    Ty::Options,
                    "Rows that lead somewhere, each group with its label: `\"1-4: To winners bracket, 5-6: To losers bracket\"`.",
                ),
                a("caption", Ty::Text, "Caption of the table."),
                a("empty", Ty::Text, "Text shown when there are no rows."),
                def("rank-label", Ty::Text, "#", "Header of the rank column."),
                def("name-label", Ty::Text, "Name", "Header of the name column."),
            ],
        )
    },
    // ── Data ──────────────────────────────────────────────────────────
    Component {
        void: Void::Always,
        ..block(
            "datagrid",
            "data",
            "Table from data: `[datagrid rows={{players}} columns=\"name: Player, rank: Rank\"]`.",
            &[
                req("rows", Ty::Any, "`{{list}}` of objects, one per row."),
                a(
                    "columns",
                    Ty::Options,
                    "Columns: `\"key: Label, …\"` (`a.b` reads a nested key) or `{{list}}` of `{ value, label }`. All the first row's keys by default.",
                ),
                a("caption", Ty::Text, "Caption of the table."),
                a("striped", Ty::Bool, "Alternate row colors."),
                a("empty", Ty::Text, "Text shown when there are no rows."),
            ],
        )
    },
    Component {
        default_attr: Some("at"),
        attrs: &[
            req("at", Ty::Text, "Date and time, ISO 8601: `2026-12-21T18:00:00Z`."),
            a(
                "format",
                Ty::Enum(TIME_FORMATS),
                "With the runtime, shown again in the reader's language and time zone: `date`, `time`, `datetime` or `relative`.",
            ),
        ],
        ..inline(
            "time",
            "A date: `[time at={{match.at}}]{{match.label}}[/time]`. Without content, shows `at`.",
        )
    },
    Component {
        void: Void::Always,
        default_attr: Some("to"),
        attrs: &[
            req("to", Ty::Text, "Date and time, ISO 8601: `2026-12-21T18:00:00Z`."),
            a("done", Ty::Text, "Text shown when it gets there."),
        ],
        ..inline_in(
            "countdown",
            "data",
            "Time left until a date: `[countdown=2026-12-21T18:00:00Z done=Started]`. Counts with the runtime; without it, the date.",
        )
    },
    Component {
        void: Void::Always,
        default_attr: Some("value"),
        attrs: &[
            req("value", Ty::Number, "How many stars, also with decimals."),
            def("max", Ty::Int, "5", "How many there are (1–10)."),
            a("label", Ty::Text, "Text after them: `128 votes`."),
        ],
        ..inline_in("rating", "data", "Stars: `[rating=4.5]`.")
    },
    Component {
        void: Void::Always,
        ..block(
            "chart",
            "data",
            "Bar, line, area, pie, donut or ranking chart, drawn as SVG without JavaScript: `[chart data={{points}}]`.",
            &[
                req("data", Ty::Any, "`{{list}}` of numbers or of `{ label, value }`."),
                def(
                    "type",
                    Ty::Enum(CHART_TYPES),
                    "bar",
                    "`bar` (default), `line`, `area`, `pie`, `donut` or `ranking` (a bar per line, with its name).",
                ),
                a("title", Ty::Text, "What it shows: its accessible name and caption."),
                a("max", Ty::Number, "Top of the scale (the largest value by default)."),
            ],
        )
    },
    // ── Interactive ───────────────────────────────────────────────────
    block(
        "modal",
        "interactive",
        "Dialog opened by `[button opens=id]`: `[modal id=rules title=\"Rules\"]…[/modal]`. Opens and closes without JavaScript in current browsers.",
        &[
            req("id", Ty::Ident, "Its id, for `[button opens=…]`."),
            a("title", Ty::Text, "Title."),
            a("open", Ty::Bool, "Start open."),
            def("size", Ty::Enum(MODAL_SIZES), "md", "`sm`, `md` (default) or `lg`."),
            def("close", Ty::Text, "Close", "Accessible name of the close button."),
        ],
    ),
    Component {
        default_attr: Some("value"),
        content_attr: Some("value"),
        attrs: &[
            req("value", Ty::Text, "Text copied (the content by default)."),
            def("label", Ty::Text, "Copy", "Tooltip of the button."),
            def("done", Ty::Text, "Copied", "Shown for a moment after copying."),
        ],
        ..inline(
            "copy",
            "Copy-to-clipboard button: `[copy]!mp invite Ada[/copy]`. Needs the runtime.",
        )
    },
    Component {
        default_attr: Some("text"),
        attrs: &[req("text", Ty::Text, "What it says.")],
        ..inline_in(
            "tooltip",
            "interactive",
            "Text shown when its content is pointed at or focused: `[tooltip=\"Best of 9\"]BO9[/tooltip]`.",
        )
    },
    // ── Your own components ───────────────────────────────────────────
    Component {
        default_attr: Some("name"),
        ..block(
            "component",
            "components",
            "Defines a reusable component: `[component name=user-card]…[/component]`. The name has a `-`; the content is what each use renders.",
            &[
                req("name", Ty::Ident, "Name of the component, with a `-`: `user-card`."),
                a("doc", Ty::Text, "What it is, for editors."),
                a(
                    "host",
                    Ty::Bool,
                    "The platform draws it (a React component, a native view…); the content is what shows where it does not. Only in component libraries.",
                ),
            ],
        )
    },
    Component {
        void: Void::Always,
        default_attr: Some("name"),
        parents: &["component"],
        ..block(
            "prop",
            "components",
            "Declares a prop of a `[component]`: `[prop name=title required]`. Inside, it is `{{title}}`.",
            &[
                req("name", Ty::Ident, "Name of the prop."),
                def(
                    "type",
                    Ty::Enum(PROP_TYPES),
                    "text",
                    "Type of its values (`text` by default).",
                ),
                a(
                    "values",
                    Ty::Options,
                    "Allowed values of an `enum`: `values=\"sm, md, lg\"`.",
                ),
                a("required", Ty::Bool, "Every use must give it."),
                a("default", Ty::Text, "Value when it is not given."),
                a("doc", Ty::Text, "What it is, for editors."),
            ],
        )
    },
    Component {
        void: Void::Optional,
        ..inline_in(
            "slot",
            "components",
            "Where a `[component]` shows the content it is given: `[slot]`, or `[slot]…[/slot]` to show something when it is given none.",
        )
    },
    Component {
        raw: true,
        ..block(
            "style",
            "components",
            "Styles for `style=`, written like CSS: `match-row { display: flex; gap: md; }`. At the top level; it shows nothing.",
            &[],
        )
    },
];

/// Types of `[prop type=…]`.
pub const PROP_TYPES: &[&str] = &[
    "text", "url", "color", "length", "space", "size", "int", "number", "bool", "ident", "any", "options", "enum",
];

const fn inline_in(name: &'static str, group: &'static str, doc: &'static str) -> Component {
    let mut component = inline(name, doc);
    component.group = group;
    component
}

/// Alternative names.
pub static ALIASES: &[(&str, &str)] = &[("link", "url"), ("li", "*"), ("strike", "s"), ("code-inline", "icode")];

/// Directive names handled by the parser.
pub const DIRECTIVES: &[&str] = &["if", "elseif", "else", "each", "empty"];

/// Finds a component by name or alias.
pub fn get(name: &str) -> Option<&'static Component> {
    // Sorted (name, component) index built once; lookups are a binary search.
    static INDEX: std::sync::OnceLock<Vec<(&'static str, usize)>> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let mut index: Vec<(&str, usize)> = COMPONENTS.iter().enumerate().map(|(i, c)| (c.name, i)).collect();
        for (alias, target) in ALIASES {
            if let Some(i) = COMPONENTS.iter().position(|c| c.name == *target) {
                index.push((alias, i));
            }
        }
        index.sort_unstable_by_key(|(name, _)| *name);
        index
    });
    let found = index.binary_search_by(|(candidate, _)| (*candidate).cmp(name)).ok()?;
    Some(&COMPONENTS[index[found].1])
}

/// Every name the user can write (components and aliases).
pub fn names() -> impl Iterator<Item = &'static str> {
    COMPONENTS
        .iter()
        .map(|component| component.name)
        .chain(ALIASES.iter().map(|(alias, _)| *alias))
        .chain(DIRECTIVES.iter().copied())
}

/// Whether the element has no content or closing tag.
pub fn is_void(element: &Element) -> bool {
    let Some(component) = get(&element.name) else {
        return false;
    };
    match component.void {
        Void::Never => false,
        Void::Always => true,
        Void::Optional => false,
        Void::WithAttr(attr) => {
            element.attr(attr).is_some() || (component.default_attr == Some(attr) && element.default.is_some())
        }
    }
}

pub fn is_raw(name: &str) -> bool {
    get(name).is_some_and(|component| component.raw)
}

/// Whether `value` is acceptable for an attribute that must be static.
pub fn is_static(value: &AttrValue) -> bool {
    matches!(value, AttrValue::Flag | AttrValue::Text { .. })
}
