//! `[style]` as CSS and classes.

use bbxlang_html::{Options, Template, ViewOptions, compile, compile_with, css, render};
use serde_json::{Value, json};

fn template(source: &str) -> Template {
    compile(source).unwrap_or_else(|error| panic!("{source}: {error}"))
}

/// The CSS of `a { … }` without its class.
fn declarations(set: &str) -> String {
    let css = css(
        &format!("[style] a {{ {set} }} [/style][box style=a]x[/box]"),
        &Options::default(),
    );
    let start = css.find("box-sizing:border-box").unwrap();
    css[start..]
        .trim_start_matches("box-sizing:border-box")
        .trim_start_matches(';')
        .trim_end_matches('}')
        .to_owned()
}

#[test]
fn an_element_has_the_classes_of_its_styles() {
    let source = "[style] a { gap: sm; } b { gap: md; } [/style][box style=\"a {{x}}\"]x[/box]";
    let template = template(source);
    let html = template.render(&json!({ "x": "b" }));
    assert_eq!(html, render(source, &json!({ "x": "b" })));
    let classes: Vec<&str> = html.split('"').nth(1).unwrap().split(' ').collect();
    let [bbx, a, b] = classes.as_slice() else {
        panic!("{html}");
    };
    assert_eq!(*bbx, "bbx-box");
    assert!(
        a.starts_with("a-") && b.starts_with("b-") && b.ends_with("-1"),
        "{html}"
    );
    // Each class is in the sheet; the second place is more specific.
    let css = template.css();
    assert!(css.contains(&format!(".{a},")), "{css}");
    assert!(
        css.contains(&format!(".{b}.{b}{{box-sizing:border-box;gap:var(--bbx-space-md)}}")),
        "{css}"
    );
    assert_eq!(css, bbxlang_html::css(source, &Options::default()));
    assert_eq!(template.render(&Value::Null), html.replace(&format!(" {b}"), ""));
}

#[test]
fn documents_without_styles_have_no_css() {
    let template = template("[b]x[/b]");
    assert_eq!(template.css(), "");
    let view = serde_json::to_value(template.render_view(&Value::Null, &ViewOptions::default())).unwrap();
    assert!(view.get("css").is_none());
}

#[test]
fn a_view_has_its_css() {
    let template = template("[style] a { gap: sm; } [/style][box style=a]x[/box]");
    let view = serde_json::to_value(template.render_view(&Value::Null, &ViewOptions::default())).unwrap();
    assert_eq!(view["css"]["text"], template.css());
    assert_eq!(view["css"]["key"].as_str().unwrap().len(), 12);
}

#[test]
fn writes_short_css() {
    for (set, expected) in [
        ("padding: sm 1px", "padding:var(--bbx-space-sm) 1px"),
        ("padding: 1px 2px 3px", "padding:1px 2px 3px"),
        ("padding-top: 1px", "padding-top:1px"),
        (
            "padding: md; padding-left: 0",
            "padding:var(--bbx-space-md) var(--bbx-space-md) var(--bbx-space-md) 0",
        ),
        ("border: 1px solid border", "border:1px solid var(--bbx-border)"),
        ("border-bottom: 2px dashed red", "border-bottom:2px dashed #ff0000"),
        (
            "border: 1px solid border; border-left-color: primary",
            "border-width:1px;border-style:solid;border-color:var(--bbx-border) var(--bbx-border) var(--bbx-border) var(--bbx-primary)",
        ),
        ("border-radius: full", "border-radius:9999px"),
        ("border-radius: lg", "border-radius:calc(var(--bbx-radius)*1.5)"),
        (
            "background: primary / 12.5%",
            "background-color:color-mix(in srgb,var(--bbx-primary) 12.5%,transparent)",
        ),
        ("color: #abc", "color:#aabbcc"),
        ("color: black / 50%", "color:rgb(0 0 0/0.5)"),
        ("color: chart-2", "color:var(--bbx-chart-2)"),
        ("flex: 1", "flex:1 1 0%"),
        ("gap: 0 md", "gap:0 var(--bbx-space-md)"),
        (
            "grid-template-columns: 2rem repeat(auto-fill, minmax(12rem, 1fr))",
            "grid-template-columns:2rem repeat(auto-fill,minmax(12rem,1fr))",
        ),
        ("grid-column: span 2", "grid-column-start:span 2;grid-column-end:auto"),
        (
            "box-shadow: 0 1px 2px black / 20%",
            "box-shadow:0 1px 2px 0 rgb(0 0 0/0.2)",
        ),
        ("box-shadow: none", "box-shadow:none"),
        (
            "transition: background 150ms, opacity 1s linear 20ms",
            "transition:background-color 150ms ease 0ms,opacity 1000ms linear 20ms",
        ),
        (
            "font-size: lg; font-family: mono",
            "font-size:var(--bbx-text-lg);font-family:var(--bbx-font-mono)",
        ),
        ("aspect-ratio: 3 / 2", "aspect-ratio:1.5"),
    ] {
        assert_eq!(declarations(set), expected, "{set}");
    }
}

