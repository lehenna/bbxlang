//! User components: `[component name=user-card]` definitions, their `[prop]`s
//! and `[slot]`.
//!
//! Linking runs after parsing: it reads every definition (in the document and
//! in the host's libraries), points each use to its definition
//! ([`Element::user`]) and rejects cycles. Rendering then expands each use:
//! its props, evaluated where it is used, are the only values its content
//! sees, and `[slot]` shows the content it was given, with the data where
//! that content was written.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::ast::{AttrValue, Document, Element, Node, UserRef};
use crate::catalog::{AttrSpec, Ty};
use crate::diagnostics::{Diagnostic, codes};
use crate::eval::Scope;
use crate::source::Span;
use crate::styles::Styles;
use crate::tree::resolve;

/// Maximum number of components rendered one inside another.
pub const MAX_DEPTH: usize = 32;

/// Names a host's prop cannot have: platforms give them another meaning.
pub const HOST_RESERVED: [&str; 4] = ["children", "html", "key", "ref"];

/// How much one render may expand user components and filled `[slot]`s, in
/// bytes of the source they show (plus [`EXPANSION_COST`] each). Past it,
/// further uses and slots render nothing, so a few nested components that
/// each use the next twice cannot blow a small document up to gigabytes.
pub const MAX_EXPANSION: usize = 8 << 20;

/// What each expansion costs besides its source, so tiny components count.
pub const EXPANSION_COST: usize = 16;

/// What expanding `nodes` (a component's content, or the content given to
/// it) costs from [`MAX_EXPANSION`].
pub fn weight(nodes: &[Node]) -> usize {
    nodes.iter().map(|node| node.span().len()).sum::<usize>() + EXPANSION_COST
}

/// A user component. Serializes (for editors) without its content:
/// `{ name, doc?, props, file?, block, host? }`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Definition {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    pub props: Vec<PropDef>,
    /// What each use renders (with its `[prop]`s, which render nothing).
    #[serde(skip)]
    pub body: Vec<Node>,
    /// The source it is written in.
    #[serde(skip)]
    pub source: Arc<str>,
    /// The library it comes from (`None`: the document).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Its content has blocks.
    pub block: bool,
    /// The platform draws it (`host`): the view tree keeps it, and its content
    /// is what renderers that do not draw it show.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub host: bool,
    /// It uses itself, directly or not: it renders nothing.
    #[serde(skip)]
    pub recursive: bool,
    /// What each use costs from [`MAX_EXPANSION`] ([`weight`] of `body`).
    #[serde(skip)]
    pub weight: usize,
    /// Its `name`.
    #[serde(skip)]
    pub span: Span,
}

/// A `[prop]` of a user component.
#[derive(Clone, Debug, Serialize)]
pub struct PropDef {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: PropType,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

/// The type of a prop: one of the catalog's, or a list of values. Serializes
/// like the catalog's types: `{ "kind": "enum", "values": […] }`.
#[derive(Clone, Debug, PartialEq)]
pub enum PropType {
    Ty(Ty),
    Enum(Vec<String>),
}

impl Serialize for PropType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        match self {
            PropType::Ty(ty) => ty.serialize(serializer),
            PropType::Enum(values) => {
                let mut state = serializer.serialize_struct("Ty", 2)?;
                state.serialize_field("kind", "enum")?;
                state.serialize_field("values", values)?;
                state.end()
            }
        }
    }
}

/// Every user component of a template.
#[derive(Clone, Debug, Default)]
pub struct Components {
    pub defs: Vec<Definition>,
    /// The `[style]`s that go with them.
    pub styles: Styles,
}

