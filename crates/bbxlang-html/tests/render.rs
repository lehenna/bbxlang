use serde_json::{Value, json};

fn html(source: &str) -> String {
    bbxlang_html::render(source, &Value::Null)
}

fn html_with(source: &str, data: &Value) -> String {
    let template = bbxlang_html::compile(source).unwrap_or_else(|error| panic!("{source}: {error}"));
    template.render(data)
}

#[test]
fn classic_bbcode() {
    assert_eq!(
        html("[b]a[/b] [i]b[/i] [u]c[/u] [s]d[/s]"),
        "<strong>a</strong> <em>b</em> <u>c</u> <s>d</s>"
    );
    assert_eq!(html("[B]upper[/B]"), "<strong>upper</strong>");
    assert_eq!(
        html("[url=https://example.com]docs[/url]"),
        "<a href=\"https://example.com\" rel=\"nofollow noopener noreferrer\">docs</a>"
    );
    assert_eq!(
        html("[url]https://example.com/a?b=c&d=e[/url]"),
        "<a href=\"https://example.com/a?b=c&amp;d=e\" rel=\"nofollow noopener noreferrer\">https://example.com/a?b=c&amp;d=e</a>"
    );
    assert_eq!(
        html("[url=http://x.com/]slash[/url]"),
        "<a href=\"http://x.com/\" rel=\"nofollow noopener noreferrer\">slash</a>"
    );
    assert_eq!(
        html("[img]/cat.png[/img]"),
        "<img src=\"/cat.png\" alt=\"\" loading=\"lazy\">"
    );
    assert_eq!(
        html("[quote=Ada Lovelace]Hi[/quote]"),
        "<blockquote class=\"bbx-quote\"><cite class=\"bbx-quote__author\">Ada Lovelace</cite>Hi</blockquote>"
    );
    assert_eq!(html("[color=red]x[/color]"), "<span style=\"color:red\">x</span>");
    assert_eq!(html("[size=5]x[/size]"), "<span style=\"font-size:x-large\">x</span>");
    assert_eq!(
        html("[list][*]one[*]two[/list]"),
        "<ul class=\"bbx-list\"><li>one</li><li>two</li></ul>"
    );
    assert_eq!(
        html("[list=1][*]one[/list]"),
        "<ol class=\"bbx-list\"><li>one</li></ol>"
    );
    assert_eq!(
        html("[code]\nlet x = [b]1[/b];\n[/code]"),
        "<pre class=\"bbx-code\"><code>let x = [b]1[/b];</code></pre>"
    );
    assert_eq!(
        html("[code=rust]fn main() {}[/code]"),
        "<pre class=\"bbx-code\"><code class=\"language-rust\">fn main() {}</code></pre>"
    );
    assert_eq!(html("[[b]] and ]] [!-- hidden --]"), "[b] and ] ");
    assert_eq!(
        html("[center]x[/center]"),
        "<div class=\"bbx-center\" style=\"text-align:center\">x</div>"
    );
    assert_eq!(html("[hr]"), "<hr>");
}

#[test]
fn unknown_tags_are_shown_as_text() {
    assert_eq!(html("[foo=1]x[/foo]"), "[foo=1]x[/foo]");
    assert_eq!(html("array[0] and a [ lone bracket"), "array[0] and a [ lone bracket");
}

#[test]
fn broken_markup_still_renders() {
    assert_eq!(html("[b]never closed"), "<strong>never closed</strong>");
    assert_eq!(html("[b][i]x[/b]"), "<strong><em>x</em></strong>");
    assert_eq!(html("stray [/b] close"), "stray [/b] close");
}

#[test]
fn values() {
    let data = json!({ "user": { "name": "Ada <3", "tags": ["a", "b"], "age": 36 } });
    assert_eq!(html_with("Hi {{user.name}}!", &data), "Hi Ada &lt;3!");
    assert_eq!(
        html_with("{{user.tags}} / {{user.tags.length}} / {{user.missing}}", &data),
        "a, b / 2 / "
    );
    assert_eq!(
        html_with("[card title=\"Hi {{user.name}}\"]x[/card]", &data),
        "<article class=\"bbx-card\"><header class=\"bbx-card__header\"><h3 class=\"bbx-card__title\">Hi Ada &lt;3</h3></header><div class=\"bbx-card__body\">x</div></article>"
    );
    assert_eq!(html_with("{{user.nick || \"anon\"}}", &data), "anon");
}

