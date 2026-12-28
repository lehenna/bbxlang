//! Semantic checks: tags, attributes, values, actions and (optionally) data paths.

use std::collections::HashSet;

use serde_json::Value;

use crate::Options;
use crate::ast::{AttrValue, Document, Element, Expr, Node, Part, Segment};
use crate::catalog::{self, Component, Ty};
use crate::components::{self, Components, Definition, PropDef, PropType};
use crate::diagnostics::{Diagnostic, codes, did_you_mean};
use crate::icons;
use crate::source::Span;
use crate::style::{self, UrlError};
use crate::styles;

/// `source` is 0 for the document, `i + 1` for the library `i`.
pub fn check(document: &Document, options: &Options, components: &Components, source: u32) -> Vec<Diagnostic> {
    let mut checker = Checker {
        source,
        options,
        components,
        diags: Vec::new(),
        parents: Vec::new(),
        locals: Vec::new(),
        inside: None,
        idle: HashSet::new(),
    };
    checker.nodes(&document.children);
    checker.diags
}

/// Components that place their content as a flex, in the theme.
const FLEX: &[&str] = &[
    "row",
    "column",
    "card",
    "form",
    "field",
    "button",
    "media-card",
    "steps",
    "button-group",
    "carousel",
    "empty-state",
    "event",
    "feature",
    "file",
    "filters",
    "hero",
    "item",
    "logos",
    "menu",
    "menu-item",
    "message",
    "page-header",
    "price-card",
    "section-header",
    "stat",
    "track",
];

struct Checker<'o> {
    options: &'o Options,
    components: &'o Components,
    /// Which one is being checked: styles are seen from their source.
    source: u32,
    /// The `[component]` being checked: only its props (in `locals`) exist.
    inside: Option<String>,
    diags: Vec<Diagnostic>,
    /// Canonical names of the enclosing elements.
    parents: Vec<&'static str>,
    /// `[each]` variables with a sample value (when known).
    locals: Vec<(String, Option<Value>)>,
    /// Styles already said to do nothing, with the property: once is enough.
    idle: HashSet<(String, &'static str)>,
}

