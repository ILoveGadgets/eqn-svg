//! Property tests of figure-base's writers: XML escaping, fixed-point numbers and the
//! SVG serialiser. The XML checker is eqn-svg's, which its property tests and fuzz
//! targets share, so all three agree on what a balanced document is.
//!
//! The RNG seed is fixed; `PROPTEST_CASES` sets the number of cases (256 by default).
//! A failure is saved to `figure-base/proptest-regressions/`.

#[path = "../../eqn-svg/tests/common/xml.rs"]
mod xml;

use figure_base::num::fmt_fixed;
use figure_base::xml::escape_xml;
use figure_base::{
    Anchor, ColourMode, ColourRole, FontRole, FontStacks, Item, Paint, Palette, PathOp, Point,
    Scene, Stroke, SvgOptions, to_svg,
};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};
use xml::check_xml_balanced;

fn config() -> ProptestConfig {
    ProptestConfig {
        rng_seed: RngSeed::Fixed(0xA6),
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/proptest-regressions/properties.txt"
        )))),
        ..ProptestConfig::default()
    }
}

/// Whether XML 1.0 allows `c` in a document.
fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// The five entities `escape_xml` writes, read back. Any other `&` is an error.
fn unescape(s: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let (entity, c) = [
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&amp;", '&'),
            ("&quot;", '"'),
            ("&apos;", '\''),
            ("&#13;", '\r'),
        ]
        .into_iter()
        .find(|(e, _)| rest.starts_with(e))
        .ok_or_else(|| format!("a bare & in {s:?}"))?;
        out.push(c);
        rest = &rest[entity.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The attributes whose values are numbers, and `d`, whose numbers sit among its
/// command letters.
const NUMERIC: &[&str] = &[
    "width",
    "height",
    "viewBox",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "cx",
    "cy",
    "r",
    "font-size",
    "stroke-width",
    "stroke-dasharray",
    "d",
];

/// Whether `n` is a number as `fmt_fixed` writes it: digits, perhaps a sign and a
/// fraction, and never a negative zero.
fn is_fixed(n: &str) -> bool {
    let digits = n.strip_prefix('-').unwrap_or(n);
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, "0"));
    let all = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    all(whole)
        && all(frac)
        && !(n.starts_with('-') && digits.bytes().all(|b| b == b'0' || b == b'.'))
}

/// Every number in an attribute of `svg` is fixed-point: no `inf`, `NaN`, exponent or
/// `-0`. Values are found as `name="…"`; `"` never occurs unescaped elsewhere.
fn check_numbers(svg: &str) -> Result<(), String> {
    let mut rest = svg;
    while let Some(eq) = rest.find("=\"") {
        let name = rest[..eq].rsplit([' ', '<']).next().unwrap_or("");
        let value_and_more = &rest[eq + 2..];
        let end = value_and_more.find('"').ok_or("an unclosed attribute")?;
        let value = &value_and_more[..end];
        if NUMERIC.contains(&name) {
            // An empty path or dash list writes no number.
            for n in value.split(' ').filter(|n| !n.is_empty()) {
                let command = name == "d" && matches!(n, "M" | "L" | "Q" | "C" | "Z");
                if !command && !is_fixed(n) {
                    return Err(format!("{name}=\"{value}\" holds {n:?}"));
                }
            }
        }
        rest = &value_and_more[end + 1..];
    }
    Ok(())
}

/// Text of every kind: ASCII, the five escaped characters, controls, non-characters,
/// combining marks and astral characters.
fn text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        4 => proptest::char::range(' ', '~'),
        2 => prop::sample::select(vec!['<', '>', '&', '"', '\'', '\t', '\n', '\r']),
        2 => proptest::char::range('\u{0}', '\u{1f}'),
        1 => prop::sample::select(vec!['\u{7f}', '\u{85}', '\u{fffe}', '\u{ffff}', '\u{fffd}']),
        1 => proptest::char::range('\u{300}', '\u{36f}'),
        1 => proptest::char::range('\u{1f600}', '\u{1f64f}'),
        1 => any::<char>(),
    ];
    prop::collection::vec(piece, 0..40).prop_map(|cs| cs.into_iter().collect())
}

