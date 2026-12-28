//! Every `bbx-*` class the HTML can have is a slot listed in `SLOTS`,
//! so hosts can map all of them with `classes`.

use std::collections::BTreeSet;
use std::fmt::Write;

use bbxlang::catalog::{COMPONENTS, Component, Ty, Void};
use bbxlang_html::{SLOTS, slots};
use serde_json::Value;

fn sample(ty: Ty) -> Vec<String> {
    let one = |v: &str| vec![v.to_owned()];
    match ty {
        Ty::Text | Ty::Ident | Ty::Style => one("a"),
        Ty::Url => one("https://example.com/a.png"),
        Ty::Color => one("red"),
        Ty::Length => one("10px"),
        Ty::Space => one("md"),
        Ty::Size => one("lg"),
        Ty::Int => one("2"),
        Ty::Number => one("1.5"),
        Ty::Bool => one("true"),
        Ty::Enum(values) => values.iter().map(|v| (*v).to_owned()).collect(),
        Ty::Action => one("go"),
        Ty::Any => one("1"),
        Ty::Options => one("a, b"),
    }
}

fn classes(html: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for part in html.split("class=\"").skip(1) {
        let value = &part[..part.find('"').unwrap()];
        for class in value.split_ascii_whitespace() {
            if let Some(slot) = class.strip_prefix("bbx-")
                && !slot.starts_with("hl-")
            {
                out.insert(slot.to_owned());
            }
        }
    }
    out
}

/// Values that need more than a sample of their type to show every slot.
fn special(component: &str, attr: &str) -> Option<String> {
    let value = match (component, attr) {
        ("youtube", "id") => "dQw4w9WgXcQ",
        ("flag", "code") | ("user", "flag") => "MX",
        ("time", "at") | ("countdown", "to") | (_, "time") => "2026-12-21T18:00:00Z",
        (_, "icon") | ("icon", "name") => "trophy",
        ("matchup", "a-flag" | "b-flag") => "MX",
        ("bracket", "matches") => "{{matches}}",
        ("standings", "zones") => "1: A, 2: B, 3: C, 4: D",
        ("stats" | "items" | "gallery", "cols") => "3",
        ("pagination", "pages") => "20",
        ("pagination", "href") => "?page={page}",
        ("standings" | "datagrid", "rows") => "{{rows}}",
        ("standings" | "datagrid", "columns") => "w: W, name: Name",
        ("standings", "highlight") => "2",
        ("chart", "data") => "{{points}}",
        _ => return None,
    };
    Some(value.to_owned())
}

const BADGES_OF_CARD: [&str; 6] = [
    "[card title=a badge=b icon=trophy]x[/card]",
    "[card badge=b badge-type=primary]x[/card]",
    "[card badge=b badge-type=info]x[/card]",
    "[card badge=b badge-type=success]x[/card]",
    "[card badge=b badge-type=warning]x[/card]",
    "[card badge=b badge-type=error]x[/card]",
];

const BADGES_OF_SECTION: [&str; 5] = [
    "[section-header=a badge=b badge-type=primary]",
    "[section-header=a badge=b badge-type=info]",
    "[section-header=a badge=b badge-type=success]",
    "[section-header=a badge=b badge-type=warning]",
    "[section-header=a badge=b badge-type=error]",
];

/// Sources for slots that need two attributes at once.
fn combinations(component: &str) -> &'static [&'static str] {
    match component {
        "media-card" => &["[media-card title=a href=/a]x[/media-card]"],
        "card" => &BADGES_OF_CARD,
        "stat" => &["[stat=a value=1 href=/a]"],
        "item" => &["[items][item=a href=/a][item=a image=/a.png shape=circle][/items]"],
        "event" => &["[timeline][event=a icon=trophy][/timeline]"],
        "message" => &["[message=a href=/a avatar=/a.png]x[/message]"],
        "feature" => &["[feature=a href=/a]x[/feature]"],
        "price-card" => &["[price-card=a price=1 per=b]x[/price-card]"],
        "testimonial" => &["[testimonial=a sub=b avatar=/a.png]x[/testimonial]"],
        "file" => &["[file=a href=/a size=3]"],
        "track" => &["[track=a href=/a]"],
        "logo" => &["[logos][logo=/a.png href=/a][logo name=a][/logos]"],
        "matchup" => &["[matchup a=a a-label=c a-color=red a-href=/a href=/b]"],
        "pagination" => &["[pagination page=1 pages=2 from=1 to=2 total=3]"],
        "field" => &["[field name=a type=checkboxes options=\"a, b\"]"],
        "section-header" => &BADGES_OF_SECTION,
        "standings" => &["[standings rows={{none}} empty=a]"],
        "datagrid" => &["[datagrid rows={{none}} empty=a]"],
        "avatar-group" => &[
            "[avatar-group more=2 size=xs]x[/avatar-group]",
            "[avatar-group more=2 size=sm]x[/avatar-group]",
            "[avatar-group more=2 size=lg]x[/avatar-group]",
            "[avatar-group more=2 size=xl]x[/avatar-group]",
        ],
        _ => &[],
    }
}

