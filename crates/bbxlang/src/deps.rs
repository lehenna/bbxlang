//! What a document needs from the host: the data paths it reads and the
//! actions it calls, without rendering it.
//!
//! Paths are normalized: `[each {{teams}} as=t]{{t.name}}[/each]` reads
//! `teams` and `teams[].name`, and a user component's prop stands for the
//! path it was given (`[x-card team={{t}}]` with `{{team.name}}` inside reads
//! `teams[].name` too). Every array index is `[]`: `{{teams[0].name}}` also
//! reads `teams[].name`.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::ast::{AttrValue, Element, Expr, Node, Part, Segment};
use crate::catalog::Ty;
use crate::components::{self, Components};
use crate::eval::{FIRST, LAST};

/// The data and actions a document depends on. See [`crate::deps()`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Deps {
    /// Every data path read, normalized (`teams[].name`), sorted.
    pub values: Vec<String>,
    /// The top-level keys of the data it reads (`teams`), sorted.
    pub roots: Vec<String>,
    /// Every action it calls, by name and the kind of element that calls it.
    pub actions: Vec<ActionDep>,
}

/// An action called by the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActionDep {
    /// `cart.add`.
    pub name: String,
    /// The component that calls it: `button` (its `value`), `form` (the
    /// values of its fields), `field` (the new value), `pagination` (the page).
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// The fields whose values it receives: those of a `form`, or the field
    /// itself. Empty for the other kinds.
    pub fields: Vec<FieldDep>,
}

/// A form field an action receives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FieldDep {
    pub name: String,
    /// The field's `type` (`text`, `number`, `checkbox`, …).
    #[serde(rename = "type")]
    pub ty: String,
    pub required: bool,
}

/// What a name in scope stands for.
#[derive(Clone)]
enum Binding {
    /// A data path (normalized).
    Path(String),
    /// Not data: an index, `first`/`last`, a computed value.
    Opaque,
    /// The start of a user component: nothing before it is visible.
    Barrier,
}

/// How many nodes one analysis visits at most, so components that use each
/// other many times cannot make it slow. Past it, components are not expanded.
const BUDGET: usize = 1 << 20;

pub(crate) fn collect(nodes: &[Node], components: &Components) -> Deps {
    let mut walker = Walker {
        components,
        locals: Vec::new(),
        values: BTreeSet::new(),
        actions: BTreeMap::new(),
        forms: Vec::new(),
        expanding: Vec::new(),
        budget: BUDGET,
    };
    walker.nodes(nodes);
    let roots: BTreeSet<String> = walker
        .values
        .iter()
        .map(|path| path.split(['.', '[']).next().unwrap_or_default().to_owned())
        .collect();
    Deps {
        values: walker.values.into_iter().collect(),
        roots: roots.into_iter().collect(),
        actions: walker.actions.into_values().collect(),
    }
}