impl Components {
    pub const fn new() -> Self {
        Self {
            defs: Vec::new(),
            styles: Styles::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&Definition> {
        self.defs.iter().find(|def| def.name == name)
    }

    pub fn def(&self, user: UserRef) -> &Definition {
        &self.defs[user.index as usize]
    }
}

/// A source of definitions besides the document: a key of the `components`
/// option and its parsed source.
pub struct Library {
    pub file: String,
    pub source: Arc<str>,
    pub document: Document,
}

/// Whether a name can be a user component's: lowercase letters, digits and
/// `-`, starting with a letter and with at least one `-`. Official names
/// with a `-` (`media-card`, `avatar-group`) are refused by [`link`].
pub fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.contains('-')
        && !name.ends_with('-')
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

/// Where a definition is: which document and which top-level node.
struct Found {
    doc: usize,
    node: usize,
}

/// Reads the definitions of `document` and `libraries` and links every use.
/// Diagnostics of a library have its `file`.
pub fn link(source: &Arc<str>, document: &mut Document, libraries: &mut [Library]) -> (Components, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let mut defs: Vec<Definition> = Vec::new();
    let mut found: Vec<Found> = Vec::new();
    let mut names: BTreeMap<String, u32> = BTreeMap::new();

    // The host's components are the same whatever the document says: it cannot
    // define them again with other types for their props.
    let reserved: BTreeSet<String> = libraries
        .iter()
        .flat_map(|library| &library.document.children)
        .filter_map(|node| match node {
            Node::Element(element) if is(element, "component") && host(element) => literal(element, "name"),
            _ => None,
        })
        .collect();
    let only_definitions = document.children.iter().all(|node| match node {
        Node::Element(element) => is(element, "component") || is(element, "style"),
        Node::Comment { .. } => true,
        Node::Text { value, .. } => value.trim().is_empty(),
        _ => false,
    });

    for doc in 0..=libraries.len() {
        let (nodes, file, src) = match doc {
            0 => (&document.children, None, source),
            i => {
                let library = &libraries[i - 1];
                (&library.document.children, Some(&library.file), &library.source)
            }
        };
        let mut local = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            match node {
                Node::Element(element) if is(element, "component") => {
                    if let Some(mut def) = definition(element, src, file, &mut local) {
                        // A library being written: checked as one, it renders nothing.
                        if def.host && doc == 0 && !only_definitions {
                            def.host = false;
                            local.push(
                                Diagnostic::error(
                                    codes::HOST_IN_DOCUMENT,
                                    attr_span(element, "host"),
                                    "only component libraries can define `host` components: here it is ignored",
                                )
                                .with_hint("remove `host`, or move it to a source of the `components` option"),
                            );
                        }
                        if names.contains_key(&def.name) || (doc == 0 && reserved.contains(&def.name)) {
                            local.push(
                                Diagnostic::error(
                                    codes::DUPLICATE_COMPONENT,
                                    def.span,
                                    format!("`[{}]` is already defined", def.name),
                                )
                                .with_hint("rename one of them"),
                            );
                            continue;
                        }
                        names.insert(def.name.clone(), defs.len() as u32);
                        defs.push(def);
                        found.push(Found { doc, node: i });
                    }
                }
                Node::Element(element) => nested_definitions(&element.children, &mut local),
                Node::Text { value, span } if file.is_some() && !value.trim().is_empty() => {
                    local.push(Diagnostic::warning(
                        codes::INVALID_COMPONENT,
                        *span,
                        "a component library only has `[component]` and `[style]` definitions: this is ignored",
                    ));
                }
                Node::If(_) | Node::Each(_) | Node::Value { .. } if file.is_some() => {
                    local.push(Diagnostic::warning(
                        codes::INVALID_COMPONENT,
                        node.span(),
                        "a component library only has `[component]` and `[style]` definitions: this is ignored",
                    ));
                }
                node => {
                    for children in crate::ast::child_lists(node) {
                        nested_definitions(children, &mut local);
                    }
                }
            }
        }
        for diag in &mut local {
            diag.file = file.cloned();
        }
        diags.extend(local);
    }
    if defs.is_empty() {
        return (Components::default(), diags);
    }

    // A component is a block when its content has blocks.
    for (def, at) in defs.iter_mut().zip(&found) {
        let nodes = match at.doc {
            0 => &document.children,
            i => &libraries[i - 1].document.children,
        };
        if let Node::Element(element) = &nodes[at.node] {
            def.block = element.children.iter().any(is_block);
        }
    }
    let blocks: Vec<bool> = defs.iter().map(|def| def.block).collect();
    let hosts: Vec<bool> = defs.iter().map(|def| def.host).collect();
    let mut refer = |element: &mut Element| {
        if element.component.is_none()
            && let Some(&index) = names.get(&element.name)
        {
            element.user = Some(UserRef {
                index,
                block: blocks[index as usize],
                host: hosts[index as usize],
            });
        }
    };
    each_element_mut(&mut document.children, &mut refer);
    for library in libraries.iter_mut() {
        each_element_mut(&mut library.document.children, &mut refer);
    }

    // Bodies, now linked.
    for (def, at) in defs.iter_mut().zip(&found) {
        let nodes = match at.doc {
            0 => &document.children,
            i => &libraries[i - 1].document.children,
        };
        if let Node::Element(element) = &nodes[at.node] {
            def.body.clone_from(&element.children);
            if def.host && !def.body.iter().any(shows) {
                def.body.push(slot(def.span));
            }
            def.weight = weight(&def.body);
        }
    }

    // Cycles.
    let uses: Vec<Vec<u32>> = defs
        .iter()
        .map(|def| {
            let mut list = Vec::new();
            crate::ast::walk(&def.body, &mut |node| {
                if let Node::Element(Element { user: Some(user), .. }) = node {
                    list.push(user.index);
                }
            });
            list
        })
        .collect();
    for (start, def) in defs.iter_mut().enumerate() {
        if reaches(&uses, start as u32, start as u32) {
            def.recursive = true;
            let mut diag = Diagnostic::error(
                codes::RECURSIVE_COMPONENT,
                def.span,
                format!("`[{}]` uses itself, so it can never finish", def.name),
            )
            .with_hint("a component cannot contain itself, directly or through others");
            diag.file.clone_from(&def.file);
            diags.push(diag);
        }
    }
    limits(&defs, &uses, &document.children, &mut diags);
    (
        Components {
            defs,
            styles: Styles::new(),
        },
        diags,
    )
}

/// What a list of nodes costs when rendered, at most (every branch, one
/// pass of each `[each]`): `base` plus `slot` times the content given to the
/// component they are in.
#[derive(Clone, Copy, Default)]
struct Cost {
    base: u64,
    slot: u64,
}

fn cost(nodes: &[Node], defs: &[Definition], costs: &[Cost]) -> Cost {
    let mut total = Cost::default();
    let mut add = |part: Cost| {
        total.base = total.base.saturating_add(part.base);
        total.slot = total.slot.saturating_add(part.slot);
    };
    for node in nodes {
        match node {
            Node::Element(element) => {
                let open = element.open_span.len() as u64;
                let inner = cost(&element.children, defs, costs);
                match (element.user, element.component.map(|component| component.name)) {
                    (Some(user), _) if !defs[user.index as usize].recursive => {
                        let callee = costs[user.index as usize];
                        let given = inner.base.saturating_add(EXPANSION_COST as u64);
                        add(Cost {
                            base: open
                                .saturating_add(callee.base)
                                .saturating_add(callee.slot.saturating_mul(given)),
                            slot: callee.slot.saturating_mul(inner.slot),
                        });
                    }
                    (Some(_), _) | (None, Some("component" | "prop" | "style")) => add(Cost { base: open, slot: 0 }),
                    (None, Some("slot")) => add(Cost {
                        base: open.saturating_add(inner.base),
                        slot: inner.slot.saturating_add(1),
                    }),
                    _ => add(Cost {
                        base: open.saturating_add(inner.base),
                        slot: inner.slot,
                    }),
                }
            }
            node => {
                let lists = crate::ast::child_lists(node);
                if lists.is_empty() {
                    add(Cost {
                        base: node.span().len() as u64,
                        slot: 0,
                    });
                }
                for children in lists {
                    add(cost(children, defs, costs));
                }
            }
        }
    }
    total
}

/// Warns about components that nest deeper than [`MAX_DEPTH`] or expand to
/// more than [`MAX_EXPANSION`], and about a document that does: rendering
/// stops there, so part of them would silently never show.
fn limits(defs: &[Definition], uses: &[Vec<u32>], document: &[Node], diags: &mut Vec<Diagnostic>) {
    // Without cycles, the uses form a DAG: measure each component after the
    // ones it uses (Kahn's algorithm, so long chains need no deep recursion).
    let n = defs.len();
    let mut pending: Vec<usize> = vec![0; n];
    let mut callers: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, list) in uses.iter().enumerate() {
        if defs[i].recursive {
            continue;
        }
        let mut list: Vec<usize> = list
            .iter()
            .map(|&used| used as usize)
            .filter(|&used| !defs[used].recursive)
            .collect();
        list.sort_unstable();
        list.dedup();
        pending[i] = list.len();
        for used in list {
            callers[used].push(i);
        }
    }
    let mut ready: Vec<usize> = (0..n).filter(|&i| !defs[i].recursive && pending[i] == 0).collect();
    let mut depths = vec![0usize; n];
    let mut costs = vec![Cost::default(); n];
    while let Some(i) = ready.pop() {
        let def = &defs[i];
        depths[i] = 1 + uses[i]
            .iter()
            .filter(|&&used| !defs[used as usize].recursive)
            .map(|&used| depths[used as usize])
            .max()
            .unwrap_or(0);
        let mut measured = cost(&def.body, defs, &costs);
        measured.base = measured.base.saturating_add(EXPANSION_COST as u64);
        costs[i] = measured;
        let mut warn = |message: String, hint: &str| {
            let mut diag = Diagnostic::warning(codes::COMPONENT_LIMIT, def.span, message).with_hint(hint.to_owned());
            diag.file.clone_from(&def.file);
            diags.push(diag);
        };
        if depths[i] > MAX_DEPTH {
            warn(
                format!(
                    "`[{}]` nests {} components deep, but rendering stops at {MAX_DEPTH}: the innermost never show",
                    def.name, depths[i]
                ),
                "use fewer components inside one another",
            );
        }
        if measured.base > MAX_EXPANSION as u64 {
            warn(
                format!(
                    "`[{}]` expands to more than a render allows ({} MiB): part of it never shows",
                    def.name,
                    MAX_EXPANSION >> 20
                ),
                "it uses components (or `[slot]`) many times inside one another",
            );
        }
        for &user in &callers[i] {
            pending[user] -= 1;
            if pending[user] == 0 {
                ready.push(user);
            }
        }
    }
    // The document: warn at the first top-level node past the budget. Only
    // what its components add counts, not its own text.
    let mut total: u64 = 0;
    for node in document {
        let expanded = cost(std::slice::from_ref(node), defs, &costs)
            .base
            .saturating_sub(node.span().len() as u64);
        total = total.saturating_add(expanded);
        if total > MAX_EXPANSION as u64 {
            diags.push(
                Diagnostic::warning(
                    codes::COMPONENT_LIMIT,
                    node.span(),
                    format!(
                        "the document expands its components to more than a render allows ({} MiB): from here on, part of it never shows",
                        MAX_EXPANSION >> 20
                    ),
                )
                .with_hint("use fewer or smaller components"),
            );
            break;
        }
    }
}

