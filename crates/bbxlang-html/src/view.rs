//! The web view: HTML as nodes, for frameworks that own the page.
//!
//! There is one writer. The view reads the HTML it writes, so both outputs
//! are always the same markup: our HTML is a closed grammar (every value is
//! escaped, every tag is closed), and [`scan`] is all it takes to read it.
//! What the app draws goes in it as `<bbx-use N>…</bbx-use>`, which no value
//! can write.
//!
//! Only what needs a node becomes one: a subtree without components of the
//! app, fields or pieces with state stays as HTML inside its parent.
//!
//! Frameworks build the DOM they are told to, while the HTML parser closes a
//! `<p>` when a `<div>` starts: such nesting breaks hydration, so the view
//! changes the tag that causes it.

use std::borrow::Cow;

use bbxlang::{Element, Host, Tree};
use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::escape::escape_into;
use crate::site::Site;
use crate::writer::{self, Writer};

/// Changes when the shape of a [`View`] changes in a breaking way.
pub const VIEW_VERSION: u32 = 1;

/// Options of [`crate::render_view`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ViewOptions {
    /// What the app draws: host components, by name, and official ones
    /// (`field`, `audio`). A host that is not here shows its fallback.
    pub keep: Vec<String>,
    pub links: Links,
    /// Whether the app already has the CSS of the styles ([`crate::css`]) in
    /// its page: the view goes without it.
    pub without_css: bool,
}

/// How links are in the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Links {
    /// Part of the HTML around them: listen to clicks on the container.
    #[default]
    Html,
    /// Always a node, to draw them with the link of a router.
    Component,
}

/// A document evaluated against data, for a web framework.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    pub version: u32,
    /// The CSS of its `[style]`s, when it has some.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub css: Option<Css>,
    #[serde(flatten)]
    pub content: Content,
}

/// The CSS of the styles that a document can use, the same with any data.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Css {
    /// The same for the same text: to have it once in a page.
    pub key: String,
    pub text: String,
}

impl Css {
    /// `None` when there are no styles.
    pub fn new(text: String) -> Option<Self> {
        (!text.is_empty()).then(|| Self {
            key: bbxlang::styles::digest(&text),
            text,
        })
    }
}

/// What a view shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Content {
    /// Nothing in it needs a node.
    Html(String),
    Children(Vec<ViewNode>),
}

/// A node of a [`View`].
#[derive(Clone, Debug, PartialEq)]
pub enum ViewNode {
    /// Text, not escaped. A string.
    Text(String),
    /// `[tag, attrs | 0, ...children]`, with its key in `attrs.key`.
    Element {
        tag: Cow<'static, str>,
        attrs: Attrs,
        key: Option<String>,
        children: Vec<ViewNode>,
    },
    /// `{ html, tag, attrs?, key? }`: an element whose content is HTML.
    Html {
        tag: Cow<'static, str>,
        attrs: Attrs,
        key: Option<String>,
        html: String,
    },
    /// `{ use, props?, attrs?, key?, children? }`: drawn by the app.
    Use(Use),
}

/// A component the app draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Use {
    pub name: String,
    /// Valid props only, by their types.
    pub props: Map<String, Value>,
    /// What the first tag of an official component would have.
    pub attrs: Attrs,
    pub key: Option<String>,
    pub children: Vec<ViewNode>,
}

/// HTML attributes, not escaped. Without a value (`disabled`), `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attrs(pub Vec<(String, Option<String>)>);

impl Attrs {
    pub fn get(&self, name: &str) -> Option<&str> {
        let (_, value) = self.0.iter().find(|(key, _)| key == name)?;
        Some(value.as_deref().unwrap_or_default())
    }

    fn entries<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
        for (name, value) in &self.0 {
            match value {
                Some(value) => map.serialize_entry(name, value)?,
                None => map.serialize_entry(name, &true)?,
            }
        }
        Ok(())
    }

    /// The attributes of an opening tag, after its name.
    fn parse(mut text: &str) -> Self {
        let mut attrs = Vec::new();
        loop {
            text = text.trim_start_matches([' ', '/']);
            if text.is_empty() {
                return Self(attrs);
            }
            let end = text.find(['=', ' ', '/']).unwrap_or(text.len());
            let name = text[..end].to_owned();
            text = &text[end..];
            let Some(value) = text.strip_prefix("=\"") else {
                attrs.push((name, None));
                continue;
            };
            let end = value.find('"').unwrap_or(value.len());
            attrs.push((name, Some(unescape(&value[..end]))));
            text = value.get(end + 1..).unwrap_or_default();
        }
    }

    fn add_class(&mut self, class: &str) {
        match self.0.iter_mut().find(|(name, _)| name == "class") {
            Some((_, Some(classes))) => {
                classes.insert(0, ' ');
                classes.insert_str(0, class);
            }
            _ => self.0.insert(0, ("class".to_owned(), Some(class.to_owned()))),
        }
    }
}

