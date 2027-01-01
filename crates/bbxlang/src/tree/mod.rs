//! The view tree: a document evaluated against data.
//!
//! The tree is what a document *means*, independent of any platform: `[if]`
//! and `[each]` are resolved, `{{values}}` are text, aliases are resolved to
//! their component, and every prop is validated and normalized by its type
//! (unsafe URLs, unknown options and invalid colors or sizes are gone).
//! Host components (`[component … host]`) stay as they are, for the platform to
//! draw. Renderers only decide how each component looks: plain text is built from it
//! here, HTML in `bbxlang-html`, and a native renderer can be too.
//!
//! It serializes to stable, versioned JSON ([`TREE_VERSION`]):
//!
//! ```json
//! { "version": 2, "children": [
//!   { "type": "element", "name": "card", "props": { "title": "Ada" },
//!     "children": [{ "type": "text", "value": "Hi" }, { "type": "break" }] }
//! ] }
//! ```
//!
//! With `[style]`s it also has `styles`, those its elements use by their key:
//! what each sets, already read (see [`crate::styles`]).

pub mod bracket;
pub(crate) mod resolve;
pub(crate) mod text;

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};

use serde::Serialize;
use serde::ser::SerializeMap;
use serde_json::Value;

use crate::ast;
use crate::catalog::Component;
use crate::components::{self, Components, Definition};
use crate::eval::{self, MAX_ITEMS, Scope};
use crate::messages::Messages;
use crate::styles::{Style, Styles, Table};

pub use resolve::MAX_POINTS;

/// Version of the tree format. Bumped on breaking changes to its shape or to
/// the meaning of a prop.
pub const TREE_VERSION: u32 = 2;

/// A document evaluated against data.
///
/// Nodes and props are stored flat, in two vectors, so building a tree
/// allocates very little; read it through [`Tree::children`] and
/// [`Element`]. It borrows from the template and the data when it can;
/// [`Tree::into_owned`] detaches it. Serializes as nested JSON.
#[derive(Clone, Debug, PartialEq)]
pub struct Tree<'a> {
    pub version: u32,
    nodes: Vec<Slot<'a>>,
    props: Vec<(&'static str, Prop<'a>)>,
    hosts: Vec<HostData<'a>>,
    /// Node index → key, in order. Apart from the nodes: only the view has them.
    keys: Vec<(u32, Box<str>)>,
    /// The styles of the template, which the `style` of its elements names.
    styles: Cow<'a, Styles>,
}

/// The name and the props of a host.
#[derive(Clone, Debug, PartialEq)]
struct HostData<'a> {
    name: Cow<'a, str>,
    props: Vec<(Cow<'a, str>, Cow<'a, Value>)>,
}

/// A stored node. Elements are followed by their descendants.
#[derive(Clone, Debug)]
enum Slot<'a> {
    Text(Cow<'a, str>),
    Break,
    Element {
        component: &'static Component,
        props: (u32, u32),
        /// Index after the last descendant.
        end: u32,
    },
    Host {
        /// Index in `hosts`.
        host: u32,
        end: u32,
    },
}

impl PartialEq for Slot<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Slot::Text(a), Slot::Text(b)) => a == b,
            (Slot::Break, Slot::Break) => true,
            (
                Slot::Element { component, props, end },
                Slot::Element {
                    component: other,
                    props: other_props,
                    end: other_end,
                },
            ) => component.name == other.name && props == other_props && end == other_end,
            (
                Slot::Host { host, end },
                Slot::Host {
                    host: other,
                    end: other_end,
                },
            ) => host == other && end == other_end,
            _ => false,
        }
    }
}

/// A node of the tree. More kinds may come: a renderer shows the
/// [children](Node::children) of those it does not know.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Node<'t, 'a> {
    /// Plain text, not escaped. Adjacent text is always merged.
    Text(&'t str),
    /// A line break written as a newline in the text.
    Break,
    Element(Element<'t, 'a>),
    /// A `host` component, which the platform draws.
    Host(Host<'t, 'a>),
}

impl<'t, 'a> Node<'t, 'a> {
    /// The children of any node (none for text and breaks).
    pub fn children(&self) -> Children<'t, 'a> {
        match self {
            Node::Text(_) | Node::Break => Children {
                tree: &EMPTY,
                next: 0,
                end: 0,
            },
            Node::Element(element) => element.children(),
            Node::Host(host) => host.children(),
        }
    }
}

/// A use of a `host` component: the platform draws it, with these props and
/// the content it was given as children.
#[derive(Clone, Copy, Debug)]
pub struct Host<'t, 'a> {
    pub name: &'t str,
    /// Valid props only, plus defaults, by their types. Absent means not
    /// given, invalid or `null`; a required one is always here.
    pub props: HostProps<'t, 'a>,
    tree: &'t Tree<'a>,
    index: usize,
    end: usize,
}

impl<'t, 'a> Host<'t, 'a> {
    pub fn children(&self) -> Children<'t, 'a> {
        Children {
            tree: self.tree,
            next: self.index + 1,
            end: self.end,
        }
    }

    pub fn has_children(&self) -> bool {
        self.end > self.index + 1
    }

