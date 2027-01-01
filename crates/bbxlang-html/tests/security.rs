//! Rendering untrusted documents and data must never produce active HTML.

use serde_json::{Value, json};

fn html(source: &str) -> String {
    bbxlang_html::render(source, &Value::Null)
}

fn html_with(source: &str, data: &Value) -> String {
    bbxlang_html::render(source, data)
}

/// Real tags (text `<` is always escaped) carry no event handlers or scripts.
fn assert_inert(output: &str) {
    for tag in output.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or_default().to_ascii_lowercase();
        assert!(!tag.starts_with("script"), "script tag in {output}");
        for attr in tag.split_whitespace().skip(1) {
            assert!(!attr.starts_with("on"), "event handler `{attr}` in {output}");
        }
        assert!(
            !tag.contains("javascript:") && !tag.contains("vbscript:"),
            "script URL in {output}"
        );
        assert!(!tag.contains("data:text"), "data URL in {output}");
    }
}

#[test]
fn text_is_escaped() {
    assert_eq!(
        html("<script>alert(1)</script>"),
        "&lt;script&gt;alert(1)&lt;/script&gt;"
    );
    let data = json!({ "x": "<img src=x onerror=alert(1)>" });
    assert_eq!(html_with("{{x}}", &data), "&lt;img src=x onerror=alert(1)&gt;");
    assert_inert(&html_with("[b title={{x}}]{{x}}[/b]", &data));
}

#[test]
fn attribute_values_are_escaped() {
    let data = json!({ "x": "\" onmouseover=\"alert(1)" });
    let out = html_with(
        "[card title={{x}}]a[/card][button action=a value={{x}}]b[/button]",
        &data,
    );
    assert!(!out.contains("\" onmouseover"), "{out}");
    let out = html("[quote=\"\\\" onclick=\\\"x\"]a[/quote]");
    assert_inert(&out);
}

#[test]
fn dangerous_urls_are_dropped() {
    for url in [
        "javascript:alert(1)",
        "JAVASCRIPT:alert(1)",
        " javascript:alert(1)",
        "java\tscript:alert(1)",
        "vbscript:msgbox",
        "data:text/html;base64,PHNjcmlwdD4=",
    ] {
        let data = json!({ "u": url });
        assert_inert(&html(&format!("[url={url}]x[/url][img]{url}[/img]")));
        assert_inert(&html_with("[url={{u}}]x[/url][img src={{u}}][video src={{u}}]", &data));
    }
    assert!(html("[url]javascript:alert(1)[/url]").starts_with("<a rel="));
}

#[test]
fn styles_cannot_break_out() {
    for value in [
        "red;background:url(javascript:x)",
        "expression(alert(1))",
        "red\" onclick=\"x",
        "}body{display:none",
    ] {
        let data = json!({ "c": value });
        let out = html_with(
            "[color={{c}}]a[/color][b bg={{c}}]b[/b][box pad={{c}} width={{c}}]c[/box]",
            &data,
        );
        assert!(!out.contains("style="), "{value} → {out}");
        let escaped = value.replace('"', "\\\"");
        let out = html(&format!("[color=\"{escaped}\"]a[/color]"));
        assert!(!out.contains("style="), "{value} → {out}");
    }
}

#[test]
fn classes_and_ids_are_validated() {
    let data = json!({ "c": "x\" onclick=\"y", "t": "danger" });
    let out = html_with("[b class={{c}} id={{c}}]a[/b][alert type={{t}}]x[/alert]", &data);
    assert!(!out.contains("onclick=\"y"), "{out}");
    assert!(
        out.contains("class=\"bbx-alert bbx-alert--info\"") && !out.contains("danger"),
        "unknown enum values fall back to the default: {out}"
    );
}

#[test]
fn youtube_only_embeds_youtube() {
    assert_eq!(html("[youtube]https://evil.com/xxxxxxxxxxx[/youtube]"), "");
    let out = html_with("[youtube id={{v}}]", &json!({ "v": "\"><script>" }));
    assert!(!out.contains("<script"), "{out}");
}

#[test]
fn big_lists_are_capped() {
    let items: Vec<u32> = (0..20_000).collect();
    let out = html_with("[each {{items}}]x[/each]", &json!({ "items": items }));
    assert_eq!(out.len(), 10_000);
}

