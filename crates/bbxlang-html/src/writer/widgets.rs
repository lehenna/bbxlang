//! HTML of the navigation, identity, competition, data and interactive
//! components. Same rules as the rest of [`super`]: props arrive validated,
//! every value is escaped, every class is a `bbx-*` slot.

use std::fmt::Write;

use bbxlang::tree::MAX_POINTS;
use bbxlang::value as eval;
use bbxlang::{Choice, Element, Prop, style};
use serde_json::Value;

use crate::escape::escape_into;

use super::blocks::{badge, filled, open_tag, text_tag, time};
use super::{Close, Html, Tag, css, value, write_attr};

/// Everything before the children of the components of this module; `None`
/// for any other.
pub(super) fn open(element: &Element, out: &mut Html<'_>) -> Option<Close> {
    Some(match element.name {
        "pagination" => pagination(element, out),
        "steps" => Tag::new("ol")
            .class("bbx-steps")
            .enum_class("bbx-steps--", element, "direction")
            .wrap(element, out),
        "step" => step(element, out),
        "avatar" => avatar(element, out),
        "avatar-group" => {
            Tag::new("span").class("bbx-avatar-group").common(element).open(out);
            Close::Props
        }
        "user" => user(element, out),
        "flag" => flag(element, out),
        "media-card" => media_card(element, out),
        "matchup" => matchup(element, out),
        "scoreboard" => scoreboard(element, out),
        "score" => score(element, out),
        // Without rounds: with them, see [`super::bracket`].
        "bracket" => Tag::new("div").class("bbx-bracket").wrap(element, out),
        "round" => {
            Tag::new("section")
                .class("bbx-bracket__round")
                .common(element)
                .open(out);
            text_in("h4", "bracket__title", element, "title", out);
            Close::Tag("section")
        }
        "standings" => standings(element, out),
        "datagrid" => datagrid(element, out),
        "time" => Tag::new("time")
            .class("bbx-time")
            .attr_from("datetime", element, "at")
            .attr_from("data-bbx-format", element, "format")
            .wrap(element, out),
        "chart" => chart(element, out),
        "modal" => modal(element, out),
        "copy" => {
            Tag::new("button")
                .attr("type", "button")
                .class("bbx-copy")
                .attr_from("data-bbx-copy", element, "value")
                .attr_from("data-bbx-done", element, "done")
                .attr_from("title", element, "label")
                .common(element)
                .open(out);
            out.push_str("<span");
            out.class_attr("copy__text");
            out.push('>');
            Close::Props
        }
        _ => return None,
    })
}

/// Everything after the children, for the components whose end shows props.
pub(super) fn close(element: &Element, out: &mut Html<'_>) {
    match element.name {
        "avatar-group" => {
            if let Some(more) = int(element, "more").filter(|more| *more > 0) {
                let size = format!("avatar--{}", element.text("size").unwrap_or("md"));
                out.push_str("<span");
                out.classes_attr(&["avatar", &size, "avatar-group__more"]);
                out.push_str(">+");
                eval::push_int(more, out);
                out.push_str("</span>");
            }
            out.push_str("</span>");
        }
        "score" => {
            out.push_str("</span>");
            score_value(element, "b", out);
            out.push_str("</li>");
        }
        "copy" => {
            out.push_str("</span><span");
            out.class_attr("copy__icon");
            out.push_str(" aria-hidden=\"true\"></span></button>");
        }
        _ => {}
    }
}

/// A whole-number prop (also a default written as text).
pub(super) fn int(element: &Element, name: &str) -> Option<i64> {
    match element.prop(name)? {
        Prop::Int(n) => Some(*n),
        Prop::Text(text) => text.trim().parse().ok(),
        _ => None,
    }
}

pub(super) fn number(element: &Element, name: &str) -> Option<f64> {
    match element.prop(name)? {
        Prop::Int(n) => Some(*n as f64),
        Prop::Number(n) => Some(*n),
        Prop::Text(text) => text.trim().parse().ok(),
        _ => None,
    }
}

/// `<tag class="…">text</tag>`, when the prop has a text.
fn text_in(tag: &str, slot: &str, element: &Element, prop: &str, out: &mut Html<'_>) {
    text_tag(
        tag,
        slot,
        element
            .prop(prop)
            .map(Prop::text)
            .as_deref()
            .filter(|text| !text.is_empty()),
        out,
    );
}

/// ` href="…"`: every link that is not a [`Tag`].
pub(super) fn href_attr(href: &str, out: &mut Html<'_>) {
    let href = out.writer.site.link(href);
    write_attr(out, "href", &href);
}

/// `<img class="…" src="…" alt="" loading="lazy">`: a picture next to its name.
pub(super) fn picture(slot: &str, src: &str, out: &mut Html<'_>) {
    out.push_str("<img");
    out.class_attr(slot);
    write_attr(out, "src", src);
    out.push_str(" alt=\"\" loading=\"lazy\">");
}