    /// Like [`Element::key`].
    pub fn key(&self) -> Option<&'t str> {
        self.tree.key(self.index)
    }
}

/// Props of a host, in the order they were declared. Serializes as a JSON object.
#[derive(Clone, Copy, Debug)]
pub struct HostProps<'t, 'a>(&'t [(Cow<'a, str>, Cow<'a, Value>)]);

impl<'t, 'a> HostProps<'t, 'a> {
    pub fn get(&self, name: &str) -> Option<&'t Value> {
        self.iter().find(|(key, _)| *key == name).map(|(_, value)| value)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'t str, &'t Value)> + use<'t, 'a> {
        self.0.iter().map(|(key, value)| (&**key, &**value))
    }
}

impl Serialize for HostProps<'_, '_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

/// An official component with its props resolved.
#[derive(Clone, Copy, Debug)]
pub struct Element<'t, 'a> {
    /// Component name from the catalog (aliases resolved: `[link]` is `url`).
    pub name: &'static str,
    /// Valid props only, plus defaults. Absent means not set (or invalid).
    pub props: Props<'t, 'a>,
    component: &'static Component,
    tree: &'t Tree<'a>,
    index: usize,
    end: usize,
}

/// Children of an element or of the tree.
#[derive(Clone, Debug)]
pub struct Children<'t, 'a> {
    tree: &'t Tree<'a>,
    next: usize,
    end: usize,
}

impl<'t, 'a> Iterator for Children<'t, 'a> {
    type Item = Node<'t, 'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.end {
            return None;
        }
        let index = self.next;
        let node = self.tree.node(index);
        self.next = match node {
            Node::Element(element) => element.end,
            Node::Host(host) => host.end,
            _ => index + 1,
        };
        Some(node)
    }
}

impl<'a> Tree<'a> {
    pub fn children(&self) -> Children<'_, 'a> {
        Children {
            tree: self,
            next: 0,
            end: self.nodes.len(),
        }
    }

    #[inline]
    fn node(&self, index: usize) -> Node<'_, 'a> {
        match &self.nodes[index] {
            Slot::Text(text) => Node::Text(text),
            Slot::Break => Node::Break,
            Slot::Element { component, props, end } => Node::Element(Element {
                name: component.name,
                component,
                props: Props(&self.props[props.0 as usize..props.1 as usize]),
                tree: self,
                index,
                end: *end as usize,
            }),
            Slot::Host { host, end } => {
                let data = &self.hosts[*host as usize];
                Node::Host(Host {
                    name: &data.name,
                    props: HostProps(&data.props),
                    tree: self,
                    index,
                    end: *end as usize,
                })
            }
        }
    }

    fn key(&self, index: usize) -> Option<&str> {
        let at = self
            .keys
            .binary_search_by_key(&index, |(node, _)| *node as usize)
            .ok()?;
        Some(&self.keys[at].1)
    }

    /// The tree with the children of its hosts in their place, without keys.
    /// `None` when it has no hosts.
    #[doc(hidden)]
    pub fn without_hosts(&self) -> Option<Tree<'a>> {
        if self.hosts.is_empty() {
            return None;
        }
        // Old index → new index.
        let mut moved = Vec::with_capacity(self.nodes.len() + 1);
        let mut count = 0;
        for slot in &self.nodes {
            moved.push(count);
            count += u32::from(!matches!(slot, Slot::Host { .. }));
        }
        moved.push(count);
        let nodes = self
            .nodes
            .iter()
            .filter(|slot| !matches!(slot, Slot::Host { .. }))
            .cloned()
            .map(|mut slot| {
                if let Slot::Element { end, .. } = &mut slot {
                    *end = moved[*end as usize];
                }
                slot
            })
            .collect();
        Some(Tree {
            version: self.version,
            nodes,
            props: self.props.clone(),
            hosts: Vec::new(),
            keys: Vec::new(),
            styles: self.styles.clone(),
        })
    }

    /// A style by its key: those of an element are its `style` prop, separated
    /// by spaces, and the last one wins.
    pub fn style(&self, key: &str) -> Option<&Style> {
        self.styles.get(key)
    }

    /// The styles that its elements have, in no useful order.
    pub fn styles(&self) -> Vec<&Style> {
        if self.styles.is_empty() {
            return Vec::new();
        }
        let used: BTreeSet<&str> = self
            .props
            .iter()
            .filter(|(name, _)| *name == "style")
            .filter_map(|(_, prop)| prop.as_str())
            .flat_map(|keys| keys.split(' '))
            .collect();
        self.styles.iter().filter(|style| used.contains(&*style.key)).collect()
    }

    /// The same tree, owning all its text.
    pub fn into_owned(self) -> Tree<'static> {
        Tree {
            version: self.version,
            nodes: self
                .nodes
                .into_iter()
                .map(|slot| match slot {
                    Slot::Text(text) => Slot::Text(Cow::Owned(text.into_owned())),
                    Slot::Break => Slot::Break,
                    Slot::Element { component, props, end } => Slot::Element { component, props, end },
                    Slot::Host { host, end } => Slot::Host { host, end },
                })
                .collect(),
            props: self
                .props
                .into_iter()
                .map(|(name, prop)| (name, prop.into_owned()))
                .collect(),
            hosts: self
                .hosts
                .into_iter()
                .map(|host| HostData {
                    name: Cow::Owned(host.name.into_owned()),
                    props: host
                        .props
                        .into_iter()
                        .map(|(name, value)| (Cow::Owned(name.into_owned()), Cow::Owned(value.into_owned())))
                        .collect(),
                })
                .collect(),
            keys: self.keys,
            styles: Cow::Owned(self.styles.into_owned()),
        }
    }
}

