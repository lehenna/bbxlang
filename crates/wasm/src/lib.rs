//! WebAssembly bindings of the npm packages. The friendly API (types, errors,
//! defaults) lives in `packages/*/src`.
//!
//! Two modules are built from here, one per feature: `language` (`bbxlang`:
//! the language and its tools) and `html` (`@bbxlang/html`: the language and
//! the HTML renderer).
//!
//! Everything crosses the boundary as strings: data and options come in as
//! JSON, and structured results go out as JSON for `JSON.parse`. This is fast
//! and keeps the module small (no object marshalling code).

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen::prelude::*;

use bbxlang::Diagnostic;

#[cfg(feature = "html")]
use bbxlang_html::{Options, Template, compile_with};

#[cfg(not(feature = "html"))]
use bbxlang::{Options, Template, compile_with};

/// The options of the language, among those of this module.
#[cfg(feature = "html")]
fn language(options: &Options) -> &bbxlang::Options {
    &options.language
}

#[cfg(not(feature = "html"))]
fn language(options: &Options) -> &bbxlang::Options {
    options
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, JsError> {
    serde_json::to_string(value).map_err(|error| JsError::new(&error.to_string()))
}

/// JSON data; an empty string means no data.
fn data(json: &str) -> Result<Value, JsError> {
    if json.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(json).map_err(|error| JsError::new(&format!("invalid JSON data: {error}")))
}

/// JSON options; an empty string or `null` means the defaults.
fn options<T: DeserializeOwned + Default>(json: &str) -> Result<T, JsError> {
    if json.is_empty() || json == "null" {
        return Ok(T::default());
    }
    serde_json::from_str(json).map_err(|error| JsError::new(&format!("invalid options: {error}")))
}

#[wasm_bindgen]
pub fn version() -> String {
    bbxlang::VERSION.to_owned()
}

/// HTML; `options` is JSON (`classes` and `components` apply), or empty.
#[cfg(feature = "html")]
#[wasm_bindgen]
pub fn render(source: &str, data: &str, options: &str) -> Result<String, JsError> {
    Ok(bbxlang_html::render_with(
        source,
        &self::data(data)?,
        &self::options::<Options>(options)?,
    ))
}

/// The CSS of the `[style]`s; `options` is JSON (`components` applies), or empty.
#[cfg(feature = "html")]
#[wasm_bindgen]
pub fn css(source: &str, options: &str) -> Result<String, JsError> {
    Ok(bbxlang_html::css(source, &self::options::<Options>(options)?))
}

/// The view as JSON; `options` is JSON (`classes`, `components`, `keep`,
/// `links` and `withoutCss` apply), or empty.
#[cfg(feature = "html")]
#[wasm_bindgen(js_name = renderView)]
pub fn render_view(source: &str, data: &str, options: &str) -> Result<String, JsError> {
    to_json(&bbxlang_html::render_view(
        source,
        &self::data(data)?,
        &self::options::<Options>(options)?,
        &self::options::<bbxlang_html::ViewOptions>(options)?,
    ))
}

/// Plain text; `options` is JSON (`components` applies), or empty.
#[wasm_bindgen(js_name = renderText)]
pub fn render_text(source: &str, data: &str, options: &str) -> Result<String, JsError> {
    Ok(bbxlang::render_text_with(
        source,
        &self::data(data)?,
        language(&self::options::<Options>(options)?),
    ))
}

/// The view tree as JSON; `options` is JSON (`components` applies), or empty.
#[wasm_bindgen(js_name = renderTree)]
pub fn render_tree(source: &str, data: &str, options: &str) -> Result<String, JsError> {
    to_json(&bbxlang::render_tree_with(
        source,
        &self::data(data)?,
        language(&self::options::<Options>(options)?),
    ))
}

/// `{ values, roots, actions }` as JSON; `options` is JSON (`components`
/// applies), or empty.
#[wasm_bindgen]
pub fn deps(source: &str, options: &str) -> Result<String, JsError> {
    to_json(&bbxlang::deps_with(
        source,
        language(&self::options::<Options>(options)?),
    ))
}

/// The result of `compile`: a template, or the errors that stopped it
/// (`ok()` tells which).
#[wasm_bindgen(js_name = Template)]
pub struct WasmTemplate {
    inner: Result<Template, Vec<Diagnostic>>,
}

#[wasm_bindgen(js_class = Template)]
impl WasmTemplate {
    pub fn ok(&self) -> bool {
        self.inner.is_ok()
    }

    #[cfg(feature = "html")]
    pub fn render(&self, data: &str) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => Ok(template.render(&self::data(data)?)),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    /// The CSS of its `[style]`s: the same with any data.
    #[cfg(feature = "html")]
    pub fn css(&self) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => Ok(template.css().to_owned()),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    /// The view as JSON; `options` is JSON (`keep`, `links` and `withoutCss`),
    /// or empty.
    #[cfg(feature = "html")]
    #[wasm_bindgen(js_name = renderView)]
    pub fn render_view(&self, data: &str, options: &str) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => to_json(&template.render_view(&self::data(data)?, &self::options(options)?)),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    #[wasm_bindgen(js_name = renderText)]
    pub fn render_text(&self, data: &str) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => Ok(template.render_text(&self::data(data)?)),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    /// The user components it can use, as JSON.
    pub fn components(&self) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => to_json(&template.components().defs),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    /// The view tree as JSON.
    #[wasm_bindgen(js_name = renderTree)]
    pub fn render_tree(&self, data: &str) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => to_json(&template.render_tree(&self::data(data)?)),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    /// The data paths, roots and actions it depends on, as JSON.
    pub fn deps(&self) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => to_json(&template.deps()),
            Err(_) => Err(JsError::new("this document has errors")),
        }
    }

    /// Warnings of a template, or the errors that stopped it, as JSON.
    pub fn diagnostics(&self) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => to_json(template.diagnostics()),
            Err(diagnostics) => to_json(diagnostics),
        }
    }

    /// The document as JSON.
    #[cfg(feature = "language")]
    pub fn ast(&self) -> Result<String, JsError> {
        match &self.inner {
            Ok(template) => to_json(template.ast()),
            Err(_) => Ok("null".to_owned()),
        }
    }
}

