//! The syntax of `[style]`.

use std::collections::BTreeMap;

use super::value::{self, reaches_out};
use super::{Rule, SCREENS, Set, State, Style, digest};
use crate::diagnostics::{Diagnostic, codes, did_you_mean};
use crate::source::Span;

/// How many styles a source can define.
const MAX_NAMES: usize = 1000;

/// A piece of a `[style]`, in the order of the text. Positions count from its
/// start.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Item {
    Comment(Span),
    Rule {
        /// `name`, `name:hover`, …: without the commas.
        selectors: Vec<Span>,
        body: Vec<Item>,
        span: Span,
    },
    Media {
        /// `(max-width: sm)`.
        query: Span,
        items: Vec<Item>,
        span: Span,
    },
    Declaration {
        property: Span,
        value: Span,
    },
}

#[cfg(feature = "fmt")]
impl Item {
    pub fn span(&self) -> Span {
        match self {
            Item::Comment(span) | Item::Rule { span, .. } | Item::Media { span, .. } => *span,
            Item::Declaration { property, value } => Span::new(property.start(), value.end()),
        }
    }
}

struct Problem {
    span: Span,
    message: String,
    hint: String,
}

struct Reader<'t> {
    text: &'t str,
    pos: usize,
    problems: Vec<Problem>,
}

#[cfg(feature = "fmt")]
/// The items of a `[style]`; `None` when something is not well written.
pub(crate) fn items(text: &str) -> Option<Vec<Item>> {
    let (items, problems) = read(text);
    problems.is_empty().then_some(items)
}

fn read(text: &str) -> (Vec<Item>, Vec<Problem>) {
    let mut reader = Reader {
        text,
        pos: 0,
        problems: Vec::new(),
    };
    let items = reader.rules(false);
    (items, reader.problems)
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }

    fn problem(&mut self, span: Span, message: impl Into<String>, hint: impl Into<String>) {
        self.problems.push(Problem {
            span,
            message: message.into(),
            hint: hint.into(),
        });
    }

    fn space(&mut self) {
        let rest = self.rest();
        self.pos += rest.len() - rest.trim_start().len();
    }

    /// Reads until one of `stops` (not included) or the end: what was read,
    /// without the spaces around.
    fn until(&mut self, stops: &[char]) -> Span {
        let start = self.pos;
        self.pos += self.rest().find(stops).unwrap_or(self.rest().len());
        let text = &self.text[start..self.pos];
        let from = start + (text.len() - text.trim_start().len());
        Span::new(from, (start + text.trim_end().len()).max(from))
    }

    fn comment(&mut self) -> Option<Item> {
        if !self.rest().starts_with("/*") {
            return None;
        }
        let start = self.pos;
        if let Some(end) = self.rest()[2..].find("*/") {
            self.pos += end + 4;
        } else {
            self.pos = self.text.len();
            self.problem(Span::new(start, start + 2), "this comment never ends", "add `*/`");
        }
        Some(Item::Comment(Span::new(start, self.pos)))
    }

    /// After a `{` that should not be there: skips up to its `}`.
    fn skip_block(&mut self) {
        let mut depth = 0_usize;
        while let Some(i) = self.rest().find(['{', '}']) {
            let open = self.rest()[i..].starts_with('{');
            self.pos += i + 1;
            if open {
                depth += 1;
            } else {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return;
                }
            }
        }
        self.pos = self.text.len();
    }

    /// Rules up to the end, or to the `}` of `@media`.
    fn rules(&mut self, nested: bool) -> Vec<Item> {
        let mut items = Vec::new();
        let open = Span::point(self.pos);
        loop {
            self.space();
            if self.rest().is_empty() {
                if nested {
                    self.problem(open, "this `{` is never closed", "add `}`");
                }
                return items;
            }
            if let Some(comment) = self.comment() {
                items.push(comment);
                continue;
            }
            if self.rest().starts_with('}') {
                self.pos += 1;
                if nested {
                    return items;
                }
                self.problem(
                    Span::new(self.pos - 1, self.pos),
                    "this `}` closes nothing",
                    "remove it",
                );
                continue;
            }
            let start = self.pos;
            let head = self.until(&['{', '}', ';']);
            if !self.rest().starts_with('{') {
                self.problem(
                    head,
                    "a style is a name and what it sets",
                    "for example `card { padding: md; }`",
                );
                if self.rest().starts_with(';') {
                    self.pos += 1;
                }
                if self.pos == start {
                    self.pos += 1;
                }
                continue;
            }
            let text = head.slice(self.text);
            if let Some(name) = text.strip_prefix('@') {
                let Some(query) = name.strip_prefix("media").filter(|_| !nested) else {
                    let (message, hint) = if nested {
                        (
                            "`@media` cannot be inside another",
                            "use one with both conditions joined by `and`",
                        )
                    } else {
                        (
                            "only `@media` exists here",
                            "for example `@media (max-width: sm) { … }`",
                        )
                    };
                    self.problem(head, message, hint);
                    self.skip_block();
                    continue;
                };
                let query = Span::new(head.end() - query.trim_start().len(), head.end());
                self.pos += 1;
                let items_inside = self.rules(true);
                items.push(Item::Media {
                    query,
                    items: items_inside,
                    span: Span::new(head.start(), self.pos),
                });
                continue;
            }
            let mut selectors = Vec::new();
            let mut at = head.start();
            for piece in text.split(',') {
                let trimmed = piece.trim();
                let from = at + (piece.len() - piece.trim_start().len());
                selectors.push(Span::new(from, from + trimmed.len()));
                at += piece.len() + 1;
            }
            self.pos += 1;
            let body = self.declarations(head);
            items.push(Item::Rule {
                selectors,
                body,
                span: Span::new(head.start(), self.pos),
            });
        }
    }

    /// What a rule sets, up to its `}`.
    fn declarations(&mut self, head: Span) -> Vec<Item> {
        let mut items = Vec::new();
        loop {
            self.space();
            if self.rest().is_empty() {
                self.problem(head, "this style is never closed", "add `}`");
                return items;
            }
            if let Some(comment) = self.comment() {
                items.push(comment);
                continue;
            }
            match self.rest().as_bytes()[0] {
                b'}' => {
                    self.pos += 1;
                    return items;
                }
                b';' => {
                    self.pos += 1;
                    continue;
                }
                _ => {}
            }
            let start = self.pos;
            let line = self.until(&[';', '{', '}']);
            if self.rest().starts_with('{') {
                self.problem(
                    line,
                    "a style cannot have others inside",
                    "write it apart: `name:hover { … }`",
                );
                self.skip_block();
                continue;
            }
            if !line.slice(self.text).contains(':') {
                self.problem(line, "a property needs a value", "write `property: value;`");
                continue;
            }
            self.pos = start;
            let property = self.until(&[':']);
            self.pos += 1;
            let value = self.until(&[';', '}']);
            if let Some(extra) = value.slice(self.text).find(':') {
                let end = self.text[value.start()..value.start() + extra]
                    .rfind('\n')
                    .map_or(value.end(), |at| value.start() + at);
                self.problem(
                    Span::new(value.start(), end),
                    "a `;` is missing after this value",
                    "write `property: value;`",
                );
                continue;
            }
            items.push(Item::Declaration { property, value });
        }
    }
}