impl Serialize for Attrs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        self.entries(&mut map)?;
        map.end()
    }
}

/// The attributes of an element, with its key.
struct Keyed<'v>(&'v Attrs, Option<&'v str>);

impl Serialize for Keyed<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        if let Some(key) = self.1 {
            map.serialize_entry("key", key)?;
        }
        self.0.entries(&mut map)?;
        map.end()
    }
}

impl Serialize for ViewNode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            ViewNode::Text(text) => serializer.serialize_str(text),
            ViewNode::Element {
                tag,
                attrs,
                key,
                children,
            } => {
                let mut seq = serializer.serialize_seq(None)?;
                seq.serialize_element(tag)?;
                if attrs.0.is_empty() && key.is_none() {
                    seq.serialize_element(&0)?;
                } else {
                    seq.serialize_element(&Keyed(attrs, key.as_deref()))?;
                }
                for child in children {
                    seq.serialize_element(child)?;
                }
                seq.end()
            }
            ViewNode::Html { tag, attrs, key, html } => {
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("tag", tag)?;
                if !attrs.0.is_empty() {
                    map.serialize_entry("attrs", attrs)?;
                }
                if let Some(key) = key {
                    map.serialize_entry("key", key)?;
                }
                map.serialize_entry("html", html)?;
                map.end()
            }
            ViewNode::Use(component) => {
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("use", &component.name)?;
                if !component.props.is_empty() {
                    map.serialize_entry("props", &component.props)?;
                }
                if !component.attrs.0.is_empty() {
                    map.serialize_entry("attrs", &component.attrs)?;
                }
                if let Some(key) = &component.key {
                    map.serialize_entry("key", key)?;
                }
                if !component.children.is_empty() {
                    map.serialize_entry("children", &component.children)?;
                }
                map.end()
            }
        }
    }
}

impl View {
    /// Its HTML. What the app draws shows its children.
    pub fn to_html(&self) -> String {
        match &self.content {
            Content::Html(html) => html.clone(),
            Content::Children(nodes) => {
                let mut out = String::new();
                write_nodes(nodes, &mut out);
                out
            }
        }
    }
}

fn write_nodes(nodes: &[ViewNode], out: &mut String) {
    for node in nodes {
        match node {
            ViewNode::Text(text) => escape_into(out, text),
            ViewNode::Element {
                tag, attrs, children, ..
            } => {
                write_open(tag, attrs, out);
                if !void(tag) {
                    write_nodes(children, out);
                    write_close(tag, out);
                }
            }
            ViewNode::Html { tag, attrs, html, .. } => {
                write_open(tag, attrs, out);
                out.push_str(html);
                write_close(tag, out);
            }
            ViewNode::Use(component) => write_nodes(&component.children, out),
        }
    }
}

fn write_open(tag: &str, attrs: &Attrs, out: &mut String) {
    out.push('<');
    out.push_str(tag);
    for (name, value) in &attrs.0 {
        out.push(' ');
        out.push_str(name);
        if let Some(value) = value {
            out.push_str("=\"");
            escape_into(out, value);
            out.push('"');
        }
    }
    out.push('>');
}

