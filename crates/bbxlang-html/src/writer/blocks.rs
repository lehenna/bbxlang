//! HTML of the parts of a page: headers, lists of things, figures, media and
//! menus. Same rules as the rest of [`super`]: props arrive validated, every
//! value is escaped, every class is a `bbx-*` slot. A part whose value is
//! missing is not written.

use bbxlang::{Element, Prop, icons, style, value as eval};
use serde_json::{Map, Value};

use crate::css;
use crate::escape::escape_into;

use super::widgets::{avatar_inner, href_attr, int, number, picture};
use super::{Close, Html, Tag, write_attr};

/// A text prop with something in it.
pub(super) fn filled<'t>(element: &Element<'t, '_>, name: &str) -> Option<&'t str> {
    element.text(name).filter(|text| !text.is_empty())
}

/// `<tag class="…">text</tag>`, when there is a text.
pub(super) fn text_tag(tag: &str, slot: &str, text: Option<&str>, out: &mut Html<'_>) {
    let Some(text) = text else { return };
    open_tag(tag, &[slot], out);
    escape_into(out, text);
    close_tag(tag, out);
}

pub(super) fn open_tag(tag: &str, slots: &[&str], out: &mut Html<'_>) {
    out.push('<');
    out.push_str(tag);
    out.classes_attr(slots);
    out.push('>');
}

fn close_tag(tag: &str, out: &mut Html<'_>) {
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

/// The name of something: a link when it has one.
fn name_or_link(slots: [&str; 2], text: Option<&str>, href: Option<&str>, out: &mut Html<'_>) {
    let Some(text) = text else { return };
    let tag = if href.is_some() { "a" } else { "span" };
    out.push('<');
    out.push_str(tag);
    if let Some(href) = href {
        out.classes_attr(&slots);
        href_attr(href, out);
    } else {
        out.class_attr(slots[0]);
    }
    out.push('>');
    escape_into(out, text);
    close_tag(tag, out);
}

// ── Icons ──────────────────────────────────────────────────────────────

const SVG: &str = " width=\"1em\" height=\"1em\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" \
                   stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"";

/// The icon that a prop names, decorative. When the app draws the icons, a
/// place for the one of the app.
pub(super) fn icon(name: Option<&str>, out: &mut Html<'_>) {
    let Some(name) = name else { return };
    let kept = out.view.as_ref().is_some_and(|view| view.keeps("icon"));
    if kept {
        let mut html = String::new();
        let mut own = Html::new(&mut html, out.writer);
        own.push_str("<svg");
        own.class_attr("icon");
        own.push_str(" aria-hidden=\"true\">");
        if let Some(view) = out.view.as_deref_mut() {
            let mut props = Map::new();
            props.insert("name".to_owned(), Value::from(name));
            view.part("icon", props, &html, out.out);
        }
        return;
    }
    let Some(path) = icons::path(name) else { return };
    out.push_str("<svg");
    out.class_attr("icon");
    out.push_str(SVG);
    out.push_str(" aria-hidden=\"true\">");
    drawing(path, out);
}

fn drawing(path: &str, out: &mut Html<'_>) {
    out.push_str("<path d=\"");
    out.push_str(path);
    out.push_str("\"/></svg>");
}

/// `[icon]`.
#[inline(never)]
fn icon_element(element: &Element, out: &mut Html<'_>) {
    let Some(path) = filled(element, "name").and_then(icons::path) else {
        return;
    };
    let mut tag = Tag::new("svg");
    tag.class("bbx-icon")
        .style_from("font-size", element, "size", css::size)
        .attr("width", "1em")
        .attr("height", "1em")
        .attr("viewBox", "0 0 24 24")
        .attr("fill", "none")
        .attr("stroke", "currentColor")
        .attr("stroke-width", "2")
        .attr("stroke-linecap", "round")
        .attr("stroke-linejoin", "round");
    match filled(element, "label") {
        Some(label) => tag.attr("role", "img").attr("aria-label", label),
        None => tag.attr("aria-hidden", "true"),
    };
    tag.common(element).open(out);
    drawing(path, out);
}

/// An icon in a box of its own.
fn icon_box(slot: &str, name: Option<&str>, out: &mut Html<'_>) {
    if name.is_some_and(|name| icons::path(name).is_some() || out.view.as_ref().is_some_and(|view| view.keeps("icon")))
    {
        open_tag("span", &[slot], out);
        icon(name, out);
        out.push_str("</span>");
    }
}

/// A small label inside of another component.
pub(super) fn badge(text: Option<&str>, kind: Option<&str>, out: &mut Html<'_>) {
    let kind = format!("badge--{}", kind.unwrap_or("neutral"));
    if let Some(text) = text {
        open_tag("span", &["badge", &kind], out);
        escape_into(out, text);
        out.push_str("</span>");
    }
}

// ── Dates ──────────────────────────────────────────────────────────────

/// `2026-12-21T18:00…`: a date with its time.
fn moment(text: &str) -> bool {
    let shape = b"dddd-dd-ddTdd:dd";
    text.len() >= shape.len()
        && style::datetime(text)
        && text.bytes().zip(shape).all(|(c, shape)| match shape {
            b'd' => c.is_ascii_digit(),
            b'T' => matches!(c, b'T' | b' '),
            other => c == *other,
        })
}

/// A date as it can be read before the browser writes it better.
fn readable(text: &str) -> String {
    let zone = if text.ends_with('Z') { " UTC" } else { "" };
    format!("{} {}{zone}", &text[..10], &text[11..16])
}

/// When something is: a text, or a date in the time zone of the reader.
pub(super) fn time(slot: &str, text: Option<&str>, out: &mut Html<'_>) {
    let Some(text) = text else { return };
    let date = text.trim();
    if !moment(date) {
        text_tag("span", slot, Some(text), out);
        return;
    }
    out.push_str("<time");
    out.class_attr(slot);
    write_attr(out, "datetime", date);
    out.push_str(" data-bbx-format=\"datetime\">");
    escape_into(out, &readable(date));
    out.push_str("</time>");
}

// ── Everything before and after the content ────────────────────────────

/// `[stats cols=3]`: the class for a number of columns, and the number.
fn columns<'x>(tag: &mut Tag<'x>, element: &Element<'x, '_>, class: &'static str) {
    if let Some(cols) = int(element, "cols").filter(|cols| (1..=12).contains(cols)) {
        tag.class(class).style("--bbx-cols", cols.to_string());
    }
}