/// Whether a `[component]` is drawn by the platform.
fn host(element: &Element) -> bool {
    literal(element, "host").is_some_and(|value| value.is_empty() || value == "true")
}

/// Whether part of a component's content shows anything.
fn shows(node: &Node) -> bool {
    match node {
        Node::Element(element) => !is(element, "prop"),
        node => crate::eval::has_content(std::slice::from_ref(node)),
    }
}

/// `[slot]`, the content of a host that has none of its own.
fn slot(span: Span) -> Node {
    let at = Span::point(span.start());
    Node::Element(Element {
        name: "slot".to_owned(),
        name_span: at,
        default: None,
        attrs: Vec::new(),
        children: Vec::new(),
        self_closing: false,
        open: true,
        closed: true,
        open_span: at,
        span: at,
        component: crate::catalog::get("slot"),
        user: None,
        style: None,
    })
}

fn is(element: &Element, name: &str) -> bool {
    element.component.is_some_and(|component| component.name == name)
}

fn is_block(node: &Node) -> bool {
    match node {
        Node::Element(element) => {
            element
                .component
                .is_some_and(|component| component.block && component.name != "prop")
                || element.user.is_some_and(|user| user.block)
        }
        Node::If(node) => node.branches.iter().any(|branch| branch.children.iter().any(is_block)),
        Node::Each(node) => node.children.iter().any(is_block),
        _ => false,
    }
}

