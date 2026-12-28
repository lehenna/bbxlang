//! Splits bbxlang source into classified spans, for editors and highlighters.
//!
//! The scanner follows the parser's lexical rules but never fails: anything it
//! does not recognize is plain text, so half-written code works too.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::source::Span;
use crate::styles::Lexeme;
use crate::syntax::expr::{is_name_char, is_name_start};

/// What a piece of source is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenKind {
    /// `[`, `]`, `[/`, `/]` and `=` in tags.
    Punctuation,
    /// A tag name: `b`, `card`, `*`. In `[style]`, the name of a style.
    Tag,
    /// A control tag: `if`, `elseif`, `else`, `each`, `empty`.
    Keyword,
    /// An attribute name: `title`, `newtab`. In `[style]`, a property.
    Attribute,
    /// An attribute value, quoted or not.
    String,
    /// `{{` and `}}`.
    Delimiter,
    /// A path inside `{{…}}`: `user.name`.
    Variable,
    /// A number inside `{{…}}`.
    Number,
    /// `true`, `false`, `null` inside `{{…}}`.
    Constant,
    /// `!`, `&&`, `||`, `==`, `<`, `(`… inside `{{…}}`.
    Operator,
    /// `[!-- … --]`.
    Comment,
    /// `[[` and `]]`.
    Escape,
}

impl TokenKind {
    /// Every kind, in a stable order.
    pub const ALL: [TokenKind; 12] = [
        TokenKind::Punctuation,
        TokenKind::Tag,
        TokenKind::Keyword,
        TokenKind::Attribute,
        TokenKind::String,
        TokenKind::Delimiter,
        TokenKind::Variable,
        TokenKind::Number,
        TokenKind::Constant,
        TokenKind::Operator,
        TokenKind::Comment,
        TokenKind::Escape,
    ];

    /// The name used in JSON, CSS classes (`bbx-hl-<name>`) and theme tokens.
    pub fn name(self) -> &'static str {
        match self {
            TokenKind::Punctuation => "punctuation",
            TokenKind::Tag => "tag",
            TokenKind::Keyword => "keyword",
            TokenKind::Attribute => "attribute",
            TokenKind::String => "string",
            TokenKind::Delimiter => "delimiter",
            TokenKind::Variable => "variable",
            TokenKind::Number => "number",
            TokenKind::Constant => "constant",
            TokenKind::Operator => "operator",
            TokenKind::Comment => "comment",
            TokenKind::Escape => "escape",
        }
    }

    pub fn from_name(name: &str) -> Option<TokenKind> {
        TokenKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// A classified piece of source. Text between tokens is plain text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

const CONTROL: &[&str] = &["if", "elseif", "else", "each", "empty"];

/// Splits `source` into tokens, sorted by position. Never fails.
pub fn tokens(source: &str) -> Vec<Token> {
    let mut lexer = Lexer {
        src: source,
        b: source.as_bytes(),
        pos: 0,
        out: Vec::new(),
    };
    lexer.run();
    lexer.out
}

struct Lexer<'s> {
    src: &'s str,
    b: &'s [u8],
    pos: usize,
    out: Vec<Token>,
}