fn write_close(tag: &str, out: &mut String) {
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

/// What the writer notes for the view besides the HTML.
#[derive(Debug, Default)]
pub struct Recorder {
    keep: Vec<String>,
    /// Where elements start in the HTML → their key, in order.
    keys: Vec<(usize, String)>,
    /// The components of the app, by the number in their `<bbx-use N>`.
    uses: Vec<Use>,
}

impl Recorder {
    pub fn keeps(&self, name: &str) -> bool {
        self.keep.iter().any(|kept| kept == name)
    }

    pub fn key(&mut self, at: usize, key: Option<&str>) {
        if let Some(key) = key {
            self.keys.push((at, key.to_owned()));
        }
    }

    pub fn host(&mut self, host: &Host<'_, '_>, out: &mut String) {
        let props = host
            .props
            .iter()
            .map(|(name, value)| (name.to_owned(), value.clone()))
            .collect();
        self.open(host.name, host.key(), props, Attrs::default(), out);
    }

    /// `html`: what the writer opens it with.
    pub fn element(&mut self, element: &Element<'_, '_>, site: &Site, html: &str, out: &mut String) {
        let props = element
            .props
            .iter()
            // Its classes are in `attrs`; the keys mean nothing to the app.
            .filter(|(name, _)| *name != "style")
            .map(|(name, value)| {
                let mut value = serde_json::to_value(value).unwrap_or_default();
                site.prop(element.name, name, &mut value);
                (name.to_owned(), value)
            })
            .collect();
        self.open(element.name, element.key(), props, first_attrs(html), out);
    }

    /// A part of an element that the app draws, such as its icon.
    pub fn part(&mut self, name: &str, props: Map<String, Value>, html: &str, out: &mut String) {
        self.open(name, None, props, first_attrs(html), out);
        Self::close(out);
    }

    /// Forgets the keys of what was written from `start`, and is not any more.
    pub fn forget(&mut self, start: usize) {
        while self.keys.last().is_some_and(|(at, _)| *at >= start) {
            self.keys.pop();
        }
    }

    fn open(&mut self, name: &str, key: Option<&str>, props: Map<String, Value>, attrs: Attrs, out: &mut String) {
        out.push_str("<bbx-use ");
        out.push_str(&self.uses.len().to_string());
        out.push('>');
        self.uses.push(Use {
            name: name.to_owned(),
            props,
            attrs,
            key: key.map(str::to_owned),
            children: Vec::new(),
        });
    }

    pub fn close(out: &mut String) {
        out.push_str("</bbx-use>");
    }
}

/// The attributes of the first tag.
fn first_attrs(html: &str) -> Attrs {
    match html.strip_prefix('<').and_then(|html| html.split_once('>')) {
        Some((tag, _)) => Attrs::parse(tag.split_once(' ').map_or("", |(_, attrs)| attrs)),
        None => Attrs::default(),
    }
}

pub fn build(tree: &Tree<'_>, writer: &Writer, options: &ViewOptions, capacity: usize) -> View {
    let mut recorder = Recorder {
        keep: options.keep.clone(),
        ..Recorder::default()
    };
    let mut html = String::with_capacity(capacity);
    writer::write_view(tree, writer, &mut recorder, &mut html);
    let scan = scan(&html, options.links);
    let mut reader = Reader {
        html: &html,
        tags: &scan.tags,
        keys: &recorder.keys,
        uses: &mut recorder.uses,
    };
    let content = if scan.live {
        Content::Children(reader.nodes(0..scan.tags.len(), 0, html.len(), ""))
    } else if scan.dirty {
        let nodes = reader.nodes(0..scan.tags.len(), 0, html.len(), "");
        let mut out = String::with_capacity(html.len());
        write_nodes(&nodes, &mut out);
        Content::Html(out)
    } else {
        Content::Html(html)
    };
    View {
        version: VIEW_VERSION,
        css: None,
        content,
    }
}

/// An element of the HTML, by its positions in it.
#[derive(Debug)]
struct Tag<'h> {
    name: &'h str,
    /// The name it needs where it is, when it cannot be there with its own.
    renamed: Option<&'static str>,
    /// Of `<`, of the end of the name, after `>`, of `</` and after it.
    start: usize,
    attrs: usize,
    inner: usize,
    close: usize,
    end: usize,
    /// The first tag after its descendants.
    next: usize,
    /// It needs to be a node.
    live: bool,
    /// So does something inside.
    inside: bool,
    /// Something inside is not as it should be shown.
    dirty: bool,
}

impl Tag<'_> {
    fn name(&self) -> &str {
        self.renamed.unwrap_or(self.name)
    }
}

/// The elements of a document, in order.
#[derive(Debug, Default)]
struct Scan<'h> {
    tags: Vec<Tag<'h>>,
    live: bool,
    dirty: bool,
}

/// Elements open around the one being read.
#[derive(Default)]
struct Open {
    stack: Vec<usize>,
    links: usize,
    buttons: usize,
    forms: usize,
}

