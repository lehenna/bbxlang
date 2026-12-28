//! Colors of a style: one of the theme, or its components.

use serde::Serialize;

/// Colors of the theme, besides `chart-1` to `chart-6`.
pub const THEME: &[&str] = &[
    "primary",
    "secondary",
    "success",
    "warning",
    "error",
    "info",
    "muted",
    "fg",
    "bg",
    "surface",
    "border",
    "chart-1",
    "chart-2",
    "chart-3",
    "chart-4",
    "chart-5",
    "chart-6",
];

/// A color. Serializes as `{ "theme": "primary", "alpha": 0.1 }`,
/// `{ "rgb": [255, 0, 0] }` or `{ "current": true }`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Paint {
    #[serde(flatten)]
    pub base: Base,
    /// From 0 to 1.
    #[serde(skip_serializing_if = "opaque")]
    pub alpha: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Base {
    Theme(&'static str),
    Rgb([u8; 3]),
    /// The color of the text around.
    Current(bool),
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn opaque(alpha: &f64) -> bool {
    (*alpha - 1.0).abs() < 1e-9
}

/// The names of CSS.
#[rustfmt::skip]
#[allow(clippy::unreadable_literal)]
const NAMES: &[(&str, u32)] = &[
    ("aliceblue", 0xf0f8ff), ("antiquewhite", 0xfaebd7), ("aqua", 0x00ffff), ("aquamarine", 0x7fffd4), ("azure", 0xf0ffff),
    ("beige", 0xf5f5dc), ("bisque", 0xffe4c4), ("black", 0x000000), ("blanchedalmond", 0xffebcd), ("blue", 0x0000ff),
    ("blueviolet", 0x8a2be2), ("brown", 0xa52a2a), ("burlywood", 0xdeb887), ("cadetblue", 0x5f9ea0), ("chartreuse", 0x7fff00),
    ("chocolate", 0xd2691e), ("coral", 0xff7f50), ("cornflowerblue", 0x6495ed), ("cornsilk", 0xfff8dc), ("crimson", 0xdc143c),
    ("cyan", 0x00ffff), ("darkblue", 0x00008b), ("darkcyan", 0x008b8b), ("darkgoldenrod", 0xb8860b), ("darkgray", 0xa9a9a9),
    ("darkgreen", 0x006400), ("darkgrey", 0xa9a9a9), ("darkkhaki", 0xbdb76b), ("darkmagenta", 0x8b008b), ("darkolivegreen", 0x556b2f),
    ("darkorange", 0xff8c00), ("darkorchid", 0x9932cc), ("darkred", 0x8b0000), ("darksalmon", 0xe9967a), ("darkseagreen", 0x8fbc8f),
    ("darkslateblue", 0x483d8b), ("darkslategray", 0x2f4f4f), ("darkslategrey", 0x2f4f4f), ("darkturquoise", 0x00ced1), ("darkviolet", 0x9400d3),
    ("deeppink", 0xff1493), ("deepskyblue", 0x00bfff), ("dimgray", 0x696969), ("dimgrey", 0x696969), ("dodgerblue", 0x1e90ff),
    ("firebrick", 0xb22222), ("floralwhite", 0xfffaf0), ("forestgreen", 0x228b22), ("fuchsia", 0xff00ff), ("gainsboro", 0xdcdcdc),
    ("ghostwhite", 0xf8f8ff), ("gold", 0xffd700), ("goldenrod", 0xdaa520), ("gray", 0x808080), ("green", 0x008000),
    ("greenyellow", 0xadff2f), ("grey", 0x808080), ("honeydew", 0xf0fff0), ("hotpink", 0xff69b4), ("indianred", 0xcd5c5c),
    ("indigo", 0x4b0082), ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("lavender", 0xe6e6fa), ("lavenderblush", 0xfff0f5),
    ("lawngreen", 0x7cfc00), ("lemonchiffon", 0xfffacd), ("lightblue", 0xadd8e6), ("lightcoral", 0xf08080), ("lightcyan", 0xe0ffff),
    ("lightgoldenrodyellow", 0xfafad2), ("lightgray", 0xd3d3d3), ("lightgreen", 0x90ee90), ("lightgrey", 0xd3d3d3), ("lightpink", 0xffb6c1),
    ("lightsalmon", 0xffa07a), ("lightseagreen", 0x20b2aa), ("lightskyblue", 0x87cefa), ("lightslategray", 0x778899), ("lightslategrey", 0x778899),
    ("lightsteelblue", 0xb0c4de), ("lightyellow", 0xffffe0), ("lime", 0x00ff00), ("limegreen", 0x32cd32), ("linen", 0xfaf0e6),
    ("magenta", 0xff00ff), ("maroon", 0x800000), ("mediumaquamarine", 0x66cdaa), ("mediumblue", 0x0000cd), ("mediumorchid", 0xba55d3),
    ("mediumpurple", 0x9370db), ("mediumseagreen", 0x3cb371), ("mediumslateblue", 0x7b68ee), ("mediumspringgreen", 0x00fa9a), ("mediumturquoise", 0x48d1cc),
    ("mediumvioletred", 0xc71585), ("midnightblue", 0x191970), ("mintcream", 0xf5fffa), ("mistyrose", 0xffe4e1), ("moccasin", 0xffe4b5),
    ("navajowhite", 0xffdead), ("navy", 0x000080), ("oldlace", 0xfdf5e6), ("olive", 0x808000), ("olivedrab", 0x6b8e23),
    ("orange", 0xffa500), ("orangered", 0xff4500), ("orchid", 0xda70d6), ("palegoldenrod", 0xeee8aa), ("palegreen", 0x98fb98),
    ("paleturquoise", 0xafeeee), ("palevioletred", 0xdb7093), ("papayawhip", 0xffefd5), ("peachpuff", 0xffdab9), ("peru", 0xcd853f),
    ("pink", 0xffc0cb), ("plum", 0xdda0dd), ("powderblue", 0xb0e0e6), ("purple", 0x800080), ("rebeccapurple", 0x663399),
    ("red", 0xff0000), ("rosybrown", 0xbc8f8f), ("royalblue", 0x4169e1), ("saddlebrown", 0x8b4513), ("salmon", 0xfa8072),
    ("sandybrown", 0xf4a460), ("seagreen", 0x2e8b57), ("seashell", 0xfff5ee), ("sienna", 0xa0522d), ("silver", 0xc0c0c0),
    ("skyblue", 0x87ceeb), ("slateblue", 0x6a5acd), ("slategray", 0x708090), ("slategrey", 0x708090), ("snow", 0xfffafa),
    ("springgreen", 0x00ff7f), ("steelblue", 0x4682b4), ("tan", 0xd2b48c), ("teal", 0x008080), ("thistle", 0xd8bfd8),
    ("tomato", 0xff6347), ("turquoise", 0x40e0d0), ("violet", 0xee82ee), ("wheat", 0xf5deb3), ("white", 0xffffff),
    ("whitesmoke", 0xf5f5f5), ("yellow", 0xffff00), ("yellowgreen", 0x9acd32),
];

/// The names a color can have, for suggestions.
pub fn names() -> impl Iterator<Item = &'static str> {
    THEME
        .iter()
        .copied()
        .chain(["text", "current", "transparent"])
        .chain(NAMES.iter().map(|(name, _)| *name))
}

/// `primary`, `#hex`, `rgb(…)`, `hsl(…)`, a name of CSS, `current` or
/// `transparent`; any of them with `/ 10%` after.
pub fn paint(value: &str) -> Option<Paint> {
    // Out of the parentheses: `rgb(0 0 0 / 50%)` has its own.
    let split = value.rfind(')').map_or(0, |at| at + 1);
    if let Some(slash) = value[split..].find('/') {
        let (color, alpha) = (value[..split + slash].trim(), value[split + slash + 1..].trim());
        let mut paint = paint(color)?;
        paint.alpha *= ratio(alpha)?;
        return Some(paint);
    }
    let value = value.trim();
    if let Some(name) = THEME.iter().find(|name| **name == value) {
        return Some(solid(Base::Theme(name)));
    }
    // What everyone tries first for the color of the text.
    if value == "text" {
        return Some(solid(Base::Theme("fg")));
    }
    if let Some(digits) = value.strip_prefix('#') {
        return hex(digits);
    }
    if let Some((name, arguments)) = value.strip_suffix(')').and_then(|value| value.split_once('(')) {
        return function(name.trim(), arguments);
    }
    let name = value.to_ascii_lowercase();
    match &*name {
        "current" | "currentcolor" => Some(solid(Base::Current(true))),
        "transparent" => Some(Paint {
            base: Base::Rgb([0, 0, 0]),
            alpha: 0.0,
        }),
        name => {
            let at = NAMES.binary_search_by_key(&name, |(name, _)| name).ok()?;
            let [_, r, g, b] = NAMES[at].1.to_be_bytes();
            Some(solid(Base::Rgb([r, g, b])))
        }
    }
}

fn solid(base: Base) -> Paint {
    Paint { base, alpha: 1.0 }
}

/// `10%` or `0.1`, from 0 to 1.
fn ratio(text: &str) -> Option<f64> {
    let (number, scale) = match text.strip_suffix('%') {
        Some(number) => (number, 100.0),
        None => (text, 1.0),
    };
    let number = super::value::number(number.trim())? / scale;
    (0.0..=1.0).contains(&number).then_some(number)
}

fn hex(digits: &str) -> Option<Paint> {
    if !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let long: String = match digits.len() {
        3 | 4 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => digits.to_owned(),
        _ => return None,
    };
    let byte = |i: usize| u8::from_str_radix(&long[i * 2..i * 2 + 2], 16).ok();
    let alpha = if long.len() == 8 {
        f64::from((f64::from(byte(3)?) / 255.0 * 1000.0).round() as u16) / 1000.0
    } else {
        1.0
    };
    Some(Paint {
        base: Base::Rgb([byte(0)?, byte(1)?, byte(2)?]),
        alpha,
    })
}

/// `rgb(…)` and `hsl(…)`, with commas or without them.
fn function(name: &str, arguments: &str) -> Option<Paint> {
    let list: Vec<&str> = arguments
        .split([',', '/', ' '])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let (channels, alpha) = match list.as_slice() {
        [a, b, c] => ([*a, *b, *c], 1.0),
        [a, b, c, alpha] => ([*a, *b, *c], ratio(alpha)?),
        _ => return None,
    };
    let rgb = match name.to_ascii_lowercase().as_str() {
        "rgb" | "rgba" => {
            let mut rgb = [0; 3];
            for (channel, text) in rgb.iter_mut().zip(channels) {
                let value = match text.strip_suffix('%') {
                    Some(percent) => super::value::number(percent)? * 2.55,
                    None => super::value::number(text)?,
                };
                *channel = value.round().clamp(0.0, 255.0) as u8;
            }
            rgb
        }
        "hsl" | "hsla" => {
            let hue = super::value::number(channels[0].strip_suffix("deg").unwrap_or(channels[0]))?.rem_euclid(360.0);
            let part = |text: &str| Some(super::value::number(text.strip_suffix('%')?)?.clamp(0.0, 100.0) / 100.0);
            let (saturation, light) = (part(channels[1])?, part(channels[2])?);
            let reach = saturation * light.min(1.0 - light);
            [0.0, 8.0, 4.0].map(|n| {
                let k = (n + hue / 30.0) % 12.0;
                let value = light - reach * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
                (value * 255.0).round() as u8
            })
        }
        _ => return None,
    };
    Some(Paint {
        base: Base::Rgb(rgb),
        alpha,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_sorted() {
        assert!(NAMES.is_sorted_by(|a, b| a.0 < b.0));
        assert_eq!(NAMES.len(), 148);
    }

    #[test]
    fn reads_every_notation() {
        let rgb = |value: &str| match paint(value) {
            Some(Paint {
                base: Base::Rgb(rgb),
                alpha,
            }) => (rgb, alpha),
            other => panic!("{value}: {other:?}"),
        };
        assert_eq!(rgb("#f00"), ([255, 0, 0], 1.0));
        assert_eq!(rgb("#ff000080"), ([255, 0, 0], 0.502));
        assert_eq!(rgb("rgb(0 0 0 / 50%)"), ([0, 0, 0], 0.5));
        assert_eq!(rgb("rgba(1, 2, 3, 0.25)"), ([1, 2, 3], 0.25));
        assert_eq!(rgb("hsl(120 100% 25%)"), ([0, 128, 0], 1.0));
        assert_eq!(rgb("Tomato"), ([255, 99, 71], 1.0));
        assert_eq!(
            paint("primary / 10%"),
            Some(Paint {
                base: Base::Theme("primary"),
                alpha: 0.1
            })
        );
        for bad in [
            "",
            "primry",
            "#12",
            "url(x)",
            "rgb(1 2)",
            "primary / 200%",
            "red;x",
            "rgb(1 2 3",
            "a(b)c)",
        ] {
            assert_eq!(paint(bad), None, "{bad}");
        }
    }
}