impl<'o> Checker<'o> {
    fn nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            self.node(node);
        }
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Text { .. } | Node::Comment { .. } => {}
            Node::Value { expr, .. } => self.expr(expr),
            Node::If(node) => {
                for branch in &node.branches {
                    self.expr(&branch.cond);
                    self.nodes(&branch.children);
                }
                if let Some(otherwise) = &node.otherwise {
                    self.nodes(otherwise);
                }
            }
            Node::Each(node) => {
                self.expr(&node.list);
                let sample = self.sample(&node.list).and_then(|list| match list {
                    Value::Array(items) => items.first().cloned(),
                    _ => None,
                });
                if let (Some(key), Some(item @ Value::Object(map))) = (&node.key, &sample)
                    && key.of(item).is_none()
                {
                    let names: Vec<&str> = map.keys().map(String::as_str).collect();
                    self.diags.push(
                        Diagnostic::warning(
                            codes::UNKNOWN_VALUE,
                            key.span,
                            format!("the items have no `{}`", key.field),
                        )
                        .with_hint(
                            did_you_mean(&key.field, names.iter().copied())
                                .unwrap_or_else(|| format!("they have: {}", names.join(", "))),
                        ),
                    );
                }
                self.locals
                    .push((crate::eval::FIRST.to_owned(), Some(Value::Bool(true))));
                self.locals
                    .push((crate::eval::LAST.to_owned(), Some(Value::Bool(true))));
                self.locals.push((node.alias.clone(), sample));
                self.locals.push((node.index.clone(), Some(Value::from(0))));
                self.nodes(&node.children);
                self.locals.truncate(self.locals.len() - 4);
                if let Some(empty) = &node.empty {
                    self.nodes(empty);
                }
            }
            Node::Element(element) => self.element(element),
        }
    }

    fn element(&mut self, element: &Element) {
        if let Some(user) = element.user {
            let components: &'o Components = self.components;
            self.instance(components.def(user), element);
            self.nodes(&element.children);
            return;
        }
        let Some(component) = catalog::get(&element.name) else {
            self.unknown(element);
            self.nodes(&element.children);
            return;
        };
        self.attributes(component, element);
        self.placement(component, element);
        if component.raw {
            return;
        }
        match component.name {
            "component" => return self.definition(element),
            "slot" if self.inside.is_none() => self.diags.push(
                Diagnostic::warning(
                    codes::MISPLACED_TAG,
                    element.name_span,
                    "`[slot]` only means something inside a `[component]`",
                )
                .with_hint("here its own content is shown"),
            ),
            _ => {}
        }
        self.parents.push(component.name);
        self.nodes(&element.children);
        self.parents.pop();
    }

    fn unknown(&mut self, element: &Element) {
        let defined = self.components.defs.iter().map(|def| def.name.as_str());
        if components::valid_name(&element.name) {
            let hint = did_you_mean(&element.name, defined).unwrap_or_else(|| {
                format!(
                    "define it with `[component name={}]…[/component]`, or give it in `components`",
                    element.name
                )
            });
            self.diags.push(
                Diagnostic::warning(
                    codes::UNKNOWN_TAG,
                    element.name_span,
                    format!("unknown component `[{}]`", element.name),
                )
                .with_hint(hint),
            );
            return;
        }
        let official = catalog::names().map(|name| -> &str { name });
        let hint = did_you_mean(&element.name, official.chain(defined))
            .unwrap_or_else(|| "it is shown as text; write `[[` for a literal `[`".to_owned());
        self.diags.push(
            Diagnostic::warning(
                codes::UNKNOWN_TAG,
                element.name_span,
                format!("unknown tag `[{}]`", element.name),
            )
            .with_hint(hint),
        );
    }

    /// A `[component]`: its content sees only its props.
    fn definition(&mut self, element: &Element) {
        let name = element
            .attr("name")
            .or(element.default.as_ref())
            .and_then(|attr| match &attr.value {
                AttrValue::Text { value, .. } => Some(value.trim().to_owned()),
                _ => None,
            })
            .unwrap_or_default();
        // The `[prop]`s of this element, not those of the component linked by
        // its name: a duplicate definition has its own.
        let props: Vec<(String, Option<Value>)> = element
            .children
            .iter()
            .filter_map(|child| match child {
                Node::Element(prop) if prop.name == "prop" => {
                    prop.attr("name")
                        .or(prop.default.as_ref())
                        .and_then(|attr| match &attr.value {
                            AttrValue::Text { value, .. } => Some((value.trim().to_owned(), None)),
                            _ => None,
                        })
                }
                _ => None,
            })
            .collect();
        let locals = std::mem::replace(&mut self.locals, props);
        let inside = self.inside.replace(name);
        self.parents.push("component");
        self.nodes(&element.children);
        self.parents.pop();
        self.inside = inside;
        self.locals = locals;
    }

    /// A use of a user component: its props, by their types.
    fn instance(&mut self, def: &'o Definition, element: &Element) {
        if let Some(default) = &element.default {
            match def.props.first() {
                Some(prop) => self.prop(def, prop, &default.value, default.value_span),
                None => self.diags.push(
                    Diagnostic::error(
                        codes::UNKNOWN_ATTRIBUTE,
                        default.span,
                        format!("`[{}]` has no props, so it takes no `=…` value", def.name),
                    )
                    .with_hint("remove the `=…` part"),
                ),
            }
        }
        for attr in &element.attrs {
            let Some(prop) = def.props.iter().find(|prop| prop.name == attr.name) else {
                let names = def.props.iter().map(|prop| prop.name.as_str());
                let hint = did_you_mean(&attr.name, names.clone()).unwrap_or_else(|| {
                    let list: Vec<&str> = names.collect();
                    if list.is_empty() {
                        format!("`[{}]` has no props", def.name)
                    } else {
                        format!("`[{}]` accepts: {}", def.name, list.join(", "))
                    }
                });
                self.diags.push(
                    Diagnostic::error(
                        codes::UNKNOWN_ATTRIBUTE,
                        attr.span,
                        format!("`[{}]` has no `{}` prop", def.name, attr.name),
                    )
                    .with_hint(hint),
                );
                continue;
            };
            self.prop(def, prop, &attr.value, attr.value_span);
        }
        for (i, prop) in def.props.iter().enumerate() {
            let given = element.attr(&prop.name).is_some() || (i == 0 && element.default.is_some());
            if prop.required && !given {
                self.diags.push(
                    Diagnostic::error(
                        codes::MISSING_ATTRIBUTE,
                        element.open_span,
                        format!("`[{}]` needs `{}`", def.name, prop.name),
                    )
                    .with_hint(format!("add `{}=…`", prop.name)),
                );
            }
        }
    }

    fn prop(&mut self, def: &Definition, prop: &PropDef, value: &AttrValue, span: Span) {
        let PropType::Enum(values) = &prop.ty else {
            if let PropType::Ty(ty) = prop.ty {
                self.value(&def.name, &prop.name, ty, value, span);
            }
            return;
        };
        match value {
            AttrValue::Text { value: text, .. } if !values.iter().any(|value| value == text.trim()) => {
                let hint = did_you_mean(text, values.iter().map(String::as_str))
                    .unwrap_or_else(|| format!("use one of: {}", values.join(", ")));
                self.diags.push(
                    Diagnostic::error(
                        codes::INVALID_VALUE,
                        span,
                        format!("`{text}` is not a valid `{}` for `[{}]`", prop.name, def.name),
                    )
                    .with_hint(hint),
                );
            }
            AttrValue::Flag => self.diags.push(
                Diagnostic::error(codes::INVALID_VALUE, span, format!("`{}` needs a value", prop.name))
                    .with_hint(format!("write `{}=…`", prop.name)),
            ),
            _ => self.value(&def.name, &prop.name, Ty::Text, value, span),
        }
    }

    fn attributes(&mut self, component: &'static Component, element: &Element) {
        if let Some(default) = &element.default {
            match component.default_attr.and_then(|name| component.attr(name)) {
                Some(spec) => self.value(component.name, spec.name, spec.ty, &default.value, default.value_span),
                None => self.diags.push(
                    Diagnostic::error(
                        codes::UNKNOWN_ATTRIBUTE,
                        default.span,
                        format!(
                            "`[{}]` does not take a `={}` value",
                            element.name,
                            short(&default.value)
                        ),
                    )
                    .with_hint("remove the `=…` part"),
                ),
            }
        }
        for attr in &element.attrs {
            let Some(spec) = component.attr(&attr.name) else {
                let hint = did_you_mean(&attr.name, component.attr_names()).unwrap_or_else(|| {
                    let names: Vec<&str> = component.attr_names().collect();
                    format!("`[{}]` accepts: {}", element.name, names.join(", "))
                });
                self.diags.push(
                    Diagnostic::error(
                        codes::UNKNOWN_ATTRIBUTE,
                        attr.span,
                        format!("`[{}]` has no `{}` attribute", element.name, attr.name),
                    )
                    .with_hint(hint),
                );
                continue;
            };
            if element.default.is_some() && component.default_attr == Some(spec.name) {
                self.diags.push(
                    Diagnostic::error(
                        codes::DUPLICATE_ATTRIBUTE,
                        attr.span,
                        format!("`{}` is given twice", spec.name),
                    )
                    .with_hint(format!("`[{}=…]` already sets `{}`", element.name, spec.name)),
                );
            }
            self.value(component.name, spec.name, spec.ty, &attr.value, attr.value_span);
        }

        let content = content_text(element);
        for spec in component.attrs.iter().filter(|spec| spec.required) {
            let given = element.attr(spec.name).is_some()
                || (component.default_attr == Some(spec.name) && element.default.is_some());
            if given {
                continue;
            }
            if component.content_attr == Some(spec.name) {
                match &content {
                    Content::Text(text, span) => {
                        let value = AttrValue::Text {
                            value: text.clone(),
                            quoted: true,
                        };
                        self.value(component.name, spec.name, spec.ty, &value, *span);
                        continue;
                    }
                    Content::Dynamic => continue,
                    Content::None => {}
                }
            }
            let example = match component.content_attr {
                Some(name) if name == spec.name => {
                    format!("write `[{0}]…[/{0}]` or `[{0} {1}=…]`", element.name, spec.name)
                }
                _ => format!("add `{}=…`", spec.name),
            };
            self.diags.push(
                Diagnostic::error(
                    codes::MISSING_ATTRIBUTE,
                    element.open_span,
                    format!("`[{}]` needs `{}`", element.name, spec.name),
                )
                .with_hint(example),
            );
        }

        if component.name == "button" && element.attr("href").is_some() {
            for attr in &element.attrs {
                if matches!(attr.name.as_str(), "action" | "value" | "type" | "disabled" | "opens") {
                    self.diags.push(
                        Diagnostic::warning(
                            codes::INVALID_VALUE,
                            attr.span,
                            format!("`{}` does nothing in a button with `href`: it is a link", attr.name),
                        )
                        .with_hint(format!("remove `{}` or `href`", attr.name)),
                    );
                }
            }
        }

        if component.name == "field" {
            let kind = match element.attr("type").map(|attr| &attr.value) {
                Some(AttrValue::Text { value, .. }) => value.as_str(),
                _ => "text",
            };
            if matches!(kind, "select" | "radio" | "checkboxes") && element.attr("options").is_none() {
                self.diags.push(
                    Diagnostic::error(
                        codes::MISSING_ATTRIBUTE,
                        element.open_span,
                        format!("a `{kind}` field needs `options`"),
                    )
                    .with_hint("for example `options=\"red, green, blue\"` or `options={{colors}}`"),
                );
            }
        }
    }

    fn placement(&mut self, component: &'static Component, element: &Element) {
        let parent = self.parents.last().copied();
        if !component.parents.is_empty() && !parent.is_some_and(|parent| component.parents.contains(&parent)) {
            let list: Vec<String> = component.parents.iter().map(|p| format!("`[{p}]`")).collect();
            self.diags.push(Diagnostic::warning(
                codes::MISPLACED_TAG,
                element.name_span,
                format!("`[{}]` should be inside {}", element.name, list.join(" or ")),
            ));
        }
        if component.name == "tabs" {
            self.only_tabs(&element.children);
        }
    }

    /// What `[tabs]` contains, also in its `[if]`s and `[each]`s.
    fn only_tabs(&mut self, nodes: &[Node]) {
        for node in nodes {
            let misplaced = match node {
                // A component may have tabs inside.
                Node::Element(child) => {
                    child.user.is_none() && !child.component.is_some_and(|c| matches!(c.name, "tab" | "slot"))
                }
                Node::Text { value, .. } => !value.trim().is_empty(),
                Node::Value { .. } => true,
                Node::Comment { .. } => false,
                Node::If(node) => {
                    for branch in &node.branches {
                        self.only_tabs(&branch.children);
                    }
                    self.only_tabs(node.otherwise.as_deref().unwrap_or_default());
                    false
                }
                Node::Each(node) => {
                    self.only_tabs(&node.children);
                    self.only_tabs(node.empty.as_deref().unwrap_or_default());
                    false
                }
            };
            if misplaced {
                self.diags.push(
                    Diagnostic::warning(
                        codes::MISPLACED_TAG,
                        node.span(),
                        "`[tabs]` only shows `[tab]` elements",
                    )
                    .with_hint("move this content inside a `[tab title=…]`"),
                );
            }
        }
    }

    /// `style=`: names of styles that exist.
    fn styles(&mut self, value: &AttrValue, span: Span) {
        let names = styles::split(value);
        if names.len() > styles::MAX_STYLES {
            self.diags.push(
                Diagnostic::error(
                    codes::INVALID_STYLE,
                    span,
                    format!("an element can only have {} styles", styles::MAX_STYLES),
                )
                .with_hint("join some of them in one style"),
            );
        }
        let all = &self.components.styles;
        for name in names {
            let known = || all.names(self.source);
            let text = |part: Option<&Part>| match part {
                Some(Part::Text { value }) => value.clone(),
                _ => String::new(),
            };
            let (message, hint) = match name.as_slice() {
                [Part::Text { value }] => {
                    if known().any(|name| name == value) {
                        continue;
                    }
                    let hint = if styles::valid_name(value) {
                        did_you_mean(value, known())
                            .unwrap_or_else(|| format!("define it: `[style] {value} {{ … }} [/style]`"))
                    } else {
                        "`style=` has names of styles; what they set goes in a `[style]`".to_owned()
                    };
                    (format!("there is no style `{value}`"), hint)
                }
                parts => {
                    let (start, end) = (text(parts.first()), text(parts.last()));
                    if known().any(|name| name.starts_with(&start) && name.ends_with(&end)) {
                        continue;
                    }
                    (
                        format!("there is no style like `{start}…{end}`"),
                        "define one for each value that it can have".to_owned(),
                    )
                }
            };
            self.diags
                .push(Diagnostic::warning(codes::UNKNOWN_STYLE, span, message).with_hint(hint));
        }
    }

    /// Properties of a flex or a grid in styles of an element that is neither:
    /// browsers say nothing about them.
    fn idle_styles(&mut self, owner: &str, value: &AttrValue, span: Span) {
        // What a user component draws is not known here.
        if catalog::get(owner).is_none() {
            return;
        }
        let all = &self.components.styles;
        let mut styles = Vec::new();
        for name in styles::split(value) {
            // One that depends on data could be the one with `display`.
            let [Part::Text { value }] = name.as_slice() else {
                return;
            };
            styles.extend(all.named(self.source, value));
        }
        let sets = || styles.iter().flat_map(|style| &style.rules).map(|rule| &rule.set);
        let shown = |display: &[&str]| {
            sets()
                .any(|set| matches!(set.get("display"), Some(styles::Value::Keyword(value)) if display.contains(value)))
        };
        let flex = FLEX.contains(&owner) || shown(&["flex", "inline-flex"]);
        let grid = owner == "grid" || shown(&["grid"]);
        for style in &styles {
            for (property, _) in style.rules.iter().flat_map(|rule| &rule.set.0) {
                let (property, needs) = match *property {
                    // In a flex it may come from `place-items`, whose other half works.
                    "justify-items" if !flex && !grid => ("justify-items", "grid"),
                    "row-gap" | "column-gap" if !flex && !grid => ("gap", "flex"),
                    "align-items" | "align-content" | "justify-content" if !flex && !grid => (*property, "flex"),
                    "flex-direction" | "flex-wrap" if !flex => (*property, "flex"),
                    "grid-template-columns" | "grid-template-rows" | "grid-auto-flow" if !grid => (*property, "grid"),
                    _ => continue,
                };
                if self.idle.insert((style.key.clone(), property)) {
                    self.diags.push(
                        Diagnostic::warning(
                            codes::STYLE_WITHOUT_EFFECT,
                            span,
                            format!("`{property}` of `{}` does nothing here", style.name),
                        )
                        .with_hint(format!("add `display: {needs}` to the style")),
                    );
                }
            }
        }
    }

    fn value(&mut self, owner: &str, name: &str, ty: Ty, value: &AttrValue, span: Span) {
        if ty == Ty::Style {
            self.styles(value, span);
            self.idle_styles(owner, value, span);
        }
        let text = match value {
            AttrValue::Flag => {
                if ty != Ty::Bool {
                    self.diags.push(
                        Diagnostic::error(codes::INVALID_VALUE, span, format!("`{name}` needs a value"))
                            .with_hint(format!("write `{name}=…`")),
                    );
                }
                return;
            }
            AttrValue::Text { value, .. } => value,
            AttrValue::Template { parts } => {
                self.dynamic(ty, span);
                for part in parts {
                    if let Part::Expr { expr } = part {
                        self.expr(expr);
                    }
                }
                return;
            }
            AttrValue::Expr { expr } => {
                self.dynamic(ty, span);
                self.expr(expr);
                return;
            }
        };
        if let Some(problem) = special(owner, name, text) {
            let (code, message, hint) = problem;
            self.diags
                .push(Diagnostic::error(code, span, message).with_hint_opt(hint));
            return;
        }
        // A name that the app may have, when it draws the icons itself.
        if (name == "icon" || (owner == "icon" && name == "name")) && style::ident(text) && icons::path(text).is_none()
        {
            let hint = did_you_mean(text, icons::NAMES.iter().copied())
                .unwrap_or_else(|| "without one in your app, it shows nothing".to_owned());
            self.diags.push(
                Diagnostic::warning(
                    codes::INVALID_VALUE,
                    span,
                    format!("`{text}` is not one of the built-in icons"),
                )
                .with_hint(hint),
            );
            return;
        }
        let problem: Option<(&'static str, String, Option<String>)> = match ty {
            Ty::Text | Ty::Any | Ty::Options => (name == "class" && !style::classes(text)).then(|| {
                (
                    codes::INVALID_VALUE,
                    format!("`{text}` is not a list of class names"),
                    Some("use letters, digits, `-` and `_`, separated by spaces".to_owned()),
                )
            }),
            Ty::Url => match style::url(text) {
                Ok(_) => None,
                Err(error @ UrlError::Scheme(_)) => Some((
                    codes::UNSAFE_URL,
                    error.to_string(),
                    Some("use an `https:` URL".to_owned()),
                )),
                Err(error) => Some((codes::INVALID_VALUE, error.to_string(), None)),
            },
            Ty::Color => style::color(text)
                .is_none()
                .then(|| invalid(text, "a color such as `red`, `#e11d48`, `rgb(0 0 0)` or `primary`")),
            Ty::Length => style::length(text)
                .is_none()
                .then(|| invalid(text, "a length such as `200`, `16px`, `2rem` or `50%`")),
            Ty::Space => style::space(text)
                .is_none()
                .then(|| invalid(text, "`none`, `xs`, `sm`, `md`, `lg`, `xl` or a length")),
            Ty::Size => style::size(text)
                .is_none()
                .then(|| invalid(text, "`xs`–`2xl`, `1`–`7`, a percentage like `150` or `18px`")),
            Ty::Int => match style::int(text) {
                Some(n) if name == "cols" && !(1..=12).contains(&n) => {
                    Some((codes::INVALID_VALUE, "`cols` must be between 1 and 12".to_owned(), None))
                }
                Some(_) => None,
                None => Some(invalid(text, "a whole number")),
            },
            Ty::Number => style::number(text).is_none().then(|| invalid(text, "a number")),
            Ty::Bool => style::boolean(text)
                .is_none()
                .then(|| invalid(text, "`true` or `false` (or just the name)")),
            Ty::Ident => (!style::ident(text)).then(|| invalid(text, "a name with letters, digits, `-` and `_`")),
            Ty::Enum(values) => (!values.contains(&text.as_str())).then(|| {
                let hint = did_you_mean(text, values.iter().copied())
                    .unwrap_or_else(|| format!("use one of: {}", values.join(", ")));
                (
                    codes::INVALID_VALUE,
                    format!("`{text}` is not a valid `{name}` for `[{owner}]`"),
                    Some(hint),
                )
            }),
            Ty::Action => self.action(text),
            Ty::Style => None,
        };
        if let Some((code, message, hint)) = problem {
            self.diags
                .push(Diagnostic::error(code, span, message).with_hint_opt(hint));
        }
    }

    fn action(&self, name: &str) -> Option<(&'static str, String, Option<String>)> {
        if !style::action(name) {
            return Some(invalid(name, "a name such as `save` or `cart.add`"));
        }
        let known = self.options.actions.as_ref()?;
        if known.iter().any(|action| action == name) {
            return None;
        }
        let hint = did_you_mean(name, known.iter().map(String::as_str))
            .unwrap_or_else(|| format!("available actions: {}", known.join(", ")));
        Some((codes::UNKNOWN_ACTION, format!("unknown action `{name}`"), Some(hint)))
    }

    fn dynamic(&mut self, ty: Ty, span: Span) {
        if ty == Ty::Action {
            self.diags.push(
                Diagnostic::error(
                    codes::STATIC_ONLY,
                    span,
                    "action names must be written as is, not as a `{{value}}`",
                )
                .with_hint("write `action=cart.add` and pass data with `value={{…}}`"),
            );
        }
    }

    // ── Data paths (only with `options.data`) ─────────────────────────

    fn expr(&mut self, expr: &Expr) {
        if let Some(component) = &self.inside {
            let mut problems = Vec::new();
            expr.for_each_path(&mut |segments, span| {
                let Some(Segment::Key(first)) = segments.first() else {
                    return;
                };
                if !self.locals.iter().any(|(name, _)| name == first) {
                    let names = self.locals.iter().map(|(name, _)| name.as_str());
                    let hint = did_you_mean(first, names).unwrap_or_else(|| {
                        format!("a component only sees its props: declare it with `[prop name={first}]` and pass it")
                    });
                    problems.push(
                        Diagnostic::warning(
                            codes::NOT_A_PROP,
                            span,
                            format!("`{first}` is not a prop of `[{component}]`"),
                        )
                        .with_hint(hint),
                    );
                }
            });
            self.diags.extend(problems);
            return;
        }
        let Some(data) = &self.options.data else {
            return;
        };
        let mut problems = Vec::new();
        expr.for_each_path(&mut |segments, span| {
            if let Some(problem) = check_path(data, &self.locals, segments, span) {
                problems.push(problem);
            }
        });
        self.diags.extend(problems);
    }

    /// Sample value of a path, when the data and every step are known.
    fn sample(&self, expr: &Expr) -> Option<Value> {
        let data = self.options.data.as_ref()?;
        let Expr::Path { segments, .. } = expr else {
            return None;
        };
        let Some(Segment::Key(first)) = segments.first() else {
            return None;
        };
        let mut current = match self.locals.iter().rev().find(|(name, _)| name == first) {
            Some((_, sample)) => sample.clone()?,
            None => data.get(first)?.clone(),
        };
        for segment in &segments[1..] {
            current = match (&current, segment) {
                (Value::Object(map), Segment::Key(key)) => map.get(key)?.clone(),
                (Value::Array(items), Segment::Index(i)) => items.get(*i as usize).or(items.first())?.clone(),
                _ => return None,
            };
        }
        Some(current)
    }
}

