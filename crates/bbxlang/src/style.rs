//! Allow-list validation and reading of style values and URLs.
//!
//! Each kind of value is read into a type that says what it means
//! ([`Color`], [`Length`], [`Space`], [`Size`]), or `None` when it is invalid or
//! unsafe. The checker, the view tree and every renderer share them: a value
//! that passes `check` is exactly a value that renders, and a renderer only
//! decides how to draw it (`bbxlang-html` turns them into CSS).

pub const THEME_COLORS: &[&str] = &["primary", "secondary", "success", "warning", "error", "info", "muted"];
pub const SPACES: &[&str] = &["none", "xs", "sm", "md", "lg", "xl"];
pub const SIZES: &[&str] = &["xs", "sm", "md", "lg", "xl", "2xl"];
const UNITS: &[(&str, Unit)] = &[
    ("px", Unit::Px),
    ("rem", Unit::Rem),
    ("em", Unit::Em),
    ("%", Unit::Percent),
    ("vh", Unit::Vh),
    ("vw", Unit::Vw),
    ("ch", Unit::Ch),
];
const COLOR_FUNCTIONS: &[&str] = &["rgb", "rgba", "hsl", "hsla", "hwb", "oklch", "oklab", "lab", "lch"];

/// A color, with the names and notations of CSS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color<'a> {
    /// A color of the theme ([`THEME_COLORS`]).
    Theme(&'a str),
    /// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`, with its `#`.
    Hex(&'a str),
    /// `rgb(…)`, `hsl(…)`, `oklch(…)`, …, as written.
    Function(&'a str),
    /// A name such as `red`. Only its shape is known to be safe: a renderer
    /// that does not know it ignores it.
    Named(&'a str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Px,
    Rem,
    Em,
    Percent,
    Vh,
    Vw,
    Ch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Auto,
    /// A number without a unit is in pixels.
    Of(f64, Unit),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Space<'a> {
    /// A space of the theme ([`SPACES`]).
    Theme(&'a str),
    Length(Length),
}

/// A text size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size<'a> {
    /// A size of the theme ([`SIZES`]).
    Theme(&'a str),
    /// Classic BBCode: `1` (smallest) to `7`; `3` is the normal size.
    Classic(u8),
    Length(Length),
}

/// `#hex`, `rgb(…)`/`hsl(…)`, a CSS color name or a theme color.
pub fn color(value: &str) -> Option<Color<'_>> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        let valid = matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|c| c.is_ascii_hexdigit());
        return valid.then_some(Color::Hex(value));
    }
    if let Some(open) = value.find('(') {
        let name = &value[..open];
        let args = value[open + 1..].strip_suffix(')')?;
        let known = COLOR_FUNCTIONS.contains(&name.to_ascii_lowercase().as_str());
        let safe_args = args
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'.' | b',' | b'%' | b' ' | b'/' | b'-' | b'd' | b'e' | b'g'));
        return (known && safe_args).then_some(Color::Function(value));
    }
    if THEME_COLORS.contains(&value) {
        return Some(Color::Theme(value));
    }
    let name = (3..=30).contains(&value.len()) && value.bytes().all(|c| c.is_ascii_alphabetic());
    name.then_some(Color::Named(value))
}

/// `16px`, `2rem`, `50%`, a bare number (pixels) or `auto`.
pub fn length(value: &str) -> Option<Length> {
    let value = value.trim();
    if value == "auto" {
        return Some(Length::Auto);
    }
    let digits = value.bytes().take_while(|c| c.is_ascii_digit() || *c == b'.').count();
    let (number, unit) = value.split_at(digits);
    let number = number.parse::<f64>().ok()?;
    if unit.is_empty() {
        return Some(Length::Of(number, Unit::Px));
    }
    let (_, unit) = UNITS.iter().find(|(name, _)| *name == unit)?;
    Some(Length::Of(number, *unit))
}

/// `none xs sm md lg xl` (theme spacing) or a length.
pub fn space(value: &str) -> Option<Space<'_>> {
    let value = value.trim();
    if SPACES.contains(&value) {
        return Some(Space::Theme(value));
    }
    length(value).map(Space::Length)
}

