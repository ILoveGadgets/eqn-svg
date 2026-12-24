//! SVG serialisation of a `Scene` (figure-base spec 8.2).

use crate::metrics::FontRole;
use crate::num::fmt_fixed;
use crate::scene::{Anchor, ColourRole, Item, Paint, PathOp, Point, Scene, Stroke};
use crate::xml::escape_xml;
use alloc::string::String;
use alloc::vec::Vec;

/// A colour as red, green and blue bytes.
pub type Rgb = (u8, u8, u8);

/// Font stacks by role. `BUILTIN` names the fonts `BuiltinMetrics` measures.
/// Italic is `font-style`, not Unicode mathematical letters, so a viewer
/// without the font still gets its own italic. See `docs/notes/font-choice.md`.
/// `math_upright` serves `MathUpright` and `MathSymbol`; bold upright stays
/// `MATH_BOLD`. Each string is attribute-escaped when written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontStacks<'a> {
    /// For [`FontRole::MathItalic`].
    pub math_italic: &'a str,
    /// For [`FontRole::MathUpright`] and [`FontRole::MathSymbol`].
    pub math_upright: &'a str,
    /// For [`FontRole::MathBold`].
    pub math_bold: &'a str,
    /// For [`FontRole::Mono`].
    pub mono: &'a str,
}

impl FontStacks<'static> {
    /// The built-in stacks, which lead with DejaVu (the owner's choice of
    /// 6 November 2026; see `docs/notes/font-choice.md`): DejaVu Serif for italic and
    /// bold, DejaVu Math TeX Gyre for upright and symbols, then open-licence fallbacks.
    pub const BUILTIN: FontStacks<'static> = FontStacks {
        math_italic: "'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif",
        math_upright: "'DejaVu Math TeX Gyre', 'DejaVu Serif', 'Noto Serif', 'Liberation Serif', 'STIX Two Math', 'Noto Sans Math', serif",
        math_bold: "'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif",
        mono: "monospace",
    };
}

/// Escapes for a double-quoted attribute; a single quote is legal there and
/// stays literal, as font stacks quote family names with it. A tab and a line
/// feed are written as references, since a parser normalises them to spaces in
/// an attribute.
fn escape_attr(s: &str) -> String {
    escape_xml(s)
        .replace("&apos;", "'")
        .replace('\t', "&#9;")
        .replace('\n', "&#10;")
}

/// Groups whose class is exactly one of these are drawn with crisp edges: `axis`,
/// `tick` and `frame`, and grap-svg's `grid` and `ticks`.
fn is_crisp_class(class: &str) -> bool {
    matches!(class, "axis" | "tick" | "frame" | "grid" | "ticks")
}

/// Colours behind the roles; in `Themeable` mode they are the CSS fallbacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// For [`ColourRole::Foreground`].
    pub foreground: Rgb,
    /// For [`ColourRole::Background`].
    pub background: Rgb,
    /// For [`ColourRole::Grid`].
    pub grid: Rgb,
    /// For [`ColourRole::Muted`].
    pub muted: Rgb,
    /// For [`ColourRole::Series`], by number modulo eight.
    pub series: [Rgb; 8],
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            foreground: (0x1a, 0x1a, 0x1a),
            background: (0xff, 0xff, 0xff),
            grid: (0x8c, 0x8c, 0x8c),
            muted: (0x6b, 0x6b, 0x6b),
            series: [
                (0x2e, 0x75, 0xb6),
                (0xd5, 0x5e, 0x00),
                (0x00, 0x9e, 0x73),
                (0xcc, 0x79, 0xa7),
                (0xe6, 0x9f, 0x00),
                (0x56, 0xb4, 0xe9),
                (0x7f, 0x3c, 0x8d),
                (0x99, 0x99, 0x33),
            ],
        }
    }
}

