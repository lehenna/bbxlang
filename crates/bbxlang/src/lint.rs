//! Lint rules: quality and accessibility advice, with automatic fixes.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::Options;
use crate::ast::{AttrValue, Document, Element, Node};
use crate::catalog::{self, Ty};
use crate::diagnostics::{Diagnostic, Edit, Severity};
use crate::source::Span;
use crate::styles::Styles;

/// How a rule reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Off,
    Info,
    #[serde(alias = "warning")]
    Warn,
    Error,
}

impl Level {
    fn severity(self) -> Option<Severity> {
        match self {
            Level::Off => None,
            Level::Info => Some(Severity::Info),
            Level::Warn => Some(Severity::Warning),
            Level::Error => Some(Severity::Error),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Rule {
    pub name: &'static str,
    pub level: Level,
    pub doc: &'static str,
    pub fixable: bool,
}

pub static RULES: &[Rule] = &[
    Rule {
        name: "img-alt",
        level: Level::Warn,
        doc: "Images need `alt` text for screen readers (`alt=\"\"` for decorative images).",
        fixable: true,
    },
    Rule {
        name: "empty-tag",
        level: Level::Warn,
        doc: "Formatting tags with nothing inside, such as `[b][/b]`, do nothing.",
        fixable: true,
    },
    Rule {
        name: "heading-order",
        level: Level::Info,
        doc: "Headings should not skip levels (`[h1]` then `[h3]`).",
        fixable: false,
    },
    Rule {
        name: "duplicate-id",
        level: Level::Warn,
        doc: "Every `id` must be unique.",
        fixable: false,
    },
    Rule {
        name: "button-text",
        level: Level::Warn,
        doc: "Buttons need visible text.",
        fixable: false,
    },
    Rule {
        name: "field-label",
        level: Level::Warn,
        doc: "Form fields need a `label` (or at least a `placeholder`).",
        fixable: false,
    },
    Rule {
        name: "max-depth",
        level: Level::Warn,
        doc: "Tags nested more than 32 levels are hard to read.",
        fixable: false,
    },
    Rule {
        name: "prefer-https",
        level: Level::Info,
        doc: "Links and media should use `https://`.",
        fixable: true,
    },
    Rule {
        name: "html-nesting",
        level: Level::Warn,
        doc: "Some tags cannot be inside others on the web: blocks in `[p]`, links in links, text out of the cells of a `[table]`. Browsers move them.",
        fixable: false,
    },
    Rule {
        name: "each-empty",
        level: Level::Off,
        doc: "`[each]` should say what to show when the list is empty, with `[empty]`.",
        fixable: false,
    },
    Rule {
        name: "unused-style",
        level: Level::Warn,
        doc: "Styles of a `[style]` that no `style=` uses do nothing.",
        fixable: false,
    },
    Rule {
        name: "portable",
        level: Level::Off,
        doc: "`class=` only means something on the web: `style=` looks the same on every platform.",
        fixable: false,
    },
];

/// Options for [`crate::lint`]: the check options plus rule levels.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LintOptions {
    #[serde(flatten)]
    pub options: Options,
    /// `{ "img-alt": "error", "each-empty": "warn", "prefer-https": "off" }`
    pub rules: HashMap<String, Level>,
}

const MAX_DEPTH: usize = 32;
const FORMATTING: &[&str] = &[
    "b", "i", "u", "s", "sub", "sup", "mark", "kbd", "small", "color", "size", "font", "text", "p", "quote", "center",
    "left", "right", "h1", "h2", "h3", "h4", "h5", "h6", "spoiler", "badge",
];

pub fn run(document: &Document, source: &str, styles: &Styles, options: &LintOptions) -> Vec<Diagnostic> {
    let severities: HashMap<&'static str, Severity> = RULES
        .iter()
        .filter_map(|rule| {
            let level = options.rules.get(rule.name).copied().unwrap_or(rule.level);
            level.severity().map(|severity| (rule.name, severity))
        })
        .collect();
    let mut linter = Linter {
        source,
        severities,
        diags: Vec::new(),
        ids: HashSet::new(),
        last_heading: 0,
        inside: Inside::default(),
    };
    linter.nodes(&document.children, 0);
    linter.unused_styles(document, styles);
    linter.diags
}

struct Linter<'s> {
    source: &'s str,
    severities: HashMap<&'static str, Severity>,
    diags: Vec<Diagnostic>,
    ids: HashSet<String>,
    last_heading: u8,
    inside: Inside,
}

/// The tags around the one being checked that limit what it can be. Not
/// through a user component: its content may be elsewhere.
#[derive(Clone, Copy, Default)]
struct Inside {
    paragraph: bool,
    link: bool,
    button: bool,
    form: bool,
    /// The closest tag, when it is part of a table and not a cell.
    table: Option<&'static str>,
}

impl Linter<'_> {
    fn unused_styles(&mut self, document: &Document, styles: &Styles) {
        // A library: they are for others.
        let library = document.children.iter().all(|node| match node {
            Node::Element(element) => matches!(element.name.as_str(), "component" | "style"),
            Node::Text { value, .. } => value.trim().is_empty(),
            Node::Comment { .. } => true,
            _ => false,
        });
        if library {
            return;
        }
        let used: HashSet<&str> = styles
            .used(std::iter::once(document.children.as_slice()))
            .into_iter()
            .map(|(style, _)| style.key.as_str())
            .collect();
        for style in styles.of_document() {
            if !used.contains(style.key.as_str())
                && let Some(d) = self.report("unused-style", style.span, format!("nothing uses `{}`", style.name))
            {
                d.hint = Some(format!("remove it, or use it with `style={}`", style.name));
            }
        }
    }