/// Whether `from` uses `target`, directly or not.
fn reaches(uses: &[Vec<u32>], from: u32, target: u32) -> bool {
    let mut seen = vec![false; uses.len()];
    let mut stack = uses[from as usize].clone();
    while let Some(next) = stack.pop() {
        if next == target {
            return true;
        }
        if !std::mem::replace(&mut seen[next as usize], true) {
            stack.extend(&uses[next as usize]);
        }
    }
    false
}

fn nested_definitions(nodes: &[Node], diags: &mut Vec<Diagnostic>) {
    crate::ast::walk(nodes, &mut |node| {
        if let Node::Element(element) = node
            && is(element, "component")
        {
            diags.push(
                Diagnostic::error(
                    codes::INVALID_COMPONENT,
                    element.name_span,
                    "`[component]` definitions go at the top level of the document",
                )
                .with_hint("move it out of the tags around it"),
            );
        }
    });
}

pub(crate) fn each_element_mut(nodes: &mut [Node], f: &mut impl FnMut(&mut Element)) {
    for node in nodes {
        match node {
            Node::Element(element) => {
                f(element);
                each_element_mut(&mut element.children, f);
            }
            Node::If(node) => {
                for branch in &mut node.branches {
                    each_element_mut(&mut branch.children, f);
                }
                if let Some(otherwise) = &mut node.otherwise {
                    each_element_mut(otherwise, f);
                }
            }
            Node::Each(node) => {
                each_element_mut(&mut node.children, f);
                if let Some(empty) = &mut node.empty {
                    each_element_mut(empty, f);
                }
            }
            _ => {}
        }
    }
}