/// Everything before the children of the components of this module; `None`
/// for any other.
#[inline(never)]
pub(super) fn open(element: &Element, out: &mut Html<'_>) -> Option<Close> {
    Some(match element.name {
        "page-header" => page_header(element, out),
        "hero" => hero(element, out),
        "section-header" => section_header(element, out),
        "empty-state" => {
            Tag::new("div").class("bbx-empty-state").common(element).open(out);
            icon_box("empty-state__icon", filled(element, "icon"), out);
            text_tag("p", "empty-state__title", filled(element, "title"), out);
            text_tag("p", "empty-state__sub", filled(element, "sub"), out);
            open_tag("div", &["empty-state__actions"], out);
            Close::Html("</div></div>")
        }
        "stats" => {
            let mut tag = Tag::new("div");
            tag.class("bbx-stats");
            columns(&mut tag, element, "bbx-stats--cols");
            tag.wrap(element, out)
        }
        "stat" => stat(element, out),
        "facts" => Tag::new("dl")
            .class("bbx-facts")
            .enum_class("bbx-facts--", element, "direction")
            .wrap(element, out),
        "fact" => {
            Tag::new("div").class("bbx-fact").common(element).open(out);
            open_tag("dt", &["fact__label"], out);
            icon(filled(element, "icon"), out);
            escape_into(out, element.text("label").unwrap_or_default());
            out.push_str("</dt>");
            open_tag("dd", &["fact__value"], out);
            Close::Html("</dd></div>")
        }
        "items" => {
            let mut tag = Tag::new("ul");
            tag.class("bbx-items").enum_class("bbx-items--", element, "variant");
            columns(&mut tag, element, "bbx-items--cols");
            tag.wrap(element, out)
        }
        "item" => item(element, out),
        "timeline" => Tag::new("ol").class("bbx-timeline").wrap(element, out),
        "event" => {
            let current = element.text("status") == Some("current");
            Tag::new("li")
                .class("bbx-event")
                .enum_class("bbx-event--", element, "status")
                .flag_if_attr("aria-current", "step", current)
                .common(element)
                .open(out);
            open_tag("span", &["event__marker"], out);
            icon(filled(element, "icon"), out);
            out.push_str("</span>");
            open_tag("div", &["event__body"], out);
            time("event__time", filled(element, "time"), out);
            text_tag("span", "event__title", filled(element, "title"), out);
            open_tag("div", &["event__content"], out);
            Close::Html("</div></div></li>")
        }
        "message" => message(element, out),
        "accordion" => Tag::new("div").class("bbx-accordion").wrap(element, out),
        "progress" => progress(element, out),
        "feature" => {
            Tag::new("article").class("bbx-feature").common(element).open(out);
            icon_box("feature__icon", filled(element, "icon"), out);
            if let Some(title) = filled(element, "title") {
                open_tag("h3", &["feature__title"], out);
                match element.text("href") {
                    Some(href) => {
                        out.push_str("<a");
                        out.class_attr("feature__link");
                        href_attr(href, out);
                        out.push('>');
                        escape_into(out, title);
                        out.push_str("</a>");
                    }
                    None => escape_into(out, title),
                }
                out.push_str("</h3>");
            }
            open_tag("div", &["feature__body"], out);
            Close::Html("</div></article>")
        }
        "price-card" => {
            Tag::new("article")
                .class("bbx-price-card")
                .class_if("bbx-price-card--featured", element.flag("featured"))
                .common(element)
                .open(out);
            open_tag("div", &["price-card__header"], out);
            text_tag("h3", "price-card__title", filled(element, "title"), out);
            badge(filled(element, "badge"), Some("primary"), out);
            out.push_str("</div>");
            if let Some(price) = filled(element, "price") {
                open_tag("p", &["price-card__amount"], out);
                text_tag("span", "price-card__price", Some(price), out);
                if let Some(per) = filled(element, "per") {
                    out.push(' ');
                    open_tag("span", &["price-card__per"], out);
                    out.push_str("/ ");
                    escape_into(out, per);
                    out.push_str("</span>");
                }
                out.push_str("</p>");
            }
            open_tag("div", &["price-card__body"], out);
            Close::Html("</div></article>")
        }
        "testimonial" => {
            Tag::new("figure").class("bbx-testimonial").common(element).open(out);
            open_tag("blockquote", &["testimonial__text"], out);
            Close::Props
        }
        "twitch" => {
            twitch(element, out);
            Close::Done
        }
        "icon" => {
            icon_element(element, out);
            Close::Done
        }
        "file" => {
            file(element, out);
            Close::Done
        }
        "track" => track(element, out),
        "gallery" => {
            let mut tag = Tag::new("div");
            tag.class("bbx-gallery");
            columns(&mut tag, element, "bbx-gallery--cols");
            if let Some(ratio) = element.text("ratio") {
                tag.style("--bbx-ratio", ratio);
            }
            tag.wrap(element, out)
        }
        "carousel" => Tag::new("div")
            .class("bbx-carousel")
            .enum_class("bbx-carousel--", element, "size")
            .attr("role", "group")
            .attr_from("aria-label", element, "label")
            .attr("tabindex", "0")
            .wrap(element, out),
        "logos" => Tag::new("ul")
            .class("bbx-logos")
            .attr_from("aria-label", element, "label")
            .wrap(element, out),
        "logo" => {
            logo(element, out);
            Close::Done
        }
        "filters" => {
            let mut tag = Tag::new("form");
            tag.class("bbx-filters").attr("method", "get");
            if let Some(href) = element.text("href") {
                tag.attr("action", out.writer.site.link(href));
            }
            tag.attr_from("aria-label", element, "label").common(element).open(out);
            Close::Props
        }
        "button-group" => Tag::new("div")
            .class("bbx-button-group")
            .attr("role", "group")
            .attr_from("aria-label", element, "label")
            .wrap(element, out),
        "menu" => Tag::new("nav")
            .class("bbx-menu")
            .enum_class("bbx-menu--", element, "variant")
            .attr_from("aria-label", element, "label")
            .wrap(element, out),
        "menu-item" => {
            let link = element.text("href").is_some();
            let current = element.flag("current");
            let mut tag = Tag::new(if link { "a" } else { "span" });
            tag.class("bbx-menu-item").class_if("bbx-menu-item--current", current);
            tag.href(element, &out.writer.site)
                .flag_if_attr("aria-current", "page", current)
                .common(element)
                .open(out);
            icon(filled(element, "icon"), out);
            Close::Props
        }
        "breadcrumbs" => {
            Tag::new("nav")
                .class("bbx-breadcrumbs")
                .attr_from("aria-label", element, "label")
                .common(element)
                .open(out);
            open_tag("ol", &["breadcrumbs__list"], out);
            Close::Html("</ol></nav>")
        }
        "crumb" => {
            Tag::new("li").class("bbx-crumb").common(element).open(out);
            if let Some(href) = element.text("href") {
                out.push_str("<a");
                out.class_attr("crumb__link");
                href_attr(href, out);
                out.push('>');
                Close::Html("</a></li>")
            } else {
                out.push_str("<span aria-current=\"page\">");
                Close::Html("</span></li>")
            }
        }
        "countdown" => {
            let to = element.text("to").unwrap_or_default();
            Tag::new("time")
                .class("bbx-countdown")
                .attr("datetime", to)
                .flag("data-bbx-countdown")
                .attr_from("data-bbx-done", element, "done")
                .common(element)
                .open(out);
            if moment(to) {
                out.push_str(&readable(to));
            } else {
                escape_into(out, to);
            }
            out.push_str("</time>");
            Close::Done
        }
        "rating" => {
            rating(element, out);
            Close::Done
        }
        "tooltip" => {
            Tag::new("span")
                .class("bbx-tooltip")
                .attr("tabindex", "0")
                .common(element)
                .open(out);
            Close::Props
        }
        _ => return None,
    })
}