struct Walker<'c> {
    components: &'c Components,
    locals: Vec<(String, Binding)>,
    values: BTreeSet<String>,
    /// By (name, kind).
    actions: BTreeMap<(String, &'static str), ActionDep>,
    /// The enclosing forms with an action: their key in `actions`.
    forms: Vec<Option<(String, &'static str)>>,
    /// User components being expanded.
    expanding: Vec<u32>,
    budget: usize,
}

impl Walker<'_> {
    fn nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            self.node(node);
        }
    }

    fn node(&mut self, node: &Node) {
        self.budget = self.budget.saturating_sub(1);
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
                let list = self.path_of(&node.list);
                if let (Some(list), Some(key)) = (&list, &node.key) {
                    self.values.insert(format!("{list}[].{}", key.field));
                }
                let item = match list {
                    Some(path) => Binding::Path(path + "[]"),
                    None => Binding::Opaque,
                };
                let len = self.locals.len();
                self.locals.push((FIRST.to_owned(), Binding::Opaque));
                self.locals.push((LAST.to_owned(), Binding::Opaque));
                self.locals.push((node.alias.clone(), item));
                self.locals.push((node.index.clone(), Binding::Opaque));
                self.nodes(&node.children);
                self.locals.truncate(len);
                if let Some(empty) = &node.empty {
                    self.nodes(empty);
                }
            }
            Node::Element(element) => self.element(element),
        }
    }

    fn element(&mut self, element: &Element) {
        if let Some(user) = element.user {
            self.instance(user.index, element);
            return;
        }
        let Some(component) = element.component else {
            // Unknown tags render their content.
            self.nodes(&element.children);
            return;
        };
        // Definitions are read where they are used.
        if matches!(component.name, "component" | "prop") {
            return;
        }
        for attr in element.default.iter().chain(&element.attrs) {
            self.attr(&attr.value);
        }
        self.columns(component.name, element);
        let action = element
            .attr("action")
            .filter(|_| component.attr("action").is_some_and(|spec| spec.ty == Ty::Action))
            .and_then(|attr| match &attr.value {
                AttrValue::Text { value, .. } => Some(value.trim().to_owned()),
                _ => None,
            });
        if let Some(name) = &action {
            let key = (name.clone(), component.name);
            let entry = self.actions.entry(key).or_insert_with(|| ActionDep {
                name: name.clone(),
                kind: component.name,
                fields: Vec::new(),
            });
            if component.name == "field"
                && let Some(field) = field(element)
            {
                add_field(&mut entry.fields, field);
            }
        }
        if component.name == "field"
            && let Some(Some(form)) = self.forms.last()
            && let Some(field) = field(element)
            && let Some(entry) = self.actions.get_mut(form)
        {
            add_field(&mut entry.fields, field);
        }
        // The fields of `[filters]` go to a page, not to an action.
        if matches!(component.name, "form" | "filters") {
            self.forms.push(action.map(|name| (name, "form")));
            self.nodes(&element.children);
            self.forms.pop();
            return;
        }
        self.nodes(&element.children);
    }

    /// The columns of a data table, read from each row.
    fn columns(&mut self, name: &str, element: &Element) {
        let keys: &[&str] = match name {
            "datagrid" => &[],
            "standings" => &[
                "id",
                "rank",
                "name",
                "sub",
                "image",
                "flag",
                "href",
                "badge",
                "badge-type",
            ],
            _ => return,
        };
        let Some(AttrValue::Expr { expr }) = element.attr("rows").map(|attr| &attr.value) else {
            return;
        };
        let Some(rows) = self.path_of(expr) else {
            return;
        };
        for key in keys {
            self.values.insert(format!("{rows}[].{key}"));
        }
        if let Some(AttrValue::Text { value, .. }) = element.attr("columns").map(|attr| &attr.value) {
            for column in crate::tree::resolve::split_columns(value) {
                let mut path = format!("{rows}[]");
                for key in column.value.split('.').filter(|key| !key.is_empty()) {
                    path.push('.');
                    path.push_str(key);
                }
                self.values.insert(path);
            }
        }
    }

    /// A use of a user component: its content with its props bound to the
    /// paths they were given; the content it is given, here.
    fn instance(&mut self, index: u32, element: &Element) {
        let components = self.components;
        let def = &components.defs[index as usize];
        let mut props = Vec::with_capacity(def.props.len() + 1);
        props.push((String::new(), Binding::Barrier));
        for (i, prop) in def.props.iter().enumerate() {
            let given = element
                .attrs
                .iter()
                .rev()
                .find(|attr| attr.name == prop.name)
                .or_else(|| element.default.as_ref().filter(|_| i == 0));
            let binding = match given.map(|attr| &attr.value) {
                // A path is read where the component reads its prop.
                Some(AttrValue::Expr { expr }) => {
                    if let Some(path) = self.path_of(expr) {
                        // The platform reads the whole value.
                        if def.host {
                            self.values.insert(path.clone());
                        }
                        Binding::Path(path)
                    } else {
                        self.expr(expr);
                        Binding::Opaque
                    }
                }
                Some(value) => {
                    self.attr(value);
                    Binding::Opaque
                }
                None => Binding::Opaque,
            };
            props.push((prop.name.clone(), binding));
        }
        let expand = !def.recursive
            && self.budget > 0
            && self.expanding.len() < components::MAX_DEPTH
            && !self.expanding.contains(&index);
        if expand {
            let len = self.locals.len();
            self.locals.extend(props);
            self.expanding.push(index);
            self.nodes(&def.body);
            self.expanding.pop();
            self.locals.truncate(len);
        }
        self.nodes(&element.children);
    }

    fn attr(&mut self, value: &AttrValue) {
        match value {
            AttrValue::Flag | AttrValue::Text { .. } => {}
            AttrValue::Expr { expr } => self.expr(expr),
            AttrValue::Template { parts } => {
                for part in parts {
                    if let Part::Expr { expr } = part {
                        self.expr(expr);
                    }
                }
            }
        }
    }

    fn expr(&mut self, expr: &Expr) {
        let mut found = Vec::new();
        expr.for_each_path(&mut |segments, _| {
            if let Some(path) = self.resolve(segments) {
                found.push(path);
            }
        });
        self.values.extend(found);
    }

    /// The data path of an expression that is only a path.
    fn path_of(&self, expr: &Expr) -> Option<String> {
        match expr {
            Expr::Path { segments, .. } => self.resolve(segments),
            _ => None,
        }
    }

    /// The normalized data path of `segments`, or `None` when it is not data.
    fn resolve(&self, segments: &[Segment]) -> Option<String> {
        let Some(Segment::Key(first)) = segments.first() else {
            return None;
        };
        let mut path = None;
        for (name, binding) in self.locals.iter().rev() {
            match binding {
                Binding::Barrier => return None,
                _ if name != first => {}
                Binding::Path(base) => {
                    path = Some(base.clone());
                    break;
                }
                Binding::Opaque => return None,
            }
        }
        let mut path = path.unwrap_or_else(|| first.clone());
        for segment in &segments[1..] {
            match segment {
                Segment::Key(key) => {
                    path.push('.');
                    path.push_str(key);
                }
                Segment::Index(_) => path.push_str("[]"),
            }
        }
        Some(path)
    }
}

