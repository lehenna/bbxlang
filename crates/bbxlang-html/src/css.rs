//! Style values as CSS. [`bbxlang::style`] decides what is valid; this only
//! writes it: theme values become the variables of `bbxlang.css`.

use std::borrow::Cow;

use bbxlang::style::{self, Color, Length, Size, Space, Unit};

const CLASSIC_SIZES: [&str; 7] = [
    "x-small",
    "small",
    "medium",
    "large",
    "x-large",
    "xx-large",
    "xxx-large",
];

pub fn color(value: &str) -> Option<Cow<'_, str>> {
    Some(match style::color(value)? {
        Color::Theme(name) => Cow::Owned(format!("var(--bbx-{name})")),
        Color::Hex(css) | Color::Function(css) | Color::Named(css) => Cow::Borrowed(css),
    })
}

pub fn length(value: &str) -> Option<Cow<'_, str>> {
    let length = style::length(value)?;
    let value = value.trim();
    let bare = matches!(length, Length::Of(_, Unit::Px)) && !value.ends_with("px");
    Some(if bare && value != "0" {
        Cow::Owned(format!("{value}px"))
    } else {
        Cow::Borrowed(value)
    })
}

pub fn space(value: &str) -> Option<Cow<'_, str>> {
    match style::space(value)? {
        Space::Theme(name) => Some(Cow::Owned(format!("var(--bbx-space-{name})"))),
        Space::Length(_) => length(value),
    }
}

pub fn size(value: &str) -> Option<Cow<'_, str>> {
    match style::size(value)? {
        Size::Theme(name) => Some(Cow::Owned(format!("var(--bbx-text-{name})"))),
        Size::Classic(step) => Some(Cow::Borrowed(CLASSIC_SIZES[usize::from(step) - 1])),
        Size::Length(Length::Of(percent, Unit::Percent)) if !value.trim().ends_with('%') => {
            Some(Cow::Owned(format!("{percent}%")))
        }
        Size::Length(_) => length(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_css() {
        assert_eq!(color(" primary ").as_deref(), Some("var(--bbx-primary)"));
        assert_eq!(color("#FFF").as_deref(), Some("#FFF"));
        assert_eq!(length("12").as_deref(), Some("12px"));
        assert_eq!(length("0").as_deref(), Some("0"));
        assert_eq!(length("1.50rem").as_deref(), Some("1.50rem"));
        assert_eq!(space("md").as_deref(), Some("var(--bbx-space-md)"));
        assert_eq!(size("3").as_deref(), Some("medium"));
        assert_eq!(size("150").as_deref(), Some("150%"));
        assert_eq!(size("lg").as_deref(), Some("var(--bbx-text-lg)"));
        assert_eq!(size("50%").as_deref(), Some("50%"));
        assert_eq!(size("18px").as_deref(), Some("18px"));
    }
}
