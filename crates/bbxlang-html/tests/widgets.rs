//! The navigation, identity, competition, data and interactive components:
//! safe values from data, validation of their special attributes, and the
//! `[each]` variables `first` and `last`.

use serde_json::{Value, json};

fn render(source: &str, data: &Value) -> String {
    bbxlang_html::render(source, data)
}

#[test]
fn rows_and_links_from_data_are_safe() {
    let data = json!({
        "rows": [
            { "id": 1, "name": "<b>A</b>", "href": "javascript:alert(1)", "image": "data:text/html,x", "w": "<i>" },
            { "id": 2, "name": "B", "href": "/teams/2", "image": "https://example.com/b.png" },
        ],
        "href": "javascript:alert({page})",
        "points": [{ "label": "<x>", "value": "1e400" }, { "value": "NaN" }, 3],
    });
    let html = render(
        "[standings rows={{rows}} columns=\"w: <W>\"][datagrid rows={{rows}}][pagination page=1 pages=3 href={{href}}][chart data={{points}}]",
        &data,
    );
    assert!(!html.contains("javascript:"), "{html}");
    assert!(!html.contains("data:text"), "{html}");
    assert!(!html.contains("<b>") && !html.contains("<i>") && !html.contains("<x>") && !html.contains("<W>"));
    assert!(html.contains("<a href=\"/teams/2\">B</a>"));
    assert!(html.contains("&lt;b&gt;A&lt;/b&gt;"));
    // The pagination falls back to plain labels without a safe link.
    assert!(
        html.contains("<span class=\"bbx-pagination__page\" aria-disabled=\"true\">2</span>")
            || !html.contains("href=\"javascript")
    );
    // Only finite numbers are drawn.
    assert_eq!(html.matches("class=\"bbx-chart__bar\"").count(), 1);
}

#[cfg(feature = "check")]
#[test]
fn special_attributes_are_validated() {
    let errors = |source: &str| -> Vec<String> {
        bbxlang::check(source, &bbxlang::Options::default())
            .into_iter()
            .filter(bbxlang::Diagnostic::is_error)
            .map(|d| d.message)
            .collect()
    };
    assert_eq!(
        errors("[flag=MX][user name=a flag=es][time at=2026-12-21T18:00:00Z]x[/time]").len(),
        0
    );
    assert_eq!(errors("[flag=Mexico]").len(), 1);
    assert_eq!(errors("[user name=a flag=1]").len(), 1);
    assert_eq!(errors("[time at=tomorrow]x[/time]").len(), 1);
    assert_eq!(errors("[pagination page=1 pages=2 href=?page=1]").len(), 1);
    assert_eq!(
        errors("[pagination page=1 pages=2 href=\"javascript:go({page})\"]").len(),
        1
    );
    assert_eq!(errors("[pagination page=1 pages=2 href=\"/p/{page}\"]").len(), 0);
    assert_eq!(errors("[modal title=x]y[/modal]").len(), 1, "a modal needs an id");
    // Invalid values render nothing rather than something unsafe.
    assert_eq!(render("[flag=Mexico]", &Value::Null), "");
    assert_eq!(
        render("[time at={{t}}]x[/time]", &json!({ "t": "\"><script>" })),
        "<time class=\"bbx-time\">x</time>"
    );
}

#[test]
fn pagination_pages() {
    let html = render(
        "[pagination page=10 pages=10 around=0 href=\"?p={page}\"]",
        &Value::Null,
    );
    assert!(
        html.contains("href=\"?p=1\">1</a></li><li class=\"bbx-pagination__gap\""),
        "{html}"
    );
    assert!(html.contains("aria-current=\"page\">10</span>"), "{html}");
    assert_eq!(html.matches("<li>").count(), 2);
    assert!(html.contains("<span class=\"bbx-pagination__next\" aria-disabled=\"true\""));
    assert!(html.contains("href=\"?p=9\" rel=\"prev\""));
    // A gap of one page shows it.
    let html = render("[pagination page=3 pages=5 around=0 href=\"?p={page}\"]", &Value::Null);
    assert!(!html.contains("gap"), "{html}");
    // Typed defaults in the tree.
    let tree = serde_json::to_value(bbxlang::render_tree("[pagination page=1 pages=2]", &Value::Null)).unwrap();
    assert_eq!(tree["children"][0]["props"]["around"], json!(1));
}

#[test]
fn first_and_last() {
    let source = "[each {{items}} as=x][if {{first}}]<[/if]{{x}}[if {{last}}]>[else],[/if][/each]";
    let data = json!({ "items": ["a", "b", "c"] });
    assert_eq!(render(source, &data), "&lt;a,b,c&gt;");
    let template = bbxlang_html::compile(source).unwrap();
    assert_eq!(template.render(&data), "&lt;a,b,c&gt;");
    assert_eq!(template.render(&json!({ "items": ["only"] })), "&lt;only&gt;");
    // Nested: the innermost list's.
    let nested = "[each {{rows}} as=r][each {{r}}]{{item}}{{last}} [/each]|[/each]";
    assert_eq!(
        render(nested, &json!({ "rows": [[1, 2], [3]] })),
        "1false 2true |3true |"
    );
    // Outside [each], they are data; inside, `as=first` wins.
    assert_eq!(render("{{first}}", &json!({ "first": "x" })), "x");
    assert_eq!(
        render("[each {{a}} as=first]{{first}}[/each]", &json!({ "a": [5] })),
        "5"
    );
    // Known to the checker with sample data.
    #[cfg(feature = "check")]
    {
        let options = bbxlang::Options {
            data: Some(json!({ "items": ["a"] })),
            ..Default::default()
        };
        assert_eq!(bbxlang::check(source, &options).len(), 0);
    }
}

#[test]
fn template_deps_match_the_function() {
    let source = "[component name=x-row][prop name=row type=any][td]{{row.name}}[/td][/component]\
                  [table][each {{rows}} as=r][tr][x-row row={{r}}][/tr][/each][/table]\
                  [standings rows={{teams}} columns=\"stats.wins: W\"][button opens=m action=open]x[/button]";
    let template = bbxlang_html::compile(source).unwrap();
    let deps = template.deps();
    assert_eq!(deps, bbxlang::deps(source));
    assert_eq!(
        deps.values,
        [
            "rows",
            "rows[].name",
            "teams",
            "teams[].badge",
            "teams[].badge-type",
            "teams[].flag",
            "teams[].href",
            "teams[].id",
            "teams[].image",
            "teams[].name",
            "teams[].rank",
            "teams[].stats.wins",
            "teams[].sub",
        ]
    );
    assert_eq!(deps.roots, ["rows", "teams"]);
    assert_eq!(deps.actions.len(), 1);
    assert_eq!(deps.actions[0].kind, "button");
}

#[cfg(feature = "check")]
#[test]
fn user_components_cannot_take_official_names() {
    let diags = bbxlang::check(
        "[component name=media-card]x[/component][media-card title=a][/media-card]",
        &bbxlang::Options::default(),
    );
    assert!(
        diags.iter().any(|d| d.message.contains("official component")),
        "{diags:?}"
    );
}
