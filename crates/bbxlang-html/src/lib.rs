//! # bbxlang-html
//!
//! Renders [bbxlang](bbxlang) (BBCode on steroids) as safe HTML: every value is
//! escaped, and unsafe URLs, colors and sizes never reach the page.
//!
//! ```
//! use serde_json::json;
//!
//! let template = bbxlang_html::compile("Hola [b]{{user.name}}[/b]!")?;
//! let html = template.render(&json!({ "user": { "name": "Ada" } }));
//! assert_eq!(html, "Hola <strong>Ada</strong>!");
//! # Ok::<(), bbxlang_html::bbxlang::Error>(())
//! ```
//!
//! User content that must always render (forum posts, comments) can skip the
//! error checks with [`render`]:
//!
//! ```
//! let html = bbxlang_html::render("[b]never closed", &serde_json::Value::Null);
//! assert_eq!(html, "<strong>never closed</strong>");
//! ```
//!
//! The HTML uses `bbx-*` classes ([`SLOTS`]) styled by `bbxlang.css`, in the npm
//! package `@bbxlang/html`; [`Classes`] adds your own.

#![forbid(unsafe_code)]

mod classes;
mod css;
mod escape;
mod highlight;
mod site;
mod slots;
mod styles;
mod view;
mod writer;

use std::ops::Deref;

use bbxlang::Error;
use bbxlang::backend::{Backend, Program};
use serde::Deserialize;
use serde_json::Value;

/// The language: checks, tools and the view tree.
pub use bbxlang;
pub use classes::Classes;
pub use escape::escape;
pub use highlight::{HighlightOptions, highlight, highlight_with};
pub use slots::{SLOTS, slots};
#[doc(hidden)]
pub use styles::theme as theme_css;
pub use view::{Attrs, Content, Css, Links, Use, VIEW_VERSION, View, ViewNode, ViewOptions};

use site::Site;
use writer::Writer;

/// Options for compiling and rendering.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    /// The options of the language: component libraries, known actions, ….
    #[serde(flatten)]
    pub language: bbxlang::Options,
    /// Extra classes, per `bbx-*` slot.
    pub classes: Classes,
    /// The address of your site, such as `https://site.com` (only its origin
    /// counts). Links that have exactly that origin are written as paths
    /// (`/es/a`), without the `rel` of outside links.
    pub origin: Option<String>,
}

impl Options {
    fn writer(&self) -> Writer {
        Writer {
            classes: self.classes.clone(),
            site: Site::new(self.origin.as_deref()),
            messages: bbxlang::Messages::new(self.language.lang.as_deref(), &self.language.messages),
        }
    }
}

impl From<bbxlang::Options> for Options {
    fn from(language: bbxlang::Options) -> Self {
        Self {
            language,
            ..Self::default()
        }
    }
}

/// A compiled document: render it as many times as you like with different
/// data. `Send + Sync`, so it can be shared between threads.
///
/// It is also a [`bbxlang::Template`]: `render_text`, `render_tree`, `deps`, ….
#[derive(Debug)]
pub struct Template {
    document: bbxlang::Template,
    writer: Writer,
    /// HTML of what does not depend on data, written when compiling.
    program: Program,
    css: Option<Css>,
}

impl Template {
    /// Compiles the HTML of a document. `options.language` was already used to
    /// make `template`; only `classes` apply.
    pub fn new(template: bbxlang::Template, classes: Classes) -> Self {
        Self::with_options(
            template,
            &Options {
                classes,
                ..Options::default()
            },
        )
    }

    /// [`Template::new`] with everything that applies to the HTML: `classes`
    /// and `origin`.
    pub fn with_options(template: bbxlang::Template, options: &Options) -> Self {
        let writer = options.writer();
        Self {
            program: Program::compile(&template, &writer),
            css: Css::new(styles::sheet(&template.styles())),
            document: template,
            writer,
        }
    }

    /// Renders HTML. Missing values render as nothing.
    pub fn render(&self, data: &Value) -> String {
        let mut out = String::with_capacity(self.source().len() * 2);
        self.render_to(data, &mut out);
        out
    }

