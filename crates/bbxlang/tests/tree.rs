//! The view tree: keys and host components.

use std::collections::BTreeSet;

use bbxlang::{Children, Node, Options};
use proptest::prelude::*;
use serde_json::{Value, json};

const LIBRARY: &str = r#"[component name=x-filters host doc="Filter bar"]
  [prop name=filters type=any required]
  [prop name=q]
  [prop name=page type=int default=1]
  [prop name=help type=url]
  [form action=filter][field name=q value={{q}}][/form]
[/component]
[component name=x-player host][prop name=src type=url required][/component]
[component name=x-panel][prop name=list type=any][card][x-filters filters={{list}}][slot][/x-filters][/card][/component]"#;

fn options() -> Options {
    Options {
        components: [("host.bbx".to_owned(), LIBRARY.to_owned())].into(),
        ..Default::default()
    }
}

fn tree(source: &str, data: &Value) -> Value {
    serde_json::to_value(bbxlang::render_tree_with(source, data, &options())).unwrap()["children"].take()
}

/// Every keyed node, by its key, with the text inside.
fn keys(source: &str, data: &Value) -> Vec<(String, String)> {
    let tree = bbxlang::render_tree_with(source, data, &options());
    tree.children()
        .filter_map(|node| {
            let key = match node {
                Node::Element(element) => element.key(),
                Node::Host(host) => host.key(),
                _ => None,
            };
            Some((key?.to_owned(), bbxlang::tree::plain(node.children())))
        })
        .collect()
}

#[test]
fn static_lists_have_no_keys() {
    let out = tree("[card][b]{{x}}[/b][i]x[/i][/card]", &json!({ "x": 1 }));
    assert_eq!(out[0]["key"], Value::Null);
    assert_eq!(out[0]["children"][0]["key"], Value::Null);
}

#[test]
fn siblings_keep_their_key_when_an_if_changes() {
    let source = "[if {{a}}][b]a[/b][i]a[/i][else][u]no[/u][/if][card]c[/card]";
    let with = keys(source, &json!({ "a": true }));
    let without = keys(source, &json!({ "a": false }));
    assert_eq!(with.len(), 3);
    assert_eq!(without.len(), 2);
    assert_eq!(with.last(), without.last());
    // Another branch is another place.
    assert_ne!(with[0].0, without[0].0);
}

#[test]
fn items_keep_their_key_when_they_move() {
    let source = "[each {{items}} as=i][b]{{i.name}}[/b][/each]";
    let a = json!({ "id": 7, "name": "A" });
    let b = json!({ "id": "x.y~z", "name": "B" });
    let before = keys(source, &json!({ "items": [a, b] }));
    let mut after = keys(source, &json!({ "items": [b, a] }));
    after.reverse();
    assert_eq!(before, after);
}

#[test]
fn key_picks_the_field() {
    let source = "[each {{items}} as=i key=map.code][b]{{i.name}}[/b][/each]";
    let item = |code: &str, name: &str| json!({ "id": 1, "map": { "code": code }, "name": name });
    let before = keys(source, &json!({ "items": [item("a", "A"), item("b", "B")] }));
    let mut after = keys(source, &json!({ "items": [item("b", "B"), item("a", "A")] }));
    after.reverse();
    assert_eq!(before, after);
    assert_eq!(
        bbxlang::deps(source).values,
        ["items", "items[].map.code", "items[].name"]
    );
}

#[test]
fn repeated_and_missing_ids_still_get_their_own_key() {
    let source = "[each {{items}}][b]x[/b][/each]";
    let data =
        json!({ "items": [{ "id": 1 }, { "id": "1" }, { "id": null }, {}, "text", { "id": "#2" }, { "id": "1~~1" }] });
    let all = keys(source, &data);
    let unique: BTreeSet<&String> = all.iter().map(|(key, _)| key).collect();
    assert_eq!(all.len(), 7);
    assert_eq!(unique.len(), 7, "{all:?}");
}

#[test]
fn key_must_be_a_field_name() {
    let parsed = bbxlang::parse("[each {{items}} key={{item.id}}]x[/each]");
    assert_eq!(parsed.diagnostics[0].code, "BBX106");
}

#[test]
fn hosts_stay_in_the_tree_with_valid_props() {
    let data = json!({ "f": { "a": [1] }, "none": null, "bad": "javascript:alert(1)" });
    let out = tree(
        "[x-filters filters={{f}} q={{none}} help={{bad}}]Hi [b]{{f.a}}[/b][/x-filters]",
        &data,
    );
    assert_eq!(
        out,
        json!([{
            "type": "host", "name": "x-filters", "key": "0",
            "props": { "filters": { "a": [1] }, "page": 1 },
            "children": [
                { "type": "text", "value": "Hi " },
                { "type": "element", "name": "b", "children": [{ "type": "text", "value": "1" }] }
            ]
        }])
    );
}