/// A literal attribute value as text.
fn literal(element: &Element, name: &str) -> Option<String> {
    let value = match element.attrs.iter().rev().find(|attr| attr.name == name) {
        Some(attr) => &attr.value,
        None if name == "name" => &element.default.as_ref()?.value,
        None => return None,
    };
    match value {
        AttrValue::Text { value, .. } => Some(value.trim().to_owned()),
        AttrValue::Flag => Some(String::new()),
        _ => None,
    }
}

fn attr_span(element: &Element, name: &str) -> Span {
    element
        .attrs
        .iter()
        .rev()
        .find(|attr| attr.name == name)
        .map(|attr| attr.value_span)
        .or_else(|| {
            (name == "name")
                .then(|| element.default.as_ref().map(|attr| attr.value_span))
                .flatten()
        })
        .unwrap_or(element.open_span)
}

fn definition(
    element: &Element,
    source: &Arc<str>,
    file: Option<&String>,
    diags: &mut Vec<Diagnostic>,
) -> Option<Definition> {
    let span = attr_span(element, "name");
    let Some(name) = literal(element, "name").filter(|name| !name.is_empty()) else {
        // The checker reports a missing or dynamic name.
        return None;
    };
    if !valid_name(&name) {
        diags.push(
            Diagnostic::error(
                codes::INVALID_COMPONENT,
                span,
                format!("`{name}` is not a valid component name"),
            )
            .with_hint("use lowercase letters, digits and at least one `-`, such as `user-card`"),
        );
        return None;
    }
    if crate::catalog::get(&name).is_some() {
        diags.push(
            Diagnostic::error(
                codes::INVALID_COMPONENT,
                span,
                format!("`[{name}]` is an official component"),
            )
            .with_hint(format!("give your component another name, such as `my-{name}`")),
        );
        return None;
    }
    let mut props: Vec<PropDef> = Vec::new();
    for child in &element.children {
        let Node::Element(prop) = child else {
            continue;
        };
        if !is(prop, "prop") {
            continue;
        }
        let Some(def) = prop_def(prop, diags) else {
            continue;
        };
        if host(element)
            && let Some(problem) = host_prop(&def.name)
        {
            diags.push(
                Diagnostic::error(codes::INVALID_COMPONENT, attr_span(prop, "name"), problem)
                    .with_hint("give the prop another name"),
            );
            continue;
        }
        if props.iter().any(|other| other.name == def.name) {
            diags.push(Diagnostic::error(
                codes::INVALID_COMPONENT,
                attr_span(prop, "name"),
                format!("the prop `{}` is declared twice", def.name),
            ));
            continue;
        }
        props.push(def);
    }
    Some(Definition {
        name,
        doc: literal(element, "doc"),
        props,
        body: Vec::new(),
        source: source.clone(),
        file: file.cloned(),
        block: false,
        host: host(element),
        recursive: false,
        weight: 0,
        span,
    })
}

/// Why a host cannot have a prop with this name.
fn host_prop(name: &str) -> Option<String> {
    if HOST_RESERVED.contains(&name) {
        return Some(format!(
            "a `host` component cannot have a prop `{name}`: platforms use it"
        ));
    }
    name.bytes()
        .any(|c| c.is_ascii_uppercase())
        .then(|| format!("props are written in lowercase: `{name}` would never be set"))
}