// ── Navigation ─────────────────────────────────────────────────────────

/// Most pages a pagination counts.
const MAX_PAGES: i64 = 1_000_000;

#[inline(never)]
fn pagination(element: &Element, out: &mut Html<'_>) -> Close {
    let pages = int(element, "pages").unwrap_or(1).clamp(1, MAX_PAGES);
    let page = int(element, "page").unwrap_or(1).clamp(1, pages);
    let around = int(element, "around").unwrap_or(1).clamp(0, 5);
    Tag::new("nav")
        .class("bbx-pagination")
        .attr_from("aria-label", element, "label")
        .common(element)
        .open(out);
    let range = range(element);
    // One page of results has nothing to turn to.
    if pages == 1 && range.is_some() {
        text_tag("span", "pagination__range", range.as_deref(), out);
        out.push_str("</nav>");
        return Close::Done;
    }
    let previous = element.text("prev").filter(|_| page > 1);
    page_link(
        element,
        out,
        Link {
            page: page - 1,
            enabled: page > 1,
            href: previous,
            slots: &["pagination__prev"],
            rel: "prev",
            label: element.text("prev-label"),
            text: "‹",
        },
    );
    out.push_str("<ol");
    out.class_attr("pagination__list");
    out.push('>');
    let mut shown: Vec<i64> = vec![1, pages];
    shown.extend((page - around).max(1)..=(page + around).min(pages));
    shown.sort_unstable();
    shown.dedup();
    // A gap of one page shows that page instead.
    let mut filled = Vec::with_capacity(shown.len() + 2);
    for (i, n) in shown.iter().enumerate() {
        if i > 0 && n - shown[i - 1] == 2 {
            filled.push(n - 1);
        }
        filled.push(*n);
    }
    let mut buffer = String::new();
    for (i, n) in filled.iter().enumerate() {
        if i > 0 && n - filled[i - 1] > 1 {
            out.push_str("<li");
            out.class_attr("pagination__gap");
            out.push_str(" aria-hidden=\"true\">…</li>");
        }
        buffer.clear();
        eval::push_int(*n, &mut buffer);
        out.push_str("<li>");
        let current = *n == page;
        page_link(
            element,
            out,
            Link {
                page: *n,
                enabled: !current,
                href: None,
                slots: if current {
                    &["pagination__page", "pagination__page--current"]
                } else {
                    &["pagination__page"]
                },
                rel: "",
                label: None,
                text: &buffer,
            },
        );
        out.push_str("</li>");
    }
    out.push_str("</ol>");
    let next = element.text("next").filter(|_| page < pages);
    page_link(
        element,
        out,
        Link {
            page: page + 1,
            enabled: page < pages,
            href: next,
            slots: &["pagination__next"],
            rel: "next",
            label: element.text("next-label"),
            text: "›",
        },
    );
    text_tag("span", "pagination__range", range.as_deref(), out);
    out.push_str("</nav>");
    Close::Done
}

/// `1–20 / 64`: which results the page has, when it is told.
fn range(element: &Element) -> Option<String> {
    let mut text = filled(element, "range").unwrap_or("{from}–{to} / {total}").to_owned();
    int(element, "total")?;
    for name in ["from", "to", "total"] {
        let place = format!("{{{name}}}");
        if text.contains(&place) {
            let mut number = String::new();
            eval::push_int(int(element, name)?, &mut number);
            text = text.replace(&place, &number);
        }
    }
    Some(text)
}

#[derive(Clone, Copy)]
struct Link<'l> {
    page: i64,
    /// `false` for the current page, and for previous/next past the ends.
    enabled: bool,
    /// The link, when given (`prev`/`next`); else built from `href`.
    href: Option<&'l str>,
    slots: &'l [&'l str],
    rel: &'static str,
    label: Option<&'l str>,
    text: &'l str,
}

