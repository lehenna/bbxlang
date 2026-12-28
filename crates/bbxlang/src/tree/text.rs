//! View tree → plain text (previews, excerpts, search, the text part of an email).

use serde_json::Value;

use super::{Children, Element, Node, Prop, Tree};
use crate::eval;

pub fn write(tree: &Tree) -> String {
    let mut out = String::new();
    nodes(tree.children(), &mut out);
    normalize(&out)
}

fn nodes(list: Children<'_, '_>, out: &mut String) {
    for node in list {
        match node {
            Node::Text(value) => out.push_str(value),
            Node::Break => out.push('\n'),
            Node::Element(element) => element_text(&element, out),
            // An expanded tree has none.
            Node::Host(host) => nodes(host.children(), out),
        }
    }
}

fn element_text(element: &Element, out: &mut String) {
    match element.name {
        "img" => {
            if let Some(alt) = element.text("alt") {
                out.push_str(alt);
            }
            return;
        }
        "field" | "video" | "audio" | "youtube" | "twitch" | "divider" | "pagination" | "avatar" => return,
        "flag" => {
            if let Some(code) = element.text("code") {
                out.push_str(code);
            }
            return;
        }
        "user" => {
            push_parts(
                out,
                &[element.text("name"), element.text("flag"), element.text("sub")],
                " ",
            );
            return;
        }
        "icon" => {
            out.push_str(element.text("label").unwrap_or_default());
            return;
        }
        "countdown" => {
            out.push_str(element.text("to").unwrap_or_default());
            return;
        }
        "rating" => {
            let of = |name: &str| element.prop(name).map(Prop::text).unwrap_or_default();
            push_parts(
                out,
                &[Some(&of("value")), Some("/"), Some(&of("max")), element.text("label")],
                " ",
            );
            return;
        }
        "logo" | "file" | "progress" => {
            line_break(out);
            let of = |name: &str| element.prop(name).map(Prop::text).unwrap_or_default();
            match element.name {
                "progress" => {
                    let amount = format!("{} / {}", of("value"), of("max"));
                    let amount = element.text("text").filter(|text| !text.is_empty()).unwrap_or(&amount);
                    push_parts(out, &[element.text("label"), Some(amount)], ": ");
                }
                _ => {
                    push_parts(out, &[element.text("name"), element.text("href")], " – ");
                }
            }
            line_break(out);
            return;
        }
        "stat" => {
            line_break(out);
            push_parts(out, &[element.text("label"), element.text("value")], ": ");
            if let Some(sub) = element.text("sub").filter(|sub| !sub.is_empty()) {
                out.push_str(" (");
                out.push_str(sub);
                out.push(')');
            }
            out.push('\n');
            nodes(element.children(), out);
            line_break(out);
            return;
        }
        "fact" => {
            line_break(out);
            push_parts(out, &[element.text("label")], "");
            out.push_str(": ");
            nodes(element.children(), out);
            line_break(out);
            return;
        }
        "item" => {
            line_break(out);
            out.push_str("- ");
            push_parts(out, &[element.text("title"), element.text("sub")], " – ");
            out.push(' ');
            nodes(element.children(), out);
            line_break(out);
            return;
        }
        "message" | "testimonial" => {
            line_break(out);
            let author = [element.text("author"), element.text("sub"), element.text("time")];
            push_parts(out, &author, " · ");
            if author.iter().flatten().any(|text| !text.is_empty()) {
                out.push_str(":\n");
            }
            nodes(element.children(), out);
            line_break(out);
            return;
        }
        "time" if !element.has_children() => {
            if let Some(at) = element.text("at") {
                out.push_str(at);
            }
            return;
        }
        "standings" | "datagrid" | "chart" => {
            line_break(out);
            data_lines(element, out);
            line_break(out);
            return;
        }
        "score" => {
            line_break(out);
            out.push_str(element.text("a").unwrap_or_default());
            out.push_str(" – ");
            out.push_str(element.text("b").unwrap_or_default());
            out.push(' ');
            nodes(element.children(), out);
            line_break(out);
            return;
        }
        "br" => {
            out.push('\n');
            return;
        }
        "hr" => {
            out.push_str("\n---\n");
            return;
        }
        "*" => {
            line_break(out);
            out.push_str("- ");
            nodes(element.children(), out);
            return;
        }
        _ => {}
    }
    let block = element.component().block;
    if block {
        line_break(out);
    }
    if matches!(element.name, "matchup" | "scoreboard") {
        if element.name == "scoreboard"
            && let Some(title) = element.text("title")
        {
            out.push_str(title);
            out.push('\n');
        }
        let score = |side: &str| element.prop(side).map(Prop::text).unwrap_or_default();
        if element.name == "matchup" {
            let number = element.text("number").filter(|number| !number.is_empty());
            let number = number.map(|number| format!("#{number}"));
            push_parts(out, &[number.as_deref(), element.text("title")], " ");
            line_break(out);
        }
        // Who is not known yet, by where it comes from.
        let side = |name: &str, from: &str| {
            element
                .text(name)
                .filter(|name| !name.is_empty())
                .or(element.text(from))
        };
        push_parts(
            out,
            &[
                side("a", "a-from"),
                Some(&score("a-score")),
                Some("–"),
                Some(&score("b-score")),
                side("b", "b-from"),
            ],
            " ",
        );
        out.push('\n');
        if element.name == "matchup" {
            push_parts(out, &[element.text("status"), element.text("time")], " · ");
            out.push('\n');
        }
    }
    if matches!(
        element.name,
        "card"
            | "alert"
            | "details"
            | "spoiler"
            | "tab"
            | "quote"
            | "media-card"
            | "round"
            | "step"
            | "modal"
            | "page-header"
            | "hero"
            | "section-header"
            | "empty-state"
            | "event"
            | "track"
            | "feature"
            | "price-card"
    ) {
        for name in ["title", "price", "author", "artist", "sub", "time"] {
            if let Some(title) = element.text(name) {
                out.push_str(title);
                out.push('\n');
            }
        }
    }
    nodes(element.children(), out);
    // A link written as `[url=href]text[/url]` keeps its target.
    if matches!(element.name, "url" | "button" | "badge")
        && let Some(href) = element.text("href")
        && super::plain(element.children()).trim() != href
    {
        out.push_str(" (");
        out.push_str(href);
        out.push(')');
    }
    if block {
        line_break(out);
    }
}

