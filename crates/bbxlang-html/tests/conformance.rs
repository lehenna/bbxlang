//! The cases in `conformance/`: the HTML of each, direct and compiled.
//! `BBX_UPDATE=1 cargo test --test conformance` writes what they give now.

use std::fs;

use bbxlang_html::{Options, Template, ViewOptions};

#[test]
fn html() {
    // Not in the published crate.
    let Ok(cases) = fs::read_dir("../../conformance") else {
        return;
    };
    let mut count = 0;
    for case in cases.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()) {
        let source = fs::read_to_string(case.join("sheet.bbx")).unwrap();
        let data = serde_json::from_str(&fs::read_to_string(case.join("data.json")).unwrap()).unwrap();
        // `html.options.json`: the options of the HTML, in some cases.
        let mut options: Options = fs::read_to_string(case.join("html.options.json"))
            .map(|json| serde_json::from_str(&json).unwrap())
            .unwrap_or_default();
        if let Ok(library) = fs::read_to_string(case.join("library.bbx")) {
            options.language.components.insert("library.bbx".to_owned(), library);
        }
        let html = bbxlang_html::render_with(&source, &data, &options);
        // `view.options.json`: what the app draws, in some cases.
        let keep: ViewOptions = fs::read_to_string(case.join("view.options.json"))
            .map(|json| serde_json::from_str(&json).unwrap())
            .unwrap_or_default();
        let view = bbxlang_html::render_view(&source, &data, &options, &keep);
        let view = serde_json::to_string_pretty(&view).unwrap() + "\n";
        let css = bbxlang_html::css(&source, &options);
        let css_path = case.join("page.css");
        if !css.is_empty() && std::env::var_os("BBX_UPDATE").is_some() {
            fs::write(&css_path, &css).unwrap();
        }
        assert_eq!(
            css,
            fs::read_to_string(&css_path).unwrap_or_default(),
            "{}",
            css_path.display()
        );
        let path = case.join("page.html");
        let view_path = case.join("view.json");
        if std::env::var_os("BBX_UPDATE").is_some() {
            fs::write(&path, &html).unwrap();
            fs::write(&view_path, &view).unwrap();
        }
        assert_eq!(
            view,
            fs::read_to_string(&view_path).unwrap_or_default(),
            "{}",
            view_path.display()
        );
        let expected = fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(html, expected, "{}", path.display());
        let template = Template::with_options(bbxlang::compile_lossy(&source, &options.language), &options);
        assert_eq!(template.render(&data), expected, "compiled {}", path.display());
        count += 1;
    }
    assert!(count > 3, "conformance cases not found");
}