impl Open {
    fn count(&mut self, name: &str) -> Option<&mut usize> {
        match name {
            "a" => Some(&mut self.links),
            "button" => Some(&mut self.buttons),
            "form" => Some(&mut self.forms),
            _ => None,
        }
    }
}

/// Reads the HTML of the writer: finds its elements, which of them need a
/// node and which cannot be where they are.
fn scan(html: &str, links: Links) -> Scan<'_> {
    let bytes = html.as_bytes();
    let mut scan = Scan::default();
    let mut open = Open::default();
    let mut at = 0;
    while let Some(offset) = memchr::memchr(b'<', &bytes[at..]) {
        let start = at + offset;
        // Text cannot be directly in a table.
        if start > at
            && let Some(&parent) = open.stack.last()
            && in_table(scan.tags[parent].name())
            && !html[at..start].trim().is_empty()
        {
            scan.tags[parent].dirty = true;
        }
        let Some(end) = memchr::memchr(b'>', &bytes[start..]).map(|end| start + end + 1) else {
            break;
        };
        at = end;
        if bytes[start + 1] == b'/' {
            close(&mut scan, &mut open, start, end);
            continue;
        }
        let inside = &html[start + 1..end - 1];
        let name = &inside[..inside.find([' ', '/']).unwrap_or(inside.len())];
        let attrs = &inside[name.len()..];
        let index = scan.tags.len();
        let renamed = nest(&mut scan.tags, &open, name);
        scan.tags.push(Tag {
            name,
            renamed,
            start,
            attrs: start + 1 + name.len(),
            inner: end,
            close: end,
            end,
            next: index + 1,
            live: live(name, attrs, links),
            // Frameworks set the chosen option from outside.
            inside: name == "select",
            dirty: false,
        });
        open.stack.push(index);
        if let Some(count) = open.count(renamed.unwrap_or(name)) {
            *count += 1;
        }
        if void(name) || attrs.ends_with('/') {
            close(&mut scan, &mut open, end, end);
        }
    }
    // Never happens with our HTML; without it, broken HTML would lose its end.
    while !open.stack.is_empty() {
        close(&mut scan, &mut open, html.len(), html.len());
    }
    scan
}

fn close(scan: &mut Scan<'_>, open: &mut Open, start: usize, end: usize) {
    let Some(index) = open.stack.pop() else { return };
    let next = scan.tags.len();
    let tag = &mut scan.tags[index];
    tag.close = start;
    tag.end = end;
    tag.next = next;
    if let Some(count) = open.count(tag.renamed.unwrap_or(tag.name)) {
        *count -= 1;
    }
    let (live, dirty) = (tag.live || tag.inside, tag.dirty || tag.renamed.is_some());
    if let Some(&parent) = open.stack.last() {
        scan.tags[parent].inside |= live;
        scan.tags[parent].dirty |= dirty;
    } else {
        scan.live |= live;
        scan.dirty |= dirty;
    }
}

fn void(name: &str) -> bool {
    matches!(name, "br" | "hr" | "img" | "input")
}

/// Elements with state in the browser, or that frameworks must know about.
/// (`method="dialog"` closes a dialog by itself. A value with such text has
/// its quotes escaped.)
fn live(name: &str, attrs: &str, links: Links) -> bool {
    match name {
        "bbx-use" | "details" | "input" | "select" | "textarea" | "video" | "audio" | "iframe" | "dialog" => true,
        "form" => !attrs.contains(" method=\"dialog\""),
        "time" => attrs.contains(" data-bbx-format=\"") || attrs.contains(" data-bbx-countdown"),
        "a" => links == Links::Component && attrs.contains(" href=\""),
        "div" => attrs.contains(" data-bbx-tabs") || attrs.contains(" data-bbx-panel=\""),
        "button" => attrs.contains(" data-bbx-tab=\""),
        _ => false,
    }
}

fn in_table(name: &str) -> bool {
    matches!(name, "table" | "thead" | "tbody" | "tr")
}

/// The elements missing between a part of a table and what is in it.
fn missing(parent: &str, child: &str) -> &'static [&'static str] {
    match (parent, child) {
        ("table", "caption" | "thead" | "tbody") | ("thead" | "tbody", "tr") | ("tr", "td" | "th") => &[],
        ("table", "tr") => &["tbody"],
        ("table", "td" | "th") => &["tbody", "tr"],
        ("thead" | "tbody", "td" | "th") => &["tr"],
        ("table", _) => &["tbody", "tr", "td"],
        ("thead" | "tbody", _) => &["tr", "td"],
        ("tr", _) => &["td"],
        _ => &[],
    }
}

