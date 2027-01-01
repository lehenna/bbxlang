//! Attribute values → validated props.
//!
//! One place decides what every attribute means, by its type in the catalog:
//! every renderer gets the same, already safe, values.

use std::borrow::Cow;

use serde_json::Value;

use super::{Choice, Prop};

use crate::ast::{AttrValue, Element, Expr, Node};
use crate::catalog::{Component, Ty};
use crate::components::PropType;
use crate::eval::{self, MAX_ITEMS, Scope};
use crate::messages::Messages;
use crate::style;
use crate::styles::Styles;

/// An attribute value before its type is applied.
enum Raw<'a> {
    /// `required` (no value).
    Flag,
    /// Written in the source; `true` when quoted.
    Static(Cow<'a, str>, bool),
    /// Computed from data.
    Dyn(Cow<'a, Value>),
}

impl<'a> Raw<'a> {
    fn from_attr(value: &'a AttrValue, scope: &Scope<'a>) -> Raw<'a> {
        match value {
            AttrValue::Flag => Raw::Flag,
            AttrValue::Text { value, quoted } => Raw::Static(Cow::Borrowed(value), *quoted),
            AttrValue::Template { parts } => {
                let mut text = String::new();
                scope.text(parts, &mut text);
                Raw::Dyn(Cow::Owned(Value::String(text)))
            }
            AttrValue::Expr { expr } => match expr {
                Expr::Literal { value, .. } => Raw::Static(Cow::Owned(eval::text_of(value)), value.is_string()),
                expr => Raw::Dyn(scope.eval(expr)),
            },
        }
    }

    /// The value as text, borrowed when possible.
    fn into_text(self) -> Cow<'a, str> {
        match self {
            Raw::Flag => Cow::Borrowed(""),
            Raw::Static(text, _) => text,
            Raw::Dyn(Cow::Borrowed(Value::String(text))) => Cow::Borrowed(text),
            Raw::Dyn(Cow::Owned(Value::String(text))) => Cow::Owned(text),
            Raw::Dyn(value) => Cow::Owned(eval::text_of(&value)),
        }
    }
}

/// Whether an attribute is a value that is missing or `null`.
pub fn is_null(value: &AttrValue, scope: &Scope<'_>) -> bool {
    matches!(value, AttrValue::Expr { expr } if scope.eval(expr).is_null())
}

/// The props of an element: valid attributes, by type, plus defaults.
#[inline(never)]
pub fn props<'a>(
    component: &'static Component,
    element: &'a Element,
    styles: &'a Styles,
    messages: &'a Messages,
    scope: &Scope<'a>,
    out: &mut Vec<(&'static str, Prop<'a>)>,
) {
    let mut props = PropList {
        start: out.len(),
        list: out,
    };
    // The last attribute of a name wins, even when it is invalid.
    let written_later = |name: &str, from: usize| element.attrs[from..].iter().any(|attr| attr.name == name);
    if let (Some(default), Some(name)) = (&element.default, component.default_attr)
        && !written_later(name, 0)
    {
        resolve(component, name, Raw::from_attr(&default.value, scope), &mut props);
    }
    for (i, attr) in element.attrs.iter().enumerate() {
        if !written_later(&attr.name, i + 1) {
            let raw = Raw::from_attr(&attr.value, scope);
            resolve(component, &attr.name, raw, &mut props);
        }
    }
    if let Some(name) = component.content_attr
        && component
            .default_attr
            .is_none_or(|default| default != name || element.default.is_none())
        && !written_later(name, 0)
        && let Some(value) = content_value(&element.children, scope)
    {
        resolve(component, name, value, &mut props);
    }
    if let Some(keys) = styles.keys(element, scope) {
        props.insert("style", Prop::Text(keys));
    }
    for spec in component.attrs {
        if let Some(default) = spec.default
            && !props.contains(spec.name)
        {
            let default = match spec.ty {
                Ty::Text => messages.get(component.name, spec.name).unwrap_or(default),
                _ => default,
            };
            // Typed like a written value: `around=1` is the number 1.
            let prop = coerce(spec.ty, Raw::Static(Cow::Borrowed(default), false))
                .unwrap_or(Prop::Text(Cow::Borrowed(default)));
            props.insert(spec.name, prop);
        }
    }
    // With `href` it is a link, which has no type.
    if component.name == "button" && !props.contains("type") && !props.contains("href") {
        // An unsafe `href` was dropped: it must not become the submit of a form.
        let link = element.attr("href").is_some();
        let kind = if link || props.contains("action") || props.contains("opens") {
            "button"
        } else {
            "submit"
        };
        props.insert("type", Prop::Text(Cow::Borrowed(kind)));
    }
}