/// Data for the attributes that read lists.
fn data() -> Value {
    serde_json::json!({
        "rows": [
            { "id": 1, "rank": 1, "name": "A", "image": "https://example.com/a.png", "href": "/a", "w": 3 },
            { "id": 2, "name": "B", "w": 1 },
            { "name": "C", "flag": "mx", "sub": "a", "badge": "b", "badge-type": "error" },
            { "name": "D", "badge": "b", "badge-type": "warning" },
            { "name": "E", "badge": "b", "badge-type": "primary" },
            { "name": "F", "badge": "b" },
        ],
        "matches": [
            { "round": 1, "number": 1, "winnerTo": 3, "a": "A", "b": "B" },
            { "round": 1, "number": 2, "winnerTo": 3 },
            { "round": 2, "number": 3 },
        ],
        "points": [{ "label": "a", "value": 2 }, { "label": "b", "value": 1 }],
    })
}

/// One source per attribute value, each in the component's parent if it needs one.
fn sources(component: &Component) -> Vec<String> {
    let name = component.name;
    let value_of =
        |spec: &bbxlang::catalog::AttrSpec| special(name, spec.name).unwrap_or_else(|| sample(spec.ty).remove(0));
    let tag = |set: Option<(&str, &str)>| {
        let mut attrs = String::new();
        for spec in component.attrs {
            let value = match set {
                Some((attr, value)) if attr == spec.name => value.to_owned(),
                _ if spec.required || spec.ty == Ty::Options => value_of(spec),
                _ => continue,
            };
            if value.starts_with("{{") {
                let _ = write!(attrs, " {}={value}", spec.name);
            } else {
                let _ = write!(attrs, " {}=\"{value}\"", spec.name);
            }
        }
        let source = match component.void {
            Void::Always => format!("[{name}{attrs}]"),
            _ => format!("[{name}{attrs}]x[/{name}]"),
        };
        match component.parents.first() {
            Some(parent) => format!("[{parent}]{source}[/{parent}]"),
            None => source,
        }
    };
    let mut list = vec![tag(None)];
    for spec in component.attrs {
        let values = match special(name, spec.name) {
            Some(value) => vec![value],
            None => sample(spec.ty),
        };
        for value in values {
            list.push(tag(Some((spec.name, &value))));
        }
    }
    list
}

fn harvested(component: &Component) -> BTreeSet<String> {
    let parent: BTreeSet<String> = component
        .parents
        .first()
        .map(|parent| classes(&bbxlang_html::render(&format!("[{parent}]x[/{parent}]"), &Value::Null)))
        .unwrap_or_default();
    let mut out = BTreeSet::new();
    let extra = combinations(component.name).iter().map(|source| (*source).to_owned());
    // Twitch is a player only in a site that is known.
    let site = bbxlang_html::Options {
        origin: Some("https://example.com".to_owned()),
        ..Default::default()
    };
    for source in sources(component).into_iter().chain(extra) {
        out.extend(classes(&bbxlang_html::render(&source, &data())));
        out.extend(classes(&bbxlang_html::render_with(&source, &data(), &site)));
    }
    // The bracket writes its rounds, and they their matches.
    match component.name {
        "bracket" => out.retain(|slot| !slot.starts_with("matchup") && !slots("round").contains(&slot.as_str())),
        "round" => out.retain(|slot| !slots("bracket").contains(&slot.as_str())),
        _ => {}
    }
    out.retain(|slot| !parent.contains(slot) || component.parents.is_empty());
    out
}

#[test]
fn every_slot_is_listed() {
    for component in COMPONENTS {
        if std::env::var_os("BBX_PRINT").is_some() {
            println!("SLOT {} {:?}", component.name, harvested(component));
            continue;
        }
        let listed: BTreeSet<String> = slots(component.name).iter().map(|slot| (*slot).to_owned()).collect();
        assert_eq!(listed, harvested(component), "slots of [{}]", component.name);
    }
}

#[test]
fn every_component_has_an_entry() {
    let listed: Vec<&str> = SLOTS.iter().map(|(name, _)| *name).collect();
    let catalog: Vec<&str> = COMPONENTS.iter().map(|component| component.name).collect();
    assert_eq!(listed, catalog);
}
