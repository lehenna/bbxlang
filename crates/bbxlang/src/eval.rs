//! Evaluates expressions against JSON data.

use std::borrow::Cow;

use serde_json::Value;

use crate::ast::{BinaryOp, Expr, Node, Part, Segment};
use crate::backend::Plan;

/// Maximum number of items rendered by one `[each]`.
pub const MAX_ITEMS: usize = 10_000;

/// Inside `[each]`: `true` for the first item.
pub const FIRST: &str = "first";
/// Inside `[each]`: `true` for the last item.
pub const LAST: &str = "last";

enum Local<'a> {
    Item(&'a str, &'a Value),
    Index(&'a str, usize),
    /// `{{first}}` and `{{last}}` of the innermost `[each]`.
    Edges(bool, bool),
    /// A user component's prop.
    Prop(&'a str, Cow<'a, Value>),
    /// The start of a user component: nothing before it is visible.
    Barrier,
}

/// Data plus the `[each]` variables and component props in scope.
pub struct Scope<'a> {
    data: &'a Value,
    locals: Vec<Local<'a>>,
    /// The content given to each user component being rendered, innermost last.
    slots: Vec<Slot<'a>>,
    /// What is left of [`crate::components::MAX_EXPANSION`] for this render.
    budget: usize,
}

/// The content given to a user component, shown by its `[slot]`.
pub struct Slot<'a> {
    pub children: &'a [Node],
    /// The content compiled, when rendering a compiled template.
    pub plan: Option<&'a Plan>,
    /// The source the content is written in.
    pub source: &'a str,
    /// Whether there is any content (else `[slot]` shows its own).
    pub filled: bool,
    /// What showing the content costs ([`crate::components::weight`]).
    pub weight: usize,
    /// Where the component's locals start.
    barrier: usize,
}

/// What [`Scope::take_slot`] hides while a slot's content renders.
pub struct Hidden<'a> {
    pub slot: Slot<'a>,
    locals: Vec<Local<'a>>,
}

impl<'a> Scope<'a> {
    pub fn new(data: &'a Value) -> Self {
        Self {
            data,
            locals: Vec::new(),
            slots: Vec::new(),
            budget: crate::components::MAX_EXPANSION,
        }
    }

    /// Spends `cost` of the render's expansion budget. `false` when it does
    /// not fit: the component or slot renders nothing, and the budget is
    /// used up, so every later expansion of this render is skipped too.
    pub fn spend(&mut self, cost: usize) -> bool {
        let left = self.budget.checked_sub(cost);
        self.budget = left.unwrap_or(0);
        left.is_some()
    }

    /// Enters a user component: only `props` are visible until [`Scope::exit`].
    pub fn enter(
        &mut self,
        props: Vec<(&'a str, Cow<'a, Value>)>,
        children: &'a [Node],
        plan: Option<&'a Plan>,
        source: &'a str,
    ) {
        let barrier = self.locals.len();
        self.locals.push(Local::Barrier);
        self.locals
            .extend(props.into_iter().map(|(name, value)| Local::Prop(name, value)));
        self.slots.push(Slot {
            children,
            plan,
            source,
            filled: has_content(children),
            weight: crate::components::weight(children),
            barrier,
        });
    }

    pub fn exit(&mut self) {
        if let Some(slot) = self.slots.pop() {
            self.locals.truncate(slot.barrier);
        }
    }

    /// How many user components are being rendered, one inside another.
    pub fn depth(&self) -> usize {
        self.slots.len()
    }

    /// Leaves the innermost component to render the content it was given, in
    /// the scope where it was written. Undo with [`Scope::restore`].
    pub fn take_slot(&mut self) -> Option<Hidden<'a>> {
        let slot = self.slots.pop()?;
        let locals = self.locals.split_off(slot.barrier);
        Some(Hidden { slot, locals })
    }

    pub fn restore(&mut self, hidden: Hidden<'a>) {
        self.locals.extend(hidden.locals);
        self.slots.push(hidden.slot);
    }

    /// Enters one item of an `[each]` of `count` items. Its own names (`as=`,
    /// `index=`) win over `first` and `last`.
    pub fn push_item(&mut self, alias: &'a str, item: &'a Value, index_name: &'a str, index: usize, count: usize) {
        self.locals.push(Local::Edges(index == 0, index + 1 == count));
        self.locals.push(Local::Item(alias, item));
        self.locals.push(Local::Index(index_name, index));
    }

    pub fn pop_item(&mut self) {
        self.locals.truncate(self.locals.len().saturating_sub(3));
    }

    fn root(&self, name: &str) -> Cow<'a, Value> {
        for local in self.locals.iter().rev() {
            match local {
                Local::Item(alias, value) if *alias == name => return Cow::Borrowed(*value),
                Local::Index(alias, index) if *alias == name => return Cow::Owned(Value::from(*index)),
                Local::Prop(prop, value) if *prop == name => return value.clone(),
                Local::Edges(first, _) if name == FIRST => return Cow::Owned(Value::Bool(*first)),
                Local::Edges(_, last) if name == LAST => return Cow::Owned(Value::Bool(*last)),
                Local::Barrier => return Cow::Owned(Value::Null),
                _ => {}
            }
        }
        self.data.get(name).map_or(Cow::Owned(Value::Null), Cow::Borrowed)
    }

    pub fn path(&self, segments: &[Segment]) -> Cow<'a, Value> {
        let Some(Segment::Key(first)) = segments.first() else {
            return Cow::Owned(Value::Null);
        };
        let mut current = self.root(first);
        for segment in &segments[1..] {
            current = match current {
                Cow::Borrowed(value) => step(value, segment),
                Cow::Owned(value) => Cow::Owned(step(&value, segment).into_owned()),
            };
        }
        current
    }

    pub fn eval<'e>(&self, expr: &'e Expr) -> Cow<'e, Value>
    where
        'a: 'e,
    {
        match expr {
            Expr::Path { segments, .. } => self.path(segments),
            Expr::Literal { value, .. } => Cow::Borrowed(value),
            Expr::Not { expr, .. } => Cow::Owned(Value::Bool(!truthy(&self.eval(expr)))),
            Expr::Binary { op, left, right, .. } => {
                let left_value = self.eval(left);
                match op {
                    BinaryOp::Or if truthy(&left_value) => left_value,
                    BinaryOp::Or => self.eval(right),
                    BinaryOp::And if !truthy(&left_value) => left_value,
                    BinaryOp::And => self.eval(right),
                    op => Cow::Owned(Value::Bool(compare(*op, &left_value, &self.eval(right)))),
                }
            }
        }
    }

    /// Text of a value or template, for attributes.
    pub fn text(&self, parts: &[Part], out: &mut String) {
        for part in parts {
            match part {
                Part::Text { value } => out.push_str(value),
                Part::Expr { expr } => to_text(&self.eval(expr), out),
            }
        }
    }
}