/// Everything after the children, for those whose end shows props.
pub(super) fn close(element: &Element, out: &mut Html<'_>) {
    match element.name {
        "menu-item" => {
            badge(filled(element, "badge"), None, out);
            out.push_str(if element.text("href").is_some() {
                "</a>"
            } else {
                "</span>"
            });
        }
        "tooltip" => {
            out.push_str("<span");
            out.class_attr("tooltip__text");
            out.push_str(" role=\"tooltip\">");
            escape_into(out, element.text("text").unwrap_or_default());
            out.push_str("</span></span>");
        }
        "filters" => {
            open_tag("div", &["filters__actions"], out);
            out.push_str("<button");
            out.classes_attr(&["button", "button--primary"]);
            out.push_str(" type=\"submit\">");
            let submit = filled(element, "submit").unwrap_or_else(|| out.message("filters", "submit", "Apply"));
            escape_into(out, submit);
            out.push_str("</button>");
            if let Some(clear) = filled(element, "clear") {
                out.push_str("<a");
                out.classes_attr(&["button", "button--ghost"]);
                href_attr(element.text("href").unwrap_or("?"), out);
                out.push('>');
                escape_into(out, clear);
                out.push_str("</a>");
            }
            out.push_str("</div></form>");
        }
        "testimonial" => {
            out.push_str("</blockquote>");
            let author = filled(element, "author");
            let avatar = element.text("avatar");
            if author.is_some() || avatar.is_some() {
                open_tag("figcaption", &["testimonial__author"], out);
                small_avatar(avatar, author, "md", out);
                open_tag("span", &["testimonial__who"], out);
                text_tag("span", "testimonial__name", author, out);
                text_tag("span", "testimonial__sub", filled(element, "sub"), out);
                out.push_str("</span></figcaption>");
            }
            out.push_str("</figure>");
        }
        _ => {}
    }
}

