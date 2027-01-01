//! Compiled templates for renderers that write text: the output of whatever
//! does not depend on data is written once, when compiling.
//!
//! Unstable: it exists for `bbxlang-html` and may change in any version.
//! A renderer does not need it: reading the [`Tree`] is enough, and the only
//! choice for renderers that do not write text.
//!
//! A renderer implements [`Backend`]; [`Program`] calls it at compile time
//! for what is static and at render time for the rest. The plan has no rules
//! of its own: static output comes from the tree and the backend, run at
//! compile time; dynamic elements are resolved and opened by the same
//! functions at render time; and whatever the plan does not handle
//! (`[code]`, `[tabs]`, …) is rendered through the tree. A program always
//! renders exactly what [`Backend::tree`] renders (tested in
//! `bbxlang-html/tests/plan.rs`).

use std::borrow::Cow;

use serde_json::Value;

use crate::Template;
use crate::ast::{self, AttrValue, Expr, Node, UserRef};
use crate::catalog::{Component, Ty};
use crate::components::{self, Components};
use crate::eval::{self, MAX_ITEMS, Scope};
use crate::messages::Messages;
use crate::tree::{Builder, Edge, Element, Prop, Shows, Tree, boundary, childless, resolve};

/// Writes the view tree as text.
pub trait Backend {
    /// What [`Backend::open`] leaves to write after the children, when it does
    /// not depend on the props.
    type End: Copy;

    /// A whole tree.
    fn tree(&self, tree: &Tree<'_>, out: &mut String);

    /// Text, escaped.
    fn text(&self, text: &str, out: &mut String);

    /// A prop as JSON, escaped.
    fn json(&self, value: &Prop<'_>, out: &mut String);

    /// Everything before the children of an element.
    fn open(&self, element: &Element<'_, '_>, out: &mut String) -> Close<Self::End>;

    /// Everything after the children, for [`Close::Props`].
    fn close(&self, element: &Element<'_, '_>, out: &mut String);

    /// Everything after the children, for [`Close::End`].
    fn end(&self, end: Self::End, out: &mut String);
}

/// What comes after an element's children.
#[derive(Clone, Copy, Debug)]
pub enum Close<E> {
    /// Nothing: the element has no children, or they are already written.
    Done,
    End(E),
    /// Depends on the props.
    Props,
}

/// A template compiled for a backend. Run it with the template and the
/// backend it was compiled with.
#[derive(Debug)]
pub struct Program {
    plan: Plan,
    /// The compiled content of each user component.
    plans: Vec<Plan>,
}

impl Program {
    pub fn compile<B: Backend>(template: &Template, backend: &B) -> Self {
        let components = template.components();
        let messages = template.messages();
        let compile = |source: &str, nodes: &[Node]| {
            let cx = Cx {
                source,
                backend,
                components,
                messages,
                plans: &[],
            };
            sub(cx, nodes, true)
        };
        Self {
            plan: compile(template.source(), &template.ast().children),
            plans: components
                .defs
                .iter()
                .map(|def| compile(&def.source, &def.body))
                .collect(),
        }
    }

    pub fn run<B: Backend>(&self, template: &Template, backend: &B, data: &Value, out: &mut String) {
        let cx = Cx {
            source: template.source(),
            backend,
            components: template.components(),
            messages: template.messages(),
            plans: &self.plans,
        };
        run(&self.plan, cx, &mut Scope::new(data), &mut Vec::new(), out);
    }
}

/// What compiling and rendering a plan needs besides the nodes.
struct Cx<'c, B> {
    source: &'c str,
    backend: &'c B,
    components: &'c Components,
    messages: &'c Messages,
    /// The compiled content of each user component (empty while compiling).
    plans: &'c [Plan],
}

impl<B> Clone for Cx<'_, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B> Copy for Cx<'_, B> {}

/// A compiled list of nodes.
#[derive(Debug, Default)]
pub struct Plan(Vec<Op>);

#[derive(Debug)]
enum Op {
    /// Written at compile time.
    Static(String),
    /// `{{value}}`.
    Value(Expr),
    If {
        branches: Vec<(Expr, Plan)>,
        otherwise: Plan,
    },
    Each {
        list: Expr,
        alias: String,
        index: String,
        body: Plan,
        empty: Plan,
    },
    /// An element whose props depend on data.
    Element {
        component: &'static Component,
        element: Box<ast::Element>,
        children: Plan,
    },
    /// An element with static tags that shows nothing without content.
    Content {
        open: String,
        children: Plan,
        close: String,
    },
    /// An element whose dynamic props only fill text: static text with holes.
    Holes {
        holes: Vec<Hole>,
        open: Vec<Piece>,
        /// `None` when the element has no children (void).
        children: Option<Plan>,
        close: Vec<Piece>,
        /// How to render it when a hole is empty, if that changes the tags.
        empty: Option<(&'static Component, Box<ast::Element>)>,
    },
    /// Rendered through the tree.
    Tree(Box<Node>),
    /// A use of a user component; `slot` is the content it is given.
    User {
        user: UserRef,
        element: Box<ast::Element>,
        slot: Plan,
    },
    /// `[slot]`, with its own content.
    Slot(Plan),
}

/// A dynamic attribute whose prop is written as text (or JSON) in the output.
#[derive(Debug)]
struct Hole {
    component: &'static Component,
    name: String,
    value: AttrValue,
    json: bool,
}

#[derive(Debug)]
enum Piece {
    Static(String),
    /// The prop of `holes[i]`.
    Hole(usize),
}

impl Plan {
    fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some(Op::Static(last)) = self.0.last_mut() {
            last.push_str(text);
        } else {
            self.0.push(Op::Static(text.to_owned()));
        }
    }

