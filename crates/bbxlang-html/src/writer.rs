//! View tree → HTML. Every component's markup is defined here.
//!
//! Props arrive validated; this module only maps them to tags, `bbx-*`
//! classes and theme variables (`var(--bbx-…)`), and escapes every value.
//!
//! Each component is written in two steps, `open` (everything before its
//! children) and `close` (everything after), both in their own frames: the
//! recursion over children stays in the small `nodes` frame, so deep
//! documents cannot overflow the stack.
//!
//! It is the only writer: the web view ([`crate::view`]) reads this HTML.

use std::borrow::Cow;

use bbxlang::backend::{self, Backend};
use bbxlang::tree::plain;
use bbxlang::{Children, Choice, Element, Messages, Node, Prop, Tree, value as json_value};

use crate::Classes;
use crate::css;
use crate::escape::escape_into;
use crate::site::Site;
use crate::styles;
use crate::view::Recorder;

mod blocks;
mod bracket;
mod widgets;

/// Writes HTML, with the host's extra classes.
#[derive(Clone, Debug, Default)]
pub struct Writer {
    pub classes: Classes,
    pub site: Site,
    pub messages: Messages,
}

impl Backend for Writer {
    type End = Close;

    fn tree(&self, tree: &Tree<'_>, out: &mut String) {
        nodes(tree.children(), &mut Html::new(out, self));
    }

    fn text(&self, text: &str, out: &mut String) {
        escape_into(out, text);
    }

    fn json(&self, value: &Prop<'_>, out: &mut String) {
        json_attr(value, out);
    }

    fn open(&self, element: &Element<'_, '_>, out: &mut String) -> backend::Close<Close> {
        match open(element, &mut Html::new(out, self)) {
            Close::Done => backend::Close::Done,
            Close::Props => backend::Close::Props,
            end => backend::Close::End(end),
        }
    }

    fn close(&self, element: &Element<'_, '_>, out: &mut String) {
        close(element, Close::Props, &mut Html::new(out, self));
    }

    fn end(&self, end: Close, out: &mut String) {
        close_static(end, out);
    }
}

/// The output, with what the host set for it.
struct Html<'o> {
    out: &'o mut String,
    writer: &'o Writer,
    /// What the view needs to know, when it is for one.
    view: Option<&'o mut Recorder>,
}

impl<'o> Html<'o> {
    fn new(out: &'o mut String, writer: &'o Writer) -> Self {
        Self {
            out,
            writer,
            view: None,
        }
    }

    /// A text that is not in the props: the host's, or the English one.
    fn message(&self, component: &str, name: &str, english: &'static str) -> &'o str {
        self.writer.messages.get(component, name).unwrap_or(english)
    }

    /// ` class="bbx-{slot}"`, plus the host's classes for it.
    fn class_attr(&mut self, slot: &str) {
        self.classes_attr(&[slot]);
    }

    /// ` class="bbx-{a} bbx-{b}"`, each followed by the host's classes for it.
    fn classes_attr(&mut self, slots: &[&str]) {
        self.out.push_str(" class=\"");
        for (i, slot) in slots.iter().enumerate() {
            if i > 0 {
                self.out.push(' ');
            }
            self.out.push_str("bbx-");
            self.out.push_str(slot);
            self.extra(slot);
        }
        self.out.push('"');
    }

    /// The host's classes for a slot, after it.
    fn extra(&mut self, slot: &str) {
        if let Some(classes) = self.writer.classes.get(slot) {
            self.out.push(' ');
            self.out.push_str(classes);
        }
    }
}

impl std::ops::Deref for Html<'_> {
    type Target = String;

    fn deref(&self) -> &String {
        self.out
    }
}

impl std::ops::DerefMut for Html<'_> {
    fn deref_mut(&mut self) -> &mut String {
        self.out
    }
}

/// Writes the HTML a view is made from.
pub fn write_view(tree: &Tree<'_>, writer: &Writer, recorder: &mut Recorder, out: &mut String) {
    let mut html = Html::new(out, writer);
    html.view = Some(recorder);
    nodes(tree.children(), &mut html);
}

/// Notes an element for the view; `true` when the app draws it, and only
/// its children are left to write.
#[inline(never)]
fn note(element: &Element, out: &mut Html<'_>) -> bool {
    let at = out.len();
    let Some(view) = out.view.as_deref_mut() else {
        return false;
    };
    if !view.keeps(element.name) {
        view.key(at, element.key());
        return false;
    }
    keep(element, out);
    true
}

/// Opens a component the app draws.
fn keep(element: &Element, out: &mut Html<'_>) {
    let mut own = String::new();
    let mut html = Html::new(&mut own, out.writer);
    if element.name == "tabs" {
        tabs_header(element, &mut html);
    } else {
        open(element, &mut html);
    }
    if let Some(view) = out.view.as_deref_mut() {
        view.element(element, &out.writer.site, &own, out.out);
    }
}