fn check_path(
    data: &Value,
    locals: &[(String, Option<Value>)],
    segments: &[Segment],
    span: Span,
) -> Option<Diagnostic> {
    let Some(Segment::Key(first)) = segments.first() else {
        return None;
    };
    let mut current: &Value = match locals.iter().rev().find(|(name, _)| name == first) {
        Some((_, sample)) => sample.as_ref()?,
        None => {
            if let Some(value) = data.get(first) {
                value
            } else {
                let mut names: Vec<&str> = locals.iter().map(|(name, _)| name.as_str()).collect();
                if let Value::Object(map) = data {
                    names.extend(map.keys().map(String::as_str));
                }
                return Some(missing(first, span, &names));
            }
        }
    };
    let mut path = first.clone();
    for segment in &segments[1..] {
        current = match (current, segment) {
            (Value::Object(map), Segment::Key(key)) => {
                if let Some(value) = map.get(key) {
                    value
                } else {
                    let names: Vec<&str> = map.keys().map(String::as_str).collect();
                    return Some(
                        missing(&format!("{path}.{key}"), span, &names).with_hint_opt(
                            did_you_mean(key, names.iter().copied())
                                .or_else(|| Some(format!("`{path}` has: {}", names.join(", ")))),
                        ),
                    );
                }
            }
            (Value::Array(items), Segment::Index(i)) => items.get(*i as usize).or(items.first())?,
            _ => return None,
        };
        match segment {
            Segment::Key(key) => {
                path.push('.');
                path.push_str(key);
            }
            Segment::Index(i) => {
                use std::fmt::Write;
                let _ = write!(path, "[{i}]");
            }
        }
    }
    None
}

