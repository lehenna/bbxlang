//! The default theme's tokens.

use crate::styles::{Style, read_library};

/// The default theme as design tokens (JSON): colors with light and dark
/// values, spaces, text sizes, screens, radius, fonts and highlighting colors.
/// Renderers read it: the `bbxlang.css` of `bbxlang-html` is generated from it.
pub const TOKENS: &str = include_str!("../theme/tokens.json");

/// The default theme as a source of styles: `[style] card { … } [/style]`.
/// See [`styles`].
pub const STYLES: &str = include_str!("../theme/theme.bbx");

/// The styles of the default theme: how the parts of each component look.
///
/// `card` is the component, `card__title` a part of it, `alert--error` it with
/// that option, and `step--done__marker` a part of one with that option. An
/// element has those that apply to it in this order, under its own styles.
///
/// ```
/// let theme = bbxlang::theme::styles();
/// let card = theme.iter().find(|style| style.name == "card").unwrap();
/// assert!(card.rules[0].set.get("border-top-width").is_some());
/// ```
pub fn styles() -> Vec<Style> {
    let mut diags = Vec::new();
    let styles = read_library(STYLES, &mut diags);
    debug_assert!(diags.is_empty(), "{diags:?}");
    styles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styles::SCREENS;

    #[test]
    fn screens_are_those_of_media() {
        let tokens: serde_json::Value = serde_json::from_str(TOKENS).unwrap();
        for (name, width) in SCREENS {
            assert_eq!(tokens["screen"][name], format!("{width}px"));
        }
        assert_eq!(tokens["screen"].as_object().unwrap().len(), SCREENS.len());
    }

    #[test]
    fn styles_have_no_errors() {
        let mut diags = Vec::new();
        assert!(read_library(STYLES, &mut diags).len() > 100);
        assert_eq!(diags, []);
    }

    #[test]
    fn tokens_are_json() {
        let tokens: serde_json::Value = serde_json::from_str(TOKENS).unwrap();
        assert_eq!(tokens["version"], 1);
        assert_eq!(tokens["color"]["primary"]["dark"], "#818cf8");
    }
}
