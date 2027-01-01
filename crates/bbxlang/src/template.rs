//! A parsed and linked document, ready to be evaluated.

use std::sync::Arc;

use serde_json::Value;

use crate::ast::{Document, Node};
use crate::components::Components;
use crate::diagnostics::Diagnostic;
use crate::messages::Messages;
use crate::styles::Style;
use crate::tree::{self, Hosts, Tree};

/// A compiled document: evaluate it as many times as you like with
/// different data. `Send + Sync`, so it can be shared between threads.
///
/// It gives the view tree and plain text; renderers (such as
/// `bbxlang-html`) build every other output.
#[derive(Debug)]
pub struct Template {
    source: Arc<str>,
    document: Document,
    /// User components (`[component]`), from the document and the host's libraries.
    components: Components,
    diagnostics: Vec<Diagnostic>,
    messages: Messages,
}

impl Template {
    pub(crate) fn new(
        source: Arc<str>,
        document: Document,
        components: Components,
        diagnostics: Vec<Diagnostic>,
    ) -> Self {
        Self {
            source,
            document,
            components,
            diagnostics,
            messages: Messages::default(),
        }
    }

    /// With the built-in texts in the language of the host.
    pub(crate) fn localized(mut self, options: &crate::Options) -> Self {
        self.messages = Messages::new(options.lang.as_deref(), &options.messages);
        self
    }

    /// The built-in texts of the host, for renderers. Unstable, like [`crate::backend`].
    #[doc(hidden)]
    pub fn messages(&self) -> &Messages {
        &self.messages
    }

    /// The document as it was written.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The user components it can use: its own `[component]` definitions and
    /// the host's.
    pub fn components(&self) -> &Components {
        &self.components
    }

    /// The view tree: the document evaluated against `data`, before any
    /// output format. Build your own output (native views, …) from it.
    /// User components are expanded, except hosts, which the platform draws
    /// ([`crate::Node::Host`]).
    pub fn render_tree<'a>(&'a self, data: &'a Value) -> Tree<'a> {
        tree::build(
            &self.source,
            &self.document,
            data,
            &self.components,
            &self.messages,
            Hosts::All,
        )
    }

    /// The tree for renderers that write everything themselves: hosts are
    /// their fallback, and there are no keys. Unstable, like [`crate::backend`].
    #[doc(hidden)]
    pub fn render_expanded<'a>(&'a self, data: &'a Value) -> Tree<'a> {
        tree::build(
            &self.source,
            &self.document,
            data,
            &self.components,
            &self.messages,
            Hosts::Expanded,
        )
    }

    /// [`render_tree`](Self::render_tree) for a platform that draws only the
    /// hosts with these names: the rest are the fallback of their definition.
    pub fn render_keeping<'a>(&'a self, data: &'a Value, hosts: &'a [String]) -> Tree<'a> {
        tree::build(
            &self.source,
            &self.document,
            data,
            &self.components,
            &self.messages,
            Hosts::Only(hosts),
        )
    }

    /// Every style that it can use, whatever the data, with each place that it
    /// can have in a `style=`: what a renderer needs to prepare. A style is
    /// more important than those in a lower place.
    pub fn styles(&self) -> Vec<(&Style, u8)> {
        let styles = &self.components.styles;
        if styles.is_empty() {
            return Vec::new();
        }
        // The document, and the components it reaches.
        let mut lists: Vec<&[Node]> = self
            .document
            .children
            .iter()
            .filter(|node| !matches!(node, Node::Element(element) if element.name == "component"))
            .map(std::slice::from_ref)
            .collect();
        let mut seen = vec![false; self.components.defs.len()];
        let mut next = 0;
        while let Some(nodes) = lists.get(next).copied() {
            next += 1;
            crate::ast::walk(nodes, &mut |node| {
                if let Node::Element(element) = node
                    && let Some(user) = element.user
                    && !std::mem::replace(&mut seen[user.index as usize], true)
                {
                    lists.push(&self.components.def(user).body);
                }
            });
        }
        styles.used(lists.into_iter())
    }

    /// Renders plain text (for previews, excerpts, search or emails).
    pub fn render_text(&self, data: &Value) -> String {
        tree::text::write(&self.render_expanded(data))
    }

    /// The data paths, roots and actions it depends on (see [`crate::deps()`]).
    pub fn deps(&self) -> crate::Deps {
        crate::deps::collect(&self.document.children, &self.components)
    }

    /// Warnings found while compiling (errors prevent compilation).
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub(crate) fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    pub fn ast(&self) -> &Document {
        &self.document
    }
}

#[cfg(test)]
mod tests {
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn template_is_thread_safe() {
        assert_send_sync::<super::Template>();
    }
}
