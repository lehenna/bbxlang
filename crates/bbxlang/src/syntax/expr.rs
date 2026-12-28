//! Expressions inside `{{ … }}`.
//!
//! ```text
//! expr    = or
//! or      = and { "||" and }
//! and     = compare { "&&" compare }
//! compare = unary [ ("==" | "!=" | "<" | "<=" | ">" | ">=") unary ]
//! unary   = "!" unary | primary
//! primary = path | string | number | "true" | "false" | "null" | "(" expr ")"
//! path    = name { "." (name | digits) | "[" (digits | string) "]" }
//! ```

use serde_json::Value;

use crate::ast::{BinaryOp, Expr, Segment};
use crate::diagnostics::codes;
use crate::source::Span;

const MAX_DEPTH: usize = 64;

#[derive(Debug)]
pub struct ExprError {
    pub code: &'static str,
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
}

/// Parses the expression that starts at `start` (just after `{{`) and the
/// closing `}}`. Returns the expression and the offset after `}}`.
pub fn parse_braced(source: &str, start: usize) -> Result<(Expr, usize), ExprError> {
    let mut parser = ExprParser {
        src: source.as_bytes(),
        text: source,
        pos: start,
        depth: 0,
    };
    parser.skip_ws();
    if parser.at(b"}}") {
        return Err(parser.error(codes::MISSING_EXPRESSION, parser.pos, "empty `{{}}`", None));
    }
    let expr = parser.or()?;
    parser.skip_ws();
    if parser.at(b"}}") {
        return Ok((expr, parser.pos + 2));
    }
    Err(parser.unexpected())
}

struct ExprParser<'s> {
    src: &'s [u8],
    text: &'s str,
    pos: usize,
    depth: usize,
}

