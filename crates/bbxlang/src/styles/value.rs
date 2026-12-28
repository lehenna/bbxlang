//! The properties of a style and their values.

use serde::Serialize;
use serde::ser::{SerializeMap, Serializer};

use super::color::{self, Paint};
use crate::style::{SIZES, SPACES};

/// The value of a property. In JSON, a keyword is a string, a number a
/// number, and the rest say what they are: `{ "px": 16 }`, `{ "space": "md" }`,
/// `{ "theme": "primary", "alpha": 0.1 }`.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Keyword(&'static str),
    Number(f64),
    Length(f64, Unit),
    /// A space of the theme.
    Space(&'static str),
    /// A text size of the theme.
    Text(&'static str),
    /// A radius: `md` is the one of the theme, `sm` its half, `lg` one and a
    /// half, `full` a pill.
    Radius(&'static str),
    /// A font of the theme.
    Font(&'static str),
    Color(Paint),
    Shadows(Vec<Shadow>),
    Tracks(Vec<Track>),
    Line(Line),
    Transforms(Vec<Transform>),
    Transitions(Vec<Transition>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Px,
    Rem,
    Em,
    Percent,
    Vw,
    Vh,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::Px => "px",
            Unit::Rem => "rem",
            Unit::Em => "em",
            Unit::Percent => "%",
            Unit::Vw => "vw",
            Unit::Vh => "vh",
        }
    }
}

/// One shadow of `box-shadow`: lengths in the order they are written.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Shadow {
    pub x: Length,
    pub y: Length,
    pub blur: Length,
    pub spread: Length,
    pub color: Paint,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub inset: bool,
}

/// `{ "px": 16 }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Length(pub f64, pub Unit);

/// A row or a column of a grid.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Track {
    Fr(#[serde(serialize_with = "whole")] f64),
    Minmax(Box<(Track, Track)>),
    #[serde(untagged)]
    Length(Length),
    #[serde(untagged)]
    Keyword(&'static str),
    #[serde(untagged)]
    Repeat {
        repeat: Repeat,
        tracks: Vec<Track>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Repeat {
    AutoFill,
    AutoFit,
    #[serde(untagged)]
    Times(u16),
}

/// Where a cell of a grid starts or ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Line {
    Auto(bool),
    /// From 1; negative from the end.
    At(i16),
    Span(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Transform {
    Translate(Length, Length),
    Scale(f64, f64),
    /// In degrees, clockwise.
    Rotate(#[serde(serialize_with = "whole")] f64),
}

/// How a property changes: times in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Transition {
    pub property: &'static str,
    #[serde(serialize_with = "whole")]
    pub duration: f64,
    #[serde(serialize_with = "whole")]
    pub delay: f64,
    pub easing: &'static str,
}

/// Whole numbers without `.0`.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn whole<S: Serializer>(n: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        serializer.serialize_i64(*n as i64)
    } else {
        serializer.serialize_f64(*n)
    }
}

struct Whole(f64);

impl Serialize for Whole {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        whole(&self.0, serializer)
    }
}

fn single<S: Serializer>(serializer: S, key: &str, value: &impl Serialize) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(1))?;
    map.serialize_entry(key, value)?;
    map.end()
}

impl Serialize for Length {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        single(serializer, self.1.name(), &Whole(self.0))
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Keyword(word) => serializer.serialize_str(word),
            Value::Number(n) => whole(n, serializer),
            Value::Length(n, unit) => Length(*n, *unit).serialize(serializer),
            Value::Space(token) => single(serializer, "space", token),
            Value::Text(token) => single(serializer, "text", token),
            Value::Radius(token) => single(serializer, "radius", token),
            Value::Font(token) => single(serializer, "font", token),
            Value::Color(paint) => paint.serialize(serializer),
            Value::Shadows(list) => list.serialize(serializer),
            Value::Tracks(list) => list.serialize(serializer),
            Value::Line(line) => line.serialize(serializer),
            Value::Transforms(list) => list.serialize(serializer),
            Value::Transitions(list) => list.serialize(serializer),
        }
    }
}

/// A property that a style can set.
#[derive(Clone, Copy, Debug)]
pub struct Property {
    pub name: &'static str,
    /// What it sets, for a shorthand: `padding` is `padding-top`, ….
    pub parts: &'static [&'static str],
    accepts: Accepts,
    form: Form,
}

/// `{ name, parts?, values?, hint }`, for editors and docs.
impl Serialize for Property {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", self.name)?;
        if !self.parts.is_empty() {
            map.serialize_entry("parts", self.parts)?;
        }
        // The names of CSS are too many to help.
        let mut values = self.words();
        if values.len() > 100 {
            values.retain(|word| color::THEME.contains(word) || BORDER_STYLES.contains(word));
        }
        if !values.is_empty() {
            map.serialize_entry("values", &values)?;
        }
        map.serialize_entry("hint", &self.example())?;
        map.end()
    }
}