/// A coordinate: ordinary, huge, tiny, or not finite.
fn coord() -> impl Strategy<Value = f64> {
    prop_oneof![
        4 => -1000.0..1000.0f64,
        1 => prop::sample::select(vec![
            0.0,
            -0.0,
            f64::MAX,
            f64::MIN,
            f64::MIN_POSITIVE,
            -f64::MIN_POSITIVE,
            5e-324,
            1e300,
            -1e300,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ]),
        1 => any::<f64>(),
    ]
}

fn point() -> impl Strategy<Value = Point> {
    (coord(), coord()).prop_map(|(x, y)| Point { x, y })
}

fn paint() -> impl Strategy<Value = Paint> {
    prop_oneof![
        prop_oneof![
            Just(ColourRole::Foreground),
            Just(ColourRole::Background),
            Just(ColourRole::Grid),
            Just(ColourRole::Muted),
            any::<u8>().prop_map(ColourRole::Series),
        ]
        .prop_map(Paint::Role),
        any::<(u8, u8, u8)>().prop_map(|(r, g, b)| Paint::Rgb(r, g, b)),
    ]
}

fn stroke() -> impl Strategy<Value = Stroke> {
    (
        paint(),
        coord(),
        prop::option::of(prop::collection::vec(coord(), 0..4)),
    )
        .prop_map(|(paint, width, dash)| Stroke { paint, width, dash })
}

fn path_op() -> impl Strategy<Value = PathOp> {
    prop_oneof![
        point().prop_map(PathOp::Move),
        point().prop_map(PathOp::Line),
        (point(), point()).prop_map(|(c, p)| PathOp::Quad(c, p)),
        (point(), point(), point()).prop_map(|(a, b, p)| PathOp::Cubic(a, b, p)),
        Just(PathOp::Close),
    ]
}

fn font_role() -> impl Strategy<Value = FontRole> {
    prop::sample::select(vec![
        FontRole::Text,
        FontRole::MathItalic,
        FontRole::MathUpright,
        FontRole::MathSymbol,
        FontRole::MathBold,
        FontRole::Mono,
    ])
}

fn anchor() -> impl Strategy<Value = Anchor> {
    prop::sample::select(vec![Anchor::Start, Anchor::Middle, Anchor::End])
}

fn leaf() -> impl Strategy<Value = Item> {
    prop_oneof![
        (point(), point(), stroke()).prop_map(|(a, b, stroke)| Item::Line { a, b, stroke }),
        (
            prop::collection::vec(path_op(), 0..6),
            prop::option::of(stroke()),
            prop::option::of(paint())
        )
            .prop_map(|(ops, stroke, fill)| Item::Path { ops, stroke, fill }),
        (
            point(),
            coord(),
            prop::option::of(stroke()),
            prop::option::of(paint())
        )
            .prop_map(|(c, r, stroke, fill)| Item::Circle { c, r, stroke, fill }),
        (point(), text(), font_role(), coord(), anchor(), paint()).prop_map(
            |(at, text, role, size, anchor, paint)| Item::Text {
                at,
                text,
                role,
                size,
                anchor,
                paint,
            }
        ),
    ]
}

/// Group classes, the writer's crisp ones and hostile ones among them.
const CLASSES: &[&str] = &[
    "", "eqn", "axis", "tick", "frame", "a<b", "x\"y", "&amp", "\u{1}z",
];

fn items() -> impl Strategy<Value = Vec<Item>> {
    let item = leaf().prop_recursive(4, 64, 6, |inner| {
        (
            prop::sample::select(CLASSES),
            prop::collection::vec(inner, 0..6),
        )
            .prop_map(|(class, items)| Item::Group { class, items })
    });
    prop::collection::vec(item, 0..8)
}

