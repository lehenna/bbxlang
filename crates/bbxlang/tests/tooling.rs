//! Parser diagnostics, checker, linter and formatter.

use bbxlang::{LintOptions, Options};
use serde_json::json;

fn codes(diagnostics: &[bbxlang::Diagnostic]) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.code).collect()
}

fn check(source: &str) -> Vec<&'static str> {
    codes(&bbxlang::check(source, &Options::default()))
}

#[test]
fn syntax_errors_have_positions_and_hints() {
    let diagnostics = bbxlang::check("line one\n[b]x", &Options::default());
    assert_eq!(codes(&diagnostics), ["BBX104"]);
    let d = &diagnostics[0];
    assert_eq!((d.range.start.line, d.range.start.column), (2, 1));
    assert_eq!(d.hint.as_deref(), Some("add `[/b]`"));
    assert_eq!(d.to_string(), "2:1 error BBX104: `[b]` is never closed (add `[/b]`)");

    assert_eq!(check("[/b]"), ["BBX105"]);
    assert_eq!(check("{{a + b}}"), ["BBX103"]);
    assert_eq!(check("{{a"), ["BBX102"]);
    assert_eq!(check("[!-- x"), ["BBX107"]);
    assert_eq!(check("[else]"), ["BBX108"]);
    assert_eq!(check("[if]x[/if]"), ["BBX109"]);
    assert_eq!(check("[b x=1 x=2]y[/b]"), ["BBX202", "BBX112"]);
    assert_eq!(check("[title=\"x]y[/b]"), ["BBX111", "BBX105"]);
    assert_eq!(check("[card title=\"x\n]y[/card]"), ["BBX101"]);
}

#[test]
fn checks_tags_attributes_and_values() {
    assert_eq!(check("[crad]x[/crad]"), ["BBX201"]);
    assert_eq!(check("[card titel=x]y[/card]"), ["BBX202"]);
    assert_eq!(check("[alert type=danger]x[/alert]"), ["BBX203"]);
    assert_eq!(check("[url=javascript:alert(1)]x[/url]"), ["BBX204"]);
    assert_eq!(check("[img]javascript:alert(1)[/img]"), ["BBX204"]);
    assert_eq!(check("[url][b]x[/b][/url]"), ["BBX205"]);
    assert_eq!(check("[field type=select name=x]"), ["BBX205"]);
    assert_eq!(check("[*]x"), ["BBX206"]);
    assert_eq!(check("[button action={{x}}]a[/button]"), ["BBX208"]);
    assert_eq!(check("[grid cols=20]x[/grid]"), ["BBX203"]);
    assert_eq!(check("[color=red;x]a[/color]"), ["BBX203"]);
    assert_eq!(
        check("[b]ok[/b] [url]https://x.com[/url] [img]{{src}}[/img] [quote=Ada]x[/quote]"),
        [] as [&str; 0]
    );
}

#[test]
fn checks_actions_and_data_when_given() {
    let options = Options {
        actions: Some(vec!["cart.add".into(), "cart.remove".into()]),
        data: Some(json!({ "user": { "name": "Ada" }, "items": [{ "id": 1 }] })),
        ..Default::default()
    };
    let diagnostics = bbxlang::check(
        "[button action=cart.ad]x[/button] {{user.nmae}} {{usr}} [each {{items}} as=i]{{i.id}}{{i.nope}}[/each]",
        &options,
    );
    assert_eq!(codes(&diagnostics), ["BBX207", "BBX209", "BBX209", "BBX209"]);
    assert_eq!(diagnostics[0].hint.as_deref(), Some("did you mean `cart.add`?"));
    assert_eq!(diagnostics[1].hint.as_deref(), Some("did you mean `name`?"));
    assert_eq!(diagnostics[2].hint.as_deref(), Some("did you mean `user`?"));
}

#[test]
fn lint_rules_and_fixes() {
    let source = "[h1]A[/h1][h3]B[/h3][img]/a.png[/img][b][/b][url]http://x.com[/url][button][/button]";
    let diagnostics = bbxlang::lint(source, &LintOptions::default());
    let found = codes(&diagnostics);
    for rule in ["heading-order", "img-alt", "empty-tag", "prefer-https", "button-text"] {
        assert!(found.contains(&rule), "{rule} missing in {found:?}");
    }
    let fixed = bbxlang::fix(source, &LintOptions::default());
    assert_eq!(
        fixed,
        "[h1]A[/h1][h3]B[/h3][img alt=\"\"]/a.png[/img][url]https://x.com[/url][button][/button]"
    );

    let mut options = LintOptions::default();
    options.rules.insert("img-alt".into(), bbxlang::Level::Off);
    options.rules.insert("each-empty".into(), bbxlang::Level::Error);
    let found = codes(&bbxlang::lint("[img]/a.png[/img][each {{x}}]y[/each]", &options));
    assert_eq!(found, ["each-empty"]);
}

#[test]
fn formats_consistently() {
    let source = "\n\n[CARD   title=\"Hi\"]\n      Hello [b]{{ user.name }}[/b]   \n[list]\n[*] one\n   [*] two\n[/list]\n\n\n\n[if {{a&&b}}]\nyes\n  [else]\nno\n[/if]\n[/card]";
    let expected = "[card title=\"Hi\"]\n  Hello [b]{{user.name}}[/b]\n  [list]\n    [*] one\n    [*] two\n  [/list]\n\n  [if {{a && b}}]\n    yes\n  [else]\n    no\n  [/if]\n[/card]\n";
    let formatted = bbxlang::format(source).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(bbxlang::format(&formatted).unwrap(), formatted);
}