/// A link to a page, a button with the action, or a plain label.
fn page_link(element: &Element, out: &mut Html<'_>, link: Link<'_>) {
    let mut number = String::new();
    eval::push_int(link.page, &mut number);
    let href = link.href.map(str::to_owned).or_else(|| {
        element
            .text("href")
            .filter(|_| link.enabled)
            .map(|href| href.replace("{page}", &number))
    });
    let action = element.text("action").filter(|_| link.enabled);
    let tag = match (&href, action) {
        (Some(_), _) if link.enabled => "a",
        (_, Some(_)) => "button",
        _ => "span",
    };
    out.push('<');
    out.push_str(tag);
    out.classes_attr(link.slots);
    match tag {
        "a" => {
            href_attr(href.as_deref().unwrap_or_default(), out);
            if !link.rel.is_empty() {
                write_attr(out, "rel", link.rel);
            }
        }
        "button" => {
            out.push_str(" type=\"button\"");
            write_attr(out, "data-bbx-action", action.unwrap_or_default());
            write_attr(out, "data-bbx-value", &number);
        }
        _ if link.slots.len() > 1 => out.push_str(" aria-current=\"page\""),
        _ if !link.enabled => out.push_str(" aria-disabled=\"true\""),
        _ => {}
    }
    if let Some(label) = link.label {
        write_attr(out, "aria-label", label);
        write_attr(out, "title", label);
    }
    out.push('>');
    escape_into(out, link.text);
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

#[inline(never)]
fn step(element: &Element, out: &mut Html<'_>) -> Close {
    let current = element.text("status") == Some("current");
    Tag::new("li")
        .class("bbx-step")
        .enum_class("bbx-step--", element, "status")
        .flag_if_attr("aria-current", "step", current)
        .common(element)
        .open(out);
    out.push_str("<span");
    out.class_attr("step__marker");
    out.push_str(" aria-hidden=\"true\"></span><div");
    out.class_attr("step__body");
    out.push('>');
    text_in("span", "step__title", element, "title", out);
    out.push_str("<div");
    out.class_attr("step__content");
    out.push('>');
    Close::Html("</div></div></li>")
}

// ── Identity ───────────────────────────────────────────────────────────

/// Up to two initials of a name: `Ada Lovelace` → `AL`.
fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// The picture of an avatar, or the initials of `name`.
pub(super) fn avatar_inner(src: Option<&str>, name: Option<&str>, alt: bool, out: &mut Html<'_>) {
    if let Some(src) = src {
        out.push_str("<img");
        out.class_attr("avatar__image");
        write_attr(out, "src", src);
        write_attr(out, "alt", if alt { name.unwrap_or_default() } else { "" });
        out.push_str(" loading=\"lazy\">");
    } else {
        out.push_str("<span");
        out.class_attr("avatar__initials");
        out.push_str(" aria-hidden=\"true\">");
        escape_into(out, &initials(name.unwrap_or_default()));
        out.push_str("</span>");
    }
}

#[inline(never)]
fn avatar(element: &Element, out: &mut Html<'_>) -> Close {
    let src = element.text("src");
    let name = element.text("name").filter(|name| !name.is_empty());
    let link = element.prop("href").is_some();
    let tag = if link { "a" } else { "span" };
    let mut open = Tag::new(tag);
    open.class("bbx-avatar")
        .enum_class("bbx-avatar--", element, "size")
        .enum_class("bbx-avatar--", element, "shape")
        .href(element, &out.writer.site);
    if src.is_none()
        && let Some(name) = name
    {
        open.attr("role", "img").attr("aria-label", name);
    }
    if let Some(name) = name {
        open.attr("title", name);
    }
    open.common(element).open(out);
    avatar_inner(src, name, true, out);
    out.push_str(if link { "</a>" } else { "</span>" });
    Close::Done
}

/// The emoji of a two-letter country code: regional indicator letters.
fn flag_emoji(code: &str) -> String {
    code.bytes()
        .filter(u8::is_ascii_alphabetic)
        .filter_map(|c| char::from_u32(0x1F1E6 + u32::from(c.to_ascii_uppercase() - b'A')))
        .collect()
}

/// `<span class="bbx-flag" role="img" …>🇲🇽</span>`.
fn flag_span(code: &str, title: &str, out: &mut Html<'_>) {
    out.push_str("<span");
    out.class_attr("flag");
    out.push_str(" role=\"img\"");
    write_attr(out, "aria-label", title);
    write_attr(out, "title", title);
    out.push('>');
    out.push_str(&flag_emoji(code));
    out.push_str("</span>");
}

#[inline(never)]
fn flag(element: &Element, out: &mut Html<'_>) -> Close {
    let Some(code) = element.text("code") else {
        return Close::Done;
    };
    let title = element.text("title").filter(|title| !title.is_empty()).unwrap_or(code);
    if let Some(src) = element.text("src") {
        Tag::new("img")
            .class("bbx-flag")
            .class("bbx-flag--image")
            .attr("src", src)
            .attr("alt", title)
            .attr("title", title)
            .attr("loading", "lazy")
            .common(element)
            .open(out);
    } else {
        Tag::new("span")
            .class("bbx-flag")
            .attr("role", "img")
            .attr("aria-label", title)
            .attr("title", title)
            .common(element)
            .open(out);
        out.push_str(&flag_emoji(code));
        out.push_str("</span>");
    }
    Close::Done
}

#[inline(never)]
fn user(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("span").class("bbx-user").common(element).open(out);
    let size = format!("avatar--{}", element.text("size").unwrap_or("sm"));
    out.push_str("<span");
    out.classes_attr(&["avatar", &size, "avatar--circle"]);
    out.push('>');
    avatar_inner(element.text("avatar"), element.text("name"), false, out);
    out.push_str("</span><span");
    out.class_attr("user__body");
    out.push('>');
    match element.text("href") {
        Some(href) => {
            out.push_str("<a");
            out.class_attr("user__name");
            href_attr(href, out);
            out.push('>');
            value(element, "name", out);
            out.push_str("</a>");
        }
        None => text_in("span", "user__name", element, "name", out),
    }
    if let Some(code) = filled(element, "flag") {
        out.push(' ');
        flag_span(code, code, out);
    }
    text_in("span", "user__sub", element, "sub", out);
    out.push_str("</span></span>");
    Close::Done
}

// ── Content ────────────────────────────────────────────────────────────

#[inline(never)]
fn media_card(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("article")
        .class("bbx-media-card")
        .enum_class("bbx-media-card--", element, "layout")
        .common(element)
        .open(out);
    let image = element.text("image");
    if image.is_some() || filled(element, "badge").is_some() {
        out.push_str("<div");
        out.class_attr("media-card__media");
        out.push('>');
        if let Some(image) = image {
            picture("media-card__image", image, out);
        }
        text_in("span", "media-card__badge", element, "badge", out);
        out.push_str("</div>");
    }
    out.push_str("<div");
    out.class_attr("media-card__body");
    out.push('>');
    if filled(element, "title").is_some() {
        out.push_str("<h3");
        out.class_attr("media-card__title");
        out.push('>');
        match element.text("href") {
            Some(href) => {
                out.push_str("<a");
                out.class_attr("media-card__link");
                href_attr(href, out);
                out.push('>');
                value(element, "title", out);
                out.push_str("</a>");
            }
            None => value(element, "title", out),
        }
        out.push_str("</h3>");
    }
    text_in("p", "media-card__sub", element, "sub", out);
    Close::Html("</div></article>")
}

// ── Competition ────────────────────────────────────────────────────────

/// `winner`, `loser` or neither, for side `side`.
fn outcome(element: &Element, side: &str) -> Option<bool> {
    element.text("winner").map(|winner| winner == side)
}

/// The props of a side of a `[matchup]`.
struct Side {
    name: &'static str,
    slot: &'static str,
    image: &'static str,
    score: &'static str,
    flag: &'static str,
    href: &'static str,
    label: &'static str,
    color: &'static str,
    from: &'static str,
}

const SIDES: [Side; 2] = [
    Side {
        name: "a",
        slot: "matchup__side--a",
        image: "a-image",
        score: "a-score",
        flag: "a-flag",
        href: "a-href",
        label: "a-label",
        color: "a-color",
        from: "a-from",
    },
    Side {
        name: "b",
        slot: "matchup__side--b",
        image: "b-image",
        score: "b-score",
        flag: "b-flag",
        href: "b-href",
        label: "b-label",
        color: "b-color",
        from: "b-from",
    },
];

#[inline(never)]
fn matchup(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("div")
        .class("bbx-matchup")
        .class_if("bbx-matchup--live", element.flag("live"))
        .class_if("bbx-matchup--lg", element.text("size") == Some("lg"))
        .common(element)
        .open(out);
    let href = element.text("href");
    // A link cannot have others in it: with those of the sides, it goes behind.
    let around = href.filter(|_| SIDES.iter().all(|side| element.text(side.href).is_none()));
    out.push_str(if around.is_some() { "<a" } else { "<div" });
    out.class_attr("matchup__sides");
    if let Some(href) = around {
        href_attr(href, out);
    }
    out.push('>');
    for side in &SIDES {
        matchup_side(element, side, out);
    }
    out.push_str(if around.is_some() { "</a>" } else { "</div>" });
    if let Some(href) = href.filter(|_| around.is_none()) {
        out.push_str("<a");
        out.class_attr("matchup__link");
        href_attr(href, out);
        let who = |side: &str, from: &str| {
            let who = filled(element, side).or_else(|| filled(element, from));
            who.unwrap_or("—").to_owned()
        };
        write_attr(
            out,
            "aria-label",
            &format!("{} – {}", who("a", "a-from"), who("b", "b-from")),
        );
        out.push_str("></a>");
    }
    let number = filled(element, "number").map(|number| format!("#{}", number.trim_start_matches('#')));
    if number.is_some()
        || ["title", "status", "time"]
            .iter()
            .any(|name| filled(element, name).is_some())
    {
        open_tag("div", &["matchup__meta"], out);
        text_tag("span", "matchup__number", number.as_deref(), out);
        text_in("span", "matchup__title", element, "title", out);
        text_in("span", "matchup__status", element, "status", out);
        time("matchup__time", filled(element, "time"), out);
        out.push_str("</div>");
    }
    Close::Html("</div>")
}

fn matchup_side(element: &Element, side: &Side, out: &mut Html<'_>) {
    let name = filled(element, side.name);
    let mut slots = vec!["matchup__side", side.slot];
    match outcome(element, side.name) {
        Some(true) => slots.push("matchup__side--winner"),
        Some(false) => slots.push("matchup__side--loser"),
        None => {}
    }
    if name.is_none() {
        slots.push("matchup__side--pending");
    }
    let color = element.text(side.color).and_then(css::color);
    if color.is_some() {
        slots.push("matchup__side--colored");
    }
    out.push_str("<div");
    out.classes_attr(&slots);
    if let Some(color) = &color {
        write_attr(out, "style", &format!("--bbx-side:{color}"));
    }
    out.push('>');
    if let Some(src) = element.text(side.image) {
        picture("matchup__image", src, out);
    }
    if let Some(code) = filled(element, side.flag) {
        flag_span(code, code, out);
    }
    if let (Some(name), Some(href)) = (name, element.text(side.href)) {
        out.push_str("<a");
        out.classes_attr(&["matchup__name", "matchup__name--link"]);
        href_attr(href, out);
        out.push('>');
        escape_into(out, name);
        out.push_str("</a>");
    } else {
        open_tag("span", &["matchup__name"], out);
        escape_into(out, name.or_else(|| filled(element, side.from)).unwrap_or_default());
        out.push_str("</span>");
    }
    if let Some(label) = filled(element, side.label) {
        out.push_str("<span");
        out.class_attr("matchup__label");
        if let Some(color) = &color {
            write_attr(out, "style", &format!("color:{color}"));
        }
        out.push('>');
        escape_into(out, label);
        out.push_str("</span>");
    }
    open_tag("span", &["matchup__score"], out);
    value(element, side.score, out);
    out.push_str("</span></div>");
}

#[inline(never)]
fn scoreboard(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("section").class("bbx-scoreboard").common(element).open(out);
    text_in("h3", "scoreboard__title", element, "title", out);
    out.push_str("<div");
    out.class_attr("scoreboard__header");
    out.push('>');
    let team = |side: &str, out: &mut Html<'_>| {
        let class = if side == "a" {
            "scoreboard__team--a"
        } else {
            "scoreboard__team--b"
        };
        out.push_str("<div");
        if outcome(element, side) == Some(true) {
            out.classes_attr(&["scoreboard__team", class, "scoreboard__team--winner"]);
        } else {
            out.classes_attr(&["scoreboard__team", class]);
        }
        out.push('>');
        if let Some(src) = element.text(if side == "a" { "a-image" } else { "b-image" }) {
            picture("scoreboard__image", src, out);
        }
        out.push_str("<span");
        out.class_attr("scoreboard__name");
        out.push('>');
        value(element, side, out);
        out.push_str("</span></div>");
    };
    team("a", out);
    out.push_str("<div");
    out.class_attr("scoreboard__total");
    out.push_str("><span");
    out.class_attr("scoreboard__score");
    out.push('>');
    value(element, "a-score", out);
    out.push_str("</span><span");
    out.class_attr("scoreboard__sep");
    out.push_str(" aria-hidden=\"true\">–</span><span");
    out.class_attr("scoreboard__score");
    out.push('>');
    value(element, "b-score", out);
    out.push_str("</span></div>");
    team("b", out);
    out.push_str("</div><ol");
    out.class_attr("scoreboard__rows");
    out.push('>');
    Close::Html("</ol></section>")
}