#[test]
fn conditions() {
    let source = "[if {{n > 1}}]many[elseif {{n == 1}}]one[else]none[/if]";
    assert_eq!(html_with(source, &json!({ "n": 5 })), "many");
    assert_eq!(html_with(source, &json!({ "n": 1 })), "one");
    assert_eq!(html_with(source, &json!({ "n": 0 })), "none");
    assert_eq!(html_with("[if {{!user.admin}}]guest[/if]", &json!({})), "guest");
}

#[test]
fn loops() {
    let source = "[each {{items}} as=p][b]{{index}}:{{p.name}}[/b] [empty]nothing[/each]";
    let data = json!({ "items": [{ "name": "A" }, { "name": "B" }] });
    assert_eq!(html_with(source, &data), "<strong>0:A</strong> <strong>1:B</strong> ");
    assert_eq!(html_with(source, &json!({ "items": [] })), "nothing");
    assert_eq!(html_with(source, &json!({})), "nothing");
    let nested = "[each {{rows}} as=row][each {{row}} as=cell]{{cell}}[/each];[/each]";
    assert_eq!(html_with(nested, &json!({ "rows": [[1, 2], [3]] })), "12;3;");
}

#[test]
fn components() {
    assert_eq!(
        html("[alert type=warning title=Careful]Body[/alert]"),
        "<div class=\"bbx-alert bbx-alert--warning\" role=\"alert\"><strong class=\"bbx-alert__title\">Careful</strong><div class=\"bbx-alert__body\">Body</div></div>"
    );
    assert_eq!(
        html("[grid cols=3 gap=md]x[/grid]"),
        "<div class=\"bbx-grid\" style=\"--bbx-cols:3;gap:var(--bbx-space-md)\">x</div>"
    );
    assert_eq!(
        html("[badge=success]New[/badge]"),
        "<span class=\"bbx-badge bbx-badge--success\">New</span>"
    );
    assert_eq!(
        html("[youtube]https://youtu.be/dQw4w9WgXcQ[/youtube]"),
        "<div class=\"bbx-embed\"><iframe src=\"https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ\" title=\"YouTube video\" loading=\"lazy\" allow=\"accelerometer; encrypted-media; gyroscope; picture-in-picture; fullscreen\" allowfullscreen referrerpolicy=\"strict-origin-when-cross-origin\"></iframe></div>"
    );
    let tabs = html("[tabs][tab=One]1[/tab][tab title=Two]2[/tab][/tabs]");
    assert!(tabs.contains("data-bbx-tab=\"0\">One</button>"), "{tabs}");
    assert!(tabs.contains("data-bbx-panel=\"1\" hidden>2</div>"), "{tabs}");
    assert_eq!(
        html("[b class=\"x y\" color=primary]z[/b]"),
        "<strong class=\"x y\" style=\"color:var(--bbx-primary)\">z</strong>"
    );
}