/// A tree with nothing, behind elements that are not in a tree.
static EMPTY: Tree<'static> = Tree {
    version: TREE_VERSION,
    nodes: Vec::new(),
    props: Vec::new(),
    hosts: Vec::new(),
    keys: Vec::new(),
    styles: Cow::Owned(Styles::new()),
};

impl<'t, 'a> Element<'t, 'a> {
    /// An element outside any tree (no children), for compiled templates.
    pub(crate) fn detached(component: &'static Component, props: &'t [(&'static str, Prop<'a>)]) -> Self {
        Element {
            name: component.name,
            props: Props(props),
            component,
            tree: &EMPTY,
            index: 0,
            end: 1,
        }
    }

    #[inline]
    pub fn children(&self) -> Children<'t, 'a> {
        Children {
            tree: self.tree,
            next: self.index + 1,
            end: self.end,
        }
    }

    pub fn has_children(&self) -> bool {
        self.end > self.index + 1
    }

    /// What identifies it among its siblings, for renderers that update: the
    /// same place of the template (and the same item of an `[each]`) has the
    /// same key with other data. `None` when its siblings never change place.
    pub fn key(&self) -> Option<&'t str> {
        self.tree.key(self.index)
    }

    #[inline]
    pub fn prop(&self, name: &str) -> Option<&'t Prop<'a>> {
        self.props.get(name)
    }

    /// A text prop.
    #[inline]
    pub fn text(&self, name: &str) -> Option<&'t str> {
        self.props.get(name).and_then(Prop::as_str)
    }

    /// A boolean prop: `false` when absent.
    #[inline]
    pub fn flag(&self, name: &str) -> bool {
        self.props.get(name).and_then(Prop::as_bool).unwrap_or(false)
    }

    /// Whether it shows nothing when nothing is shown in it: a `[badge]`
    /// without text, a `[facts]` without facts. The tree has none of those,
    /// but what they contain can be something that a renderer does not draw.
    pub fn needs_content(&self) -> bool {
        Shows::of(self.name, self.props.0) == Shows::Content
    }

    /// The component in the catalog.
    pub fn component(&self) -> &'static Component {
        self.component
    }
}

/// Props of an element, in the order they were written, then defaults.
/// Serializes as a JSON object.
#[derive(Clone, Copy, Debug)]
pub struct Props<'t, 'a>(&'t [(&'static str, Prop<'a>)]);

impl<'t, 'a> Props<'t, 'a> {
    #[inline]
    pub fn get(&self, name: &str) -> Option<&'t Prop<'a>> {
        self.0.iter().find(|(key, _)| *key == name).map(|(_, value)| value)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static str, &'t Prop<'a>)> {
        self.0.iter().map(|(key, value)| (*key, value))
    }
}

impl Serialize for Props<'_, '_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Serializes a list of nodes as a JSON array.
struct Seq<'t, 'a>(Children<'t, 'a>);

impl Serialize for Seq<'_, '_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.clone())
    }
}

impl Serialize for Node<'_, '_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Node::Text(value) => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("type", "text")?;
                map.serialize_entry("value", value)?;
                map.end()
            }
            Node::Break => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("type", "break")?;
                map.end()
            }
            Node::Element(element) => {
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("type", "element")?;
                map.serialize_entry("name", element.name)?;
                if let Some(key) = element.key() {
                    map.serialize_entry("key", key)?;
                }
                if !element.props.is_empty() {
                    map.serialize_entry("props", &element.props)?;
                }
                if element.has_children() {
                    map.serialize_entry("children", &Seq(element.children()))?;
                }
                map.end()
            }
            Node::Host(host) => {
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("type", "host")?;
                map.serialize_entry("name", host.name)?;
                if let Some(key) = host.key() {
                    map.serialize_entry("key", key)?;
                }
                if !host.props.is_empty() {
                    map.serialize_entry("props", &host.props)?;
                }
                if host.has_children() {
                    map.serialize_entry("children", &Seq(host.children()))?;
                }
                map.end()
            }
        }
    }
}

impl Serialize for Tree<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("version", &self.version)?;
        let styles = self.styles();
        if !styles.is_empty() {
            map.serialize_entry("styles", &Table(styles))?;
        }
        map.serialize_entry("children", &Seq(self.children()))?;
        map.end()
    }
}

