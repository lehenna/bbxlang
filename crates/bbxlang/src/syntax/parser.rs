//! Error-recovering parser. Never panics and always returns a document.
//!
//! It is iterative (an explicit stack of open tags), so deeply nested input
//! cannot overflow the call stack, and it scans text with `memchr`.

use crate::ast::{Attr, AttrValue, Branch, Document, EachKey, EachNode, Element, Expr, IfNode, Node, Part};
use crate::catalog;
use crate::diagnostics::{Diagnostic, codes};
use crate::source::Span;
use crate::syntax::expr::{self, is_name_char};

/// Maximum number of nested tags.
pub const MAX_DEPTH: usize = 128;

pub struct ParseOutput {
    pub document: Document,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn parse(source: &str) -> ParseOutput {
    let mut parser = Parser {
        src: source,
        b: source.as_bytes(),
        pos: 0,
        diags: Vec::new(),
        stack: vec![Frame {
            kind: FrameKind::Root,
            children: Vec::new(),
        }],
        text: String::new(),
        text_start: 0,
        defaulting: None,
        closed_optional: None,
    };
    parser.run();
    let children = parser.finish();
    ParseOutput {
        document: Document {
            children,
            span: Span::new(0, source.len()),
        },
        diagnostics: parser.diags,
    }
}

enum FrameKind {
    Root,
    Element(Element),
    If {
        start: usize,
        branches: Vec<Branch>,
        cond: Option<Expr>,
        branch_start: usize,
    },
    Each {
        start: usize,
        list: Expr,
        alias: String,
        index: String,
        key: Option<EachKey>,
        body: Option<Vec<Node>>,
    },
}

struct Frame {
    kind: FrameKind,
    /// Children of the active part (element body, current branch, `[empty]`).
    children: Vec<Node>,
}

impl Frame {
    fn closes_with(&self, name: &str) -> bool {
        match &self.kind {
            FrameKind::Root => false,
            FrameKind::Element(element) => canonical(&element.name) == canonical(name),
            FrameKind::If { .. } => name == "if",
            FrameKind::Each { .. } => name == "each",
        }
    }

    fn label(&self) -> String {
        match &self.kind {
            FrameKind::Root => String::new(),
            FrameKind::Element(element) => element.name.clone(),
            FrameKind::If { .. } => "if".to_owned(),
            FrameKind::Each { .. } => "each".to_owned(),
        }
    }

    fn open_span(&self) -> Span {
        match &self.kind {
            FrameKind::Root => Span::default(),
            FrameKind::Element(element) => element.open_span,
            FrameKind::If { start, .. } | FrameKind::Each { start, .. } => Span::new(*start, *start + 1),
        }
    }

    /// `[*]` closes itself: no diagnostic when it is closed implicitly.
    fn closes_implicitly(&self) -> bool {
        matches!(&self.kind, FrameKind::Element(element) if element.name == "*" || element.name == "li")
    }
}

/// A parsed opening tag.
struct OpenTag {
    name: String,
    name_span: Span,
    default: Option<Attr>,
    attrs: Vec<Attr>,
    positional: Option<Expr>,
    self_closing: bool,
    span: Span,
}

struct Parser<'s> {
    src: &'s str,
    b: &'s [u8],
    pos: usize,
    diags: Vec<Diagnostic>,
    stack: Vec<Frame>,
    /// Pending text and where it started.
    text: String,
    text_start: usize,
    /// Component whose bare default value is being read (`[url=… newtab]`).
    defaulting: Option<&'static catalog::Component>,
    /// Where the tags with an optional closing tag that have one start
    /// (sorted), computed once, on the first such tag.
    closed_optional: Option<Vec<usize>>,
}

