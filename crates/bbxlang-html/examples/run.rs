//! `cargo run -p bbxlang-html --example run -- file.bbx [data.json]`: lint and render a file.
fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: run <file.bbx> [data.json]");
    let source = std::fs::read_to_string(&path).expect("read file");
    let data = args.next().map_or(serde_json::Value::Null, |p| {
        serde_json::from_str(&std::fs::read_to_string(p).expect("read data")).expect("valid JSON")
    });
    for diagnostic in bbxlang::lint(&source, &bbxlang::LintOptions::default()) {
        eprintln!("{path}:{diagnostic}");
    }
    println!("{}", bbxlang_html::render(&source, &data));
}