fn missing(path: &str, span: Span, names: &[&str]) -> Diagnostic {
    let last = path.rsplit('.').next().unwrap_or(path);
    Diagnostic::warning(codes::UNKNOWN_VALUE, span, format!("`{path}` is not in the data"))
        .with_hint_opt(did_you_mean(last, names.iter().copied()))
}

fn invalid(text: &str, expected: &str) -> (&'static str, String, Option<String>) {
    (
        codes::INVALID_VALUE,
        format!("`{text}` is not valid here"),
        Some(format!("expected {expected}")),
    )
}

fn short(value: &AttrValue) -> String {
    match value {
        AttrValue::Text { value, .. } => value.chars().take(24).collect(),
        _ => "…".to_owned(),
    }
}

enum Content {
    None,
    Text(String, Span),
    Dynamic,
}

/// The content of an element, when it is only text (or contains values).
fn content_text(element: &Element) -> Content {
    let mut text = String::new();
    let mut span: Option<Span> = None;
    let mut dynamic = false;
    for child in &element.children {
        match child {
            Node::Text { value, span: s } => {
                text.push_str(value);
                span = Some(span.map_or(*s, |span| span.join(*s)));
            }
            Node::Comment { .. } => {}
            Node::Value { .. } => dynamic = true,
            _ => return Content::None,
        }
    }
    if dynamic {
        return Content::Dynamic;
    }
    let trimmed = text.trim();
    match span {
        Some(span) if !trimmed.is_empty() => Content::Text(trimmed.to_owned(), span),
        _ => Content::None,
    }
}

