//! User components: definitions, checks and the view tree. Their HTML is
//! tested in `bbxlang-html`.

use std::collections::BTreeMap;
#[cfg(feature = "check")]
use std::fmt::Write;

use bbxlang::Options;
use serde_json::{Value, json};

const CARD: &str = r#"[component name=match-card doc="One match"]
  [prop name=match type=any required]
  [prop name=compact type=bool default=false]
  [card title={{match.title}}]
    {{match.home}} vs {{match.away}}
    [if {{!compact}}][slot][/if]
  [/card]
[/component]"#;

fn options(libraries: &[(&str, &str)]) -> Options {
    Options {
        components: libraries
            .iter()
            .map(|(file, source)| ((*file).to_owned(), (*source).to_owned()))
            .collect::<BTreeMap<_, _>>(),
        ..Default::default()
    }
}

#[cfg(feature = "check")]
fn codes(diagnostics: &[bbxlang::Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

#[test]
#[cfg(feature = "check")]
fn definition_errors() {
    let check = |source: &str| codes(&bbxlang::check(source, &Options::default())).join(" ");
    assert_eq!(check("[component name=card][/component]"), "BBX301");
    assert_eq!(
        check("[component name=x-a][/component][component name=x-a][/component]"),
        "BBX302"
    );
    assert_eq!(check("[b][component name=x-a][/component][/b]"), "BBX301");
    assert_eq!(
        check("[component name=x-a][prop name=s type=enum][/component]"),
        "BBX301"
    );
    assert_eq!(
        check("[component name=x-a][prop name=n type=int default=two][/component]"),
        "BBX301"
    );
}

#[test]
#[cfg(feature = "check")]
fn uses_are_checked() {
    let check = |source: &str| codes(&bbxlang::check(source, &Options::default())).join(" ");
    let def =
        "[component name=x-a][prop name=n type=int required][prop name=k type=enum values=\"a, b\"]{{n}}[/component]";
    assert_eq!(check(&format!("{def}[x-a n=2 k=a]")), "");
    assert_eq!(check(&format!("{def}[x-a]")), "BBX205");
    assert_eq!(check(&format!("{def}[x-a n=two]")), "BBX203");
    assert_eq!(check(&format!("{def}[x-a n=2 k=c]")), "BBX203");
    assert_eq!(check(&format!("{def}[x-a n=2 m=1]")), "BBX202");
    assert_eq!(check(&format!("{def}[x-b]")), "BBX201");
    let diagnostics = bbxlang::check(&format!("{def}[x-aa n=1]"), &Options::default());
    assert_eq!(diagnostics[0].hint.as_deref(), Some("did you mean `x-a`?"));
}

#[test]
#[cfg(feature = "check")]
fn content_values_must_be_props() {
    let diagnostics = bbxlang::check(
        "[component name=x-a][prop name=title]{{title}} {{titel}} [each {{title}} as=i]{{i}}[/each][/component]",
        &Options::default(),
    );
    assert_eq!(codes(&diagnostics), ["BBX304"]);
    assert_eq!(diagnostics[0].hint.as_deref(), Some("did you mean `title`?"));
}

#[test]
#[cfg(feature = "check")]
fn slot_outside_a_component_is_a_warning() {
    let diagnostics = bbxlang::check("[slot]x[/slot]", &Options::default());
    assert_eq!(codes(&diagnostics), ["BBX206"]);
    assert_eq!(bbxlang::render_text("[slot]x[/slot]", &Value::Null), "x");
}

#[test]
fn tree_has_the_expanded_content() {
    let tree = bbxlang::render_tree(
        "[component name=x-a][prop name=t][b]{{t}}[/b][/component][x-a t=Hi]",
        &Value::Null,
    );
    let json = serde_json::to_value(&tree).unwrap();
    assert_eq!(json["children"][0]["name"], "b");
    assert_eq!(json["children"][0]["children"][0]["value"], "Hi");
}

#[test]
fn render_text_and_tree_take_libraries() {
    let options = options(&[("cards.bbx", CARD)]);
    let data = json!({ "m": { "title": "Final", "home": "A", "away": "B" } });
    let source = "[match-card match={{m}}]Soon[/match-card]";
    let text = bbxlang::render_text_with(source, &data, &options);
    assert!(text.contains("A vs B") && text.contains("Soon"), "{text}");
    let tree = serde_json::to_value(bbxlang::render_tree_with(source, &data, &options)).unwrap();
    assert_eq!(tree["children"][0]["name"], "card", "{tree}");
}

#[test]
#[cfg(feature = "check")]
fn limits_are_reported() {
    let mut library = String::new();
    for i in 0..40 {
        let inner = if i < 39 {
            format!("[c-{}][slot][/c-{}]", i + 1, i + 1)
        } else {
            "[slot]".to_owned()
        };
        let _ = write!(library, "[component name=c-{i}][b]{inner}[/b][/component]");
    }
    let diagnostics = bbxlang::check("[c-0]END[/c-0]", &options(&[("deep.bbx", &library)]));
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == "BBX305" && d.file.as_deref() == Some("deep.bbx")),
        "{diagnostics:?}"
    );
}

#[test]
#[cfg(feature = "check")]
fn a_duplicate_definition_is_checked_with_its_own_props() {
    let library = "[component name=x-link][prop name=href type=url][url={{href}}]x[/url][/component]";
    let diagnostics = bbxlang::check("[component name=x-link][/component]", &options(&[("l.bbx", library)]));
    let codes: Vec<&str> = diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["BBX302"], "{diagnostics:?}");
}

#[test]
#[cfg(feature = "check")]
fn errors_in_a_library_say_where_they_are() {
    let broken = options(&[("broken.bbx", "[component name=x-b]{{nope}}[/component]")]);
    let diagnostics = bbxlang::check("[x-b]", &broken);
    assert_eq!(codes(&diagnostics), ["BBX304"]);
    assert_eq!(diagnostics[0].file.as_deref(), Some("broken.bbx"));
    assert_eq!(diagnostics[0].range.start.line, 1);
}

#[test]
#[cfg(feature = "fmt")]
fn format_keeps_optional_closing_tags() {
    let formatted = bbxlang::format("[x-a]\n[x-a]y[/x-a]").unwrap();
    assert_eq!(formatted.trim(), "[x-a]\n[x-a]y[/x-a]");
}