impl ExprParser<'_> {
    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn at(&self, token: &[u8]) -> bool {
        self.src[self.pos.min(self.src.len())..].starts_with(token)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    fn error(&self, code: &'static str, at: usize, message: impl Into<String>, hint: Option<&str>) -> ExprError {
        let end = (at + 1).min(self.src.len()).max(at);
        ExprError {
            code,
            span: Span::new(at, end),
            message: message.into(),
            hint: hint.map(str::to_owned),
        }
    }

    fn unexpected(&self) -> ExprError {
        let Some(c) = self.text.get(self.pos..).and_then(|rest| rest.chars().next()) else {
            return self.error(
                codes::UNTERMINATED_VALUE,
                self.pos,
                "`{{` is never closed",
                Some("add `}}`"),
            );
        };
        if c == '\n' || self.at(b"]") || self.at(b"[") {
            return self.error(
                codes::UNTERMINATED_VALUE,
                self.pos,
                "`{{` is never closed",
                Some("add `}}`"),
            );
        }
        let hint = match c {
            '+' | '-' | '*' | '/' | '%' => Some("bbxlang expressions only read values: compute it in your data"),
            '?' | ':' => Some("use `[if]` … `[else]` instead of `? :`"),
            '=' => Some("use `==` to compare"),
            '|' | '&' => Some("use `||` or `&&`"),
            _ => None,
        };
        ExprError {
            code: codes::INVALID_EXPRESSION,
            span: Span::new(self.pos, self.pos + c.len_utf8()),
            message: format!("unexpected `{c}` in expression"),
            hint: hint.map(str::to_owned),
        }
    }

    fn or(&mut self) -> Result<Expr, ExprError> {
        self.enter()?;
        let mut left = self.and()?;
        loop {
            self.skip_ws();
            if !self.at(b"||") {
                break;
            }
            self.pos += 2;
            let right = self.and()?;
            left = binary(BinaryOp::Or, left, right);
        }
        self.depth -= 1;
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, ExprError> {
        let mut left = self.compare()?;
        loop {
            self.skip_ws();
            if !self.at(b"&&") {
                break;
            }
            self.pos += 2;
            let right = self.compare()?;
            left = binary(BinaryOp::And, left, right);
        }
        Ok(left)
    }

    fn compare(&mut self) -> Result<Expr, ExprError> {
        let left = self.unary()?;
        self.skip_ws();
        let op = if self.at(b"==") {
            BinaryOp::Eq
        } else if self.at(b"!=") {
            BinaryOp::Ne
        } else if self.at(b"<=") {
            BinaryOp::Le
        } else if self.at(b">=") {
            BinaryOp::Ge
        } else if self.at(b"<") {
            BinaryOp::Lt
        } else if self.at(b">") {
            BinaryOp::Gt
        } else {
            return Ok(left);
        };
        self.pos += op.as_str().len();
        if self.at(b"=") {
            return Err(self.error(
                codes::INVALID_EXPRESSION,
                self.pos,
                "`===` is not needed",
                Some("`==` is already strict"),
            ));
        }
        let right = self.unary()?;
        Ok(binary(op, left, right))
    }

    fn unary(&mut self) -> Result<Expr, ExprError> {
        self.skip_ws();
        if self.peek() == Some(b'!') && !self.at(b"!=") {
            let start = self.pos;
            self.pos += 1;
            self.enter()?;
            let expr = self.unary()?;
            self.depth -= 1;
            let span = Span::new(start, expr.span().end());
            return Ok(Expr::Not {
                expr: Box::new(expr),
                span,
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ExprError> {
        self.skip_ws();
        let start = self.pos;
        match self.peek() {
            Some(b'(') => {
                self.pos += 1;
                let expr = self.or()?;
                self.skip_ws();
                if self.peek() != Some(b')') {
                    return Err(self.error(codes::INVALID_EXPRESSION, self.pos, "expected `)`", None));
                }
                self.pos += 1;
                Ok(expr)
            }
            Some(b'"' | b'\'') => {
                let value = self.string()?;
                Ok(literal(Value::String(value), start, self.pos))
            }
            Some(b'0'..=b'9' | b'-') => self.number(),
            Some(c) if is_name_start(c) => self.path(),
            _ => Err(self.unexpected()),
        }
    }

    fn number(&mut self) -> Result<Expr, ExprError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let digits = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9' | b'.')) {
            self.pos += 1;
        }
        let text = &self.text[start..self.pos];
        if self.pos == digits {
            self.pos = start;
            return Err(self.unexpected());
        }
        let value = if text.contains('.') {
            text.parse::<f64>()
                .ok()
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
        } else {
            text.parse::<i64>().ok().map(Value::from)
        };
        let Some(value) = value else {
            return Err(self.error(
                codes::INVALID_EXPRESSION,
                start,
                format!("`{text}` is not a number"),
                None,
            ));
        };
        Ok(literal(value, start, self.pos))
    }

    fn string(&mut self) -> Result<String, ExprError> {
        let start = self.pos;
        let quote = self.src[self.pos];
        self.pos += 1;
        let mut value = String::new();
        loop {
            let Some(c) = self.text[self.pos..].chars().next() else {
                return Err(self.error(codes::UNTERMINATED_STRING, start, "unterminated string", None));
            };
            self.pos += c.len_utf8();
            match c {
                '\n' => {
                    return Err(self.error(codes::UNTERMINATED_STRING, start, "unterminated string", None));
                }
                '\\' => {
                    if let Some(next) = self.text[self.pos..].chars().next() {
                        self.pos += next.len_utf8();
                        value.push(next);
                    }
                }
                c if c as u32 == u32::from(quote) => return Ok(value),
                c => value.push(c),
            }
        }
    }

    fn name(&mut self) -> &str {
        let start = self.pos;
        while self.peek().is_some_and(is_name_char) {
            self.pos += 1;
        }
        &self.text[start..self.pos]
    }

    fn path(&mut self) -> Result<Expr, ExprError> {
        let start = self.pos;
        let first = self.name().to_owned();
        let followed = matches!(self.peek(), Some(b'.' | b'['));
        if !followed {
            match first.as_str() {
                "true" => return Ok(literal(Value::Bool(true), start, self.pos)),
                "false" => return Ok(literal(Value::Bool(false), start, self.pos)),
                "null" => return Ok(literal(Value::Null, start, self.pos)),
                _ => {}
            }
        }
        let mut segments = vec![Segment::Key(first)];
        loop {
            match self.peek() {
                Some(b'.') => {
                    self.pos += 1;
                    if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                        segments.push(self.index()?);
                    } else if self.peek().is_some_and(is_name_start) {
                        segments.push(Segment::Key(self.name().to_owned()));
                    } else {
                        return Err(self.error(codes::INVALID_EXPRESSION, self.pos, "expected a name after `.`", None));
                    }
                }
                Some(b'[') => {
                    self.pos += 1;
                    self.skip_ws();
                    let segment = match self.peek() {
                        Some(b'"' | b'\'') => Segment::Key(self.string()?),
                        Some(b'0'..=b'9') => self.index()?,
                        _ => {
                            return Err(self.error(
                                codes::INVALID_EXPRESSION,
                                self.pos,
                                "expected a number or a string inside `[ ]`",
                                None,
                            ));
                        }
                    };
                    self.skip_ws();
                    if self.peek() != Some(b']') {
                        return Err(self.error(codes::INVALID_EXPRESSION, self.pos, "expected `]`", None));
                    }
                    self.pos += 1;
                    segments.push(segment);
                }
                Some(b'(') => {
                    return Err(self.error(
                        codes::INVALID_EXPRESSION,
                        self.pos,
                        "function calls are not allowed in expressions",
                        Some("use an `action=` on a button or form to call code"),
                    ));
                }
                _ => break,
            }
        }
        Ok(Expr::Path {
            segments,
            span: Span::new(start, self.pos),
        })
    }

    fn index(&mut self) -> Result<Segment, ExprError> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        self.text[start..self.pos]
            .parse::<u32>()
            .map(Segment::Index)
            .map_err(|_| self.error(codes::INVALID_EXPRESSION, start, "index is too large", None))
    }

    fn enter(&mut self) -> Result<(), ExprError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error(codes::TOO_DEEP, self.pos, "expression is nested too deeply", None));
        }
        Ok(())
    }
}

