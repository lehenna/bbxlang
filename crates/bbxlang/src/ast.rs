//! Syntax tree. Serializes to JSON (`type`/`kind` tagged) for custom renderers.

use serde::Serialize;
use serde_json::Value;

use crate::source::Span;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Document {
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Node {
    /// Literal text, with `[[` / `]]` already unescaped.
    Text {
        value: String,
        span: Span,
    },
    /// `{{expression}}` in text.
    Value {
        expr: Expr,
        span: Span,
    },
    /// `[!-- … --]`. Never rendered.
    Comment {
        value: String,
        span: Span,
    },
    Element(Element),
    If(IfNode),
    Each(EachNode),
}

impl Node {
    pub fn span(&self) -> Span {
        match self {
            Node::Text { span, .. } | Node::Value { span, .. } | Node::Comment { span, .. } => *span,
            Node::Element(element) => element.span,
            Node::If(node) => node.span,
            Node::Each(node) => node.span,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    /// Lowercase tag name, as written (aliases are not resolved).
    pub name: String,
    pub name_span: Span,
    /// `[tag=value]` (the BBCode "default" attribute).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Attr>,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
    /// Written as `[tag /]`.
    pub self_closing: bool,
    /// A tag whose closing tag is optional (`[slot]`, a user component),
    /// written without one: it has no content.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
    /// `false` when the closing tag is missing (a syntax error).
    pub closed: bool,
    /// The opening tag, `[` to `]`.
    pub open_span: Span,
    pub span: Span,
    /// The official component (aliases resolved), looked up once while parsing.
    #[serde(skip)]
    pub component: Option<&'static crate::catalog::Component>,
    /// The user component it uses, set when linking (`crate::components`).
    #[serde(skip)]
    pub user: Option<UserRef>,
    /// The styles of its `style=`, set when linking (`crate::styles`).
    #[serde(skip)]
    pub style: Option<std::sync::Arc<crate::styles::Usage>>,
}

/// A use of a user component: its index among the definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserRef {
    pub index: u32,
    /// Its content has blocks: it is laid out like a block.
    pub block: bool,
    /// The platform draws it.
    pub host: bool,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&Attr> {
        self.attrs.iter().find(|attr| attr.name == name)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attr {
    pub name: String,
    pub value: AttrValue,
    pub span: Span,
    pub value_span: Span,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AttrValue {
    /// `required` (no value): `true`.
    Flag,
    /// `name=value` or `name="value"`.
    Text { value: String, quoted: bool },
    /// Text with `{{…}}` inside: `title="Hola {{user.name}}"`.
    Template { parts: Vec<Part> },
    /// `name={{expression}}`.
    Expr { expr: Expr },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Part {
    Text { value: String },
    Expr { expr: Expr },
}

#[derive(Clone, Debug, Serialize)]
pub struct IfNode {
    /// `[if]` followed by every `[elseif]`.
    pub branches: Vec<Branch>,
    /// `[else]` content.
    #[serde(rename = "else", skip_serializing_if = "Option::is_none")]
    pub otherwise: Option<Vec<Node>>,
    pub span: Span,
}

#[derive(Clone, Debug, Serialize)]
pub struct Branch {
    pub cond: Expr,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Clone, Debug, Serialize)]
pub struct EachNode {
    pub list: Expr,
    /// Loop variable (`as=`), `item` by default.
    #[serde(rename = "as")]
    pub alias: String,
    /// Index variable (`index=`), `index` by default.
    pub index: String,
    /// What identifies each item (`key=`): a field of it, such as `id` or
    /// `user.id`. `id` by default, when items have one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<EachKey>,
    pub children: Vec<Node>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty: Option<Vec<Node>>,
    pub span: Span,
}

/// `key=` of an `[each]`.
#[derive(Clone, Debug, Serialize)]
pub struct EachKey {
    pub field: String,
    pub span: Span,
}

impl EachKey {
    /// The value of the field in an item.
    pub fn of<'v>(&self, item: &'v Value) -> Option<&'v Value> {
        self.field.split('.').try_fold(item, |value, name| value.get(name))
    }
}

/// Expressions: paths, literals, `!`, `&&`, `||` and comparisons. Nothing else.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Expr {
    Path {
        segments: Vec<Segment>,
        span: Span,
    },
    Literal {
        value: Value,
        span: Span,
    },
    Not {
        expr: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Path { span, .. }
            | Expr::Literal { span, .. }
            | Expr::Not { span, .. }
            | Expr::Binary { span, .. } => *span,
        }
    }

    /// Calls `f` for every path in the expression.
    pub fn for_each_path<'a>(&'a self, f: &mut impl FnMut(&'a [Segment], Span)) {
        match self {
            Expr::Path { segments, span } => f(segments, *span),
            Expr::Literal { .. } => {}
            Expr::Not { expr, .. } => expr.for_each_path(f),
            Expr::Binary { left, right, .. } => {
                left.for_each_path(f);
                right.for_each_path(f);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Segment {
    Key(String),
    Index(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum BinaryOp {
    #[serde(rename = "||")]
    Or,
    #[serde(rename = "&&")]
    And,
    #[serde(rename = "==")]
    Eq,
    #[serde(rename = "!=")]
    Ne,
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Le,
    #[serde(rename = ">")]
    Gt,
    #[serde(rename = ">=")]
    Ge,
}

impl BinaryOp {
    pub fn as_str(self) -> &'static str {
        match self {
            BinaryOp::Or => "||",
            BinaryOp::And => "&&",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
        }
    }

    /// Binding power: `||` < `&&` < comparisons.
    pub fn precedence(self) -> u8 {
        match self {
            BinaryOp::Or => 1,
            BinaryOp::And => 2,
            _ => 3,
        }
    }
}

/// Visits every node depth-first; `f` gets the node and its ancestors' depth.
pub fn walk<'a>(nodes: &'a [Node], f: &mut impl FnMut(&'a Node)) {
    for node in nodes {
        f(node);
        for children in child_lists(node) {
            walk(children, f);
        }
    }
}

/// Every child list of a node (branch bodies, `[else]`, `[empty]`, …).
pub fn child_lists(node: &Node) -> Vec<&[Node]> {
    match node {
        Node::Element(element) => vec![&element.children],
        Node::If(node) => {
            let mut lists: Vec<&[Node]> = node.branches.iter().map(|b| b.children.as_slice()).collect();
            if let Some(otherwise) = &node.otherwise {
                lists.push(otherwise);
            }
            lists
        }
        Node::Each(node) => {
            let mut lists: Vec<&[Node]> = vec![&node.children];
            if let Some(empty) = &node.empty {
                lists.push(empty);
            }
            lists
        }
        _ => Vec::new(),
    }
}
