//! The built-in texts in the language of the host.

use std::collections::BTreeMap;

use bbxlang::catalog::{COMPONENTS, Ty};
use bbxlang::{Messages, Options};
use bbxlang_html::ViewOptions;
use serde_json::{Value, json};

/// A document with every component that has a text of its own.
const SOURCE: &str = "[quote=Ada]q[/quote][spoiler]s[/spoiler][youtube id=dQw4w9WgXcQ]\
[page-header title=T back=/x][/page-header][filters][/filters]\
[pagination page=2 pages=3 href=?p={page}][modal id=m][/modal][copy]c[/copy]\
[standings rows={{rows}}][bracket matches={{matches}}]";

fn data() -> Value {
    json!({
        "rows": [{ "name": "x" }],
        "matches": [
            { "round": 1, "a": "x", "b": "y", "number": 1, "winnerTo": 3, "loserTo": 4 },
            { "round": 2, "aFrom": "W1", "bFrom": "L1", "number": 3 },
        ],
    })
}

fn html(lang: Option<&str>, messages: &[(&str, &str)]) -> String {
    let options = bbxlang_html::Options::from(Options {
        lang: lang.map(str::to_owned),
        messages: messages
            .iter()
            .map(|(key, text)| ((*key).to_owned(), (*text).to_owned()))
            .collect(),
        ..Options::default()
    });
    bbxlang_html::render_with(SOURCE, &data(), &options)
}

const ENGLISH: &[&str] = &[
    ">Spoiler<",
    "\"YouTube video\"",
    ">Back<",
    ">Apply<",
    "\"Pagination\"",
    "\"Previous\"",
    "\"Next\"",
    "\"Close\"",
    "\"Copy\"",
    "\"Copied\"",
    ">Name<",
    "Round 1",
    "Winner of #1",
    "Loser of #1",
];

#[test]
fn english_by_default() {
    for lang in [None, Some("en"), Some("xx")] {
        let out = html(lang, &[]);
        for text in ENGLISH {
            assert!(out.contains(text), "{text}: {out}");
        }
        // The CSS has the English one.
        assert!(!out.contains("data-bbx-wrote"), "{out}");
    }
}

#[test]
fn spanish() {
    for lang in ["es", "es-MX", "ES"] {
        let out = html(Some(lang), &[]);
        for text in [
            "data-bbx-wrote=\" escribió:\"",
            ">Volver<",
            ">Aplicar<",
            "\"Paginación\"",
            "\"Anterior\"",
            "\"Siguiente\"",
            "\"Cerrar\"",
            "\"Copiar\"",
            "\"Copiado\"",
            ">Nombre<",
            "Ronda 1",
            "Ganador de #1",
            "Perdedor de #1",
        ] {
            assert!(out.contains(text), "{text}: {out}");
        }
    }
}

#[test]
fn the_host_overrides_and_the_author_wins() {
    let out = html(
        Some("es"),
        &[("copy.label", "Copiar código"), ("spoiler.title", "Oculto")],
    );
    assert!(out.contains("\"Copiar código\"") && out.contains(">Oculto<"), "{out}");
    assert!(out.contains("\"Cerrar\""), "{out}");

    let written = bbxlang_html::render_with(
        "[modal id=m close=Done][/modal]",
        &Value::Null,
        &Options {
            lang: Some("es".to_owned()),
            ..Options::default()
        }
        .into(),
    );
    assert!(written.contains("\"Done\""), "{written}");
}

#[test]
fn compiled_documents_and_their_views_have_them() {
    let options = Options {
        lang: Some("es".to_owned()),
        ..Options::default()
    }
    .into();
    let template = bbxlang_html::compile_with("[copy]c[/copy][modal id=m][/modal]", &options).unwrap();
    let out = template.render(&Value::Null);
    assert!(out.contains("\"Copiar\"") && out.contains("\"Cerrar\""), "{out}");
    let view = serde_json::to_string(&template.render_view(&Value::Null, &ViewOptions::default())).unwrap();
    assert!(view.contains("Cerrar"), "{view}");
}

#[test]
fn every_text_of_the_catalog_has_its_spanish() {
    let spanish = Messages::new(Some("es"), &BTreeMap::new());
    let missing: Vec<String> = COMPONENTS
        .iter()
        .flat_map(|component| component.attrs.iter().map(move |attr| (component, attr)))
        // `#` is the same in both.
        .filter(|(_, attr)| attr.ty == Ty::Text && attr.default.is_some_and(|text| text != "#"))
        .filter(|(component, attr)| spanish.get(component.name, attr.name).is_none())
        .map(|(component, attr)| format!("{}.{}", component.name, attr.name))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}