/// The props of one element, at the end of the tree's list.
struct PropList<'l, 'a> {
    list: &'l mut Vec<(&'static str, Prop<'a>)>,
    start: usize,
}

impl<'a> PropList<'_, 'a> {
    fn contains(&self, name: &str) -> bool {
        self.list[self.start..].iter().any(|(key, _)| *key == name)
    }

    /// Sets a prop, replacing an earlier value.
    fn insert(&mut self, name: &'static str, value: Prop<'a>) {
        match self.list[self.start..].iter_mut().find(|(key, _)| *key == name) {
            Some(slot) => slot.1 = value,
            None => self.list.push((name, value)),
        }
    }
}

/// Validates one attribute and sets its prop.
fn resolve<'a>(component: &'static Component, name: &str, value: Raw<'a>, props: &mut PropList<'_, 'a>) {
    if let Some((name, prop)) = resolve_one(component, name, value) {
        props.insert(name, prop);
    }
}

/// The prop of one attribute value, as [`props`] would set it.
pub fn attr_prop<'a>(
    component: &'static Component,
    name: &str,
    value: &'a AttrValue,
    scope: &Scope<'a>,
) -> Option<(&'static str, Prop<'a>)> {
    resolve_one(component, name, Raw::from_attr(value, scope))
}

/// The prop of a key of the data, such as those of a match of `[bracket]`.
pub fn data_prop<'a>(
    component: &'static Component,
    name: &str,
    value: Cow<'a, Value>,
) -> Option<(&'static str, Prop<'a>)> {
    resolve_one(component, name, Raw::Dyn(value))
}

/// The value of a user component's prop, by its type. `None` when invalid.
pub fn prop_value<'a>(ty: &PropType, value: &'a AttrValue, scope: &Scope<'a>) -> Option<Cow<'a, Value>> {
    let raw = Raw::from_attr(value, scope);
    let ty = match ty {
        PropType::Enum(values) => {
            let text = raw.into_text();
            let text = text.trim();
            return values
                .iter()
                .any(|value| value == text)
                .then(|| Cow::Owned(Value::String(text.to_owned())));
        }
        PropType::Ty(ty) => *ty,
    };
    match (ty, raw) {
        // Values from data stay borrowed.
        (Ty::Any, Raw::Dyn(value)) => Some(value),
        (Ty::Text, Raw::Dyn(value)) if value.is_string() => Some(value),
        (ty, raw) => coerce(ty, raw).map(|prop| prop_json(prop)),
    }
}