/// What a piece of a `[style]` is, for editors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lexeme {
    /// The name of a style.
    Name,
    /// `:hover`, `@media`.
    Keyword,
    Property,
    Value,
    Number,
    Punctuation,
    Comment,
}

/// Classifies the text of a `[style]`, also when it is half written.
pub(crate) fn lex(text: &str, mut push: impl FnMut(Lexeme, usize, usize)) {
    let bytes = text.as_bytes();
    let (mut at, mut in_rule, mut value, mut media) = (0, false, false, false);
    while at < bytes.len() {
        let start = at;
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = text[at + 2..].find("*/").map_or(bytes.len(), |end| at + end + 4);
                push(Lexeme::Comment, start, at);
            }
            b'{' => {
                // The one of `@media` has styles inside, not properties.
                in_rule = !media;
                (value, media) = (false, false);
                at += 1;
                push(Lexeme::Punctuation, start, at);
            }
            b'}' => {
                (in_rule, value, media) = (false, false, false);
                at += 1;
                push(Lexeme::Punctuation, start, at);
            }
            b';' => {
                value = false;
                at += 1;
                push(Lexeme::Punctuation, start, at);
            }
            b':' if in_rule || media => {
                value = true;
                at += 1;
                push(Lexeme::Punctuation, start, at);
            }
            b'(' | b')' | b',' | b'/' => {
                if bytes[at] == b')' && media {
                    value = false;
                }
                at += 1;
                push(Lexeme::Punctuation, start, at);
            }
            c if c.is_ascii_alphanumeric() || matches!(c, b':' | b'@' | b'#' | b'-' | b'.' | b'_') => {
                at += 1;
                while bytes
                    .get(at)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_' | b'%'))
                {
                    at += 1;
                }
                let kind = match c {
                    b'@' => {
                        media = true;
                        Lexeme::Keyword
                    }
                    b':' => Lexeme::Keyword,
                    c if value && (c.is_ascii_digit() || matches!(c, b'-' | b'.')) => Lexeme::Number,
                    _ if value => Lexeme::Value,
                    _ if media && &text[start..at] == "and" => Lexeme::Keyword,
                    _ if in_rule || media => Lexeme::Property,
                    _ => Lexeme::Name,
                };
                push(kind, start, at);
            }
            _ => at += 1,
        }
    }
}