fn scene() -> impl Strategy<Value = Scene> {
    (coord(), coord(), coord(), items()).prop_map(|(width, height, baseline, items)| Scene {
        width,
        height,
        baseline,
        items,
    })
}

fn palette() -> impl Strategy<Value = Palette> {
    (any::<[(u8, u8, u8); 4]>(), any::<[(u8, u8, u8); 8]>()).prop_map(|(base, series)| Palette {
        foreground: base[0],
        background: base[1],
        grid: base[2],
        muted: base[3],
        series,
    })
}

#[test]
fn carriage_return_escaped() {
    assert_eq!(escape_xml("a\rb"), "a&#13;b");
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn escape_xml_round_trips(s in text()) {
        let escaped = escape_xml(&s);
        let kept: String = s.chars().filter(|&c| xml_char(c)).collect();
        prop_assert_eq!(unescape(&escaped), Ok(kept));
        prop_assert!(!escaped.contains(['<', '>', '"', '\'']), "{escaped:?}");
        let doc = format!("<t a=\"{escaped}\">{escaped}</t>");
        prop_assert_eq!(check_xml_balanced(&doc), Ok(()));
    }

    #[test]
    fn fmt_fixed_never_exponent_or_negative_zero(
        v in prop_oneof![
            8 => any::<u64>().prop_map(f64::from_bits),
            1 => prop::sample::select(vec![
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NAN,
                -f64::NAN,
                -0.0,
                f64::MAX,
                f64::MIN,
            ]),
        ],
        places in prop_oneof![0u8..8, any::<u8>()],
    ) {
        let s = fmt_fixed(v, places);
        if !v.is_finite() {
            prop_assert_eq!(s, "0");
            return Ok(());
        }
        let digits = s.strip_prefix('-').unwrap_or(&s);
        let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
        prop_assert!(
            !whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit()),
            "{v:e} at {places}: {s}"
        );
        prop_assert!(frac.bytes().all(|b| b.is_ascii_digit()), "{v:e} at {places}: {s}");
        prop_assert_eq!(frac.len(), usize::from(places), "{:e}: {}", v, s);
        prop_assert_eq!(digits.contains('.'), places > 0, "{:e}: {}", v, s);
        prop_assert!(
            !(s.starts_with('-') && digits.bytes().all(|b| b == b'0' || b == b'.')),
            "negative zero: {v:e} at {places}: {s}"
        );
        // It is the value, rounded to `places`.
        let back: f64 = s.parse().unwrap();
        let tolerance = 0.5 * 10f64.powi(-i32::from(places)) + v.abs() * f64::EPSILON;
        prop_assert!((back - v).abs() <= tolerance, "{v:e} at {places}: {s}");
    }

    #[test]
    fn to_svg_is_balanced_for_any_scene(
        scene in scene(),
        resolved in any::<bool>(),
        palette in palette(),
        class in prop::option::of(text()),
        label in prop::option::of(text()),
        fonts in prop::option::of(prop::collection::vec(text(), 4)),
        precision in prop_oneof![0u8..6, any::<u8>()],
    ) {
        let colours = if resolved {
            ColourMode::Resolved(palette)
        } else {
            ColourMode::Themeable(palette)
        };
        let fonts = match &fonts {
            Some(f) => FontStacks {
                math_italic: &f[0],
                math_upright: &f[1],
                math_bold: &f[2],
                mono: &f[3],
            },
            None => FontStacks::BUILTIN,
        };
        let opts = SvgOptions {
            colours,
            class: class.as_deref(),
            label: label.as_deref(),
            precision,
            fonts,
        };
        let svg = to_svg(&scene, &opts);
        prop_assert_eq!(check_xml_balanced(&svg), Ok(()), "{}", svg);
        prop_assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
        prop_assert_eq!(&svg, &to_svg(&scene, &opts));
        prop_assert_eq!(check_numbers(&svg), Ok(()), "{}", svg);
    }
}