#[test]
fn hosts_without_a_required_prop_show_their_content() {
    let bad = json!({ "src": "javascript:alert(1)" });
    assert_eq!(
        tree("[x-player src={{src}}]no audio[/x-player]", &bad),
        json!([{ "type": "text", "value": "no audio" }])
    );
    assert_eq!(tree("[x-filters]x[/x-filters]", &bad)[0]["name"], "form");
}

#[test]
fn hosts_inside_components_get_their_props_there() {
    let out = tree("[x-panel list={{a}}]in {{b}}[/x-panel]", &json!({ "a": 1, "b": 2 }));
    let host = &out[0]["children"][0];
    assert_eq!(host["type"], "host");
    assert_eq!(host["props"], json!({ "filters": 1, "page": 1 }));
    assert_eq!(host["children"], json!([{ "type": "text", "value": "in 2" }]));
}

#[test]
fn text_shows_the_content_of_hosts() {
    let data = json!({ "s": "/a.mp3" });
    let text = |source| bbxlang::render_text_with(source, &data, &options());
    assert_eq!(text("[x-player src={{s}}]listen[/x-player]"), "listen");
    assert_eq!(text("[x-player src={{s}}]"), "");
}

#[test]
fn documents_cannot_define_hosts_nor_replace_them() {
    let evil = json!({ "u": "javascript:alert(1)" });
    // The library's types stay, whatever the document says.
    for host in ["", " host"] {
        let source = format!(
            "[component name=x-player{host}][prop name=src type=any]mine[/component][x-player src={{{{u}}}}]safe[/x-player]"
        );
        assert_eq!(tree(&source, &evil), json!([{ "type": "text", "value": "safe" }]));
    }
    // A new one is an ordinary component.
    let source = "[component name=x-new host][prop name=u type=any][b]{{u}}[/b][/component][x-new u=1]";
    assert_eq!(tree(source, &evil)[0]["name"], "b");
}

#[test]
#[cfg(feature = "check")]
fn definitions_of_hosts_are_checked() {
    let codes = |source: &str, options: &Options| -> Vec<&'static str> {
        bbxlang::check(source, options).iter().map(|d| d.code).collect()
    };
    let none = Options::default();
    // A library, checked as a document.
    assert_eq!(codes(LIBRARY, &none), [""; 0]);
    assert_eq!(codes("x[component name=x-new host]y[/component]", &none), ["BBX306"]);
    assert_eq!(
        codes("[component name=x-player]y[/component][x-player src=/a]", &options()),
        ["BBX302"]
    );
    for name in ["children", "html", "key", "ref", "prevLabel"] {
        let source = format!("[component name=x-new host][prop name={name}][/component]");
        assert_eq!(codes(&source, &none), ["BBX301"], "{name}");
        assert_eq!(codes(&source.replace(" host", ""), &none), [""; 0], "{name}");
    }
    assert_eq!(
        codes("[component name=x-new host][x-new][/component]", &none),
        ["BBX303"]
    );
    assert_eq!(codes("[x-player]", &options()), ["BBX205"]);
    assert_eq!(codes("[x-player src=\"javascript:x\"]", &options()), ["BBX204"]);
    let sample = Options {
        data: Some(json!({ "items": [{ "code": 1 }] })),
        ..Default::default()
    };
    assert_eq!(codes("[each {{items}} key=cod]x[/each]", &sample), ["BBX209"]);
    assert_eq!(codes("[each {{items}} key=code]x[/each]", &sample), [""; 0]);
}

#[test]
fn deps_of_hosts_have_their_whole_props() {
    let deps = bbxlang::deps_with("[x-filters filters={{a.b}} q={{c}}]{{d}}[/x-filters]", &options());
    assert_eq!(deps.values, ["a.b", "c", "d"]);
    assert_eq!(deps.actions[0].name, "filter");
}

#[test]
fn components_say_which_are_hosts() {
    let template = bbxlang::compile_with("x", &options()).unwrap();
    let list = serde_json::to_value(&template.components().defs).unwrap();
    assert_eq!(list[0]["host"], true);
    assert_eq!(list[2].get("host"), None);
}

#[test]
#[cfg(feature = "fmt")]
fn format_keeps_host_and_key() {
    for source in [
        "[component name=x-a host]\n  [prop name=a]\n[/component]\n",
        "[each {{a}} as=b index=i key=c.d]x[/each]\n",
    ] {
        assert_eq!(bbxlang::format(source).unwrap(), source);
    }
}