fn binary(op: BinaryOp, left: Expr, right: Expr) -> Expr {
    let span = left.span().join(right.span());
    Expr::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
        span,
    }
}

fn literal(value: Value, start: usize, end: usize) -> Expr {
    Expr::Literal {
        value,
        span: Span::new(start, end),
    }
}

pub fn is_name_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$'
}

pub fn is_name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'-')
}

/// Prints an expression back to bbxlang syntax (used by the formatter).
#[cfg_attr(not(feature = "fmt"), allow(dead_code))]
pub fn print(expr: &Expr, out: &mut String) {
    print_prec(expr, 0, out);
}

#[cfg_attr(not(feature = "fmt"), allow(dead_code))]
fn print_prec(expr: &Expr, parent: u8, out: &mut String) {
    match expr {
        Expr::Path { segments, .. } => print_path(segments, out),
        Expr::Literal { value, .. } => match value {
            Value::String(s) => print_string(s, out),
            other => out.push_str(&other.to_string()),
        },
        Expr::Not { expr, .. } => {
            out.push('!');
            print_prec(expr, 4, out);
        }
        Expr::Binary { op, left, right, .. } => {
            let prec = op.precedence();
            let wrap = prec < parent || (prec == 3 && parent == 3);
            if wrap {
                out.push('(');
            }
            print_prec(left, prec, out);
            out.push(' ');
            out.push_str(op.as_str());
            out.push(' ');
            print_prec(right, prec + u8::from(prec == 3), out);
            if wrap {
                out.push(')');
            }
        }
    }
}

#[cfg_attr(not(feature = "fmt"), allow(dead_code))]
pub fn print_path(segments: &[Segment], out: &mut String) {
    for (i, segment) in segments.iter().enumerate() {
        match segment {
            Segment::Key(key) if is_plain_name(key) => {
                if i > 0 {
                    out.push('.');
                }
                out.push_str(key);
            }
            Segment::Key(key) => {
                out.push('[');
                print_string(key, out);
                out.push(']');
            }
            Segment::Index(index) => {
                out.push('[');
                out.push_str(&index.to_string());
                out.push(']');
            }
        }
    }
}

#[cfg_attr(not(feature = "fmt"), allow(dead_code))]
fn is_plain_name(key: &str) -> bool {
    let bytes = key.as_bytes();
    !bytes.is_empty() && is_name_start(bytes[0]) && bytes.iter().all(|c| is_name_char(*c))
}

#[cfg_attr(not(feature = "fmt"), allow(dead_code))]
fn print_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        if matches!(c, '"' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Result<Expr, ExprError> {
        let source = format!("{{{{{input}}}}}");
        parse_braced(&source, 2).map(|(expr, _)| expr)
    }

    fn round_trip(input: &str) -> String {
        let mut out = String::new();
        print(&parse(input).unwrap(), &mut out);
        out
    }

    #[test]
    fn parses_paths_and_operators() {
        assert_eq!(round_trip("user.name"), "user.name");
        assert_eq!(round_trip("a.0.b"), "a[0].b");
        assert_eq!(round_trip("a['x y']"), "a[\"x y\"]");
        assert_eq!(round_trip("a&&b||!c"), "a && b || !c");
        assert_eq!(round_trip("(a || b) && c"), "(a || b) && c");
        assert_eq!(round_trip("count >= 10"), "count >= 10");
        assert_eq!(round_trip("x == 'a' && y != null"), "x == \"a\" && y != null");
    }

    #[test]
    fn rejects_code() {
        assert!(parse("a + b").is_err());
        assert!(parse("f(x)").is_err());
        assert!(parse("a = b").is_err());
        assert!(parse("a ? b : c").is_err());
        assert!(parse("").is_err());
    }
}