    /// Mirrors [`Builder::nodes`].
    fn nodes(&mut self, cx: Cx<'_, impl Backend>, nodes: &[Node], block: bool) {
        for (i, node) in nodes.iter().enumerate() {
            if let Node::Text { value, .. } = node {
                let edge = if block { Edge::Hard } else { Edge::None };
                let lead = if i == 0 { edge } else { boundary(&nodes[i - 1]) };
                let trail = nodes.get(i + 1).map_or(edge, boundary);
                self.text(&fragment(cx, |builder, _| {
                    builder.text_with_breaks(value, lead, trail);
                }));
                continue;
            }
            self.node(cx, node);
        }
    }

    /// Mirrors [`Builder::node`].
    fn node(&mut self, cx: Cx<'_, impl Backend>, node: &Node) {
        match node {
            Node::Text { .. } | Node::Comment { .. } => {
                self.text(&fragment(cx, |builder, scope| builder.node(node, scope)));
            }
            _ if is_static(node) => self.text(&fragment(cx, |builder, scope| builder.node(node, scope))),
            Node::Value { expr, .. } => self.0.push(Op::Value(expr.clone())),
            Node::If(node) => self.0.push(Op::If {
                branches: node
                    .branches
                    .iter()
                    .map(|branch| (branch.cond.clone(), sub(cx, &branch.children, true)))
                    .collect(),
                otherwise: sub(cx, node.otherwise.as_deref().unwrap_or_default(), true),
            }),
            Node::Each(node) => self.0.push(Op::Each {
                list: node.list.clone(),
                alias: node.alias.clone(),
                index: node.index.clone(),
                body: sub(cx, &node.children, true),
                empty: sub(cx, node.empty.as_deref().unwrap_or_default(), true),
            }),
            Node::Element(element) => {
                if let Some(user) = element.user {
                    self.0.push(Op::User {
                        user,
                        element: Box::new(element.clone()),
                        slot: sub(cx, &element.children, true),
                    });
                    return;
                }
                if let Some(component) = element.component {
                    // Definitions render where they are used.
                    if matches!(component.name, "component" | "prop" | "style") {
                        return;
                    }
                    if component.name == "slot" {
                        self.0.push(Op::Slot(sub(cx, &element.children, true)));
                        return;
                    }
                    self.element(cx, component, element, node);
                    return;
                }
                // Unknown tags are text around their content.
                self.text(&escaped(cx, element.open_span.slice(cx.source)));
                self.nodes(cx, &element.children, false);
                if element.closed && !element.self_closing && !element.open {
                    self.text(&escaped(cx, &format!("[/{}]", element.name)));
                }
            }
        }
    }