/// The name of a style: lowercase letters, digits and `-`, from a letter.
pub(crate) fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.len() <= 64
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_'))
}

/// The styles of a source, as its `[style]`s are read.
pub(super) struct Sheet {
    /// It is a library: the app wrote it.
    trusted: bool,
    names: BTreeMap<String, usize>,
    list: Vec<Named>,
}

/// A style, where it is first written and its rules.
type Named = (String, Span, Vec<Rule>);

impl Sheet {
    pub fn new(trusted: bool) -> Self {
        Self {
            trusted,
            names: BTreeMap::new(),
            list: Vec::new(),
        }
    }

    pub fn finish(self) -> Vec<Style> {
        let style = |(name, span, rules): Named| Style {
            key: format!("{name}-{}", digest(&serde_json::to_string(&rules).unwrap_or_default())),
            name,
            rules,
            span,
        };
        self.list.into_iter().map(style).collect()
    }

    /// Reads a `[style]` that starts at `offset` in the source.
    pub fn read(&mut self, text: &str, offset: usize, diags: &mut Vec<Diagnostic>) {
        let (items, problems) = read(text);
        let mut report = Report { offset, diags };
        for problem in problems {
            report.error(problem.span, problem.message, problem.hint);
        }
        self.items(&items, text, &Rule::default(), &mut report);
    }

    fn items(&mut self, items: &[Item], text: &str, when: &Rule, report: &mut Report<'_>) {
        for item in items {
            match item {
                Item::Media { query, items, .. } => {
                    if let Some(when) = media(text, *query, report) {
                        self.items(items, text, &when, report);
                    }
                }
                Item::Rule { selectors, body, .. } => {
                    let set = self.set(body, text, report);
                    for selector in selectors {
                        if let Some((name, state)) = selector_of(text, *selector, report) {
                            let rule = Rule {
                                state,
                                set: set.clone(),
                                ..when.clone()
                            };
                            self.add(name, rule, *selector, report);
                        }
                    }
                }
                Item::Comment(_) | Item::Declaration { .. } => {}
            }
        }
    }

    fn add(&mut self, name: &str, rule: Rule, span: Span, report: &mut Report<'_>) {
        let index = match self.names.get(name) {
            Some(index) => *index,
            None if self.list.len() == MAX_NAMES => {
                report.error(
                    span,
                    format!("a source can only define {MAX_NAMES} styles"),
                    "remove those that are not used",
                );
                return;
            }
            None => {
                self.names.insert(name.to_owned(), self.list.len());
                self.list.push((name.to_owned(), report.at(span), Vec::new()));
                self.list.len() - 1
            }
        };
        let rules = &mut self.list[index].2;
        match rules.last_mut() {
            // Same condition: one rule.
            Some(last)
                if last.state == rule.state && last.min_width == rule.min_width && last.max_width == rule.max_width =>
            {
                for (property, value) in rule.set.0 {
                    last.set.insert(property, value);
                }
            }
            _ => rules.push(rule),
        }
    }

    fn set(&self, body: &[Item], text: &str, report: &mut Report<'_>) -> Set {
        let mut set = Set::default();
        for item in body {
            let Item::Declaration {
                property: name_span,
                value: value_span,
            } = item
            else {
                continue;
            };
            let (name, value) = (name_span.slice(text), value_span.slice(text));
            let Some(property) = value::property(name) else {
                let hint = missing(name)
                    .map(str::to_owned)
                    .or_else(|| did_you_mean(name, value::PROPERTIES.iter().map(|property| property.name)))
                    .unwrap_or_else(|| "styles have the properties that every platform can draw".to_owned());
                report.error(*name_span, format!("there is no property `{name}`"), hint);
                continue;
            };
            let Some(list) = property.read(value) else {
                let hint = if value.contains("!important") {
                    "`!important` is not needed: the last style of `style=` wins".to_owned()
                } else if name == "color" && value == "inherit" {
                    "use `currentColor`: the color around".to_owned()
                } else if let Some(word) = value
                    .strip_prefix("flex-")
                    .filter(|word| property.words().contains(word))
                {
                    format!("did you mean `{word}`?")
                } else {
                    did_you_mean(value, property.words()).unwrap_or_else(|| property.example())
                };
                report.error(*value_span, format!("`{value}` is not a valid `{name}`"), hint);
                continue;
            };
            if !self.trusted
                && let Some(what) = list.iter().find_map(|(name, value)| reaches_out(name, value))
            {
                report.push(
                    Diagnostic::error(
                        codes::STYLE_IN_DOCUMENT,
                        report.at(Span::new(name_span.start(), value_span.end())),
                        format!("only the styles of component libraries can use {what}: here it is ignored"),
                    )
                    .with_hint("it could cover the page around; move the style to a source of the `components` option"),
                );
                continue;
            }
            for (name, value) in list {
                set.insert(name, value);
            }
        }
        set
    }
}