fn score_value(element: &Element, side: &str, out: &mut Html<'_>) {
    out.push_str("<span");
    if outcome(element, side) == Some(true) {
        out.classes_attr(&["score__value", "score__value--winner"]);
    } else {
        out.class_attr("score__value");
    }
    out.push('>');
    value(element, side, out);
    out.push_str("</span>");
}

#[inline(never)]
fn score(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("li").class("bbx-score").common(element).open(out);
    score_value(element, "a", out);
    out.push_str("<span");
    out.class_attr("score__label");
    out.push('>');
    Close::Props
}

// ── Data tables ────────────────────────────────────────────────────────

/// The rows of a data table.
fn rows<'t>(element: &Element<'t, '_>) -> &'t [Value] {
    match element.prop("rows") {
        Some(Prop::Json(value)) => value.as_array().map_or(&[], Vec::as_slice),
        _ => &[],
    }
}

/// A key of a row; `a.b` reads a nested object.
fn lookup<'v>(row: &'v Value, key: &str) -> Option<&'v Value> {
    key.split('.').try_fold(row, |value, key| value.get(key))
}

fn columns<'t>(element: &Element<'t, '_>) -> &'t [Choice<'t>] {
    match element.prop("columns") {
        Some(Prop::Options(choices)) => choices,
        _ => &[],
    }
}