impl Parser<'_> {
    fn peek_at(&self, at: usize) -> Option<u8> {
        self.b.get(at).copied()
    }

    fn starts_with_at(&self, at: usize, token: &str) -> bool {
        self.b.get(at..).is_some_and(|rest| rest.starts_with(token.as_bytes()))
    }

    // ── Text ──────────────────────────────────────────────────────────

    fn push_text(&mut self, text: &str, at: usize) {
        if self.text.is_empty() {
            self.text_start = at;
        }
        self.text.push_str(text);
    }

    fn flush_text(&mut self, end: usize) {
        if self.text.is_empty() {
            return;
        }
        let value = std::mem::take(&mut self.text);
        let span = Span::new(self.text_start, end);
        self.push_node(Node::Text { value, span });
    }

    fn push_node(&mut self, node: Node) {
        // The stack always holds the root frame.
        if let Some(frame) = self.stack.last_mut() {
            frame.children.push(node);
        }
    }

    // ── Main loop ─────────────────────────────────────────────────────

    fn run(&mut self) {
        while self.pos < self.b.len() {
            let Some(offset) = memchr::memchr3(b'[', b']', b'{', &self.b[self.pos..]) else {
                let rest = &self.src[self.pos..];
                self.push_text(rest, self.pos);
                self.pos = self.b.len();
                break;
            };
            let at = self.pos + offset;
            if offset > 0 {
                let chunk = &self.src[self.pos..at];
                self.push_text(chunk, self.pos);
            }
            self.pos = at;
            match self.b[at] {
                b'[' => self.open_bracket(),
                b']' => {
                    let len = if self.peek_at(at + 1) == Some(b']') { 2 } else { 1 };
                    self.push_text("]", at);
                    self.pos += len;
                }
                _ => self.brace(),
            }
        }
    }

    fn brace(&mut self) {
        let at = self.pos;
        if self.peek_at(at + 1) != Some(b'{') {
            self.push_text("{", at);
            self.pos += 1;
            return;
        }
        self.flush_text(at);
        match expr::parse_braced(self.src, at + 2) {
            Ok((expr, end)) => {
                self.pos = end;
                self.push_node(Node::Value {
                    expr,
                    span: Span::new(at, end),
                });
            }
            Err(error) => {
                // Keep the broken text as text up to the end of the line.
                let end = memchr::memchr(b'\n', &self.b[at..]).map_or(self.b.len(), |i| at + i);
                let end = memchr::memmem::find(&self.b[at..end], b"}}").map_or(end, |i| at + i + 2);
                self.report_expr(error);
                let text = &self.src[at..end];
                self.push_text(text, at);
                self.pos = end;
            }
        }
    }

    fn report_expr(&mut self, error: expr::ExprError) {
        self.diags
            .push(Diagnostic::error(error.code, error.span, error.message).with_hint_opt(error.hint));
    }

    fn open_bracket(&mut self) {
        let at = self.pos;
        match self.peek_at(at + 1) {
            Some(b'[') => {
                self.push_text("[", at);
                self.pos += 2;
            }
            Some(b'!') if self.starts_with_at(at, "[!--") => self.comment(),
            Some(b'/') => {
                if !self.close_tag() {
                    self.literal_bracket();
                }
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'*' || c == b'_' => {
                if !self.open_tag() {
                    self.literal_bracket();
                }
            }
            _ => self.literal_bracket(),
        }
    }

    fn literal_bracket(&mut self) {
        self.push_text("[", self.pos);
        self.pos += 1;
    }

    fn comment(&mut self) {
        let at = self.pos;
        self.flush_text(at);
        let body = at + 4;
        let (value_end, end) = if let Some(i) = memchr::memmem::find(&self.b[body..], b"--]") {
            (body + i, body + i + 3)
        } else {
            self.diags.push(
                Diagnostic::error(
                    codes::UNTERMINATED_COMMENT,
                    Span::new(at, at + 4),
                    "comment is never closed",
                )
                .with_hint("add `--]`"),
            );
            (self.b.len(), self.b.len())
        };
        self.push_node(Node::Comment {
            value: self.src[body..value_end].to_owned(),
            span: Span::new(at, end),
        });
        self.pos = end;
    }

    // ── Tags ──────────────────────────────────────────────────────────

    fn read_tag_name(&self, start: usize) -> usize {
        if self.peek_at(start) == Some(b'*') {
            return start + 1;
        }
        let mut end = start;
        while self
            .peek_at(end)
            .is_some_and(|c| is_name_char(c) || c == b'.' || c == b':')
        {
            end += 1;
        }
        end
    }

    /// `[/name]`. Returns `false` when it is not a valid closing tag.
    fn close_tag(&mut self) -> bool {
        let at = self.pos;
        let name_start = at + 2;
        let name_end = self.read_tag_name(name_start);
        if name_end == name_start {
            return false;
        }
        let mut end = name_end;
        while matches!(self.peek_at(end), Some(b' ' | b'\t')) {
            end += 1;
        }
        if self.peek_at(end) != Some(b']') {
            return false;
        }
        let end = end + 1;
        let name = self.src[name_start..name_end].to_ascii_lowercase();
        let name = name.as_str();
        self.flush_text(at);
        self.pos = end;
        let span = Span::new(at, end);

        if matches!(name, "elseif" | "else" | "empty") {
            // `[/empty]` and friends are tolerated and ignored.
            return true;
        }
        let Some(index) = self.stack.iter().rposition(|frame| frame.closes_with(name)) else {
            self.diags.push(
                Diagnostic::error(
                    codes::UNMATCHED_CLOSE,
                    span,
                    format!("`[/{name}]` has no matching `[{name}]`"),
                )
                .with_hint("remove it, or add the opening tag"),
            );
            let text = &self.src[at..end];
            self.push_text(text, at);
            return true;
        };
        while self.stack.len() > index + 1 {
            self.close_top(at, false);
        }
        self.close_top(end, true);
        true
    }

    /// Pops the top frame into its parent. `explicit` is `false` when the
    /// frame is closed because an outer tag (or the end of input) closed it.
    fn close_top(&mut self, end: usize, explicit: bool) {
        self.flush_text(end);
        let Some(frame) = self.stack.pop() else {
            return;
        };
        if !explicit && !frame.closes_implicitly() {
            let label = frame.label();
            self.diags.push(
                Diagnostic::error(
                    codes::UNCLOSED_TAG,
                    frame.open_span(),
                    format!("`[{label}]` is never closed"),
                )
                .with_hint(format!("add `[/{label}]`")),
            );
        }
        let node = match frame.kind {
            FrameKind::Root => {
                self.stack.push(frame);
                return;
            }
            FrameKind::Element(mut element) => {
                element.children = frame.children;
                element.closed = explicit || element.name == "*" || element.name == "li";
                element.span = Span::new(element.span.start(), end);
                Node::Element(element)
            }
            FrameKind::If {
                start,
                mut branches,
                cond,
                branch_start,
            } => {
                let otherwise = match cond {
                    Some(cond) => {
                        branches.push(Branch {
                            cond,
                            children: frame.children,
                            span: Span::new(branch_start, end),
                        });
                        None
                    }
                    None => Some(frame.children),
                };
                Node::If(IfNode {
                    branches,
                    otherwise,
                    span: Span::new(start, end),
                })
            }
            FrameKind::Each {
                start,
                list,
                alias,
                index,
                key,
                body,
            } => {
                let (children, empty) = match body {
                    Some(body) => (body, Some(frame.children)),
                    None => (frame.children, None),
                };
                Node::Each(EachNode {
                    list,
                    alias,
                    index,
                    key,
                    children,
                    empty,
                    span: Span::new(start, end),
                })
            }
        };
        self.push_node(node);
    }

    /// `[name …]`. Returns `false` when it turns out not to be a tag.
    fn open_tag(&mut self) -> bool {
        let at = self.pos;
        let Some(tag) = self.read_open_tag() else {
            return false;
        };
        self.flush_text(at);
        self.pos = tag.span.end();

        match tag.name.as_str() {
            "if" => self.open_if(&tag),
            "elseif" | "else" => self.branch(&tag),
            "each" => self.open_each(&tag),
            "empty" => self.empty(&tag),
            _ => self.open_element(tag),
        }
        true
    }

    fn open_element(&mut self, tag: OpenTag) {
        if let Some(expr) = &tag.positional {
            self.diags.push(
                Diagnostic::error(
                    codes::MALFORMED_ATTRIBUTE,
                    expr.span(),
                    "a `{{value}}` needs an attribute name",
                )
                .with_hint(format!("write it as `name={{{{…}}}}` inside `[{}]`", tag.name)),
            );
        }
        // `[*]` closes the previous item.
        if (tag.name == "*" || tag.name == "li") && self.stack.last().is_some_and(Frame::closes_implicitly) {
            self.close_top(tag.span.start(), true);
        }
        let mut element = Element {
            component: catalog::get(&tag.name),
            user: None,
            style: None,
            open: false,
            name: tag.name,
            name_span: tag.name_span,
            default: tag.default,
            attrs: tag.attrs,
            children: Vec::new(),
            self_closing: tag.self_closing,
            closed: true,
            open_span: tag.span,
            span: tag.span,
        };
        let optional = match element.component {
            Some(component) => component.void == catalog::Void::Optional,
            None => crate::components::valid_name(&element.name),
        };
        if tag.self_closing || catalog::is_void(&element) {
            self.push_node(Node::Element(element));
            return;
        }
        if optional && !self.closed_later(element.open_span.start()) {
            element.open = true;
            self.push_node(Node::Element(element));
            return;
        }
        if catalog::is_raw(&element.name) {
            self.raw_content(&mut element);
            self.push_node(Node::Element(element));
            return;
        }
        if self.stack.len() > MAX_DEPTH {
            self.too_deep(tag.span);
            return;
        }
        self.stack.push(Frame {
            kind: FrameKind::Element(element),
            children: Vec::new(),
        });
    }

    /// Whether the tag starting at `at`, whose closing tag is optional, has
    /// one. Opening and closing tags of the same name pair up like brackets,
    /// so a component can contain itself (`[x-box][x-box]…[/x-box][/x-box]`);
    /// an opening tag left without a pair has no content.
    fn closed_later(&mut self, at: usize) -> bool {
        let b = self.b;
        self.closed_optional
            .get_or_insert_with(|| pair_optional(b))
            .binary_search(&at)
            .is_ok()
    }

    fn too_deep(&mut self, span: Span) {
        self.diags.push(Diagnostic::error(
            codes::TOO_DEEP,
            span,
            format!("tags are nested more than {MAX_DEPTH} levels deep"),
        ));
    }

    /// Content of `[code]`/`[raw]` up to the matching close tag, unparsed.
    fn raw_content(&mut self, element: &mut Element) {
        let start = self.pos;
        let mut search = start;
        let close = loop {
            let Some(i) = memchr::memmem::find(&self.b[search..], b"[/") else {
                break None;
            };
            let at = search + i;
            let name_end = self.read_tag_name(at + 2);
            if self.src[at + 2..name_end].eq_ignore_ascii_case(&element.name) && self.peek_at(name_end) == Some(b']') {
                break Some((at, name_end + 1));
            }
            search = at + 2;
        };
        let (content_end, end) = close.unwrap_or_else(|| {
            self.diags.push(
                Diagnostic::error(
                    codes::UNCLOSED_TAG,
                    element.open_span,
                    format!("`[{}]` is never closed", element.name),
                )
                .with_hint(format!("add `[/{}]`", element.name)),
            );
            (self.b.len(), self.b.len())
        });
        element.closed = close.is_some();
        if content_end > start {
            element.children.push(Node::Text {
                value: self.src[start..content_end].to_owned(),
                span: Span::new(start, content_end),
            });
        }
        element.span = Span::new(element.span.start(), end);
        self.pos = end;
    }

    fn require_expr(&mut self, tag: &OpenTag) -> Option<Expr> {
        if tag.positional.is_none() {
            self.diags.push(
                Diagnostic::error(
                    codes::MISSING_EXPRESSION,
                    tag.span,
                    format!("`[{}]` needs a `{{{{value}}}}`", tag.name),
                )
                .with_hint(match tag.name.as_str() {
                    "each" => "write `[each {{items}}]`",
                    _ => "write `[if {{condition}}]`",
                }),
            );
        }
        tag.positional.clone()
    }

    fn no_attrs(&mut self, tag: &OpenTag, allowed: &[&str]) {
        for attr in tag.attrs.iter().chain(&tag.default) {
            if !allowed.contains(&attr.name.as_str()) {
                self.diags.push(Diagnostic::error(
                    codes::MALFORMED_ATTRIBUTE,
                    attr.span,
                    format!("`[{}]` does not take `{}`", tag.name, display_name(&attr.name)),
                ));
            }
        }
    }

    fn open_if(&mut self, tag: &OpenTag) {
        self.no_attrs(tag, &[]);
        let cond = self.require_expr(tag).unwrap_or_else(|| null_expr(tag.span));
        if self.stack.len() > MAX_DEPTH {
            self.too_deep(tag.span);
            return;
        }
        self.stack.push(Frame {
            kind: FrameKind::If {
                start: tag.span.start(),
                branches: Vec::new(),
                cond: Some(cond),
                branch_start: tag.span.start(),
            },
            children: Vec::new(),
        });
    }

    /// `[elseif …]` / `[else]` inside the innermost `[if]`.
    fn branch(&mut self, tag: &OpenTag) {
        let is_else = tag.name == "else";
        let in_if = matches!(
            self.stack.last(),
            Some(Frame {
                kind: FrameKind::If { cond: Some(_), .. },
                ..
            })
        );
        if !in_if {
            self.diags.push(
                Diagnostic::error(
                    codes::MISPLACED_DIRECTIVE,
                    tag.span,
                    format!("`[{}]` is only valid inside `[if]`", tag.name),
                )
                .with_hint("it must come after `[if …]` and before `[/if]`, after any `[elseif]`"),
            );
            return;
        }
        let new_cond = if is_else {
            self.no_attrs(tag, &[]);
            if tag.positional.is_some() {
                self.diags.push(
                    Diagnostic::error(codes::MALFORMED_ATTRIBUTE, tag.span, "`[else]` takes no condition")
                        .with_hint("use `[elseif {{…}}]`"),
                );
            }
            None
        } else {
            self.no_attrs(tag, &[]);
            Some(self.require_expr(tag).unwrap_or_else(|| null_expr(tag.span)))
        };
        let Some(frame) = self.stack.last_mut() else {
            return;
        };
        let children = std::mem::take(&mut frame.children);
        if let FrameKind::If {
            branches,
            cond,
            branch_start,
            ..
        } = &mut frame.kind
            && let Some(previous) = cond.take()
        {
            branches.push(Branch {
                cond: previous,
                children,
                span: Span::new(*branch_start, tag.span.start()),
            });
            *cond = new_cond;
            *branch_start = tag.span.start();
        }
    }

    fn open_each(&mut self, tag: &OpenTag) {
        self.no_attrs(tag, &["as", "index", "key"]);
        let list = self.require_expr(tag).unwrap_or_else(|| null_expr(tag.span));
        let alias = self.variable(tag, "as", "item");
        let index = self.variable(tag, "index", "index");
        let key = self.each_key(tag);
        if self.stack.len() > MAX_DEPTH {
            self.too_deep(tag.span);
            return;
        }
        self.stack.push(Frame {
            kind: FrameKind::Each {
                start: tag.span.start(),
                list,
                alias,
                index,
                key,
                body: None,
            },
            children: Vec::new(),
        });
    }

    /// `key=`: a field of each item, `id` or `user.id`.
    fn each_key(&mut self, tag: &OpenTag) -> Option<EachKey> {
        let found = tag.attrs.iter().find(|a| a.name == "key")?;
        if let AttrValue::Text { value, .. } = &found.value {
            let name =
                |name: &str| name.bytes().next().is_some_and(expr::is_name_start) && name.bytes().all(is_name_char);
            if value.split('.').all(name) {
                return Some(EachKey {
                    field: value.clone(),
                    span: found.value_span,
                });
            }
        }
        self.diags.push(
            Diagnostic::error(
                codes::MALFORMED_ATTRIBUTE,
                found.span,
                "`key` must be the name of a field of each item",
            )
            .with_hint("for example `key=id`"),
        );
        None
    }

    fn variable(&mut self, tag: &OpenTag, attr: &str, default: &str) -> String {
        let Some(found) = tag.attrs.iter().find(|a| a.name == attr) else {
            return default.to_owned();
        };
        if let AttrValue::Text { value, .. } = &found.value {
            let valid = value.bytes().next().is_some_and(expr::is_name_start) && value.bytes().all(is_name_char);
            if valid {
                return value.clone();
            }
        }
        self.diags.push(
            Diagnostic::error(
                codes::MALFORMED_ATTRIBUTE,
                found.span,
                format!("`{attr}` must be a plain name"),
            )
            .with_hint(format!("for example `{attr}=product`")),
        );
        default.to_owned()
    }

    fn empty(&mut self, tag: &OpenTag) {
        self.no_attrs(tag, &[]);
        let Some(frame) = self.stack.last_mut() else {
            return;
        };
        if let FrameKind::Each { body: body @ None, .. } = &mut frame.kind {
            *body = Some(std::mem::take(&mut frame.children));
            return;
        }
        self.diags.push(
            Diagnostic::error(
                codes::MISPLACED_DIRECTIVE,
                tag.span,
                "`[empty]` is only valid inside `[each]`, once",
            )
            .with_hint("it holds what to show when the list is empty"),
        );
    }

    fn finish(&mut self) -> Vec<Node> {
        let end = self.b.len();
        while self.stack.len() > 1 {
            self.close_top(end, false);
        }
        self.flush_text(end);
        self.stack.pop().map(|frame| frame.children).unwrap_or_default()
    }

    // ── Opening tag internals ─────────────────────────────────────────

    /// Reads `[name=default attr=value … /]` from `self.pos` without
    /// consuming it. `None` when this is not a tag (then `[` is literal).
    fn read_open_tag(&mut self) -> Option<OpenTag> {
        let at = self.pos;
        let name_start = at + 1;
        let name_end = self.read_tag_name(name_start);
        if name_end == name_start || memchr::memchr(b']', &self.b[name_end..]).is_none() {
            return None;
        }
        let name = self.src[name_start..name_end].to_ascii_lowercase();
        let name_span = Span::new(name_start, name_end);
        let diag_mark = self.diags.len();
        let mut p = name_end;
        let mut tag = OpenTag {
            name,
            name_span,
            default: None,
            attrs: Vec::new(),
            positional: None,
            self_closing: false,
            span: Span::new(at, at),
        };
        // A name followed by something else (`[b.]`, `[x"`) is not a tag.
        if !matches!(self.peek_at(p), Some(b']' | b'=' | b'/' | b' ' | b'\t' | b'\r' | b'\n')) {
            return None;
        }
        if self.peek_at(p) == Some(b'=') {
            self.defaulting = catalog::get(&tag.name);
            let (value, end) = self.attr_value(p + 1, true);
            self.defaulting = None;
            tag.default = Some(Attr {
                name: String::new(),
                value,
                span: Span::new(name_start, end),
                value_span: Span::new(p + 1, end),
            });
            p = end;
        }
        loop {
            while matches!(self.peek_at(p), Some(b' ' | b'\t' | b'\r' | b'\n')) {
                p += 1;
            }
            match self.peek_at(p) {
                None => {
                    // Never closed with `]`: treat `[` as text.
                    self.diags.truncate(diag_mark);
                    self.diags.push(
                        Diagnostic::warning(
                            codes::UNTERMINATED_TAG,
                            Span::new(at, name_end),
                            format!("`[{}` is never closed with `]`, so it is shown as text", tag.name),
                        )
                        .with_hint("add `]`, or write `[[` for a literal bracket"),
                    );
                    return None;
                }
                Some(b']') => {
                    p += 1;
                    break;
                }
                Some(b'/') if self.peek_at(p + 1) == Some(b']') => {
                    tag.self_closing = true;
                    p += 2;
                    break;
                }
                Some(b'{') if self.peek_at(p + 1) == Some(b'{') => {
                    p = self.positional(&mut tag, p);
                }
                Some(c) if expr::is_name_start(c) => {
                    p = self.attribute(&mut tag, p);
                }
                Some(_) => {
                    let start = p;
                    while !matches!(self.peek_at(p), None | Some(b' ' | b'\t' | b'\r' | b'\n' | b']')) {
                        p += 1;
                    }
                    let found = self.src.get(start..p).unwrap_or("?");
                    self.diags.push(
                        Diagnostic::error(
                            codes::MALFORMED_ATTRIBUTE,
                            Span::new(start, p),
                            format!("unexpected `{found}`"),
                        )
                        .with_hint("attributes look like `name=value`, `name=\"some text\"` or `name={{value}}`"),
                    );
                }
            }
        }
        tag.span = Span::new(at, p);
        Some(tag)
    }

    fn positional(&mut self, tag: &mut OpenTag, p: usize) -> usize {
        match expr::parse_braced(self.src, p + 2) {
            Ok((expr, end)) => {
                if tag.positional.is_some() {
                    self.diags.push(Diagnostic::error(
                        codes::MALFORMED_ATTRIBUTE,
                        Span::new(p, end),
                        "only one `{{value}}` is allowed here",
                    ));
                } else {
                    tag.positional = Some(expr);
                }
                end
            }
            Err(error) => {
                self.report_expr(error);
                self.skip_broken_braces(p)
            }
        }
    }

    /// After a broken `{{`, resume after `}}` or before `]`.
    fn skip_broken_braces(&self, p: usize) -> usize {
        let mut q = p + 2;
        while let Some(c) = self.peek_at(q) {
            if c == b'}' && self.peek_at(q + 1) == Some(b'}') {
                return q + 2;
            }
            if c == b']' || c == b'\n' {
                return q;
            }
            q += 1;
        }
        q
    }

    fn attribute(&mut self, tag: &mut OpenTag, start: usize) -> usize {
        let mut p = start;
        while self
            .peek_at(p)
            .is_some_and(|c| is_name_char(c) || c == b'.' || c == b':')
        {
            p += 1;
        }
        let name = self.src[start..p].to_ascii_lowercase();
        let (value, value_span, end) = if self.peek_at(p) == Some(b'=') {
            let (value, end) = self.attr_value(p + 1, false);
            (value, Span::new(p + 1, end), end)
        } else {
            (AttrValue::Flag, Span::point(p), p)
        };
        let span = Span::new(start, end);
        if tag.attrs.iter().any(|attr| attr.name == name) {
            self.diags.push(
                Diagnostic::error(codes::DUPLICATE_ATTRIBUTE, span, format!("`{name}` is written twice"))
                    .with_hint("keep only one"),
            );
            return end;
        }
        tag.attrs.push(Attr {
            name,
            value,
            span,
            value_span,
        });
        end
    }

    /// Value after `=`: quoted, `{{expr}}` or bare. Bare default values
    /// (`[quote=Ada Lovelace]`) may contain spaces.
    fn attr_value(&mut self, start: usize, is_default: bool) -> (AttrValue, usize) {
        match self.peek_at(start) {
            Some(q @ (b'"' | b'\'')) => self.quoted(start, q),
            Some(b'{') if self.peek_at(start + 1) == Some(b'{') => {
                let whole_end = self.bare_end(start, is_default);
                match expr::parse_braced(self.src, start + 2) {
                    Ok((expr, end)) if end == whole_end => (AttrValue::Expr { expr }, end),
                    Ok(_) => self.bare(start, is_default),
                    Err(error) => {
                        self.report_expr(error);
                        let end = self.skip_broken_braces(start);
                        (
                            AttrValue::Text {
                                value: String::new(),
                                quoted: false,
                            },
                            end,
                        )
                    }
                }
            }
            _ => self.bare(start, is_default),
        }
    }

    /// End of an unquoted value: whitespace or `]` (a default value runs
    /// until `]` or until the next ` name=`). `{{…}}` inside is skipped.
    fn bare_end(&self, start: usize, is_default: bool) -> usize {
        let mut p = start;
        while let Some(c) = self.peek_at(p) {
            match c {
                b']' | b'\n' | b'\r' => break,
                b'{' if self.peek_at(p + 1) == Some(b'{') => {
                    p = memchr::memmem::find(&self.b[p..], b"}}").map_or(p + 2, |i| p + i + 2);
                    continue;
                }
                b' ' | b'\t' if !is_default || self.next_is_attribute(p) => break,
                _ => {}
            }
            p += 1;
        }
        if is_default {
            while p > start && matches!(self.peek_at(p - 1), Some(b' ' | b'\t')) {
                p -= 1;
            }
        }
        p
    }

    /// At whitespace: does ` name=`, `/]` or a flag of the tag being read
    /// (`[url=https://… newtab]`) follow?
    fn next_is_attribute(&self, p: usize) -> bool {
        let mut q = p;
        while matches!(self.peek_at(q), Some(b' ' | b'\t')) {
            q += 1;
        }
        if self.starts_with_at(q, "/]") {
            return true;
        }
        if !self.peek_at(q).is_some_and(expr::is_name_start) {
            return false;
        }
        let name_start = q;
        while self.peek_at(q).is_some_and(is_name_char) {
            q += 1;
        }
        let name_end = q;
        match self.peek_at(q) {
            Some(b'=') => true,
            None | Some(b' ' | b'\t' | b']' | b'/') => self.defaulting.is_some_and(|component| {
                let name = &self.src[name_start..name_end];
                component
                    .attrs
                    .iter()
                    .any(|attr| matches!(attr.ty, catalog::Ty::Bool) && attr.name.eq_ignore_ascii_case(name))
            }),
            _ => false,
        }
    }

    fn bare(&mut self, start: usize, is_default: bool) -> (AttrValue, usize) {
        let end = self.bare_end(start, is_default);
        let raw = &self.src[start..end];
        if !raw.contains("{{") {
            return (
                AttrValue::Text {
                    value: raw.to_owned(),
                    quoted: false,
                },
                end,
            );
        }
        (self.template(start, end, None), end)
    }

    /// `"…"` or `'…'`: single line, `\` escapes, `{{…}}` interpolations.
    fn quoted(&mut self, start: usize, quote: u8) -> (AttrValue, usize) {
        let mut p = start + 1;
        let mut end = None;
        while let Some(c) = self.peek_at(p) {
            match c {
                b'\\' => p += 2,
                b'\n' => break,
                b'{' if self.peek_at(p + 1) == Some(b'{') => {
                    // Skip the expression (it may contain quotes).
                    match expr::parse_braced(self.src, p + 2) {
                        Ok((_, after)) => p = after,
                        Err(_) => p += 2,
                    }
                }
                c if c == quote => {
                    end = Some(p);
                    break;
                }
                _ => p += 1,
            }
        }
        let p = p.min(self.b.len());
        let Some(content_end) = end else {
            self.diags.push(
                Diagnostic::error(codes::UNTERMINATED_STRING, Span::new(start, p), "text is never closed")
                    .with_hint(format!("add `{}`", quote as char)),
            );
            return (self.template(start + 1, p, Some(quote)), p);
        };
        (self.template(start + 1, content_end, Some(quote)), content_end + 1)
    }

    /// Splits `start..end` into text and `{{…}}` parts.
    fn template(&mut self, start: usize, end: usize, quote: Option<u8>) -> AttrValue {
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut p = start;
        while p < end {
            let c = self.b[p];
            if quote.is_some() && c == b'\\' && p + 1 < end {
                let ch = self.src[p + 1..].chars().next().unwrap_or('\\');
                text.push(ch);
                p += 1 + ch.len_utf8();
                continue;
            }
            if c == b'{' && self.peek_at(p + 1) == Some(b'{') {
                match expr::parse_braced(self.src, p + 2) {
                    Ok((expr, after)) if after <= end => {
                        if !text.is_empty() {
                            parts.push(Part::Text {
                                value: std::mem::take(&mut text),
                            });
                        }
                        parts.push(Part::Expr { expr });
                        p = after;
                        continue;
                    }
                    Ok(_) => {}
                    Err(error) => {
                        self.report_expr(error);
                        let skip = memchr::memmem::find(&self.b[p..end], b"}}").map_or(end, |i| p + i + 2);
                        p = skip;
                        continue;
                    }
                }
            }
            let ch = self.src[p..].chars().next().unwrap_or(' ');
            text.push(ch);
            p += ch.len_utf8();
        }
        if parts.is_empty() {
            return AttrValue::Text {
                value: text,
                quoted: quote.is_some(),
            };
        }
        if !text.is_empty() {
            parts.push(Part::Text { value: text });
        }
        AttrValue::Template { parts }
    }
}

