//! The host's extra classes.

use std::collections::BTreeMap;

use bbxlang::style;
use serde::Deserialize;

/// Extra classes for the HTML, set by the host (never by authors): slot →
/// classes, such as `{ "button": "btn", "button--primary": "btn-primary" }`.
///
/// A slot is a `bbx-*` class without its prefix (`card`, `card__title`,
/// `alert--warning`); its classes are added after it, never instead of it,
/// so the default theme keeps working. Slots and classes that are not valid
/// class names are ignored.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "BTreeMap<String, String>")]
pub struct Classes(Vec<(String, String)>);

impl Classes {
    pub fn new<S: Into<String>, C: Into<String>>(classes: impl IntoIterator<Item = (S, C)>) -> Self {
        let mut list: Vec<(String, String)> = classes
            .into_iter()
            .map(|(slot, classes)| (slot.into(), classes.into()))
            .filter_map(|(slot, classes)| {
                let classes = classes.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
                let valid_slot = !slot.is_empty()
                    && slot
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_'));
                (valid_slot && !classes.is_empty() && style::classes(&classes)).then_some((slot, classes))
            })
            .collect();
        list.sort_by(|a, b| a.0.cmp(&b.0));
        list.dedup_by(|a, b| a.0 == b.0);
        Self(list)
    }

    /// The extra classes of a slot.
    pub fn get(&self, slot: &str) -> Option<&str> {
        let i = self.0.binary_search_by(|(key, _)| key.as_str().cmp(slot)).ok()?;
        Some(&self.0[i].1)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<BTreeMap<String, String>> for Classes {
    fn from(map: BTreeMap<String, String>) -> Self {
        Self::new(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_are_validated() {
        let classes = Classes::new([
            ("button", "btn  btn-lg"),
            ("card__title", "title"),
            ("bad slot", "x"),
            ("alert", "x\"><script>"),
            ("empty", "  "),
        ]);
        assert_eq!(classes.get("button"), Some("btn btn-lg"));
        assert_eq!(classes.get("card__title"), Some("title"));
        assert_eq!(classes.get("bad slot"), None);
        assert_eq!(classes.get("alert"), None);
        assert_eq!(classes.get("empty"), None);
    }
}
