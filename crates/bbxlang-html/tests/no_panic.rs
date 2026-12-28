//! Property tests: no input makes the HTML renderer panic.

use bbxlang_html::{Classes, Template};
use proptest::prelude::*;
use serde_json::json;

/// Strings made of bbx-looking pieces, to reach deep parser paths.
fn markup() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        Just("[b]".to_owned()),
        Just("[/b]".to_owned()),
        Just("[url=".to_owned()),
        Just("[img]".to_owned()),
        Just("[list][*]".to_owned()),
        Just("[if {{a}}]".to_owned()),
        Just("[else]".to_owned()),
        Just("[/if]".to_owned()),
        Just("[each {{items}} as=x]".to_owned()),
        Just("[empty]".to_owned()),
        Just("[/each]".to_owned()),
        Just("{{x.y}}".to_owned()),
        Just("{{".to_owned()),
        Just("}}".to_owned()),
        Just("[[".to_owned()),
        Just("]".to_owned()),
        Just("\"".to_owned()),
        Just("[!--".to_owned()),
        Just("[card title=\"a {{b}}\"]".to_owned()),
        Just("[code]".to_owned()),
        Just("[/code]".to_owned()),
        Just("\n".to_owned()),
        Just("[component name=x-y]".to_owned()),
        Just("[component=a-b]".to_owned()),
        Just("[/component]".to_owned()),
        Just("[prop name=p]".to_owned()),
        Just("[prop name=q type=enum values=\"s, m\" default=s]".to_owned()),
        Just("[slot]".to_owned()),
        Just("[/slot]".to_owned()),
        Just("[x-y p={{x}}]".to_owned()),
        Just("[/x-y]".to_owned()),
        Just("[a-b]".to_owned()),
        Just("[/a-b]".to_owned()),
        Just("[style] a { gap: md; } a:hover { color: red / 5%; }".to_owned()),
        Just("[style]".to_owned()),
        Just("[/style]".to_owned()),
        Just("[box style=\"a {{x.y}} a\"]".to_owned()),
        Just("@media (max-width: sm) {".to_owned()),
        Just("a, b { flex: 1 1 9e9px; margin: -1px auto;".to_owned()),
        Just("grid-template-columns: repeat(auto-fill, minmax(1rem, 1fr));".to_owned()),
        Just("/*".to_owned()),
        Just("{{p}}".to_owned()),
        "[a-z =/\\]\\[{}\"]{0,6}".prop_map(|s| s),
        any::<char>().prop_map(String::from),
    ];
    prop::collection::vec(piece, 0..40).prop_map(|pieces| pieces.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn never_panics(source in markup()) {
        let data = json!({ "a": true, "items": [1, 2], "x": { "y": "<z>" } });
        let _ = bbxlang_html::render(&source, &data);
        let _ = bbxlang_html::highlight(&source);
        let _ = bbxlang_html::css(&source, &bbxlang_html::Options::default());
        let mut options = bbxlang_html::Options::default();
        options.language.components.insert("lib.bbx".into(), source.chars().rev().collect());
        let _ = bbxlang_html::render_with(&source, &data, &options);
        let template = bbxlang::compile_lossy(&source, &options.language);
        let _ = Template::new(template, Classes::default()).render(&data);
        let view = bbxlang_html::ViewOptions { keep: vec!["x-y".into(), "card".into(), "code".into()], ..Default::default() };
        let _ = bbxlang_html::render_view(&source, &data, &options, &view).to_html();
        if let Ok(template) = bbxlang_html::compile(&source) {
            let _ = template.render(&data);
        }
    }

    #[test]
    fn arbitrary_unicode_never_panics(source in "\\PC{0,200}") {
        let _ = bbxlang_html::render(&source, &serde_json::Value::Null);
        let _ = bbxlang_html::highlight(&source);
    }

    #[test]
    fn rendered_text_has_no_raw_brackets_from_data(value in "\\PC{0,40}") {
        let html = bbxlang_html::render("{{v}}", &json!({ "v": value }));
        prop_assert!(!html.contains('<') && !html.contains('"'));
    }
}