#[test]
fn actions_and_forms() {
    let data = json!({ "p": { "id": 7, "name": "Pen" } });
    assert_eq!(
        html_with("[button action=cart.add value={{p.id}}]Add[/button]", &data),
        "<button class=\"bbx-button bbx-button--primary\" type=\"button\" data-bbx-action=\"cart.add\" data-bbx-value=\"7\">Add</button>"
    );
    assert_eq!(
        html_with("[button action=open value={{p}}]x[/button]", &data),
        "<button class=\"bbx-button bbx-button--primary\" type=\"button\" data-bbx-action=\"open\" data-bbx-value=\"{&quot;id&quot;:7,&quot;name&quot;:&quot;Pen&quot;}\">x</button>"
    );
    assert_eq!(
        html("[button action=go value=12]x[/button][button action=go value=\"12\"]y[/button]")
            .matches("data-bbx-value=")
            .collect::<Vec<_>>()
            .len(),
        2
    );
    assert!(html("[button action=go value=12]x[/button]").contains("data-bbx-value=\"12\""));
    assert!(html("[button action=go value=\"12\"]x[/button]").contains("data-bbx-value=\"&quot;12&quot;\""));
    assert_eq!(
        html(
            "[form action=profile.save][field name=email type=email label=Email required][button]Save[/button][/form]"
        ),
        "<form class=\"bbx-form\" data-bbx-action=\"profile.save\"><label class=\"bbx-field\"><span class=\"bbx-field__label\">Email</span><input type=\"email\" name=\"email\" required></label><button class=\"bbx-button bbx-button--primary\" type=\"submit\">Save</button></form>"
    );
    let select = html_with(
        "[field name=c type=select options={{colors}} value=green]",
        &json!({ "colors": ["red", { "value": "green", "label": "Green!" }] }),
    );
    assert!(
        select.contains("<option value=\"red\">red</option><option value=\"green\" selected>Green!</option>"),
        "{select}"
    );
    let radio = html("[field name=size type=radio options=\"S, M\" label=Size]");
    assert!(
        radio.contains("<input type=\"radio\" name=\"size\" value=\"S\"> S</label>"),
        "{radio}"
    );
}

#[test]
fn plain_text() {
    let text = bbxlang::render_text(
        "[h1]Title[/h1]\nHello [b]{{name}}[/b]\n[list][*]one[*]two[/list][img alt=cat src=/c.png]",
        &json!({ "name": "Ada" }),
    );
    assert_eq!(text, "Title\nHello Ada\n- one\n- two\ncat");
}

#[test]
fn compile_reports_errors() {
    let error = bbxlang_html::compile("[b]x").unwrap_err();
    assert_eq!(error.diagnostics[0].code, "BBX104");
    // Semantic errors need the `check` feature of `bbxlang`, which its tests
    // always have; the npm tests cover a build without it.
    let error = bbxlang_html::compile("[card titel=x]y[/card]").unwrap_err();
    assert_eq!(error.diagnostics[0].code, "BBX202");
    assert_eq!(error.diagnostics[0].hint.as_deref(), Some("did you mean `title`?"));
    let template = bbxlang_html::compile("[crad]x[/crad]").unwrap();
    assert_eq!(template.diagnostics()[0].hint.as_deref(), Some("did you mean `card`?"));
}

#[test]
fn template_renders_many_times() {
    let template = bbxlang_html::compile("{{n}}").unwrap();
    let out: Vec<String> = (0..3).map(|n| template.render(&json!({ "n": n }))).collect();
    assert_eq!(out, ["0", "1", "2"]);
}

#[test]
fn newlines_are_line_breaks_except_around_blocks() {
    // Classic BBCode: a newline in text is a line break.
    assert_eq!(html("one\ntwo\n\nthree"), "one<br>\ntwo<br>\n<br>\nthree");
    assert_eq!(html("[b]a[/b]\n[i]b[/i]"), "<strong>a</strong><br>\n<em>b</em>");
    // Newlines next to blocks are layout: indented templates add no breaks.
    assert_eq!(
        html("[h1]Title[/h1]\nText\n[quote]\n  Quoted\n[/quote]\n"),
        "<h1>Title</h1>Text<blockquote class=\"bbx-quote\">Quoted</blockquote>"
    );
    assert_eq!(
        html("[list]\n  [*] a\n  [*] b\n[/list]"),
        "<ul class=\"bbx-list\"><li> a</li><li> b</li></ul>"
    );
    // Next to [if]/[each] a newline is a space.
    assert_eq!(
        html_with("Hi\n[if {{x}}]\n  you\n[/if]\n!", &json!({ "x": true })),
        "Hi you !"
    );
}

#[test]
fn flags_after_a_bare_default() {
    assert_eq!(
        html("[url=https://example.com newtab]x[/url]"),
        r#"<a href="https://example.com" rel="nofollow noopener noreferrer" target="_blank">x</a>"#
    );
    // Words that are not flags of the tag stay in the default value.
    assert!(html("[quote=Ada Lovelace]hi[/quote]").contains("Ada Lovelace"));
    assert!(html("[details=More info open]x[/details]").contains("<details class=\"bbx-details\" open>"));
}