    /// Renders HTML into an existing buffer.
    pub fn render_to(&self, data: &Value, out: &mut String) {
        self.program.run(&self.document, &self.writer, data, out);
    }

    /// The CSS of its `[style]`s, and of the component libraries it uses:
    /// what any data can need, so it never changes. Empty when it uses none.
    ///
    /// The CSS of several documents can go one after another in a page.
    pub fn css(&self) -> &str {
        self.css.as_ref().map_or("", |css| &css.text)
    }

    /// The document for a web framework: nodes for what the app draws or has
    /// state, HTML for the rest.
    pub fn render_view(&self, data: &Value, options: &ViewOptions) -> View {
        view_of(&self.document, data, &self.writer, options, self.css.clone())
    }
}

impl Deref for Template {
    type Target = bbxlang::Template;

    fn deref(&self) -> &bbxlang::Template {
        &self.document
    }
}

/// Compiles a document for repeated rendering. Fails if it has errors;
/// warnings are available with [`bbxlang::Template::diagnostics`].
pub fn compile(source: &str) -> Result<Template, Error> {
    compile_with(source, &Options::default())
}

/// [`compile`] with [`Options`].
pub fn compile_with(source: &str, options: &Options) -> Result<Template, Error> {
    let template = bbxlang::compile_with(source, &options.language)?;
    Ok(Template::with_options(template, options))
}

/// Renders HTML whatever the errors (broken markup is recovered, unsafe
/// values are dropped). Use it for user content that must always show.
pub fn render(source: &str, data: &Value) -> String {
    render_with(source, data, &Options::default())
}

/// [`render`] with [`Options`]: `classes`, `origin` and `components` apply.
pub fn render_with(source: &str, data: &Value, options: &Options) -> String {
    let template = bbxlang::compile_lossy(source, &options.language);
    let mut out = String::with_capacity(source.len() * 2);
    options.writer().tree(&template.render_expanded(data), &mut out);
    out
}

/// The view of a document whatever the errors (see [`Template::render_view`]).
pub fn render_view(source: &str, data: &Value, options: &Options, view: &ViewOptions) -> View {
    let template = bbxlang::compile_lossy(source, &options.language);
    let css = Css::new(styles::sheet(&template.styles()));
    view_of(&template, data, &options.writer(), view, css)
}

/// The CSS of the `[style]`s of a document whatever the errors (see
/// [`Template::css`]). `components` applies.
pub fn css(source: &str, options: &Options) -> String {
    styles::sheet(&bbxlang::compile_lossy(source, &options.language).styles())
}

fn view_of(
    template: &bbxlang::Template,
    data: &Value,
    writer: &Writer,
    options: &ViewOptions,
    css: Option<Css>,
) -> View {
    let tree = template.render_keeping(data, &options.keep);
    let mut view = view::build(&tree, writer, options, template.source().len() * 2);
    view.css = css.filter(|_| !options.without_css);
    view
}

/// The HTML of a view tree. Its hosts show their children: [`render`] shows
/// the content of their definition.
pub fn render_tree(tree: &bbxlang::Tree<'_>, classes: &Classes) -> String {
    let options = Options {
        classes: classes.clone(),
        ..Options::default()
    };
    render_tree_with(tree, &options)
}

/// [`render_tree`] with [`Options`]: `classes` and `origin` apply.
pub fn render_tree_with(tree: &bbxlang::Tree<'_>, options: &Options) -> String {
    let mut out = String::new();
    let expanded = tree.without_hosts();
    options.writer().tree(expanded.as_ref().unwrap_or(tree), &mut out);
    out
}

#[cfg(test)]
mod tests {
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn template_is_thread_safe() {
        assert_send_sync::<super::Template>();
    }

    #[test]
    fn options_come_from_one_json_object() {
        let options: super::Options =
            serde_json::from_str(r#"{"classes": {"card": "c"}, "actions": ["go"], "components": {"a.bbx": "x"}}"#)
                .unwrap();
        assert_eq!(options.classes.get("card"), Some("c"));
        assert_eq!(options.language.actions.as_deref(), Some(&["go".to_owned()][..]));
        assert_eq!(options.language.components["a.bbx"], "x");
    }
}