/// Text size: a theme size, classic `1`–`7`, a percentage (`150`) or a length.
pub fn size(value: &str) -> Option<Size<'_>> {
    let value = value.trim();
    if SIZES.contains(&value) {
        return Some(Size::Theme(value));
    }
    if let Ok(number) = value.parse::<u32>() {
        return match number {
            1..=7 => Some(Size::Classic(number as u8)),
            8..=400 => Some(Size::Length(Length::Of(f64::from(number), Unit::Percent))),
            _ => None,
        };
    }
    // A bare number that is not one of those is not a size.
    if value.ends_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    length(value).map(Size::Length)
}

pub fn int(value: &str) -> Option<i64> {
    value.trim().parse().ok()
}

pub fn number(value: &str) -> Option<f64> {
    value.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

pub fn boolean(value: &str) -> Option<bool> {
    match value.trim() {
        "true" | "" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Letters, digits, `_` and `-`, starting with a letter or `_`.
pub fn ident(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && (bytes[0].is_ascii_alphabetic() || bytes[0] == b'_')
        && bytes
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

/// Action names: `save`, `cart.add`, `user:follow`.
pub fn action(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && (bytes[0].is_ascii_alphabetic() || bytes[0] == b'_')
        && bytes
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b':' | b'/'))
}

/// Space-separated class names.
pub fn classes(value: &str) -> bool {
    value.split_ascii_whitespace().all(|class| {
        class
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b':'))
    })
}

/// Why a URL is rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UrlError {
    Empty,
    Scheme(String),
    Character(char),
}

impl std::fmt::Display for UrlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UrlError::Empty => f.write_str("the URL is empty"),
            UrlError::Scheme(scheme) => write!(f, "`{scheme}:` URLs are not allowed"),
            UrlError::Character(c) => write!(f, "{c:?} is not allowed in URLs"),
        }
    }
}

const SAFE_SCHEMES: &[&str] = &["https", "http", "mailto", "tel"];
const SAFE_DATA: &[&str] = &[
    "data:image/png;base64,",
    "data:image/jpeg;base64,",
    "data:image/jpg;base64,",
    "data:image/gif;base64,",
    "data:image/webp;base64,",
    "data:image/avif;base64,",
];

/// Accepts relative URLs, `http(s):`, `mailto:`, `tel:` and base64 raster
/// images. Rejects `javascript:`, other `data:` URLs and every other scheme.
pub fn url(value: &str) -> Result<&str, UrlError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(UrlError::Empty);
    }
    if let Some(c) = value
        .chars()
        .find(|c| c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '`' | '\\' | ' '))
    {
        return Err(UrlError::Character(c));
    }
    let Some(scheme) = scheme(value) else {
        return Ok(value);
    };
    if SAFE_SCHEMES.contains(&scheme.as_str()) {
        return Ok(value);
    }
    let lower = value.to_ascii_lowercase();
    if scheme == "data" && SAFE_DATA.iter().any(|prefix| lower.starts_with(prefix)) {
        return Ok(value);
    }
    Err(UrlError::Scheme(scheme))
}

/// The scheme, if any: text before the first `:` when no `/`, `?` or `#` comes first.
fn scheme(value: &str) -> Option<String> {
    let end = value.find([':', '/', '?', '#'])?;
    if !value[end..].starts_with(':') {
        return None;
    }
    Some(value[..end].to_ascii_lowercase())
}

/// A date and time as ISO 8601 writes it: `2026-12-21`, `2026-12-21T18:00:00Z`,
/// `18:00`. Digits, `-`, `:`, `.`, `+`, `T`, `Z` and spaces only.
pub fn datetime(value: &str) -> bool {
    let value = value.trim();
    (1..=40).contains(&value.len())
        && value.starts_with(|c: char| c.is_ascii_digit())
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'-' | b':' | b'.' | b'+' | b'T' | b'Z' | b' '))
}