fn format_char() -> impl Strategy<Value = char> {
    prop_oneof![
        6 => Just('%'),
        4 => proptest::char::range('0', '9'),
        3 => proptest::sample::select(vec!['-', '+', ' ', '#', '0', '.', '*']),
        4 => proptest::sample::select(vec!['d', 'i', 'f', 'e', 'g', 's', 'l', 'x']),
        1 => Just('é'),
        1 => Just('€'),
        2 => proptest::char::range('a', 'z'),
    ]
}

/// A run of 2 to 25 digits, so that widths and precisions with several digits, some
/// beyond `MAX_WIDTH` and some beyond `u64`, come up often.
fn digit_run() -> impl Strategy<Value = Vec<char>> {
    proptest::collection::vec(proptest::char::range('0', '9'), 2..=25)
}

/// A format of single characters with, now and then, a `%`, a digit run and a
/// conversion, so that the run is a width or a precision.
fn format_text() -> impl Strategy<Value = String> {
    let single = proptest::collection::vec(format_char(), 0..40)
        .prop_map(|chars| chars.into_iter().collect::<String>());
    let wide = (
        proptest::collection::vec(format_char(), 0..8),
        proptest::sample::select(vec!["%", "%-", "%0", "%.", "%+", "%#", "%-."]),
        digit_run(),
        proptest::sample::select(vec!["", ".", ".5", ".12345678901234567890"]),
        proptest::sample::select(vec!['d', 'f', 'e', 'g', 's', 'x']),
        proptest::collection::vec(format_char(), 0..8),
    )
        .prop_map(|(head, flags, digits, after, conv, tail)| {
            let mut s: String = head.into_iter().collect();
            s.push_str(flags);
            s.extend(digits);
            s.push_str(after);
            s.push(conv);
            s.extend(tail);
            s
        });
    prop_oneof![3 => single, 2 => wide]
}

fn any_bits() -> impl Strategy<Value = f64> {
    any::<u64>().prop_map(f64::from_bits)
}

proptest! {
    #![proptest_config(config())]

    /// `sprintf` returns on any format and arguments, error spans lie on char
    /// boundaries within the format, and output stays bounded.
    #[test]
    fn never_panics(
        format in format_text(),
        args in proptest::collection::vec(
            prop_oneof![
                any::<f64>().prop_map(|x| (Some(x), String::new())),
                "\\PC{0,8}".prop_map(|s| (None, s)),
            ],
            0..=3,
        ),
    ) {
        use figure_base::format::{sprintf, Arg};
        let args: Vec<Arg<'_>> = args
            .iter()
            .map(|(n, s)| match n {
                Some(x) => Arg::Num(*x),
                None => Arg::Str(s),
            })
            .collect();
        let str_total: usize = args
            .iter()
            .map(|a| if let Arg::Str(s) = a { s.len() } else { 0 })
            .sum();
        match sprintf(&format, &args) {
            Ok(out) => {
                let conversions = format.matches('%').count() - 2 * format.matches("%%").count();
                prop_assert!(out.len() <= format.len() + conversions * (64 + 400 + str_total));
            }
            Err(e) => {
                prop_assert!(e.start <= e.end && e.end <= format.len());
                prop_assert!(format.is_char_boundary(e.start));
                prop_assert!(format.is_char_boundary(e.end));
            }
        }
    }

    /// Every `math` function returns on any bit pattern, NaNs and infinities included.
    /// Debug builds check the integer arithmetic and the indexing.
    #[test]
    fn math_never_panics(x in any_bits(), y in any_bits()) {
        use figure_base::math;
        let unary: [fn(f64) -> f64; 9] = [
            math::floor, math::ceil, math::trunc, math::sqrt, math::exp,
            math::ln, math::log10, math::sin, math::cos,
        ];
        for f in unary {
            let _ = f(x);
        }
        let _ = math::pow(x, y);
        let _ = math::atan2(x, y);
    }
}
