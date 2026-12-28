//! Styles as CSS: a class for each style, and only for those a document can
//! use.
//!
//! In `style="a b"` the last one wins whatever the order of the sheets in the
//! page: the class of a style depends on its place (`a-x1`, `b-y2-1`), and a
//! higher place is more specific. States are over all of them, and the theme
//! (`:where(…)`) is under.

use std::fmt::Write;

use bbxlang::styles::{
    Base, Length, Line, MAX_STYLES, Paint, Repeat, Rule, Set, State, Style, Track, Transform, Unit, Value,
};

/// The class of a style in a place of `style=`.
pub fn class(key: &str, place: usize, out: &mut String) {
    out.push_str(key);
    if place > 0 {
        // Writing to a String cannot fail.
        let _ = write!(out, "-{place}");
    }
}

/// The CSS of some styles, each for a place. Those of a style go together.
pub fn sheet(styles: &[(&Style, u8)]) -> String {
    let mut out = String::new();
    for styles in styles.chunk_by(|a, b| a.0.key == b.0.key) {
        let style = styles[0].0;
        let places: Vec<(usize, String)> = styles
            .iter()
            .map(|(style, place)| {
                let place = usize::from(*place);
                let mut selector = String::from(".");
                class(&style.key, place, &mut selector);
                (place, selector)
            })
            .collect();
        let always = |rule: &Rule| {
            *rule
                == Rule {
                    set: rule.set.clone(),
                    ..Rule::default()
                }
        };
        if !style.rules.first().is_some_and(always) {
            write_rule(&Rule::default(), &places, "box-sizing:border-box", &mut out);
        }
        for (i, rule) in style.rules.iter().enumerate() {
            let mut set = String::new();
            if i == 0 && always(rule) {
                set.push_str("box-sizing:border-box;");
            }
            declarations(&rule.set, &mut set);
            if !set.is_empty() {
                write_rule(rule, &places, set.trim_end_matches(';'), &mut out);
            }
        }
        // The space between them is the gap: not also the margins that browsers
        // give to headings, paragraphs and lists.
        let sets = |name: &str| style.rules.iter().any(|rule| rule.set.get(name).is_some());
        let places_things = |rule: &Rule| {
            matches!(
                rule.set.get("display"),
                Some(Value::Keyword("flex" | "inline-flex" | "grid"))
            )
        };
        if sets("row-gap") && style.rules.iter().any(places_things) {
            let list: Vec<&str> = places.iter().map(|(_, selector)| selector.as_str()).collect();
            // Writing to a String cannot fail.
            let _ = write!(out, ":where({})>:where(*){{margin-block:0}}", list.join(","));
        }
    }
    out
}

fn write_rule(rule: &Rule, places: &[(usize, String)], set: &str, out: &mut String) {
    let mut around = Vec::new();
    // Touch screens would leave it on after a tap.
    if rule.state == Some(State::Hover) {
        around.push("(hover:hover)".to_owned());
    }
    if let Some(width) = rule.min_width {
        around.push(format!("(min-width:{width}px)"));
    }
    if let Some(width) = rule.max_width {
        around.push(format!("(max-width:{width}px)"));
    }
    if !around.is_empty() {
        // Writing to a String cannot fail.
        let _ = write!(out, "@media {}{{", around.join(" and "));
    }
    // A `[field]` is the label around its input.
    let state = match rule.state {
        None => "",
        Some(State::Hover) => ":hover",
        Some(State::Focus) => ":focus-within",
        Some(State::Active) => ":active",
        Some(State::Disabled) => ":is(:disabled,label:has(:disabled))",
        Some(State::Checked) => ":is(:checked,label:has(:checked))",
    };
    for (i, (place, selector)) in places.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        // A state counts as one more class.
        let times = place + if rule.state.is_some() { MAX_STYLES } else { 1 };
        for _ in 0..times {
            out.push_str(selector);
        }
        out.push_str(state);
    }
    out.push('{');
    out.push_str(set);
    out.push('}');
    if !around.is_empty() {
        out.push('}');
    }
}