/// Attributes validated beyond their type.
fn special(owner: &str, name: &str, text: &str) -> Option<(&'static str, String, Option<String>)> {
    match (owner, name) {
        ("flag", "code") | ("user", "flag") | ("matchup", "a-flag" | "b-flag") => {
            let code = text.trim();
            (code.len() != 2 || !code.bytes().all(|c| c.is_ascii_alphabetic()))
                .then(|| invalid(text, "a two-letter country code such as `MX` or `es`"))
        }
        ("twitch", "channel") => style::twitch(text)
            .is_none()
            .then(|| invalid(text, "the name of a channel or a `https://www.twitch.tv/…` URL")),
        ("bracket", "matches") => Some(invalid(text, "a list of the data: `matches={{matches}}`")),
        ("standings", "zones") => crate::tree::resolve::split_columns(text)
            .iter()
            .any(|zone| style::rows(&zone.value).is_none())
            .then(|| invalid(text, "rows and a label: `\"1-4: Qualified, 5-6: Play-offs\"`")),
        ("time", "at") | ("countdown", "to") => {
            (!style::datetime(text)).then(|| invalid(text, "an ISO 8601 date such as `2026-12-21T18:00:00Z`"))
        }
        ("pagination", "href") if !text.contains("{page}") => Some((
            codes::INVALID_VALUE,
            "`href` needs `{page}` where the page number goes".to_owned(),
            Some("for example `href=\"?page={page}\"`".to_owned()),
        )),
        ("pagination", "href") => match style::url(&text.replace("{page}", "1")) {
            Ok(_) => None,
            Err(error @ UrlError::Scheme(_)) => Some((
                codes::UNSAFE_URL,
                error.to_string(),
                Some("use an `https:` URL or a relative one".to_owned()),
            )),
            Err(error) => Some((codes::INVALID_VALUE, error.to_string(), None)),
        },
        _ => None,
    }
}
