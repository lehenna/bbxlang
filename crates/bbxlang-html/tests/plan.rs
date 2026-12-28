//! Compiled templates render exactly like the view tree.
//!
//! `compile` writes the static HTML of a template once and fills only what
//! depends on data; `render_tree` builds the tree and writes all of it.
//! Both must always give the same HTML.

use std::fs;

use bbxlang_html::Template;
use proptest::prelude::*;
use serde_json::{Value, json};

fn data_sets() -> Vec<Value> {
    let tricky = json!({
        "s": "<b>\"a\" & 'b'</b>", "e": "", "n": 7, "f": 1.5, "z": 0, "neg": -3, "t": true, "no": false,
        "null": null, "arr": [1, "two", { "value": "v", "label": "<L>" }], "obj": { "a": 1 },
        "url": "https://example.com/?a=1&b=2", "js": "javascript:alert(1)", "color": "primary",
        "hex": "#ff0000", "len": "12px", "size": "lg", "id": "main", "badid": "a b", "cls": "x y",
        "kind": "warning", "evil": "evil", "yt": "https://youtu.be/dQw4w9WgXcQ", "mail": "a@b.co",
        "opts": "a, b, c", "space": "md", "items": [{ "s": "<x>", "n": 1 }, { "s": "", "n": 0 }],
        "rows": [{ "id": 1, "name": "<A>", "image": "javascript:x", "href": "/a", "w": 3, "t": { "x": 1 } }, { "id": "2", "rank": "", "w": null }, 3],
        "matches": [{ "round": 1, "number": 1, "a": "<A>", "winnerTo": 3 }, { "round": 1, "number": 2, "b": "B", "winner": "b", "href": "/m" },
            { "round": 2, "number": 3, "side": "final", "time": "2026-12-21T18:00:00Z", "a-from": "W9" }, 7],
        "zero": 0.0, "svg": "trophy", "list": ["a", "b"],
        "points": [{ "label": "<a>", "value": 2.5 }, 4, "7", { "value": -1 }, null], "iso": "2026-12-21T18:00:00Z", "cc": "mx",
    });
    vec![Value::Null, json!({}), tricky.clone(), json!({ "v": tricky })]
}

/// Extra classes for many slots, static and dynamic ones.
fn classes() -> bbxlang_html::Options {
    let slots = [
        "card",
        "card__title",
        "card__body",
        "card__footer",
        "card__header",
        "card__image",
        "alert",
        "alert--warning",
        "alert--info",
        "alert__title",
        "badge",
        "badge--neutral",
        "button",
        "button--primary",
        "field",
        "field__label",
        "quote",
        "quote__author",
        "grid",
        "row",
        "box",
        "text",
        "text--muted",
        "align-center",
        "table",
        "table-wrap",
        "tabs",
        "tabs__tab",
        "tabs__panel",
        "spoiler",
        "details",
        "font-mono",
        "list",
        "embed",
        "divider",
        "pagination__page",
        "pagination__page--current",
        "avatar",
        "avatar--md",
        "avatar-group__more",
        "user__name",
        "flag",
        "media-card__title",
        "matchup__side--winner",
        "score__value",
        "standings__row--top",
        "standings__value",
        "datagrid__number",
        "chart__bar",
        "modal",
        "copy__icon",
        "step--current",
        "time",
        "icon",
        "hero__title",
        "item__title",
        "bracket__match",
        "field__chip",
        "menu-item--current",
    ];
    bbxlang_html::Options {
        classes: bbxlang_html::Classes::new(slots.iter().map(|slot| (*slot, format!("x-{slot} extra")))),
        ..Default::default()
    }
}

fn assert_same(source: &str) {
    let origin = bbxlang_html::Options {
        origin: Some("https://example.com".to_owned()),
        ..Default::default()
    };
    for options in [bbxlang_html::Options::default(), classes(), origin] {
        let template = Template::with_options(bbxlang::compile_lossy(source, &options.language), &options);
        for data in data_sets() {
            let compiled = template.render(&data);
            let tree = bbxlang_html::render_tree_with(&template.render_tree(&data), &options);
            assert_eq!(compiled, tree, "source: {source:?}\ndata: {data}");
        }
    }
}

