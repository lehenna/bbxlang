//! The styles lay out the same in Chrome and in Taffy, the engine that a native
//! renderer would use: `conformance/boxes.bbx`. A property that moves boxes
//! only enters the language with a case here.
//!
//! Known difference, in the docs: Taffy 0.17 does not take the height of a flex
//! item that grows from its `aspect-ratio`. In a box inside of it, it does.
//!
//! `node scripts/gen-boxes.mjs` writes where Chrome puts them.

use std::collections::HashMap;
use std::fs;

use serde_json::{Map, Value};
use taffy::prelude::*;
use taffy::{Overflow, Point};

/// What Chrome and Taffy may differ, in pixels.
const MARGIN: f64 = 1.0;
const REM: f32 = 16.0;

#[test]
fn chrome_and_taffy_agree() {
    // Not in the published crate.
    let Ok(cases) = fs::read_to_string("../../conformance/boxes.bbx") else {
        return;
    };
    let cases = cases.replace('\r', "");
    let boxes = fs::read_to_string("../../conformance/boxes.json").unwrap();
    let boxes: HashMap<String, Vec<[f64; 4]>> = serde_json::from_str(&boxes).unwrap();
    let mut wrong = Vec::new();
    let mut count = 0;
    for case in cases.split("[!-- ").skip(1) {
        let (title, source) = case.split_once(" --]\n").unwrap();
        let (name, width) = title.split_once(' ').unwrap();
        let expected = boxes
            .get(name)
            .unwrap_or_else(|| panic!("{name}: run scripts/gen-boxes.mjs"));
        let found = layout(source, width.parse().unwrap());
        assert_eq!(found.len(), expected.len(), "{name}");
        for (i, (found, expected)) in found.iter().zip(expected).enumerate() {
            // One that is not shown is nowhere.
            let nowhere = found[2..] == [0.0, 0.0] && expected[2..] == [0.0, 0.0];
            if !nowhere && found.iter().zip(expected).any(|(a, b)| (a - b).abs() > MARGIN) {
                wrong.push(format!("{name}, box {i}: Chrome {expected:?}, Taffy {found:?}"));
            }
        }
        count += 1;
    }
    assert_eq!(count, boxes.len(), "run scripts/gen-boxes.mjs");
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The boxes of a document, in order: x, y, width and height.
fn layout(source: &str, width: f32) -> Vec<[f64; 4]> {
    let (styles, body) = source.split_once("[/style]").unwrap();
    let library = format!("{styles}[/style]\n[component name=x-case]\n{body}\n[/component]");
    let mut options = bbxlang::Options::default();
    options.components.insert("case.bbx".to_owned(), library.clone());
    #[cfg(feature = "check")]
    assert_eq!(bbxlang::check("[x-case]", &options), [], "{library}");
    let tree = bbxlang::render_tree_with("[x-case]", &Value::Null, &options);
    let tree = serde_json::to_value(&tree).unwrap();

    let mut taffy: TaffyTree<()> = TaffyTree::new();
    taffy.disable_rounding();
    let mut nodes = Vec::new();
    let children = add(&tree["children"], &tree["styles"], width, &mut taffy, &mut nodes);
    let root = Style {
        display: Display::FlowRoot,
        size: Size {
            width: length(width),
            height: auto(),
        },
        ..Style::default()
    };
    let root = taffy.new_with_children(root, &children).unwrap();
    let space = Size {
        width: AvailableSpace::Definite(width),
        height: AvailableSpace::MaxContent,
    };
    taffy.compute_layout(root, space).unwrap();
    nodes
        .iter()
        .map(|&node| {
            let layout = taffy.layout(node).unwrap();
            let (mut x, mut y) = (0.0, 0.0);
            let mut at = Some(node);
            while let Some(node) = at {
                let layout = taffy.layout(node).unwrap();
                x += layout.location.x;
                y += layout.location.y;
                at = taffy.parent(node);
                // One out of the flow is placed from the box it is relative to.
                if taffy.style(node).unwrap().position == Position::Absolute {
                    while let Some(parent) = at.filter(|&at| taffy.style(at).unwrap().position == Position::Static) {
                        at = taffy.parent(parent);
                    }
                }
            }
            [x, y, layout.size.width, layout.size.height].map(f64::from)
        })
        .collect()
}

fn add(
    children: &Value,
    styles: &Value,
    window: f32,
    taffy: &mut TaffyTree<()>,
    nodes: &mut Vec<NodeId>,
) -> Vec<NodeId> {
    let mut added = Vec::new();
    for child in children.as_array().into_iter().flatten() {
        if child["type"] != "element" {
            continue;
        }
        let mut set = Map::new();
        for key in child["props"]["style"].as_str().unwrap_or("").split_whitespace() {
            for rule in styles[key].as_array().unwrap() {
                let fits = rule["minWidth"].as_f64().is_none_or(|min| f64::from(window) >= min)
                    && rule["maxWidth"].as_f64().is_none_or(|max| f64::from(window) <= max);
                if fits && rule.get("state").is_none() {
                    set.extend(rule["set"].as_object().unwrap().clone());
                }
            }
        }
        // Parents go before their children, like in the page.
        let node = taffy.new_leaf(style(&set, window)).unwrap();
        nodes.push(node);
        let inside = add(&child["children"], styles, window, taffy, nodes);
        taffy.set_children(node, &inside).unwrap();
        added.push(node);
    }
    added
}

enum Len {
    Px(f32),
    Percent(f32),
}

fn len(value: &Value, window: f32) -> Option<Len> {
    let (unit, n) = value.as_object()?.iter().next()?;
    let number = n.as_f64().unwrap_or_default() as f32;
    Some(match unit.as_str() {
        "px" => Len::Px(number),
        "rem" | "em" => Len::Px(number * REM),
        "vw" => Len::Px(number / 100.0 * window),
        "vh" => Len::Px(number / 100.0 * 800.0),
        "%" => Len::Percent(number / 100.0),
        "space" => Len::Px(match n.as_str().unwrap() {
            "xs" => 4.0,
            "sm" => 8.0,
            "md" => 16.0,
            "lg" => 24.0,
            "xl" => 40.0,
            _ => 0.0,
        }),
        _ => return None,
    })
}

/// A length, or what it is without one: `auto`, `none`.
fn size<T: FromLength + FromPercent>(value: Option<&Value>, window: f32, other: T) -> T {
    match value.and_then(|value| len(value, window)) {
        Some(Len::Px(n)) => length(n),
        Some(Len::Percent(n)) => percent(n),
        None => other,
    }
}

fn sides<T: FromLength + FromPercent + Copy>(
    set: &Map<String, Value>,
    [top, right, bottom, left]: [&str; 4],
    window: f32,
    other: T,
) -> Rect<T> {
    Rect {
        top: size(set.get(top), window, other),
        right: size(set.get(right), window, other),
        bottom: size(set.get(bottom), window, other),
        left: size(set.get(left), window, other),
    }
}

fn margins(set: &Map<String, Value>, window: f32) -> Rect<LengthPercentageAuto> {
    let side = |name: &str| match set.get(name) {
        Some(Value::String(_)) => auto(),
        value => size(value, window, zero()),
    };
    Rect {
        top: side("margin-top"),
        right: side("margin-right"),
        bottom: side("margin-bottom"),
        left: side("margin-left"),
    }
}

fn style(set: &Map<String, Value>, window: f32) -> Style {
    let word = |name: &str| set.get(name).and_then(Value::as_str).unwrap_or("");
    let number = |name: &str, other: f32| set.get(name).and_then(Value::as_f64).map_or(other, |n| n as f32);
    let get = |name: &str| set.get(name);
    let mut border = sides(
        set,
        [
            "border-top-width",
            "border-right-width",
            "border-bottom-width",
            "border-left-width",
        ],
        window,
        zero(),
    );
    for (side, width) in [
        ("border-top-style", &mut border.top),
        ("border-right-style", &mut border.right),
        ("border-bottom-style", &mut border.bottom),
        ("border-left-style", &mut border.left),
    ] {
        if matches!(word(side), "" | "none") {
            *width = zero();
        }
    }
    let mut style = Style {
        display: match word("display") {
            "flex" | "inline-flex" => Display::Flex,
            "grid" => Display::Grid,
            "none" => Display::None,
            _ => Display::Block,
        },
        position: match word("position") {
            "relative" => Position::Relative,
            "absolute" => Position::Absolute,
            _ => Position::Static,
        },
        overflow: Point {
            x: overflow(word("overflow-x")),
            y: overflow(word("overflow-y")),
        },
        inset: sides(set, ["top", "right", "bottom", "left"], window, auto()),
        size: Size {
            width: size(get("width"), window, auto()),
            height: size(get("height"), window, auto()),
        },
        min_size: Size {
            width: size(get("min-width"), window, auto()),
            height: size(get("min-height"), window, auto()),
        },
        max_size: Size {
            width: size(get("max-width"), window, auto()),
            height: size(get("max-height"), window, auto()),
        },
        aspect_ratio: get("aspect-ratio").and_then(Value::as_f64).map(|n| n as f32),
        margin: margins(set, window),
        padding: sides(
            set,
            ["padding-top", "padding-right", "padding-bottom", "padding-left"],
            window,
            zero(),
        ),
        border,
        gap: Size {
            width: size(get("column-gap"), window, zero()),
            height: size(get("row-gap"), window, zero()),
        },
        flex_direction: match word("flex-direction") {
            "row-reverse" => FlexDirection::RowReverse,
            "column" => FlexDirection::Column,
            "column-reverse" => FlexDirection::ColumnReverse,
            _ => FlexDirection::Row,
        },
        flex_wrap: match word("flex-wrap") {
            "wrap" => FlexWrap::Wrap,
            _ => FlexWrap::NoWrap,
        },
        flex_grow: number("flex-grow", 0.0),
        flex_shrink: number("flex-shrink", 1.0),
        flex_basis: size(get("flex-basis"), window, auto()),
        align_self: align(word("align-self")),
        justify_self: align(word("justify-self")),
        grid_template_columns: tracks(get("grid-template-columns"), window),
        grid_template_rows: tracks(get("grid-template-rows"), window),
        grid_auto_flow: match word("grid-auto-flow") {
            "column" => GridAutoFlow::Column,
            _ => GridAutoFlow::Row,
        },
        grid_column: Line {
            start: placement(get("grid-column-start")),
            end: placement(get("grid-column-end")),
        },
        grid_row: Line {
            start: placement(get("grid-row-start")),
            end: placement(get("grid-row-end")),
        },
        ..Style::default()
    };
    if let Some(items) = align(word("align-items")) {
        style.align_items = items;
    }
    if let Some(items) = align(word("justify-items")) {
        style.justify_items = items;
    }
    if let Some(content) = distribute(word("align-content")) {
        style.align_content = content;
    }
    if let Some(content) = distribute(word("justify-content")) {
        style.justify_content = content;
    }
    style
}

fn overflow(word: &str) -> Overflow {
    match word {
        "hidden" => Overflow::Hidden,
        "auto" | "scroll" => Overflow::Scroll,
        _ => Overflow::Visible,
    }
}

fn align(word: &str) -> Option<AlignItems> {
    Some(match word {
        "start" => AlignItems::START,
        "end" => AlignItems::END,
        "flex-start" => AlignItems::FLEX_START,
        "flex-end" => AlignItems::FLEX_END,
        "center" => AlignItems::CENTER,
        "baseline" => AlignItems::BASELINE,
        "stretch" => AlignItems::STRETCH,
        _ => return None,
    })
}

fn distribute(word: &str) -> Option<AlignContent> {
    Some(match word {
        "start" => AlignContent::START,
        "end" => AlignContent::END,
        "flex-start" => AlignContent::FLEX_START,
        "flex-end" => AlignContent::FLEX_END,
        "center" => AlignContent::CENTER,
        "stretch" => AlignContent::STRETCH,
        "space-between" => AlignContent::SPACE_BETWEEN,
        "space-around" => AlignContent::SPACE_AROUND,
        "space-evenly" => AlignContent::SPACE_EVENLY,
        _ => return None,
    })
}

fn placement(value: Option<&Value>) -> GridPlacement {
    let of = |name: &str| value.and_then(|value| value[name].as_i64());
    match (of("at"), of("span")) {
        (Some(at), _) => line(at as i16),
        (_, Some(n)) => span(n as u16),
        _ => auto(),
    }
}

fn tracks(value: Option<&Value>, window: f32) -> Vec<GridTemplateComponent<String>> {
    let list = |value: &Value| -> Vec<TrackSizingFunction> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|value| track(value, window))
            .collect()
    };
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|value| match value.get("repeat") {
            Some(Value::String(kind)) => repeat(kind.as_str(), list(&value["tracks"])),
            Some(times) => repeat(times.as_u64().unwrap() as u16, list(&value["tracks"])),
            None => GridTemplateComponent::Single(track(value, window)),
        })
        .collect()
}

fn track(value: &Value, window: f32) -> TrackSizingFunction {
    if let Some(both) = value["minmax"].as_array() {
        return minmax(track(&both[0], window).min, track(&both[1], window).max);
    }
    if let Some(n) = value["fr"].as_f64() {
        return fr(n);
    }
    match value.as_str() {
        Some("min-content") => min_content(),
        Some("max-content") => max_content(),
        _ => size(Some(value), window, auto()),
    }
}
