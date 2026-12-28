//! User components: `[component]`, `[prop]` and `[slot]`.

use std::collections::BTreeMap;
use std::fmt::Write;

use bbxlang::Diagnostic;
use bbxlang_html::Options;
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
    bbxlang::Options {
        components: libraries
            .iter()
            .map(|(file, source)| ((*file).to_owned(), (*source).to_owned()))
            .collect::<BTreeMap<_, _>>(),
        ..Default::default()
    }
    .into()
}

/// Renders with `compile` (the compiled plan) and checks that the one-shot
/// `render` (the tree) gives the same HTML.
fn html(source: &str, data: &Value) -> String {
    html_with(source, data, &Options::default())
}

fn html_with(source: &str, data: &Value, options: &Options) -> String {
    let template = bbxlang_html::compile_with(source, options).unwrap_or_else(|error| panic!("{source}: {error:?}"));
    let compiled = template.render(data);
    assert_eq!(
        compiled,
        bbxlang_html::render_with(source, data, options),
        "plan and tree differ"
    );
    compiled
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn renders_props_and_slot() {
    let source = format!(
        "{CARD}\n[each {{{{matches}}}} as=m][match-card match={{{{m}}}}]Ref: {{{{m.referee}}}}[/match-card][/each]"
    );
    let data = json!({ "matches": [
        { "title": "Final", "home": "A", "away": "B", "referee": "Ada" },
        { "title": "Semi", "home": "C", "away": "D", "referee": "Lin" },
    ]});
    let out = html(&source, &data);
    assert_eq!(
        out,
        "<article class=\"bbx-card\"><header class=\"bbx-card__header\"><h3 class=\"bbx-card__title\">Final</h3></header>\
         <div class=\"bbx-card__body\">A vs B Ref: Ada</div></article>\
         <article class=\"bbx-card\"><header class=\"bbx-card__header\"><h3 class=\"bbx-card__title\">Semi</h3></header>\
         <div class=\"bbx-card__body\">C vs D Ref: Lin</div></article>"
    );
}

#[test]
fn props_are_typed_with_defaults() {
    let source = format!("{CARD}[match-card match={{{{m}}}} compact]hidden[/match-card]");
    let out = html(&source, &json!({ "m": { "title": "T", "home": "A", "away": "B" } }));
    assert!(!out.contains("hidden"), "{out}");

    let source = r#"[component name=x-size]
[prop name=size type=enum values="sm, md, lg" default=md]
[prop name=count type=int default=1]
{{size}}/{{count}}
[/component][x-size size=lg count="3"] [x-size]"#;
    assert_eq!(html(source, &Value::Null), "lg/3 md/1");
    // Invalid values (errors for `compile`) fall back to the default.
    let source = source.replace("[x-size]", "[x-size size=huge count=nope]");
    assert_eq!(bbxlang_html::render(&source, &Value::Null), "lg/3 md/1");
}

#[test]
fn content_sees_only_props() {
    let source = "[component name=x-name][prop name=name]{{name}}/{{secret}}[/component][x-name name={{user}}]";
    assert_eq!(html(source, &json!({ "user": "Ada", "secret": "s3cr3t" })), "Ada/");
}

#[test]
fn slot_content_uses_the_callers_data() {
    // The slot sees `m`; the component's own content does not.
    let source = "[component name=x-box][prop name=label][b]{{label}}[/b] [slot][/component]\
                  [each {{items}} as=m][x-box label={{m.a}}]{{m.b}}/{{label}}[/x-box];[/each]";
    let data = json!({ "items": [{ "a": "1", "b": "one" }, { "a": "2", "b": "two" }], "label": "outer" });
    assert_eq!(
        html(source, &data),
        "<strong>1</strong> one/outer;<strong>2</strong> two/outer;"
    );
}

#[test]
fn slot_shows_its_own_content_when_empty() {
    let source =
        "[component name=x-note][slot]Nothing here[/slot][/component][x-note][/x-note] [x-note]Hi[/x-note] [x-note /]";
    assert_eq!(html(source, &Value::Null), "Nothing here Hi Nothing here");
}

#[test]
fn components_nest_and_pass_slots_through() {
    let source = "[component name=x-inner][i][slot][/i][/component]\
                  [component name=x-outer][prop name=t][x-inner]{{t}}: [slot][/x-inner][/component]\
                  [x-outer t=Title]{{body}}[/x-outer]";
    assert_eq!(html(source, &json!({ "body": "text" })), "<em>Title: text</em>");
}

#[test]
fn default_value_sets_the_first_prop() {
    let source = "[component name=x-hi][prop name=who]Hi {{who}}[/component][x-hi=Ada]";
    assert_eq!(html(source, &Value::Null), "Hi Ada");
}

#[test]
fn block_components_lay_out_like_blocks() {
    let source = "[component name=x-alert][alert][slot][/alert][/component]\nBefore\n[x-alert]Hey[/x-alert]\nAfter";
    let out = html(source, &Value::Null);
    assert!(!out.contains("<br"), "{out}");
}

#[test]
fn recursion_is_an_error_and_renders_nothing() {
    let source = "[component name=x-a][x-b][/component][component name=x-b]b[x-a][/component]ok[x-a]";
    let error = bbxlang_html::compile(source).unwrap_err();
    assert_eq!(codes(&error.diagnostics), ["BBX303", "BBX303"]);
    assert_eq!(bbxlang_html::render(source, &Value::Null), "ok");
}

#[test]
fn libraries_from_the_host() {
    let options = options(&[
        ("cards.bbx", CARD),
        (
            "badges.bbx",
            "[component name=x-badge][badge][slot][/badge][/component]",
        ),
    ]);
    let out = html_with(
        "[match-card match={{m}}][x-badge]live[/x-badge][/match-card]",
        &json!({ "m": { "title": "T", "home": "A", "away": "B" } }),
        &options,
    );
    assert!(
        out.contains("A vs B <span class=\"bbx-badge bbx-badge--neutral\">live</span>"),
        "{out}"
    );
}

#[test]
fn deep_nesting_is_bounded() {
    // Not recursive, but deep: a chain of 40 components.
    let mut source = String::from("[component name=x-0]end[/component]");
    for i in 1..40 {
        let _ = write!(source, "[component name=x-{i}][x-{}][/component]", i - 1);
    }
    source.push_str("[x-39]");
    let out = bbxlang_html::render(&source, &Value::Null);
    assert_eq!(out, "", "stops at the depth limit");
    let shallow = "[component name=x-0]end[/component][component name=x-1][x-0][/component][x-1]";
    assert_eq!(bbxlang_html::render(shallow, &Value::Null), "end");
}

#[test]
fn optional_closing_tags() {
    // Unknown components show as written, without a closing tag they did not have.
    assert_eq!(
        bbxlang_html::render("[x-nope a=1] text", &Value::Null),
        "[x-nope a=1] text"
    );
    assert_eq!(
        bbxlang_html::render("[x-nope]a[/x-nope]", &Value::Null),
        "[x-nope]a[/x-nope]"
    );
    // A use with no closing tag has no content; the next one may have some.
    let source = "[component name=x-b][b][slot]-[/slot][/b][/component][x-b] [x-b]y[/x-b]";
    assert_eq!(html(source, &Value::Null), "<strong>-</strong> <strong>y</strong>");
}

#[test]
fn a_component_can_contain_itself() {
    let source = "[component name=x-box][quote][slot][/quote][/component][x-box]a [x-box]b[/x-box] c[/x-box]";
    let out = html(source, &Value::Null);
    assert_eq!(out.matches("<blockquote").count(), 2, "{out}");
    assert!(!out.contains("[/x-box]"), "{out}");
    // An opening tag without a pair still has no content.
    let out = html(
        "[component name=x-chip]<{{p}}>[prop name=p][/component][x-chip p=1][x-chip p=2]t[/x-chip]",
        &Value::Null,
    );
    assert_eq!(out, "&lt;1&gt;&lt;2&gt;", "{out}");
}
