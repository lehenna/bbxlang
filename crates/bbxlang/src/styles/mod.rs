//! Styles: `[style] match-row { display: flex; gap: md } [/style]`, used with
//! `[box style="match-row"]`.
//!
//! The names and the syntax are those of CSS, without what ties it to a
//! browser: no selectors, only names; a closed list of properties; values with
//! types. A renderer never sees text to interpret: shorthands are split
//! (`padding` is four), tokens of the theme are apart from lengths, and colors are
//! one of the theme or their components.
//!
//! A style is only seen from the source it is written in, except those of the
//! libraries, which every source sees. Several apply in the order they are
//! given: the last one that sets a property wins.

mod color;
mod hash;
mod parse;
mod value;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::Serialize;
use serde::ser::SerializeMap;

use crate::ast::{AttrValue, Document, Element, Node, Part};
use crate::components::Library;
use crate::diagnostics::{Diagnostic, codes};
use crate::eval::Scope;
use crate::source::Span;

pub use color::{Base, Paint};
#[doc(hidden)]
pub use hash::digest;
#[cfg(feature = "check")]
pub(crate) use parse::valid_name;
#[cfg(feature = "fmt")]
pub(crate) use parse::{Item, items};
pub(crate) use parse::{Lexeme, lex};
pub use value::{Length, Line, PROPERTIES, Property, Repeat, Shadow, Track, Transform, Transition, Unit, Value};

/// How many styles an element can have.
pub const MAX_STYLES: usize = 4;

/// Widths of `@media`: tokens of the theme (`screen`), in pixels.
pub const SCREENS: &[(&str, f64)] = &[("sm", 640.0), ("md", 768.0), ("lg", 1024.0), ("xl", 1280.0)];

/// A style: what its rules set, in the order they were written.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub name: String,
    /// Its name and a hash of its rules: the same in any document, and different
    /// for a different style with its name.
    pub key: String,
    pub rules: Vec<Rule>,
    /// Where it is first written, in its source.
    pub(crate) span: Span,
}

/// What a style sets, always or only sometimes.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    /// Only in windows at least this wide, in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_width: Option<f64>,
    /// Only in windows at most this wide, in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,
    /// Properties, without shorthands and each once.
    pub set: Set,
}

/// Properties and their values. Serializes as a JSON object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Set(pub Vec<(&'static str, Value)>);

impl Set {
    pub fn get(&self, property: &str) -> Option<&Value> {
        self.0
            .iter()
            .find(|(name, _)| *name == property)
            .map(|(_, value)| value)
    }

    fn insert(&mut self, property: &'static str, value: Value) {
        // The last one wins, in its place.
        self.0.retain(|(name, _)| *name != property);
        self.0.push((property, value));
    }
}

impl Serialize for Set {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, value)| (name, value)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// The pointer is on it. Where there is no pointer, never.
    Hover,
    /// It, or something in it, has the focus.
    Focus,
    /// It is being pressed.
    Active,
    Disabled,
    /// A checkbox or a radio that is chosen.
    Checked,
}

impl State {
    pub const ALL: [(&'static str, State); 5] = [
        ("hover", State::Hover),
        ("focus", State::Focus),
        ("active", State::Active),
        ("disabled", State::Disabled),
        ("checked", State::Checked),
    ];
}

/// Every style that a template can use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Styles {
    list: Vec<Style>,
    /// Name → style, for each source: the document, then each library.
    scopes: Vec<BTreeMap<String, u32>>,
}