/// How a value is shared among the parts.
#[derive(Clone, Copy, Debug)]
enum Form {
    /// One value, the same for every part.
    One,
    /// From one to four values, like `padding`: top, right, bottom, left.
    Sides,
    /// One or two: the first part, the second.
    Pair,
    /// `1px solid border`.
    Border,
    Flex,
    /// `1 / 3`.
    Lines,
}

#[derive(Clone, Copy, Debug)]
enum Accepts {
    Words(&'static [&'static str]),
    /// Widths and heights; the word for "without it" is `auto` or `none`.
    Size(&'static str),
    Space,
    /// Like `Space`, also `auto` and negative.
    Margin,
    /// A length, negative or not.
    Offset(&'static str),
    /// A length that is not negative.
    Width,
    Radius,
    Color,
    Number(f64, f64),
    Integer,
    Weight,
    FontSize,
    LineHeight,
    Spacing,
    Font,
    Ratio,
    Shadow,
    Tracks,
    Line,
    Transform,
    Transition,
}

const BORDER_STYLES: &[&str] = &["none", "solid", "dashed", "dotted"];
const ALIGN: &[&str] = &["start", "end", "center", "stretch", "baseline"];
const ALIGN_SELF: &[&str] = &["auto", "start", "end", "center", "stretch", "baseline"];
const DISTRIBUTE: &[&str] = &[
    "start",
    "end",
    "center",
    "stretch",
    "space-between",
    "space-around",
    "space-evenly",
];
const OVERFLOW: &[&str] = &["visible", "hidden", "auto"];
const EASINGS: &[&str] = &["ease", "linear", "ease-in", "ease-out", "ease-in-out"];
const TRANSITIONS: &[&str] = &[
    "all",
    "color",
    "background-color",
    "border-color",
    "box-shadow",
    "opacity",
    "transform",
];

const fn own(name: &'static str, accepts: Accepts) -> Property {
    Property {
        name,
        parts: &[],
        accepts,
        form: Form::One,
    }
}

const fn short(name: &'static str, form: Form, parts: &'static [&'static str], accepts: Accepts) -> Property {
    Property {
        name,
        parts,
        accepts,
        form,
    }
}

/// Every property, shorthands included. The list is closed: each one means the
/// same in a browser and in a layout engine of its own.
#[rustfmt::skip]
pub const PROPERTIES: &[Property] = &[
    // Layout.
    own("display", Accepts::Words(&["block", "flex", "inline-flex", "grid", "none"])),
    own("flex-direction", Accepts::Words(&["row", "row-reverse", "column", "column-reverse"])),
    own("flex-wrap", Accepts::Words(&["nowrap", "wrap"])),
    short("flex", Form::Flex, &["flex-grow", "flex-shrink", "flex-basis"], Accepts::Number(0.0, 1e4)),
    own("flex-grow", Accepts::Number(0.0, 1e4)),
    own("flex-shrink", Accepts::Number(0.0, 1e4)),
    own("flex-basis", Accepts::Size("auto")),
    own("align-items", Accepts::Words(ALIGN)),
    own("align-self", Accepts::Words(ALIGN_SELF)),
    own("align-content", Accepts::Words(DISTRIBUTE)),
    own("justify-content", Accepts::Words(DISTRIBUTE)),
    own("justify-items", Accepts::Words(ALIGN)),
    own("justify-self", Accepts::Words(ALIGN_SELF)),
    short("place-items", Form::Pair, &["align-items", "justify-items"], Accepts::Words(ALIGN)),
    short("gap", Form::Pair, &["row-gap", "column-gap"], Accepts::Space),
    own("row-gap", Accepts::Space),
    own("column-gap", Accepts::Space),
    own("grid-template-columns", Accepts::Tracks),
    own("grid-template-rows", Accepts::Tracks),
    own("grid-auto-flow", Accepts::Words(&["row", "column"])),
    short("grid-column", Form::Lines, &["grid-column-start", "grid-column-end"], Accepts::Line),
    short("grid-row", Form::Lines, &["grid-row-start", "grid-row-end"], Accepts::Line),
    own("position", Accepts::Words(&["static", "relative", "absolute"])),
    short("inset", Form::Sides, &["top", "right", "bottom", "left"], Accepts::Offset("auto")),
    own("top", Accepts::Offset("auto")),
    own("right", Accepts::Offset("auto")),
    own("bottom", Accepts::Offset("auto")),
    own("left", Accepts::Offset("auto")),
    own("z-index", Accepts::Integer),
    short("overflow", Form::Pair, &["overflow-x", "overflow-y"], Accepts::Words(OVERFLOW)),
    own("overflow-x", Accepts::Words(OVERFLOW)),
    own("overflow-y", Accepts::Words(OVERFLOW)),
    // Size and space.
    own("width", Accepts::Size("auto")),
    own("height", Accepts::Size("auto")),
    own("min-width", Accepts::Size("auto")),
    own("min-height", Accepts::Size("auto")),
    own("max-width", Accepts::Size("none")),
    own("max-height", Accepts::Size("none")),
    own("aspect-ratio", Accepts::Ratio),
    short("padding", Form::Sides, &["padding-top", "padding-right", "padding-bottom", "padding-left"], Accepts::Space),
    short("padding-block", Form::Pair, &["padding-top", "padding-bottom"], Accepts::Space),
    short("padding-inline", Form::Pair, &["padding-left", "padding-right"], Accepts::Space),
    own("padding-top", Accepts::Space),
    own("padding-right", Accepts::Space),
    own("padding-bottom", Accepts::Space),
    own("padding-left", Accepts::Space),
    short("margin", Form::Sides, &["margin-top", "margin-right", "margin-bottom", "margin-left"], Accepts::Margin),
    short("margin-block", Form::Pair, &["margin-top", "margin-bottom"], Accepts::Margin),
    short("margin-inline", Form::Pair, &["margin-left", "margin-right"], Accepts::Margin),
    own("margin-top", Accepts::Margin),
    own("margin-right", Accepts::Margin),
    own("margin-bottom", Accepts::Margin),
    own("margin-left", Accepts::Margin),
    // Box.
    short("background", Form::One, &["background-color"], Accepts::Color),
    own("background-color", Accepts::Color),
    short("border", Form::Border, &[
        "border-top-width", "border-right-width", "border-bottom-width", "border-left-width",
        "border-top-style", "border-right-style", "border-bottom-style", "border-left-style",
        "border-top-color", "border-right-color", "border-bottom-color", "border-left-color",
    ], Accepts::Width),
    short("border-top", Form::Border, &["border-top-width", "border-top-style", "border-top-color"], Accepts::Width),
    short("border-right", Form::Border, &["border-right-width", "border-right-style", "border-right-color"], Accepts::Width),
    short("border-bottom", Form::Border, &["border-bottom-width", "border-bottom-style", "border-bottom-color"], Accepts::Width),
    short("border-left", Form::Border, &["border-left-width", "border-left-style", "border-left-color"], Accepts::Width),
    short("border-width", Form::Sides, &["border-top-width", "border-right-width", "border-bottom-width", "border-left-width"], Accepts::Width),
    short("border-style", Form::Sides, &["border-top-style", "border-right-style", "border-bottom-style", "border-left-style"], Accepts::Words(BORDER_STYLES)),
    short("border-color", Form::One, &["border-top-color", "border-right-color", "border-bottom-color", "border-left-color"], Accepts::Color),
    own("border-top-width", Accepts::Width),
    own("border-right-width", Accepts::Width),
    own("border-bottom-width", Accepts::Width),
    own("border-left-width", Accepts::Width),
    own("border-top-style", Accepts::Words(BORDER_STYLES)),
    own("border-right-style", Accepts::Words(BORDER_STYLES)),
    own("border-bottom-style", Accepts::Words(BORDER_STYLES)),
    own("border-left-style", Accepts::Words(BORDER_STYLES)),
    own("border-top-color", Accepts::Color),
    own("border-right-color", Accepts::Color),
    own("border-bottom-color", Accepts::Color),
    own("border-left-color", Accepts::Color),
    short("border-radius", Form::Sides, &["border-top-left-radius", "border-top-right-radius", "border-bottom-right-radius", "border-bottom-left-radius"], Accepts::Radius),
    own("border-top-left-radius", Accepts::Radius),
    own("border-top-right-radius", Accepts::Radius),
    own("border-bottom-right-radius", Accepts::Radius),
    own("border-bottom-left-radius", Accepts::Radius),
    short("outline", Form::Border, &["outline-width", "outline-style", "outline-color"], Accepts::Width),
    own("outline-width", Accepts::Width),
    own("outline-style", Accepts::Words(BORDER_STYLES)),
    own("outline-color", Accepts::Color),
    own("outline-offset", Accepts::Spacing),
    own("box-shadow", Accepts::Shadow),
    own("opacity", Accepts::Number(0.0, 1.0)),
    own("object-fit", Accepts::Words(&["fill", "contain", "cover", "none", "scale-down"])),
    own("cursor", Accepts::Words(&["auto", "default", "pointer", "not-allowed"])),
    own("transform", Accepts::Transform),
    own("transition", Accepts::Transition),
    // Text.
    own("color", Accepts::Color),
    own("font-family", Accepts::Font),
    own("font-size", Accepts::FontSize),
    own("font-weight", Accepts::Weight),
    own("font-style", Accepts::Words(&["normal", "italic"])),
    own("font-variant-numeric", Accepts::Words(&["normal", "tabular-nums"])),
    own("line-height", Accepts::LineHeight),
    own("letter-spacing", Accepts::Spacing),
    own("text-align", Accepts::Words(&["start", "end", "left", "right", "center", "justify"])),
    own("text-transform", Accepts::Words(&["none", "uppercase", "lowercase", "capitalize"])),
    short("text-decoration", Form::One, &["text-decoration-line"], Accepts::Words(&["none", "underline", "line-through"])),
    own("text-overflow", Accepts::Words(&["clip", "ellipsis"])),
    own("white-space", Accepts::Words(&["normal", "nowrap", "pre", "pre-wrap"])),
    own("overflow-wrap", Accepts::Words(&["normal", "anywhere"])),
];

pub fn property(name: &str) -> Option<&'static Property> {
    PROPERTIES.iter().find(|property| property.name == name)
}

/// A decimal number, without exponent. Not huge.
pub(super) fn number(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    if !digits.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        || !digits.bytes().all(|c| c.is_ascii_digit() || c == b'.')
    {
        return None;
    }
    // `-0` is 0.
    text.parse().ok().filter(|n: &f64| n.abs() <= 1e6).map(|n| n + 0.0)
}

/// `16px`, `1.5rem`, `50%` or `0`.
fn length(text: &str) -> Option<Length> {
    if let Some(n) = number(text) {
        return (n == 0.0).then_some(Length(0.0, Unit::Px));
    }
    [Unit::Px, Unit::Rem, Unit::Em, Unit::Percent, Unit::Vw, Unit::Vh]
        .into_iter()
        .find_map(|unit| Some(Length(number(text.strip_suffix(unit.name())?)?, unit)))
}

fn positive(text: &str) -> Option<Value> {
    length(text).filter(|length| length.0 >= 0.0).map(value_of)
}

fn value_of(length: Length) -> Value {
    Value::Length(length.0, length.1)
}

fn word(list: &[&'static str], text: &str) -> Option<&'static str> {
    list.iter().copied().find(|word| *word == text)
}

/// The pieces between `separator`s out of parentheses.
fn split(text: &str, separator: impl Fn(char) -> bool) -> Vec<&str> {
    let mut list = Vec::new();
    let (mut depth, mut start) = (0_i32, 0);
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if depth == 0 && separator(c) => {
                list.push(text[start..i].trim());
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    list.push(text[start..].trim());
    list
}

fn words(text: &str) -> Vec<&str> {
    let mut list = split(text, |c| c.is_ascii_whitespace());
    list.retain(|word| !word.is_empty());
    list
}

/// What is inside `name(…)`.
fn call<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    text.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')
}

impl Property {
    /// What a value sets, without shorthands. `None` when it is not valid.
    pub(super) fn read(&'static self, text: &str) -> Option<Vec<(&'static str, Value)>> {
        let parts = if self.parts.is_empty() {
            std::slice::from_ref(&self.name)
        } else {
            self.parts
        };
        let set = |values: &[Value]| {
            parts
                .iter()
                .copied()
                .zip(values.iter().cycle().cloned())
                .collect::<Vec<_>>()
        };
        match self.form {
            Form::One => self.accepts.read(text).map(|value| set(&[value])),
            Form::Sides | Form::Pair => {
                let list = words(text)
                    .into_iter()
                    .map(|text| self.accepts.read(text))
                    .collect::<Option<Vec<_>>>()?;
                Some(match (list.as_slice(), self.form) {
                    ([_] | [_, _], _) => set(&list),
                    ([a, b, c], Form::Sides) => set(&[a.clone(), b.clone(), c.clone(), b.clone()]),
                    ([_, _, _, _], Form::Sides) => set(&list),
                    _ => return None,
                })
            }
            Form::Border => {
                let (width, style, color) = border(text)?;
                let sides = parts.len() / 3;
                Some(
                    [width, Value::Keyword(style), Value::Color(color)]
                        .iter()
                        .enumerate()
                        .flat_map(|(i, value)| {
                            parts[i * sides..(i + 1) * sides]
                                .iter()
                                .map(|part| (*part, value.clone()))
                        })
                        .collect(),
                )
            }
            Form::Flex => {
                let auto = Value::Keyword("auto");
                let zero = Value::Length(0.0, Unit::Percent);
                let grow = |text: &str| self.accepts.read(text);
                Some(match words(text).as_slice() {
                    ["none"] => set(&[Value::Number(0.0), Value::Number(0.0), auto]),
                    ["auto"] => set(&[Value::Number(1.0), Value::Number(1.0), auto]),
                    [a] => set(&[grow(a)?, Value::Number(1.0), zero]),
                    [a, b] => match grow(b) {
                        Some(b) => set(&[grow(a)?, b, zero]),
                        None => set(&[grow(a)?, Value::Number(1.0), Accepts::Size("auto").read(b)?]),
                    },
                    [a, b, c] => set(&[grow(a)?, grow(b)?, Accepts::Size("auto").read(c)?]),
                    _ => return None,
                })
            }
            Form::Lines => {
                let auto = Value::Line(Line::Auto(true));
                Some(match split(text, |c| c == '/').as_slice() {
                    [a] => set(&[self.accepts.read(a)?, auto]),
                    [a, b] => set(&[self.accepts.read(a)?, self.accepts.read(b)?]),
                    _ => return None,
                })
            }
        }
    }

    /// The words it accepts, for suggestions.
    pub fn words(&self) -> Vec<&'static str> {
        match self.accepts {
            Accepts::Words(list) => list.to_vec(),
            Accepts::Size(word) => vec![word],
            Accepts::Space => SPACES.to_vec(),
            Accepts::Margin | Accepts::Offset(_) => SPACES.iter().copied().chain(["auto"]).collect(),
            Accepts::Width if matches!(self.form, Form::Border) => {
                color::names().chain(BORDER_STYLES.iter().copied()).collect()
            }
            Accepts::Radius => RADII.to_vec(),
            Accepts::Color => color::names().collect(),
            Accepts::FontSize => SIZES.to_vec(),
            Accepts::Weight => vec!["normal", "bold"],
            Accepts::Font => FONTS.to_vec(),
            Accepts::Tracks => vec!["none"],
            Accepts::Transition => TRANSITIONS.iter().chain(EASINGS).copied().collect(),
            _ => Vec::new(),
        }
    }

    /// How its value is written, in a few words.
    pub fn example(&self) -> String {
        match self.form {
            Form::Border => return "for example `1px solid border`".to_owned(),
            Form::Flex => return "for example `1`, `none` or `1 1 12rem`".to_owned(),
            Form::Lines => return "for example `span 2` or `1 / -1`".to_owned(),
            _ => {}
        }
        let list = |words: &[&str]| format!("use one of: {}", words.join(", "));
        match self.accepts {
            Accepts::Words(words) => list(words),
            Accepts::Size(word) => format!("use a size such as `12rem` or `50%`, or `{word}`"),
            Accepts::Space => format!("use {} or a size such as `12px`", SPACES.join(", ")),
            Accepts::Margin | Accepts::Offset(_) => {
                format!("use {}, auto or a size such as `12px`", SPACES.join(", "))
            }
            Accepts::Width | Accepts::Spacing => "use a size such as `1px`".to_owned(),
            Accepts::Radius => format!("use {} or a size such as `8px`", RADII.join(", ")),
            Accepts::Color => {
                "use a color of the theme (primary, surface, border…), `#hex` or a CSS name; `primary / 10%` is 10% opaque"
                    .to_owned()
            }
            Accepts::Number(min, max) if max <= 1.0 => format!("use a number from {min} to {max}"),
            Accepts::Number(..) => "use a number, not negative".to_owned(),
            Accepts::Integer => "use a whole number".to_owned(),
            Accepts::Weight => "use normal, bold or a number from 100 to 900".to_owned(),
            Accepts::FontSize => format!("use {} or a size such as `18px`", SIZES.join(", ")),
            Accepts::LineHeight => "use a number such as `1.5`, or a size".to_owned(),
            Accepts::Font => list(FONTS),
            Accepts::Ratio => "for example `16 / 9` or `auto`".to_owned(),
            Accepts::Shadow => "for example `0 1px 3px black / 20%`, or `none`".to_owned(),
            Accepts::Tracks => "for example `1fr 2fr`, `repeat(3, 1fr)` or `repeat(auto-fill, minmax(12rem, 1fr))`".to_owned(),
            Accepts::Line => "for example `span 2`".to_owned(),
            Accepts::Transform => "for example `translate(0, -2px)`, `scale(1.05)` or `rotate(45deg)`".to_owned(),
            Accepts::Transition => format!(
                "for example `opacity 150ms ease`; it can change {}",
                TRANSITIONS.join(", ")
            ),
        }
    }
}

pub(super) const RADII: &[&str] = &["none", "sm", "md", "lg", "full"];
const FONTS: &[&str] = &["inherit", "mono"];

impl Accepts {
    fn read(self, text: &str) -> Option<Value> {
        match self {
            Accepts::Words(list) => word(list, text).map(Value::Keyword),
            Accepts::Size(none) => word(&[none], text).map(Value::Keyword).or_else(|| positive(text)),
            Accepts::Space => word(SPACES, text).map(Value::Space).or_else(|| positive(text)),
            Accepts::Margin => word(SPACES, text)
                .map(Value::Space)
                .or_else(|| word(&["auto"], text).map(Value::Keyword))
                .or_else(|| length(text).map(value_of)),
            Accepts::Offset(auto) => word(&[auto], text)
                .map(Value::Keyword)
                .or_else(|| word(SPACES, text).map(Value::Space))
                .or_else(|| length(text).map(value_of)),
            Accepts::Width => positive(text).filter(|value| !matches!(value, Value::Length(_, Unit::Percent))),
            Accepts::Radius => word(RADII, text).map(Value::Radius).or_else(|| positive(text)),
            Accepts::Color => color::paint(text).map(Value::Color),
            Accepts::Number(min, max) => number(text).filter(|n| (min..=max).contains(n)).map(Value::Number),
            Accepts::Integer => text
                .parse::<i32>()
                .ok()
                .filter(|n| n.abs() <= 1000)
                .map(|n| Value::Number(f64::from(n))),
            Accepts::Weight => match text {
                "normal" => Some(Value::Number(400.0)),
                "bold" => Some(Value::Number(700.0)),
                text => text
                    .parse::<u16>()
                    .ok()
                    .filter(|n| (100..=900).contains(n))
                    .map(|n| Value::Number(f64::from(n))),
            },
            Accepts::FontSize => word(SIZES, text).map(Value::Text).or_else(|| positive(text)),
            Accepts::LineHeight => number(text)
                .filter(|n| (0.0..=100.0).contains(n))
                .map(Value::Number)
                .or_else(|| positive(text)),
            Accepts::Spacing => length(text).filter(|length| length.1 != Unit::Percent).map(value_of),
            Accepts::Font => match text {
                "inherit" => Some(Value::Keyword("inherit")),
                text => word(FONTS, text).map(Value::Font),
            },
            Accepts::Ratio => {
                if text == "auto" {
                    return Some(Value::Keyword("auto"));
                }
                let ratio = match split(text, |c| c == '/').as_slice() {
                    [ratio] => number(ratio)?,
                    [width, height] => number(width)? / number(height)?,
                    _ => return None,
                };
                (ratio.is_finite() && ratio > 0.0).then_some(Value::Number(ratio))
            }
            Accepts::Shadow => {
                if text == "none" {
                    return Some(Value::Shadows(Vec::new()));
                }
                let list = split(text, |c| c == ',');
                (list.len() <= 4)
                    .then(|| list.into_iter().map(shadow).collect::<Option<_>>())
                    .flatten()
                    .map(Value::Shadows)
            }
            Accepts::Tracks => {
                if text == "none" {
                    return Some(Value::Tracks(Vec::new()));
                }
                tracks(text).map(Value::Tracks)
            }
            Accepts::Line => line(text).map(Value::Line),
            Accepts::Transform => {
                if text == "none" {
                    return Some(Value::Transforms(Vec::new()));
                }
                let list = words(text);
                (1..=4)
                    .contains(&list.len())
                    .then(|| list.into_iter().map(transform).collect::<Option<_>>())
                    .flatten()
                    .map(Value::Transforms)
            }
            Accepts::Transition => {
                if text == "none" {
                    return Some(Value::Transitions(Vec::new()));
                }
                let list = split(text, |c| c == ',');
                (list.len() <= TRANSITIONS.len())
                    .then(|| list.into_iter().map(transition).collect::<Option<_>>())
                    .flatten()
                    .map(Value::Transitions)
            }
        }
    }
}

/// Width, style and color, in any order; `none` is no border.
fn border(text: &str) -> Option<(Value, &'static str, Paint)> {
    let (mut width, mut style, mut rest) = (None, None, Vec::new());
    for piece in words(text) {
        if width.is_none()
            && let Some(value) = Accepts::Width.read(piece)
        {
            width = Some(value);
        } else if style.is_none()
            && let Some(value) = word(BORDER_STYLES, piece)
        {
            style = Some(value);
        } else {
            rest.push(piece);
        }
    }
    let color = match rest.as_slice() {
        [] => color::paint("current"),
        rest => color::paint(&rest.join(" ")),
    }?;
    // Without a style there is no border in CSS: nobody wants that.
    let style = style.or_else(|| width.as_ref().map(|_| "solid"))?;
    let none = Value::Length(0.0, Unit::Px);
    let width = match style {
        "none" => none,
        _ => width.unwrap_or(Value::Length(1.0, Unit::Px)),
    };
    Some((width, style, color))
}

fn shadow(text: &str) -> Option<Shadow> {
    let (mut inset, mut lengths, mut rest) = (false, Vec::new(), Vec::new());
    for piece in words(text) {
        match length(piece) {
            _ if piece == "inset" && !inset => inset = true,
            Some(length) if rest.is_empty() && lengths.len() < 4 && length.1 != Unit::Percent => lengths.push(length),
            _ => rest.push(piece),
        }
    }
    let zero = Length(0.0, Unit::Px);
    let (x, y) = (*lengths.first()?, *lengths.get(1)?);
    let blur = lengths.get(2).copied().unwrap_or(zero);
    if blur.0 < 0.0 {
        return None;
    }
    Some(Shadow {
        x,
        y,
        blur,
        spread: lengths.get(3).copied().unwrap_or(zero),
        color: match rest.as_slice() {
            [] => color::paint("current"),
            rest => color::paint(&rest.join(" ")),
        }?,
        inset,
    })
}

fn tracks(text: &str) -> Option<Vec<Track>> {
    let list = words(text);
    if list.is_empty() || list.len() > 24 {
        return None;
    }
    let mut automatic = 0;
    let tracks = list
        .into_iter()
        .map(|text| {
            let Some(inner) = call(text, "repeat") else {
                return track(text);
            };
            let (count, inner) = inner.split_once(',')?;
            let repeat = match count.trim() {
                "auto-fill" => Repeat::AutoFill,
                "auto-fit" => Repeat::AutoFit,
                count => Repeat::Times(count.parse().ok().filter(|n| (1..=24).contains(n))?),
            };
            let tracks = words(inner).into_iter().map(track).collect::<Option<Vec<_>>>()?;
            if tracks.is_empty() || tracks.len() > 24 {
                return None;
            }
            if !matches!(repeat, Repeat::Times(_)) {
                automatic += 1;
                // How many fit is only known when each has a size.
                if !tracks.iter().all(sized) {
                    return None;
                }
            }
            Some(Track::Repeat { repeat, tracks })
        })
        .collect::<Option<Vec<_>>>()?;
    let mixed = automatic > 0
        && !tracks.iter().all(|track| {
            matches!(
                track,
                Track::Repeat {
                    repeat: Repeat::AutoFill | Repeat::AutoFit,
                    ..
                }
            ) || sized(track)
        });
    (automatic <= 1 && !mixed).then_some(tracks)
}

fn sized(track: &Track) -> bool {
    match track {
        Track::Length(_) => true,
        Track::Minmax(both) => matches!(both.0, Track::Length(_)) || matches!(both.1, Track::Length(_)),
        _ => false,
    }
}

fn track(text: &str) -> Option<Track> {
    if let Some(inner) = call(text, "minmax") {
        let (min, max) = inner.split_once(',')?;
        let (min, max) = (simple_track(min.trim())?, simple_track(max.trim())?);
        // `fr` is what is left: never a minimum.
        return (!matches!(min, Track::Fr(_))).then(|| Track::Minmax(Box::new((min, max))));
    }
    simple_track(text)
}

fn simple_track(text: &str) -> Option<Track> {
    if let Some(word) = word(&["auto", "min-content", "max-content"], text) {
        return Some(Track::Keyword(word));
    }
    if let Some(n) = text.strip_suffix("fr") {
        return number(n).filter(|n| *n >= 0.0).map(Track::Fr);
    }
    length(text).filter(|length| length.0 >= 0.0).map(Track::Length)
}

fn line(text: &str) -> Option<Line> {
    if text == "auto" {
        return Some(Line::Auto(true));
    }
    if let Some(n) = text.strip_prefix("span ") {
        return n.trim().parse().ok().filter(|n| (1..=24).contains(n)).map(Line::Span);
    }
    text.parse()
        .ok()
        .filter(|n: &i16| *n != 0 && (-25..=25).contains(n))
        .map(Line::At)
}

fn transform(text: &str) -> Option<Transform> {
    let pair = |inner: &str| -> Option<(String, Option<String>)> {
        match split(inner, |c| c == ',').as_slice() {
            [a] => Some(((*a).to_owned(), None)),
            [a, b] => Some(((*a).to_owned(), Some((*b).to_owned()))),
            _ => None,
        }
    };
    let zero = Length(0.0, Unit::Px);
    if let Some(inner) = call(text, "translate") {
        let (x, y) = pair(inner)?;
        return Some(Transform::Translate(length(&x)?, y.map_or(Some(zero), |y| length(&y))?));
    }
    if let Some(inner) = call(text, "translateX") {
        return Some(Transform::Translate(length(inner.trim())?, zero));
    }
    if let Some(inner) = call(text, "translateY") {
        return Some(Transform::Translate(zero, length(inner.trim())?));
    }
    if let Some(inner) = call(text, "scale") {
        let (x, y) = pair(inner)?;
        let read = |text: &str| number(text).filter(|n| n.abs() <= 100.0);
        let x = read(&x)?;
        return Some(Transform::Scale(x, y.map_or(Some(x), |y| read(&y))?));
    }
    if let Some(inner) = call(text, "rotate") {
        return number(inner.trim().strip_suffix("deg")?).map(Transform::Rotate);
    }
    None
}

fn transition(text: &str) -> Option<Transition> {
    let (mut property, mut easing, mut times) = (None, None, Vec::new());
    for piece in words(text) {
        // The shorthand is how everyone writes it.
        let name = if piece == "background" {
            "background-color"
        } else {
            piece
        };
        if let Some(time) = time(piece) {
            times.push(time);
        } else if let (None, Some(word)) = (easing, word(EASINGS, piece)) {
            easing = Some(word);
        } else if let (None, Some(word)) = (property, word(TRANSITIONS, name)) {
            property = Some(word);
        } else {
            return None;
        }
    }
    let (duration, delay) = match times.as_slice() {
        [duration] => (*duration, 0.0),
        [duration, delay] => (*duration, *delay),
        _ => return None,
    };
    Some(Transition {
        property: property.unwrap_or("all"),
        duration,
        delay,
        easing: easing.unwrap_or("ease"),
    })
}

/// `150ms` or `0.2s`, up to ten seconds.
fn time(text: &str) -> Option<f64> {
    let ms = match text.strip_suffix("ms") {
        Some(n) => number(n)?,
        None => number(text.strip_suffix('s')?)? * 1000.0,
    };
    (0.0..=10_000.0).contains(&ms).then_some(ms)
}

/// Why only a library can set this: it can put things over the page around.
pub(super) fn reaches_out(property: &str, value: &Value) -> Option<&'static str> {
    /// Sizes that stay near: up to 64 pixels.
    fn near(length: Length) -> bool {
        match length.1 {
            Unit::Px => length.0.abs() <= 64.0,
            Unit::Rem => length.0.abs() <= 4.0,
            _ => length.0 == 0.0,
        }
    }
    match (property, value) {
        ("position", Value::Keyword("absolute")) => Some("`position: absolute`"),
        ("top" | "right" | "bottom" | "left", value) if *value != Value::Keyword("auto") => {
            Some("moving things with `top`, `right`, `bottom` and `left`")
        }
        ("z-index", _) => Some("`z-index`"),
        ("transform", Value::Transforms(list)) if !list.is_empty() => Some("`transform`"),
        (_, Value::Length(n, _)) if property.starts_with("margin") && *n < 0.0 => Some("a negative margin"),
        ("box-shadow", Value::Shadows(list))
            if list.iter().any(|shadow| {
                !shadow.inset && ![shadow.x, shadow.y, shadow.blur, shadow.spread].into_iter().all(near)
            }) =>
        {
            Some("a shadow of more than 64px")
        }
        ("outline-width" | "outline-offset", Value::Length(n, unit)) if !near(Length(*n, *unit)) => {
            Some("an outline of more than 64px")
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(name: &str, value: &str) -> String {
        let set = property(name).unwrap().read(value);
        set.map_or_else(
            || "invalid".to_owned(),
            |set| serde_json::to_string(&super::super::Set(set)).unwrap(),
        )
    }

    #[test]
    fn shorthands_set_properties_that_exist() {
        for shorthand in PROPERTIES {
            for part in shorthand.parts {
                let known = property(part).is_some_and(|part| part.parts.is_empty())
                    || part.starts_with("grid-")
                    || *part == "text-decoration-line";
                assert!(known, "{} sets {part}", shorthand.name);
            }
        }
    }

    #[test]
    fn values_have_types() {
        assert_eq!(
            json("padding", "sm 12px"),
            r#"{"padding-top":{"space":"sm"},"padding-right":{"px":12},"padding-bottom":{"space":"sm"},"padding-left":{"px":12}}"#
        );
        assert_eq!(
            json("gap", "md"),
            r#"{"row-gap":{"space":"md"},"column-gap":{"space":"md"}}"#
        );
        assert_eq!(
            json("border-top", "1px solid primary / 10%"),
            r#"{"border-top-width":{"px":1},"border-top-style":"solid","border-top-color":{"theme":"primary","alpha":0.1}}"#
        );
        assert_eq!(
            json("flex", "1"),
            r#"{"flex-grow":1,"flex-shrink":1,"flex-basis":{"%":0}}"#
        );
        assert_eq!(
            json("grid-template-columns", "repeat(auto-fill, minmax(12rem, 1fr))"),
            r#"{"grid-template-columns":[{"repeat":"auto-fill","tracks":[{"minmax":[{"rem":12},{"fr":1}]}]}]}"#
        );
        assert_eq!(
            json("grid-template-columns", "2rem repeat(2, 1fr) auto"),
            r#"{"grid-template-columns":[{"rem":2},{"repeat":2,"tracks":[{"fr":1}]},"auto"]}"#
        );
        assert_eq!(
            json("grid-column", "1 / -1"),
            r#"{"grid-column-start":{"at":1},"grid-column-end":{"at":-1}}"#
        );
        assert_eq!(json("aspect-ratio", "3 / 2"), r#"{"aspect-ratio":1.5}"#);
        assert_eq!(
            json("transition", "background 0.15s"),
            r#"{"transition":[{"property":"background-color","duration":150,"delay":0,"easing":"ease"}]}"#
        );
        assert_eq!(
            json("border-radius", "full"),
            json("border-radius", "full full full full")
        );
    }

    #[test]
    fn refuses_what_is_not_of_its_type() {
        for (name, value) in [
            ("padding", "-1px"),
            ("padding", "1px 2px 3px 4px 5px"),
            ("padding", "1px;color:red"),
            ("padding", "calc(1px + 2px)"),
            ("padding", "12"),
            ("width", "1e9px"),
            ("width", "infpx"),
            ("width", "var(--x)"),
            ("background", "url(https://x.y/z.png)"),
            ("background", "red}body{display:none"),
            ("color", "expression(alert(1))"),
            ("font-family", "Comic Sans MS"),
            ("position", "fixed"),
            ("position", "sticky"),
            ("grid-template-columns", "repeat(9999, 1fr)"),
            ("grid-template-columns", "repeat(auto-fill, 1fr)"),
            ("grid-template-columns", "minmax(1fr, 2rem)"),
            ("transition", "width 1s"),
            ("transition", "opacity 60s"),
            ("transform", "matrix(1,2,3,4,5,6)"),
            ("aspect-ratio", "1 / 0"),
            ("opacity", "2"),
            ("border", "solid solid"),
            ("box-shadow", "1px"),
        ] {
            assert_eq!(json(name, value), "invalid", "{name}: {value}");
        }
    }
}