    fn report(&mut self, rule: &'static str, span: Span, message: impl Into<String>) -> Option<&mut Diagnostic> {
        let severity = *self.severities.get(rule)?;
        self.diags.push(Diagnostic::new(rule, severity, span, message));
        self.diags.last_mut()
    }

    /// Reports a tag that HTML does not allow where it is, and returns what
    /// is around its children.
    fn nesting(&mut self, element: &Element, component: &catalog::Component) -> Inside {
        let name = component.name;
        let mut inside = self.inside;
        if matches!(name, "component" | "prop" | "slot") {
            return inside;
        }
        let link = matches!(name, "url" | "email")
            || (matches!(
                name,
                "user"
                    | "avatar"
                    | "matchup"
                    | "media-card"
                    | "button"
                    | "badge"
                    | "stat"
                    | "feature"
                    | "menu-item"
                    | "crumb"
                    | "file"
                    | "logo"
            ) && element.attr("href").is_some());
        let button = matches!(name, "button" | "copy") && !link;
        let part = component.parents.iter().any(|parent| matches!(*parent, "table" | "tr"));
        let around = match inside.table {
            Some(table) if !part => Some((table, "only cells can: put it in a `[td]`")),
            _ if inside.link && link => Some(("url", "browsers end the first link before the second")),
            _ if inside.button && button => Some(("button", "browsers end the first button before the second")),
            _ if inside.form && matches!(name, "form" | "filters") => Some(("form", "browsers ignore the second form")),
            _ if inside.paragraph && component.block => Some((
                "p",
                "browsers end the paragraph before it: use `[box]`, or close `[p]` first",
            )),
            _ => None,
        };
        if let Some((around, hint)) = around
            && let Some(d) = self.report(
                "html-nesting",
                element.name_span,
                format!("`[{around}]` cannot have `[{}]` inside in HTML", element.name),
            )
        {
            d.hint = Some(hint.to_owned());
        }
        inside.table = matches!(name, "table" | "thead" | "tbody" | "tr").then_some(name);
        inside.paragraph = (inside.paragraph || name == "p") && !button && !matches!(name, "table" | "td" | "th");
        inside.link |= matches!(name, "url" | "email")
            || (matches!(name, "button" | "badge" | "stat" | "menu-item" | "crumb") && link);
        inside.button |= button;
        inside.form |= matches!(name, "form" | "filters");
        inside
    }