/// In each list, every element and host has a key of its own, or none has.
fn assert_keys(children: Children<'_, '_>) -> Result<(), TestCaseError> {
    let mut seen = BTreeSet::new();
    let mut without = 0;
    for node in children {
        let key = match node {
            Node::Element(element) => element.key(),
            Node::Host(host) => host.key(),
            _ => continue,
        };
        match key {
            Some(key) => prop_assert!(seen.insert(key.to_owned()), "repeated key {key}"),
            None => without += 1,
        }
        assert_keys(node.children())?;
    }
    prop_assert!(seen.is_empty() || without == 0, "some nodes have no key");
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]

    #[test]
    fn keys_are_unique_among_siblings(pieces in prop::collection::vec(prop::sample::select(vec![
        "[b]x[/b]", "[card]", "[/card]", "[if {{t}}]", "[else]", "[/if]", "[each {{items}}]", "[each {{items}} key=k]",
        "[each {{item.sub}}]", "[empty]", "[/each]", "[foo]", "[/foo]", "text", "[x-filters filters={{t}}]", "[/x-filters]",
        "[x-panel list={{items}}]", "[/x-panel]", "[x-player src={{no}}]", "[tabs][tab title=a]", "[/tab][/tabs]", "[hr]",
    ]), 0..24)) {
        let data = json!({ "t": 1, "items": [
            { "id": "a", "k": "a.0", "sub": [1, { "id": 1 }] }, { "id": "a", "k": "a" }, { "id": "a~~1", "k": 1 }, 3, { "id": "#3" },
        ] });
        let tree = bbxlang::render_tree_with(&pieces.concat(), &data, &options());
        assert_keys(tree.children())?;
    }
}

#[test]
fn null_props_of_hosts_are_not_given() {
    let library = "[component name=x-a host][prop name=t required][prop name=n type=any default=2]no {{n}}[/component]";
    let options = Options {
        components: [("host.bbx".to_owned(), library.to_owned())].into(),
        ..Default::default()
    };
    let tree = |source| {
        serde_json::to_value(bbxlang::render_tree_with(source, &Value::Null, &options)).unwrap()["children"][0].take()
    };
    assert_eq!(tree("[x-a t={{t}}]"), json!({ "type": "text", "value": "no 2" }));
    assert_eq!(tree("[x-a t=\"\" n={{n}}]")["props"], json!({ "t": "", "n": 2 }));
}

#[test]
fn tabs_come_from_logic_and_components() {
    let names = |source: &str, data: &Value| -> Vec<String> {
        let library = "[component name=x-tab][prop name=name][tab title={{name}}][slot][/tab][/component]\
            [component name=x-tabs][tabs][slot][/tabs][/component]\
            [component name=x-host host][tab title=Host]h[/tab][/component]";
        let options = Options {
            components: [("a.bbx".to_owned(), library.to_owned())].into(),
            ..Default::default()
        };
        let tree = bbxlang::render_tree_with(source, data, &options);
        let Some(Node::Element(tabs)) = tree.children().next() else {
            panic!("no tabs in {source}")
        };
        tabs.children()
            .map(|node| match node {
                Node::Element(tab) if tab.name == "tab" => tab.text("title").unwrap_or_default().to_owned(),
                other => panic!("{other:?} in {source}"),
            })
            .collect()
    };
    let data = json!({ "yes": true, "l": [{ "n": "A" }, { "n": "B" }] });
    for (source, expected) in [
        (
            "[tabs][if {{yes}}][tab title=1]x[/tab][/if][tab title=2]y[/tab][/tabs]",
            vec!["1", "2"],
        ),
        (
            "[tabs][if {{no}}][tab title=1]x[/tab][/if][tab title=2]y[/tab][/tabs]",
            vec!["2"],
        ),
        (
            "[tabs][if {{no}}][tab title=1]x[/tab][else][tab title=3]x[/tab][/if][/tabs]",
            vec!["3"],
        ),
        (
            "[tabs][each {{l}} as=i] text {{i.n}} [b]b[/b][foo][tab title=no]x[/tab][/foo][tab title={{i.n}}][b]x[/b][/tab][/each][/tabs]",
            vec!["A", "B"],
        ),
        (
            "[tabs][each {{none}}][empty][tab title=E][/tab][/each][/tabs]",
            vec!["E"],
        ),
        ("[tabs][x-tab name=C]c[/x-tab][x-host][/tabs]", vec!["C", "Host"]),
        ("[x-tabs][if {{yes}}][tab title=S]s[/tab][/if][/x-tabs]", vec!["S"]),
        ("[tabs][box][tab title=no]x[/tab][/box][/tabs]", vec![]),
    ] {
        assert_eq!(names(source, &data), expected, "{source}");
    }
}
