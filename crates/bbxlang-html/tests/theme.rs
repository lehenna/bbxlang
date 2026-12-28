//! `bbxlang.css` has the styles of `crates/bbxlang/theme/theme.bbx`.
//! `BBX_UPDATE=1 cargo test -p bbxlang-html --test theme` writes them.

use std::fs;

use bbxlang_html::{SLOTS, theme_css};

const CSS: &str = "../../packages/html/styles/bbxlang.css";
const START: &str = "/* styles:start";
const END: &str = "/* styles:end */";

#[test]
fn css_is_the_theme() {
    // Not in the published crate.
    let Ok(css) = fs::read_to_string(CSS) else {
        return;
    };
    let css = css.replace('\r', "");
    let (before, rest) = css.split_once(START).unwrap();
    let (_, after) = rest.split_once(END).unwrap();
    let expected = format!(
        "{before}{START} — generated from crates/bbxlang/theme/theme.bbx: see its first lines */\n{}{END}{after}",
        theme_css()
    );
    if std::env::var_os("BBX_UPDATE").is_some() {
        fs::write(CSS, &expected).unwrap();
    } else {
        assert!(
            css == expected,
            "out of date: BBX_UPDATE=1 cargo test -p bbxlang-html --test theme"
        );
    }
}

#[test]
fn every_style_is_for_a_part_of_a_component() {
    let slots: Vec<&str> = SLOTS.iter().flat_map(|(_, slots)| slots.iter().copied()).collect();
    for style in bbxlang::theme::styles() {
        let name = style.name.as_str();
        let part = match name.split_once("--") {
            Some((component, option)) => option
                .split_once("__")
                .map(|(option, part)| [format!("{component}--{option}"), format!("{component}__{part}")]),
            None => None,
        };
        match part {
            Some(both) if !slots.contains(&name) => {
                assert!(both.iter().all(|slot| slots.contains(&slot.as_str())), "{name}");
            }
            _ => assert!(slots.contains(&name), "{name}"),
        }
    }
}