    fn nodes(&mut self, nodes: &[Node], depth: usize) {
        for node in nodes {
            if let (Some(table), Node::Text { value, span }) = (self.inside.table, node)
                && !value.trim().is_empty()
            {
                let start = span.start() + (value.len() - value.trim_start().len());
                let text = Span::new(start, (start + value.trim().len()).min(span.end()));
                if let Some(d) = self.report(
                    "html-nesting",
                    text,
                    format!("`[{table}]` cannot have text inside in HTML"),
                ) {
                    d.hint = Some("browsers move it before the table: put it in a `[td]`".to_owned());
                }
            }
            match node {
                Node::Element(element) => self.element(element, depth + 1),
                Node::If(node) => {
                    for branch in &node.branches {
                        self.nodes(&branch.children, depth);
                    }
                    if let Some(otherwise) = &node.otherwise {
                        self.nodes(otherwise, depth);
                    }
                }
                Node::Each(each) => {
                    if each.empty.is_none() {
                        let span = Span::new(each.span.start(), each.span.start() + 5);
                        if let Some(d) = self.report("each-empty", span, "`[each]` has no `[empty]` part") {
                            d.hint = Some("add `[empty]` followed by what to show when there are no items".to_owned());
                        }
                    }
                    self.nodes(&each.children, depth);
                    if let Some(empty) = &each.empty {
                        self.nodes(empty, depth);
                    }
                }
                _ => {}
            }
        }
    }

    fn element(&mut self, element: &Element, depth: usize) {
        if depth == MAX_DEPTH + 1
            && let Some(d) = self.report(
                "max-depth",
                element.name_span,
                format!("tags are nested more than {MAX_DEPTH} levels deep"),
            )
        {
            d.hint = Some("split the content into simpler parts".to_owned());
        }
        let Some(component) = catalog::get(&element.name) else {
            let around = std::mem::take(&mut self.inside);
            self.nodes(&element.children, depth);
            self.inside = around;
            return;
        };
        let name = component.name;
        let inside = self.nesting(element, component);

        if name == "img" && element.attr("alt").is_none() {
            let at = insert_point(element, self.source);
            if let Some(d) = self.report("img-alt", element.name_span, "image without `alt` text") {
                d.hint = Some("describe the image with `alt=\"…\"`".to_owned());
                d.fix = Some(crate::diagnostics::Fix {
                    message: "add `alt=\"\"`".to_owned(),
                    edits: vec![Edit {
                        span: Span::point(at),
                        text: " alt=\"\"".to_owned(),
                    }],
                });
            }
        }

        if FORMATTING.contains(&name)
            && element.closed
            && !element.self_closing
            && element.children.is_empty()
            && let Some(d) = self.report("empty-tag", element.span, format!("`[{}]` is empty", element.name))
        {
            d.fix = Some(crate::diagnostics::Fix {
                message: "remove it".to_owned(),
                edits: vec![Edit {
                    span: element.span,
                    text: String::new(),
                }],
            });
        }

        if let Some(level) = name.strip_prefix('h').and_then(|n| n.parse::<u8>().ok()) {
            if self.last_heading > 0 && level > self.last_heading + 1 {
                let previous = self.last_heading;
                if let Some(d) = self.report(
                    "heading-order",
                    element.name_span,
                    format!("`[h{level}]` comes after `[h{previous}]`"),
                ) {
                    d.hint = Some(format!("use `[h{}]`", previous + 1));
                }
            }
            self.last_heading = level;
        }

        if let Some(AttrValue::Text { value, .. }) = element.attr("id").map(|attr| &attr.value)
            && !self.ids.insert(value.clone())
        {
            let span = element.attr("id").map_or(element.name_span, |attr| attr.span);
            self.report("duplicate-id", span, format!("`id={value}` is used more than once"));
        }

        if name == "button"
            && !has_text(&element.children)
            && element.attr("label").is_none()
            && let Some(d) = self.report("button-text", element.name_span, "button without text")
        {
            d.hint = Some(if element.attr("icon").is_some() {
                "say what it does with `label=\"…\"`".to_owned()
            } else {
                "write what it does: `[button]Save[/button]`".to_owned()
            });
        }

        if name == "field" {
            let hidden = matches!(element.attr("type").map(|a| &a.value), Some(AttrValue::Text { value, .. }) if value == "hidden");
            if !hidden
                && element.attr("label").is_none()
                && element.attr("placeholder").is_none()
                && let Some(d) = self.report("field-label", element.name_span, "field without a label")
            {
                d.hint = Some("add `label=\"…\"`".to_owned());
            }
        }

        if let Some(class) = element.attr("class")
            && let Some(d) = self.report("portable", class.span, "`class=` only means something on the web")
        {
            d.hint = Some("use a `[style]` and `style=`".to_owned());
        }

        self.prefer_https(element, component);
        if !component.raw {
            let around = std::mem::replace(&mut self.inside, inside);
            self.nodes(&element.children, depth);
            self.inside = around;
        }
    }