/// The picture of somebody whose name is beside it.
fn small_avatar(src: Option<&str>, name: Option<&str>, size: &str, out: &mut Html<'_>) {
    let size = format!("avatar--{size}");
    open_tag("span", &["avatar", &size, "avatar--circle"], out);
    avatar_inner(src, name, false, out);
    out.push_str("</span>");
}

// ── Headers ────────────────────────────────────────────────────────────

#[inline(never)]
fn page_header(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("header").class("bbx-page-header").common(element).open(out);
    if let Some(back) = element.text("back") {
        out.push_str("<a");
        out.class_attr("page-header__back");
        href_attr(back, out);
        out.push('>');
        icon(Some("arrow-left"), out);
        let label = filled(element, "back-label").unwrap_or_else(|| out.message("page-header", "back-label", "Back"));
        escape_into(out, label);
        out.push_str("</a>");
    }
    open_tag("div", &["page-header__main"], out);
    if let Some(image) = element.text("image") {
        picture("page-header__image", image, out);
    }
    icon_box("page-header__icon", filled(element, "icon"), out);
    open_tag("div", &["page-header__body"], out);
    text_tag("h1", "page-header__title", filled(element, "title"), out);
    text_tag("p", "page-header__sub", filled(element, "sub"), out);
    out.push_str("</div>");
    open_tag("div", &["page-header__actions"], out);
    Close::Html("</div></div></header>")
}