/// A validated prop value. Serializes as plain JSON.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Prop<'a> {
    /// Text, URLs, colors, lengths, options of an enum, identifiers, actions.
    Text(Cow<'a, str>),
    Bool(bool),
    Int(i64),
    Number(f64),
    /// Any JSON value (`any` props, such as a button's `value`).
    Json(Cow<'a, Value>),
    /// Choices of a select or radio field.
    Options(Vec<Choice<'a>>),
}

/// One choice of an `options` prop.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Choice<'a> {
    pub value: Cow<'a, str>,
    pub label: Cow<'a, str>,
}

impl Prop<'_> {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Prop::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Prop::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Prop::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// The value as text, as `{{value}}` would print it.
    #[inline]
    pub fn text(&self) -> Cow<'_, str> {
        match self {
            Prop::Text(text) => Cow::Borrowed(text),
            Prop::Bool(value) => Cow::Borrowed(if *value { "true" } else { "false" }),
            Prop::Int(value) => Cow::Owned(value.to_string()),
            Prop::Number(value) => Cow::Owned(eval::text_of(&Value::from(*value))),
            Prop::Json(Cow::Borrowed(Value::String(text))) => Cow::Borrowed(text),
            Prop::Json(value) => Cow::Owned(eval::text_of(value)),
            Prop::Options(_) => Cow::Borrowed(""),
        }
    }

    /// Whether `[if]` would take it as true.
    pub fn truthy(&self) -> bool {
        match self {
            Prop::Text(text) => !text.is_empty(),
            Prop::Bool(value) => *value,
            Prop::Int(value) => *value != 0,
            Prop::Number(value) => *value != 0.0,
            Prop::Json(value) => eval::truthy(value),
            Prop::Options(choices) => !choices.is_empty(),
        }
    }

    pub fn into_owned(self) -> Prop<'static> {
        match self {
            Prop::Text(text) => Prop::Text(Cow::Owned(text.into_owned())),
            Prop::Bool(value) => Prop::Bool(value),
            Prop::Int(value) => Prop::Int(value),
            Prop::Number(value) => Prop::Number(value),
            Prop::Json(value) => Prop::Json(Cow::Owned(value.into_owned())),
            Prop::Options(choices) => Prop::Options(
                choices
                    .into_iter()
                    .map(|choice| Choice {
                        value: Cow::Owned(choice.value.into_owned()),
                        label: Cow::Owned(choice.label.into_owned()),
                    })
                    .collect(),
            ),
        }
    }
}

/// Which hosts stay in the tree, for who draws it.
#[derive(Clone, Copy)]
pub enum Hosts<'a> {
    /// None, and no keys either: for static output.
    Expanded,
    All,
    /// Those with these names. The rest are their fallback.
    Only(&'a [String]),
}

impl Hosts<'_> {
    fn keep(self, name: &str) -> bool {
        match self {
            Hosts::Expanded => false,
            Hosts::All => true,
            Hosts::Only(names) => names.iter().any(|kept| kept == name),
        }
    }
}

/// Builds the tree of a parsed document. Never fails.
pub fn build<'a>(
    source: &'a str,
    document: &'a ast::Document,
    data: &'a Value,
    components: &'a Components,
    messages: &'a Messages,
    hosts: Hosts<'a>,
) -> Tree<'a> {
    let mut scope = Scope::new(data);
    let mut builder = Builder::new(source, components, messages);
    builder.view = !matches!(hosts, Hosts::Expanded);
    builder.kept = hosts;
    builder.keyed = builder.view && varies(&document.children);
    builder.nodes.reserve(document.children.len() * 4);
    builder.nodes(&document.children, true, &mut scope);
    builder.finish()
}

pub(crate) struct Builder<'a> {
    /// The source of the nodes being built (a component's, inside one).
    source: &'a str,
    components: &'a Components,
    messages: &'a Messages,
    nodes: Vec<Slot<'a>>,
    props: Vec<(&'static str, Prop<'a>)>,
    /// Whether the last node is text that the next text can extend (a
    /// sibling, not the last descendant of an element).
    open_text: bool,
    hosts: Vec<HostData<'a>>,
    keys: Vec<(u32, Box<str>)>,
    /// Give keys.
    view: bool,
    kept: Hosts<'a>,
    /// The elements of the list being built need keys.
    keyed: bool,
    /// Where the node being built is in the template, from `base`: its key.
    path: String,
    /// Where the path of the list being built starts.
    base: usize,
    /// Building what a `[tabs]` contains: only its `[tab]`s, whatever `[if]`,
    /// `[each]` or component they come from.
    only_tabs: bool,
}

impl<'a> Builder<'a> {
    pub(crate) fn new(source: &'a str, components: &'a Components, messages: &'a Messages) -> Self {
        Self {
            source,
            components,
            messages,
            nodes: Vec::new(),
            props: Vec::new(),
            open_text: false,
            hosts: Vec::new(),
            keys: Vec::new(),
            view: false,
            kept: Hosts::Expanded,
            keyed: false,
            path: String::new(),
            base: 0,
            only_tabs: false,
        }
    }