#[test]
fn examples_and_docs_render_the_same() {
    let mut sources = Vec::new();
    for dir in ["../../examples", "../../web/src/docs/en", "../../web/src/docs/es"] {
        let Ok(entries) = fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "bbx") {
                sources.push(fs::read_to_string(path).unwrap());
            }
        }
    }
    assert!(sources.len() > 10, "corpus not found");
    for source in &sources {
        assert_same(source);
    }
}

/// Every attribute of every component, with dynamic values of every kind.
fn markup() -> impl Strategy<Value = String> {
    let value = prop_oneof![
        Just("{{s}}"),
        Just("{{e}}"),
        Just("{{n}}"),
        Just("{{f}}"),
        Just("{{z}}"),
        Just("{{neg}}"),
        Just("{{t}}"),
        Just("{{no}}"),
        Just("{{null}}"),
        Just("{{arr}}"),
        Just("{{obj}}"),
        Just("{{url}}"),
        Just("{{js}}"),
        Just("{{color}}"),
        Just("{{hex}}"),
        Just("{{len}}"),
        Just("{{size}}"),
        Just("{{id}}"),
        Just("{{badid}}"),
        Just("{{cls}}"),
        Just("{{kind}}"),
        Just("{{evil}}"),
        Just("{{yt}}"),
        Just("{{mail}}"),
        Just("{{opts}}"),
        Just("{{space}}"),
        Just("{{rows}}"),
        Just("{{points}}"),
        Just("{{iso}}"),
        Just("{{cc}}"),
        Just("{{matches}}"),
        Just("{{svg}}"),
        Just("{{list}}"),
        Just("trophy"),
        Just("checkboxes"),
        Just("\"?p={page}\""),
        Just("\"w: W, t.x: X\""),
        Just("a"),
        Just("pie"),
        Just("line"),
        Just("area"),
        Just("20"),
        Just("{{missing}}"),
        Just("\"a {{s}} b\""),
        Just("\"{{n}} €\""),
        Just("x"),
        Just("\"\""),
        Just("3"),
        Just("true"),
        Just("{{v.s}}"),
        Just("{{item.s}}"),
        Just("{{item.n}}"),
    ];
    let attr = prop_oneof![
        Just("title"),
        Just("footer"),
        Just("image"),
        Just("type"),
        Just("variant"),
        Just("value"),
        Just("action"),
        Just("disabled"),
        Just("name"),
        Just("label"),
        Just("options"),
        Just("placeholder"),
        Just("required"),
        Just("href"),
        Just("newtab"),
        Just("src"),
        Just("alt"),
        Just("author"),
        Just("open"),
        Just("size"),
        Just("muted"),
        Just("weight"),
        Just("gap"),
        Just("align"),
        Just("justify"),
        Just("wrap"),
        Just("cols"),
        Just("pad"),
        Just("width"),
        Just("height"),
        Just("colspan"),
        Just("rowspan"),
        Just("poster"),
        Just("id"),
        Just("class"),
        Just("color"),
        Just("bg"),
        Just("lang"),
        Just("rows"),
        Just("min"),
        Just("max"),
        Just("step"),
        Just("striped"),
        Just("address"),
        Just("font"),
        Just("page"),
        Just("pages"),
        Just("prev"),
        Just("next"),
        Just("around"),
        Just("sub"),
        Just("badge"),
        Just("layout"),
        Just("a"),
        Just("b"),
        Just("a-score"),
        Just("b-score"),
        Just("a-image"),
        Just("winner"),
        Just("live"),
        Just("time"),
        Just("status"),
        Just("rows"),
        Just("columns"),
        Just("highlight"),
        Just("top"),
        Just("caption"),
        Just("empty"),
        Just("at"),
        Just("format"),
        Just("data"),
        Just("more"),
        Just("shape"),
        Just("flag"),
        Just("avatar"),
        Just("code"),
        Just("opens"),
        Just("close"),
        Just("done"),
        Just("direction"),
    ];
    let tag = prop_oneof![
        Just("card"),
        Just("alert"),
        Just("badge"),
        Just("button"),
        Just("field"),
        Just("form"),
        Just("url"),
        Just("link"),
        Just("img"),
        Just("quote"),
        Just("details"),
        Just("spoiler"),
        Just("text"),
        Just("row"),
        Just("column"),
        Just("grid"),
        Just("box"),
        Just("table"),
        Just("tr"),
        Just("td"),
        Just("th"),
        Just("video"),
        Just("audio"),
        Just("youtube"),
        Just("email"),
        Just("color"),
        Just("size"),
        Just("font"),
        Just("list"),
        Just("h1"),
        Just("p"),
        Just("b"),
        Just("tab"),
        Just("tabs"),
        Just("code"),
        Just("icode"),
        Just("divider"),
        Just("hr"),
        Just("foo"),
        Just("pagination"),
        Just("steps"),
        Just("step"),
        Just("avatar"),
        Just("avatar-group"),
        Just("user"),
        Just("flag"),
        Just("media-card"),
        Just("matchup"),
        Just("scoreboard"),
        Just("score"),
        Just("bracket"),
        Just("round"),
        Just("standings"),
        Just("datagrid"),
        Just("time"),
        Just("chart"),
        Just("modal"),
        Just("copy"),
        Just("if {{s}}"),
        Just("each {{items}}"),
    ];
    let open = (
        tag,
        prop::collection::vec((attr, value.clone()), 0..4),
        prop::option::of(value.clone()),
    )
        .prop_map(|(tag, attrs, default)| {
            let mut open = format!("[{tag}");
            if let Some(default) = default {
                open.push('=');
                open.push_str(default);
            }
            for (name, value) in attrs {
                open.push(' ');
                open.push_str(name);
                open.push('=');
                open.push_str(value);
            }
            (tag, open + "]")
        });
    // Each component with attributes of its own.
    let own = (
        prop::sample::select(bbxlang::catalog::COMPONENTS.iter().collect::<Vec<_>>()),
        prop::collection::vec((any::<prop::sample::Index>(), value.clone()), 0..6),
        prop::sample::select(vec!["", "x {{s}}", "{{e}}", " ", "[if {{no}}]x[/if]"]),
    )
        .prop_filter("definitions", |(component, ..)| {
            !matches!(
                component.name,
                "component" | "prop" | "slot" | "style" | "raw" | "noparse"
            )
        })
        .prop_map(|(component, attrs, content)| {
            let mut out = format!("[{}", component.name);
            for (index, value) in attrs {
                if !component.attrs.is_empty() {
                    out.push(' ');
                    out.push_str(index.get(component.attrs).name);
                    out.push('=');
                    out.push_str(value);
                }
            }
            format!("{out}]{content}[/{}]", component.name)
        });
    let piece = prop_oneof![
        6 => own,
        6 => open.prop_map(|(tag, open)| format!("{open}x {{{{s}}}}[/{tag}]")),
        1 => Just("[each {{items}} as=item]".to_owned()),
        1 => Just("[/each]".to_owned()),
        1 => Just("[if {{t}}]".to_owned()),
        1 => Just("[else]".to_owned()),
        1 => Just("[/if]".to_owned()),
        1 => Just("[*]".to_owned()),
        1 => Just("[/list]".to_owned()),
        1 => Just("\n".to_owned()),
        1 => Just("text ".to_owned()),
        1 => value.prop_map(str::to_owned),
    ];
    prop::collection::vec(piece, 0..12).prop_map(|pieces| pieces.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]

    #[test]
    fn compiled_renders_like_the_tree(source in markup()) {
        assert_same(&source);
    }

    #[test]
    fn nested_compiled_renders_like_the_tree(a in markup(), b in markup()) {
        assert_same(&format!("[card title={{{{s}}}}]{a}[box]{b}[/box][/card]"));
    }
}