/// The styles of the default theme as the CSS of `bbxlang.css`: with no
/// specificity, so that anything else wins.
pub fn theme() -> String {
    let class = |name: &str| format!(".bbx-{name}");
    let mut out = String::new();
    for style in bbxlang::theme::styles() {
        // `step--done__marker`: the `step__marker` in a `step--done`.
        let selector = match style.name.split_once("--") {
            Some((component, option)) if option.contains("__") => {
                let (option, part) = option.split_once("__").unwrap_or_default();
                format!(
                    "{} {}",
                    class(&format!("{component}--{option}")),
                    class(&format!("{component}__{part}"))
                )
            }
            _ => class(&style.name),
        };
        for rule in &style.rules {
            let mut around = Vec::new();
            if let Some(width) = rule.min_width {
                around.push(format!("(min-width: {width}px)"));
            }
            if let Some(width) = rule.max_width {
                around.push(format!("(max-width: {width}px)"));
            }
            let state = match rule.state {
                None => "",
                Some(State::Hover) => ":is(a, button):hover",
                Some(State::Focus) => ":focus-within",
                Some(State::Active) => ":active",
                Some(State::Disabled) => ":is(:disabled, [aria-disabled=\"true\"], [aria-busy=\"true\"])",
                Some(State::Checked) => ":is(:checked, [aria-selected=\"true\"])",
            };
            let mut set = String::new();
            // Of the box, not of its content.
            if ["width", "height", "flex-basis"].iter().any(|size| {
                rule.set.0.iter().any(|(name, value)| {
                    name.ends_with(size) && !name.starts_with("border") && *value != Value::Keyword("auto")
                })
            }) {
                set.push_str("box-sizing:border-box;");
            }
            declarations(&rule.set, &mut set);
            let set = set.trim_end_matches(';').replace(';', "; ").replace(':', ": ");
            // Writing to a String cannot fail.
            let _ = if around.is_empty() {
                writeln!(out, ":where({selector}{state}) {{ {set} }}")
            } else {
                writeln!(
                    out,
                    "@media {} {{ :where({selector}{state}) {{ {set} }} }}",
                    around.join(" and ")
                )
            };
        }
    }
    out
}

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
const CORNERS: [&str; 4] = ["top-left", "top-right", "bottom-right", "bottom-left"];

/// `property:value;` for each property, joined in shorthands where it can.
/// Within a rule each property is there once, so their order does not matter.
pub fn declarations(set: &Set, out: &mut String) {
    let mut done: Vec<String> = Vec::new();
    // Four values as CSS writes them: `1px`, `1px 2px`, ….
    let four = |parts: [String; 4]| -> Option<([String; 4], String)> {
        let mut values = Vec::with_capacity(4);
        for part in &parts {
            values.push(css(set.get(part)?));
        }
        let count = match values.as_slice() {
            [a, b, c, d] if b == d && a == c && a == b => 1,
            [a, b, c, d] if b == d && a == c => 2,
            [_, b, _, d] if b == d => 3,
            _ => 4,
        };
        values.truncate(count);
        Some((parts, values.join(" ")))
    };
    let mut write = |name: &str, value: &str, parts: &[String]| {
        out.push_str(name);
        out.push(':');
        out.push_str(value);
        out.push(';');
        done.extend_from_slice(parts);
    };
    for name in ["padding", "margin"] {
        if let Some((parts, value)) = four(SIDES.map(|side| format!("{name}-{side}"))) {
            write(name, &value, &parts);
        }
    }
    if let Some((parts, value)) = four(SIDES.map(str::to_owned)) {
        write("inset", &value, &parts);
    }
    if let Some((parts, value)) = four(CORNERS.map(|corner| format!("border-{corner}-radius"))) {
        write("border-radius", &value, &parts);
    }
    let border = ["width", "style", "color"].map(|part| four(SIDES.map(|side| format!("border-{side}-{part}"))));
    match border {
        // The same on every side.
        [Some(width), Some(style), Some(color)] if set_is_same(set, &[&width.0, &style.0, &color.0]) => {
            let value = format!("{} {} {}", width.1, style.1, color.1);
            write("border", &value, &[width.0, style.0, color.0].concat());
        }
        parts => {
            for (name, part) in ["border-width", "border-style", "border-color"].iter().zip(parts) {
                if let Some((parts, value)) = part {
                    write(name, &value, &parts);
                }
            }
        }
    }
    if let (Some(row), Some(column)) = (set.get("row-gap"), set.get("column-gap")) {
        let value = if row == column {
            css(row)
        } else {
            format!("{} {}", css(row), css(column))
        };
        write("gap", &value, &["row-gap".to_owned(), "column-gap".to_owned()]);
    }
    // The rest of the shorthands that are complete.
    for (name, parts) in [
        (
            "border-top",
            &["border-top-width", "border-top-style", "border-top-color"][..],
        ),
        (
            "border-right",
            &["border-right-width", "border-right-style", "border-right-color"],
        ),
        (
            "border-bottom",
            &["border-bottom-width", "border-bottom-style", "border-bottom-color"],
        ),
        (
            "border-left",
            &["border-left-width", "border-left-style", "border-left-color"],
        ),
        ("flex", &["flex-grow", "flex-shrink", "flex-basis"]),
        ("overflow", &["overflow-x", "overflow-y"]),
    ] {
        let values: Option<Vec<String>> = parts.iter().map(|part| set.get(part).map(css)).collect();
        if let Some(mut values) = values
            && !done.iter().any(|done| parts.contains(&done.as_str()))
        {
            values.dedup_by(|a, b| name == "overflow" && a == b);
            out.push_str(name);
            out.push(':');
            out.push_str(&values.join(" "));
            out.push(';');
            done.extend(parts.iter().map(|&part| part.to_owned()));
        }
    }
    for (name, value) in &set.0 {
        if !done.iter().any(|part| part == name) {
            out.push_str(name);
            out.push(':');
            out.push_str(&css(value));
            out.push(';');
        }
    }
}