/// A field's name, type and whether it is required, when its name is static.
fn field(element: &Element) -> Option<FieldDep> {
    let text = |name: &str| match element.attr(name).map(|attr| &attr.value) {
        Some(AttrValue::Text { value, .. }) => Some(value.trim().to_owned()),
        _ => None,
    };
    let name = text("name")?;
    let required = match element.attr("required").map(|attr| &attr.value) {
        Some(AttrValue::Flag) => true,
        Some(AttrValue::Text { value, .. }) => crate::style::boolean(value).unwrap_or(false),
        Some(_) => true,
        None => false,
    };
    Some(FieldDep {
        name,
        ty: text("type").unwrap_or_else(|| "text".to_owned()),
        required,
    })
}

fn add_field(fields: &mut Vec<FieldDep>, field: FieldDep) {
    match fields.iter_mut().find(|known| known.name == field.name) {
        Some(known) => known.required |= field.required,
        None => fields.push(field),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    fn deps(source: &str) -> serde_json::Value {
        serde_json::to_value(crate::deps(source)).unwrap()
    }

    #[test]
    fn follows_each_and_normalizes() {
        let out = deps(
            "[each {{teams}} as=t]{{t.name}} {{index}} [if {{first}}]x[/if][each {{t.players}}]{{item.id}}{{t.seed}}[/each][/each]{{teams[0].logo}} {{user.name || 'anon'}}",
        );
        assert_eq!(
            out["values"],
            json!([
                "teams",
                "teams[].logo",
                "teams[].name",
                "teams[].players",
                "teams[].players[].id",
                "teams[].seed",
                "user.name"
            ])
        );
        assert_eq!(out["roots"], json!(["teams", "user"]));
    }

    #[test]
    fn first_and_last_are_data_outside_each() {
        assert_eq!(deps("{{first}}")["values"], json!(["first"]));
        assert_eq!(deps("[each {{a}}]{{first}}{{last}}[/each]")["values"], json!(["a"]));
        assert_eq!(
            deps("[each {{a}} as=first]{{first.x}}[/each]")["values"],
            json!(["a", "a[].x"])
        );
    }

    #[test]
    fn follows_user_component_props() {
        let source = "[component name=x-team][prop name=team type=any][prop name=label]{{team.name}} {{label}} {{secret}}[slot][/component]\
            [each {{teams}} as=t][x-team team={{t}} label=\"#{{t.seed}}\"]{{me.id}}[/x-team][/each][x-team]";
        let out = deps(source);
        assert_eq!(out["values"], json!(["me.id", "teams", "teams[].name", "teams[].seed"]));
        assert_eq!(out["roots"], json!(["me", "teams"]));
    }

    #[test]
    fn recursive_components_terminate() {
        let source = "[component name=x-a][prop name=v type=any]{{v.a}}[x-a v={{v}}][/component][x-a v={{data}}]";
        assert_eq!(deps(source)["values"], json!([]));
        let bomb = "[component name=x-a][prop name=v type=any][x-b v={{v}}][x-b v={{v}}][/component]\
                    [component name=x-b][prop name=v type=any][x-c v={{v}}][x-c v={{v}}]{{v.b}}[/component]\
                    [component name=x-c][prop name=v type=any]{{v.c}}[/component][x-a v={{d}}]";
        assert_eq!(deps(bomb)["values"], json!(["d.b", "d.c"]));
    }

    #[test]
    fn lists_actions_with_form_fields() {
        let source = "[form action=profile.save][field name=email type=email required][if {{x}}][field name=bio type=textarea][/if][button]Save[/button][/form]\
            [button action=cart.add value={{p.id}}]+[/button][field name=q action=search][button action=cart.add]+[/button]";
        let out = deps(source);
        assert_eq!(
            out["actions"],
            json!([
                { "name": "cart.add", "type": "button", "fields": [] },
                { "name": "profile.save", "type": "form", "fields": [
                    { "name": "email", "type": "email", "required": true },
                    { "name": "bio", "type": "textarea", "required": false }
                ] },
                { "name": "search", "type": "field", "fields": [{ "name": "q", "type": "text", "required": false }] }
            ])
        );
        assert_eq!(out["values"], json!(["p.id", "x"]));
    }
}