/// How colour roles reach the SVG.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColourMode {
    /// Roles become CSS classes reading `--figure-*` custom properties, so that the page
    /// can restyle the figure. The palette gives the fallbacks.
    Themeable(Palette),
    /// Roles are replaced by the palette's colours, written into the SVG.
    Resolved(Palette),
}

/// What [`to_svg`] needs besides the scene. `Default` gives themeable colours, no class
/// or label, two decimals and [`FontStacks::BUILTIN`].
#[derive(Clone, Debug)]
pub struct SvgOptions<'a> {
    /// How colours are written.
    pub colours: ColourMode,
    /// Must match `[a-z][a-z0-9-]*`, otherwise omitted.
    pub class: Option<&'a str>,
    /// Accessible name: `role="img"`, `aria-label` and `<title>`.
    pub label: Option<&'a str>,
    /// Decimal places for every number.
    pub precision: u8,
    /// The font stacks by role.
    pub fonts: FontStacks<'a>,
}

impl Default for SvgOptions<'_> {
    fn default() -> Self {
        SvgOptions {
            colours: ColourMode::Themeable(Palette::default()),
            class: None,
            label: None,
            precision: 2,
            fonts: FontStacks::BUILTIN,
        }
    }
}

fn valid_class(s: &str) -> bool {
    let mut b = s.bytes();
    matches!(b.next(), Some(b'a'..=b'z'))
        && b.all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

fn hex(c: Rgb) -> String {
    use core::fmt::Write;
    let mut s = String::new();
    let _ = write!(s, "#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
    s
}

fn role_key(r: ColourRole) -> (String, &'static str) {
    // (class suffix, css variable name suffix)
    match r {
        ColourRole::Foreground => (String::from("fg"), "fg"),
        ColourRole::Background => (String::from("bg"), "bg"),
        ColourRole::Grid => (String::from("grid"), "grid"),
        ColourRole::Muted => (String::from("muted"), "muted"),
        ColourRole::Series(n) => {
            let mut s = String::from("series");
            s.push((b'1' + n % 8) as char);
            (s, "")
        }
    }
}

fn role_rgb(p: &Palette, r: ColourRole) -> Rgb {
    match r {
        ColourRole::Foreground => p.foreground,
        ColourRole::Background => p.background,
        ColourRole::Grid => p.grid,
        ColourRole::Muted => p.muted,
        ColourRole::Series(n) => p.series[usize::from(n % 8)],
    }
}

struct Writer<'a> {
    out: String,
    prec: u8,
    mode: &'a ColourMode,
    fonts: FontStacks<'a>,
}

/// One unit of serialisation work; groups are walked with an explicit stack so
/// nesting depth cannot overflow the call stack.
enum Work<'i> {
    Item(&'i Item, bool),
    CloseGroup,
}

impl Writer<'_> {
    fn num(&mut self, v: f64) {
        self.out.push_str(&fmt_fixed(v, self.prec));
    }

    fn palette(&self) -> &Palette {
        match self.mode {
            ColourMode::Themeable(p) | ColourMode::Resolved(p) => p,
        }
    }

    fn attr_num(&mut self, name: &str, v: f64) {
        self.out.push(' ');
        self.out.push_str(name);
        self.out.push_str("=\"");
        self.num(v);
        self.out.push('"');
    }

    /// Writes the attributes for a paint on `prop` ("stroke" or "fill").
    /// Themeable roles become classes; they are collected into `classes`.
    fn paint(&mut self, prop: &str, paint: Paint, classes: &mut String) {
        match paint {
            Paint::Rgb(r, g, b) => {
                self.out
                    .push_str(&alloc::format!(" {prop}=\"{}\"", hex((r, g, b))));
            }
            Paint::Role(role) => match self.mode {
                ColourMode::Resolved(_) => {
                    let c = role_rgb(self.palette(), role);
                    self.out.push_str(&alloc::format!(" {prop}=\"{}\"", hex(c)));
                }
                ColourMode::Themeable(_) => {
                    if !classes.is_empty() {
                        classes.push(' ');
                    }
                    classes.push_str(prop);
                    classes.push('-');
                    classes.push_str(&role_key(role).0);
                }
            },
        }
    }

    fn stroke_attrs(&mut self, s: &Stroke, classes: &mut String) {
        self.paint("stroke", s.paint, classes);
        self.attr_num("stroke-width", s.width);
        if let Some(d) = &s.dash {
            self.out.push_str(" stroke-dasharray=\"");
            for (i, v) in d.iter().enumerate() {
                if i > 0 {
                    self.out.push(' ');
                }
                self.num(*v);
            }
            self.out.push('"');
        }
    }

    fn class_attr(&mut self, classes: &str) {
        if !classes.is_empty() {
            self.out.push_str(" class=\"");
            self.out.push_str(&escape_attr(classes));
            self.out.push('"');
        }
    }

    fn point(&mut self, p: Point) {
        self.num(p.x);
        self.out.push(' ');
        self.num(p.y);
    }

    fn items(&mut self, items: &[Item]) {
        let mut stack: Vec<Work> = items.iter().rev().map(|i| Work::Item(i, false)).collect();
        while let Some(work) = stack.pop() {
            match work {
                Work::CloseGroup => self.out.push_str("</g>"),
                Work::Item(Item::Group { class, items }, crisp) => {
                    self.out.push_str("<g");
                    self.class_attr(class);
                    self.out.push('>');
                    let crisp = crisp || is_crisp_class(class);
                    stack.push(Work::CloseGroup);
                    stack.extend(items.iter().rev().map(|i| Work::Item(i, crisp)));
                }
                Work::Item(item, crisp) => self.leaf(item, crisp),
            }
        }
    }

    fn leaf(&mut self, item: &Item, crisp: bool) {
        match item {
            Item::Group { .. } => {}
            Item::Line { a, b, stroke } => {
                let mut classes = String::new();
                self.out.push_str("<line");
                self.attr_num("x1", a.x);
                self.attr_num("y1", a.y);
                self.attr_num("x2", b.x);
                self.attr_num("y2", b.y);
                self.stroke_attrs(stroke, &mut classes);
                if crisp {
                    self.out.push_str(" shape-rendering=\"crispEdges\"");
                }
                self.class_attr(&classes);
                self.out.push_str("/>");
            }
            Item::Path { ops, stroke, fill } => {
                let mut classes = String::new();
                self.out.push_str("<path d=\"");
                for (i, op) in ops.iter().enumerate() {
                    if i > 0 {
                        self.out.push(' ');
                    }
                    match op {
                        PathOp::Move(p) => {
                            self.out.push_str("M ");
                            self.point(*p);
                        }
                        PathOp::Line(p) => {
                            self.out.push_str("L ");
                            self.point(*p);
                        }
                        PathOp::Quad(c, p) => {
                            self.out.push_str("Q ");
                            self.point(*c);
                            self.out.push(' ');
                            self.point(*p);
                        }
                        PathOp::Cubic(c1, c2, p) => {
                            self.out.push_str("C ");
                            self.point(*c1);
                            self.out.push(' ');
                            self.point(*c2);
                            self.out.push(' ');
                            self.point(*p);
                        }
                        PathOp::Close => self.out.push('Z'),
                    }
                }
                self.out.push('"');
                self.shape_paint(stroke.as_ref(), fill.as_ref(), &mut classes);
                self.class_attr(&classes);
                self.out.push_str("/>");
            }
            Item::Circle { c, r, stroke, fill } => {
                let mut classes = String::new();
                self.out.push_str("<circle");
                self.attr_num("cx", c.x);
                self.attr_num("cy", c.y);
                self.attr_num("r", *r);
                self.shape_paint(stroke.as_ref(), fill.as_ref(), &mut classes);
                self.class_attr(&classes);
                self.out.push_str("/>");
            }
            Item::Text {
                at,
                text,
                role,
                size,
                anchor,
                paint,
            } => {
                let mut classes = String::new();
                self.out.push_str("<text");
                self.attr_num("x", at.x);
                self.attr_num("y", at.y);
                self.attr_num("font-size", *size);
                let (style, fonts) = match role {
                    FontRole::Text => ("", None),
                    FontRole::MathItalic => {
                        (" font-style=\"italic\"", Some(self.fonts.math_italic))
                    }
                    FontRole::MathUpright | FontRole::MathSymbol => {
                        ("", Some(self.fonts.math_upright))
                    }
                    FontRole::MathBold => (" font-weight=\"bold\"", Some(self.fonts.math_bold)),
                    FontRole::Mono => ("", Some(self.fonts.mono)),
                };
                self.out.push_str(style);
                if let Some(f) = fonts {
                    self.out.push_str(" font-family=\"");
                    self.out.push_str(&escape_attr(f));
                    self.out.push('"');
                }
                match anchor {
                    Anchor::Start => {}
                    Anchor::Middle => self.out.push_str(" text-anchor=\"middle\""),
                    Anchor::End => self.out.push_str(" text-anchor=\"end\""),
                }
                self.paint("fill", *paint, &mut classes);
                self.class_attr(&classes);
                self.out.push('>');
                self.out.push_str(&escape_xml(text));
                self.out.push_str("</text>");
            }
        }
    }

    fn shape_paint(&mut self, stroke: Option<&Stroke>, fill: Option<&Paint>, classes: &mut String) {
        match fill {
            Some(p) => self.paint("fill", *p, classes),
            None => self.out.push_str(" fill=\"none\""),
        }
        if let Some(s) = stroke {
            self.stroke_attrs(s, classes);
        }
    }
}

