//! A renderer from scratch: the view tree → Markdown. `docs/renderers.md` explains it.
//!
//! ```sh
//! cargo run -p bbxlang --example markdown -- sheet.bbx data.json
//! ```

use bbxlang::{Children, Element, Node};

fn main() {
    let mut args = std::env::args().skip(1);
    let read = |path: String| std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let source = args
        .next()
        .map_or_else(|| include_str!("markdown.bbx").to_owned(), read);
    let data = args
        .next()
        .map_or_else(|| r#"{"user":"Ada","items":["Tea","*Coffee*"]}"#.to_owned(), read);
    let data = serde_json::from_str(&data).expect("the data is JSON");

    let template = bbxlang::compile(&source).unwrap_or_else(|error| panic!("{error}"));
    let mut out = String::new();
    nodes(template.render_tree(&data).children(), &mut out);
    println!("{}", out.trim());
}

fn nodes(children: Children, out: &mut String) {
    for node in children {
        match node {
            Node::Text(text) => escape(text, out),
            Node::Break => out.push_str("  \n"),
            Node::Element(it) => element(&it, out),
            // Hosts, and the kinds of nodes that may come: what they contain.
            other => nodes(other.children(), out),
        }
    }
}

fn element(it: &Element, out: &mut String) {
    match it.name {
        "b" => wrap(it, "**", "**", out),
        "i" => wrap(it, "*", "*", out),
        // Props are valid or missing: a link to `javascript:` has no `href`.
        "url" => match it.text("href") {
            Some(href) => wrap(it, "[", &format!("](<{href}>)"), out),
            None => nodes(it.children(), out),
        },
        "img" => {
            if let Some(src) = it.text("src") {
                out.push_str("![");
                escape(it.text("alt").unwrap_or_default(), out);
                out.push_str("](<");
                out.push_str(src);
                out.push_str(">)");
            }
        }
        "h1" | "h2" | "h3" => block(
            it,
            &format!("{} ", "#".repeat(usize::from(it.name.as_bytes()[1] - b'0'))),
            out,
        ),
        "*" => {
            gap(out, 1);
            out.push_str("- ");
            nodes(it.children(), out);
        }
        // What has a title still shows it, even without a look of its own.
        "card" | "alert" | "details" => {
            if let Some(title) = it.text("title") {
                gap(out, 2);
                out.push_str("**");
                escape(title, out);
                out.push_str("**");
            }
            block(it, "", out);
        }
        // What this renderer does not know: its content, apart if it is a block.
        _ if it.component().block => block(it, "", out),
        _ => nodes(it.children(), out),
    }
}

fn wrap(it: &Element, before: &str, after: &str, out: &mut String) {
    out.push_str(before);
    nodes(it.children(), out);
    out.push_str(after);
}

fn block(it: &Element, before: &str, out: &mut String) {
    gap(out, 2);
    wrap(it, before, "", out);
    gap(out, 2);
}

/// At least `lines` newlines at the end, unless it is the start.
fn gap(out: &mut String, lines: usize) {
    while !out.is_empty() && !out.ends_with(&"\n\n"[..lines]) {
        out.push('\n');
    }
}

/// Text is not escaped in the tree: each format knows what is special in it.
fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#') {
            out.push('\\');
        }
        out.push(c);
    }
}