fn set_is_same(set: &Set, groups: &[&[String; 4]]) -> bool {
    groups
        .iter()
        .all(|parts| parts.iter().all(|part| set.get(part) == set.get(&parts[0])))
}

fn css(value: &Value) -> String {
    match value {
        Value::Keyword(word) => (*word).to_owned(),
        Value::Number(n) => n.to_string(),
        Value::Length(n, unit) => length(Length(*n, *unit)),
        Value::Space(token) => format!("var(--bbx-space-{token})"),
        Value::Text(token) => format!("var(--bbx-text-{token})"),
        Value::Font(token) => format!("var(--bbx-font-{token})"),
        Value::Radius(token) => match *token {
            "none" => "0".to_owned(),
            "sm" => "calc(var(--bbx-radius)*.5)".to_owned(),
            "lg" => "calc(var(--bbx-radius)*1.5)".to_owned(),
            "full" => "9999px".to_owned(),
            _ => "var(--bbx-radius)".to_owned(),
        },
        Value::Color(paint) => color(paint),
        Value::Shadows(list) => join(list, ",", |shadow| {
            let mut text = String::from(if shadow.inset { "inset " } else { "" });
            for part in [shadow.x, shadow.y, shadow.blur, shadow.spread] {
                text.push_str(&length(part));
                text.push(' ');
            }
            text + &color(&shadow.color)
        }),
        Value::Tracks(list) => join(list, " ", track),
        Value::Line(line) => match line {
            Line::Auto(_) => "auto".to_owned(),
            Line::At(n) => n.to_string(),
            Line::Span(n) => format!("span {n}"),
        },
        Value::Transforms(list) => join(list, " ", |transform| match transform {
            Transform::Translate(x, y) => format!("translate({},{})", length(*x), length(*y)),
            Transform::Scale(x, y) => format!("scale({x},{y})"),
            Transform::Rotate(degrees) => format!("rotate({degrees}deg)"),
        }),
        Value::Transitions(list) => join(list, ",", |transition| {
            format!(
                "{} {}ms {} {}ms",
                transition.property, transition.duration, transition.easing, transition.delay
            )
        }),
    }
}

/// The values, or `none`.
fn join<T>(list: &[T], separator: &str, css: impl Fn(&T) -> String) -> String {
    if list.is_empty() {
        return "none".to_owned();
    }
    list.iter().map(css).collect::<Vec<_>>().join(separator)
}

fn length(length: Length) -> String {
    let Length(n, unit) = length;
    // In `flex-basis` a percentage is not a length, even when it is 0.
    if n == 0.0 && unit != Unit::Percent {
        "0".to_owned()
    } else {
        format!("{n}{}", unit.name())
    }
}

fn color(paint: &Paint) -> String {
    let base = match paint.base {
        Base::Theme(name) => format!("var(--bbx-{name})"),
        Base::Current(_) => "currentColor".to_owned(),
        _ if paint.alpha == 0.0 => return "transparent".to_owned(),
        Base::Rgb([r, g, b]) if paint.alpha < 1.0 => return format!("rgb({r} {g} {b}/{})", paint.alpha),
        Base::Rgb([r, g, b]) => return format!("#{r:02x}{g:02x}{b:02x}"),
    };
    if paint.alpha < 1.0 {
        let percent = (paint.alpha * 1e4).round() / 1e2;
        format!("color-mix(in srgb,{base} {percent}%,transparent)")
    } else {
        base
    }
}

fn track(track: &Track) -> String {
    match track {
        Track::Length(size) => length(*size),
        Track::Fr(n) => format!("{n}fr"),
        Track::Keyword(word) => (*word).to_owned(),
        Track::Minmax(both) => format!("minmax({},{})", self::track(&both.0), self::track(&both.1)),
        Track::Repeat { repeat, tracks } => {
            let times = match repeat {
                Repeat::AutoFill => "auto-fill".to_owned(),
                Repeat::AutoFit => "auto-fit".to_owned(),
                Repeat::Times(n) => n.to_string(),
            };
            format!("repeat({times},{})", join(tracks, " ", self::track))
        }
    }
}
