//! # bbxlang
//!
//! **BBCode on steroids.** Every BBCode post is valid bbxlang; on top of it bbxlang adds
//! `{{values}}`, `[if]`, `[each]`, components (`[card]`, `[alert]`, `[grid]`, …),
//! forms and actions, all written as ordinary BBCode tags.
//!
//! This crate is the language: parse, check, lint, format, and evaluate a
//! document against data into a platform-neutral [`Tree`]. Drawing it is up to
//! a renderer: `bbxlang-html` writes safe HTML, and any other output is built
//! from the tree.
//!
//! Features (all on by default): `check`, `lint` and `fmt`. With
//! `default-features = false` only parsing and evaluation are compiled;
//! `compile` then reports syntax errors only, and the tree stays just as safe
//! because values are validated while evaluating.
//!
//! ```
//! use bbxlang::Node;
//! use serde_json::json;
//!
//! let template = bbxlang::compile("Hola [b]{{user.name}}[/b]!")?;
//! let data = json!({ "user": { "name": "Ada" } });
//! assert_eq!(template.render_text(&data), "Hola Ada!");
//!
//! let tree = template.render_tree(&data);
//! let names: Vec<&str> = tree
//!     .children()
//!     .filter_map(|node| match node {
//!         Node::Element(element) => Some(element.name),
//!         _ => None,
//!     })
//!     .collect();
//! assert_eq!(names, ["b"]);
//! # Ok::<(), bbxlang::Error>(())
//! ```
//!
//! User content that must always show (forum posts, comments) can skip the
//! error checks with [`render_tree`] and [`render_text`].

#![forbid(unsafe_code)]

pub mod ast;
#[doc(hidden)]
pub mod backend;
pub mod catalog;
#[cfg(feature = "check")]
mod check;
pub mod components;
pub mod deps;
pub mod diagnostics;
mod eval;
#[cfg(feature = "fmt")]
mod fmt;
pub mod icons;
#[cfg(feature = "lint")]
pub mod lint;
pub mod messages;
pub mod source;
pub mod style;
pub mod styles;
mod syntax;
mod template;
pub mod theme;
pub mod tokens;
pub mod tree;

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use ast::Document;
pub use deps::{ActionDep, Deps, FieldDep};
pub use diagnostics::{Diagnostic, Severity};
#[cfg(feature = "lint")]
pub use lint::{Level, LintOptions};
pub use messages::Messages;
pub use template::Template;
pub use tokens::{Token, TokenKind, tokens};
pub use tree::{Children, Choice, Element, Host, HostProps, Node, Prop, Props, TREE_VERSION, Tree};

/// Options for checking and compiling. Without the `check` feature, [`compile_with`]
/// only reports syntax errors, and `actions` and `data` are not used.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    /// Actions the host provides. When given, unknown `action=` names are errors.
    pub actions: Option<Vec<String>>,
    /// Sample data. When given, `{{paths}}` that are not in it are reported.
    pub data: Option<Value>,
    /// Component libraries: a name (such as a file name) → a source with
    /// `[component]` definitions, usable by the document.
    pub components: BTreeMap<String, String>,
    /// Language of the built-in texts (`es`, `es-MX`). English by default.
    pub lang: Option<String>,
    /// Built-in texts of yours, by `component.attribute`: see [`messages`].
    pub messages: BTreeMap<String, String>,
}

/// Result of [`parse`]: always a document, even for broken input.
#[derive(Clone, Debug, Serialize)]
pub struct Parsed {
    pub ast: Document,
    pub diagnostics: Vec<Diagnostic>,
}

