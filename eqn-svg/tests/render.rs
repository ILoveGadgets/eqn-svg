use eqn_svg::{Defs, Limits, Style, SvgOptions, render_svg, render_svg_with};

#[test]
fn render_svg_has_label_and_size() {
    let svg = render_svg(&Defs::empty(), "x^2", Style::Inline, &SvgOptions::default())
        .unwrap()
        .value;
    assert!(svg.starts_with("<svg"), "{svg}");
    assert!(svg.contains("role=\"img\""), "{svg}");
    assert!(svg.contains("aria-label=\"x²\""), "{svg}");
    assert!(svg.contains("<title>x²</title>"), "{svg}");
    let attr = |name: &str| -> f64 {
        let key = format!(" {name}=\"");
        let at = svg.find(&key).unwrap() + key.len();
        svg[at..].split('"').next().unwrap().parse().unwrap()
    };
    assert!(attr("width") > 0.0 && attr("height") > 0.0);
}

#[test]
fn an_explicit_label_wins() {
    let opts = SvgOptions {
        label: Some("the square"),
        ..SvgOptions::default()
    };
    let svg = render_svg(&Defs::empty(), "x^2", Style::Inline, &opts)
        .unwrap()
        .value;
    assert!(svg.contains("aria-label=\"the square\""), "{svg}");
}

#[test]
fn output_limit_is_an_error() {
    let limits = Limits {
        max_output_bytes: 10,
        ..Limits::default()
    };
    let errs = render_svg_with(
        &Defs::empty(),
        "x^2",
        Style::Inline,
        &SvgOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert!(errs.iter().any(|d| d.code.0 == "limit.output"), "{errs:?}");
}

#[test]
fn parse_errors_come_through() {
    let errs = render_svg(&Defs::empty(), "(x", Style::Inline, &SvgOptions::default()).unwrap_err();
    assert_eq!(errs[0].code.0, "eqn.unclosed-group");
}

#[test]
fn render_is_deterministic() {
    let go = || {
        render_svg(
            &Defs::empty(),
            "a = b\n  = c",
            Style::Display,
            &SvgOptions::default(),
        )
        .unwrap()
        .value
    };
    assert_eq!(go(), go());
}

/// Every type `layout` and `render_svg` name comes from eqn-svg itself, and
/// `FONT_SIZE` is the size `render_svg` sets.
#[test]
fn a_caller_needs_only_eqn_svg() {
    use eqn_svg::{BuiltinMetrics, FONT_SIZE, Item, LayoutOptions, Metrics, Scene, parse};
    let metrics: &dyn Metrics = &BuiltinMetrics;
    let expr = parse(&Defs::empty(), "x^2", Style::Inline, &Limits::default())
        .unwrap()
        .value;
    let opts = LayoutOptions {
        style: Style::Inline,
        font_size: FONT_SIZE,
        metrics,
        limits: Limits::default(),
    };
    let scene: Scene = expr.layout(&opts).unwrap().value.scene;
    assert!(matches!(scene.items[..], [Item::Group { .. }]));
    let svg = render_svg(&Defs::empty(), "x^2", Style::Inline, &SvgOptions::default())
        .unwrap()
        .value;
    let width = format!(" width=\"{:.2}\"", scene.width);
    assert!(svg.contains(&width), "{width} in {svg}");
}
