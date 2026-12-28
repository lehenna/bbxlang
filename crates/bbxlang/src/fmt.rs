//! Formatter: consistent indentation and tag spelling, idempotent.
//!
//! Text is kept as written (from the source, so escapes survive); only
//! indentation, trailing spaces and runs of blank lines change. Content of
//! `[code]`/`[raw]` is never touched.

use crate::ast::{Attr, AttrValue, Document, Element, Node, Part};
use crate::catalog;
use crate::styles::{self, Item};
use crate::syntax::expr;

const INDENT: &str = "  ";

pub fn format(document: &Document, source: &str) -> String {
    let mut printer = Printer {
        source,
        out: String::with_capacity(source.len() + source.len() / 8),
        depth: 0,
        line_start: true,
    };
    printer.nodes(&document.children);
    let trimmed = printer.out.trim_end();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut out = trimmed.to_owned();
    out.push('\n');
    out
}

struct Printer<'s> {
    source: &'s str,
    out: String,
    depth: usize,
    /// The next content starts a line and must be indented first.
    line_start: bool,
}

impl Printer<'_> {
    fn newline(&mut self) {
        let trimmed = self.out.trim_end_matches([' ', '\t']).len();
        self.out.truncate(trimmed);
        if self.out.is_empty() || self.out.ends_with("\n\n") {
            self.line_start = true;
            return;
        }
        self.out.push('\n');
        self.line_start = true;
    }

    fn write(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if self.line_start {
            for _ in 0..self.depth {
                self.out.push_str(INDENT);
            }
            self.line_start = false;
        }
        self.out.push_str(text);
    }

    /// Text exactly as in the source, re-indented.
    fn text(&mut self, raw: &str) {
        for (i, line) in raw.split('\n').enumerate() {
            if i > 0 {
                self.newline();
            }
            let line = line.strip_suffix('\r').unwrap_or(line);
            let line = if self.line_start {
                line.trim_start_matches([' ', '\t'])
            } else {
                line
            };
            self.write(line);
        }
    }

    fn nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            self.node(node);
        }
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Text { span, .. } => self.text(span.slice(self.source)),
            Node::Value { expr, .. } => {
                let mut text = String::from("{{");
                expr::print(expr, &mut text);
                text.push_str("}}");
                self.write(&text);
            }
            // Comments are kept verbatim, including their inner lines.
            Node::Comment { span, .. } => self.write(span.slice(self.source)),
            Node::Element(element) => self.element(element),
            Node::If(node) => {
                for (i, branch) in node.branches.iter().enumerate() {
                    let keyword = if i == 0 { "if" } else { "elseif" };
                    let mut tag = format!("[{keyword} {{{{");
                    expr::print(&branch.cond, &mut tag);
                    tag.push_str("}}]");
                    self.write(&tag);
                    self.block(&branch.children);
                }
                if let Some(otherwise) = &node.otherwise {
                    self.write("[else]");
                    self.block(otherwise);
                }
                self.write("[/if]");
            }
            Node::Each(node) => {
                let mut tag = String::from("[each {{");
                expr::print(&node.list, &mut tag);
                tag.push_str("}}");
                if node.alias != "item" {
                    tag.push_str(" as=");
                    tag.push_str(&node.alias);
                }
                if node.index != "index" {
                    tag.push_str(" index=");
                    tag.push_str(&node.index);
                }
                if let Some(key) = &node.key {
                    tag.push_str(" key=");
                    tag.push_str(&key.field);
                }
                tag.push(']');
                self.write(&tag);
                self.block(&node.children);
                if let Some(empty) = &node.empty {
                    self.write("[empty]");
                    self.block(empty);
                }
                self.write("[/each]");
            }
        }
    }

    fn block(&mut self, nodes: &[Node]) {
        self.depth += 1;
        self.nodes(nodes);
        self.depth -= 1;
    }

    fn element(&mut self, element: &Element) {
        self.write(&open_tag(element));
        if element.self_closing || element.open || catalog::is_void(element) {
            return;
        }
        if element.name == "style"
            && self.depth == 0
            && let Some(Node::Text { span, .. }) = element.children.first()
            && let Some(items) = styles::items(span.slice(self.source))
        {
            self.newline();
            self.styles(&items, span.slice(self.source));
        } else if catalog::is_raw(&element.name) {
            if let Some(Node::Text { span, .. }) = element.children.first() {
                self.out.push_str(span.slice(self.source));
                self.line_start = false;
            }
        } else {
            self.block(&element.children);
        }
        if element.name != "*" {
            self.write(&format!("[/{}]", element.name));
        }
    }
}