    fn element(
        &mut self,
        cx: Cx<'_, impl Backend>,
        component: &'static Component,
        element: &ast::Element,
        node: &Node,
    ) {
        // Their children are not a list of nodes: the tree handles them.
        if matches!(
            component.name,
            "code" | "icode" | "raw" | "noparse" | "tabs" | "bracket"
        ) {
            self.0.push(Op::Tree(Box::new(node.clone())));
            return;
        }
        let void = childless(component.name);
        let children = if void {
            Plan::default()
        } else {
            sub(cx, &element.children, component.block)
        };
        if !static_props(component, element) {
            let children = match holes(cx, component, element, children) {
                Ok(op) => {
                    self.0.push(op);
                    return;
                }
                Err(children) => children,
            };
            self.0.push(Op::Element {
                component,
                element: Box::new(element.clone()),
                children,
            });
            return;
        }
        // Props known now: the tags are static, only the children are not.
        let null = Value::Null;
        let scope = Scope::new(&null);
        let mut props = Vec::new();
        resolve::props(
            component,
            element,
            &cx.components.styles,
            cx.messages,
            &scope,
            &mut props,
        );
        let shows = Shows::of(component.name, &props);
        if shows == Shows::Nothing {
            return;
        }
        let element = Element::detached(component, &props);
        let mut open = String::new();
        let close_with = cx.backend.open(&element, &mut open);
        if shows == Shows::Content && !matches!(close_with, Close::Done) {
            let mut close = String::new();
            write_close(cx, &element, close_with, &mut close);
            self.0.push(Op::Content { open, children, close });
            return;
        }
        self.text(&open);
        if matches!(close_with, Close::Done) {
            return;
        }
        self.0.extend(children.0);
        let mut close = String::new();
        write_close(cx, &element, close_with, &mut close);
        self.text(&close);
    }
}

/// Numbers that stand for the dynamic props while compiling: they print the
/// same as text and as JSON, and appear nowhere else.
const SENTINEL: i64 = 7_390_214_865_301_000;

/// Compiles an element whose dynamic props only fill text into static HTML
/// with holes. Gives the children back when that would not render exactly
/// like the tree.
fn holes(
    cx: Cx<'_, impl Backend>,
    component: &'static Component,
    element: &ast::Element,
    children: Plan,
) -> Result<Op, Plan> {
    match hole_pieces(cx, component, element) {
        Some(pieces) => Ok(Op::Holes {
            holes: pieces.holes,
            open: pieces.open,
            children: pieces.has_children.then_some(children),
            close: pieces.close,
            empty: pieces.empty_differs.then(|| (component, Box::new(element.clone()))),
        }),
        None => Err(children),
    }
}

struct HolePieces {
    holes: Vec<Hole>,
    open: Vec<Piece>,
    close: Vec<Piece>,
    has_children: bool,
    /// Whether the tags are others when a hole is empty.
    empty_differs: bool,
}

fn hole_pieces(cx: Cx<'_, impl Backend>, component: &'static Component, element: &ast::Element) -> Option<HolePieces> {
    if component.content_attr.is_some() && !element.children.iter().all(is_static) {
        return None;
    }
    if Shows::varies(component.name) {
        return None;
    }
    // Every attribute, as `props` reads it (the default one first).
    let attrs: Vec<(&str, &AttrValue)> = element
        .default
        .iter()
        .filter_map(|attr| Some((component.default_attr?, &attr.value)))
        .chain(element.attrs.iter().map(|attr| (attr.name.as_str(), &attr.value)))
        .collect();
    let mut holes = Vec::new();
    for (i, (name, value)) in attrs.iter().enumerate() {
        if static_value(value) {
            continue;
        }
        // A repeated attribute: the last one wins, leave it to the tree.
        if attrs[i + 1..].iter().any(|(other, _)| other == name) || attrs[..i].iter().any(|(other, _)| other == name) {
            return None;
        }
        let json = match resolve::attr_type(component, name)? {
            Ty::Text => false,
            Ty::Any => true,
            _ => return None,
        };
        holes.push(Hole {
            component,
            name: (*name).to_owned(),
            value: (*value).clone(),
            json,
        });
    }

    // The element with a static stand-in for each hole: same props present.
    let mut stand_in = element.clone();
    for attr in stand_in.default.iter_mut().chain(stand_in.attrs.iter_mut()) {
        if !static_value(&attr.value) {
            attr.value = AttrValue::Text {
                value: "x".to_owned(),
                quoted: true,
            };
        }
    }
    let null = Value::Null;
    let scope = Scope::new(&null);
    let mut props = Vec::new();
    resolve::props(
        component,
        &stand_in,
        &cx.components.styles,
        cx.messages,
        &scope,
        &mut props,
    );
    let mut slots = Vec::new();
    for hole in &holes {
        let name = component.attr(&hole.name)?.name;
        slots.push(props.iter().position(|(key, _)| *key == name)?);
    }

    let render = |values: &[Prop<'_>]| {
        let mut props = props.clone();
        for (slot, value) in slots.iter().zip(values) {
            props[*slot].1 = value.clone();
        }
        let element = Element::detached(component, &props);
        let mut open = String::new();
        let close_with = cx.backend.open(&element, &mut open);
        let mut close = String::new();
        write_close(cx, &element, close_with, &mut close);
        (open, close, !matches!(close_with, Close::Done))
    };
    let sentinels: Vec<Prop<'_>> = (0..holes.len()).map(|i| Prop::Int(SENTINEL + i as i64)).collect();
    let (open, close, has_children) = render(&sentinels);
    let open = split(&open, holes.len());
    let close = split(&close, holes.len());
    // A value that is not written decides something else, such as which option
    // of a select is chosen: no stand-in tells which.
    let written = |i: usize| {
        open.iter()
            .chain(&close)
            .any(|piece| matches!(piece, Piece::Hole(at) if *at == i))
    };
    if !(0..holes.len()).all(written) {
        return None;
    }

    // Check each hole with values that could change more than the text.
    let text_values = [Prop::Text(Cow::Borrowed("<a&\"'b>"))];
    let json_values = [
        Prop::Text(Cow::Borrowed("q\"t")),
        Prop::Bool(false),
        Prop::Bool(true),
        Prop::Int(0),
        Prop::Int(-3),
        Prop::Json(Cow::Owned(Value::Null)),
        Prop::Json(Cow::Owned(serde_json::json!({ "a": "<x>" }))),
    ];
    let same = |values: &[Prop<'_>]| {
        let (real_open, real_close, real_children) = render(values);
        real_children == has_children
            && real_open == fill(cx, &open, values, &holes)
            && real_close == fill(cx, &close, values, &holes)
    };
    let mut empty_differs = false;
    for (i, hole) in holes.iter().enumerate() {
        if !hole.json {
            let mut values = sentinels.clone();
            values[i] = Prop::Text(Cow::Borrowed(""));
            empty_differs |= !same(&values);
        }
        let tests: &[Prop<'_>] = if hole.json { &json_values } else { &text_values };
        for test in tests {
            let mut values = sentinels.clone();
            values[i] = test.clone();
            if !same(&values) {
                return None;
            }
        }
    }
    Some(HolePieces {
        holes,
        open,
        close,
        has_children,
        empty_differs,
    })
}

/// Splits HTML at the sentinels.
fn split(html: &str, holes: usize) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut rest = html;
    loop {
        let next = (0..holes)
            .filter_map(|i| {
                let mark = (SENTINEL + i as i64).to_string();
                rest.find(&mark).map(|at| (at, i, mark.len()))
            })
            .min_by_key(|(at, _, _)| *at);
        let Some((at, i, len)) = next else {
            break;
        };
        if at > 0 {
            pieces.push(Piece::Static(rest[..at].to_owned()));
        }
        pieces.push(Piece::Hole(i));
        rest = &rest[at + len..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Static(rest.to_owned()));
    }
    pieces
}

/// The output of pieces with these props in the holes.
fn fill(cx: Cx<'_, impl Backend>, pieces: &[Piece], values: &[Prop<'_>], holes: &[Hole]) -> String {
    let mut out = String::new();
    write_pieces(cx, pieces, values, holes, &mut out);
    out
}