#[test]
fn deep_nesting_is_bounded() {
    let source = "[b]".repeat(10_000) + &"[/b]".repeat(10_000);
    let parsed = bbxlang::parse(&source);
    assert!(parsed.diagnostics.iter().any(|d| d.code == "BBX110"));
    let _ = bbxlang_html::render(&source, &Value::Null);
}

/// Components that each use the next twice double the output per level: a
/// render stops expanding at a fixed budget, so a small document stays small.
#[test]
fn component_bombs_are_bounded() {
    let bomb = |levels: usize, body: &str, leaf: &str, given: &str| {
        use std::fmt::Write;
        let mut source = String::new();
        for i in 0..levels {
            let body = body.replace("NEXT", &format!("c-{}", i + 1));
            let _ = write!(source, "[component name=c-{i}]{body}[/component]");
        }
        let _ = write!(
            source,
            "[component name=c-{levels}]{leaf}[/component][c-0]{given}[/c-0]"
        );
        source
    };
    for source in [
        bomb(30, "[NEXT][NEXT]", "ha", ""),
        bomb(30, "[NEXT][slot][slot][/NEXT]", "[slot]", "x"),
    ] {
        let started = std::time::Instant::now();
        let html = html(&source);
        let text = bbxlang::render_text(&source, &Value::Null);
        let tree = serde_json::to_string(&bbxlang::render_tree(&source, &Value::Null)).unwrap();
        let template = bbxlang::compile_lossy(&source, &bbxlang::Options::default());
        let compiled = bbxlang_html::Template::new(template, bbxlang_html::Classes::default()).render(&Value::Null);
        for output in [&html, &text, &tree, &compiled] {
            assert!(
                output.len() < 64 << 20,
                "{} bytes from {} bytes",
                output.len(),
                source.len()
            );
        }
        assert!(started.elapsed().as_secs() < 20, "took {:?}", started.elapsed());
        let diagnostics = bbxlang::check(&source, &bbxlang::Options::default());
        assert!(diagnostics.iter().any(|d| d.code == "BBX305"), "{diagnostics:?}");
    }
    // A slot nested in uses of one component that shows it twice.
    let mut nested = "x".to_owned();
    for _ in 0..40 {
        nested = format!("[x-two]{nested}[/x-two]");
    }
    let source = format!("[component name=x-two][slot][slot][/component]{nested}");
    assert!(html(&source).len() < 64 << 20);
}

#[test]
fn host_classes_are_inert() {
    let options = bbxlang_html::Options {
        classes: bbxlang_html::Classes::new([("button", "a\" onclick=\"x"), ("alert", "<script>"), ("card", "ok")]),
        ..Default::default()
    };
    let out = bbxlang_html::render_with(
        "[button]x[/button][alert]y[/alert][card]z[/card]",
        &Value::Null,
        &options,
    );
    assert_inert(&out);
    assert!(out.contains("class=\"bbx-card ok\""), "{out}");
}

#[test]
fn user_component_props_are_validated() {
    let library =
        "[component name=x-link][prop name=href type=url][prop name=label][url={{href}}]{{label}}[/url][/component]";
    let mut options = bbxlang_html::Options::default();
    options.language.components.insert("lib.bbx".into(), library.into());
    let data = json!({ "u": "javascript:alert(1)", "t": "<img src=x onerror=alert(1)>" });
    for source in [
        "[x-link href=\"javascript:alert(1)\" label=hi]",
        "[x-link href={{u}} label={{t}}]",
    ] {
        let out = bbxlang_html::render_with(source, &data, &options);
        assert_inert(&out);
        assert!(!out.contains("href="), "{out}");
    }
}