fn line_break(out: &mut String) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
}

/// Trims lines and keeps at most one blank line in a row.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            blank += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        out.push_str(line);
    }
    out
}

/// The present, non-empty parts joined by `separator`.
fn push_parts(out: &mut String, parts: &[Option<&str>], separator: &str) {
    let mut first = true;
    for part in parts.iter().flatten().filter(|part| !part.trim().is_empty()) {
        if !first {
            out.push_str(separator);
        }
        first = false;
        out.push_str(part);
    }
}

/// A data table or chart as lines: `1. Name  3  9`, `label: value`.
fn data_lines(element: &Element, out: &mut String) {
    if let Some(title) = element.text("caption").or_else(|| element.text("title")) {
        out.push_str(title);
        out.push('\n');
    }
    if element.name == "chart" {
        if let Some(Prop::Json(points)) = element.prop("data") {
            for point in points.as_array().into_iter().flatten() {
                let label = point.get("label").map(eval::text_of).unwrap_or_default();
                let value = point.get("value").map(eval::text_of).unwrap_or_default();
                push_parts(out, &[Some(&label), Some(&value)], ": ");
                out.push('\n');
            }
        }
        return;
    }
    let rows: &[Value] = match element.prop("rows") {
        Some(Prop::Json(rows)) => rows.as_array().map_or(&[], Vec::as_slice),
        _ => &[],
    };
    let keys: Vec<String> = match element.prop("columns") {
        Some(Prop::Options(columns)) => columns.iter().map(|column| column.value.to_string()).collect(),
        _ if element.name == "datagrid" => rows
            .first()
            .and_then(Value::as_object)
            .map(|row| row.keys().cloned().collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    for (i, row) in rows.iter().enumerate() {
        let mut cells: Vec<String> = Vec::new();
        if element.name == "standings" {
            let rank = row.get("rank").map(eval::text_of).filter(|rank| !rank.is_empty());
            cells.push(format!("{}.", rank.unwrap_or_else(|| (i + 1).to_string())));
            cells.push(row.get("name").map(eval::text_of).unwrap_or_default());
        }
        if element.name == "standings" {
            cells.push(row.get("badge").map(eval::text_of).unwrap_or_default());
        }
        for key in &keys {
            let value = key.split('.').try_fold(row, |value, key| value.get(key));
            cells.push(value.map(eval::text_of).unwrap_or_default());
        }
        let cells: Vec<Option<&str>> = cells.iter().map(|cell| Some(cell.as_str())).collect();
        push_parts(out, &cells, "  ");
        out.push('\n');
    }
    if rows.is_empty()
        && let Some(empty) = element.text("empty")
    {
        out.push_str(empty);
    }
}