fn write_pieces(cx: Cx<'_, impl Backend>, pieces: &[Piece], values: &[Prop<'_>], holes: &[Hole], out: &mut String) {
    for piece in pieces {
        match piece {
            Piece::Static(text) => out.push_str(text),
            Piece::Hole(i) => {
                let value = &values[*i];
                if holes[*i].json {
                    cx.backend.json(value, out);
                } else {
                    cx.backend.text(&value.text(), out);
                }
            }
        }
    }
}

fn sub(cx: Cx<'_, impl Backend>, nodes: &[Node], block: bool) -> Plan {
    let mut plan = Plan::default();
    plan.nodes(cx, nodes, block);
    plan
}

fn escaped(cx: Cx<'_, impl Backend>, text: &str) -> String {
    let mut out = String::new();
    cx.backend.text(text, &mut out);
    out
}

/// The output of what `build` adds to a tree, with no data.
fn fragment<'a>(cx: Cx<'a, impl Backend>, build: impl FnOnce(&mut Builder<'a>, &mut Scope<'a>)) -> String {
    static NULL: Value = Value::Null;
    let mut scope = Scope::new(&NULL);
    let mut builder = Builder::new(cx.source, cx.components, cx.messages);
    build(&mut builder, &mut scope);
    let mut out = String::new();
    cx.backend.tree(&builder.finish(), &mut out);
    out
}