/// Opens `<div class="bbx-table-wrap"><table …>` and writes the caption.
fn table_open<'t>(element: &Element<'t, '_>, tag: &mut Tag<'t>, out: &mut Html<'_>) {
    out.push_str("<div");
    out.class_attr("table-wrap");
    out.push('>');
    tag.common(element).open(out);
    if filled(element, "caption").is_some() {
        out.push_str("<caption>");
        value(element, "caption", out);
        out.push_str("</caption>");
    }
}

/// The row shown instead of rows, when there are none and `empty` is set.
fn empty_row(element: &Element, slot: &str, span: usize, out: &mut Html<'_>) {
    if filled(element, "empty").is_none() {
        return;
    }
    out.push_str("<tr><td");
    out.class_attr(slot);
    out.push_str(" colspan=\"");
    eval::push_int(span.max(1) as i64, out);
    out.push_str("\">");
    value(element, "empty", out);
    out.push_str("</td></tr>");
}

fn header_cell(label: &str, slot: Option<&str>, out: &mut Html<'_>) {
    out.push_str("<th");
    if let Some(slot) = slot {
        out.class_attr(slot);
    }
    out.push_str(" scope=\"col\">");
    escape_into(out, label);
    out.push_str("</th>");
}

/// The colors of the zones of `[standings]`, in order.
const ZONES: [(&str, &str); 4] = [
    ("standings__row--zone-1", "success"),
    ("standings__row--zone-2", "info"),
    ("standings__row--zone-3", "warning"),
    ("standings__row--zone-4", "error"),
];