    pub(crate) fn finish(self) -> Tree<'a> {
        Tree {
            version: TREE_VERSION,
            nodes: self.nodes,
            props: self.props,
            hosts: self.hosts,
            keys: self.keys,
            styles: Cow::Borrowed(&self.components.styles),
        }
    }

    /// Goes one step into the path of a key. Undo with `self.path.truncate`.
    fn step(&mut self, index: usize) -> usize {
        let mark = self.path.len();
        if self.keyed {
            if mark > self.base {
                self.path.push('.');
            }
            eval::push_int(index as i64, &mut self.path);
        }
        mark
    }

    /// The key of the node about to be added.
    fn add_key(&mut self) {
        if self.keyed {
            self.keys.push((self.nodes.len() as u32, self.path[self.base..].into()));
        }
    }

    /// Builds the children of a node, a list with keys of its own.
    fn list(&mut self, children: &'a [ast::Node], build: impl FnOnce(&mut Self)) {
        let outer = (self.keyed, self.base);
        self.keyed = self.view && varies(children);
        self.base = self.path.len();
        build(self);
        (self.keyed, self.base) = outer;
    }

    /// Builds a list of siblings. `block` tells whether the container is a
    /// block (or the document, or an `[if]`/`[each]` body): newlines at its
    /// edges are layout, not line breaks.
    pub(crate) fn nodes(&mut self, nodes: &'a [ast::Node], block: bool, scope: &mut Scope<'a>) {
        for (i, node) in nodes.iter().enumerate() {
            if let ast::Node::Text { value, .. } = node {
                if self.only_tabs {
                    continue;
                }
                let edge = if block { Edge::Hard } else { Edge::None };
                let lead = if i == 0 { edge } else { boundary(&nodes[i - 1]) };
                let trail = nodes.get(i + 1).map_or(edge, boundary);
                self.text_with_breaks(value, lead, trail);
                continue;
            }
            let mark = self.step(i);
            self.node(node, scope);
            self.path.truncate(mark);
        }
    }

    pub(crate) fn node(&mut self, node: &'a ast::Node, scope: &mut Scope<'a>) {
        match node {
            ast::Node::Text { .. } | ast::Node::Value { .. } if self.only_tabs => {}
            ast::Node::Text { value, .. } => self.text(value),
            ast::Node::Value { expr, .. } => match scope.eval(expr) {
                Cow::Borrowed(Value::String(text)) => self.text(text),
                value => self.owned_text(eval::text_of(&value)),
            },
            ast::Node::Comment { .. } => {}
            ast::Node::If(node) => {
                let taken = node
                    .branches
                    .iter()
                    .position(|branch| eval::truthy(&scope.eval(&branch.cond)));
                let chosen = match taken {
                    Some(i) => node.branches[i].children.as_slice(),
                    None => node.otherwise.as_deref().unwrap_or_default(),
                };
                let mark = self.step(taken.unwrap_or(node.branches.len()));
                self.nodes(chosen, true, scope);
                self.path.truncate(mark);
            }
            ast::Node::Each(node) => match scope.eval(&node.list) {
                Cow::Borrowed(Value::Array(items)) if !items.is_empty() => {
                    let count = items.len().min(MAX_ITEMS);
                    let mark = self.path.len();
                    let mut seen = HashMap::new();
                    for (i, item) in items.iter().take(MAX_ITEMS).enumerate() {
                        scope.push_item(&node.alias, item, &node.index, i, count);
                        if self.keyed {
                            item_key(node.key.as_ref(), item, i, &mut seen, &mut self.path);
                        }
                        self.nodes(&node.children, true, scope);
                        self.path.truncate(mark);
                        scope.pop_item();
                    }
                }
                _ => self.nodes(node.empty.as_deref().unwrap_or_default(), true, scope),
            },
            ast::Node::Element(element) => match (element.user, element.component) {
                (Some(user), _) => self.instance(user, element, scope),
                (None, Some(component)) => match component.name {
                    // Definitions render where they are used.
                    "component" | "prop" | "style" => {}
                    "slot" => self.slot(element, scope),
                    name if self.only_tabs && name != "tab" => {}
                    _ => self.element(component, element, scope),
                },
                (None, None) if self.only_tabs => {}
                (None, None) => self.unknown(element, scope),
            },
        }
    }

    /// A use of a user component: its content, with only its props in scope.
    fn instance(&mut self, user: ast::UserRef, element: &'a ast::Element, scope: &mut Scope<'a>) {
        let def = self.components.def(user);
        if def.recursive || scope.depth() >= components::MAX_DEPTH || !scope.spend(def.weight) {
            return;
        }
        let args = components::args(def, element, scope);
        // The platform cannot draw a tab of `[tabs]`: its content may have some.
        if def.host && !self.only_tabs && self.kept.keep(&def.name) {
            // Without a required prop the platform cannot draw it.
            let complete = def
                .props
                .iter()
                .zip(&args)
                .all(|(prop, (_, value))| !prop.required || !value.is_null());
            if complete {
                self.host(def, args, element, scope);
                return;
            }
        }
        scope.enter(args, &element.children, None, self.source);
        let caller = std::mem::replace(&mut self.source, &def.source);
        self.nodes(&def.body, true, scope);
        self.source = caller;
        scope.exit();
    }

    /// A use of a host: its props, and the content it was given.
    fn host(
        &mut self,
        def: &'a Definition,
        args: Vec<(&'a str, Cow<'a, Value>)>,
        element: &'a ast::Element,
        scope: &mut Scope<'a>,
    ) {
        self.add_key();
        let index = self.nodes.len();
        self.nodes.push(Slot::Host {
            host: self.hosts.len() as u32,
            end: 0,
        });
        self.hosts.push(HostData {
            name: Cow::Borrowed(&def.name),
            props: args
                .into_iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(name, value)| (Cow::Borrowed(name), value))
                .collect(),
        });
        self.open_text = false;
        if eval::has_content(&element.children) {
            self.list(&element.children, |builder| {
                builder.nodes(&element.children, true, scope);
            });
        }
        let after = self.nodes.len() as u32;
        if let Slot::Host { end, .. } = &mut self.nodes[index] {
            *end = after;
        }
        self.open_text = false;
    }

    /// `[slot]`: the content the component was given, where it was written,
    /// or the slot's own content when it was given none.
    fn slot(&mut self, element: &'a ast::Element, scope: &mut Scope<'a>) {
        match scope.take_slot() {
            Some(hidden) if hidden.slot.filled => {
                if scope.spend(hidden.slot.weight) {
                    let caller = std::mem::replace(&mut self.source, hidden.slot.source);
                    self.nodes(hidden.slot.children, true, scope);
                    self.source = caller;
                }
                scope.restore(hidden);
            }
            Some(hidden) => {
                scope.restore(hidden);
                self.nodes(&element.children, true, scope);
            }
            None => self.nodes(&element.children, true, scope),
        }
    }

    fn element(&mut self, component: &'static Component, element: &'a ast::Element, scope: &mut Scope<'a>) {
        self.add_key();
        let index = self.nodes.len();
        let start = self.props.len();
        resolve::props(
            component,
            element,
            &self.components.styles,
            self.messages,
            scope,
            &mut self.props,
        );
        let shows = Shows::of(component.name, &self.props[start..]);
        let bracket = (component.name == "bracket").then(|| {
            let matches = self.take_prop(start, "matches");
            let label = |name: &str| {
                let (_, label) = self.props[start..].iter().find(|(key, _)| *key == name)?;
                label.as_str().map(str::to_owned)
            };
            let labels = ["round-label", "winner-label", "loser-label"].map(|name| label(name).unwrap_or_default());
            (matches, labels)
        });
        self.push_element(component, start);
        let outer = std::mem::replace(&mut self.only_tabs, component.name == "tabs");
        match component.name {
            "code" | "icode" => self.text(code_text(&element.children)),
            "raw" | "noparse" => {
                if let Some(ast::Node::Text { value, .. }) = element.children.first() {
                    self.text(value);
                }
            }
            // Void components: their content, if any, became a prop.
            name if childless(name) => {}
            _ => self.list(&element.children, |builder| {
                builder.nodes(&element.children, component.block, scope);
            }),
        }
        self.only_tabs = outer;
        if let Some((matches, [round, winner, loser])) = bracket {
            if let Some(Prop::Json(matches)) = matches {
                self.rounds(matches, &round);
            }
            self.connect(index, &winner, &loser);
        }
        self.end_element(index);
        let blank = || {
            self.nodes[index + 1..]
                .iter()
                .all(|slot| matches!(slot, Slot::Text(text) if text.trim().is_empty()))
        };
        if shows == Shows::Nothing || (shows == Shows::Content && blank()) {
            self.nodes.truncate(index);
            self.props.truncate(start);
            while self.keys.last().is_some_and(|(at, _)| *at as usize >= index) {
                self.keys.pop();
            }
        }
    }

    /// Adds an element whose props are those from `start`.
    fn push_element(&mut self, component: &'static Component, start: usize) {
        self.nodes.push(Slot::Element {
            component,
            props: (start as u32, self.props.len() as u32),
            end: self.nodes.len() as u32 + 1,
        });
        self.open_text = false;
    }

    /// What was added since the element at `index` is in it.
    fn end_element(&mut self, index: usize) {
        let after = self.nodes.len() as u32;
        if let Slot::Element { end, .. } = &mut self.nodes[index] {
            *end = after;
        }
        self.open_text = false;
    }

    /// Unknown tags are shown as written, like classic BBCode does.
    fn unknown(&mut self, element: &'a ast::Element, scope: &mut Scope<'a>) {
        self.text(element.open_span.slice(self.source));
        self.nodes(&element.children, false, scope);
        if element.closed && !element.self_closing && !element.open {
            self.text("[/");
            self.text(&element.name);
            self.text("]");
        }
    }

    /// Appends text, merging it with the previous text node.
    fn text(&mut self, text: &'a str) {
        if text.is_empty() {
            return;
        }
        if self.open_text
            && let Some(Slot::Text(value)) = self.nodes.last_mut()
        {
            value.to_mut().push_str(text);
            return;
        }
        self.nodes.push(Slot::Text(Cow::Borrowed(text)));
        self.open_text = true;
    }

    fn owned_text(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        if self.open_text
            && let Some(Slot::Text(value)) = self.nodes.last_mut()
        {
            value.to_mut().push_str(&text);
            return;
        }
        self.nodes.push(Slot::Text(Cow::Owned(text)));
        self.open_text = true;
    }

    fn line_break(&mut self) {
        self.nodes.push(Slot::Break);
        self.open_text = false;
    }

    /// Text where newlines become [`Node::Break`], except the layout newlines at
    /// a block boundary (`lead`/`trail`), which are dropped with their indentation.
    pub(crate) fn text_with_breaks(&mut self, text: &'a str, lead: Edge, trail: Edge) {
        let mut text = text;
        let mut prefix = "";
        let mut suffix = "";
        let leading = &text[..text.len() - text.trim_start().len()];
        if lead != Edge::None && leading.contains('\n') {
            text = text.trim_start();
            if lead == Edge::Soft {
                prefix = " ";
            }
        }
        let trailing = &text[text.trim_end().len()..];
        if trail != Edge::None && trailing.contains('\n') {
            text = text.trim_end();
            if trail == Edge::Soft && !text.is_empty() {
                suffix = " ";
            }
        }
        if text.is_empty() {
            // Blank text between two things: a space, unless one is a block.
            let soft = lead == Edge::Soft || trail == Edge::Soft;
            if (!prefix.is_empty() || soft) && lead != Edge::Hard && trail != Edge::Hard {
                self.text(" ");
            }
            return;
        }
        self.text(prefix);
        let last = text.matches('\n').count();
        for (i, line) in text.split('\n').enumerate() {
            let mut line = line.strip_suffix('\r').unwrap_or(line);
            if i > 0 {
                self.line_break();
                line = line.trim_start_matches([' ', '\t']);
            }
            if i < last {
                line = line.trim_end_matches([' ', '\t']);
            }
            self.text(line);
        }
        self.text(suffix);
    }
}