#[test]
fn conditions_wrap_their_rule() {
    let css = css(
        "[style] a { gap: 0; } a:hover { gap: 1px; } a:checked { gap: 2px; } @media (min-width: md) and (max-width: 90rem) { a { gap: 3px; } a:hover { gap: 4px; } } [/style][box style=a]x[/box]",
        &Options::default(),
    );
    let class = css[..css.find('{').unwrap()].to_owned();
    let state = class.repeat(4);
    assert_eq!(
        css,
        format!(
            "{class}{{box-sizing:border-box;gap:0}}\
             @media (hover:hover){{{state}:hover{{gap:1px}}}}\
             {state}:is(:checked,label:has(:checked)){{gap:2px}}\
             @media (min-width:768px) and (max-width:1440px){{{class}{{gap:3px}}}}\
             @media (hover:hover) and (min-width:768px) and (max-width:1440px){{{state}:hover{{gap:4px}}}}"
        )
    );
}

#[test]
fn a_library_gives_only_what_is_used() {
    let mut options = Options::default();
    options.language.components.insert(
        "lib.bbx".to_owned(),
        "[style] one { gap: 1px; } two { gap: 2px; } [/style][component name=x-one][box style=one][slot][/box][/component][component name=x-two][box style=two][slot][/box][/component]".to_owned(),
    );
    let template = compile_with("[x-one]a[/x-one]", &options).unwrap();
    assert!(template.css().contains("gap:1px") && !template.css().contains("gap:2px"));
}

#[test]
fn nothing_of_a_sheet_gets_out_of_its_values() {
    // Whatever is written, the CSS has only what the language knows.
    for attack in [
        "a { color: red;} body{display:none}",
        "a { background: url(javascript:alert(1)); }",
        "a { color: red}</style><script>alert(1)</script>",
        "a { color: \\72 ed; }",
        "a { width: expression(alert(1)); }",
        "a { gap: 1px;; behavior: url(x.htc); }",
        "a { font-family: \"</style>\"; }",
        "a, body { color: red; }",
        "a:hover, * { color: red; }",
        "a { color: rgb(1,2,3)}*{color:red; }",
        "a { gap: 1px/**/}*{gap:2px; }",
        "@media (max-width: 1px) { } body { color: red; } a { color: red; }",
        "@media screen{*{color:red}} a { color: red; }",
        "@import url(https://evil.example); a { color: red; }",
        "a { --bbx-primary: red; }",
        "a[href] { color: red; }",
        "a::before { content: 'x'; }",
        "a { position: fixed; inset: 0; z-index: 99999; }",
        "a { color: red\u{0};}\u{0} body { color: blue }",
    ] {
        let source = format!("[style]{attack}[/style][box style=\"a body\"]x[/box]");
        let css = css(&source, &Options::default());
        for bad in [
            "url",
            "script",
            "expression",
            "behavior",
            "\\",
            "\"",
            "'",
            "import",
            "fixed",
            "::",
            "*{",
            "}body",
            "--bbx-primary:",
            "[href",
            "z-index",
        ] {
            assert!(!css.contains(bad), "{attack}: {css}");
        }
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{attack}: {css}");
        // Every selector is a class with a hash.
        for (at, _) in css.match_indices('{') {
            let selector = css[..at].rsplit(['{', '}']).next().unwrap();
            assert!(
                selector.starts_with(".a-") || selector.starts_with(".body-") || selector.starts_with("@media ("),
                "{attack}: {css}"
            );
        }
        let html = render(&source, &Value::Null);
        assert!(!html.contains("script") && !html.contains("style"), "{html}");
    }
}
