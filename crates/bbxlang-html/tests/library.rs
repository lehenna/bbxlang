//! What the components of a page do with missing values, with their icons,
//! and where a `[bracket]` puts its matches.

use bbxlang_html::{Template, ViewOptions, render};
use serde_json::{Value, json};

fn html(source: &str) -> String {
    render(source, &data())
}

fn compiled(source: &str) -> String {
    let options = bbxlang_html::Options::default();
    let template = Template::with_options(bbxlang::compile_lossy(source, &options.language), &options);
    template.render(&data())
}

fn data() -> Value {
    json!({ "e": "", "n": null, "v": "b", "list": ["a", "c"], "yes": true })
}

#[test]
fn a_missing_value_renders_nothing() {
    for source in [
        "[badge]{{n}}[/badge]",
        "[badge icon=check]{{e}}[/badge]",
        "[stat label=Prize value={{n}}]",
        "[fact=Region]{{e}}[/fact]",
        "[item={{n}}]",
        "[event={{e}}]",
        "[message=Ana]{{n}}[/message]",
        "[file={{n}} href={{e}}]",
        "[track={{e}}]",
        "[logo={{n}}]",
        "[twitch={{n}}]",
        "[countdown={{n}}]",
        "[rating={{n}}]",
        "[progress value={{n}}]",
        "[empty-state]",
        "[section-header={{n}}]",
        "[page-header={{e}}]",
        "[hero={{e}}]",
        "[icon={{n}}]",
        "[icon=not-an-icon]",
        "[pagination page=1 pages=0]",
        "[crumb={{n}}][/crumb]",
        "[menu-item=/a]{{n}}[/menu-item]",
    ] {
        assert_eq!(html(source), "", "{source}");
        let compiled = compiled(source);
        assert_eq!(compiled, "", "compiled: {source}");
    }
}

#[test]
fn parts_without_a_value_are_not_there() {
    let card = html("[card title={{e}} sub={{n}} badge={{e}}]x[/card]");
    assert!(!card.contains("card__header"), "{card}");
    let item = html("[item=Ana sub={{e}} image={{n}} href={{e}}][/item]");
    assert!(
        !item.contains("<img") && !item.contains("<a") && !item.contains("item__sub"),
        "{item}"
    );
}

#[test]
fn a_dynamic_value_chooses_static_options() {
    for (source, chosen) in [
        (
            "[field name=a type=select options=\"a, b\" value={{v}}]",
            "value=\"b\" selected",
        ),
        (
            "[field name=a type=radio options=\"a, b\" value={{v}}]",
            "value=\"b\" checked",
        ),
        (
            "[field name=a type=checkboxes options=\"a, b, c\" value={{list}}]",
            "value=\"c\" checked",
        ),
        (
            "[field name=a type=select multiple options=\"a, b, c\" value={{list}}]",
            "value=\"c\" selected",
        ),
        (
            "[field name=a type=checkboxes options=\"a, b, c\" value=\"a, c\"]",
            "value=\"c\" checked",
        ),
    ] {
        assert!(html(source).contains(chosen), "{source}: {}", html(source));
        let compiled = compiled(source);
        assert!(compiled.contains(chosen), "compiled {source}: {compiled}");
    }
}

#[test]
fn an_app_can_draw_the_icons() {
    let keep = ViewOptions {
        keep: vec!["icon".to_owned()],
        ..ViewOptions::default()
    };
    let view = bbxlang_html::render_view(
        "[icon=mine][badge icon=trophy]x[/badge][button href=/a icon=other]y[/button]",
        &data(),
        &bbxlang_html::Options::default(),
        &keep,
    );
    let view = serde_json::to_string(&view).unwrap();
    for name in ["mine", "trophy", "other"] {
        assert!(view.contains(&format!("\"name\":\"{name}\"")), "{name}: {view}");
    }
}

