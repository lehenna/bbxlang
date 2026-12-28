//! The web view: what is a node, what is HTML, and what the app draws.

use bbxlang_html::{Links, Options, ViewOptions};
use serde_json::{Value, json};

const LIBRARY: &str = r"[component name=x-filters host]
  [prop name=filters type=any required]
  [prop name=home type=url]
  [form action=filter][field name=q][/form]
[/component]";

fn view_with(source: &str, data: &Value, keep: &[&str], links: Links) -> Value {
    let mut options = Options::default();
    options.language.components.insert("host.bbx".into(), LIBRARY.into());
    options.classes = bbxlang_html::Classes::new([("field", "mine")]);
    let view = ViewOptions {
        keep: keep.iter().map(|name| (*name).to_owned()).collect(),
        links,
        without_css: false,
    };
    let once = bbxlang_html::render_view(source, data, &options, &view);
    let compiled = bbxlang_html::Template::new(
        bbxlang::compile_lossy(source, &options.language),
        options.classes.clone(),
    );
    assert_eq!(compiled.render_view(data, &view), once);
    serde_json::to_value(once).unwrap()
}

fn view(source: &str, keep: &[&str]) -> Value {
    view_with(source, &json!({ "f": { "a": 1 }, "s": "<&\"" }), keep, Links::Html)
}

#[test]
fn what_never_changes_by_itself_is_html() {
    let source = "[card title={{s}}][b]a[/b][button action=x value=1]b[/button][/card] {{s}}";
    let html = bbxlang_html::render(source, &json!({ "s": "<&\"" }));
    assert_eq!(view(source, &[]), json!({ "version": 1, "html": html }));
}

#[test]
fn only_what_is_around_a_live_piece_is_nodes() {
    assert_eq!(
        view(
            "[row][box][b]a[/b] b[/box][box]{{s}}[/box][audio src=/a.mp3][/row]",
            &[]
        ),
        json!({ "version": 1, "children": [
            ["div", { "class": "bbx-row" },
                { "tag": "div", "attrs": { "class": "bbx-box" }, "html": "<strong>a</strong> b" },
                ["div", { "class": "bbx-box" }, "<&\""],
                ["audio", { "class": "bbx-audio", "src": "/a.mp3", "controls": true, "preload": "metadata" }]
            ]
        ]})
    );
}

#[test]
fn pieces_with_state_are_nodes() {
    for source in [
        "[field name=a]",
        "[form]x[/form]",
        "[tabs][tab title=a]b[/tab][/tabs]",
        "[details title=a]b[/details]",
        "[spoiler]b[/spoiler]",
        "[modal id=a]b[/modal]",
        "[time at=2026-01-01 format=date]x[/time]",
        "[video]/a.mp4[/video]",
        "[youtube]dQw4w9WgXcQ[/youtube]",
    ] {
        assert!(view(source, &[])["children"].is_array(), "{source}");
    }
    for source in [
        "[time at=2026-01-01]x[/time]",
        "[copy value=a]a[/copy]",
        "[url=/a]a[/url]",
    ] {
        assert!(view(source, &[])["html"].is_string(), "{source}");
    }
    let dialog = view("[modal id=a title=t][b]b[/b][/modal]", &[]);
    assert_eq!(dialog["children"][0]["tag"], "dialog");
}

#[test]
fn hosts_are_drawn_by_the_app_or_show_their_fallback() {
    let source = "[x-filters filters={{f}} home=\"javascript:x\"][b]{{s}}[/b][/x-filters]";
    assert_eq!(
        view(source, &["x-filters"]),
        json!({ "version": 1, "children": [
            { "use": "x-filters", "key": "0", "props": { "filters": { "a": 1 } }, "children": [["b", 0, "<&\""]] }
        ]})
        .to_string()
        .replace("\"b\"", "\"strong\"")
        .parse::<Value>()
        .unwrap()
    );
    let fallback = view(source, &[]);
    assert_eq!(fallback["children"][0][0], "form");
    assert_eq!(fallback["children"][0][1]["key"], "0.5");
}