/// Elements whose start closes an open `<p>`.
fn closes_p(name: &str) -> bool {
    matches!(
        name,
        "p" | "div"
            | "ul"
            | "ol"
            | "li"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "table"
            | "dl"
            | "dt"
            | "dd"
            | "blockquote"
            | "pre"
            | "article"
            | "section"
            | "header"
            | "footer"
            | "nav"
            | "details"
            | "summary"
            | "figure"
            | "figcaption"
            | "form"
            | "fieldset"
            | "dialog"
            | "hr"
    )
}

fn heading(name: &str) -> bool {
    matches!(name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}

/// The name an element needs to be where it is, when it is not its own.
/// Follows the rules of the HTML parser for the elements we write.
fn nest(tags: &mut [Tag<'_>], open: &Open, name: &str) -> Option<&'static str> {
    let parent = open.stack.last().copied();
    let around = parent.map_or("", |parent| tags[parent].name());
    let missing = if name == "bbx-use" {
        &[][..]
    } else {
        missing(around, name)
    };
    let renamed = match name {
        "caption" | "thead" | "tbody" | "tr" | "td" | "th" => {
            (!in_table(around) || missing.last() == Some(&"td")).then_some("div")
        }
        "a" => (open.links > 0).then_some("span"),
        "button" => (open.buttons > 0).then_some("span"),
        "form" => (open.forms > 0).then_some("div"),
        "li" => open
            .stack
            .iter()
            .rev()
            .map(|&i| tags[i].name())
            .find(|name| {
                !matches!(
                    *name,
                    "div"
                        | "p"
                        | "span"
                        | "strong"
                        | "em"
                        | "a"
                        | "u"
                        | "s"
                        | "sub"
                        | "sup"
                        | "mark"
                        | "kbd"
                        | "small"
                        | "code"
                        | "label"
                        | "time"
                        | "dialog"
                )
            })
            .is_some_and(|name| name == "li")
            .then_some("div"),
        _ if heading(name) && heading(around) => Some("div"),
        _ => None,
    };
    // The reader adds a `<tbody>` when it makes nodes; as HTML, the parser does.
    if !missing.is_empty()
        && missing != ["tbody"]
        && let Some(parent) = parent
    {
        tags[parent].dirty = true;
    }
    // Nobody knows what the app draws in it: it may be a block.
    if name == "bbx-use" || closes_p(renamed.unwrap_or(name)) {
        let paragraph = open
            .stack
            .iter()
            .rev()
            .take_while(|&&i| !matches!(tags[i].name(), "table" | "td" | "th" | "caption" | "button"))
            .find(|&&i| tags[i].name() == "p");
        if let Some(&i) = paragraph {
            tags[i].renamed = Some("div");
        }
    }
    renamed
}

/// Makes nodes of scanned HTML.
struct Reader<'h> {
    html: &'h str,
    tags: &'h [Tag<'h>],
    keys: &'h [(usize, String)],
    uses: &'h mut Vec<Use>,
}

impl Reader<'_> {
    /// The nodes of the HTML from `from` to `to`, whose elements are `range`,
    /// inside `parent`.
    fn nodes(&mut self, range: std::ops::Range<usize>, from: usize, to: usize, parent: &str) -> Vec<ViewNode> {
        let mut list = List {
            parent,
            nodes: Vec::new(),
            wrap: Vec::new(),
        };
        let mut at = from;
        let mut index = range.start;
        while index < range.end {
            let tag = &self.tags[index];
            list.text(&self.html[at..tag.start]);
            let node = self.node(index);
            list.push(tag.name(), node);
            at = tag.end;
            index = tag.next;
        }
        list.text(&self.html[at..to]);
        list.finish()
    }

    fn node(&mut self, index: usize) -> ViewNode {
        let tag = &self.tags[index];
        let attrs = &self.html[tag.attrs..tag.inner - 1];
        if tag.name == "bbx-use" {
            let children = self.nodes(index + 1..tag.next, tag.inner, tag.close, "");
            let mut component = attrs
                .trim()
                .parse()
                .ok()
                .and_then(|i: usize| self.uses.get_mut(i))
                .map(std::mem::take)
                .unwrap_or_default();
            component.children = children;
            return ViewNode::Use(component);
        }
        let mut attrs = Attrs::parse(attrs);
        if tag.name == "p" && tag.renamed.is_some() {
            // Keeps the margins of a paragraph.
            attrs.add_class("bbx-p");
        }
        if tag.name == "a" && tag.renamed.is_some() {
            attrs
                .0
                .retain(|(name, _)| !matches!(name.as_str(), "href" | "rel" | "target"));
        }
        let key = self.key(tag.start);
        let name = match tag.renamed {
            Some(name) => Cow::Borrowed(name),
            None => Cow::Owned(tag.name.to_owned()),
        };
        // Text alone is shorter as text.
        if tag.inside || tag.next == index + 1 {
            let children = self.nodes(index + 1..tag.next, tag.inner, tag.close, tag.name());
            return ViewNode::Element {
                tag: name,
                attrs,
                key,
                children,
            };
        }
        let html = if tag.dirty {
            let nodes = self.nodes(index + 1..tag.next, tag.inner, tag.close, tag.name());
            let mut out = String::with_capacity(tag.close - tag.inner);
            write_nodes(&nodes, &mut out);
            out
        } else {
            self.html[tag.inner..tag.close].to_owned()
        };
        ViewNode::Html {
            tag: name,
            attrs,
            key,
            html,
        }
    }

    /// The key of the element that starts there. Of several, the last: the
    /// others wrote nothing.
    fn key(&self, start: usize) -> Option<String> {
        let after = self.keys.partition_point(|(at, _)| *at <= start);
        let (at, key) = self.keys[..after].last()?;
        (*at == start).then(|| key.clone())
    }
}