fn nodes(list: Children<'_, '_>, out: &mut Html<'_>) {
    for one in list {
        node(one, out);
    }
}

fn node(node: Node<'_, '_>, out: &mut Html<'_>) {
    match node {
        Node::Text(value) => {
            escape_into(out, value);
        }
        Node::Break => out.push_str("<br>\n"),
        Node::Element(element) if out.view.is_some() && note(&element, out) => {
            if element.name == "tabs" {
                // The app needs their titles too.
                for tab in tab_list(&element) {
                    keep(&tab, out);
                    nodes(tab.children(), out);
                    Recorder::close(out);
                }
            } else {
                nodes(element.children(), out);
            }
            Recorder::close(out);
        }
        Node::Element(element) if element.name == "tabs" => tabs(&element, out),
        Node::Element(element)
            if element.name == "bracket" && bbxlang::tree::bracket::rounds(&element).next().is_some() =>
        {
            bracket::bracket(&element, out);
        }
        Node::Element(element) => {
            let start = out.len();
            let close_with = open(&element, out);
            if matches!(close_with, Close::Done) {
                return;
            }
            let inside = out.len();
            nodes(element.children(), out);
            if element.needs_content() && out[inside..].trim().is_empty() {
                out.truncate(start);
                if let Some(view) = out.view.as_deref_mut() {
                    view.forget(start);
                }
                return;
            }
            close(&element, close_with, out);
        }
        Node::Host(host) if out.view.is_some() => {
            if let Some(view) = out.view.as_deref_mut() {
                view.host(&host, out.out);
            }
            nodes(host.children(), out);
            Recorder::close(out);
        }
        node => nodes(node.children(), out),
    }
}

