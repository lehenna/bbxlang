//! The cases in `conformance/`: the view tree and the text of each.
//! `BBX_UPDATE=1 cargo test --test conformance` writes what they give now.

use std::fs;
use std::path::Path;

use bbxlang::Options;

#[test]
fn trees_and_texts() {
    // Not in the published crate.
    let Ok(cases) = fs::read_dir("../../conformance") else {
        return;
    };
    let mut count = 0;
    for case in cases.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()) {
        let source = fs::read_to_string(case.join("sheet.bbx")).unwrap();
        let data = serde_json::from_str(&fs::read_to_string(case.join("data.json")).unwrap()).unwrap();
        let mut options = Options::default();
        if let Ok(library) = fs::read_to_string(case.join("library.bbx")) {
            options.components.insert("library.bbx".to_owned(), library);
        }
        let template = bbxlang::compile_lossy(&source, &options);
        let tree = serde_json::to_string_pretty(&template.render_tree(&data)).unwrap();
        expect(&case.join("tree.json"), &(tree + "\n"));
        expect(&case.join("text.txt"), &template.render_text(&data));
        count += 1;
    }
    assert!(count > 3, "conformance cases not found");
}

fn expect(path: &Path, actual: &str) {
    if std::env::var_os("BBX_UPDATE").is_some() {
        fs::write(path, actual).unwrap();
    }
    let expected = fs::read_to_string(path).unwrap_or_default();
    assert_eq!(actual, expected, "{}", path.display());
}