#[test]
fn format_keeps_code_and_escapes() {
    let source = "[code]\n    keep   this\n[/code]\nliteral [[b]]\n[!-- note\n   kept --]\n";
    assert_eq!(bbxlang::format(source).unwrap(), source);
    assert!(bbxlang::format("[b]open").is_err());
}

#[test]
fn format_is_idempotent_on_examples() {
    for entry in std::fs::read_dir("../../examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "bbx") {
            let source = std::fs::read_to_string(&path).unwrap();
            let once = bbxlang::format(&source).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(bbxlang::format(&once).unwrap(), once, "{}", path.display());
            // Formatting never changes what the document shows.
            let normalize = |s: &str| s.split_whitespace().collect::<String>();
            let data = json!({});
            assert_eq!(
                normalize(&bbxlang::render_text(&source, &data)),
                normalize(&bbxlang::render_text(&once, &data)),
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn ast_serializes_to_json() {
    let parsed = bbxlang::parse("[b]Hi {{name}}[/b]");
    let ast = serde_json::to_value(&parsed.ast).unwrap();
    assert_eq!(ast["children"][0]["type"], "element");
    assert_eq!(ast["children"][0]["name"], "b");
    assert_eq!(ast["children"][0]["children"][1]["type"], "value");
    assert_eq!(ast["children"][0]["children"][1]["expr"]["segments"][0], "name");
}

#[test]
fn deep_nesting_is_bounded() {
    let source = "[b]".repeat(10_000) + &"[/b]".repeat(10_000);
    let parsed = bbxlang::parse(&source);
    assert!(parsed.diagnostics.iter().any(|d| d.code == "BBX110"));
    let _ = bbxlang::render_text(&source, &serde_json::Value::Null);
    let _ = bbxlang::format(&source);
    let _ = bbxlang::lint(&source, &LintOptions::default());
}

#[test]
#[cfg(feature = "lint")]
fn html_nesting() {
    let found = |source: &str| -> Vec<String> {
        bbxlang::lint(source, &LintOptions::default())
            .into_iter()
            .filter(|d| d.code == "html-nesting")
            .map(|d| d.span.slice(source).to_owned())
            .collect()
    };
    assert_eq!(found("[p]a [b][box]b[/box][/b][/p]"), ["box"]);
    assert_eq!(found("[p][if {{a}}][list][*]b[/list][/if][/p]"), ["list", "*"]);
    assert_eq!(found("[url=/a][b][link=/b]x[/link][/b][/url]"), ["link"]);
    assert_eq!(found("[url=/a][user name=x href=/b][user name=y][/url]"), ["user"]);
    assert_eq!(found("[button][copy value=a][/copy][/button]"), ["copy"]);
    assert_eq!(found("[form][box][form]x[/form][/box][/form]"), ["form"]);
    assert_eq!(
        found("[table] hi [tr]{{x}}[td]a[/td][b]c[/b][/tr][/table]"),
        ["hi", "b"]
    );
    for valid in [
        "[p]a [b]b[/b] [badge]c[/badge] [button action=a][p]d[/p][/button][/p]",
        "[table]\n[thead][tr][th][p]a[/p][/th][/tr][/thead]\n[each {{a}}][tr][td][box]b[/box][/td][/tr][/each][/table]",
        "[p][x-any][box]b[/box][/x-any][/p][table][x-row]a[/x-row][/table]",
        "[url=/a]a[/url][url=/b]b[/url][card][url=/c]c[/url][/card]",
        "[component name=x-row][prop name=a][tr][td]{{a}}[/td][slot][/tr][/component]",
    ] {
        assert_eq!(found(valid), [""; 0], "{valid}");
    }
}

#[test]
fn a_button_with_href_is_a_link() {
    assert_eq!(check("[button href=/a variant=ghost newtab]a[/button]"), [""; 0]);
    assert_eq!(check("[button href=/a action=b]a[/button]"), ["BBX203"]);
    let nested = bbxlang::lint(
        "[url=/a][button href=/b]b[/button][/url]",
        &bbxlang::LintOptions::default(),
    );
    assert_eq!(codes(&nested), ["html-nesting"]);
    let apart = bbxlang::lint(
        "[button href=/b]b[/button][url=/a]a[/url]",
        &bbxlang::LintOptions::default(),
    );
    assert_eq!(codes(&apart), [""; 0]);
}

#[test]
fn tabs_can_be_in_logic() {
    for source in [
        "[tabs][if {{a}}][tab title=x]y[/tab][else][tab title=z]y[/tab][/if][/tabs]",
        "[tabs]\n[each {{l}} as=i]\n[tab title={{i}}]y[/tab]\n[/each]\n[/tabs]",
        "[component name=x-a][tabs][slot][/tabs][/component][x-a][tab title=x]y[/tab][/x-a]",
    ] {
        assert!(
            !bbxlang::check(source, &Options::default())
                .iter()
                .any(|d| d.message.contains("only shows")),
            "{source}"
        );
    }
    for source in [
        "[tabs][if {{a}}]text[/if][/tabs]",
        "[tabs][each {{l}}][b]x[/b][/each][/tabs]",
        "[tabs]{{a}}[/tabs]",
    ] {
        assert_eq!(check(source), ["BBX206"], "{source}");
    }
}