#[inline(never)]
fn hero(element: &Element, out: &mut Html<'_>) -> Close {
    let image = element.text("image");
    Tag::new("header")
        .class("bbx-hero")
        .enum_class("bbx-hero--", element, "size")
        .class_if("bbx-hero--image", image.is_some())
        .common(element)
        .open(out);
    if let Some(image) = image {
        picture("hero__image", image, out);
    }
    open_tag("div", &["hero__body"], out);
    if let Some(logo) = element.text("logo") {
        picture("hero__logo", logo, out);
    }
    let title = if element.text("size") == Some("sm") { "h2" } else { "h1" };
    text_tag(title, "hero__title", filled(element, "title"), out);
    text_tag("p", "hero__sub", filled(element, "sub"), out);
    open_tag("div", &["hero__actions"], out);
    Close::Html("</div></div></header>")
}

#[inline(never)]
fn section_header(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("header").class("bbx-section-header").common(element).open(out);
    icon(filled(element, "icon"), out);
    open_tag("div", &["section-header__body"], out);
    open_tag("div", &["section-header__top"], out);
    text_tag("h2", "section-header__title", filled(element, "title"), out);
    badge(filled(element, "badge"), element.text("badge-type"), out);
    out.push_str("</div>");
    text_tag("p", "section-header__sub", filled(element, "sub"), out);
    out.push_str("</div>");
    open_tag("div", &["section-header__actions"], out);
    Close::Html("</div></header>")
}

// ── Lists of things ────────────────────────────────────────────────────

#[inline(never)]
fn stat(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("div")
        .class("bbx-stat")
        .enum_class("bbx-stat--", element, "trend")
        .common(element)
        .open(out);
    icon_box("stat__icon", filled(element, "icon"), out);
    name_or_link(
        ["stat__label", "stat__link"],
        filled(element, "label"),
        element.text("href"),
        out,
    );
    text_tag("span", "stat__value", filled(element, "value"), out);
    text_tag("span", "stat__sub", filled(element, "sub"), out);
    open_tag("div", &["stat__content"], out);
    Close::Html("</div></div>")
}

#[inline(never)]
fn item(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("li").class("bbx-item").common(element).open(out);
    if let Some(image) = element.text("image") {
        let shape = format!("avatar--{}", element.text("shape").unwrap_or("circle"));
        open_tag("span", &["avatar", "avatar--md", &shape], out);
        avatar_inner(Some(image), None, false, out);
        out.push_str("</span>");
    } else {
        icon_box("item__icon", filled(element, "icon"), out);
    }
    open_tag("div", &["item__body"], out);
    name_or_link(
        ["item__title", "item__link"],
        filled(element, "title"),
        element.text("href"),
        out,
    );
    text_tag("span", "item__sub", filled(element, "sub"), out);
    out.push_str("</div>");
    open_tag("div", &["item__content"], out);
    Close::Html("</div></li>")
}

#[inline(never)]
fn message(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("article")
        .class("bbx-message")
        .enum_class("bbx-message--", element, "side")
        .enum_class("bbx-message--", element, "variant")
        .common(element)
        .open(out);
    let author = filled(element, "author");
    let avatar = element.text("avatar");
    if author.is_some() || avatar.is_some() {
        small_avatar(avatar, author, "sm", out);
    }
    open_tag("div", &["message__body"], out);
    open_tag("div", &["message__header"], out);
    name_or_link(["message__author", "message__link"], author, element.text("href"), out);
    badge(filled(element, "badge"), None, out);
    time("message__time", filled(element, "time"), out);
    out.push_str("</div>");
    open_tag("div", &["message__content"], out);
    Close::Html("</div></div></article>")
}