/// Whether the elements of a list may change place with other data: some of
/// its nodes are there or not, or many times.
fn varies(nodes: &[ast::Node]) -> bool {
    nodes.iter().any(|node| match node {
        ast::Node::If(_) | ast::Node::Each(_) => true,
        ast::Node::Element(element) => match (element.user, element.component) {
            (Some(_), _) => true,
            (None, Some(component)) => component.name == "slot",
            // Unknown tags show their content in the same list.
            (None, None) => varies(&element.children),
        },
        _ => false,
    })
}

/// Adds the key of an item of an `[each]` to `path`: the field of `key=`, else
/// its `id`, else its index. Items with the same one are told apart.
fn item_key(
    key: Option<&ast::EachKey>,
    item: &Value,
    index: usize,
    seen: &mut HashMap<String, u32>,
    path: &mut String,
) {
    let id = match key {
        Some(key) => key.of(item),
        None => item.get("id"),
    };
    let mut text = match id {
        Some(Value::String(id)) if !id.is_empty() => id.clone(),
        Some(id @ (Value::Number(_) | Value::Bool(_))) => eval::text_of(id),
        _ => format!("#{index}"),
    };
    // `.` separates the steps of a path, and `~~` a repeated key.
    if text.contains(['~', '.']) {
        text = text.replace('~', "~0").replace('.', "~1");
    }
    path.push(':');
    path.push_str(&text);
    let count = seen.entry(text).or_default();
    if *count > 0 {
        path.push_str("~~");
        eval::push_int(i64::from(*count), path);
    }
    *count += 1;
}