/// Children being added to an element, with the parts of a table that are
/// missing between them.
struct List<'p> {
    parent: &'p str,
    nodes: Vec<ViewNode>,
    /// The added elements still open, the outer one first.
    wrap: Vec<(&'static str, Vec<ViewNode>)>,
}

impl List<'_> {
    fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if in_table(self.parent) {
            // Spaces mean nothing there, unless they are next to other text.
            let in_cell = self.wrap.last().is_some_and(|(name, _)| *name == "td");
            if text.trim().is_empty() && !in_cell {
                return;
            }
        }
        self.push("", ViewNode::Text(unescape(text)));
    }

    fn push(&mut self, name: &str, node: ViewNode) {
        let missing = if name == "bbx-use" {
            &[][..]
        } else {
            missing(self.parent, name)
        };
        let common = self
            .wrap
            .iter()
            .zip(missing)
            .take_while(|((open, _), name)| open == *name)
            .count();
        while self.wrap.len() > common {
            self.unwrap();
        }
        self.wrap
            .extend(missing[common..].iter().map(|name| (*name, Vec::new())));
        self.top().push(node);
    }

    fn top(&mut self) -> &mut Vec<ViewNode> {
        match self.wrap.last_mut() {
            Some((_, nodes)) => nodes,
            None => &mut self.nodes,
        }
    }

    fn unwrap(&mut self) {
        if let Some((name, children)) = self.wrap.pop() {
            self.top().push(ViewNode::Element {
                tag: Cow::Borrowed(name),
                attrs: Attrs::default(),
                key: None,
                children,
            });
        }
    }

    fn finish(mut self) -> Vec<ViewNode> {
        while !self.wrap.is_empty() {
            self.unwrap();
        }
        self.nodes
    }
}

