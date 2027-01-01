//! The texts that components show when a document does not give its own, in
//! the language of the host.
//!
//! A message is named `component.attribute`, such as `copy.label`. English is
//! the text of the catalog; the other languages are translations of it. Three
//! messages are not attributes: `spoiler.title`, `quote.wrote` (what follows
//! the author, with its space) and `youtube.title`.

use std::collections::BTreeMap;

const SPANISH: &[(&str, &str)] = &[
    ("breadcrumbs.label", "Ruta de navegación"),
    ("bracket.loser-label", "Perdedor de #{number}"),
    ("bracket.round-label", "Ronda {number}"),
    ("bracket.winner-label", "Ganador de #{number}"),
    ("copy.done", "Copiado"),
    ("copy.label", "Copiar"),
    ("filters.submit", "Aplicar"),
    ("modal.close", "Cerrar"),
    ("page-header.back-label", "Volver"),
    ("pagination.label", "Paginación"),
    ("pagination.next-label", "Siguiente"),
    ("pagination.prev-label", "Anterior"),
    ("quote.wrote", " escribió:"),
    ("spoiler.title", "Spoiler"),
    ("standings.name-label", "Nombre"),
    ("youtube.title", "Vídeo de YouTube"),
];

/// What the host chose. The default is English.
#[derive(Clone, Debug, Default)]
pub struct Messages {
    translation: &'static [(&'static str, &'static str)],
    overrides: BTreeMap<String, String>,
}

impl Messages {
    /// `lang` is a BCP 47 tag (`es`, `es-MX`): one without a translation is
    /// English. `overrides` win over it.
    pub fn new(lang: Option<&str>, overrides: &BTreeMap<String, String>) -> Self {
        let primary = lang.and_then(|lang| lang.split(['-', '_']).next());
        let translation = match primary {
            Some(code) if code.eq_ignore_ascii_case("es") => SPANISH,
            _ => &[],
        };
        Self {
            translation,
            overrides: overrides.clone(),
        }
    }

    /// The text of `component.attribute`, when it is not the English one.
    pub fn get(&self, component: &str, name: &str) -> Option<&str> {
        let is_it = |key: &str| key.split_once('.') == Some((component, name));
        if let Some((_, text)) = self.overrides.iter().find(|(key, _)| is_it(key)) {
            return Some(text);
        }
        let (_, text) = self.translation.iter().find(|(key, _)| is_it(key))?;
        Some(text)
    }
}