#[test]
fn official_components_can_be_drawn_by_the_app() {
    let kept = view("[box][field name=q label={{s}} required][/box]", &["field"]);
    assert_eq!(
        kept["children"][0][2],
        json!({ "use": "field", "props": { "name": "q", "label": "<&\"", "required": true, "type": "text" }, "attrs": { "class": "bbx-field mine" } })
    );
    let tabs = view(
        "[tabs][tab title=A][b]x[/b][/tab][tab title=B][audio src=/a][/tab][/tabs]",
        &["tabs"],
    );
    let tabs = &tabs["children"][0];
    assert_eq!(tabs["attrs"], json!({ "class": "bbx-tabs", "data-bbx-tabs": true }));
    assert_eq!(tabs["children"][1]["use"], "tab");
    assert_eq!(tabs["children"][1]["props"], json!({ "title": "B" }));
    assert_eq!(tabs["children"][1]["children"][0][0], "audio");
    let code = view("[code=bbx][b][/code]", &["code"]);
    assert_eq!(code["children"][0]["children"], json!(["[b]"]));
}

#[test]
fn nodes_have_the_key_of_their_place() {
    let data = json!({ "l": [{ "id": "a" }, { "id": "b" }] });
    let out = view_with(
        "[each {{l}} as=i][box]{{i.id}}[field name=x][/box][/each][raw]x[/raw][hr]",
        &data,
        &[],
        Links::Html,
    );
    let children = out["children"].as_array().unwrap();
    assert_eq!(children[0][1]["key"], "0:a.0");
    assert_eq!(children[1][1]["key"], "0:b.0");
    assert_eq!(children[2], "x");
    assert_eq!(children[3], json!(["hr", { "key": "2" }]));
}

#[test]
fn links_can_be_nodes() {
    let data = json!({});
    let out = view_with(
        "[p][url=/a][b]a[/b][/url] [url=\"javascript:x\"]b[/url][/p]",
        &data,
        &[],
        Links::Component,
    );
    assert_eq!(
        out["children"][0],
        json!(["p", 0, { "tag": "a", "attrs": { "href": "/a" }, "html": "<strong>a</strong>" }, " ",
            ["a", { "rel": "nofollow noopener noreferrer" }, "b"]])
    );
}

#[test]
fn data_cannot_write_nodes() {
    let data = json!({ "s": "<bbx-use 0></bbx-use>\"><script>", "f": 1 });
    let out = view_with(
        "[x-filters filters={{f}}][/x-filters][box title={{s}} class=x]{{s}}[/box]",
        &data,
        &["x-filters"],
        Links::Html,
    );
    assert_eq!(out["children"].as_array().unwrap().len(), 2);
    assert_eq!(out["children"][1][2], data["s"]);
}

#[test]
fn tables_with_nodes_have_every_part() {
    let out = view("[table][tr][td][field name=a][/td][/tr][/table]", &[]);
    let table = &out["children"][0][2];
    assert_eq!(
        (&table[0], &table[2][0], &table[2][2][0]),
        (&json!("table"), &json!("tbody"), &json!("tr"))
    );
}

#[test]
fn relative_links_have_no_rel() {
    let render = |source: &str| bbxlang_html::render(source, &Value::Null);
    for href in ["/a", "a/b:c", "?p=1", "#x"] {
        assert_eq!(
            render(&format!("[url=\"{href}\"]x[/url]")),
            format!("<a href=\"{href}\">x</a>")
        );
    }
    assert_eq!(
        render("[url=/a newtab]x[/url]"),
        "<a href=\"/a\" rel=\"noopener\" target=\"_blank\">x</a>"
    );
    for href in ["//evil.com", "https://a.b", "mailto:a@b.c"] {
        assert!(
            render(&format!("[url={href}]x[/url]")).contains("rel=\"nofollow noopener noreferrer\""),
            "{href}"
        );
    }
}