/// The types that a `badge-type` of the data can be.
const BADGES: [&str; 6] = ["neutral", "primary", "info", "success", "warning", "error"];

#[inline(never)]
fn standings(element: &Element, out: &mut Html<'_>) -> Close {
    let rows = rows(element);
    let columns = columns(element);
    let top = int(element, "top").unwrap_or(0).max(0) as usize;
    let highlight = element
        .prop("highlight")
        .map(Prop::text)
        .filter(|text| !text.is_empty());
    let zones: Vec<((usize, usize), &str)> = match element.prop("zones") {
        Some(Prop::Options(zones)) => zones
            .iter()
            .filter_map(|zone| Some((style::rows(&zone.value)?, &*zone.label)))
            .collect(),
        _ => Vec::new(),
    };
    table_open(
        element,
        Tag::new("table").class("bbx-table").class("bbx-standings"),
        out,
    );
    out.push_str("<thead><tr>");
    header_cell(element.text("rank-label").unwrap_or("#"), Some("standings__rank"), out);
    header_cell(
        element.text("name-label").unwrap_or_default(),
        Some("standings__name"),
        out,
    );
    for column in columns {
        header_cell(&column.label, Some("standings__value"), out);
    }
    out.push_str("</tr></thead><tbody>");
    for (i, row) in rows.iter().enumerate() {
        let highlighted = highlight.as_deref().is_some_and(|id| {
            row.get("id")
                .filter(|value| !value.is_null())
                .is_some_and(|value| eval::text_of(value) == id)
        });
        let mut slots = vec!["standings__row"];
        if i < top {
            slots.push("standings__row--top");
        }
        let zone = zones
            .iter()
            .position(|((from, to), _)| (*from..=*to).contains(&(i + 1)));
        if let Some(zone) = zone {
            slots.push(ZONES[zone % ZONES.len()].0);
        }
        if highlighted {
            slots.push("standings__row--highlight");
        }
        out.push_str("<tr");
        out.classes_attr(&slots);
        if highlighted {
            out.push_str(" aria-current=\"true\"");
        }
        out.push_str("><td");
        out.class_attr("standings__rank");
        out.push('>');
        match row.get("rank").map(eval::text_of).filter(|rank| !rank.is_empty()) {
            Some(rank) => escape_into(out, &rank),
            None => eval::push_int(i as i64 + 1, out),
        }
        out.push_str("</td><td");
        out.class_attr("standings__name");
        out.push('>');
        if let Some(Value::String(src)) = row.get("image") {
            picture("standings__image", src, out);
        }
        let name = row.get("name").map(eval::text_of).unwrap_or_default();
        match row.get("href") {
            Some(Value::String(href)) => {
                out.push_str("<a");
                href_attr(href, out);
                out.push('>');
                escape_into(out, &name);
                out.push_str("</a>");
            }
            _ => escape_into(out, &name),
        }
        let text = |key: &str| row.get(key).map(eval::text_of).filter(|text| !text.is_empty());
        if let Some(code) = text("flag")
            && code.len() == 2
            && code.bytes().all(|c| c.is_ascii_alphabetic())
        {
            out.push(' ');
            let code = code.to_ascii_uppercase();
            flag_span(&code, &code, out);
        }
        // The label of a zone only once, in its first row.
        let zone = zone.filter(|&zone| zones[zone].0.0 == i + 1);
        let kind = text("badge-type").or_else(|| text("badgeType"));
        let kind = BADGES.iter().copied().find(|known| kind.as_deref() == Some(*known));
        if let Some(label) = text("badge") {
            out.push(' ');
            badge(Some(&label), kind, out);
        }
        if let Some(zone) = zone.filter(|&zone| !zones[zone].1.is_empty()) {
            out.push(' ');
            badge(Some(zones[zone].1), Some(ZONES[zone % ZONES.len()].1), out);
        }
        text_tag("span", "standings__sub", text("sub").as_deref(), out);
        out.push_str("</td>");
        for column in columns {
            out.push_str("<td");
            out.class_attr("standings__value");
            out.push('>');
            if let Some(value) = lookup(row, &column.value) {
                escape_into(out, &eval::text_of(value));
            }
            out.push_str("</td>");
        }
        out.push_str("</tr>");
    }
    if rows.is_empty() {
        empty_row(element, "standings__empty", columns.len() + 2, out);
    }
    out.push_str("</tbody></table></div>");
    Close::Done
}