impl Styles {
    pub const fn new() -> Self {
        Self {
            list: Vec::new(),
            scopes: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Style> {
        self.list.iter()
    }

    pub fn get(&self, key: &str) -> Option<&Style> {
        self.list.iter().find(|style| style.key == key)
    }

    fn find(&self, source: u32, name: &str) -> Option<u32> {
        let own = self.scopes.get(source as usize)?;
        own.get(name)
            .or_else(|| self.scopes.iter().skip(1).find_map(|scope| scope.get(name)))
            .copied()
    }

    /// The style that a source gets with a name.
    #[cfg(feature = "check")]
    pub(crate) fn named(&self, source: u32, name: &str) -> Option<&Style> {
        self.find(source, name).map(|style| &self.list[style as usize])
    }

    /// Those defined in the document.
    #[cfg(feature = "lint")]
    pub(crate) fn of_document(&self) -> impl Iterator<Item = &Style> {
        self.scopes
            .first()
            .into_iter()
            .flat_map(|scope| scope.values())
            .map(|style| &self.list[*style as usize])
    }

    /// The names that a source can use.
    pub fn names(&self, source: u32) -> impl Iterator<Item = &str> {
        self.scopes
            .iter()
            .enumerate()
            .filter(move |(i, _)| *i > 0 || source == 0)
            .flat_map(|(_, scope)| scope.keys().map(String::as_str))
    }

    /// The keys of the styles of an element, separated by spaces.
    pub(crate) fn keys<'a>(&'a self, element: &'a Element, scope: &Scope<'a>) -> Option<Cow<'a, str>> {
        let names = &element.style.as_ref()?.names;
        let mut found = names.iter().filter_map(|name| match name {
            Name::Known(style) => Some(*style),
            Name::Unknown => None,
            Name::Data(parts) => {
                let mut text = String::new();
                scope.text(parts, &mut text);
                self.find(element.style.as_ref()?.source, text.trim())
            }
        });
        let first = &*self.list[found.next()? as usize].key;
        let mut all = Cow::Borrowed(first);
        for style in found {
            let all = all.to_mut();
            all.push(' ');
            all.push_str(&self.list[style as usize].key);
        }
        Some(all)
    }

    /// Marks the styles that an element can have with any data, at the places
    /// that each can have among them.
    fn uses(&self, element: &Element, uses: &mut Uses) {
        let Some(usage) = &element.style else {
            return;
        };
        let (mut first, mut last) = (0, 0);
        for name in &usage.names {
            let places: u8 = (first..=last).map(|place: usize| 1 << place).sum();
            let mut add = |style: u32| uses.places[style as usize] |= places;
            match name {
                Name::Unknown => continue,
                Name::Known(style) => {
                    add(*style);
                    first += 1;
                }
                Name::Data(parts) => {
                    let text = |part: Option<&Part>| match part {
                        Some(Part::Text { value }) => value.clone(),
                        _ => String::new(),
                    };
                    let (start, end) = (text(parts.first()), text(parts.last()));
                    // Many elements ask for the same.
                    if uses.seen.insert((usage.source, places, start.clone(), end.clone())) {
                        self.names(usage.source)
                            .filter(|name| name.starts_with(&start) && name.ends_with(&end))
                            .filter_map(|name| self.find(usage.source, name))
                            .for_each(&mut add);
                    }
                }
            }
            last += 1;
        }
    }

    /// Every style that some nodes can use, with the places it can have among
    /// the styles of an element.
    pub(crate) fn used<'n>(&self, lists: impl Iterator<Item = &'n [Node]>) -> Vec<(&Style, u8)> {
        let mut uses = Uses {
            places: vec![0; self.list.len()],
            seen: BTreeSet::new(),
        };
        for nodes in lists {
            crate::ast::walk(nodes, &mut |node| {
                if let Node::Element(element) = node {
                    self.uses(element, &mut uses);
                }
            });
        }
        self.list
            .iter()
            .zip(uses.places)
            .flat_map(|(style, places)| {
                (0..MAX_STYLES as u8)
                    .filter(move |place| places & (1 << place) != 0)
                    .map(move |place| (style, place))
            })
            .collect()
    }
}

/// The styles that some elements can have.
struct Uses {
    /// For each style, a bit for each place.
    places: Vec<u8>,
    /// What depends on data and was already looked for: source, places, and
    /// how the name starts and ends.
    seen: BTreeSet<(u32, u8, String, String)>,
}

/// `{ "match-row-1k2j3h": [{ "set": { "display": "flex" } }] }`, the styles of
/// some keys.
pub(crate) struct Table<'t>(pub Vec<&'t Style>);

impl Serialize for Table<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for style in &self.0 {
            map.serialize_entry(&style.key, &style.rules)?;
        }
        map.end()
    }
}

/// `style=` of an element, with its names found.
#[derive(Clone, Debug)]
pub struct Usage {
    names: Vec<Name>,
    /// Where it is written: 0 is the document, `i + 1` the library `i`.
    source: u32,
}

#[derive(Clone, Debug)]
enum Name {
    Known(u32),
    Unknown,
    /// Depends on data: one name at most.
    Data(Vec<Part>),
}