fn prop_def(element: &Element, diags: &mut Vec<Diagnostic>) -> Option<PropDef> {
    let name = literal(element, "name").filter(|name| crate::style::ident(name))?;
    let kind = literal(element, "type").unwrap_or_else(|| "text".to_owned());
    let ty = match kind.as_str() {
        "enum" => {
            let values: Vec<String> = literal(element, "values")
                .map(|values| {
                    values
                        .split(',')
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            if values.is_empty() {
                diags.push(
                    Diagnostic::error(
                        codes::INVALID_COMPONENT,
                        element.open_span,
                        format!("the `enum` prop `{name}` needs its `values`"),
                    )
                    .with_hint("for example `values=\"sm, md, lg\"`"),
                );
                return None;
            }
            PropType::Enum(values)
        }
        kind => PropType::Ty(ty_named(kind)?),
    };
    if element.attr("values").is_some() && !matches!(ty, PropType::Enum(_)) {
        diags.push(
            Diagnostic::warning(
                codes::INVALID_COMPONENT,
                attr_span(element, "values"),
                "`values` only applies to `type=enum`",
            )
            .with_hint("add `type=enum`"),
        );
    }
    let required = literal(element, "required").is_some_and(|value| value.is_empty() || value == "true");
    let default = match element.attrs.iter().rev().find(|attr| attr.name == "default") {
        None => None,
        Some(attr) => {
            let value = (matches!(attr.value, AttrValue::Text { .. }))
                .then(|| {
                    static NULL: Value = Value::Null;
                    resolve::prop_value(&ty, &attr.value, &Scope::new(&NULL)).map(Cow::into_owned)
                })
                .flatten();
            if value.is_none() {
                diags.push(
                    Diagnostic::error(
                        codes::INVALID_COMPONENT,
                        attr.value_span,
                        format!("the default of `{name}` is not a valid `{kind}`"),
                    )
                    .with_hint("write a literal value of the prop's type"),
                );
            }
            value
        }
    };
    if required && default.is_some() {
        diags.push(Diagnostic::warning(
            codes::INVALID_COMPONENT,
            element.open_span,
            format!("`{name}` is required, so its default is never used"),
        ));
    }
    Some(PropDef {
        name,
        ty,
        required,
        default,
        doc: literal(element, "doc"),
    })
}

/// The catalog type of a `[prop type=…]`.
fn ty_named(name: &str) -> Option<Ty> {
    Some(match name {
        "text" => Ty::Text,
        "url" => Ty::Url,
        "color" => Ty::Color,
        "length" => Ty::Length,
        "space" => Ty::Space,
        "size" => Ty::Size,
        "int" => Ty::Int,
        "number" => Ty::Number,
        "bool" => Ty::Bool,
        "ident" => Ty::Ident,
        "any" => Ty::Any,
        "options" => Ty::Options,
        _ => return None,
    })
}

impl PropDef {
    /// The prop as a catalog attribute, for checking literal values. `Enum`
    /// values are checked apart.
    pub fn spec(&self) -> AttrSpec {
        AttrSpec {
            name: "",
            ty: match self.ty {
                PropType::Ty(ty) => ty,
                PropType::Enum(_) => Ty::Text,
            },
            required: self.required,
            default: None,
            doc: "",
        }
    }
}

/// The value given to each prop of a use (the last attribute of a name
/// wins; `[user-card=…]` sets the first prop), validated by type, else its
/// default, else `null`. Evaluated where the component is used.
pub fn args<'a>(def: &'a Definition, element: &'a Element, scope: &Scope<'a>) -> Vec<(&'a str, Cow<'a, Value>)> {
    def.props
        .iter()
        .enumerate()
        .map(|(i, prop)| {
            let given = element
                .attrs
                .iter()
                .rev()
                .find(|attr| attr.name == prop.name)
                .map(|attr| &attr.value)
                .or_else(|| {
                    (i == 0)
                        .then(|| element.default.as_ref().map(|attr| &attr.value))
                        .flatten()
                });
            let value = given
                // For a platform, `null` is "not given", not an empty text.
                .filter(|value| !def.host || !resolve::is_null(value, scope))
                .and_then(|value| resolve::prop_value(&prop.ty, value, scope))
                .or_else(|| prop.default.as_ref().map(Cow::Borrowed))
                .unwrap_or(Cow::Owned(Value::Null));
            (prop.name.as_str(), value)
        })
        .collect()
}
