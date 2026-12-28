//! Property tests: no input makes bbxlang panic, and formatting is stable.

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
        Just("[component name=x-y host]".to_owned()),
        Just("[each {{items}} key=id]".to_owned()),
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
        let _ = bbxlang::parse(&source);
        let _ = bbxlang::lint(&source, &bbxlang::LintOptions::default());
        let _ = bbxlang::fix(&source, &bbxlang::LintOptions::default());
        let _ = bbxlang::render_text(&source, &data);
        let _ = bbxlang::render_tree(&source, &data);
        let mut options = bbxlang::Options::default();
        options.components.insert("lib.bbx".into(), source.chars().rev().collect());
        let _ = bbxlang::check(&source, &options);
        let _ = bbxlang::render_text_with(&source, &data, &options);
        let _ = bbxlang::render_tree_with(&source, &data, &options);
        let tokens = bbxlang::tokens(&source);
        prop_assert!(tokens.windows(2).all(|w| w[0].span.end() <= w[1].span.start()));
        prop_assert!(tokens.iter().all(|t| source.is_char_boundary(t.span.start()) && source.is_char_boundary(t.span.end())));
        if let Ok(template) = bbxlang::compile(&source) {
            let _ = template.render_text(&data);
            let _ = template.render_tree(&data);
        }
    }

    #[test]
    fn arbitrary_unicode_never_panics(source in "\\PC{0,200}") {
        let _ = bbxlang::render_text(&source, &serde_json::Value::Null);
        let _ = bbxlang::tokens(&source);
        let _ = bbxlang::lint(&source, &bbxlang::LintOptions::default());
    }

    #[test]
    fn format_is_idempotent(source in markup()) {
        if let Ok(once) = bbxlang::format(&source) {
            let twice = bbxlang::format(&once);
            prop_assert!(twice.is_ok(), "formatted output does not parse: {once:?}");
            prop_assert_eq!(twice.unwrap(), once);
        }
    }
}