/// YouTube video id from an id or a `youtube.com`/`youtu.be` URL.
pub fn youtube_id(value: &str) -> Option<&str> {
    let value = value.trim();
    let is_id = |id: &str| {
        id.len() == 11
            && id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    };
    if is_id(value) {
        return Some(value);
    }
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))?;
    let rest = rest
        .strip_prefix("www.")
        .or_else(|| rest.strip_prefix("m."))
        .unwrap_or(rest);
    let candidate = if let Some(path) = rest.strip_prefix("youtu.be/") {
        path
    } else {
        let path = rest.strip_prefix("youtube.com/")?;
        if let Some(query) = path.strip_prefix("watch?") {
            query.split('&').find_map(|pair| pair.strip_prefix("v="))?
        } else {
            path.strip_prefix("embed/").or_else(|| path.strip_prefix("shorts/"))?
        }
    };
    let id = candidate.get(..11)?;
    is_id(id).then_some(id)
}

/// A Twitch channel (`name`) or video (`videos/123`), from its name or its URL.
pub fn twitch(value: &str) -> Option<String> {
    let value = value.trim();
    let path = match value.split_once("://") {
        Some(("https" | "http", rest)) => rest
            .strip_prefix("www.")
            .or_else(|| rest.strip_prefix("m."))
            .unwrap_or(rest)
            .strip_prefix("twitch.tv/")?,
        Some(_) => return None,
        None => value,
    };
    let path = path.split(['?', '#']).next()?.trim_end_matches('/');
    if let Some(id) = path.strip_prefix("videos/") {
        let ok = (1..=20).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_digit());
        return ok.then(|| format!("videos/{id}"));
    }
    let ok = (1..=25).contains(&path.len()) && path.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    ok.then(|| path.to_ascii_lowercase())
}

/// The rows of a zone of `[standings]`, from 1: `1-4` or `5`.
pub fn rows(value: &str) -> Option<(usize, usize)> {
    let (from, to) = value.split_once(['-', '–']).unwrap_or((value, value));
    let (from, to) = (from.trim().parse().ok()?, to.trim().parse().ok()?);
    (1 <= from && from <= to).then_some((from, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_colors() {
        assert!(color("#fff").is_some());
        assert!(color("rgb(0 0 0 / 50%)").is_some());
        assert_eq!(color("primary"), Some(Color::Theme("primary")));
        assert!(color("red").is_some());
        assert!(color("red;background:url(x)").is_none());
        assert!(color("expression(alert(1))").is_none());
        assert!(color("#ggg").is_none());
    }

    #[test]
    fn validates_lengths_and_sizes() {
        assert_eq!(length("12"), Some(Length::Of(12.0, Unit::Px)));
        assert_eq!(length("1.5rem"), Some(Length::Of(1.5, Unit::Rem)));
        assert!(length("2zz").is_none());
        assert!(length("").is_none());
        assert_eq!(space("md"), Some(Space::Theme("md")));
        assert_eq!(size("3"), Some(Size::Classic(3)));
        assert_eq!(size("150"), Some(Size::Length(Length::Of(150.0, Unit::Percent))));
        assert_eq!(size("lg"), Some(Size::Theme("lg")));
        assert!(size("0").is_none());
        assert!(size("1.5").is_none());
    }

    #[test]
    fn blocks_dangerous_urls() {
        assert!(url("https://example.com/a?b=c").is_ok());
        assert!(url("/relative/path").is_ok());
        assert!(url("mailto:ada@example.com").is_ok());
        assert!(url("data:image/png;base64,AAAA").is_ok());
        assert!(url("javascript:alert(1)").is_err());
        assert!(url("JaVaScRiPt:alert(1)").is_err());
        assert!(url("java\tscript:alert(1)").is_err());
        assert!(url("data:text/html,<script>").is_err());
        assert!(url("vbscript:x").is_err());
        assert!(url("\" onerror=\"x").is_err());
    }

    #[test]
    fn extracts_youtube_ids() {
        assert_eq!(youtube_id("dQw4w9WgXcQ"), Some("dQw4w9WgXcQ"));
        assert_eq!(
            youtube_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=1"),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(youtube_id("https://youtu.be/dQw4w9WgXcQ"), Some("dQw4w9WgXcQ"));
        assert_eq!(youtube_id("https://evil.com/dQw4w9WgXcQ"), None);
    }
}