#[test]
fn bbx_code_blocks_are_highlighted() {
    assert_eq!(
        html("[code=bbx][b]{{x}}[/b][/code]"),
        "<pre class=\"bbx-code\"><code class=\"language-bbx\">\
         <span class=\"bbx-hl-punctuation\">[</span><span class=\"bbx-hl-tag\">b</span><span class=\"bbx-hl-punctuation\">]</span>\
         <span class=\"bbx-hl-delimiter\">{{</span><span class=\"bbx-hl-variable\">x</span><span class=\"bbx-hl-delimiter\">}}</span>\
         <span class=\"bbx-hl-punctuation\">[/</span><span class=\"bbx-hl-tag\">b</span><span class=\"bbx-hl-punctuation\">]</span>\
         </code></pre>"
    );
    assert_eq!(
        html("[code=js]<b>[/code]"),
        "<pre class=\"bbx-code\"><code class=\"language-js\">&lt;b&gt;</code></pre>"
    );
}

#[test]
fn host_classes_are_added_to_slots() {
    let options = bbxlang_html::Options {
        classes: bbxlang_html::Classes::new([
            ("card", "ot-card"),
            ("card__title", "ot-card__title"),
            ("button", "ot-button"),
            ("button--primary", "ot-button--primary"),
            ("alert--warning", "ot-alert--warning"),
        ]),
        ..Default::default()
    };
    let source = "[card title={{t}}]x[/card][button action=go]Go[/button][alert type={{k}}]y[/alert]";
    let data = json!({ "t": "Hi", "k": "warning" });
    let html = bbxlang_html::render_with(source, &data, &options);
    assert!(html.contains(r#"<article class="bbx-card ot-card">"#), "{html}");
    assert!(
        html.contains(r#"<h3 class="bbx-card__title ot-card__title">Hi</h3>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"class="bbx-button ot-button bbx-button--primary ot-button--primary""#),
        "{html}"
    );
    assert!(
        html.contains(r#"class="bbx-alert bbx-alert--warning ot-alert--warning""#),
        "{html}"
    );
    // Compiled templates add them too.
    let template = bbxlang_html::compile_with(source, &options).unwrap();
    assert_eq!(template.render(&data), html);
    // Without classes, nothing changes.
    assert!(!bbxlang_html::render(source, &data).contains("ot-"));
}

#[test]
fn formatting_never_changes_the_html() {
    let mut count = 0;
    for entry in std::fs::read_dir("../../examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "bbx") {
            let source = std::fs::read_to_string(&path).unwrap();
            let formatted = bbxlang::format(&source).unwrap();
            let normalize = |s: &str| s.split_whitespace().collect::<String>();
            assert_eq!(
                normalize(&bbxlang_html::render(&source, &json!({}))),
                normalize(&bbxlang_html::render(&formatted, &json!({}))),
                "{}",
                path.display()
            );
            count += 1;
        }
    }
    assert!(count > 2, "examples not found");
}

#[test]
fn buttons_can_be_links() {
    assert_eq!(
        html("[button href=/start variant=ghost]Start[/button]"),
        "<a class=\"bbx-button bbx-button--ghost\" href=\"/start\">Start</a>"
    );
    assert_eq!(
        html("[button href=https://example.com newtab]Out[/button]"),
        "<a class=\"bbx-button bbx-button--primary\" href=\"https://example.com\" rel=\"nofollow noopener noreferrer\" target=\"_blank\">Out</a>"
    );
    // Without a safe link it does nothing: least of all, send the form around it.
    assert_eq!(
        html("[button href=javascript:alert(1)]x[/button]"),
        "<button class=\"bbx-button bbx-button--primary\" type=\"button\">x</button>"
    );
    assert_eq!(
        bbxlang::render_text("[button href=/start]Start[/button]", &Value::Null),
        "Start (/start)"
    );
}

#[test]
fn parts_of_a_page() {
    assert_eq!(
        html(
            "[header]\n[nav label=Main][url=/a]a[/url][/nav]\n[/header]\n[section][h2]b[/h2][/section]\n[footer]c[/footer]"
        ),
        "<header><nav aria-label=\"Main\"><a href=\"/a\">a</a></nav></header><section><h2>b</h2></section><footer>c</footer>"
    );
}