/// A number as it is in CSS and in attributes, with a few decimals at most.
pub(super) fn decimal(n: f64) -> String {
    let n = (n * 1000.0).round() / 1000.0;
    // Not `-0`.
    format!("{}", if n == 0.0 { 0.0 } else { n })
}

/// How much `value` is of `max`, from 0 to 100.
fn percent(value: f64, max: f64) -> f64 {
    if max > 0.0 {
        (value / max * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    }
}

#[inline(never)]
fn progress(element: &Element, out: &mut Html<'_>) -> Close {
    let value = number(element, "value").unwrap_or(0.0);
    let max = number(element, "max").filter(|max| *max > 0.0).unwrap_or(100.0);
    let share = percent(value, max);
    Tag::new("div")
        .class("bbx-progress")
        .enum_class("bbx-progress--", element, "type")
        .common(element)
        .open(out);
    let label = filled(element, "label");
    text_tag("span", "progress__label", label, out);
    let text = match filled(element, "text") {
        Some(text) => text.to_owned(),
        None => format!("{}%", share.round()),
    };
    text_tag("span", "progress__text", Some(&text), out);
    out.push_str("<div");
    out.class_attr("progress__track");
    out.push_str(" role=\"progressbar\"");
    write_attr(out, "aria-label", label.unwrap_or(&text));
    write_attr(out, "aria-valuemin", "0");
    write_attr(out, "aria-valuemax", &decimal(max));
    write_attr(out, "aria-valuenow", &decimal(value.clamp(0.0, max)));
    write_attr(out, "aria-valuetext", &text);
    out.push_str("><div");
    out.class_attr("progress__bar");
    write_attr(out, "style", &format!("width:{}%", decimal(share)));
    out.push_str("></div></div></div>");
    Close::Done
}

#[inline(never)]
fn rating(element: &Element, out: &mut Html<'_>) {
    let max = int(element, "max").unwrap_or(5).clamp(1, 10);
    let value = number(element, "value").unwrap_or(0.0).clamp(0.0, max as f64);
    Tag::new("span").class("bbx-rating").common(element).open(out);
    let stars = "★".repeat(max as usize);
    out.push_str("<span");
    out.class_attr("rating__stars");
    write_attr(out, "role", "img");
    write_attr(out, "aria-label", &format!("{} / {max}", decimal(value)));
    out.push('>');
    out.push_str(&stars);
    out.push_str("<span");
    out.class_attr("rating__value");
    write_attr(out, "style", &format!("width:{}%", decimal(percent(value, max as f64))));
    out.push_str(" aria-hidden=\"true\">");
    out.push_str(&stars);
    out.push_str("</span></span>");
    if let Some(label) = filled(element, "label") {
        out.push(' ');
        text_tag("span", "rating__label", Some(label), out);
    }
    out.push_str("</span>");
}

// ── Media ──────────────────────────────────────────────────────────────

/// `2400000` → `2.4 MB`; any other text stays the same.
fn file_size(text: &str) -> String {
    let Ok(bytes) = text.trim().parse::<u64>() else {
        return text.to_owned();
    };
    let mut size = bytes as f64;
    let mut unit = "B";
    for next in ["kB", "MB", "GB", "TB"] {
        if size < 1000.0 {
            break;
        }
        size /= 1000.0;
        unit = next;
    }
    let digits = usize::from(size < 10.0 && unit != "B");
    format!("{size:.digits$} {unit}")
}

#[inline(never)]
fn file(element: &Element, out: &mut Html<'_>) {
    let href = element.text("href");
    let mut tag = Tag::new(if href.is_some() { "a" } else { "div" });
    tag.class("bbx-file");
    if href.is_some() {
        // A router must not take it for a page.
        tag.link(element, &out.writer.site).flag("download");
    }
    tag.common(element).open(out);
    match element.text("image") {
        Some(image) => picture("file__image", image, out),
        None => icon_box("file__icon", filled(element, "icon").or(Some("file")), out),
    }
    open_tag("span", &["file__body"], out);
    // Without a name, the one in its address.
    let last = |href: &'_ str| {
        let path = href.split(['?', '#']).next().unwrap_or_default();
        path.rsplit('/')
            .find(|part| !part.is_empty())
            .unwrap_or(href)
            .to_owned()
    };
    let name = filled(element, "name").map(str::to_owned).or_else(|| href.map(last));
    text_tag("span", "file__name", name.as_deref(), out);
    let size = filled(element, "size").map(file_size);
    text_tag("span", "file__size", size.as_deref(), out);
    out.push_str("</span>");
    out.push_str(if href.is_some() { "</a>" } else { "</div>" });
}