fn step<'a>(value: &'a Value, segment: &Segment) -> Cow<'a, Value> {
    let found = match (value, segment) {
        (Value::Object(map), Segment::Key(key)) => map.get(key.as_str()),
        (Value::Array(items), Segment::Index(index)) => items.get(*index as usize),
        (Value::Array(items), Segment::Key(key)) if key == "length" => {
            return Cow::Owned(Value::from(items.len()));
        }
        (Value::String(s), Segment::Key(key)) if key == "length" => {
            return Cow::Owned(Value::from(s.chars().count()));
        }
        _ => None,
    };
    found.map_or(Cow::Owned(Value::Null), Cow::Borrowed)
}

/// Whether nodes show anything: more than blank text and comments.
pub fn has_content(nodes: &[Node]) -> bool {
    nodes.iter().any(|node| match node {
        Node::Text { value, .. } => !value.trim().is_empty(),
        Node::Comment { .. } => false,
        _ => true,
    })
}

/// `false`, `null`, `0`, `""` and `[]` are false; everything else is true.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(_) => true,
    }
}

fn compare(op: BinaryOp, left: &Value, right: &Value) -> bool {
    match op {
        BinaryOp::Eq => equal(left, right),
        BinaryOp::Ne => !equal(left, right),
        _ => {
            let ordering = match (left, right) {
                (Value::Number(a), Value::Number(b)) => a.as_f64().partial_cmp(&b.as_f64()),
                (Value::String(a), Value::String(b)) => Some(a.cmp(b)),
                _ => None,
            };
            let Some(ordering) = ordering else {
                return false;
            };
            match op {
                BinaryOp::Lt => ordering.is_lt(),
                BinaryOp::Le => ordering.is_le(),
                BinaryOp::Gt => ordering.is_gt(),
                _ => ordering.is_ge(),
            }
        }
    }
}

fn equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        _ => left == right,
    }
}

/// Text of a value: strings as is, numbers without a needless `.0`,
/// arrays joined with `, `, `null` and objects as nothing.
pub fn to_text(value: &Value, out: &mut String) {
    match value {
        Value::Null | Value::Object(_) => {}
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => push_number(n, out),
        Value::String(s) => out.push_str(s),
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                to_text(item, out);
            }
        }
    }
}

fn push_number(n: &serde_json::Number, out: &mut String) {
    use std::fmt::Write;
    if let Some(i) = n.as_i64() {
        push_int(i, out);
        return;
    }
    if n.is_f64()
        && let Some(f) = n.as_f64()
        && f.fract() == 0.0
        && f.abs() < 1e15
    {
        let _ = write!(out, "{}", f as i64);
        return;
    }
    let _ = write!(out, "{n}");
}

/// Writes an integer without the formatting machinery.
pub fn push_int(n: i64, out: &mut String) {
    let mut digits = [0u8; 20];
    let mut i = digits.len();
    let mut rest = n.unsigned_abs();
    loop {
        i -= 1;
        digits[i] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if n < 0 {
        out.push('-');
    }
    for &digit in &digits[i..] {
        out.push(digit as char);
    }
}

pub fn text_of(value: &Value) -> String {
    let mut out = String::new();
    to_text(value, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn eval(source: &str, data: &Value) -> Value {
        let text = format!("{{{{{source}}}}}");
        let (expr, _) = crate::syntax::expr::parse_braced(&text, 2).unwrap();
        Scope::new(data).eval(&expr).into_owned()
    }

    #[test]
    fn reads_paths_and_operators() {
        let data = json!({ "user": { "name": "Ada", "tags": ["a", "b"], "age": 36 } });
        assert_eq!(eval("user.name", &data), json!("Ada"));
        assert_eq!(eval("user.tags[1]", &data), json!("b"));
        assert_eq!(eval("user.tags.length", &data), json!(2));
        assert_eq!(eval("user.missing.deep", &data), json!(null));
        assert_eq!(eval("user.nick || 'anon'", &data), json!("anon"));
        assert_eq!(eval("user.age >= 18 && !user.banned", &data), json!(true));
        assert_eq!(eval("user.age == 36.0", &data), json!(true));
        assert_eq!(eval("'a' < 1", &data), json!(false));
    }

    #[test]
    fn prints_numbers_naturally() {
        assert_eq!(text_of(&json!(2.0)), "2");
        assert_eq!(text_of(&json!(1.5)), "1.5");
        assert_eq!(text_of(&json!(["a", 1])), "a, 1");
    }
}
