//! `to_svg` of a `Scene` and `SvgOptions` built from bytes by `arbitrary` (the items by
//! `eqn_fuzz::scene`): any `f64` (NaN and the infinities too), any text, groups nested
//! up to eight deep, the writer's own group classes and hostile ones. The SVG must pass
//! `check_xml_balanced`, start and end as an `<svg>` element, and be the same bytes
//! when written again.
#![no_main]

use arbitrary::{Result, Unstructured};
use eqn_fuzz::invariants::check_xml_balanced;
use eqn_fuzz::scene::Gen;
use figure_base::{ColourMode, FontStacks, Palette, Scene, SvgOptions, to_svg};
use libfuzzer_sys::fuzz_target;

/// Group classes: the writer's own, its crisp ones and hostile ones.
const CLASSES: &[&str] = &[
    "", "eqn", "axis", "tick", "frame", "a<b", "x\"y", "&amp", "\u{1}z",
];

/// The deepest a group nests.
const DEPTH: u32 = 8;

fn palette(u: &mut Unstructured) -> Result<Palette> {
    Ok(Palette {
        foreground: u.arbitrary()?,
        background: u.arbitrary()?,
        grid: u.arbitrary()?,
        muted: u.arbitrary()?,
        series: u.arbitrary()?,
    })
}

fn run(u: &mut Unstructured) -> Result<()> {
    let scene = Scene {
        width: u.arbitrary()?,
        height: u.arbitrary()?,
        baseline: u.arbitrary()?,
        items: Gen {
            classes: CLASSES,
            max_depth: DEPTH,
        }
        .items(u, 0)?,
    };
    let palette = palette(u)?;
    let colours = if u.arbitrary()? {
        ColourMode::Resolved(palette)
    } else {
        ColourMode::Themeable(palette)
    };
    let class: Option<String> = u.arbitrary()?;
    let label: Option<String> = u.arbitrary()?;
    let precision: u8 = u.arbitrary()?;
    let fonts: Option<[String; 4]> = u.arbitrary()?;
    let fonts = match &fonts {
        Some([italic, upright, bold, mono]) => FontStacks {
            math_italic: italic,
            math_upright: upright,
            math_bold: bold,
            mono,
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
    if let Err(e) = check_xml_balanced(&svg) {
        panic!("{e}: {svg}");
    }
    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"), "{svg}");
    assert_eq!(svg, to_svg(&scene, &opts), "not deterministic");
    Ok(())
}

fuzz_target!(|data: &[u8]| {
    let _ = run(&mut Unstructured::new(data));
});