/// Components whose content is not shown as children: it became a prop
/// (`[img]url[/img]`), or they draw everything from their props.
pub(crate) fn childless(name: &str) -> bool {
    matches!(
        name,
        "img"
            | "video"
            | "audio"
            | "youtube"
            | "field"
            | "hr"
            | "br"
            | "divider"
            | "twitch"
            | "icon"
            | "file"
            | "logo"
            | "progress"
            | "countdown"
            | "rating"
            | "pagination"
            | "avatar"
            | "user"
            | "flag"
            | "standings"
            | "datagrid"
            | "chart"
    )
}

/// What an element shows when its optional values are missing, so that a
/// template does not need an `[if]` around each one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shows {
    Always,
    /// Only what is in it: without that, nothing.
    Content,
    Nothing,
}

impl Shows {
    pub(crate) fn of(name: &str, props: &[(&'static str, Prop<'_>)]) -> Self {
        let get = |name: &str| props.iter().find(|(key, _)| *key == name).map(|(_, value)| value);
        let any = |names: &[&str]| {
            names
                .iter()
                .any(|name| get(name).is_some_and(|value| !value.text().is_empty()))
        };
        let (names, without): (&[&str], Self) = match name {
            "facts" | "fact" | "stats" | "items" | "timeline" | "gallery" | "carousel" | "logos" | "menu"
            | "breadcrumbs" | "crumb" | "button-group" | "accordion" | "message" | "testimonial" | "tooltip"
            | "badge" => (&[], Self::Content),
            // One with only an icon has to say what it is.
            "menu-item" => (&["badge"], Self::Content),
            "stat" => (&["value"], Self::Content),
            "item" => (&["title", "image"], Self::Content),
            "event" | "feature" => (&["title"], Self::Content),
            "page-header" => (&["title", "sub", "image", "back"], Self::Content),
            "hero" => (&["title", "sub", "image", "logo"], Self::Content),
            "section-header" | "empty-state" => (&["title", "sub"], Self::Content),
            "price-card" => (&["title", "price"], Self::Content),
            "track" => (&["title", "image", "audio"], Self::Content),
            "file" => (&["name", "href", "image"], Self::Nothing),
            "logo" => (&["image", "name"], Self::Nothing),
            "icon" => (&["name"], Self::Nothing),
            "progress" | "rating" => (&["value"], Self::Nothing),
            "countdown" => (&["to"], Self::Nothing),
            "twitch" => (&["channel"], Self::Nothing),
            "pagination" => {
                let none = |name| get(name).and_then(Prop::as_i64).is_some_and(|n| n <= 0);
                return if none("pages") || none("total") {
                    Self::Nothing
                } else {
                    Self::Always
                };
            }
            _ => return Self::Always,
        };
        if any(names) { Self::Always } else { without }
    }