/// Errors that stopped [`compile`] or [`format`].
#[derive(Clone, Debug)]
pub struct Error {
    /// Every diagnostic, errors first.
    pub diagnostics: Vec<Diagnostic>,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let errors: Vec<&Diagnostic> = self.diagnostics.iter().filter(|d| d.is_error()).collect();
        match errors.as_slice() {
            [] => f.write_str("bbxlang: no errors"),
            [first, rest @ ..] => {
                write!(f, "{first}")?;
                if !rest.is_empty() {
                    write!(f, " (and {} more)", rest.len())?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {}

/// Values as `{{value}}` and `[if]` read them, for renderers: props such as
/// the rows of a `[datagrid]` hold plain JSON.
pub mod value {
    pub use crate::eval::{push_int, text_of, to_text, truthy};
}

/// Version of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Parses a document. Never fails: syntax errors are diagnostics.
pub fn parse(source: &str) -> Parsed {
    let output = syntax::parser::parse(source);
    let mut diagnostics = output.diagnostics;
    diagnostics::locate(source, &mut diagnostics);
    Parsed {
        ast: output.document,
        diagnostics,
    }
}

/// Diagnostics while preparing a document: its own, and each library's.
struct Prepared {
    source: Arc<str>,
    document: Document,
    components: components::Components,
    diagnostics: Vec<Diagnostic>,
    libraries: Vec<(String, Arc<str>, Vec<Diagnostic>)>,
}

impl Prepared {
    /// Every diagnostic located, the document's first, then each library's.
    fn finish(self) -> Template {
        let mut diagnostics = self.diagnostics;
        diagnostics::locate(&self.source, &mut diagnostics);
        for (file, source, mut list) in self.libraries {
            diagnostics::locate(&source, &mut list);
            for diagnostic in &mut list {
                diagnostic.file = Some(file.clone());
            }
            diagnostics.extend(list);
        }
        Template::new(self.source, self.document, self.components, diagnostics)
    }

    /// The template alone, for output that shows whatever the errors.
    fn template(self) -> Template {
        Template::new(self.source, self.document, self.components, Vec::new())
    }
}

/// Whether the source may define a component or a style (`[component`,
/// `[style`, any case).
fn may_define(source: &str) -> bool {
    let bytes = source.as_bytes();
    memchr::memchr_iter(b'[', bytes).any(|i| {
        [&b"component"[..], b"style"].iter().any(|name| {
            bytes
                .get(i + 1..i + 1 + name.len())
                .is_some_and(|text| text.eq_ignore_ascii_case(name))
        })
    })
}

/// Parses the document and the host's component libraries, links them and,
/// with `check`, checks them.
#[cfg_attr(not(feature = "check"), allow(unused_variables))]
fn prepare(source: &str, options: &Options, check: bool) -> Prepared {
    let output = syntax::parser::parse(source);
    let mut document = output.document;
    let mut diagnostics = output.diagnostics;
    let source: Arc<str> = Arc::from(source);
    let mut libraries: Vec<components::Library> = Vec::new();
    let mut library_diagnostics: Vec<Vec<Diagnostic>> = Vec::new();
    for (file, library) in &options.components {
        let output = syntax::parser::parse(library);
        libraries.push(components::Library {
            file: file.clone(),
            source: Arc::from(library.as_str()),
            document: output.document,
        });
        library_diagnostics.push(output.diagnostics);
    }
    let components = if libraries.is_empty() && !may_define(&source) {
        components::Components::new()
    } else {
        // First the styles: a component has a copy of its content.
        let (styles, in_styles) = styles::link(&mut document, &mut libraries);
        let (mut components, linked) = components::link(&source, &mut document, &mut libraries);
        components.styles = styles;
        for diagnostic in in_styles.into_iter().chain(linked) {
            match libraries
                .iter()
                .position(|library| Some(&library.file) == diagnostic.file.as_ref())
            {
                Some(i) => library_diagnostics[i].push(diagnostic),
                None => diagnostics.push(diagnostic),
            }
        }
        components
    };
    #[cfg(feature = "check")]
    if check {
        diagnostics.extend(check::check(&document, options, &components, 0));
        for (i, (library, list)) in libraries.iter().zip(&mut library_diagnostics).enumerate() {
            list.extend(check::check(&library.document, options, &components, i as u32 + 1));
        }
    }
    Prepared {
        libraries: libraries
            .into_iter()
            .zip(library_diagnostics)
            .map(|(library, list)| (library.file, library.source, list))
            .collect(),
        source,
        document,
        components,
        diagnostics,
    }
}

/// Syntax and semantic diagnostics (unknown tags and attributes, invalid
/// values, unsafe URLs, unknown actions, …), sorted by position. Those of a
/// component library (`components`) have its `file`.
#[cfg(feature = "check")]
pub fn check(source: &str, options: &Options) -> Vec<Diagnostic> {
    prepare(source, options, true).finish().into_diagnostics()
}

/// [`check`] plus the lint rules (accessibility and quality advice).
#[cfg(feature = "lint")]
pub fn lint(source: &str, options: &LintOptions) -> Vec<Diagnostic> {
    let mut prepared = prepare(source, &options.options, true);
    let advice = lint::run(&prepared.document, source, &prepared.components.styles, options);
    prepared.diagnostics.extend(advice);
    prepared.finish().into_diagnostics()
}

/// Applies every automatic fix the linter offers.
#[cfg(feature = "lint")]
pub fn fix(source: &str, options: &LintOptions) -> String {
    let in_document: Vec<Diagnostic> = lint(source, options).into_iter().filter(|d| d.file.is_none()).collect();
    lint::apply_fixes(source, &in_document)
}

/// Formats a document. Refuses (with the errors) when it has syntax errors.
#[cfg(feature = "fmt")]
pub fn format(source: &str) -> Result<String, Error> {
    let parsed = parse(source);
    if parsed.diagnostics.iter().any(Diagnostic::is_error) {
        return Err(Error {
            diagnostics: parsed.diagnostics,
        });
    }
    Ok(fmt::format(&parsed.ast, source))
}

/// Compiles a document to evaluate it many times. Fails if it has errors;
/// warnings are available with [`Template::diagnostics`].
pub fn compile(source: &str) -> Result<Template, Error> {
    compile_with(source, &Options::default())
}

/// [`compile`] with [`Options`] (known actions, sample data, component
/// libraries).
pub fn compile_with(source: &str, options: &Options) -> Result<Template, Error> {
    let template = prepare(source, options, true).finish().localized(options);
    if template.diagnostics().iter().any(Diagnostic::is_error) {
        let mut diagnostics = template.into_diagnostics();
        diagnostics.sort_by_key(|d| d.severity);
        return Err(Error { diagnostics });
    }
    Ok(template)
}

/// A template whatever the errors, without diagnostics, for content that must
/// always show: broken markup is recovered and unsafe values are dropped.
pub fn compile_lossy(source: &str, options: &Options) -> Template {
    prepare(source, options, false).template().localized(options)
}

/// Renders plain text whatever the errors.
pub fn render_text(source: &str, data: &Value) -> String {
    render_text_with(source, data, &Options::default())
}

/// [`render_text`] with [`Options`]: `components` applies.
pub fn render_text_with(source: &str, data: &Value, options: &Options) -> String {
    compile_lossy(source, options).render_text(data)
}

/// The view tree whatever the errors: the document evaluated against `data`,
/// platform-neutral. Build any output from it (HTML, native views, …).
pub fn render_tree(source: &str, data: &Value) -> Tree<'static> {
    render_tree_with(source, data, &Options::default())
}

/// [`render_tree`] with [`Options`]: `components` applies.
pub fn render_tree_with(source: &str, data: &Value, options: &Options) -> Tree<'static> {
    compile_lossy(source, options).render_tree(data).into_owned()
}

/// What a document needs from the host, without rendering it: the data
/// paths it reads (`values`, normalized: `teams[].name`), their top-level keys
/// (`roots`) and the actions it calls, with the fields each form sends.
/// Follows `[each]` and the props of user components. Never fails.
pub fn deps(source: &str) -> Deps {
    deps_with(source, &Options::default())
}

/// [`deps()`] with [`Options`]: `components` applies.
pub fn deps_with(source: &str, options: &Options) -> Deps {
    compile_lossy(source, options).deps()
}