/// The name and the state of `name:hover`.
fn selector_of<'t>(text: &'t str, span: Span, report: &mut Report<'_>) -> Option<(&'t str, Option<State>)> {
    let selector = span.slice(text);
    let (name, state) = match selector.split_once(':') {
        Some((name, state)) => (name, Some(state)),
        None => (selector, None),
    };
    if !valid_name(name) {
        let hint = match name.strip_prefix('.') {
            Some(name) if valid_name(name) => format!("write `{name}`, without the dot"),
            _ if name.contains([' ', '>']) => {
                "a style is only for the element that has it in `style=`: give one to each".to_owned()
            }
            _ => "use lowercase letters, digits, `-` and `_`, such as `match-row`".to_owned(),
        };
        report.error(span, format!("`{name}` is not a valid style name"), hint);
        return None;
    }
    let Some(state) = state else {
        return Some((name, None));
    };
    let names = State::ALL.map(|(name, _)| name);
    let found = State::ALL.iter().find(|(name, _)| *name == state);
    if found.is_none() {
        let hint = did_you_mean(state, names).unwrap_or_else(|| format!("use one of: {}", names.join(", ")));
        report.error(span, format!("there is no `:{state}`"), hint);
    }
    found.map(|(_, state)| (name, Some(*state)))
}

/// What to use instead of a property that CSS has and styles do not.
fn missing(name: &str) -> Option<&'static str> {
    Some(match name {
        "float" | "clear" => "use `display: flex`",
        "background-image" => "use an `[img]` or a `background` color",
        "font" => "use `font-size`, `font-weight` and `line-height`",
        "animation" => "only `transition` exists",
        "content" => "write it as text",
        "visibility" => "use `display: none` or `opacity: 0`",
        "box-sizing" => "it is always `border-box`: a size includes its padding and border",
        "order" => "write the elements in the order they show",
        name if name.starts_with("--") => "use the colors and spaces of the theme",
        _ => return None,
    })
}

/// The condition of `@media`: `(max-width: sm)`, or two joined by `and`.
fn media(text: &str, query: Span, report: &mut Report<'_>) -> Option<Rule> {
    let mut rule = Rule::default();
    for condition in query.slice(text).split(" and ") {
        let parsed = condition
            .trim()
            .strip_prefix('(')
            .and_then(|condition| condition.strip_suffix(')'))
            .and_then(|condition| condition.split_once(':'))
            .and_then(|(name, width)| {
                let width = width.trim();
                let pixels = SCREENS
                    .iter()
                    .find(|(name, _)| *name == width)
                    .map(|(_, pixels)| *pixels)
                    .or_else(|| match width.strip_suffix("rem") {
                        Some(n) => value::number(n).map(|n| n * 16.0),
                        None => value::number(width.strip_suffix("px")?),
                    })
                    .filter(|pixels| *pixels > 0.0)?;
                Some((name.trim(), pixels))
            });
        match parsed {
            Some(("min-width", pixels)) if rule.min_width.is_none() => rule.min_width = Some(pixels),
            Some(("max-width", pixels)) if rule.max_width.is_none() => rule.max_width = Some(pixels),
            _ => {
                let names: Vec<&str> = SCREENS.iter().map(|(name, _)| *name).collect();
                report.error(
                    query,
                    format!("`{}` is not a valid `@media`", query.slice(text)),
                    format!(
                        "use `(max-width: sm)` or `(min-width: 600px)`; the names are {}",
                        names.join(", ")
                    ),
                );
                return None;
            }
        }
    }
    Some(rule)
}

struct Report<'d> {
    offset: usize,
    diags: &'d mut Vec<Diagnostic>,
}

impl Report<'_> {
    fn at(&self, span: Span) -> Span {
        Span::new(span.start() + self.offset, span.end() + self.offset)
    }

    fn push(&mut self, diag: Diagnostic) {
        self.diags.push(diag);
    }

    fn error(&mut self, span: Span, message: impl Into<String>, hint: impl Into<String>) {
        let span = self.at(span);
        self.push(Diagnostic::error(codes::INVALID_STYLE, span, message).with_hint(hint));
    }
}