    /// Whether what a component shows depends on its props or its content.
    pub(crate) fn varies(name: &str) -> bool {
        name == "pagination" || Self::of(name, &[]) != Self::Always
    }
}

/// What is next to a piece of text.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    /// Inline content: newlines are line breaks.
    None,
    /// A block, a comment or the edge of a block: newlines are layout.
    Hard,
    /// `[if]`/`[each]`, which may produce inline content: newlines become a space.
    Soft,
}

pub(crate) fn boundary(node: &ast::Node) -> Edge {
    match node {
        ast::Node::Element(element) if element.component.is_some_and(|component| component.block) => Edge::Hard,
        ast::Node::Element(element) if element.user.is_some_and(|user| user.block) => Edge::Hard,
        // Drawn by the platform, inline or as a block.
        ast::Node::Element(element) if element.user.is_some_and(|user| user.host) => Edge::Soft,
        // Shows content written elsewhere, inline or blocks.
        ast::Node::Element(element)
            if element.user.is_none() && element.component.is_some_and(|c| c.name == "slot") =>
        {
            Edge::Soft
        }
        ast::Node::Comment { .. } => Edge::Hard,
        ast::Node::If(_) | ast::Node::Each(_) => Edge::Soft,
        _ => Edge::None,
    }
}

/// Content of `[code]`: without the first newline and trailing blank space.
fn code_text(children: &[ast::Node]) -> &str {
    let text = match children.first() {
        Some(ast::Node::Text { value, .. }) => value.as_str(),
        _ => "",
    };
    let text = text
        .strip_prefix("\r\n")
        .or_else(|| text.strip_prefix('\n'))
        .unwrap_or(text);
    text.trim_end()
}

/// The text of a list of nodes, breaks as newlines.
pub fn plain(nodes: Children<'_, '_>) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(value) => out.push_str(value),
            Node::Break => out.push('\n'),
            node => out.push_str(&plain(node.children())),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    fn tree(source: &str, data: &serde_json::Value) -> serde_json::Value {
        serde_json::to_value(crate::render_tree(source, data)).unwrap()
    }

    #[test]
    fn evaluates_logic_and_values() {
        let source = "[each {{items}} as=p][badge type={{p.kind}}]{{p.name}}[/badge][/each]";
        let data = json!({ "items": [{ "name": "A", "kind": "success" }, { "name": "B", "kind": "evil" }] });
        assert_eq!(
            tree(source, &data),
            json!({ "version": 2, "children": [
                { "type": "element", "name": "badge", "key": "0:#0.0", "props": { "type": "success" },
                  "children": [{ "type": "text", "value": "A" }] },
                { "type": "element", "name": "badge", "key": "0:#1.0", "props": { "type": "neutral" },
                  "children": [{ "type": "text", "value": "B" }] },
            ] })
        );
    }

    #[test]
    fn resolves_aliases_defaults_and_unsafe_values() {
        let out = tree(
            "[link=javascript:alert(1)]x[/link][img]/a.png[/img][alert]y[/alert]",
            &serde_json::Value::Null,
        );
        assert_eq!(
            out["children"],
            json!([
                { "type": "element", "name": "url", "children": [{ "type": "text", "value": "x" }] },
                { "type": "element", "name": "img", "props": { "src": "/a.png" } },
                { "type": "element", "name": "alert", "props": { "type": "info" },
                  "children": [{ "type": "text", "value": "y" }] },
            ])
        );
    }

    #[test]
    fn keeps_typed_props() {
        let out = tree(
            "[button action=cart.add value={{p}} disabled={{p.out}}]Add[/button][grid cols=3 gap=md]x[/grid]",
            &json!({ "p": { "id": 7, "out": false } }),
        );
        assert_eq!(
            out["children"][0]["props"],
            json!({ "action": "cart.add", "value": { "id": 7, "out": false }, "disabled": false,
                    "variant": "primary", "type": "button" })
        );
        assert_eq!(out["children"][1]["props"], json!({ "cols": 3, "gap": "md" }));
    }

    #[test]
    fn breaks_and_unknown_tags() {
        let out = tree("one\ntwo [foo]x[/foo]", &serde_json::Value::Null);
        assert_eq!(
            out["children"],
            json!([
                { "type": "text", "value": "one" },
                { "type": "break" },
                { "type": "text", "value": "two [foo]x[/foo]" },
            ])
        );
    }
}