fn style_block(mode: &ColourMode, out: &mut String) {
    let ColourMode::Themeable(p) = mode else {
        return;
    };
    out.push_str("<style>");
    let mut roles: [(ColourRole, &str, Rgb); 12] =
        [(ColourRole::Foreground, "fg", p.foreground); 12];
    roles[1] = (ColourRole::Background, "bg", p.background);
    roles[2] = (ColourRole::Grid, "grid", p.grid);
    roles[3] = (ColourRole::Muted, "muted", p.muted);
    for i in 0..8u8 {
        roles[4 + usize::from(i)] = (ColourRole::Series(i), "", p.series[usize::from(i)]);
    }
    for (role, var, rgb) in roles {
        let key = role_key(role).0;
        let var = if var.is_empty() {
            key.clone()
        } else {
            String::from(var)
        };
        for prop in ["fill", "stroke"] {
            out.push_str(&alloc::format!(
                ".{prop}-{key}{{{prop}:var(--figure-{var},{})}}",
                hex(rgb)
            ));
        }
    }
    out.push_str("</style>");
}

/// Serialises `scene` to a standalone SVG document. Deterministic for equal inputs.
///
/// It cannot fail and applies no limit: the caller bounds the scene, and the size of
/// the result, with [`Limits`](crate::Limits). Text is XML-escaped and groups are
/// walked without recursion, so no scene overflows the stack.
pub fn to_svg(scene: &Scene, opts: &SvgOptions) -> String {
    let mut w = Writer {
        out: String::new(),
        prec: opts.precision,
        mode: &opts.colours,
        fonts: opts.fonts,
    };
    w.out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\"");
    w.attr_num("width", scene.width);
    w.attr_num("height", scene.height);
    w.out.push_str(" viewBox=\"0 0 ");
    w.num(scene.width);
    w.out.push(' ');
    w.num(scene.height);
    w.out.push('"');
    if let Some(c) = opts.class.filter(|c| valid_class(c)) {
        w.out.push_str(" class=\"");
        w.out.push_str(c);
        w.out.push('"');
    }
    if let Some(l) = opts.label {
        w.out.push_str(" role=\"img\" aria-label=\"");
        w.out.push_str(&escape_attr(l));
        w.out.push('"');
    }
    w.out.push('>');
    if let Some(l) = opts.label {
        w.out.push_str("<title>");
        w.out.push_str(&escape_xml(l));
        w.out.push_str("</title>");
    }
    style_block(&opts.colours, &mut w.out);
    w.items(&scene.items);
    w.out.push_str("</svg>");
    w.out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Stroke;
    use alloc::string::ToString;
    use alloc::vec;

    fn text_scene(t: &str) -> Scene {
        Scene {
            width: 100.0,
            height: 20.0,
            baseline: 15.0,
            items: vec![Item::Text {
                at: Point { x: 1.0, y: 2.0 },
                text: t.to_string(),
                role: FontRole::Text,
                size: 12.0,
                anchor: Anchor::Start,
                paint: Paint::Role(ColourRole::Foreground),
            }],
        }
    }

    #[test]
    fn escapes_text_titles_and_is_deterministic() {
        let o = SvgOptions {
            label: Some("a & b"),
            ..SvgOptions::default()
        };
        let s = to_svg(&text_scene("a<b"), &o);
        assert!(s.contains("a&lt;b"));
        assert!(s.contains("<title>a &amp; b</title>"));
        assert!(s.contains("viewBox=\"0 0 100.00 20.00\""));
        assert_eq!(s, to_svg(&text_scene("a<b"), &o));
        assert!(!to_svg(&text_scene("x"), &SvgOptions::default()).contains("<title>"));
    }

    #[test]
    fn attributes_keep_tab_and_line_feed() {
        // A parser normalises a raw tab or line feed in an attribute to a space.
        let o = SvgOptions {
            label: Some("a\tb\nc\rd"),
            ..SvgOptions::default()
        };
        let s = to_svg(&text_scene("x"), &o);
        assert!(s.contains("aria-label=\"a&#9;b&#10;c&#13;d\""), "{s}");
        // Element content keeps them raw, where they survive.
        assert!(s.contains("<title>a\tb\nc&#13;d</title>"), "{s}");
        assert_eq!(escape_attr("'x'\t"), "'x'&#9;");
    }

    #[test]
    fn text_paint_is_its_fill() {
        let scene = |paint| Scene {
            width: 1.0,
            height: 1.0,
            baseline: 0.0,
            items: vec![Item::Text {
                at: Point { x: 0.0, y: 0.0 },
                text: "x".to_string(),
                role: FontRole::Text,
                size: 10.0,
                anchor: Anchor::Start,
                paint,
            }],
        };
        let themed = to_svg(
            &scene(Paint::Role(ColourRole::Series(1))),
            &SvgOptions::default(),
        );
        assert!(
            themed.contains(" class=\"fill-series2\">x</text>"),
            "{themed}"
        );
        let fixed = to_svg(&scene(Paint::Rgb(0xaa, 0xbb, 0xcc)), &SvgOptions::default());
        assert!(fixed.contains(" fill=\"#aabbcc\">x</text>"), "{fixed}");
        let resolved = SvgOptions {
            colours: ColourMode::Resolved(Palette::default()),
            ..SvgOptions::default()
        };
        let r = to_svg(&scene(Paint::Role(ColourRole::Grid)), &resolved);
        assert!(r.contains(" fill=\"#8c8c8c\">x</text>"), "{r}");
    }

    #[test]
    fn each_role_names_its_font_stack() {
        let svg = |role| {
            let items = vec![Item::Text {
                at: Point { x: 0.0, y: 0.0 },
                text: "x".to_string(),
                role,
                size: 10.0,
                anchor: Anchor::Start,
                paint: Paint::Role(ColourRole::Foreground),
            }];
            to_svg(
                &Scene {
                    width: 1.0,
                    height: 1.0,
                    baseline: 0.0,
                    items,
                },
                &SvgOptions::default(),
            )
        };
        assert!(svg(FontRole::MathItalic).contains(
            " font-style=\"italic\" font-family=\"'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif\""
        ));
        for role in [FontRole::MathUpright, FontRole::MathSymbol] {
            assert!(svg(role).contains(
                " font-family=\"'DejaVu Math TeX Gyre', 'DejaVu Serif', 'Noto Serif', 'Liberation Serif', 'STIX Two Math', 'Noto Sans Math', serif\""
            ));
        }
        assert!(svg(FontRole::MathBold).contains(
            " font-weight=\"bold\" font-family=\"'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif\""
        ));
        assert!(svg(FontRole::Mono).contains(" font-family=\"monospace\""));
        assert!(!svg(FontRole::Text).contains("font-family"));
    }

    #[test]
    fn font_stacks_are_written_and_escaped() {
        let item = |role| Item::Text {
            at: Point { x: 0.0, y: 0.0 },
            text: "x".to_string(),
            role,
            size: 10.0,
            anchor: Anchor::Start,
            paint: Paint::Role(ColourRole::Foreground),
        };
        let sc = Scene {
            width: 1.0,
            height: 1.0,
            baseline: 0.0,
            items: vec![item(FontRole::MathItalic)],
        };
        let fonts = FontStacks {
            math_italic: "A\"<B",
            ..FontStacks::BUILTIN
        };
        let s = to_svg(
            &sc,
            &SvgOptions {
                fonts,
                ..SvgOptions::default()
            },
        );
        assert!(s.contains("font-family=\"A&quot;&lt;B\""), "{s}");
        // The built-in stacks keep their single quotes, as before.
        assert!(
            to_svg(&sc, &SvgOptions::default()).contains(
                "font-family=\"'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif\""
            )
        );
    }

    #[test]
    fn crisp_edges_by_exact_class() {
        let line = || Item::Line {
            a: Point { x: 0.0, y: 0.0 },
            b: Point { x: 1.0, y: 0.0 },
            stroke: Stroke {
                paint: Paint::Role(ColourRole::Foreground),
                width: 1.0,
                dash: None,
            },
        };
        let svg = |class| {
            let items = vec![Item::Group {
                class,
                items: vec![line()],
            }];
            to_svg(
                &Scene {
                    width: 1.0,
                    height: 1.0,
                    baseline: 0.0,
                    items,
                },
                &SvgOptions::default(),
            )
        };
        for c in ["axis", "tick", "frame"] {
            assert!(svg(c).contains("crispEdges"), "{c}");
        }
        for c in ["axis-label", "ticker"] {
            assert!(!svg(c).contains("crispEdges"), "{c}");
        }
    }

    #[test]
    fn crisp_edges_for_grap_groups() {
        let svg = |class| {
            let items = vec![Item::Group {
                class,
                items: vec![Item::Line {
                    a: Point { x: 0.0, y: 0.0 },
                    b: Point { x: 0.0, y: 1.0 },
                    stroke: Stroke {
                        paint: Paint::Role(ColourRole::Grid),
                        width: 1.0,
                        dash: None,
                    },
                }],
            }];
            to_svg(
                &Scene {
                    width: 1.0,
                    height: 1.0,
                    baseline: 0.0,
                    items,
                },
                &SvgOptions::default(),
            )
        };
        for c in ["grid", "ticks"] {
            assert!(svg(c).contains("shape-rendering=\"crispEdges\""), "{c}");
        }
        for c in ["grids", "tick-labels", "series"] {
            assert!(!svg(c).contains("crispEdges"), "{c}");
        }
    }

    #[test]
    fn deep_groups_do_not_overflow() {
        let mut item = Item::Group {
            class: "g",
            items: Vec::new(),
        };
        for _ in 0..100_000 {
            item = Item::Group {
                class: "g",
                items: vec![item],
            };
        }
        let sc = Scene {
            width: 1.0,
            height: 1.0,
            baseline: 0.0,
            items: vec![item],
        };
        let s = to_svg(&sc, &SvgOptions::default());
        assert_eq!(s.matches("<g class=\"g\">").count(), 100_001);
        assert_eq!(s.matches("</g>").count(), 100_001);
        // Dropping a scene this deep recurses in `Drop`, which is not ours to change.
        core::mem::forget(sc);
    }

    #[test]
    fn class_option_is_validated() {
        let sc = text_scene("x");
        let bad = SvgOptions {
            class: Some("Bad Class!"),
            ..SvgOptions::default()
        };
        assert!(!to_svg(&sc, &bad).contains("Bad"));
        assert!(!to_svg(&sc, &bad).contains("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100.00\" height=\"20.00\" viewBox=\"0 0 100.00 20.00\" class"));
        let good = SvgOptions {
            class: Some("eq-1"),
            ..SvgOptions::default()
        };
        assert!(to_svg(&sc, &good).contains("class=\"eq-1\""));
    }

    #[test]
    fn themeable_uses_vars_resolved_does_not() {
        let sc = text_scene("x");
        let t = to_svg(&sc, &SvgOptions::default());
        assert!(t.contains("var(--figure-fg,#1a1a1a)"));
        assert!(t.contains("var(--figure-series8,"));
        let r = to_svg(
            &sc,
            &SvgOptions {
                colours: ColourMode::Resolved(Palette::default()),
                ..SvgOptions::default()
            },
        );
        assert!(!r.contains("var("));
        assert!(!r.contains("<style>"));
        assert!(r.contains("fill=\"#1a1a1a\""));
    }

    #[test]
    fn precision_groups_and_paint() {
        let st = Stroke {
            paint: Paint::Rgb(0x2e, 0x75, 0xb6),
            width: 1.0,
            dash: Some(vec![2.0, 1.0]),
        };
        let sc = Scene {
            width: 10.126,
            height: 5.0,
            baseline: 0.0,
            items: vec![Item::Group {
                class: "axis",
                items: vec![Item::Line {
                    a: Point { x: 0.0, y: 0.0 },
                    b: Point { x: 10.126, y: 0.0 },
                    stroke: st,
                }],
            }],
        };
        let s = to_svg(&sc, &SvgOptions::default());
        assert!(s.contains("10.13"));
        assert!(s.contains("<g class=\"axis\">"));
        assert!(s.contains("stroke=\"#2e75b6\""));
        assert!(s.contains("stroke-dasharray=\"2.00 1.00\""));
        assert!(s.contains("shape-rendering=\"crispEdges\""));
    }

    #[test]
    fn paths_and_circles() {
        let p = Point { x: 1.0, y: 1.0 };
        let sc = Scene {
            width: 5.0,
            height: 5.0,
            baseline: 0.0,
            items: vec![
                Item::Path {
                    ops: vec![
                        PathOp::Move(p),
                        PathOp::Line(p),
                        PathOp::Quad(p, p),
                        PathOp::Cubic(p, p, p),
                        PathOp::Close,
                    ],
                    stroke: None,
                    fill: Some(Paint::Role(ColourRole::Series(1))),
                },
                Item::Circle {
                    c: p,
                    r: 2.0,
                    stroke: None,
                    fill: None,
                },
            ],
        };
        let s = to_svg(&sc, &SvgOptions::default());
        assert!(s.contains(
            "d=\"M 1.00 1.00 L 1.00 1.00 Q 1.00 1.00 1.00 1.00 C 1.00 1.00 1.00 1.00 1.00 1.00 Z\""
        ));
        assert!(s.contains("class=\"fill-series2\""));
        assert!(s.contains("<circle cx=\"1.00\" cy=\"1.00\" r=\"2.00\" fill=\"none\"/>"));
    }
}