/// Whether a node renders the same whatever the data.
fn is_static(node: &Node) -> bool {
    match node {
        Node::Text { .. } | Node::Comment { .. } => true,
        Node::Value { .. } | Node::If(_) | Node::Each(_) => false,
        Node::Element(element) if element.user.is_some() => false,
        Node::Element(element) if element.component.is_some_and(|c| c.name == "slot") => false,
        Node::Element(element) => {
            element
                .default
                .iter()
                .chain(&element.attrs)
                .all(|attr| static_value(&attr.value))
                && element.children.iter().all(is_static)
        }
    }
}

/// Whether the props of an element are known without data.
fn static_props(component: &Component, element: &ast::Element) -> bool {
    let attrs = element
        .default
        .iter()
        .chain(&element.attrs)
        .all(|attr| static_value(&attr.value));
    // The content may be a prop (`[img]{{url}}[/img]`).
    let content = component.content_attr.is_none() || element.children.iter().all(is_static);
    attrs && content
}

fn static_value(value: &AttrValue) -> bool {
    match value {
        AttrValue::Flag | AttrValue::Text { .. } => true,
        AttrValue::Template { .. } => false,
        AttrValue::Expr { expr } => matches!(expr, Expr::Literal { .. }),
    }
}

/// Renders a plan. `props` is scratch space for dynamic elements.
fn run<'a>(
    plan: &'a Plan,
    cx: Cx<'a, impl Backend>,
    scope: &mut Scope<'a>,
    props: &mut Vec<(&'static str, Prop<'a>)>,
    out: &mut String,
) {
    for op in &plan.0 {
        match op {
            Op::Static(text) => out.push_str(text),
            Op::Value(expr) => match scope.eval(expr) {
                Cow::Borrowed(Value::String(text)) => cx.backend.text(text, out),
                value => cx.backend.text(&eval::text_of(&value), out),
            },
            Op::If { branches, otherwise } => {
                let chosen = branches
                    .iter()
                    .find(|(cond, _)| eval::truthy(&scope.eval(cond)))
                    .map_or(otherwise, |(_, plan)| plan);
                run(chosen, cx, scope, props, out);
            }
            Op::Each {
                list,
                alias,
                index,
                body,
                empty,
            } => match scope.eval(list) {
                Cow::Borrowed(Value::Array(items)) if !items.is_empty() => {
                    let count = items.len().min(MAX_ITEMS);
                    for (i, item) in items.iter().take(MAX_ITEMS).enumerate() {
                        scope.push_item(alias, item, index, i, count);
                        run(body, cx, scope, props, out);
                        scope.pop_item();
                    }
                }
                _ => run(empty, cx, scope, props, out),
            },
            Op::Element {
                component,
                element,
                children,
            } => {
                dynamic(cx, component, element, Some(children), scope, props, out);
            }
            Op::Content { open, children, close } => {
                let start = out.len();
                out.push_str(open);
                let inside = out.len();
                run(children, cx, scope, props, out);
                if out[inside..].trim().is_empty() {
                    out.truncate(start);
                } else {
                    out.push_str(close);
                }
            }
            Op::Holes {
                holes,
                open,
                children,
                close,
                empty,
            } => {
                if let Some((component, element)) = empty
                    && holes.iter().any(|hole| hole.is_empty(scope))
                {
                    dynamic(cx, component, element, children.as_ref(), scope, props, out);
                    continue;
                }
                // Holes are evaluated where they are written: the scope is
                // the same before and after the children.
                write_holes(cx, open, holes, scope, out);
                if let Some(children) = children {
                    run(children, cx, scope, props, out);
                }
                write_holes(cx, close, holes, scope, out);
            }
            Op::Tree(node) => tree(cx, node, scope, out),
            Op::User { user, element, slot } => {
                let def = cx.components.def(*user);
                if def.recursive || scope.depth() >= components::MAX_DEPTH || !scope.spend(def.weight) {
                    continue;
                }
                let args = components::args(def, element, scope);
                scope.enter(args, &element.children, Some(slot), cx.source);
                let inner = Cx {
                    source: &def.source,
                    ..cx
                };
                run(&cx.plans[user.index as usize], inner, scope, props, out);
                scope.exit();
            }
            Op::Slot(fallback) => match scope.take_slot() {
                Some(hidden) if hidden.slot.filled => {
                    if scope.spend(hidden.slot.weight) {
                        let caller = Cx {
                            source: hidden.slot.source,
                            ..cx
                        };
                        if let Some(plan) = hidden.slot.plan {
                            run(plan, caller, scope, props, out);
                        } else {
                            let mut builder = Builder::new(caller.source, cx.components, cx.messages);
                            builder.nodes(hidden.slot.children, true, scope);
                            cx.backend.tree(&builder.finish(), out);
                        }
                    }
                    scope.restore(hidden);
                }
                Some(hidden) => {
                    scope.restore(hidden);
                    run(fallback, cx, scope, props, out);
                }
                None => run(fallback, cx, scope, props, out),
            },
        }
    }
}