/// The start of every tag with an optional closing tag (`[slot]`, a user
/// component) that has a closing tag: opening and closing tags of each name
/// pair up like brackets. One pass over the source, however many tags.
fn pair_optional(b: &[u8]) -> Vec<usize> {
    let mut open: std::collections::BTreeMap<Vec<u8>, Vec<usize>> = std::collections::BTreeMap::new();
    let mut closed = Vec::new();
    for at in memchr::memchr_iter(b'[', b) {
        let close = b.get(at + 1) == Some(&b'/');
        let start = at + 1 + usize::from(close);
        let mut end = start;
        while b.get(end).is_some_and(|&c| is_name_char(c)) {
            end += 1;
        }
        let ends_well = if close {
            b.get(end) == Some(&b']')
        } else {
            matches!(b.get(end), Some(b']' | b'=' | b' ' | b'/' | b'\t' | b'\r' | b'\n'))
        };
        if end == start || !ends_well {
            continue;
        }
        let name = b[start..end].to_ascii_lowercase();
        let optional = std::str::from_utf8(&name).is_ok_and(|name| match catalog::get(name) {
            Some(component) => component.void == catalog::Void::Optional,
            None => crate::components::valid_name(name),
        });
        if !optional {
            continue;
        }
        if close {
            if let Some(start) = open.get_mut(&name).and_then(Vec::pop) {
                closed.push(start);
            }
        } else {
            open.entry(name).or_default().push(at);
        }
    }
    closed.sort_unstable();
    closed
}

/// Name with aliases resolved, so `[link]…[/url]` and `[li]…[/*]` match.
fn canonical(name: &str) -> &str {
    catalog::get(name).map_or(name, |component| component.name)
}

fn null_expr(span: Span) -> Expr {
    Expr::Literal {
        value: serde_json::Value::Null,
        span,
    }
}

fn display_name(name: &str) -> &str {
    if name.is_empty() { "=value" } else { name }
}
