#![allow(clippy::assert_is_empty)]
//! `[style]` and `style=`: what they mean in the tree, and what they refuse.

use std::fmt::Write;

use bbxlang::{Diagnostic, LintOptions, Options, compile_with, render_tree, render_tree_with};
use serde_json::{Value, json};

fn tree(source: &str, data: &Value) -> Value {
    serde_json::to_value(render_tree(source, data)).unwrap()
}

fn check(source: &str) -> Vec<Diagnostic> {
    bbxlang::check(source, &Options::default())
}

/// `code message (hint)` of everything `check` says.
fn says(source: &str) -> Vec<String> {
    check(source)
        .into_iter()
        .map(|d| format!("{} {} ({})", d.code, d.message, d.hint.unwrap_or_default()))
        .collect()
}

fn library(source: &str) -> Options {
    Options {
        components: [("lib.bbx".to_owned(), source.to_owned())].into(),
        ..Options::default()
    }
}

/// The names of the styles of the first element.
fn first(tree: &Value) -> Vec<String> {
    tree["children"][0]["props"]["style"]
        .as_str()
        .unwrap_or_default()
        .split_whitespace()
        .map(|key| key.rsplit_once('-').unwrap().0.to_owned())
        .collect()
}

#[test]
fn the_tree_has_the_styles_its_elements_use() {
    let source = "[style]
row { display: flex; gap: md; }
row:hover { background: primary / 10%; }
@media (max-width: sm) { row { flex-direction: column; } }
other { color: red; }
[/style]
[box style=row]x[/box]";
    let tree = tree(source, &Value::Null);
    let key = tree["children"][0]["props"]["style"].as_str().unwrap();
    assert!(key.starts_with("row-"), "{key}");
    assert_eq!(
        tree["styles"],
        json!({ key: [
            { "set": { "display": "flex", "row-gap": { "space": "md" }, "column-gap": { "space": "md" } } },
            { "state": "hover", "set": { "background-color": { "theme": "primary", "alpha": 0.1 } } },
            { "maxWidth": 640.0, "set": { "flex-direction": "column" } },
        ] })
    );
    assert_eq!(bbxlang::render_text(source, &Value::Null), "x");
}

#[test]
fn names_can_come_from_data() {
    let source = "[style] row { gap: sm; } live { color: red; } done { color: blue; } [/style][box style=\"row {{state}}\"]x[/box]";
    let names = |state: Value| first(&tree(source, &json!({ "state": state })));
    assert_eq!(names(json!("live")), ["row", "live"]);
    assert_eq!(names(json!("done")), ["row", "done"]);
    // What is not a style is nothing: neither text from data, nor two names.
    for state in [
        json!("x"),
        json!(""),
        json!(null),
        json!("live done"),
        json!("live\"onclick=\"x"),
        json!({ "a": 1 }),
    ] {
        assert_eq!(names(state), ["row"]);
    }
    assert_eq!(
        first(&tree(
            "[style] a-1 { gap: 0; } [/style][box style=a-{{n}}]x[/box]",
            &json!({ "n": 1 })
        )),
        ["a-1"]
    );
    assert_eq!(
        first(&tree(
            "[style] a { gap: 0; } [/style][box style={{s}}]x[/box]",
            &json!({ "s": "a" })
        )),
        ["a"]
    );
}

#[test]
fn compiled_and_direct_trees_are_the_same() {
    let source = "[style] a { gap: sm; } b { gap: md; } [/style][box style=\"a {{x}}\"][box style=b]y[/box][/box]";
    let template = bbxlang::compile(source).unwrap();
    let data = json!({ "x": "b" });
    assert_eq!(
        serde_json::to_value(template.render_tree(&data)).unwrap(),
        tree(source, &data)
    );
}