/// What comes after a component's children.
#[derive(Clone, Copy, Debug)]
pub enum Close {
    /// Nothing: the component wrote everything (or has no children).
    Done,
    /// `</tag>`.
    Tag(&'static str),
    Html(&'static str),
    /// Depends on the props: [`close`] writes it.
    Props,
}

fn write_attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape_into(out, value);
    out.push('"');
}

/// Text of a prop (numbers and booleans included).
fn text_of<'t>(element: &Element<'t, '_>, name: &str) -> Option<Cow<'t, str>> {
    element.prop(name).map(Prop::text)
}

/// Escaped text of a prop.
fn value(element: &Element, name: &str, out: &mut String) {
    if let Some(text) = text_of(element, name) {
        escape_into(out, &text);
    }
}

/// A prop as compact JSON, escaped for an attribute.
fn json_attr(value: &Prop<'_>, out: &mut String) {
    // Numbers and booleans have nothing to escape.
    if matches!(value, Prop::Int(_) | Prop::Bool(_)) {
        write_json(value, out);
    } else if let Prop::Json(json) = value
        && let Some(n) = json.as_i64()
    {
        json_value::push_int(n, out);
    } else if let Prop::Json(json) = value
        && let Some(b) = json.as_bool()
    {
        out.push_str(if b { "true" } else { "false" });
    } else {
        let mut json = String::new();
        write_json(value, &mut json);
        escape_into(out, &json);
    }
}

/// A prop as compact JSON.
fn write_json(value: &Prop<'_>, out: &mut String) {
    use std::fmt::Write;
    // Writing to a String cannot fail.
    let _ = match value {
        Prop::Int(n) => {
            json_value::push_int(*n, out);
            Ok(())
        }
        Prop::Bool(b) => write!(out, "{b}"),
        Prop::Json(value) => write!(out, "{value}"),
        other => write!(out, "{}", serde_json::to_string(other).unwrap_or_default()),
    };
}

/// A part of an opening tag. Values are escaped when written.
enum Part<'x> {
    /// A class: prefix + value.
    Class(&'static str, Cow<'x, str>),
    /// The classes of its styles, from their keys.
    Styles(&'x str),
    /// A CSS declaration.
    Style(&'static str, Cow<'x, str>),
    Attr(&'static str, Cow<'x, str>),
    /// An attribute with a prop as JSON.
    Json(&'static str, &'x Prop<'x>),
    Flag(&'static str),
}

/// Room for the parts of any tag (the most is 18: icons).
const PARTS: usize = 20;

/// Opening tag under construction, on the stack: writing HTML allocates
/// nothing but the output.
struct Tag<'x> {
    name: &'static str,
    parts: [Option<Part<'x>>; PARTS],
    len: usize,
}

impl<'x> Tag<'x> {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            parts: std::array::from_fn(|_| None),
            len: 0,
        }
    }

    #[inline]
    fn part(&mut self, part: Part<'x>) -> &mut Self {
        debug_assert!(self.len < PARTS, "too many parts in <{}>", self.name);
        if let Some(slot) = self.parts.get_mut(self.len) {
            *slot = Some(part);
            self.len += 1;
        }
        self
    }

    /// One of our classes: written as is.
    fn class(&mut self, class: &'static str) -> &mut Self {
        self.part(Part::Class(class, Cow::Borrowed("")))
    }

    fn class_if(&mut self, class: &'static str, on: bool) -> &mut Self {
        if on { self.class(class) } else { self }
    }

    /// `prefix` + the prop, when set.
    fn enum_class(&mut self, prefix: &'static str, element: &Element<'x, '_>, name: &str) -> &mut Self {
        match element.text(name) {
            Some(value) => self.part(Part::Class(prefix, Cow::Borrowed(value))),
            None => self,
        }
    }

    fn attr(&mut self, name: &'static str, value: impl Into<Cow<'x, str>>) -> &mut Self {
        self.part(Part::Attr(name, value.into()))
    }

    /// The prop as an attribute, when set and not empty.
    fn attr_from(&mut self, name: &'static str, element: &Element<'x, '_>, prop: &str) -> &mut Self {
        match text_of(element, prop) {
            Some(value) if !value.is_empty() => self.attr(name, value),
            _ => self,
        }
    }

    fn flag(&mut self, name: &'static str) -> &mut Self {
        self.part(Part::Flag(name))
    }

    fn flag_if(&mut self, name: &'static str, on: bool) -> &mut Self {
        if on { self.flag(name) } else { self }
    }

    fn style(&mut self, property: &'static str, value: impl Into<Cow<'x, str>>) -> &mut Self {
        self.part(Part::Style(property, value.into()))
    }

    /// `property` from a prop, converted to CSS by `css`.
    fn style_from(
        &mut self,
        property: &'static str,
        element: &Element<'x, '_>,
        prop: &str,
        css: fn(&str) -> Option<Cow<'_, str>>,
    ) -> &mut Self {
        let css = match text_of(element, prop) {
            Some(Cow::Borrowed(value)) => css(value),
            Some(Cow::Owned(value)) => css(&value).map(|css| Cow::Owned(css.into_owned())),
            None => None,
        };
        match css {
            Some(css) => self.style(property, css),
            None => self,
        }
    }

    fn align(&mut self, element: &Element<'x, '_>) -> &mut Self {
        match element.text("align") {
            Some(align) => self.style("text-align", align),
            None => self,
        }
    }

    /// `id`, `class`, `style`, `color` and `bg`, accepted by every component.
    fn common(&mut self, element: &Element<'x, '_>) -> &mut Self {
        // One pass: most elements have few props, and none of these.
        let (mut id, mut class, mut keys, mut color, mut background) = (None, None, None, None, None);
        for (name, value) in element.props.iter() {
            match name {
                "id" => id = value.as_str(),
                "class" => class = value.as_str(),
                "style" => keys = value.as_str(),
                "color" => color = value.as_str(),
                "bg" => background = value.as_str(),
                _ => {}
            }
        }
        if let Some(id) = id
            && element.name != "youtube"
        {
            self.attr("id", id);
        }
        if let Some(class) = class {
            self.part(Part::Class("", Cow::Borrowed(class)));
        }
        if let Some(keys) = keys {
            self.part(Part::Styles(keys));
        }
        if let Some(color) = color.and_then(css::color)
            && element.name != "color"
        {
            self.part(Part::Style("color", color));
        }
        if let Some(background) = background.and_then(css::color) {
            self.part(Part::Style("background-color", background));
        }
        self
    }

    fn open(&mut self, out: &mut Html<'_>) {
        out.push('<');
        out.push_str(self.name);
        let parts = self.parts[..self.len].iter().flatten();
        let mut first = true;
        for part in parts.clone() {
            if let Part::Styles(keys) = part {
                for (place, key) in keys.split(' ').enumerate() {
                    out.push_str(if first { " class=\"" } else { " " });
                    first = false;
                    styles::class(key, place, out);
                }
            }
            if let Part::Class(prefix, value) = part {
                out.push_str(if first { " class=\"" } else { " " });
                first = false;
                out.push_str(prefix);
                if !value.is_empty() {
                    escape_into(out, value);
                }
                if let Some(slot) = prefix.strip_prefix("bbx-")
                    && !out.writer.classes.is_empty()
                {
                    if value.is_empty() {
                        out.extra(slot);
                    } else {
                        out.extra(&format!("{slot}{value}"));
                    }
                }
            }
        }
        if !first {
            out.push('"');
        }
        first = true;
        for part in parts.clone() {
            if let Part::Style(property, value) = part {
                out.push_str(if first { " style=\"" } else { ";" });
                first = false;
                out.push_str(property);
                out.push(':');
                escape_into(out, value);
            }
        }
        if !first {
            out.push('"');
        }
        for part in parts {
            match part {
                Part::Attr(name, value) => write_attr(out, name, value),
                Part::Json(name, value) => {
                    out.push(' ');
                    out.push_str(name);
                    out.push_str("=\"");
                    json_attr(value, out);
                    out.push('"');
                }
                Part::Flag(name) => {
                    out.push(' ');
                    out.push_str(name);
                }
                Part::Class(..) | Part::Styles(..) | Part::Style(..) => {}
            }
        }
        out.push('>');
    }

    /// The `href` prop, as a link.
    fn href(&mut self, element: &Element<'x, '_>, site: &Site) -> &mut Self {
        match element.text("href") {
            Some(href) => self.attr("href", site.link(href)),
            None => self,
        }
    }

    /// `href` and `newtab`, as a link.
    fn link(&mut self, element: &Element<'x, '_>, site: &Site) -> &mut Self {
        self.href(element, site);
        let newtab = element.flag("newtab");
        // Relative links stay in the site: nothing to distrust.
        if element.text("href").is_some_and(|href| own_site(&site.link(href))) {
            self.flag_if_attr("rel", "noopener", newtab);
        } else {
            self.attr("rel", "nofollow noopener noreferrer");
        }
        self.flag_if_attr("target", "_blank", newtab)
    }

    /// Opens the tag with the common attributes; its children follow.
    fn wrap(&mut self, element: &Element<'x, '_>, out: &mut Html<'_>) -> Close {
        let name = self.name;
        self.common(element);
        self.open(out);
        Close::Tag(name)
    }

    fn flag_if_attr(&mut self, name: &'static str, value: &'static str, on: bool) -> &mut Self {
        if on { self.attr(name, value) } else { self }
    }
}

/// Whether a link is relative. `//host` is not: it leaves the site.
fn own_site(href: &str) -> bool {
    let href = href.trim();
    let path = href.split(['/', '?', '#']).next().unwrap_or_default();
    !href.starts_with("//") && !path.contains(':')
}

/// Everything before the children of `element`.
#[inline(never)]
fn open(element: &Element, out: &mut Html<'_>) -> Close {
    let name = element.name;
    match name {
        "b" => Tag::new("strong").wrap(element, out),
        "i" => Tag::new("em").wrap(element, out),
        "u" => Tag::new("u").wrap(element, out),
        "s" => Tag::new("s").wrap(element, out),
        "sub" => Tag::new("sub").wrap(element, out),
        "sup" => Tag::new("sup").wrap(element, out),
        "mark" => Tag::new("mark").wrap(element, out),
        "kbd" => Tag::new("kbd").wrap(element, out),
        "small" => Tag::new("small").wrap(element, out),
        "color" => Tag::new("span")
            .style_from("color", element, "color", css::color)
            .wrap(element, out),
        "size" => Tag::new("span")
            .style_from("font-size", element, "size", css::size)
            .wrap(element, out),
        "font" => Tag::new("span")
            .enum_class("bbx-font-", element, "font")
            .wrap(element, out),
        "url" => {
            let mut tag = Tag::new("a");
            tag.link(element, &out.writer.site).attr_from("title", element, "title");
            tag.wrap(element, out)
        }
        "email" => {
            let mut tag = Tag::new("a");
            if let Some(address) = element.text("address") {
                tag.attr("href", format!("mailto:{}", address.trim()));
            }
            tag.wrap(element, out)
        }
        "img" => {
            Tag::new("img")
                .attr_from("src", element, "src")
                .style_from("width", element, "width", css::length)
                .style_from("height", element, "height", css::length)
                .attr_from("title", element, "title")
                .attr("alt", element.text("alt").unwrap_or_default())
                .attr("loading", "lazy")
                .common(element)
                .open(out);
            Close::Done
        }
        "quote" => {
            Tag::new("blockquote").class("bbx-quote").common(element).open(out);
            if blocks::filled(element, "author").is_some() {
                out.push_str("<cite");
                out.class_attr("quote__author");
                // English is the CSS's.
                if let Some(wrote) = out.writer.messages.get("quote", "wrote") {
                    write_attr(out, "data-bbx-wrote", wrote);
                }
                out.push('>');
                value(element, "author", out);
                out.push_str("</cite>");
            }
            Close::Tag("blockquote")
        }
        "code" => {
            Tag::new("pre").class("bbx-code").common(element).open(out);
            let lang = element.text("lang");
            let mut code = Tag::new("code");
            if let Some(lang) = lang {
                code.part(Part::Class("language-", Cow::Borrowed(lang)));
            }
            code.open(out);
            let text = plain(element.children());
            if lang.is_some_and(|lang| matches!(lang.to_ascii_lowercase().as_str(), "bbx" | "bbxlang")) {
                out.push_str(&crate::highlight::highlight(&text));
            } else {
                escape_into(out, &text);
            }
            out.push_str("</code></pre>");
            Close::Done
        }
        "icode" => Tag::new("code").class("bbx-icode").wrap(element, out),
        "raw" | "noparse" => Close::Html(""),
        "list" => {
            let kind = element.text("type").unwrap_or_default();
            let mut tag = Tag::new(if matches!(kind, "1" | "a" | "A" | "i" | "I") {
                "ol"
            } else {
                "ul"
            });
            if matches!(kind, "a" | "A" | "i" | "I") {
                tag.attr("type", kind);
            }
            tag.class("bbx-list");
            if matches!(kind, "disc" | "circle" | "square" | "none") {
                tag.style("list-style-type", kind);
            }
            tag.wrap(element, out)
        }
        "*" => Tag::new("li").wrap(element, out),
        "center" => Tag::new("div")
            .class("bbx-center")
            .style("text-align", "center")
            .wrap(element, out),
        "left" => Tag::new("div")
            .class("bbx-left")
            .style("text-align", "left")
            .wrap(element, out),
        "right" => Tag::new("div")
            .class("bbx-right")
            .style("text-align", "right")
            .wrap(element, out),
        "spoiler" => {
            Tag::new("details").class("bbx-spoiler").common(element).open(out);
            out.push_str("<summary>");
            if blocks::filled(element, "title").is_some() {
                value(element, "title", out);
            } else {
                let text = out.message("spoiler", "title", "Spoiler");
                escape_into(out, text);
            }
            out.push_str("</summary><div");
            out.class_attr("spoiler__body");
            out.push('>');
            Close::Html("</div></details>")
        }
        "hr" => {
            Tag::new("hr").common(element).open(out);
            Close::Done
        }
        "br" => {
            out.push_str("<br>");
            Close::Done
        }
        "h1" => Tag::new("h1").align(element).wrap(element, out),
        "h2" => Tag::new("h2").align(element).wrap(element, out),
        "h3" => Tag::new("h3").align(element).wrap(element, out),
        "h4" => Tag::new("h4").align(element).wrap(element, out),
        "h5" => Tag::new("h5").align(element).wrap(element, out),
        "h6" => Tag::new("h6").align(element).wrap(element, out),
        "p" => Tag::new("p").align(element).wrap(element, out),
        "text" => Tag::new("span")
            .class("bbx-text")
            .style_from("font-size", element, "size", css::size)
            .class_if("bbx-text--muted", element.flag("muted"))
            .enum_class("bbx-text--", element, "weight")
            .wrap(element, out),
        "row" | "column" => Tag::new("div")
            .class(if name == "row" { "bbx-row" } else { "bbx-column" })
            .style_from("gap", element, "gap", css::space)
            .enum_class("bbx-align-", element, "align")
            .enum_class("bbx-justify-", element, "justify")
            .class_if("bbx-row--wrap", element.flag("wrap"))
            .wrap(element, out),
        "grid" => {
            let cols = element
                .prop("cols")
                .and_then(Prop::as_i64)
                .filter(|cols| (1..=12).contains(cols));
            let mut tag = Tag::new("div");
            tag.class("bbx-grid");
            if let Some(cols) = cols {
                tag.style("--bbx-cols", cols.to_string());
            }
            tag.style_from("gap", element, "gap", css::space).wrap(element, out)
        }
        "box" => Tag::new("div")
            .class("bbx-box")
            .class_if("bbx-box--ratio", element.prop("ratio").is_some())
            .style_from("aspect-ratio", element, "ratio", |ratio| Some(Cow::Borrowed(ratio)))
            .style_from("padding", element, "pad", css::space)
            .style_from("max-width", element, "width", css::length)
            .align(element)
            .wrap(element, out),
        "header" => Tag::new("header").wrap(element, out),
        "footer" => Tag::new("footer").wrap(element, out),
        "nav" => Tag::new("nav")
            .attr_from("aria-label", element, "label")
            .wrap(element, out),
        "section" => Tag::new("section")
            .attr_from("aria-label", element, "label")
            .wrap(element, out),
        "divider" => {
            Tag::new("hr").class("bbx-divider").common(element).open(out);
            Close::Done
        }
        "card" => {
            Tag::new("article").class("bbx-card").common(element).open(out);
            if let Some(image) = element.text("image") {
                Tag::new("img")
                    .class("bbx-card__image")
                    .attr("src", image)
                    .attr("alt", "")
                    .attr("loading", "lazy")
                    .open(out);
            }
            let [title, sub, badge] = ["title", "sub", "badge"].map(|name| blocks::filled(element, name));
            if title.or(sub).or(badge).is_some() {
                blocks::open_tag("header", &["card__header"], out);
                blocks::icon(blocks::filled(element, "icon"), out);
                blocks::text_tag("h3", "card__title", title, out);
                blocks::badge(badge, element.text("badge-type"), out);
                blocks::text_tag("p", "card__sub", sub, out);
                out.push_str("</header>");
            }
            out.push_str("<div");
            out.class_attr("card__body");
            out.push('>');
            Close::Props
        }
        "alert" => {
            let kind = element.text("type").unwrap_or("info");
            let role = if matches!(kind, "warning" | "error") {
                "alert"
            } else {
                "status"
            };
            Tag::new("div")
                .class("bbx-alert")
                .enum_class("bbx-alert--", element, "type")
                .attr("role", role)
                .common(element)
                .open(out);
            let (title, icon) = (blocks::filled(element, "title"), blocks::filled(element, "icon"));
            if title.is_some() || icon.is_some() {
                blocks::open_tag("strong", &["alert__title"], out);
                blocks::icon(icon, out);
                escape_into(out, title.unwrap_or_default());
                out.push_str("</strong>");
            }
            out.push_str("<div");
            out.class_attr("alert__body");
            out.push('>');
            Close::Html("</div></div>")
        }
        "badge" => {
            let link = element.prop("href").is_some();
            let mut tag = Tag::new(if link { "a" } else { "span" });
            tag.class("bbx-badge")
                .enum_class("bbx-badge--", element, "type")
                .enum_class("bbx-badge--", element, "variant");
            if link {
                tag.link(element, &out.writer.site);
            }
            let close = tag.wrap(element, out);
            blocks::icon(blocks::filled(element, "icon"), out);
            close
        }
        "details" => {
            Tag::new("details")
                .class("bbx-details")
                .flag_if("open", element.flag("open"))
                .attr_from("name", element, "group")
                .common(element)
                .open(out);
            out.push_str("<summary>");
            blocks::icon(blocks::filled(element, "icon"), out);
            value(element, "title", out);
            out.push_str("</summary><div");
            out.class_attr("details__body");
            out.push('>');
            Close::Html("</div></details>")
        }
        // A `[tab]` outside `[tabs]`: its content as a section.
        "tab" => Tag::new("section").class("bbx-tabs__panel").wrap(element, out),
        "table" => {
            out.push_str("<div");
            out.class_attr("table-wrap");
            out.push('>');
            Tag::new("table")
                .class("bbx-table")
                .class_if("bbx-table--striped", element.flag("striped"))
                .common(element)
                .open(out);
            Close::Html("</table></div>")
        }
        "thead" => Tag::new("thead").wrap(element, out),
        "tbody" => Tag::new("tbody").wrap(element, out),
        "tr" => Tag::new("tr").wrap(element, out),
        "th" | "td" => Tag::new(if name == "th" { "th" } else { "td" })
            .attr_from("colspan", element, "colspan")
            .attr_from("rowspan", element, "rowspan")
            .align(element)
            .wrap(element, out),
        "video" | "audio" => {
            let tag = if name == "video" { "video" } else { "audio" };
            Tag::new(tag)
                .class(if name == "video" { "bbx-video" } else { "bbx-audio" })
                .attr_from("src", element, "src")
                .attr_from("poster", element, "poster")
                .style_from("width", element, "width", css::length)
                .flag("controls")
                .attr("preload", "metadata")
                .common(element)
                .open(out);
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
            Close::Done
        }
        "youtube" => {
            youtube(element, out);
            Close::Done
        }
        "form" => Tag::new("form")
            .class("bbx-form")
            .attr_from("data-bbx-action", element, "action")
            .wrap(element, out),
        "field" => {
            field(element, out);
            Close::Done
        }
        "button" if element.prop("href").is_some() => {
            let mut tag = Tag::new("a");
            tag.class("bbx-button")
                .enum_class("bbx-button--", element, "variant")
                .enum_class("bbx-button--", element, "size")
                .link(element, &out.writer.site)
                .attr_from("aria-label", element, "label")
                .attr_from("title", element, "label");
            let close = tag.wrap(element, out);
            blocks::icon(blocks::filled(element, "icon"), out);
            close
        }
        "button" => {
            let mut tag = Tag::new("button");
            tag.class("bbx-button")
                .enum_class("bbx-button--", element, "variant")
                .enum_class("bbx-button--", element, "size")
                .attr_from("type", element, "type")
                .attr_from("aria-label", element, "label")
                .attr_from("title", element, "label")
                .attr_from("data-bbx-action", element, "action");
            if let Some(value) = element.prop("value") {
                tag.part(Part::Json("data-bbx-value", value));
            }
            if let Some(id) = element.text("opens") {
                // Invoker commands open it without JavaScript; the runtime
                // does it in older browsers.
                tag.attr("commandfor", id)
                    .attr("command", "show-modal")
                    .attr("data-bbx-opens", id);
            }
            let close = tag.flag_if("disabled", element.flag("disabled")).wrap(element, out);
            blocks::icon(blocks::filled(element, "icon"), out);
            close
        }
        _ => widgets::open(element, out)
            .or_else(|| blocks::open(element, out))
            .unwrap_or_else(|| Tag::new("span").wrap(element, out)),
    }
}

/// Everything after the children of `element`.
#[inline(never)]
fn close(element: &Element, close: Close, out: &mut Html<'_>) {
    match close {
        Close::Props if element.name != "card" => {
            widgets::close(element, out);
            blocks::close(element, out);
        }
        Close::Props => {
            out.push_str("</div>");
            if blocks::filled(element, "footer").is_some() {
                out.push_str("<footer");
                out.class_attr("card__footer");
                out.push('>');
                value(element, "footer", out);
                out.push_str("</footer>");
            }
            out.push_str("</article>");
        }
        other => close_static(other, out),
    }
}

/// What comes after the children, when it does not depend on the props.
fn close_static(close: Close, out: &mut String) {
    match close {
        Close::Done | Close::Props => {}
        Close::Tag(name) => {
            out.push_str("</");
            out.push_str(name);
            out.push('>');
        }
        Close::Html(html) => out.push_str(html),
    }
}

#[inline(never)]
fn youtube(element: &Element, out: &mut Html<'_>) {
    let Some(id) = element.text("id") else {
        return;
    };
    Tag::new("div").class("bbx-embed").common(element).open(out);
    out.push_str("<iframe");
    write_attr(out, "src", &format!("https://www.youtube-nocookie.com/embed/{id}"));
    match element.text("title") {
        Some(title) if !title.is_empty() => write_attr(out, "title", title),
        _ => {
            let title = out.message("youtube", "title", "YouTube video");
            write_attr(out, "title", title);
        }
    }
    out.push_str(
        " loading=\"lazy\" allow=\"accelerometer; encrypted-media; gyroscope; picture-in-picture; fullscreen\" \
         allowfullscreen referrerpolicy=\"strict-origin-when-cross-origin\"></iframe></div>",
    );
}

fn tabs(element: &Element, out: &mut Html<'_>) {
    tabs_header(element, out);
    for (i, tab) in tab_list(element).enumerate() {
        tab_panel(&tab, i, out);
        nodes(tab.children(), out);
        out.push_str("</div>");
    }
    out.push_str("</div>");
}

fn tab_list<'t, 'a>(element: &Element<'t, 'a>) -> impl Iterator<Item = Element<'t, 'a>> {
    element.children().filter_map(|node| match node {
        Node::Element(tab) if tab.name == "tab" => Some(tab),
        _ => None,
    })
}

#[inline(never)]
fn tabs_header(element: &Element, out: &mut Html<'_>) {
    Tag::new("div")
        .class("bbx-tabs")
        .flag("data-bbx-tabs")
        .common(element)
        .open(out);
    out.push_str("<div");
    out.class_attr("tabs__list");
    out.push_str(" role=\"tablist\">");
    for (i, tab) in tab_list(element).enumerate() {
        let selected = if i == 0 { "true" } else { "false" };
        out.push_str("<button type=\"button\" role=\"tab\"");
        out.class_attr("tabs__tab");
        out.push_str(" aria-selected=\"");
        out.push_str(selected);
        out.push_str("\" data-bbx-tab=\"");
        out.push_str(&i.to_string());
        out.push_str("\">");
        value(&tab, "title", out);
        out.push_str("</button>");
    }
    out.push_str("</div>");
}

#[inline(never)]
fn tab_panel(tab: &Element, i: usize, out: &mut Html<'_>) {
    let at = out.len();
    if let Some(view) = out.view.as_deref_mut() {
        view.key(at, tab.key());
    }
    Tag::new("div")
        .class("bbx-tabs__panel")
        .attr("role", "tabpanel")
        .attr("data-bbx-panel", i.to_string())
        .flag_if("hidden", i > 0)
        .common(tab)
        .open(out);
}

#[inline(never)]
fn field(element: &Element<'_, '_>, out: &mut Html<'_>) {
    let kind = element.text("type").unwrap_or("text");
    // Attributes shared by every input of the field.
    let has_label = blocks::filled(element, "label").is_some();
    let wrong = blocks::filled(element, "error").is_some();
    let class = if wrong { "bbx-field--error" } else { "" };
    let note = |out: &mut Html<'_>| {
        if wrong {
            blocks::text_tag("span", "field__error", element.text("error"), out);
        } else {
            blocks::text_tag("span", "field__help", blocks::filled(element, "help"), out);
        }
    };