#[test]
fn user_components_render_the_same() {
    let defs = r#"[component name=x-card]
  [prop name=title]
  [prop name=tone type=enum values="info, warning" default=info]
  [prop name=item type=any]
  [card title={{title}}]
    [alert type={{tone}}]{{item.name}}[/alert]
    [tabs][tab title={{title}}][slot]none[/slot][/tab][tab title=Code][code]{{raw}}[/code][/tab][/tabs]
  [/card]
[/component]
[component name=x-wrap][prop name=t][x-card title={{t}} item={{t}}][b][slot][/b][/x-card][/component]
"#;
    let uses = [
        "[x-card title={{user.name}}]Hi {{user.name}}[/x-card]",
        "[each {{items}} as=item][x-card title={{item.name}} tone=warning item={{item}}]{{index}}[/x-card][/each]",
        "[x-wrap t={{user.name}}][i]{{user.name}}[/i][/x-wrap]",
        "[x-card /] [x-wrap]",
        "[x-card title={{s}} tone={{kind}} item={{v}}]{{s}}[/x-card][x-wrap t={{s}}]{{v.s}}[/x-wrap]",
        "[each {{items}}][x-wrap t={{item.s}}]{{item.n}}[/x-wrap][/each]",
        "[if {{user}}][x-card title=static]x[/x-card][else][x-wrap t=no][/if]",
    ];
    for source in uses {
        assert_same(&format!("{defs}{source}"));
    }
}