/// Renders an element whose props depend on data.
fn dynamic<'a>(
    cx: Cx<'a, impl Backend>,
    component: &'static Component,
    element: &'a ast::Element,
    children: Option<&'a Plan>,
    scope: &mut Scope<'a>,
    props: &mut Vec<(&'static str, Prop<'a>)>,
    out: &mut String,
) {
    let start = out.len();
    let Some((after, shows)) = open(cx, component, element, scope, props, out) else {
        return;
    };
    let inside = out.len();
    if let Some(children) = children {
        run(children, cx, scope, props, out);
    }
    if shows == Shows::Content && out[inside..].trim().is_empty() {
        out.truncate(start);
        return;
    }
    match after {
        After::End(end) => cx.backend.end(end, out),
        After::Text(text) => out.push_str(&text),
    }
}

impl Hole {
    /// Whether its prop is an empty text now.
    fn is_empty(&self, scope: &Scope<'_>) -> bool {
        let empty = |expr: &Expr| match &*scope.eval(expr) {
            Value::Null => true,
            Value::String(text) => text.is_empty(),
            value => eval::text_of(value).is_empty(),
        };
        !self.json
            && match &self.value {
                AttrValue::Expr { expr } => empty(expr),
                AttrValue::Template { parts } => parts.iter().all(|part| match part {
                    ast::Part::Text { value } => value.is_empty(),
                    ast::Part::Expr { expr } => empty(expr),
                }),
                AttrValue::Flag | AttrValue::Text { .. } => false,
            }
    }
}