#[test]
fn styles_of_a_document_stay_in_it() {
    let source = "[style]
a { position: absolute; top: 0; transform: scale(99); z-index: 9; margin: -99px; box-shadow: 0 0 0 999px red; color: red; }
bbx-card { color: red; }
[/style][box style=\"a {{x}} bbx-card\"]x[/box]";
    let options = bbxlang_html::Options::default();
    let css = bbxlang_html::css(source, &options);
    for bad in [
        "absolute",
        "top:",
        "transform",
        "z-index",
        "margin",
        "shadow",
        ".bbx-card{",
    ] {
        assert!(!css.contains(bad), "{bad}: {css}");
    }
    assert!(css.contains("color:#ff0000"), "{css}");
    // A name from the data is one of the styles, or nothing.
    for name in ["\" onclick=\"x", "bbx-modal", "a\"><script>", "{{x}}", "a a a a a a"] {
        let out = bbxlang_html::render(source, &json!({ "x": name }));
        assert_inert(&out);
        assert!(!out.contains("bbx-modal") && !out.contains("onclick"), "{out}");
    }
}

/// Every attribute of every component that is a link, whoever adds the next one.
#[test]
fn links_of_the_site_are_paths_everywhere() {
    use bbxlang::catalog::COMPONENTS;
    use bbxlang_html::{Links, Options, ViewOptions};

    let options = Options {
        origin: Some("https://site.com/es".to_owned()),
        ..Options::default()
    };
    let mut links = 0;
    for component in COMPONENTS {
        let rows = component.name == "standings";
        for attr in component.attrs.iter().filter(|attr| {
            matches!(attr.name, "href" | "prev" | "next" | "back" | "a-href" | "b-href") || rows && attr.name == "rows"
        }) {
            links += 1;
            let page = if component.name == "pagination" {
                "?p={page}"
            } else {
                ""
            };
            let document = |home: &str| {
                let data =
                    json!({ "u": format!("{home}/a{page}"), "rows": [{ "name": "x", "href": format!("{home}/a") }] });
                let value = if attr.name == "rows" { "rows" } else { "u" };
                let source = format!(
                    "[{name} {attr}={{{{{value}}}}} page=2 pages=3 title=t name=n label=l author=u clear=c a=x b=y]x[/{name}]",
                    name = component.name,
                    attr = attr.name
                );
                (source, data)
            };
            let (source, data) = document("https://site.com");
            let html = bbxlang_html::render_with(&source, &data, &options);
            let (_, path) = document("");
            assert!(html.contains("href=\"/a"), "{html}");
            assert_eq!(html, bbxlang_html::render(&source, &path), "{source}");
            let view = ViewOptions {
                links: Links::Component,
                ..ViewOptions::default()
            };
            assert_eq!(
                bbxlang_html::render_view(&source, &data, &options, &view),
                bbxlang_html::render_view(&source, &path, &Options::default(), &view),
            );
            // Drawn by the app: its props and its attributes too.
            let keep = ViewOptions {
                keep: vec![component.name.to_owned()],
                ..ViewOptions::default()
            };
            assert_eq!(
                bbxlang_html::render_view(&source, &data, &options, &keep),
                bbxlang_html::render_view(&source, &path, &Options::default(), &keep),
            );
            // Another site that starts the same stays outside, as without the option.
            for home in [
                "https://site.com.evil.com",
                "https://site.com@evil.com",
                "https://site.com/",
                "javascript:https://site.com",
            ] {
                let (source, data) = document(home);
                assert_eq!(
                    bbxlang_html::render_with(&source, &data, &options),
                    bbxlang_html::render(&source, &data),
                );
            }
        }
    }
    assert!(links >= 9, "{links} links");
}

/// The host's own texts are escaped like any value.
#[test]
fn messages_of_the_host_are_escaped() {
    let evil = "\"><script>x</script>";
    let keys = [
        "quote.wrote",
        "spoiler.title",
        "youtube.title",
        "filters.submit",
        "page-header.back-label",
        "copy.done",
        "modal.close",
    ];
    let options = bbxlang::Options {
        messages: keys.iter().map(|key| ((*key).to_owned(), evil.to_owned())).collect(),
        ..Default::default()
    };
    let source = "[quote=a]q[/quote][spoiler]s[/spoiler][youtube id=dQw4w9WgXcQ][filters][/filters]\
                  [page-header title=t back=/x][/page-header][copy]c[/copy][modal id=m][/modal]";
    let out = bbxlang_html::render_with(source, &Value::Null, &options.into());
    assert_inert(&out);
    assert!(!out.contains("<script"), "{out}");
}