    match kind {
        "hidden" => base(Tag::new("input").attr("type", "hidden"), element)
            .attr_from("value", element, "value")
            .open(out),
        "checkbox" | "switch" => {
            Tag::new("label")
                .class("bbx-field")
                .class("bbx-field--checkbox")
                .class_if("bbx-field--switch", kind == "switch")
                .class_if(class, wrong)
                .common(element)
                .open(out);
            let checked = element.prop("value").is_some_and(Prop::truthy);
            base(Tag::new("input").attr("type", "checkbox"), element)
                .flag_if_attr("role", "switch", kind == "switch")
                .flag_if("checked", checked)
                .open(out);
            if has_label {
                out.push_str(" <span");
                out.class_attr("field__label");
                out.push('>');
                value(element, "label", out);
                out.push_str("</span>");
            }
            note(out);
            out.push_str("</label>");
        }
        "radio" | "checkboxes" => {
            let many = kind == "checkboxes";
            Tag::new("fieldset")
                .class("bbx-field")
                .class(if many {
                    "bbx-field--checkboxes"
                } else {
                    "bbx-field--radio"
                })
                .class_if(class, wrong)
                .common(element)
                .open(out);
            if has_label {
                out.push_str("<legend");
                out.class_attr("field__label");
                out.push('>');
                value(element, "label", out);
                out.push_str("</legend>");
            }
            if many {
                chips(element, out);
                note(out);
                out.push_str("</fieldset>");
                return;
            }
            let selected = text_of(element, "value");
            for Choice { value, label } in options(element) {
                out.push_str("<label");
                out.class_attr("field__option");
                out.push('>');
                base(Tag::new("input").attr("type", "radio"), element)
                    .attr("value", value.as_ref())
                    .flag_if("checked", selected.as_deref() == Some(value.as_ref()))
                    .open(out);
                out.push(' ');
                escape_into(out, label);
                out.push_str("</label>");
            }
            note(out);
            out.push_str("</fieldset>");
        }
        _ => {
            Tag::new("label")
                .class("bbx-field")
                .class_if(class, wrong)
                .common(element)
                .open(out);
            if has_label {
                out.push_str("<span");
                out.class_attr("field__label");
                out.push('>');
                value(element, "label", out);
                out.push_str("</span>");
            }
            match kind {
                "select" => {
                    let multiple = element.flag("multiple");
                    base(&mut Tag::new("select"), element)
                        .flag_if("multiple", multiple)
                        .open(out);
                    let chosen = if multiple {
                        blocks::many(element.prop("value"))
                    } else {
                        Vec::new()
                    };
                    if element.prop("placeholder").is_some() {
                        out.push_str("<option value=\"\">");
                        value(element, "placeholder", out);
                        out.push_str("</option>");
                    }
                    let selected = text_of(element, "value");
                    for Choice { value, label } in options(element) {
                        out.push_str("<option");
                        write_attr(out, "value", value);
                        let is_chosen = if multiple {
                            chosen.iter().any(|one| one == value.as_ref())
                        } else {
                            selected.as_deref() == Some(value.as_ref())
                        };
                        if is_chosen {
                            out.push_str(" selected");
                        }
                        out.push('>');
                        escape_into(out, label);
                        out.push_str("</option>");
                    }
                    out.push_str("</select>");
                }
                "textarea" => {
                    base(&mut Tag::new("textarea"), element)
                        .attr_from("rows", element, "rows")
                        .attr_from("placeholder", element, "placeholder")
                        .open(out);
                    value(element, "value", out);
                    out.push_str("</textarea>");
                }
                "file" => base(Tag::new("input").attr("type", "file"), element)
                    .attr_from("accept", element, "accept")
                    .flag_if("multiple", element.flag("multiple"))
                    .open(out),
                _ => {
                    base(Tag::new("input").attr("type", kind), element)
                        .attr_from("value", element, "value")
                        .attr_from("placeholder", element, "placeholder")
                        .attr_from("min", element, "min")
                        .attr_from("max", element, "max")
                        .attr_from("step", element, "step")
                        .open(out);
                }
            }
            note(out);
            out.push_str("</label>");
        }
    }
}