/// A prop as JSON.
fn prop_json(prop: Prop<'_>) -> Cow<'_, Value> {
    match prop {
        Prop::Text(text) => Cow::Owned(Value::String(text.into_owned())),
        Prop::Bool(value) => Cow::Owned(Value::Bool(value)),
        Prop::Int(value) => Cow::Owned(Value::from(value)),
        Prop::Number(value) => Cow::Owned(Value::from(value)),
        Prop::Json(value) => value,
        Prop::Options(choices) => Cow::Owned(Value::Array(
            choices
                .into_iter()
                .map(|choice| serde_json::json!({ "value": choice.value, "label": choice.label }))
                .collect(),
        )),
    }
}

/// The type an attribute is validated with.
pub fn attr_type(component: &'static Component, name: &str) -> Option<Ty> {
    let spec = component.attr(name)?;
    Some(match (component.name, name) {
        ("field", "min" | "max") => Ty::Text,
        // Validated beyond their type.
        (_, "class")
        | ("youtube", "id")
        | ("email", "address")
        | ("pagination", "href")
        | ("flag", "code")
        | ("user", "flag")
        | ("matchup", "a-flag" | "b-flag")
        | ("time", "at")
        | ("matchup" | "event" | "message", "time")
        | ("countdown", "to")
        | ("twitch", "channel")
        | ("bracket", "matches")
        | ("standings", "zones")
        | ("standings" | "datagrid", "rows" | "columns")
        | ("chart", "data") => Ty::Url,
        _ => spec.ty,
    })
}

fn resolve_one<'a>(component: &'static Component, name: &str, value: Raw<'a>) -> Option<(&'static str, Prop<'a>)> {
    let spec = component.attr(name)?;
    let ty = match (component.name, name) {
        // Also dates and times, not only numbers.
        ("field", "min" | "max") => Ty::Text,
        _ => spec.ty,
    };
    let resolved = match (component.name, name) {
        (_, "class") => valid(value.into_text(), |text| style::classes(text) && !text.is_empty()),
        // The video id, also when written as a YouTube URL.
        ("youtube", "id") => style::youtube_id(&value.into_text()).map(|id| Prop::Text(Cow::Owned(id.to_owned()))),
        ("email", "address") => valid(value.into_text(), is_email),
        ("pagination", "href") => valid(value.into_text(), page_href),
        ("flag", "code") | ("user", "flag") | ("matchup", "a-flag" | "b-flag") => country(&value.into_text()),
        ("time", "at") | ("countdown", "to") => valid(value.into_text(), style::datetime),
        // `name` or `videos/123`, also when written as a URL.
        ("twitch", "channel") => style::twitch(&value.into_text()).map(|channel| Prop::Text(Cow::Owned(channel))),
        ("bracket", "matches") => match value {
            Raw::Dyn(value) if value.is_array() => Some(Prop::Json(value)),
            _ => None,
        },
        ("standings" | "datagrid", "rows") => match value {
            Raw::Dyn(value) => rows(value),
            _ => None,
        },
        ("standings" | "datagrid", "columns") | ("standings", "zones") => match coerce(Ty::Options, value) {
            Some(Prop::Options(choices)) => Some(Prop::Options(keyed(choices))),
            other => other,
        },
        ("chart", "data") => chart_data(value),
        _ => coerce(ty, value),
    };
    resolved.map(|prop| (spec.name, prop))
}