#[test]
fn hosts_render_their_content() {
    let library = r"[component name=x-full host][prop name=t required][prop name=n type=int]
  [card title={{t}}]{{n}}[slot]none[/slot][/card]
[/component]
[component name=x-empty host][prop name=t type=any][/component]
[component name=x-step host][prop name=t][step title={{t}}][slot][/step][/component]";
    let mut options = bbxlang_html::Options::default();
    options.language.components.insert("host.bbx".into(), library.into());
    for source in [
        "a\n[x-full t={{s}} n={{n}}]{{s}}[/x-full]\nb",
        "[x-full t={{null}}][b]x[/b][/x-full][x-full n=2]",
        "a\n[x-empty t={{obj}}]\n[b]{{s}}[/b]\n[/x-empty]\nb [x-empty] c",
        "[steps][x-step t={{s}}]x[/x-step][step title=b]y[/step][/steps]",
        "[each {{items}} key=n][x-empty][x-full t={{item.s}}][i]{{index}}[/i][/x-full][/x-empty][/each]",
    ] {
        let template = Template::new(
            bbxlang::compile_lossy(source, &options.language),
            options.classes.clone(),
        );
        for data in data_sets() {
            let direct = bbxlang_html::render_with(source, &data, &options);
            assert_eq!(template.render(&data), direct, "source: {source:?}\ndata: {data}");
            // In the view tree, a host has the content it was given.
            if !source.contains("x-full") && !source.contains("x-step") {
                let view = template.render_tree(&data);
                assert_eq!(bbxlang_html::render_tree(&view, &options.classes), direct);
            }
        }
    }
    let html = bbxlang_html::render_with("[steps][x-step t=a]x[/x-step][/steps]", &Value::Null, &options);
    assert!(html.contains("bbx-step"), "{html}");
}

#[test]
fn link_buttons_render_the_same() {
    for source in [
        "[button href={{url}} newtab={{on}} variant={{kind}}]a[/button]",
        "[form action=a][button href={{url}}]a[/button][button href=/a]b[/button][/form]",
        "[nav label={{url}}][url=/a]a[/url][/nav][section label=b][header][h2]b[/h2][/header][footer]c[/footer][/section]",
    ] {
        assert_same(source);
        let template = bbxlang_html::compile(source).unwrap();
        for url in ["/a", "https://example.com", "javascript:alert(1)", ""] {
            let data = serde_json::json!({ "url": url, "on": true, "kind": "ghost" });
            assert_eq!(
                template.render(&data),
                bbxlang_html::render(source, &data),
                "{source} {url}"
            );
        }
    }
}