#[test]
fn a_style_is_seen_where_it_is_written() {
    // The library and the document have a `card`: each uses its own.
    let options = library(
        "[style] card { gap: xl; } shared { gap: sm; } [/style][component name=x-card][row style=card][slot][/row][/component]",
    );
    let source = "[style] card { gap: xs; } [/style][x-card][row style=\"card shared\"]a[/row][/x-card]";
    assert!(bbxlang::check(source, &options).is_empty());
    let tree = serde_json::to_value(render_tree_with(source, &Value::Null, &options)).unwrap();
    let gap = |key: &Value| {
        tree["styles"][key.as_str().unwrap().split(' ').next().unwrap()][0]["set"]["row-gap"]["space"].clone()
    };
    let outer = &tree["children"][0];
    assert_eq!(gap(&outer["props"]["style"]), "xl");
    assert_eq!(gap(&outer["children"][0]["props"]["style"]), "xs");

    // What a document defines, a library does not see.
    let options = library("[component name=x-card][box style=mine][slot][/box][/component]");
    let found = bbxlang::check(
        "[style] mine { padding: xs; } [/style][x-card /][box style=mine]a[/box]",
        &options,
    );
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].code, found[0].file.as_deref()), ("BBX402", Some("lib.bbx")));
}

#[test]
fn the_key_is_the_same_for_the_same_style() {
    let key = |source: &str| {
        tree(source, &Value::Null)["children"][0]["props"]["style"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let a = key("[style] a { padding: sm; } [/style][box style=a]x[/box]");
    let other = key("[style] a { padding: md; } [/style][box style=a]x[/box]");
    assert_ne!(a, other);
    assert_eq!(a, key("[style] a { padding: sm sm; } [/style][card style=a]x[/card]"));
}

#[test]
fn check_explains_what_is_wrong() {
    let rule = |rule: &str| says(&format!("[style] {rule} [/style][row style=a]x[/row]"));
    for (source, expected) in [
        (
            "a { pading: sm; }",
            "BBX401 there is no property `pading` (did you mean `padding`?)",
        ),
        (
            "a { padding: smm; }",
            "BBX401 `smm` is not a valid `padding` (did you mean `sm`?)",
        ),
        (
            "a { display: flexx; }",
            "BBX401 `flexx` is not a valid `display` (did you mean `flex`?)",
        ),
        (
            "a { color: primry; }",
            "BBX401 `primry` is not a valid `color` (did you mean `primary`?)",
        ),
        (
            "a:hovr { gap: 0; } a { gap: 0; }",
            "BBX401 there is no `:hovr` (did you mean `hover`?)",
        ),
        (
            ".a { gap: 0; } a { gap: 0; }",
            "BBX401 `.a` is not a valid style name (write `a`, without the dot)",
        ),
        (
            "a { gap: 0 !important; }",
            "BBX401 `0 !important` is not a valid `gap` (`!important` is not needed: the last style of `style=` wins)",
        ),
        (
            "a { float: left; }",
            "BBX401 there is no property `float` (use `display: flex`)",
        ),
        (
            "a { gap: 0 padding: 0; }",
            "BBX401 a `;` is missing after this value (write `property: value;`)",
        ),
        ("a { gap: 0;", "BBX401 this style is never closed (add `}`)"),
        ("a { gap: 0; } }", "BBX401 this `}` closes nothing (remove it)"),
        (
            "a { gap: 0; b { gap: 0; } }",
            "BBX401 a style cannot have others inside (write it apart: `name:hover { … }`)",
        ),
        (
            "a { gap: 0; } @import 'x' { }",
            "BBX401 only `@media` exists here (for example `@media (max-width: sm) { … }`)",
        ),
        (
            "a { gap: 0; } @media (width > 3px) { a { gap: 0; } }",
            "BBX401 `(width > 3px)` is not a valid `@media` (use `(max-width: sm)` or `(min-width: 600px)`; the names are sm, md, lg, xl)",
        ),
        ("a { gap: 0; } /* x", "BBX401 this comment never ends (add `*/`)"),
    ] {
        assert_eq!(rule(source), [expected], "{source}");
    }
    assert_eq!(
        says("[style] card { gap: 0; } [/style][box style=crad]x[/box][box style=\"color: red\"]x[/box]"),
        [
            "BBX402 there is no style `crad` (did you mean `card`?)",
            "BBX402 there is no style `color:` (`style=` has names of styles; what they set goes in a `[style]`)",
            "BBX402 there is no style `red` (define it: `[style] red { … } [/style]`)",
        ]
    );
    assert_eq!(check("[box][style] a { gap: 0; } [/style][/box]")[0].code, "BBX401");
    assert_eq!(
        check("[style] a { gap: 0; } [/style][box style=\"a a a a a\"]x[/box]")[0].code,
        "BBX401"
    );
    assert_eq!(
        check("[style] a-x { gap: 0; } [/style][box style=b-{{x}}]x[/box]")[0].code,
        "BBX402"
    );
}

#[test]
fn positions_are_those_of_the_source() {
    let source = "text\n[style]\na {\n  gap: huge;\n}\n[/style]\n[box style=a]x[/box]";
    let found = &check(source)[0];
    assert_eq!((found.range.start.line, found.range.start.column), (4, 8));
    assert_eq!(found.span.slice(source), "huge");
}

#[test]
fn only_libraries_can_cover_the_page() {
    for set in [
        "position: absolute",
        "inset: 0",
        "top: -100px",
        "z-index: 9",
        "transform: scale(50)",
        "margin: -9999px",
        "margin-top: -1px",
        "box-shadow: 0 0 0 9999px black",
        "box-shadow: 0 0 1px 100vw black",
        "outline: 9999px solid red",
        "outline-offset: 50em",
    ] {
        let style = format!("[style] a {{ {set}; gap: 0; }} [/style]");
        let source = format!("{style}[row style=a]x[/row]");
        let found = check(&source);
        assert_eq!(found.iter().map(|d| d.code).collect::<Vec<_>>(), ["BBX403"], "{set}");
        // Shown anyway, without it.
        let styles = tree(&source, &Value::Null)["styles"].to_string();
        assert!(
            styles.contains(r#"[{"set":{"column-gap":{"px":0},"row-gap":{"px":0}}}]"#)
                || styles.contains(r#"[{"set":{"row-gap":{"px":0},"column-gap":{"px":0}}}]"#),
            "{set}: {styles}"
        );

        let options = library(&style);
        assert!(bbxlang::check("[row style=a]x[/row]", &options).is_empty(), "{set}");
    }
    assert!(check("[style] a { margin: auto; top: auto; transform: none; box-shadow: 0 1px 3px black / 20%; } [/style][box style=a]x[/box]").is_empty());
}

#[test]
fn a_template_knows_the_styles_it_can_need() {
    let options = library(
        "[style] x-a { gap: 0; } x-b { gap: 0; } [/style][component name=x-one][box style=x-a][slot][/box][/component][component name=x-two][box style=x-b]b[/box][/component]",
    );
    let source =
        "[style] a { gap: 0; } b { gap: 0; } live { gap: 0; } [/style][x-one][box style=\"a {{s}} b\"]x[/box][/x-one]";
    let template = compile_with(source, &options).unwrap();
    let mut styles: Vec<(&str, u8)> = template
        .styles()
        .into_iter()
        .map(|(style, place)| (style.name.as_str(), place))
        .collect();
    styles.sort_unstable();
    assert_eq!(
        styles,
        [
            ("a", 0),
            ("a", 1),
            ("b", 1),
            ("b", 2),
            ("live", 1),
            // Only the component that is used. Its other one can come from data.
            ("x-a", 0),
            ("x-a", 1),
            ("x-b", 1),
        ]
    );
}

#[test]
fn lint_finds_unused_styles_and_classes() {
    let codes = |source: &str, options: &LintOptions| {
        bbxlang::lint(source, options)
            .into_iter()
            .map(|d| d.code)
            .collect::<Vec<_>>()
    };
    let default = LintOptions::default();
    let source = "[style] a { gap: 0; } b { gap: 0; } [/style][row style=a class=c]x[/row]";
    assert_eq!(codes(source, &default), ["unused-style"]);
    assert!(codes("[style] a { gap: 0; } [/style]", &default).is_empty());
    let portable: LintOptions =
        serde_json::from_value(json!({ "rules": { "portable": "warn", "unused-style": "off" } })).unwrap();
    assert_eq!(codes(source, &portable), ["portable"]);
}

#[test]
fn format_orders_a_style() {
    let source = "[style]
/* rows */
row,live:hover{display:flex;gap:sm   md; /* why */
  background:primary/10%}


one { gap: md }
@media ( max-width:sm ) and (min-width: 20rem){ row { flex-direction:column } }
empty { }
[/style]
[box style=row]x[/box]
";
    let expected = "[style]
/* rows */
row, live:hover {
  display: flex;
  gap: sm md; /* why */
  background: primary / 10%;
}

one { gap: md; }
@media (max-width: sm) and (min-width: 20rem) {
  row { flex-direction: column; }
}
empty {}
[/style]
[box style=row]x[/box]
";
    let once = bbxlang::format(source).unwrap();
    assert_eq!(once, expected);
    assert_eq!(bbxlang::format(&once).unwrap(), once);
    // What cannot be read stays as it is.
    let broken = "[style]\n a {gap:0\n[/style]\n";
    assert_eq!(bbxlang::format(broken).unwrap(), broken);
}

#[test]
fn tokens_of_a_style() {
    let source = "[style]a:hover { gap: 12px sm; } @media (max-width: sm) { b { color: red } }[/style]";
    let tokens: Vec<(&str, &str)> = bbxlang::tokens(source)
        .iter()
        .map(|token| (token.kind.name(), token.span.slice(source)))
        .filter(|(kind, _)| *kind != "punctuation")
        .collect();
    assert_eq!(
        tokens,
        [
            ("tag", "style"),
            ("tag", "a"),
            ("keyword", ":hover"),
            ("attribute", "gap"),
            ("number", "12px"),
            ("string", "sm"),
            ("keyword", "@media"),
            ("attribute", "max-width"),
            ("string", "sm"),
            ("tag", "b"),
            ("attribute", "color"),
            ("string", "red"),
            ("tag", "style"),
        ]
    );
}

#[test]
fn many_styles_stay_fast() {
    let mut source = String::from("[style]");
    for i in 0..3000 {
        write!(source, "s{i} {{ gap: 0; }}").unwrap();
    }
    source.push_str("[/style]");
    for i in 0..5000 {
        write!(source, "[box style=\"{{{{a}}}} s{{{{b}}}} {{{{c}}}}{i}\"]x[/box]").unwrap();
    }
    let start = std::time::Instant::now();
    assert!(check(&source).iter().any(|d| d.message.contains("1000")));
    let template = bbxlang::compile_lossy(&source, &Options::default());
    assert!(template.styles().len() <= 4000);
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

#[test]
fn check_finds_what_needs_a_flex_or_a_grid() {
    let found = |styles: &str, element: &str| says(&format!("[style] {styles} [/style]{element}"));
    let hero = "hero { gap: md; align-items: center; }";
    assert_eq!(
        found(hero, "[box style=hero]x[/box][box style=hero]y[/box]"),
        [
            "BBX404 `gap` of `hero` does nothing here (add `display: flex` to the style)",
            "BBX404 `align-items` of `hero` does nothing here (add `display: flex` to the style)",
        ]
    );
    assert_eq!(
        found("a { grid-template-columns: 1fr 1fr; }", "[row style=a]x[/row]"),
        ["BBX404 `grid-template-columns` of `a` does nothing here (add `display: grid` to the style)"]
    );
    for element in [
        "[row style=hero]x[/row]",
        "[grid style=hero]x[/grid]",
        // Another style of the element has it, or could have it.
        "[box style=\"stack hero\"]x[/box]",
        "[box style=\"hero {{kind}}\"]x[/box]",
    ] {
        let styles = format!("{hero} stack {{ display: flex; }}");
        assert_eq!(found(&styles, element), [""; 0], "{element}");
    }
}

#[test]
fn text_is_the_color_of_the_text() {
    let color = |name: &str| {
        let source = format!("[style] a {{ color: {name} / 50%; }} [/style][box style=a]x[/box]");
        assert!(check(&source).is_empty());
        tree(&source, &Value::Null)["styles"].to_string()
    };
    assert_eq!(color("text"), color("fg"));
}