/// Applies an attribute type. `None` when the value is invalid or unsafe.
fn coerce(ty: Ty, value: Raw<'_>) -> Option<Prop<'_>> {
    match ty {
        Ty::Text => Some(Prop::Text(value.into_text())),
        Ty::Any => Some(match value {
            Raw::Flag => Prop::Bool(true),
            Raw::Static(text, quoted) => static_json(text, quoted),
            Raw::Dyn(value) => Prop::Json(value),
        }),
        Ty::Bool => match value {
            Raw::Flag => Some(Prop::Bool(true)),
            Raw::Static(text, _) => style::boolean(&text).map(Prop::Bool),
            Raw::Dyn(value) => Some(Prop::Bool(eval::truthy(&value))),
        },
        Ty::Options => Some(Prop::Options(match value {
            Raw::Flag => Vec::new(),
            Raw::Static(Cow::Borrowed(text), _) => split_choices(text),
            Raw::Static(Cow::Owned(text), _) => owned_choices(split_choices(&text)),
            Raw::Dyn(Cow::Borrowed(value)) => choices_of(value),
            Raw::Dyn(Cow::Owned(value)) => owned_choices(choices_of(&value)),
        })),
        // Its names mean something only with the styles: see `props`.
        Ty::Style => None,
        _ if matches!(value, Raw::Flag) => None,
        Ty::Url => valid(value.into_text(), |text| style::url(text).is_ok()),
        Ty::Color => valid(value.into_text(), |text| style::color(text).is_some()),
        Ty::Length => valid(value.into_text(), |text| style::length(text).is_some()),
        Ty::Space => valid(value.into_text(), |text| style::space(text).is_some()),
        Ty::Size => valid(value.into_text(), |text| style::size(text).is_some()),
        Ty::Int => style::int(&value.into_text()).map(Prop::Int),
        Ty::Number => style::number(&value.into_text()).map(number),
        Ty::Enum(allowed) => valid(value.into_text(), |text| allowed.contains(&text)),
        Ty::Ident => valid(value.into_text(), style::ident),
        Ty::Action => valid(value.into_text(), style::action),
    }
}

/// The trimmed text, when `ok` accepts it.
fn valid(text: Cow<'_, str>, ok: impl Fn(&str) -> bool) -> Option<Prop<'_>> {
    let text = trim(text);
    ok(&text).then_some(Prop::Text(text))
}

fn trim(text: Cow<'_, str>) -> Cow<'_, str> {
    match text {
        Cow::Borrowed(text) => Cow::Borrowed(text.trim()),
        Cow::Owned(text) if text.trim().len() == text.len() => Cow::Owned(text),
        Cow::Owned(text) => Cow::Owned(text.trim().to_owned()),
    }
}

/// Whole numbers as integers, so they print as `2`, not `2.0`.
fn number(n: f64) -> Prop<'static> {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        Prop::Int(n as i64)
    } else {
        Prop::Number(n)
    }
}

/// `value=12` is the number 12, `value="12"` the text "12".
fn static_json(text: Cow<'_, str>, quoted: bool) -> Prop<'_> {
    if quoted {
        return Prop::Text(text);
    }
    match &*text {
        "true" => Prop::Bool(true),
        "false" => Prop::Bool(false),
        "null" => Prop::Json(Cow::Owned(Value::Null)),
        _ => match serde_json::from_str::<serde_json::Number>(&text) {
            Ok(n) => Prop::Json(Cow::Owned(Value::Number(n))),
            Err(_) => Prop::Text(text),
        },
    }
}

/// A piece of content: text or a `{{value}}`.
enum Piece<'a> {
    Text(&'a str),
    Expr(&'a Expr),
}

/// The content as a single value, when it is only text and `{{values}}`.
fn content_value<'a>(children: &'a [Node], scope: &Scope<'a>) -> Option<Raw<'a>> {
    let mut pieces = Vec::with_capacity(children.len());
    for child in children {
        match child {
            Node::Text { value, .. } => pieces.push(Piece::Text(value)),
            Node::Value { expr, .. } => pieces.push(Piece::Expr(expr)),
            Node::Comment { .. } => {}
            _ => return None,
        }
    }
    // Trim surrounding whitespace: `[img] url [/img]`.
    if let Some(Piece::Text(text)) = pieces.first_mut() {
        *text = text.trim_start();
    }
    if let Some(Piece::Text(text)) = pieces.last_mut() {
        *text = text.trim_end();
    }
    pieces.retain(|piece| !matches!(piece, Piece::Text("")));
    match pieces.as_slice() {
        [] => None,
        [Piece::Text(text)] => Some(Raw::Static(Cow::Borrowed(text), false)),
        [Piece::Expr(expr)] => Some(Raw::Dyn(scope.eval(expr))),
        _ => {
            let mut text = String::new();
            for piece in &pieces {
                match piece {
                    Piece::Text(value) => text.push_str(value),
                    Piece::Expr(expr) => eval::to_text(&scope.eval(expr), &mut text),
                }
            }
            Some(Raw::Dyn(Cow::Owned(Value::String(text))))
        }
    }
}

/// An email address that is safe to link.
fn is_email(address: &str) -> bool {
    let address = address.trim();
    address.contains('@') && !address.contains(':') && style::url(address).is_ok()
}

/// `"a, b, c"` → `[(a, a), (b, b), (c, c)]`.
pub fn split_choices(text: &str) -> Vec<Choice<'_>> {
    text.split(',')
        .map(str::trim)
        .filter(|choice| !choice.is_empty())
        .map(|choice| Choice {
            value: Cow::Borrowed(choice),
            label: Cow::Borrowed(choice),
        })
        .collect()
}

/// Strings, numbers, or `{ value, label }` objects.
pub fn choices_of(value: &Value) -> Vec<Choice<'_>> {
    match value {
        Value::String(choices) => split_choices(choices),
        Value::Array(items) => items
            .iter()
            .take(MAX_ITEMS)
            .filter_map(|item| match item {
                Value::Object(map) => {
                    let value = text_cow(map.get("value")?);
                    let label = map.get("label").map_or_else(|| value.clone(), text_cow);
                    Some(Choice { value, label })
                }
                Value::Null => None,
                other => {
                    let value = text_cow(other);
                    Some(Choice {
                        label: value.clone(),
                        value,
                    })
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn owned_choices(choices: Vec<Choice<'_>>) -> Vec<Choice<'static>> {
    choices
        .into_iter()
        .map(|choice| Choice {
            value: Cow::Owned(choice.value.into_owned()),
            label: Cow::Owned(choice.label.into_owned()),
        })
        .collect()
}

fn text_cow(value: &Value) -> Cow<'_, str> {
    match value {
        Value::String(text) => Cow::Borrowed(text.as_str()),
        other => Cow::Owned(eval::text_of(other)),
    }
}

/// A page link template: has `{page}` and is a safe URL with a number in it.
/// Digits in place of `{page}` cannot make an unsafe URL safe.
fn page_href(text: &str) -> bool {
    text.contains("{page}") && style::url(&text.replace("{page}", "1")).is_ok()
}

/// A two-letter country code, uppercase.
fn country(text: &str) -> Option<Prop<'static>> {
    let code = text.trim();
    (code.len() == 2 && code.bytes().all(|c| c.is_ascii_alphabetic()))
        .then(|| Prop::Text(Cow::Owned(code.to_ascii_uppercase())))
}

/// Keys of a row whose values must be safe URLs.
const URL_KEYS: [&str; 2] = ["image", "href"];

fn safe_url(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => style::url(text).is_ok(),
        _ => false,
    }
}

/// Rows of a data table: a list, without unsafe `image` or `href` values.
fn rows(value: Cow<'_, Value>) -> Option<Prop<'_>> {
    let Value::Array(items) = &*value else {
        return None;
    };
    let row_ok = |row: &Value| match row {
        Value::Object(map) => URL_KEYS.iter().all(|key| map.get(*key).is_none_or(safe_url)),
        _ => true,
    };
    if items.len() <= MAX_ITEMS && items.iter().all(row_ok) {
        return Some(Prop::Json(value));
    }
    let rows = items
        .iter()
        .take(MAX_ITEMS)
        .map(|row| match row {
            Value::Object(map) => {
                let mut map = map.clone();
                for key in URL_KEYS {
                    if map.get(key).is_some_and(|value| !safe_url(value)) {
                        map.remove(key);
                    }
                }
                Value::Object(map)
            }
            other => other.clone(),
        })
        .collect();
    Some(Prop::Json(Cow::Owned(Value::Array(rows))))
}

/// Columns written `key: Label`: the key is the value.
fn keyed(choices: Vec<Choice<'_>>) -> Vec<Choice<'static>> {
    choices
        .into_iter()
        .map(|choice| {
            if choice.value == choice.label
                && let Some((key, label)) = choice.value.split_once(':')
            {
                return Choice {
                    value: Cow::Owned(key.trim().to_owned()),
                    label: Cow::Owned(label.trim().to_owned()),
                };
            }
            Choice {
                value: Cow::Owned(choice.value.into_owned()),
                label: Cow::Owned(choice.label.into_owned()),
            }
        })
        .collect()
}

/// `"key: Label, …"` → choices whose value is the key.
pub fn split_columns(text: &str) -> Vec<Choice<'static>> {
    keyed(split_choices(text))
}

/// Most points a chart draws.
pub const MAX_POINTS: usize = 1000;

/// Points of a chart: `[{ label, value }]`, numbers only.
fn chart_data(value: Raw<'_>) -> Option<Prop<'static>> {
    let point = |label: String, value: f64| serde_json::json!({ "label": label, "value": value });
    let points: Vec<Value> = match value {
        Raw::Flag => return None,
        Raw::Static(text, _) => text
            .split(',')
            .filter_map(|n| style::number(n.trim()))
            .filter(|n| n.is_finite())
            .take(MAX_POINTS)
            .map(|n| point(String::new(), n))
            .collect(),
        Raw::Dyn(value) => {
            let Value::Array(items) = &*value else {
                return None;
            };
            items
                .iter()
                .take(MAX_POINTS)
                .filter_map(|item| {
                    let (label, n) = match item {
                        Value::Object(map) => (
                            map.get("label").map(eval::text_of).unwrap_or_default(),
                            map.get("value")?,
                        ),
                        other => (String::new(), other),
                    };
                    let n = match n {
                        Value::Number(n) => n.as_f64()?,
                        Value::String(text) => style::number(text.trim())?,
                        _ => return None,
                    };
                    n.is_finite().then(|| point(label, n))
                })
                .collect()
        }
    };
    Some(Prop::Json(Cow::Owned(Value::Array(points))))
}