/// The inverse of [`escape_into`].
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let known = [
            ("&amp;", '&'),
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&quot;", '"'),
            ("&#39;", '\''),
        ];
        if let Some((entity, c)) = known.iter().find(|(entity, _)| rest.starts_with(entity)) {
            out.push(*c);
            rest = &rest[entity.len()..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The HTML after the changes of the view, all of it as HTML.
    fn fixed(html: &str) -> String {
        let scan = scan(html, Links::Html);
        let mut reader = Reader {
            html,
            tags: &scan.tags,
            keys: &[],
            uses: &mut Vec::new(),
        };
        let mut out = String::new();
        write_nodes(&reader.nodes(0..scan.tags.len(), 0, html.len(), ""), &mut out);
        out
    }

    #[test]
    fn valid_html_stays_the_same() {
        for html in [
            "a &lt; b<br>\n<hr>",
            r#"<p class="x">a <strong>b</strong></p><p>c</p>"#,
            "<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>",
            "<button><p>x</p></button><details open><summary>&amp;amp;</summary></details>",
            "<table><thead><tr><th>a</th></tr></thead><tbody><tr><td><p>x</p></td></tr></tbody></table>",
            r#"<h1>a <strong>b</strong></h1><article><h2>c</h2></article><input disabled value="">"#,
        ] {
            assert_eq!(fixed(html), html);
            assert!(!scan(html, Links::Html).dirty, "{html}");
        }
    }

    #[test]
    fn invalid_nesting_changes_the_tag() {
        for (html, expected) in [
            (
                "<p>a<strong><div>b</div></strong></p>",
                r#"<div class="bbx-p">a<strong><div>b</div></strong></div>"#,
            ),
            (r#"<p class="x"><p>a</p></p>"#, r#"<div class="bbx-p x"><p>a</p></div>"#),
            (
                r#"<a href="/a"><strong><a href="/b" rel="x" title="t">b</a></strong></a><a href="/c">c</a>"#,
                r#"<a href="/a"><strong><span title="t">b</span></strong></a><a href="/c">c</a>"#,
            ),
            (
                "<button>a<button>b</button></button>",
                "<button>a<span>b</span></button>",
            ),
            (
                "<form><div><form>b</form></div></form>",
                "<form><div><div>b</div></div></form>",
            ),
            ("<li><div><li>b</li></div></li>", "<li><div><div>b</div></div></li>"),
            ("<h1><h2>b</h2></h1>", "<h1><div>b</div></h1>"),
            ("<td>a</td><tr>b</tr>", "<div>a</div><div>b</div>"),
            (
                "<table>a <tr>b<td>c</td></tr><td>d</td> <div>e</div>f</table>",
                "<table><tbody><tr><td>a </td></tr><tr><td>b</td><td>c</td></tr><tr><td>d</td><td><div>e</div>f</td></tr></tbody></table>",
            ),
            (
                "<table><tr><td><td>x</td></td></tr></table>",
                "<table><tbody><tr><td><div>x</div></td></tr></tbody></table>",
            ),
            (
                "<table><tr><tr>x</tr></tr></table>",
                "<table><tbody><tr><td><div>x</div></td></tr></tbody></table>",
            ),
        ] {
            assert_eq!(fixed(html), expected);
            assert_eq!(fixed(expected), expected, "not stable");
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(3000))]

        #[test]
        fn view_is_the_html_except_what_cannot_be(pieces in prop::collection::vec(prop::sample::select(vec![
            "[p]", "[/p]", "[b]", "[/b]", "[box]", "[/box]", "[url=/a]", "[/url]", "[button]", "[/button]", "[list]", "[*]",
            "[/list]", "[table]", "[tr]", "[td]", "[/td]", "[/tr]", "[/table]", "[h2]", "[/h2]", "[form]", "[/form]",
            "[details title=a]", "[/details]", "[tabs][tab title={{s}}]", "[/tab][/tabs]", "[field name=a value={{s}}]",
            "text ", " ", "{{s}}", "[each {{l}}]", "[/each]", "[img src=/a alt={{s}}]", "[raw][b][/raw]", "[card title=x]",
            "[/card]", "[steps][step]", "[/step][/steps]", "[modal id=m title=t]", "[/modal]", "[time at=2026-01-01 format=date]x[/time]",
        ]), 0..24)) {
            let source = pieces.concat();
            let data = serde_json::json!({ "s": "<a & \"b\" 'c'>", "l": [1, { "id": "x" }] });
            let options = crate::Options::default();
            let html = crate::render(&source, &data);
            let view = crate::render_view(&source, &data, &options, &ViewOptions::default()).to_html();
            if !scan(&html, Links::Html).dirty && !html.contains("<table") {
                prop_assert_eq!(&view, &html);
            }
            // Nothing left to change.
            prop_assert!(!scan(&view, Links::Html).dirty, "{}", view);
            prop_assert_eq!(fixed(&view), view);
        }
    }

    #[test]
    fn attributes_are_read_back() {
        let attrs = Attrs::parse(r#" a="1 / &quot;&lt;" open b="" c-d="x=y"/"#);
        let expected = [
            ("a", Some("1 / \"<")),
            ("open", None),
            ("b", Some("")),
            ("c-d", Some("x=y")),
        ];
        assert_eq!(attrs.0, expected.map(|(n, v)| (n.to_owned(), v.map(str::to_owned))));
    }
}
