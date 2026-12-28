fn main() {
    let which = std::env::args().nth(1).unwrap();
    let source = "[b]".repeat(10_000) + &"[/b]".repeat(10_000);
    match which.as_str() {
        "parse" => {
            bbxlang::parse(&source);
        }
        "check" => {
            bbxlang::check(&source, &bbxlang::Options::default());
        }
        "lint" => {
            bbxlang::lint(&source, &bbxlang::LintOptions::default());
        }
        "render" => {
            bbxlang_html::render(&source, &serde_json::Value::Null);
        }
        "format" => {
            let _ = bbxlang::format(&source);
        }
        _ => {}
    }
    println!("{which} ok");
}