    fn prefer_https(&mut self, element: &Element, component: &catalog::Component) {
        let mut spans = Vec::new();
        for attr in element.attrs.iter().chain(&element.default) {
            let name = if attr.name.is_empty() {
                component.default_attr.unwrap_or("")
            } else {
                attr.name.as_str()
            };
            let is_url = component.attr(name).is_some_and(|spec| spec.ty == Ty::Url);
            if is_url
                && matches!(&attr.value, AttrValue::Text { value, .. } if value.trim_start().starts_with("http://"))
            {
                spans.push(attr.value_span);
            }
        }
        if let Some(name) = component.content_attr
            && component.attr(name).is_some_and(|spec| spec.ty == Ty::Url)
            && element.attr(name).is_none()
            && element.default.is_none()
            && let [Node::Text { value, span }] = element.children.as_slice()
            && value.trim_start().starts_with("http://")
        {
            spans.push(*span);
        }
        for span in spans {
            let Some(offset) = span.slice(self.source).find("http://") else {
                continue;
            };
            let at = span.start() + offset;
            if let Some(d) = self.report("prefer-https", Span::new(at, at + 7), "insecure `http://` link") {
                d.fix = Some(crate::diagnostics::Fix {
                    message: "use `https://`".to_owned(),
                    edits: vec![Edit {
                        span: Span::new(at, at + 7),
                        text: "https://".to_owned(),
                    }],
                });
            }
        }
    }
}

/// Where to insert a new attribute: before `]` or ` /]` of the opening tag.
fn insert_point(element: &Element, source: &str) -> usize {
    let open = element.open_span.slice(source);
    let mut end = element.open_span.end().saturating_sub(1);
    if open.ends_with("/]") {
        end -= 1;
        while end > element.open_span.start() && source.as_bytes()[end - 1] == b' ' {
            end -= 1;
        }
    }
    end
}

fn has_text(nodes: &[Node]) -> bool {
    nodes.iter().any(|node| match node {
        Node::Text { value, .. } => !value.trim().is_empty(),
        Node::Value { .. } | Node::If(_) | Node::Each(_) => true,
        Node::Element(element) => element.name == "img" || has_text(&element.children),
        Node::Comment { .. } => false,
    })
}

/// Applies every non-overlapping fix.
pub fn apply_fixes(source: &str, diagnostics: &[Diagnostic]) -> String {
    let mut edits: Vec<&Edit> = diagnostics
        .iter()
        .filter_map(|d| d.fix.as_ref())
        .flat_map(|fix| &fix.edits)
        .collect();
    edits.sort_by_key(|edit| (edit.span.start, edit.span.end));
    let mut out = String::with_capacity(source.len());
    let mut last = 0;
    for edit in edits {
        let (start, end) = (edit.span.start(), edit.span.end());
        if start < last || end > source.len() || !source.is_char_boundary(start) || !source.is_char_boundary(end) {
            continue;
        }
        out.push_str(&source[last..start]);
        out.push_str(&edit.text);
        last = end;
    }
    out.push_str(&source[last..]);
    out
}