/// The options of `[field type=checkboxes]`.
#[inline(never)]
fn chips(element: &Element<'_, '_>, out: &mut Html<'_>) {
    let chosen = blocks::many(element.prop("value"));
    blocks::open_tag("div", &["field__chips"], out);
    for Choice { value, label } in options(element) {
        blocks::open_tag("label", &["field__chip"], out);
        Tag::new("input")
            .attr("type", "checkbox")
            .attr_from("name", element, "name")
            .attr("value", value.as_ref())
            .flag_if("checked", chosen.iter().any(|one| one == value.as_ref()))
            .flag_if("disabled", element.flag("disabled"))
            .attr_from("data-bbx-action", element, "action")
            .open(out);
        out.push(' ');
        escape_into(out, label);
        out.push_str("</label>");
    }
    out.push_str("</div>");
}

/// Attributes shared by every input of a field.
fn base<'r, 't>(tag: &'r mut Tag<'t>, element: &Element<'t, '_>) -> &'r mut Tag<'t> {
    tag.attr_from("name", element, "name")
        .flag_if("required", element.flag("required"))
        .flag_if("disabled", element.flag("disabled"))
        .attr_from("data-bbx-action", element, "action")
        .flag_if_attr("aria-invalid", "true", blocks::filled(element, "error").is_some())
}

/// Choices of the `options` prop.
fn options<'t, 'a>(element: &Element<'t, 'a>) -> &'t [Choice<'a>] {
    match element.prop("options") {
        Some(Prop::Options(choices)) => choices,
        _ => &[],
    }
}