#[wasm_bindgen]
pub fn compile(source: &str, options: &str) -> Result<WasmTemplate, JsError> {
    let options = self::options::<Options>(options)?;
    Ok(WasmTemplate {
        inner: compile_with(source, &options).map_err(|error| error.diagnostics),
    })
}

#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn parse(source: &str) -> Result<String, JsError> {
    to_json(&bbxlang::parse(source))
}

#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn check(source: &str, options: &str) -> Result<String, JsError> {
    to_json(&bbxlang::check(source, language(&self::options::<Options>(options)?)))
}

#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn lint(source: &str, options: &str) -> Result<String, JsError> {
    to_json(&bbxlang::lint(source, &self::options::<bbxlang::LintOptions>(options)?))
}

#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn fix(source: &str, options: &str) -> Result<String, JsError> {
    Ok(bbxlang::fix(source, &self::options::<bbxlang::LintOptions>(options)?))
}

#[cfg(feature = "language")]
#[derive(Serialize)]
struct Formatted<'a> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<String>,
    diagnostics: &'a [Diagnostic],
}

/// `{ ok, output?, diagnostics }` as JSON.
#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn format(source: &str) -> Result<String, JsError> {
    match bbxlang::format(source) {
        Ok(output) => to_json(&Formatted {
            ok: true,
            output: Some(output),
            diagnostics: &[],
        }),
        Err(error) => to_json(&Formatted {
            ok: false,
            output: None,
            diagnostics: &error.diagnostics,
        }),
    }
}

/// Every official component with its attributes (for editors and docs), as JSON.
#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn components() -> Result<String, JsError> {
    to_json(bbxlang::catalog::COMPONENTS)
}

/// Every property of a `[style]`, as JSON.
#[cfg(feature = "language")]
#[wasm_bindgen(js_name = styleProperties)]
pub fn style_properties() -> Result<String, JsError> {
    to_json(bbxlang::styles::PROPERTIES)
}

/// Every lint rule with its default level, as JSON.
#[cfg(feature = "language")]
#[wasm_bindgen(js_name = lintRules)]
pub fn lint_rules() -> Result<String, JsError> {
    to_json(bbxlang::lint::RULES)
}

/// `source` highlighted as HTML spans (`bbx-hl-*` classes). `options` is JSON
/// (`{"colors": {"tag": "#c6ff3d"}, "prefix": "bbx-hl-"}`) or empty.
#[cfg(feature = "html")]
#[wasm_bindgen]
pub fn highlight(source: &str, options: &str) -> Result<String, JsError> {
    let options: bbxlang_html::HighlightOptions = self::options(options)?;
    Ok(bbxlang_html::highlight_with(source, &options))
}

/// The `bbx-*` classes of each component, without the prefix, as JSON:
/// `[[name, [slot, …]], …]`.
#[cfg(feature = "html")]
#[wasm_bindgen]
pub fn slots() -> Result<String, JsError> {
    to_json(bbxlang_html::SLOTS)
}

/// `source` split into `{kind, start, end}` tokens, as JSON. Offsets count
/// UTF-16 code units, like JavaScript strings.
#[cfg(feature = "language")]
#[wasm_bindgen]
pub fn tokens(source: &str) -> Result<String, JsError> {
    #[derive(Serialize)]
    struct JsToken {
        kind: bbxlang::TokenKind,
        start: usize,
        end: usize,
    }
    let mut byte = 0;
    let mut unit = 0;
    let mut utf16 = |offset: usize| {
        unit += source[byte..offset].chars().map(char::len_utf16).sum::<usize>();
        byte = offset;
        unit
    };
    let tokens: Vec<JsToken> = bbxlang::tokens(source)
        .into_iter()
        .map(|token| JsToken {
            kind: token.kind,
            start: utf16(token.span.start()),
            end: utf16(token.span.end()),
        })
        .collect();
    to_json(&tokens)
}
