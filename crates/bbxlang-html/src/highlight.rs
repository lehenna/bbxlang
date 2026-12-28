//! bbxlang source highlighted as HTML: `<span class="bbx-hl-…">` elements whose
//! colors come from CSS variables (`--bbx-hl-tag`, …) in `bbxlang.css`, or, with
//! [`HighlightOptions::colors`], inline styles.
//!
//! `[code=bbx]` blocks in a document are highlighted with it automatically.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use bbxlang::{TokenKind, tokens};
use serde::Deserialize;

use crate::css;
use crate::escape::escape_into;

/// Options for [`highlight_with`].
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct HighlightOptions {
    /// Inline colors by token kind name (`{"tag": "#c6ff3d"}`), for places
    /// without the stylesheet, such as emails. Invalid colors are ignored.
    pub colors: BTreeMap<String, String>,
    /// Class prefix, `bbx-hl-` by default. Letters, digits, `-` and `_` only.
    pub prefix: Option<String>,
}

/// Highlights `source` as HTML spans with `bbx-hl-*` classes. The result is
/// escaped and safe to insert in a page, usually inside `<pre><code>`.
pub fn highlight(source: &str) -> String {
    highlight_with(source, &HighlightOptions::default())
}

/// [`highlight`] with a custom class prefix or inline colors.
pub fn highlight_with(source: &str, options: &HighlightOptions) -> String {
    let prefix = options
        .prefix
        .as_deref()
        .filter(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'))
        .unwrap_or("bbx-hl-");
    let colors: BTreeMap<TokenKind, String> = options
        .colors
        .iter()
        .filter_map(|(name, color)| Some((TokenKind::from_name(name)?, css::color(color)?.into_owned())))
        .collect();

    let mut out = String::with_capacity(source.len() * 2);
    let mut last = 0;
    for token in tokens(source) {
        escape_into(&mut out, &source[last..token.span.start()]);
        let _ = write!(out, "<span class=\"{prefix}{}\"", token.kind.name());
        if let Some(color) = colors.get(&token.kind) {
            out.push_str(" style=\"color:");
            escape_into(&mut out, color);
            out.push('"');
        }
        out.push('>');
        escape_into(&mut out, &source[token.span.start()..token.span.end()]);
        out.push_str("</span>");
        last = token.span.end();
    }
    escape_into(&mut out, &source[last..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_is_escaped_and_colors_validated() {
        let html = highlight("<b>[b]x[/b]");
        assert!(html.starts_with("&lt;b&gt;<span class=\"bbx-hl-punctuation\">[</span>"));
        let mut options = HighlightOptions::default();
        options.colors.insert("tag".into(), "#c6ff3d".into());
        options.colors.insert("string".into(), "red;background:url(x)".into());
        let html = highlight_with("[b x=y]", &options);
        assert!(html.contains("<span class=\"bbx-hl-tag\" style=\"color:#c6ff3d\">b</span>"));
        assert!(!html.contains("background"));
    }
}