fn write_holes<'a>(
    cx: Cx<'a, impl Backend>,
    pieces: &'a [Piece],
    holes: &'a [Hole],
    scope: &Scope<'a>,
    out: &mut String,
) {
    for piece in pieces {
        match piece {
            Piece::Static(text) => out.push_str(text),
            Piece::Hole(i) => write_hole(cx, &holes[*i], scope, out),
        }
    }
}

/// A hole's prop, as the tree would hold it, written as text or JSON.
#[inline(never)]
fn write_hole<'a>(cx: Cx<'a, impl Backend>, hole: &'a Hole, scope: &Scope<'a>, out: &mut String) {
    if hole.json {
        if let Some((_, prop)) = resolve::attr_prop(hole.component, &hole.name, &hole.value, scope) {
            cx.backend.json(&prop, out);
        }
        return;
    }
    // A `text` prop is the value as text, unchanged: write it directly.
    match &hole.value {
        AttrValue::Expr { expr } => match scope.eval(expr) {
            Cow::Borrowed(Value::String(text)) => cx.backend.text(text, out),
            value => cx.backend.text(&eval::text_of(&value), out),
        },
        AttrValue::Template { parts } => {
            for part in parts {
                match part {
                    ast::Part::Text { value } => cx.backend.text(value, out),
                    ast::Part::Expr { expr } => match scope.eval(expr) {
                        Cow::Borrowed(Value::String(text)) => cx.backend.text(text, out),
                        value => cx.backend.text(&eval::text_of(&value), out),
                    },
                }
            }
        }
        AttrValue::Flag | AttrValue::Text { .. } => {
            if let Some((_, prop)) = resolve::attr_prop(hole.component, &hole.name, &hole.value, scope) {
                cx.backend.text(&prop.text(), out);
            }
        }
    }
}

fn write_close<B: Backend>(cx: Cx<'_, B>, element: &Element<'_, '_>, close: Close<B::End>, out: &mut String) {
    match close {
        Close::Done => {}
        Close::End(end) => cx.backend.end(end, out),
        Close::Props => cx.backend.close(element, out),
    }
}

/// What a dynamic element writes after its children.
enum After<E> {
    End(E),
    Text(String),
}

/// Resolves the props of a dynamic element and opens it. `None` when it has
/// no children to render.
#[inline(never)]
fn open<'a, B: Backend>(
    cx: Cx<'a, B>,
    component: &'static Component,
    element: &'a ast::Element,
    scope: &Scope<'a>,
    props: &mut Vec<(&'static str, Prop<'a>)>,
    out: &mut String,
) -> Option<(After<B::End>, Shows)> {
    let start = props.len();
    resolve::props(component, element, &cx.components.styles, cx.messages, scope, props);
    let shows = Shows::of(component.name, &props[start..]);
    if shows == Shows::Nothing {
        props.truncate(start);
        return None;
    }
    let view = Element::detached(component, &props[start..]);
    let after = match cx.backend.open(&view, out) {
        Close::Done => None,
        Close::End(end) => Some(After::End(end)),
        // The end shows its props: write it now.
        Close::Props => {
            let mut text = String::new();
            cx.backend.close(&view, &mut text);
            Some(After::Text(text))
        }
    };
    props.truncate(start);
    after.map(|after| (after, shows))
}

#[inline(never)]
fn tree<'a>(cx: Cx<'a, impl Backend>, node: &'a Node, scope: &mut Scope<'a>, out: &mut String) {
    let mut builder = Builder::new(cx.source, cx.components, cx.messages);
    builder.node(node, scope);
    let tree: Tree<'_> = builder.finish();
    cx.backend.tree(&tree, out);
}