#[inline(never)]
fn track(element: &Element, out: &mut Html<'_>) -> Close {
    Tag::new("article").class("bbx-track").common(element).open(out);
    let image = element.text("image");
    let label = filled(element, "badge");
    if image.is_some() || label.is_some() {
        open_tag("div", &["track__media"], out);
        if let Some(image) = image {
            picture("track__image", image, out);
        }
        text_tag("span", "track__badge", label, out);
        out.push_str("</div>");
    }
    open_tag("div", &["track__body"], out);
    name_or_link(
        ["track__title", "track__link"],
        filled(element, "title"),
        element.text("href"),
        out,
    );
    text_tag("span", "track__artist", filled(element, "artist"), out);
    text_tag("span", "track__sub", filled(element, "sub"), out);
    out.push_str("</div>");
    if let Some(audio) = element.text("audio") {
        out.push_str("<audio");
        out.class_attr("track__audio");
        write_attr(out, "src", audio);
        out.push_str(" controls preload=\"none\"></audio>");
    }
    open_tag("div", &["track__content"], out);
    Close::Html("</div></article>")
}

#[inline(never)]
fn logo(element: &Element, out: &mut Html<'_>) {
    Tag::new("li").class("bbx-logo").common(element).open(out);
    let link = element.text("href").is_some();
    if link {
        let mut tag = Tag::new("a");
        tag.class("bbx-logo__link").link(element, &out.writer.site);
        tag.open(out);
    }
    let name = filled(element, "name");
    match element.text("image") {
        Some(image) => {
            out.push_str("<img");
            out.class_attr("logo__image");
            write_attr(out, "src", image);
            write_attr(out, "alt", name.unwrap_or_default());
            out.push_str(" loading=\"lazy\">");
        }
        None => text_tag("span", "logo__name", name, out),
    }
    out.push_str(if link { "</a></li>" } else { "</li>" });
}

#[inline(never)]
fn twitch(element: &Element, out: &mut Html<'_>) {
    let Some(channel) = element.text("channel") else {
        return;
    };
    let title = filled(element, "title").unwrap_or(channel);
    // Twitch only lets its player be in the sites it is told.
    if let Some(host) = out.writer.site.host() {
        let what = match channel.strip_prefix("videos/") {
            Some(video) => format!("video={video}"),
            None => format!("channel={channel}"),
        };
        let src = format!("https://player.twitch.tv/?{what}&parent={host}&autoplay=false");
        Tag::new("div").class("bbx-embed").common(element).open(out);
        out.push_str("<iframe");
        write_attr(out, "src", &src);
        write_attr(out, "title", title);
        out.push_str(" loading=\"lazy\" allow=\"fullscreen\" allowfullscreen></iframe></div>");
        return;
    }
    Tag::new("a")
        .class("bbx-button")
        .class("bbx-button--secondary")
        .attr("href", format!("https://www.twitch.tv/{channel}"))
        .attr("rel", "nofollow noopener noreferrer")
        .common(element)
        .open(out);
    icon(Some("twitch"), out);
    escape_into(out, title);
    out.push_str("</a>");
}

/// The values of a field that can have many: a list, or `"a, b"`.
pub(super) fn many(value: Option<&Prop<'_>>) -> Vec<String> {
    match value {
        Some(Prop::Json(value)) if value.is_array() => {
            value.as_array().into_iter().flatten().map(eval::text_of).collect()
        }
        Some(value) => value
            .text()
            .split(',')
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .collect(),
        None => Vec::new(),
    }
}