/// The names of `style=`, each as its parts.
pub(crate) fn split(value: &AttrValue) -> Vec<Vec<Part>> {
    let parts = match value {
        AttrValue::Flag => return Vec::new(),
        AttrValue::Text { value, .. } => {
            return value
                .split_ascii_whitespace()
                .map(|name| vec![Part::Text { value: name.to_owned() }])
                .collect();
        }
        AttrValue::Expr { expr } => return vec![vec![Part::Expr { expr: expr.clone() }]],
        AttrValue::Template { parts } => parts,
    };
    let mut names: Vec<Vec<Part>> = vec![Vec::new()];
    for part in parts {
        match part {
            Part::Text { value } => {
                for (i, piece) in value.split(|c: char| c.is_ascii_whitespace()).enumerate() {
                    if i > 0 {
                        names.push(Vec::new());
                    }
                    if let Some(name) = names.last_mut()
                        && !piece.is_empty()
                    {
                        name.push(Part::Text {
                            value: piece.to_owned(),
                        });
                    }
                }
            }
            Part::Expr { .. } => {
                if let Some(name) = names.last_mut() {
                    name.push(part.clone());
                }
            }
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

fn is_style(element: &Element) -> bool {
    element.component.is_some_and(|component| component.name == "style")
}

/// The text of a `[style]`, and where it starts.
fn text(element: &Element) -> Option<(&str, usize)> {
    match element.children.first()? {
        Node::Text { value, span } => Some((value, span.start())),
        _ => None,
    }
}

/// The styles of a source of the app, in the order they are written.
pub(crate) fn read_library(source: &str, diags: &mut Vec<Diagnostic>) -> Vec<Style> {
    let mut sheet = parse::Sheet::new(true);
    for node in &crate::syntax::parser::parse(source).document.children {
        if let Node::Element(element) = node
            && is_style(element)
            && let Some((text, start)) = text(element)
        {
            sheet.read(text, start, diags);
        }
    }
    sheet.finish()
}

/// Reads the `[style]`s of the document and its libraries, and finds the styles
/// of every `style=`. Diagnostics of a library have its `file`.
pub fn link(document: &mut Document, libraries: &mut [Library]) -> (Styles, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let mut styles = Styles::new();
    for source in 0..=libraries.len() {
        let (nodes, file) = match source {
            0 => (&document.children, None),
            i => (&libraries[i - 1].document.children, Some(&libraries[i - 1].file)),
        };
        let mut local = Vec::new();
        let mut sheet = parse::Sheet::new(source > 0);
        for node in nodes {
            match node {
                Node::Element(element) if is_style(element) => {
                    if let Some((text, start)) = text(element) {
                        sheet.read(text, start, &mut local);
                    }
                }
                node => crate::ast::walk(std::slice::from_ref(node), &mut |node| {
                    if let Node::Element(element) = node
                        && is_style(element)
                    {
                        local.push(
                            Diagnostic::error(
                                codes::INVALID_STYLE,
                                element.name_span,
                                "`[style]` goes at the top level of the document",
                            )
                            .with_hint("move it out of the tags around it"),
                        );
                    }
                }),
            }
        }
        let mut scope = BTreeMap::new();
        for style in sheet.finish() {
            scope.insert(style.name.clone(), styles.list.len() as u32);
            styles.list.push(style);
        }
        styles.scopes.push(scope);
        for diag in &mut local {
            diag.file = file.cloned();
        }
        diags.extend(local);
    }
    if styles.is_empty() {
        return (Styles::new(), diags);
    }
    for source in 0..=libraries.len() {
        let nodes = match source {
            0 => &mut document.children,
            i => &mut libraries[i - 1].document.children,
        };
        crate::components::each_element_mut(nodes, &mut |element| {
            let Some(attr) = element.attrs.iter().rev().find(|attr| attr.name == "style") else {
                return;
            };
            if element.component.is_none() {
                return;
            }
            let names = split(&attr.value)
                .into_iter()
                .take(MAX_STYLES)
                .map(|parts| match parts.as_slice() {
                    [Part::Text { value }] => styles.find(source as u32, value).map_or(Name::Unknown, Name::Known),
                    _ => Name::Data(parts),
                })
                .collect();
            element.style = Some(Arc::new(Usage {
                names,
                source: source as u32,
            }));
        });
    }
    (styles, diags)
}