impl Printer<'_> {
    /// The content of a `[style]`: what `{}` have inside is indented, and
    /// single blank lines stay.
    fn styles(&mut self, items: &[Item], text: &str) {
        for (i, item) in items.iter().enumerate() {
            if let Some(last) = i.checked_sub(1).map(|i| items[i].span().end()) {
                let between = &text[last..item.span().start()];
                match between.matches('\n').count() {
                    // After something on its line.
                    0 if matches!(item, Item::Comment(_)) => {
                        self.out.truncate(self.out.trim_end().len());
                        self.line_start = false;
                        self.write(" ");
                    }
                    0 | 1 => {}
                    _ => self.newline(),
                }
            }
            match item {
                Item::Comment(span) => self.write(span.slice(text)),
                Item::Declaration { property, value } => {
                    self.write(&declaration(property.slice(text), value.slice(text)));
                }
                Item::Media { query, items, .. } => {
                    self.write(&format!("@media {} {{", spaced(query.slice(text))));
                    self.inside(items, text);
                }
                Item::Rule { selectors, body, span } => {
                    let names: Vec<&str> = selectors.iter().map(|selector| selector.slice(text)).collect();
                    let names = names.join(", ");
                    match body.as_slice() {
                        [Item::Declaration { property, value }] if !span.slice(text).contains('\n') => {
                            let set = declaration(property.slice(text), value.slice(text));
                            self.write(&format!("{names} {{ {set} }}"));
                        }
                        [] => self.write(&format!("{names} {{}}")),
                        body => {
                            self.write(&format!("{names} {{"));
                            self.inside(body, text);
                        }
                    }
                }
            }
            self.newline();
        }
    }

    fn inside(&mut self, items: &[Item], text: &str) {
        self.newline();
        self.depth += 1;
        self.styles(items, text);
        self.depth -= 1;
        self.write("}");
    }
}

fn declaration(property: &str, value: &str) -> String {
    format!("{property}: {};", spaced(value))
}

/// With one space between words and after commas.
fn spaced(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            c if c.is_whitespace() => {
                if !out.ends_with([' ', '(']) {
                    out.push(' ');
                }
            }
            ',' | ')' => {
                out.truncate(out.trim_end().len());
                out.push(c);
                if c == ',' {
                    out.push(' ');
                }
            }
            '/' => {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push_str("/ ");
            }
            ':' => out.push_str(": "),
            c => out.push(c),
        }
    }
    out
}

fn open_tag(element: &Element) -> String {
    let mut tag = format!("[{}", element.name);
    if let Some(default) = &element.default {
        tag.push('=');
        value(&default.value, &mut tag);
    }
    for attr in &element.attrs {
        tag.push(' ');
        attribute(attr, &mut tag);
    }
    tag.push_str(if element.self_closing { " /]" } else { "]" });
    tag
}

fn attribute(attr: &Attr, out: &mut String) {
    out.push_str(&attr.name);
    if attr.value != AttrValue::Flag {
        out.push('=');
        value(&attr.value, out);
    }
}

fn value(value: &AttrValue, out: &mut String) {
    match value {
        AttrValue::Flag => {}
        AttrValue::Text { value, quoted: false } => out.push_str(value),
        AttrValue::Text { value, quoted: true } => {
            out.push('"');
            quoted_text(value, out);
            out.push('"');
        }
        AttrValue::Template { parts } => {
            out.push('"');
            for part in parts {
                match part {
                    Part::Text { value } => quoted_text(value, out),
                    Part::Expr { expr: e } => {
                        out.push_str("{{");
                        expr::print(e, out);
                        out.push_str("}}");
                    }
                }
            }
            out.push('"');
        }
        AttrValue::Expr { expr: e } => {
            out.push_str("{{");
            expr::print(e, out);
            out.push_str("}}");
        }
    }
}

fn quoted_text(text: &str, out: &mut String) {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '{' if chars.peek() == Some(&'{') => out.push_str("\\{"),
            c => out.push(c),
        }
    }
}