#[inline(never)]
fn datagrid(element: &Element, out: &mut Html<'_>) -> Close {
    let rows = rows(element);
    let keys: Vec<Choice<'_>>;
    let columns = match columns(element) {
        [] => {
            keys = rows
                .first()
                .and_then(Value::as_object)
                .map(|row| {
                    row.keys()
                        .map(|key| Choice {
                            value: key.as_str().into(),
                            label: key.as_str().into(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            &keys[..]
        }
        columns => columns,
    };
    table_open(
        element,
        Tag::new("table")
            .class("bbx-table")
            .class_if("bbx-table--striped", element.flag("striped"))
            .class("bbx-datagrid"),
        out,
    );
    out.push_str("<thead><tr>");
    for column in columns {
        header_cell(&column.label, None, out);
    }
    out.push_str("</tr></thead><tbody>");
    for row in rows {
        out.push_str("<tr>");
        for column in columns {
            let value = lookup(row, &column.value);
            out.push_str("<td");
            if value.is_some_and(Value::is_number) {
                out.class_attr("datagrid__number");
            }
            out.push('>');
            if let Some(value) = value {
                escape_into(out, &eval::text_of(value));
            }
            out.push_str("</td>");
        }
        out.push_str("</tr>");
    }
    if rows.is_empty() {
        empty_row(element, "datagrid__empty", columns.len(), out);
    }
    out.push_str("</tbody></table></div>");
    Close::Done
}

// ── Chart ──────────────────────────────────────────────────────────────

/// A coordinate, with at most two decimals.
fn coord(n: f64, out: &mut String) {
    let n = (n * 100.0).round() / 100.0;
    let _ = write!(out, "{n}");
}

#[inline(never)]
fn chart(element: &Element, out: &mut Html<'_>) -> Close {
    let points: Vec<(String, f64)> = match element.prop("data") {
        Some(Prop::Json(data)) => data
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .take(MAX_POINTS)
                    .filter_map(|point| {
                        let label = point.get("label").map(eval::text_of).unwrap_or_default();
                        Some((label, point.get("value")?.as_f64()?))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let kind = element.text("type").unwrap_or("bar");
    Tag::new("figure")
        .class("bbx-chart")
        .enum_class("bbx-chart--", element, "type")
        .common(element)
        .open(out);
    if kind == "ranking" {
        ranking(element, &points, out);
        return Close::Done;
    }
    let donut = kind == "donut";
    let pie = donut || kind == "pie";
    out.push_str("<svg");
    out.class_attr("chart__svg");
    let width = points.len().max(1) * 10;
    if pie {
        out.push_str(" viewBox=\"0 0 42 42\"");
    } else {
        let _ = write!(out, " viewBox=\"0 0 {width} 100\" preserveAspectRatio=\"none\"");
    }
    match element.text("title") {
        Some(title) if !title.is_empty() => {
            out.push_str(" role=\"img\"");
            write_attr(out, "aria-label", title);
        }
        _ => out.push_str(" aria-hidden=\"true\""),
    }
    out.push_str(" focusable=\"false\">");
    let tip = |label: &str, value: f64, out: &mut Html<'_>| {
        out.push_str("<title>");
        if !label.is_empty() {
            escape_into(out, label);
            out.push_str(": ");
        }
        eval::to_text(&Value::from(value), out);
        out.push_str("</title>");
    };
    if pie {
        let total: f64 = points.iter().map(|(_, value)| value.max(0.0)).sum();
        let mut offset = 25.0;
        for (i, (label, value)) in points.iter().enumerate() {
            let share = if total > 0.0 {
                value.max(0.0) / total * 100.0
            } else {
                0.0
            };
            out.push_str("<circle");
            out.class_attr("chart__slice");
            out.push_str(" cx=\"21\" cy=\"21\" r=\"15.915\" fill=\"none\" pathLength=\"100\"");
            out.push_str(if donut {
                " stroke-width=\"5\""
            } else {
                " stroke-width=\"10\""
            });
            out.push_str(" stroke-dasharray=\"");
            coord(share, out);
            out.push(' ');
            coord(100.0 - share, out);
            out.push_str("\" stroke-dashoffset=\"");
            coord(offset, out);
            let _ = write!(out, "\" style=\"stroke:var(--bbx-chart-{})\">", i % 6 + 1);
            tip(label, *value, out);
            out.push_str("</circle>");
            offset -= share;
        }
    } else {
        let largest = points.iter().map(|(_, value)| *value).fold(0.0_f64, f64::max);
        let max = number(element, "max").filter(|max| *max > 0.0).unwrap_or(largest);
        let max = if max > 0.0 { max } else { 1.0 };
        let height = |value: f64| (value.max(0.0).min(max) / max) * 100.0;
        if kind == "bar" {
            for (i, (label, value)) in points.iter().enumerate() {
                let h = height(*value);
                out.push_str("<rect");
                out.class_attr("chart__bar");
                out.push_str(" x=\"");
                coord(i as f64 * 10.0 + 1.0, out);
                out.push_str("\" y=\"");
                coord(100.0 - h, out);
                out.push_str("\" width=\"8\" height=\"");
                coord(h, out);
                out.push_str("\">");
                tip(label, *value, out);
                out.push_str("</rect>");
            }
        } else {
            let mut line = String::new();
            for (i, (_, value)) in points.iter().enumerate() {
                if i > 0 {
                    line.push(' ');
                }
                coord(i as f64 * 10.0 + 5.0, &mut line);
                line.push(',');
                coord(100.0 - height(*value), &mut line);
            }
            if kind == "area" && !points.is_empty() {
                out.push_str("<polygon");
                out.class_attr("chart__area");
                out.push_str(" points=\"5,100 ");
                out.push_str(&line);
                out.push(' ');
                coord((points.len() - 1) as f64 * 10.0 + 5.0, out);
                out.push_str(",100\"/>");
            }
            out.push_str("<polyline");
            out.class_attr("chart__line");
            out.push_str(" points=\"");
            out.push_str(&line);
            out.push_str("\" fill=\"none\" vector-effect=\"non-scaling-stroke\"/>");
        }
    }
    out.push_str("</svg>");
    if pie || points.iter().any(|(label, _)| !label.is_empty()) {
        out.push_str("<ol");
        out.class_attr("chart__labels");
        out.push('>');
        for (i, (label, value)) in points.iter().enumerate() {
            out.push_str("<li>");
            if pie {
                out.push_str("<span");
                out.class_attr("chart__swatch");
                let _ = write!(out, " style=\"background:var(--bbx-chart-{})\"></span>", i % 6 + 1);
            }
            out.push_str("<span");
            out.class_attr("chart__label");
            out.push('>');
            escape_into(out, label);
            out.push_str("</span> <span");
            out.class_attr("chart__value");
            out.push('>');
            eval::to_text(&Value::from(*value), out);
            out.push_str("</span></li>");
        }
        out.push_str("</ol>");
    }
    text_in("figcaption", "chart__title", element, "title", out);
    out.push_str("</figure>");
    Close::Done
}

/// A bar per line, each with its name and its value.
fn ranking(element: &Element, points: &[(String, f64)], out: &mut Html<'_>) {
    text_in("figcaption", "chart__title", element, "title", out);
    let largest = points.iter().map(|(_, value)| *value).fold(0.0_f64, f64::max);
    let max = number(element, "max").filter(|max| *max > 0.0).unwrap_or(largest);
    open_tag("ol", &["chart__ranking"], out);
    for (label, value) in points {
        open_tag("li", &["chart__row"], out);
        open_tag("span", &["chart__label"], out);
        escape_into(out, label);
        out.push_str("</span> ");
        open_tag("span", &["chart__value"], out);
        eval::to_text(&Value::from(*value), out);
        out.push_str("</span>");
        out.push_str("<span");
        out.class_attr("chart__track");
        out.push_str(" aria-hidden=\"true\"><span");
        out.class_attr("chart__fill");
        let share = if max > 0.0 {
            (value / max * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        out.push_str(" style=\"width:");
        coord(share, out);
        out.push_str("%\"></span></span></li>");
    }
    out.push_str("</ol></figure>");
}

// ── Interactive ────────────────────────────────────────────────────────

#[inline(never)]
fn modal(element: &Element, out: &mut Html<'_>) -> Close {
    let id = element.text("id");
    let titled = filled(element, "title").is_some();
    let mut dialog = Tag::new("dialog");
    dialog
        .class("bbx-modal")
        .enum_class("bbx-modal--", element, "size")
        .flag("data-bbx-modal")
        .flag_if("open", element.flag("open"));
    if titled && let Some(id) = id {
        dialog.attr("aria-labelledby", format!("{id}-title"));
    }
    dialog.common(element).open(out);
    out.push_str("<div");
    out.class_attr("modal__header");
    out.push('>');
    if titled {
        out.push_str("<h2");
        out.class_attr("modal__title");
        if let Some(id) = id {
            write_attr(out, "id", &format!("{id}-title"));
        }
        out.push('>');
        value(element, "title", out);
        out.push_str("</h2>");
    }
    // A dialog form closes the dialog without JavaScript.
    out.push_str("<form method=\"dialog\"><button");
    out.class_attr("modal__close");
    let close = element.text("close").unwrap_or("Close");
    write_attr(out, "aria-label", close);
    write_attr(out, "title", close);
    out.push_str(">×</button></form></div><div");
    out.class_attr("modal__body");
    out.push('>');
    Close::Html("</div></dialog>")
}