/// The place of each match, as `(column, row)`, and the lines.
fn places(source: &str) -> (Vec<(f64, f64)>, usize) {
    let html = html(source);
    let number = |text: &str, name: &str| -> f64 {
        let rest = text.split_once(name).unwrap().1;
        rest.split([';', '"']).next().unwrap().parse().unwrap()
    };
    let places = html
        .split("bbx-bracket__match\"")
        .skip(1)
        .map(|part| (number(part, "--bbx-x:"), number(part, "--bbx-y:")))
        .collect();
    let lines = html
        .split_once("<path d=\"M84")
        .map_or(0, |(_, rest)| rest.split('"').next().unwrap().matches('M').count() + 1);
    (places, lines)
}

#[test]
fn a_match_is_beside_those_that_lead_to_it() {
    let (places, lines) = places(
        "[bracket][round][matchup a=A][matchup a=B][matchup a=C][matchup a=D][/round]\
         [round][matchup a=E][matchup a=F][/round][round][matchup a=G][/round][/bracket]",
    );
    assert_eq!(
        places,
        [
            (0.0, 0.5),
            (0.0, 1.5),
            (0.0, 2.5),
            (0.0, 3.5),
            (1.0, 1.0),
            (1.0, 3.0),
            (2.0, 2.0)
        ]
    );
    assert_eq!(lines, 6);
}

#[test]
fn matches_never_overlap() {
    let sources = [
        // The two feeders of #3 are far away, and #4 has none.
        "[bracket][round][matchup number=1 winner-to=4][matchup number=2 winner-to=3][matchup number=9 winner-to=3][/round]\
         [round][matchup number=3][matchup number=4][matchup number=5][/round][/bracket]",
        "[bracket][round side=upper][matchup number=1 winner-to=3 loser-to=4][matchup number=2 winner-to=3 loser-to=4][/round]\
         [round side=upper][matchup number=3 winner-to=6 loser-to=5][/round]\
         [round side=lower][matchup number=4 winner-to=5][/round][round side=lower][matchup number=5 winner-to=6][/round]\
         [round side=final][matchup number=6][matchup number=7][/round][/bracket]",
    ];
    for source in sources {
        let (places, _) = places(source);
        for (i, a) in places.iter().enumerate() {
            for b in &places[i + 1..] {
                assert!(
                    (a.0 - b.0).abs() >= 1.0 || (a.1 - b.1).abs() >= 1.0,
                    "{source}: {places:?}"
                );
            }
        }
    }
}

#[test]
fn sources_are_said_from_either_end() {
    let to = "[matchup number=1 a=A b=B winner-to=2][/round][round][matchup number=2 a=C][/round][/bracket]";
    let from = "[matchup number=1 a=A b=B][/round][round][matchup number=2 a=C b-from=W1][/round][/bracket]";
    for (source, label) in [
        (format!("[bracket][round]{to}"), "Winner of #1"),
        (format!("[bracket][round]{from}"), "Winner of #1"),
        (
            format!("[bracket winner-label=\"Ganador de {{number}}\"][round]{to}"),
            "Ganador de 1",
        ),
        (
            format!("[bracket][round]{}", from.replace("W1", "\"Last year\"")),
            "Last year",
        ),
    ] {
        assert!(html(&source).contains(label), "{source}: {}", html(&source));
    }
}

/// A cycle, a match that leads to itself or to none, and data that is wrong.
#[test]
fn a_wrong_bracket_still_renders() {
    for source in [
        "[bracket][round][matchup number=1 winner-to=1][matchup number=2 winner-to=3][/round][round][matchup number=3 winner-to=2 loser-to=99][/round][/bracket]",
        "[bracket matches={{yes}}]",
        "[bracket matches={{list}}]",
        "[bracket][round][/round][round=a]text[/round][/bracket]",
        "[bracket][/bracket]",
    ] {
        assert!(
            !html(source).contains("NaN") && !html(source).contains("inf"),
            "{source}"
        );
    }
}