impl Lexer<'_> {
    fn at(&self, i: usize) -> Option<u8> {
        self.b.get(i).copied()
    }

    fn push(&mut self, kind: TokenKind, start: usize, end: usize) {
        if end > start {
            // Merge with the previous token of the same kind when adjacent.
            if let Some(last) = self
                .out
                .last_mut()
                .filter(|last| last.kind == kind && last.span.end() == start)
            {
                *last = Token {
                    kind,
                    span: Span::new(last.span.start(), end),
                };
                return;
            }
            self.out.push(Token {
                kind,
                span: Span::new(start, end),
            });
        }
    }

    fn run(&mut self) {
        while self.pos < self.b.len() {
            let Some(offset) = memchr::memchr3(b'[', b']', b'{', &self.b[self.pos..]) else {
                break;
            };
            let at = self.pos + offset;
            self.pos = at;
            match self.b[at] {
                b'[' => self.bracket(),
                b']' => {
                    if self.at(at + 1) == Some(b']') {
                        self.push(TokenKind::Escape, at, at + 2);
                        self.pos = at + 2;
                    } else {
                        self.pos = at + 1;
                    }
                }
                _ => {
                    if self.at(at + 1) == Some(b'{') {
                        self.pos = self.expr(at);
                    } else {
                        self.pos = at + 1;
                    }
                }
            }
        }
    }

    fn bracket(&mut self) {
        let at = self.pos;
        match self.at(at + 1) {
            Some(b'[') => {
                self.push(TokenKind::Escape, at, at + 2);
                self.pos = at + 2;
            }
            Some(b'!') if self.src[at..].starts_with("[!--") => {
                let end = memchr::memmem::find(&self.b[at + 4..], b"--]").map_or(self.b.len(), |i| at + 4 + i + 3);
                self.push(TokenKind::Comment, at, end);
                self.pos = end;
            }
            Some(b'/') => {
                let name_end = self.name_end(at + 2);
                let mut end = name_end;
                while matches!(self.at(end), Some(b' ' | b'\t')) {
                    end += 1;
                }
                if name_end > at + 2 && self.at(end) == Some(b']') {
                    self.push(TokenKind::Punctuation, at, at + 2);
                    self.push(self.name_kind(at + 2, name_end), at + 2, name_end);
                    self.push(TokenKind::Punctuation, end, end + 1);
                    self.pos = end + 1;
                } else {
                    self.pos = at + 1;
                }
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'*' || c == b'_' => {
                self.pos = self.open_tag(at).unwrap_or(at + 1);
            }
            _ => self.pos = at + 1,
        }
    }

    fn name_end(&self, start: usize) -> usize {
        if self.at(start) == Some(b'*') {
            return start + 1;
        }
        let mut end = start;
        while self.at(end).is_some_and(|c| is_name_char(c) || c == b'.' || c == b':') {
            end += 1;
        }
        end
    }

    fn name_kind(&self, start: usize, end: usize) -> TokenKind {
        let name = &self.src[start..end];
        if CONTROL.iter().any(|c| c.eq_ignore_ascii_case(name)) {
            TokenKind::Keyword
        } else {
            TokenKind::Tag
        }
    }

    /// `[name …]`. Returns where scanning resumes, or `None` when it is text.
    fn open_tag(&mut self, at: usize) -> Option<usize> {
        let name_start = at + 1;
        let name_end = self.name_end(name_start);
        if name_end == name_start || memchr::memchr(b']', &self.b[name_end..]).is_none() {
            return None;
        }
        if !matches!(
            self.at(name_end),
            Some(b']' | b'=' | b'/' | b' ' | b'\t' | b'\r' | b'\n')
        ) {
            return None;
        }
        let mark = self.out.len();
        let name = self.src[name_start..name_end].to_ascii_lowercase();
        let component = catalog::get(&name);
        self.push(TokenKind::Punctuation, at, at + 1);
        self.push(self.name_kind(name_start, name_end), name_start, name_end);

        let mut p = name_end;
        if self.at(p) == Some(b'=') {
            self.push(TokenKind::Punctuation, p, p + 1);
            p = self.value(p + 1, component);
        }
        loop {
            while matches!(self.at(p), Some(b' ' | b'\t' | b'\r' | b'\n')) {
                p += 1;
            }
            match self.at(p) {
                None => {
                    // Never closed: it is text after all.
                    self.out.truncate(mark);
                    return None;
                }
                Some(b']') => {
                    self.push(TokenKind::Punctuation, p, p + 1);
                    p += 1;
                    break;
                }
                Some(b'/') if self.at(p + 1) == Some(b']') => {
                    self.push(TokenKind::Punctuation, p, p + 2);
                    p += 2;
                    break;
                }
                Some(b'{') if self.at(p + 1) == Some(b'{') => p = self.expr(p),
                Some(c) if is_name_start(c) => {
                    let start = p;
                    while self.at(p).is_some_and(|c| is_name_char(c) || c == b'.' || c == b':') {
                        p += 1;
                    }
                    self.push(TokenKind::Attribute, start, p);
                    if self.at(p) == Some(b'=') {
                        self.push(TokenKind::Punctuation, p, p + 1);
                        p = self.value(p + 1, None);
                    }
                }
                Some(_) => {
                    while !matches!(self.at(p), None | Some(b' ' | b'\t' | b'\r' | b'\n' | b']')) {
                        p += 1;
                    }
                }
            }
        }

        // Raw tags keep their content as plain text.
        if catalog::is_raw(&name) {
            let end = self.raw_content(p, &name);
            if name == "style" {
                self.style(p, end);
            }
            return Some(end);
        }
        Some(p)
    }

    /// Content of `[code]`, `[icode]`, `[raw]`, `[noparse]` up to its closing tag.
    fn raw_content(&mut self, start: usize, name: &str) -> usize {
        let mut p = start;
        while let Some(i) = memchr::memmem::find(&self.b[p..], b"[/") {
            let at = p + i;
            let name_end = at + 2 + name.len();
            if self
                .src
                .get(at + 2..name_end)
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
                && self.at(name_end) == Some(b']')
            {
                return at;
            }
            p = at + 2;
        }
        self.b.len()
    }

    /// Content of `[style]`.
    fn style(&mut self, start: usize, end: usize) {
        let src = self.src;
        crate::styles::lex(&src[start..end], |lexeme, from, to| {
            let kind = match lexeme {
                Lexeme::Name => TokenKind::Tag,
                Lexeme::Keyword => TokenKind::Keyword,
                Lexeme::Property => TokenKind::Attribute,
                Lexeme::Value => TokenKind::String,
                Lexeme::Number => TokenKind::Number,
                Lexeme::Punctuation => TokenKind::Punctuation,
                Lexeme::Comment => TokenKind::Comment,
            };
            self.push(kind, start + from, start + to);
        });
    }

    /// An attribute value: quoted, `{{…}}` or bare. `component` is set for the
    /// default value (`[url=… newtab]`), which may contain spaces.
    fn value(&mut self, start: usize, component: Option<&catalog::Component>) -> usize {
        if let Some(q @ (b'"' | b'\'')) = self.at(start) {
            let mut p = start + 1;
            let mut text_start = start;
            while let Some(c) = self.at(p) {
                match c {
                    b'\\' => p += 2,
                    b'\n' => break,
                    b'{' if self.at(p + 1) == Some(b'{') => {
                        self.push(TokenKind::String, text_start, p);
                        p = self.expr(p);
                        text_start = p;
                    }
                    c if c == q => {
                        p += 1;
                        break;
                    }
                    _ => p += 1,
                }
            }
            let p = p.min(self.b.len());
            self.push(TokenKind::String, text_start, p);
            return p;
        }
        {
            let mut p = start;
            let mut text_start = start;
            while let Some(c) = self.at(p) {
                match c {
                    b']' | b'\n' | b'\r' => break,
                    b'{' if self.at(p + 1) == Some(b'{') => {
                        self.push(TokenKind::String, text_start, p);
                        p = self.expr(p);
                        text_start = p;
                        continue;
                    }
                    b' ' | b'\t' if component.is_none() || self.next_is_attribute(p, component) => break,
                    _ => {}
                }
                p += 1;
            }
            let mut end = p;
            while end > text_start && matches!(self.at(end - 1), Some(b' ' | b'\t')) {
                end -= 1;
            }
            self.push(TokenKind::String, text_start, end);
            end
        }
    }

    /// Inside a default value, at whitespace: does an attribute follow?
    fn next_is_attribute(&self, p: usize, component: Option<&catalog::Component>) -> bool {
        let mut q = p;
        while matches!(self.at(q), Some(b' ' | b'\t')) {
            q += 1;
        }
        if self.src[q..].starts_with("/]") {
            return true;
        }
        if !self.at(q).is_some_and(is_name_start) {
            return false;
        }
        let name_start = q;
        while self.at(q).is_some_and(is_name_char) {
            q += 1;
        }
        match self.at(q) {
            Some(b'=') => true,
            None | Some(b' ' | b'\t' | b']' | b'/') => component.is_some_and(|c| {
                let name = &self.src[name_start..q];
                c.attrs
                    .iter()
                    .any(|attr| matches!(attr.ty, catalog::Ty::Bool) && attr.name.eq_ignore_ascii_case(name))
            }),
            _ => false,
        }
    }

    /// `{{ … }}` starting at `at`. Returns the position after it.
    fn expr(&mut self, at: usize) -> usize {
        self.push(TokenKind::Delimiter, at, at + 2);
        let mut p = at + 2;
        while let Some(c) = self.at(p) {
            match c {
                b'}' if self.at(p + 1) == Some(b'}') => {
                    self.push(TokenKind::Delimiter, p, p + 2);
                    return p + 2;
                }
                b'\n' | b']' => return p,
                b' ' | b'\t' | b'\r' => p += 1,
                b'"' | b'\'' => {
                    let start = p;
                    p += 1;
                    while let Some(d) = self.at(p) {
                        p += 1;
                        if d == b'\\' {
                            p += 1;
                        } else if d == c || d == b'\n' {
                            break;
                        }
                    }
                    let p2 = p.min(self.b.len());
                    self.push(TokenKind::String, start, p2);
                    p = p2;
                }
                b'0'..=b'9' => {
                    let start = p;
                    while self.at(p).is_some_and(|d| d.is_ascii_digit() || d == b'.') {
                        p += 1;
                    }
                    self.push(TokenKind::Number, start, p);
                }
                c if is_name_start(c) => {
                    let start = p;
                    while self.at(p).is_some_and(|d| is_name_char(d) || d == b'.') {
                        p += 1;
                    }
                    let word = &self.src[start..p];
                    let kind = if matches!(word, "true" | "false" | "null") {
                        TokenKind::Constant
                    } else {
                        TokenKind::Variable
                    };
                    self.push(kind, start, p);
                }
                b'!' | b'&' | b'|' | b'=' | b'<' | b'>' | b'(' | b')' => {
                    self.push(TokenKind::Operator, p, p + 1);
                    p += 1;
                }
                _ => {
                    // Anything else (`+`, `?`…) is shown as is; the checker reports it.
                    p += self.src[p..].chars().next().map_or(1, char::len_utf8);
                }
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<(TokenKind, &str)> {
        tokens(source)
            .into_iter()
            .map(|t| (t.kind, &source[t.span.start()..t.span.end()]))
            .collect()
    }

    #[test]
    fn tags_and_attributes() {
        use TokenKind::*;
        assert_eq!(
            kinds(r#"[card title="Hi {{u.name}}" open]x[/card]"#),
            vec![
                (Punctuation, "["),
                (Tag, "card"),
                (Attribute, "title"),
                (Punctuation, "="),
                (String, "\"Hi "),
                (Delimiter, "{{"),
                (Variable, "u.name"),
                (Delimiter, "}}"),
                (String, "\""),
                (Attribute, "open"),
                (Punctuation, "]"),
                (Punctuation, "[/"),
                (Tag, "card"),
                (Punctuation, "]"),
            ]
        );
    }

    #[test]
    fn control_and_expressions() {
        use TokenKind::*;
        assert_eq!(
            kinds("[if {{a >= 2 && !b}}]"),
            vec![
                (Punctuation, "["),
                (Keyword, "if"),
                (Delimiter, "{{"),
                (Variable, "a"),
                (Operator, ">="),
                (Number, "2"),
                (Operator, "&&"),
                (Operator, "!"),
                (Variable, "b"),
                (Delimiter, "}}"),
                (Punctuation, "]"),
            ]
        );
    }

    #[test]
    fn default_value_with_spaces_and_flag() {
        use TokenKind::*;
        assert_eq!(
            kinds("[quote=Ada Lovelace][url=https://x.dev newtab]"),
            vec![
                (Punctuation, "["),
                (Tag, "quote"),
                (Punctuation, "="),
                (String, "Ada Lovelace"),
                (Punctuation, "]["),
                (Tag, "url"),
                (Punctuation, "="),
                (String, "https://x.dev"),
                (Attribute, "newtab"),
                (Punctuation, "]"),
            ]
        );
    }

    #[test]
    fn raw_comments_and_escapes() {
        use TokenKind::*;
        assert_eq!(
            kinds("[!-- c --][[x]] [code][b]{{x}}[/code]"),
            vec![
                (Comment, "[!-- c --]"),
                (Escape, "[["),
                (Escape, "]]"),
                (Punctuation, "["),
                (Tag, "code"),
                (Punctuation, "]"),
                (Punctuation, "[/"),
                (Tag, "code"),
                (Punctuation, "]"),
            ]
        );
    }

    #[test]
    fn text_is_not_a_tag() {
        assert_eq!(kinds(r#"a [ b ] [b"] [1] {single}"#), vec![]);
        assert_eq!(kinds("[b never closed"), vec![]);
    }

    #[test]
    fn never_panics_on_odd_input() {
        for src in [
            "[",
            "{{",
            "[/",
            "[a=\"",
            "[a={{",
            "[code]",
            "{{\"",
            "[[",
            "]]",
            "ñ[b=ñ{{ñ}}]ñ",
            "[a b=c/",
        ] {
            let _ = tokens(src);
        }
    }
}
