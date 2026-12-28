//! `[bracket]`: each match in its place, and the lines between them.

use std::fmt::Write;

use bbxlang::Element;
use bbxlang::tree::bracket::{TITLE, in_round, layout, rounds};

use crate::css;

use super::blocks::{decimal, filled, open_tag};
use super::{Html, Tag, close_static, node};
use crate::escape::escape_into;

/// Width of a column, and of a match in it: the rest is for the lines.
const COLUMN: f64 = 100.0;
const MATCH: f64 = 84.0;

/// ` style="--bbx-x:…;--bbx-y:…"`: a place, in columns and rows.
fn place(x: f64, y: f64, out: &mut Html<'_>) {
    let _ = write!(out.out, " style=\"--bbx-x:{};--bbx-y:{}\"", decimal(x), decimal(y));
}

/// The whole of a `[bracket]` that has rounds.
#[inline(never)]
pub(super) fn bracket(element: &Element, out: &mut Html<'_>) {
    let layout = layout(element);
    let mut tag = Tag::new("div");
    tag.class("bbx-bracket")
        .style("--bbx-cols", decimal(layout.columns))
        .style("--bbx-rows", decimal(layout.rows))
        .style_from("--bbx-bracket-row", element, "row", css::length);
    tag.common(element).open(out);
    open_tag("div", &["bracket__board"], out);
    if !layout.lines.is_empty() {
        out.push_str("<svg");
        out.class_attr("bracket__lines");
        let _ = write!(
            out.out,
            " viewBox=\"0 0 {} {}\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path d=\"",
            decimal(layout.columns * COLUMN - (COLUMN - MATCH)),
            decimal(layout.rows * COLUMN)
        );
        for &(from, to) in &layout.lines {
            let (from, to) = (layout.matches[from], layout.matches[to]);
            let end = to.column * COLUMN;
            let _ = write!(
                out.out,
                "M{} {}H{}V{}H{}",
                decimal(from.column * COLUMN + MATCH),
                decimal(from.row * COLUMN),
                decimal(end - (COLUMN - MATCH) / 2.0),
                decimal(to.row * COLUMN),
                decimal(end)
            );
        }
        out.push_str("\"/></svg>");
    }
    let mut places = layout.matches.iter();
    for (round, (x, y)) in rounds(element).zip(&layout.rounds) {
        let at = out.len();
        if let Some(view) = out.view.as_deref_mut() {
            view.key(at, round.key());
        }
        let close = Tag::new("section").class("bbx-bracket__round").wrap(&round, out);
        if let Some(title) = filled(&round, "title") {
            out.push_str("<h4");
            out.class_attr("bracket__title");
            place(*x, *y + TITLE / 2.0, out);
            out.push('>');
            escape_into(out, title);
            out.push_str("</h4>");
        }
        for (one, at) in in_round(&round).zip(places.by_ref()) {
            out.push_str("<div");
            out.class_attr("bracket__match");
            place(at.column, at.row, out);
            out.push('>');
            node(one, out);
            out.push_str("</div>");
        }
        close_static(close, out);
    }
    out.push_str("</div></div>");
}
