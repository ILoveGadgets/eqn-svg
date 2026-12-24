mod common;

use eqn_svg::{Defs, Expr, Figure, LayoutOptions, Limits, Origin, Style, parse};
use figure_base::{
    BuiltinMetrics, FontMetrics, FontRole, Ink, Item, MathConstants, Metrics, Overhang, PathOp,
    Point, SvgOptions, to_svg,
};

const SIZE: f64 = 16.0;
const EPS: f64 = 1e-9;

/// Every source this file lays out, for `layout_is_deterministic`.
const SOURCES: &[&str] = &[
    "x",
    "a = b",
    "r cos theta",
    "-x",
    "a - b",
    "a \"and\" b",
    "p q \"-part\"",
    "sin",
    "D F",
    "del F",
    "alpha 2 Omega oo nabla",
    "a + b - c",
    "x = 1, \"and\" y",
    "a = -b",
    "n xx n",
    "a @ b * c",
    "bold J",
    "script P",
    "f j J",
    "cos cos x",
    "a mark = b",
    "\"中😀e\u{301}\"",
    "\"a<b&c\"",
    "x^2",
    "f_i",
    "x^(y^(z^w))",
    "p'_i",
    "x_i^2",
    "(a)/(b)",
    "p^2//(2m)",
    "sqrt(x+1)",
    "tilde J([a, b, c])",
    "hat C_t",
    "dot q^2",
    "bar G",
    "vec p",
    "sin + x",
    "(t, q)",
    "((a)/(b))",
    "col(t, q, p)",
    "matrix((a,bb),(ccc,d))",
    "[row(p_x, p_y)] col(r cos theta, r sin theta)",
    "pile(a, b)",
    "|x| < 1",
    "V(||x||)",
    "{(a)/(b), x}",
    "F(t, q_i)",
    "(x^2)",
    "F_2(t; r, theta; p_x, p_y)",
    "{A^i, B_j}",
    "F((a)/(b))",
    "(e^((a)/(b)))",
    "sum_(i=0)^n x_i",
    "(sum_i a_i)/(sum_i b_i)",
    "int_(x_0)^x f dx",
    "oint_(del R) sum_i p_i d q^i",
    "prod_i x_i",
    "(sum_i a_i)",
    "sum",
    "a = b\nc = d",
    "x\n= y\n+ z",
    "a mark = b\n= c",
    "cases((a, bb), (ccc, d))",
    "left { a",
    "left [ pile(a, b) right )",
    "cases((a, b), (c, d)) right }",
    "|x| = left { cases((x, \"if\" x >= 0), (-x, \"if\" x < 0))",
    "mapsto",
    "a approx b",
    "n! = n * (n - 1)!",
    "langle a rangle",
    "langle pile(a, b, c) rangle",
    "mono \"(make-rat \" langle n rangle \" \" langle d rangle mono \")\"",
    "sin frac(x/3)",
    "sin(x/3)",
];

fn defs() -> Defs {
    Defs::compile(
        &[],
        &[(Origin(1), "function F L H K V C\noperator D")],
        &Limits::default(),
    )
    .unwrap()
    .value
}

fn expr(src: &str, style: Style, limits: &Limits) -> Expr {
    parse(&defs(), src, style, limits)
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
}

fn opts(style: Style, limits: Limits) -> LayoutOptions<'static> {
    LayoutOptions {
        style,
        font_size: SIZE,
        metrics: &BuiltinMetrics,
        limits,
    }
}

fn lay(src: &str, style: Style) -> Figure {
    let e = expr(src, style, &Limits::default());
    e.layout(&opts(style, Limits::default()))
        .unwrap_or_else(|d| panic!("{src}: {d:?}"))
        .value
}

fn inline(src: &str) -> Figure {
    lay(src, Style::Inline)
}

/// A text item, in scene coordinates.
#[derive(Debug, Clone)]
struct Glyphs {
    x: f64,
    y: f64,
    text: String,
    role: FontRole,
    size: f64,
}

impl Glyphs {
    /// The box the layout gives it: the advance, and the ink outside it each side.
    fn ink(&self) -> (f64, f64) {
        let m = BuiltinMetrics;
        let first = self
            .text
            .chars()
            .next()
            .map_or(0.0, |c| m.overhang(self.role, c).left);
        let last = self
            .text
            .chars()
            .last()
            .map_or(0.0, |c| m.overhang(self.role, c).right);
        let left = self.x - first * self.size;
        (
            left,
            self.x + (m.advance(self.role, &self.text) + last) * self.size,
        )
    }
}

fn collect(items: &[Item], out: &mut Vec<Glyphs>) {
    for item in items {
        match item {
            Item::Group { items, .. } => collect(items, out),
            Item::Text {
                at,
                text,
                role,
                size,
                ..
            } => out.push(Glyphs {
                x: at.x,
                y: at.y,
                text: text.clone(),
                role: *role,
                size: *size,
            }),
            _ => {}
        }
    }
}

fn texts(f: &Figure) -> Vec<Glyphs> {
    let mut out = Vec::new();
    collect(&f.scene.items, &mut out);
    out
}

/// The gaps between the ink boxes of consecutive text items.
fn gaps(f: &Figure) -> Vec<f64> {
    let t = texts(f);
    t.windows(2).map(|w| w[1].ink().0 - w[0].ink().1).collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= EPS
}

#[test]
fn single_letter_metrics() {
    let m = BuiltinMetrics;
    let f = inline("x");
    let o = m.overhang(FontRole::MathItalic, 'x');
    let width = SIZE * (m.advance(FontRole::MathItalic, "x") + o.left + o.right);
    assert!(close(f.width, width), "{} != {width}", f.width);
    assert!(close(f.ascent, SIZE * 0.792), "{}", f.ascent);
    assert!(close(f.descent, SIZE * 0.208), "{}", f.descent);
    let t = texts(&f);
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].text, "x");
    assert_eq!(t[0].role, FontRole::MathItalic);
    assert_eq!(t[0].size, SIZE);
    assert_eq!(t[0].y, f.scene.baseline);
    assert!(close(t[0].x, SIZE * o.left));
    // The italic rule: `f` is padded by its ink, and its glyph moved right.
    let f = inline("f");
    let o = m.overhang(FontRole::MathItalic, 'f');
    assert!(o.left > 0.0 && o.right > 0.0);
    assert!(close(
        f.width,
        SIZE * (m.advance(FontRole::MathItalic, "f") + o.left + o.right)
    ));
    assert!(close(texts(&f)[0].x, SIZE * o.left));
}

#[test]
fn figure_baseline_identities() {
    let sources = &SOURCES[..20];
    assert_eq!(sources.len(), 20);
    for src in sources {
        for style in [Style::Inline, Style::Display] {
            let f = lay(src, style);
            assert_eq!(f.scene.baseline, f.ascent, "{src}");
            assert_eq!(f.scene.height, f.ascent + f.descent, "{src}");
            assert_eq!(f.scene.width, f.width, "{src}");
            assert!(f.width > 0.0 && f.ascent > 0.0 && f.descent >= 0.0, "{src}");
            assert!(
                matches!(f.scene.items.as_slice(), [Item::Group { class: "eqn", .. }]),
                "{src}"
            );
            for t in texts(&f) {
                assert_eq!(t.y, f.ascent, "{src}: {t:?}");
                let (l, r) = t.ink();
                assert!(l >= -EPS && r <= f.width + EPS, "{src}: {t:?}");
            }
        }
    }
}

#[test]
fn relation_gets_thick_space() {
    let g = gaps(&inline("a = b"));
    assert_eq!(g.len(), 2);
    for gap in g {
        assert!(close(gap, SIZE * 5.0 / 18.0), "{gap}");
    }
}

#[test]
fn upright_function_thin_space() {
    let f = inline("r cos theta");
    let t: Vec<String> = texts(&f).iter().map(|t| t.text.clone()).collect();
    assert_eq!(t, ["r", "cos", "θ"]);
    assert_eq!(texts(&f)[1].role, FontRole::MathUpright);
    for gap in gaps(&f) {
        assert!(close(gap, SIZE * 3.0 / 18.0), "{gap}");
    }
}

#[test]
fn unary_minus_is_tight() {
    let g = gaps(&inline("-x"));
    assert_eq!(g.len(), 1);
    assert!(close(g[0], 0.0), "{}", g[0]);
    let g = gaps(&inline("a - b"));
    assert_eq!(g.len(), 2);
    for gap in g {
        assert!(close(gap, SIZE * 4.0 / 18.0), "{gap}");
    }
    // A sign after a relation is still tight to its operand.
    let g = gaps(&inline("a = -b"));
    assert!(close(g[0], SIZE * 5.0 / 18.0) && close(g[1], SIZE * 5.0 / 18.0) && close(g[2], 0.0));
}

#[test]
fn quoted_text_word_space() {
    let word = SIZE * BuiltinMetrics.advance(FontRole::MathUpright, " ");
    assert!(word > 0.0);
    let f = inline("a \"and\" b");
    let t = texts(&f);
    assert_eq!(t[1].text, "and");
    assert_eq!(t[1].role, FontRole::MathUpright);
    let g = gaps(&f);
    assert_eq!(g.len(), 2);
    for gap in g {
        assert!(close(gap, word), "{gap} != {word}");
    }
    // Text that begins with a hyphen goes on from the term before it (Decision 34).
    let g = gaps(&inline("p q \"-part\""));
    assert_eq!(g.len(), 2);
    assert!(close(g[1], 0.0), "{}", g[1]);
    // A text first in its product has no space before it from the product.
    let g = gaps(&inline("x = 1, \"and\" y"));
    assert!(close(g[3], SIZE * 3.0 / 18.0), "{g:?}");
    assert!(close(g[4], word), "{g:?}");
}

/// The face MathML gives the one `mi` in `m`: its `mathvariant`, or what its character
/// implies.
fn mathml_face(m: &str) -> &'static str {
    let start = m.find("<mi").unwrap_or_else(|| panic!("{m}"));
    let rest = &m[start..];
    let open_end = rest.find('>').unwrap();
    let tag = &rest[..open_end];
    let text = &rest[open_end + 1..rest.find("</mi>").unwrap()];
    if let Some(v) = tag.split("mathvariant=\"").nth(1) {
        return match &v[..v.find('"').unwrap()] {
            "normal" => "upright",
            "italic" => "italic",
            "bold" => "bold",
            other => panic!("{other}"),
        };
    }
    let c = text.chars().next().unwrap();
    match c as u32 {
        0x1D400..=0x1D433 => "bold",
        0x1D49C..=0x1D4CF
        | 0x212C
        | 0x2130
        | 0x2131
        | 0x210B
        | 0x2110
        | 0x2112
        | 0x2133
        | 0x211B => "upright",
        _ if text.chars().count() == 1 => "italic",
        _ => "upright",
    }
}

#[test]
fn fonts_agree_with_mathml() {
    for (src, face, role) in [
        ("x", "italic", FontRole::MathItalic),
        ("sin", "upright", FontRole::MathUpright),
        ("D", "italic", FontRole::MathItalic),
        ("bold J", "bold", FontRole::MathBold),
        ("script P", "upright", FontRole::MathUpright),
        ("alpha", "italic", FontRole::MathItalic),
        ("Omega", "upright", FontRole::MathUpright),
    ] {
        let f = inline(src);
        let t = texts(&f);
        assert_eq!(t.len(), 1, "{src}");
        assert_eq!(t[0].role, role, "{src}");
        let m = expr(src, Style::Inline, &Limits::default()).to_mathml(Style::Inline);
        assert_eq!(mathml_face(&m), face, "{src}: {m}");
    }
    // Bold is drawn plain, in the bold face, which has the ASCII letters.
    assert_eq!(texts(&inline("bold J"))[0].text, "J");
    assert_eq!(texts(&inline("script P"))[0].text, "𝒫");
}

fn finite(f: &Figure) -> bool {
    let mut ok = [f.width, f.ascent, f.descent]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0);
    for t in texts(f) {
        ok &= t.x.is_finite() && t.y.is_finite() && t.size.is_finite() && t.size > 0.0;
    }
    ok
}

#[test]
fn deep_nesting_is_finite() {
    // The nestings a row can hold: signs, upright functions, operators and a chain.
    // Each is as deep as the parser allows, `max_depth` levels, and the layout's own
    // bound must not refuse what the parser accepted. Structures are in
    // `deep_structures_are_finite`.
    let limits = Limits::default();
    let n = limits.max_depth as usize;
    for unit in ["- ", "cos ", "D ", "del ", "a + "] {
        let at = format!("{}x", unit.repeat(n));
        let e = expr(&at, Style::Inline, &limits);
        let f = e
            .layout(&opts(Style::Display, limits.clone()))
            .unwrap_or_else(|d| panic!("{unit}: {d:?}"));
        assert!(finite(&f.value), "{unit}");
        assert_eq!(
            texts(&f.value).len(),
            unit.split_whitespace().count() * n + 1,
            "{unit}"
        );
        let over = format!("{}x", unit.repeat(n + 1));
        let e = parse(&defs(), &over, Style::Inline, &limits).unwrap_err();
        assert_eq!(e[0].code.0, "limit.depth", "{unit}");
    }
}

#[test]
fn item_limit_is_an_error() {
    let src = vec!["a"; 10_000].join(" ");
    let e = expr(&src, Style::Inline, &Limits::default());
    let limits = Limits {
        max_items: 1000,
        ..Limits::default()
    };
    let d = e.layout(&opts(Style::Inline, limits)).unwrap_err();
    assert_eq!(d[0].code.0, "limit.items");
    // At the default limit the same terms lay out.
    let f = e
        .layout(&opts(Style::Inline, Limits::default()))
        .unwrap()
        .value;
    assert_eq!(texts(&f).len(), 10_000);
}

#[test]
fn unknown_glyphs_lay_out() {
    let f = inline("\"中😀e\u{301}\"");
    assert!(f.width > 0.0 && finite(&f));
    let svg = to_svg(&f.scene, &SvgOptions::default());
    assert!(svg.contains(">中😀e\u{301}</text>"), "{svg}");
    let svg = to_svg(&inline("\"a<b&c\"").scene, &SvgOptions::default());
    assert!(svg.contains(">a&lt;b&amp;c</text>"), "{svg}");
}

#[test]
fn layout_is_deterministic() {
    for src in SOURCES {
        for style in [Style::Inline, Style::Display] {
            let a = lay(src, style);
            let b = lay(src, style);
            assert_eq!(a, b, "{src}");
            let o = SvgOptions::default();
            assert_eq!(to_svg(&a.scene, &o), to_svg(&b.scene, &o), "{src}");
        }
    }
}

#[test]
fn display_style_is_display_size() {
    // An inline-parsed expression laid out as display is one row at display size.
    let e = expr("a = b", Style::Inline, &Limits::default());
    let f = e
        .layout(&opts(Style::Display, Limits::default()))
        .unwrap()
        .value;
    assert_eq!(f, inline("a = b"));
}

#[test]
fn bad_font_size_is_an_error() {
    let e = expr("x", Style::Inline, &Limits::default());
    for size in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let o = LayoutOptions {
            font_size: size,
            ..opts(Style::Inline, Limits::default())
        };
        let d = e.layout(&o).unwrap_err();
        assert_eq!(d[0].code.0, "eqn.bad-font-size", "{size}");
    }
    // A size whose figure overflows is refused, not drawn at infinity.
    let e = expr("a b c", Style::Inline, &Limits::default());
    let o = LayoutOptions {
        font_size: f64::MAX,
        ..opts(Style::Inline, Limits::default())
    };
    assert_eq!(e.layout(&o).unwrap_err()[0].code.0, "eqn.bad-font-size");
}

#[test]
fn mark_x_is_the_marked_point() {
    let f = inline("a mark = b");
    let eq = texts(&f).iter().find(|t| t.text == "=").unwrap().ink().0;
    assert!(close(f.mark_x.unwrap(), eq));
    assert_eq!(inline("a = b").mark_x, None);
}

const C: MathConstants = MathConstants::BUILTIN;

fn display(src: &str) -> Figure {
    lay(src, Style::Display)
}

/// Every path in a figure, in scene coordinates.
fn paths(f: &Figure) -> Vec<Vec<PathOp>> {
    fn walk(items: &[Item], out: &mut Vec<Vec<PathOp>>) {
        for item in items {
            match item {
                Item::Group { items, .. } => walk(items, out),
                Item::Path { ops, .. } => out.push(ops.clone()),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&f.scene.items, &mut out);
    out
}

fn points(ops: &[PathOp]) -> Vec<Point> {
    let mut out = Vec::new();
    for op in ops {
        match *op {
            PathOp::Move(p) | PathOp::Line(p) => out.push(p),
            PathOp::Quad(a, b) => out.extend([a, b]),
            PathOp::Cubic(a, b, c) => out.extend([a, b, c]),
            PathOp::Close => {}
        }
    }
    out
}

/// A path's extent: `(left, top, right, bottom)` in scene coordinates.
fn extent(ops: &[PathOp]) -> (f64, f64, f64, f64) {
    let ps = points(ops);
    let f = |g: fn(&Point) -> f64, min: bool| {
        ps.iter().map(g).fold(
            if min {
                f64::INFINITY
            } else {
                f64::NEG_INFINITY
            },
            |a, b| {
                if min { a.min(b) } else { a.max(b) }
            },
        )
    };
    (
        f(|p| p.x, true),
        f(|p| p.y, true),
        f(|p| p.x, false),
        f(|p| p.y, false),
    )
}

fn text<'a>(t: &'a [Glyphs], s: &str) -> &'a Glyphs {
    t.iter()
        .find(|g| g.text == s)
        .unwrap_or_else(|| panic!("no {s:?} in {t:?}"))
}

fn centre(g: &Glyphs) -> f64 {
    let (l, r) = g.ink();
    (l + r) / 2.0
}

#[test]
fn superscript_position() {
    let f = inline("x^2");
    let t = texts(&f);
    let (x, two) = (text(&t, "x"), text(&t, "2"));
    assert!(close(two.size, SIZE * C.script_scale), "{}", two.size);
    let shift = (f.scene.baseline - two.y) / SIZE;
    assert!(shift >= C.sup_shift_up - EPS, "{shift}");
    // The script starts at the base's width: the base box is `x`'s ink box.
    let base_right = x.ink().1;
    assert!(
        close(two.ink().0, base_right),
        "{} != {base_right}",
        two.ink().0
    );
    assert!(close(f.width, two.ink().1 + SIZE * C.space_after_script));
}

#[test]
fn subscript_tucks_italic() {
    let m = BuiltinMetrics;
    let f = inline("f_i");
    let t = texts(&f);
    let (base, i) = (text(&t, "f"), text(&t, "i"));
    let right = m.overhang(FontRole::MathItalic, 'f').right;
    assert!(right > 0.0);
    assert!(
        close(i.ink().0, base.ink().1 - SIZE * right),
        "{} {}",
        i.ink().0,
        base.ink().1
    );
    assert!(
        i.y > f.scene.baseline + SIZE * C.sub_shift_down - EPS,
        "{}",
        i.y
    );
}

#[test]
fn script_of_script_floors() {
    let f = inline("x^(y^(z^w))");
    let sizes: Vec<f64> = texts(&f).iter().map(|t| t.size).collect();
    let (s, ss) = (C.script_scale, C.script_script_scale);
    let want = [SIZE, SIZE * s, SIZE * ss, SIZE * ss];
    assert_eq!(sizes.len(), 4);
    for (got, want) in sizes.iter().zip(want) {
        assert!(close(*got, want), "{sizes:?}");
    }
    // Each level sits higher than the one below it.
    let ys: Vec<f64> = texts(&f).iter().map(|t| t.y).collect();
    assert!(ys.windows(2).all(|w| w[1] < w[0]), "{ys:?}");
}

#[test]
fn prime_and_subscript() {
    let f = inline("p'_i");
    let t = texts(&f);
    let (prime, i) = (text(&t, "\u{2032}"), text(&t, "i"));
    assert!(close(prime.x, i.x), "{} != {}", prime.x, i.x);
    assert!(prime.y <= f.scene.baseline - SIZE * C.prime_shift_up + EPS);
    assert!(i.y > f.scene.baseline, "{}", i.y);
    // The prime is clear of the italic base.
    let p = text(&t, "p");
    assert!(prime.x >= p.ink().1 + SIZE * C.prime_italic_gap - EPS);
    // A prime alone is `count` copies, after the gap.
    let t = texts(&inline("q'''"));
    assert_eq!(t[1].text, "\u{2032}\u{2032}\u{2032}");
    assert!(close(t[1].size, SIZE * C.prime_scale));
}

/// The one fraction rule in `f`: its centre y and its x range.
fn rule(f: &Figure) -> (f64, f64, f64) {
    let p = paths(f);
    assert_eq!(p.len(), 1, "{p:?}");
    let (l, t, r, b) = extent(&p[0]);
    assert!(close(b - t, SIZE * C.frac_rule), "{}", b - t);
    ((t + b) / 2.0, l, r)
}

#[test]
fn fraction_centred_on_axis() {
    let axis = BuiltinMetrics.font(FontRole::MathSymbol).axis_height;
    for f in [inline("(a)/(b)"), display("(a)/(b)")] {
        let (y, l, r) = rule(&f);
        assert!((y - (f.scene.baseline - SIZE * axis)).abs() <= 1e-9, "{y}");
        let mid = (l + r) / 2.0;
        let t = texts(&f);
        let (a, b) = (text(&t, "a"), text(&t, "b"));
        assert!(
            close(centre(a), mid) && close(centre(b), mid),
            "{} {} {mid}",
            centre(a),
            centre(b)
        );
        // 0.1 em of side bearing on each side of the rule.
        assert!(
            close(l, 0.1 * SIZE) && close(r, f.width - 0.1 * SIZE),
            "{l} {r} {}",
            f.width
        );
        // Numerator above the rule and denominator below, clear of it.
        assert!(a.y < y && b.y > y);
    }
}

#[test]
fn inline_fraction_is_smaller() {
    let num = |f: &Figure| text(&texts(f), "a").size;
    assert!(close(num(&inline("(a)/(b)")), SIZE * C.script_scale));
    assert!(close(num(&display("(a)/(b)")), SIZE));
    // The display constants put the parts further from the rule.
    let gap = |f: &Figure| {
        let t = texts(f);
        text(&t, "b").y - text(&t, "a").y
    };
    assert!(gap(&display("(a)/(b)")) > gap(&inline("(a)/(b)")));
}

#[test]
fn solidus_is_flat() {
    let f = inline("p^2//(2m)");
    assert!(paths(&f).is_empty());
    let t = texts(&f);
    let slash = text(&t, "/");
    assert_eq!(slash.y, f.scene.baseline);
    for s in ["p", "(", "m", ")"] {
        assert_eq!(text(&t, s).y, f.scene.baseline, "{s}");
    }
    // Set tight, as the book sets it: only the script's own space before it.
    let g = gaps(&f);
    let at = t.iter().position(|g| g.text == "/").unwrap();
    assert!(
        close(g[at - 1], SIZE * C.space_after_script) && close(g[at], 0.0),
        "{g:?}"
    );
}

#[test]
fn root_covers_content() {
    for f in [inline("sqrt(x+1)"), display("sqrt(x+1)")] {
        let p = paths(&f);
        assert_eq!(p.len(), 2, "the sign and the vinculum");
        let t = texts(&f);
        let content_top =
            f.scene.baseline - SIZE * BuiltinMetrics.font(FontRole::MathItalic).ascent;
        let (_, sign_top, sign_right, sign_bottom) = extent(&p[0]);
        assert!(
            content_top - sign_top >= SIZE * C.radical_gap - EPS,
            "{sign_top}"
        );
        // The sign reaches down to the content's bottom.
        let content_bottom = f.scene.baseline + SIZE * 0.208;
        assert!(sign_bottom >= content_bottom - EPS, "{sign_bottom}");
        let (vl, vt, vr, vb) = extent(&p[1]);
        assert!(close(vb - vt, SIZE * C.radical_rule));
        assert!(close(vt, sign_top), "{vt} {sign_top}");
        let (first, last) = (t[0].ink().0, t[t.len() - 1].ink().1);
        assert!(
            vl <= first && vl <= sign_right && vr >= last - EPS,
            "{vl} {vr} {first} {last}"
        );
        // The extra ascender is above the sign.
        assert!(close(
            f.scene.baseline - sign_top + SIZE * C.radical_extra_ascender,
            f.ascent
        ));
    }
}

/// Ink tops and bottoms measured from DejaVu, the built-in font, in em: the test's own
/// check on where an accent lands.
fn ink_top(c: &str) -> f64 {
    match c {
        "J" => 0.729,
        "C" | "G" => 0.742,
        "q" => 0.534,
        "p" => 0.533,
        _ => panic!("{c}"),
    }
}

fn accent_bottom(c: &str) -> f64 {
    match c {
        "\u{2dc}" => 0.639,
        "\u{2c6}" => 0.616,
        "\u{2d9}" => 0.652,
        _ => panic!("{c}"),
    }
}

#[test]
fn accent_over_base() {
    for (src, base, accent) in [
        ("tilde J", "J", "\u{2dc}"),
        ("hat C_t", "C", "\u{2c6}"),
        ("dot q", "q", "\u{2d9}"),
    ] {
        let f = inline(src);
        let t = texts(&f);
        let (b, a) = (text(&t, base), text(&t, accent));
        assert_eq!(a.role, FontRole::MathSymbol, "{src}");
        assert!(close(a.size, SIZE), "{src}");
        let lift = (f.scene.baseline - a.y) / SIZE;
        assert!(
            lift + accent_bottom(accent) > ink_top(base),
            "{src}: {lift}"
        );
        // Over the middle of the italic letter's top, which leans right of its ink box's
        // centre by the slant over half its height.
        let skew = centre(a) - centre(b);
        assert!(skew > 0.0 && skew < 0.1 * SIZE, "{src}: {skew}");
        assert!(
            a.ink().0 >= -EPS && f.ascent >= f.scene.baseline - a.y,
            "{src}"
        );
    }
    for (src, base) in [("bar G", "G"), ("vec p", "p")] {
        let f = inline(src);
        let p = paths(&f);
        assert_eq!(p.len(), 1, "{src}");
        let (l, top, r, bottom) = extent(&p[0]);
        let b = text(&texts(&f), base).clone();
        assert!(f.scene.baseline - bottom > SIZE * ink_top(base), "{src}");
        let (bl, br) = b.ink();
        assert!(
            l <= bl + 0.1 * SIZE && r >= br - 0.1 * SIZE,
            "{src}: {l} {r} {bl} {br}"
        );
        assert!(f.ascent >= f.scene.baseline - top - EPS, "{src}");
    }
    // Over an upright base, an accent is centred on its ink box.
    let f = inline("tilde Omega");
    let t = texts(&f);
    assert!(close(centre(&t[0]), centre(&t[1])), "{t:?}");
    // A script after an accent is set outside it.
    let f = inline("hat C_t");
    let t = texts(&f);
    assert!(text(&t, "t").ink().0 >= text(&t, "\u{2c6}").ink().1 - EPS);
    let f = inline("dot q^2");
    let t = texts(&f);
    let (dot, two) = (text(&t, "\u{2d9}"), text(&t, "2"));
    assert!(two.ink().0 >= dot.ink().1 - EPS);
}

#[test]
fn templates_are_closed_and_bounded() {
    use eqn_svg::templates as tp;
    type T = fn(f64) -> (Vec<PathOp>, f64);
    let shapes: [(&str, T); 15] = [
        ("paren left", |h| tp::paren(h, true)),
        ("angle left", |h| tp::angle(h, true)),
        ("angle right", |h| tp::angle(h, false)),
        ("paren right", |h| tp::paren(h, false)),
        ("bracket left", |h| tp::bracket(h, true)),
        ("bracket right", |h| tp::bracket(h, false)),
        ("brace left", |h| tp::brace(h, true)),
        ("brace right", |h| tp::brace(h, false)),
        ("bar", tp::bar),
        ("double bar", tp::double_bar),
        ("radical", tp::radical),
        ("sum", tp::sum),
        ("prod", tp::prod),
        ("integral", tp::integral),
        ("contour", tp::contour),
    ];
    for (name, shape) in shapes {
        for k in 0..=10 {
            let h = 1.0 + 0.5 * k as f64;
            let (ops, w) = shape(h);
            assert!(w > 0.0 && w.is_finite(), "{name} {h}");
            assert!(matches!(ops.first(), Some(PathOp::Move(_))), "{name} {h}");
            assert!(matches!(ops.last(), Some(PathOp::Close)), "{name} {h}");
            // Every subpath is closed before the next begins.
            for (i, op) in ops.iter().enumerate().skip(1) {
                if matches!(op, PathOp::Move(_)) {
                    assert_eq!(ops[i - 1], PathOp::Close, "{name} {h}");
                }
            }
            for p in points(&ops) {
                let inside = p.x >= -EPS && p.x <= w + EPS && p.y >= -h - EPS && p.y <= EPS;
                assert!(inside, "{name} at {h}: {p:?} outside {w} x {h}");
            }
            // The shape reaches its full height.
            let (_, top, _, bottom) = extent(&ops);
            assert!(
                close(top, -h) && close(bottom, 0.0),
                "{name} {h}: {top} {bottom}"
            );
        }
    }
}

#[test]
fn bin_becomes_ord_where_tex_makes_it() {
    // TeX's rules 5 and 6: `+` after an operator is a sign, so `sin + x` is spaced as
    // `sin` then an Ord: a thin space, then nothing.
    let g = gaps(&inline("sin + x"));
    assert!(close(g[0], SIZE * 3.0 / 18.0) && close(g[1], 0.0), "{g:?}");
    // After an Ord it stays binary.
    let g = gaps(&inline("a + x"));
    assert!(
        close(g[0], SIZE * 4.0 / 18.0) && close(g[1], SIZE * 4.0 / 18.0),
        "{g:?}"
    );
}

/// Metrics whose constants are all hostile.
struct Hostile(MathConstants);

impl Metrics for Hostile {
    fn advance(&self, role: FontRole, text: &str) -> f64 {
        BuiltinMetrics.advance(role, text)
    }
    fn font(&self, role: FontRole) -> FontMetrics {
        BuiltinMetrics.font(role)
    }
    fn overhang(&self, role: FontRole, c: char) -> Overhang {
        BuiltinMetrics.overhang(role, c)
    }
    fn ink(&self, role: FontRole, c: char) -> Ink {
        BuiltinMetrics.ink(role, c)
    }
    fn math_constants(&self) -> Option<&MathConstants> {
        Some(&self.0)
    }
}

/// Metrics whose ink is hostile for a few characters: NaN, ±∞, a huge value, or an
/// inverted extent. With `face`, it gives the face's ascent and descent for the first
/// three instead, which is what the layout should fall back to.
struct HostileInk {
    face: bool,
}

impl Metrics for HostileInk {
    fn advance(&self, role: FontRole, text: &str) -> f64 {
        BuiltinMetrics.advance(role, text)
    }
    fn font(&self, role: FontRole) -> FontMetrics {
        BuiltinMetrics.font(role)
    }
    fn ink(&self, role: FontRole, c: char) -> Ink {
        let f = BuiltinMetrics.font(role);
        let face = Ink {
            ascent: f.ascent,
            descent: f.descent,
        };
        let (ascent, descent) = match c {
            'x' | '(' | ')' => (f64::NAN, f64::NAN),
            'y' => (f64::INFINITY, f64::NEG_INFINITY),
            'z' | '\u{2dc}' => (1e9, -1e9),
            // Inverted: its top below its bottom. Within reach, so it is used as it is.
            'w' => {
                return Ink {
                    ascent: -0.3,
                    descent: -0.2,
                };
            }
            _ => return BuiltinMetrics.ink(role, c),
        };
        if self.face {
            face
        } else {
            Ink { ascent, descent }
        }
    }
}

#[test]
fn hostile_ink_falls_back_to_the_face() {
    for src in [
        "x^2",
        "(x y z)/w",
        "tilde x",
        "tilde w",
        "(y_z)",
        "sqrt(z)",
        "abs(w)",
        "sum_x y",
        "int_w^z x",
        "col(x, w)",
        "w^w_w",
    ] {
        for style in [Style::Inline, Style::Display] {
            let e = expr(src, style, &Limits::default());
            let run = |face: bool| {
                let m = HostileInk { face };
                let o = LayoutOptions {
                    metrics: &m,
                    ..opts(style, Limits::default())
                };
                e.layout(&o)
                    .unwrap_or_else(|d| panic!("{src}: {d:?}"))
                    .value
            };
            let f = run(false);
            assert!(finite(&f) && all_finite(&f.scene.items), "{src}");
            assert_eq!(f, run(false), "{src}: deterministic");
            assert_eq!(f, run(true), "{src}: the face's ink");
        }
    }
}

#[test]
fn hostile_constants_fall_back() {
    let nan = f64::NAN;
    let mut bad = MathConstants {
        script_scale: nan,
        script_script_scale: f64::INFINITY,
        ..C
    };
    for v in [
        &mut bad.sup_shift_up,
        &mut bad.sub_shift_down,
        &mut bad.frac_rule,
        &mut bad.frac_num_shift_up,
        &mut bad.radical_gap,
        &mut bad.radical_rule,
        &mut bad.accent_base_height,
        &mut bad.space_after_script,
        &mut bad.prime_scale,
        &mut bad.italic_slant,
        &mut bad.accent_headroom,
    ] {
        *v = nan;
    }
    bad.sub_top_max = -1.0;
    bad.sup_bottom_max_with_sub = nan;
    bad.sup_baseline_drop_max = f64::INFINITY;
    bad.sub_baseline_drop_min = -0.5;
    bad.frac_den_shift_down = f64::NEG_INFINITY;
    let sources = [
        "x^2",
        "f_i",
        "x_i^2",
        "(a)/(b)",
        "sqrt(x+1)",
        "tilde J",
        "p'_i",
        "x^(y^(z^w))",
    ];
    for src in sources {
        for style in [Style::Inline, Style::Display] {
            let e = expr(src, style, &Limits::default());
            let m = Hostile(bad.clone());
            let o = LayoutOptions {
                metrics: &m,
                ..opts(style, Limits::default())
            };
            let f = e
                .layout(&o)
                .unwrap_or_else(|d| panic!("{src}: {d:?}"))
                .value;
            // Every bad field fell back, so the figure is the built-in one.
            assert_eq!(f, lay(src, style), "{src}");
        }
    }
    // A finite slant or prime scale out of range falls back too, so the figure is the
    // built-in one rather than `eqn.bad-font-size`.
    let (slant0, prime0) = (C.italic_slant, C.prime_scale);
    for (slant, prime) in [
        (1e308, prime0),
        (1.5, prime0),
        (slant0, 0.0),
        (slant0, -1.0),
        (slant0, 1e300),
    ] {
        let m = Hostile(MathConstants {
            italic_slant: slant,
            prime_scale: prime,
            ..C
        });
        for src in ["tilde J", "p'_i", "hat C'_t"] {
            let e = expr(src, Style::Inline, &Limits::default());
            let o = LayoutOptions {
                metrics: &m,
                ..opts(Style::Inline, Limits::default())
            };
            let f = e
                .layout(&o)
                .unwrap_or_else(|d| panic!("{src} {slant:e} {prime:e}: {d:?}"))
                .value;
            assert_eq!(f, lay(src, Style::Inline), "{src} {slant:e} {prime:e}");
        }
    }
    // Scales outside (0, 1], or scriptscript larger than script, fall back too.
    for (s, ss) in [(0.0, 0.5), (1.5, 0.5), (0.8, 0.9), (-0.8, 0.65), (0.8, 0.0)] {
        let m = Hostile(MathConstants {
            script_scale: s,
            script_script_scale: ss,
            ..C
        });
        let e = expr("x^(y^z)", Style::Inline, &Limits::default());
        let o = LayoutOptions {
            metrics: &m,
            ..opts(Style::Inline, Limits::default())
        };
        let f = e.layout(&o).unwrap().value;
        let sizes: Vec<f64> = texts(&f).iter().map(|t| t.size).collect();
        assert!(
            sizes.windows(2).all(|w| w[1] <= w[0] && w[1] > 0.0),
            "{s} {ss}: {sizes:?}"
        );
        assert!(finite(&f), "{s} {ss}");
    }
    // A sound caller's value is used.
    let m = Hostile(MathConstants {
        script_scale: 0.5,
        script_script_scale: 0.4,
        ..C
    });
    let e = expr("x^2", Style::Inline, &Limits::default());
    let o = LayoutOptions {
        metrics: &m,
        ..opts(Style::Inline, Limits::default())
    };
    let f = e.layout(&o).unwrap().value;
    assert!(close(texts(&f)[1].size, SIZE * 0.5));
}

/// The deepest `n` for which `wrap` applied `n` times parses, found by bisection, so
/// the test follows the parser's own count.
fn deepest(wrap: &dyn Fn(usize) -> String, limits: &Limits) -> usize {
    let parses = |n: usize| parse(&defs(), &wrap(n), Style::Inline, limits).is_ok();
    let (mut lo, mut hi) = (1, 2 * limits.max_depth as usize);
    assert!(parses(lo) && !parses(hi));
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if parses(mid) { lo = mid } else { hi = mid }
    }
    lo
}

fn all_finite(items: &[Item]) -> bool {
    items.iter().all(|item| match item {
        Item::Group { items, .. } => all_finite(items),
        Item::Path { ops, .. } => points(ops)
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite()),
        Item::Text { at, size, .. } => at.x.is_finite() && at.y.is_finite() && size.is_finite(),
        Item::Line { a, b, .. } => [a.x, a.y, b.x, b.y].iter().all(|v| v.is_finite()),
        Item::Circle { c, r, .. } => [c.x, c.y, *r].iter().all(|v| v.is_finite()),
    })
}

#[test]
fn deep_structures_are_finite() {
    // Fractions, scripts, groups and brackets, each nested as deep as the parser allows.
    let limits = Limits::default();
    let nest = |open: &'static str, close: &'static str| {
        move |n: usize| format!("{}x{}", open.repeat(n), close.repeat(n))
    };
    type Wrap = Box<dyn Fn(usize) -> String>;
    let wraps: [(&str, Wrap); 8] = [
        ("superscripts", Box::new(nest("x^(", ")"))),
        ("subscripts", Box::new(nest("x_(", ")"))),
        ("numerators", Box::new(nest("(", ")/b"))),
        ("denominators", Box::new(nest("a/(", ")"))),
        ("brackets", Box::new(nest("(", ")"))),
        ("roots and accents", Box::new(nest("sqrt(tilde ", "')"))),
        ("columns", Box::new(nest("col(a, ", ")"))),
        ("tall brackets", Box::new(nest("((a)/(b) ", ")"))),
    ];
    let floor = SIZE * C.script_script_scale;
    for (name, wrap) in wraps {
        let n = deepest(&*wrap, &limits);
        assert!(n >= 50, "{name}: {n}");
        for style in [Style::Inline, Style::Display] {
            let e = expr(&wrap(n), Style::Inline, &limits);
            let f = e
                .layout(&opts(style, limits.clone()))
                .unwrap_or_else(|d| panic!("{name}: {d:?}"));
            let f = f.value;
            assert!(finite(&f) && all_finite(&f.scene.items), "{name}");
            for t in texts(&f) {
                assert!(t.size >= floor - EPS, "{name}: {}", t.size);
            }
        }
        let e = parse(&defs(), &wrap(n + 1), Style::Inline, &limits).unwrap_err();
        assert_eq!(e[0].code.0, "limit.depth", "{name}");
    }
}

const CLASSES: [f64; 4] = [1.5, 1.8, 2.4, 3.0];

fn axis_y(f: &Figure) -> f64 {
    f.scene.baseline - SIZE * BuiltinMetrics.font(FontRole::MathSymbol).axis_height
}

/// The ink height of the font's own `(`, in em: the most a glyph delimiter covers.
fn glyph_bound() -> f64 {
    let ink = BuiltinMetrics.ink(FontRole::MathUpright, '(');
    ink.ascent + ink.descent
}

/// The size class a delimiter around contents of this ink ascent and descent takes,
/// in em, or `None` for the glyph: the glyph if it covers TeX's 0.901 of the
/// contents (or all but 0.5 em), and otherwise drawn over all of them, with
/// `delimiter_pad` above and below.
fn class_for(ascent: f64, descent: f64, size: f64, axis: f64) -> Option<f64> {
    let h = 2.0 * (ascent - axis).max(descent + axis) / size;
    let required = (0.901 * h).max(h - 0.5);
    if required <= glyph_bound() {
        return None;
    }
    let need = h + 2.0 * C.delimiter_pad;
    Some(CLASSES.iter().copied().find(|&c| c >= need).unwrap_or(need))
}

/// The ink of a figure's glyphs and paths, above and below its baseline, in user
/// units.
fn ink_of(f: &Figure) -> (f64, f64) {
    let m = BuiltinMetrics;
    let (mut top, mut bottom) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for g in texts(f) {
        for c in g.text.chars() {
            let ink = m.ink(g.role, c);
            top = top.max(f.scene.baseline - g.y + ink.ascent * g.size);
            bottom = bottom.max(g.y - f.scene.baseline + ink.descent * g.size);
        }
    }
    for ops in paths(f) {
        let (_, t, _, b) = extent(&ops);
        top = top.max(f.scene.baseline - t);
        bottom = bottom.max(b - f.scene.baseline);
    }
    (top, bottom)
}

fn count(t: &[Glyphs], s: &str) -> usize {
    t.iter().filter(|g| g.text == s).count()
}

#[test]
fn small_fence_uses_glyph() {
    for f in [inline("(t, q)"), display("(t, q)")] {
        assert!(paths(&f).is_empty());
        let t = texts(&f);
        assert_eq!(t.first().unwrap().text, "(");
        assert_eq!(t.last().unwrap().text, ")");
        assert_eq!(text(&t, "(").role, FontRole::MathUpright);
        // The comma is Punct: a thin space after it and none before.
        let g = gaps(&f);
        assert!(close(g[1], 0.0) && close(g[2], SIZE * 3.0 / 18.0), "{g:?}");
    }
    let g = gaps(&inline("(t; q)"));
    assert!(close(g[1], 0.0) && close(g[2], SIZE * 3.0 / 18.0), "{g:?}");
}

#[test]
fn accent_overshoot_does_not_grow_a_fence() {
    // An accent over a capital reaches past the font's `(`, as a script does; the
    // book sets plain parentheses round it (5.53), so the fence stays the glyph and
    // the accent stands above it.
    for f in [
        display("(tilde J @ (D g))"),
        display("(hat C_t)"),
        inline("(vec F)"),
    ] {
        let t = texts(&f);
        assert_eq!(count(&t, "("), count(&t, ")"));
        assert!(count(&t, "(") >= 1, "{t:?}");
        // Only the drawn accent, if any, is a path.
        assert!(paths(&f).len() <= 1, "{:?}", paths(&f).len());
    }
    // Contents that are tall in their own right still draw.
    assert_eq!(paths(&display("(tilde J (a)/(b))")).len(), 3);
}

#[test]
fn tall_fence_uses_path() {
    let axis = SIZE * BuiltinMetrics.font(FontRole::MathSymbol).axis_height;
    for style in [Style::Inline, Style::Display] {
        let (ascent, descent) = ink_of(&lay("(a)/(b)", style));
        let want = class_for(ascent, descent, SIZE, axis).expect("drawn");
        let f = lay("((a)/(b))", style);
        let t = texts(&f);
        assert!(!t.iter().any(|g| g.text == "(" || g.text == ")"), "{t:?}");
        let p = paths(&f);
        assert_eq!(p.len(), 3, "two delimiters and the rule");
        let (open, close_) = (extent(&p[0]), extent(&p[2]));
        for (l, top, r, bottom) in [open, close_] {
            assert!(
                close(bottom - top, SIZE * want),
                "{style:?}: {} != {want}",
                (bottom - top) / SIZE
            );
            assert!(
                close((top + bottom) / 2.0, axis_y(&f)),
                "centred on the axis"
            );
            assert!(r > l);
        }
        // Open at the left, the content between, close at the right.
        assert!(open.2 <= text(&t, "a").ink().0 + EPS);
        assert!(close_.0 >= text(&t, "a").ink().1 - EPS);
        assert!(close(close_.2, f.width) || close_.2 <= f.width);
        assert!(CLASSES.contains(&want));
    }
}

/// Metrics whose italic face is `ascent` tall, for exact size classes.
struct TallItalic(f64);

impl Metrics for TallItalic {
    fn advance(&self, role: FontRole, text: &str) -> f64 {
        BuiltinMetrics.advance(role, text)
    }
    fn font(&self, role: FontRole) -> FontMetrics {
        let f = BuiltinMetrics.font(role);
        match role {
            FontRole::MathItalic => FontMetrics {
                ascent: self.0,
                ..f
            },
            _ => f,
        }
    }
    fn overhang(&self, role: FontRole, c: char) -> Overhang {
        BuiltinMetrics.overhang(role, c)
    }
}

#[test]
fn size_class_is_exact() {
    // `TallItalic` has no ink tables, so its ink is its face. At font size 1, `(x)`
    // has contents h = 2 (ascent − axis) em. The glyph serves while 0.901 h is within
    // its 1 em (the face's `(`), and a drawn one covers h and 2 pad more. So an
    // ascent puts that need where the test likes, either side of each bound.
    let axis = BuiltinMetrics.font(FontRole::MathSymbol).axis_height;
    let face = BuiltinMetrics.font(FontRole::MathUpright);
    let glyph = face.ascent + face.descent;
    let e = expr("(x)", Style::Inline, &Limits::default());
    let height = |need: f64| {
        let m = TallItalic((need - 2.0 * C.delimiter_pad) / 2.0 + axis);
        let o = LayoutOptions {
            font_size: 1.0,
            metrics: &m,
            ..opts(Style::Inline, Limits::default())
        };
        let f = e.layout(&o).unwrap().value;
        let p = paths(&f);
        match p.as_slice() {
            [] => None,
            [open, _] => {
                let (_, top, _, bottom) = extent(open);
                Some(bottom - top)
            }
            _ => panic!("{p:?}"),
        }
    };
    let d = 1e-6;
    let bound = glyph / 0.901 + 2.0 * C.delimiter_pad;
    assert_eq!(height(1.0), None);
    assert_eq!(height(bound - d), None);
    assert!(close(height(bound + d).unwrap(), 1.5));
    for (i, &c) in CLASSES.iter().enumerate() {
        assert!(close(height(c - d).unwrap(), c), "{c}");
        let above = height(c + d).unwrap();
        match CLASSES.get(i + 1) {
            Some(&next) => assert!(close(above, next), "{c}: {above}"),
            None => assert!((above - (c + d)).abs() < 1e-9, "{above}"),
        }
    }
    assert!((height(4.5).unwrap() - 4.5).abs() < 1e-9);
}

#[test]
fn col_stacks_centred() {
    for f in [inline("col(t, q, p)"), display("col(t, q, p)")] {
        let t = texts(&f);
        let ys: Vec<f64> = ["t", "q", "p"].iter().map(|s| text(&t, s).y).collect();
        assert!(
            ys.windows(2)
                .all(|w| w[1] - w[0] >= SIZE * C.stack_baseline_min - EPS),
            "{ys:?}"
        );
        // Equal rows, so the middle row's box is centred on the axis.
        let face = BuiltinMetrics.font(FontRole::MathItalic);
        let mid = ys[1] - SIZE * (face.ascent - face.descent) / 2.0;
        assert!(close(mid, axis_y(&f)), "{mid} {}", axis_y(&f));
        assert!(close(centre(text(&t, "t")), centre(text(&t, "q"))));
        // Inside drawn parentheses, centred on the axis too.
        let p = paths(&f);
        assert_eq!(p.len(), 2);
        let (_, top, _, bottom) = extent(&p[0]);
        assert!(close((top + bottom) / 2.0, axis_y(&f)));
        // Drawn, they cover all the ink between them, and a pad more each side
        // (5.238: at TeX's 0.901 the outer rows stood past the ends).
        let m = BuiltinMetrics;
        let ink_top = ys[0] - SIZE * m.ink(FontRole::MathItalic, 't').ascent;
        let ink_bottom = ys[2] + SIZE * m.ink(FontRole::MathItalic, 'p').descent;
        let pad = C.delimiter_pad * SIZE;
        assert!(
            top <= ink_top - pad + EPS && bottom >= ink_bottom + pad - EPS,
            "{top} {bottom}"
        );
        assert!(!t.iter().any(|g| g.text == ","), "separators are not drawn");
    }
}

#[test]
fn matrix_columns_align() {
    let f = display("matrix((a,bb),(ccc,d))");
    let t = texts(&f);
    let (a, bb, ccc, d) = (
        text(&t, "a"),
        text(&t, "bb"),
        text(&t, "ccc"),
        text(&t, "d"),
    );
    assert!(
        close(centre(a), centre(ccc)),
        "{} {}",
        centre(a),
        centre(ccc)
    );
    assert!(close(centre(bb), centre(d)), "{} {}", centre(bb), centre(d));
    assert!(close(a.y, bb.y) && close(ccc.y, d.y) && ccc.y > a.y);
    // The first column is as wide as `ccc`, and the gap is `matrix_column_gap`.
    let first_right = ccc.ink().1;
    let second_left = bb.ink().0.min(d.ink().0);
    assert!(
        close(second_left - first_right, SIZE * C.matrix_column_gap),
        "{}",
        second_left - first_right
    );
    assert_eq!(paths(&f).len(), 2, "parentheses");
}

#[test]
fn a_one_row_stack_keeps_the_baseline() {
    // One row is a line of text: it sits on its neighbours' baseline, not centred
    // on the axis (under DejaVu, centring moved it 0.1 em).
    for src in [
        "a row(x, y) b",
        "a pile(x) b",
        "a col(x) b",
        "a matrix((x, y)) b",
    ] {
        let f = inline(src);
        let t = texts(&f);
        let a = text(&t, "a").y;
        for s in ["x", "b"] {
            assert!(
                close(text(&t, s).y, a),
                "{src}: {s} at {} not {a}",
                text(&t, s).y
            );
        }
    }
}

#[test]
fn row_has_no_delimiters() {
    let f = display("[row(p_x, p_y)] col(r cos theta, r sin theta)");
    let t = texts(&f);
    assert_eq!(count(&t, ","), 0, "separators are not drawn");
    assert_eq!(
        (count(&t, "("), count(&t, ")")),
        (0, 0),
        "the column's are drawn"
    );
    // The row's subscripts do not make its brackets taller: they are the font's.
    assert_eq!((count(&t, "["), count(&t, "]")), (1, 1));
    assert_eq!(paths(&f).len(), 2);
    // Every delimiter, glyph or path, by its x range.
    let mut delims: Vec<(f64, f64, bool)> = t
        .iter()
        .filter(|g| ["[", "]", "(", ")"].contains(&g.text.as_str()))
        .map(|g| (g.ink().0, g.ink().1, g.text == "[" || g.text == "]"))
        .collect();
    for ops in paths(&f) {
        // A drawn bracket is all straight lines, and a parenthesis is curved.
        let (l, _, r, _) = extent(&ops);
        let bracket = !ops.iter().any(|o| matches!(o, PathOp::Cubic(..)));
        delims.push((l, r, bracket));
    }
    delims.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(delims.len(), 4, "{delims:?}");
    let kinds: Vec<bool> = delims.iter().map(|d| d.2).collect();
    assert_eq!(kinds, [true, true, false, false], "{delims:?}");
    let inside =
        |g: &Glyphs, i: usize| delims[i].1 <= g.ink().0 + EPS && g.ink().1 <= delims[i + 1].0 + EPS;
    let ps: Vec<&Glyphs> = t.iter().filter(|g| g.text == "p").collect();
    let rs: Vec<&Glyphs> = t.iter().filter(|g| g.text == "r").collect();
    assert_eq!((ps.len(), rs.len()), (2, 2));
    assert!(ps.iter().all(|g| inside(g, 0)) && rs.iter().all(|g| inside(g, 2)));
    // The row's items are on one line, apart; the column's are stacked.
    assert!(close(ps[0].y, ps[1].y) && ps[1].ink().0 > ps[0].ink().1);
    assert!(rs[1].y > rs[0].y);
    let pile = display("pile(a, b)");
    assert!(paths(&pile).is_empty());
    assert_eq!(texts(&pile).len(), 2);
}

#[test]
fn fences_and_norms() {
    let f = inline("|x| < 1");
    assert!(paths(&f).is_empty());
    assert_eq!(count(&texts(&f), "|"), 2);
    let f = inline("V(||x||)");
    assert!(paths(&f).is_empty());
    let t = texts(&f);
    assert_eq!(count(&t, "\u{2016}"), 2);
    assert_eq!(text(&t, "\u{2016}").role, FontRole::MathUpright);
    let f = inline("abs(x) + norm(y)");
    assert_eq!(
        (count(&texts(&f), "|"), count(&texts(&f), "\u{2016}")),
        (2, 2)
    );
    // Tall, they are drawn: one bar a side, or two.
    let f = display("|(a)/(b)|");
    assert!(!texts(&f).iter().any(|g| g.text == "|"));
    let p = paths(&f);
    assert_eq!(p.len(), 3);
    let subpaths = |ops: &[PathOp]| ops.iter().filter(|o| matches!(o, PathOp::Move(_))).count();
    assert_eq!((subpaths(&p[0]), subpaths(&p[2])), (1, 1));
    let f = display("||(a)/(b)||");
    assert!(!texts(&f).iter().any(|g| g.text == "\u{2016}"));
    let p = paths(&f);
    assert_eq!(p.len(), 3);
    assert_eq!((subpaths(&p[0]), subpaths(&p[2])), (2, 2));
}

#[test]
fn delimiters_fit_their_own_contents() {
    // A tall fence beside a short one: each is as tall as it needs, no more.
    let f = display("(x) ((a)/(b))");
    let t = texts(&f);
    assert_eq!((count(&t, "("), count(&t, ")")), (1, 1));
    assert_eq!(paths(&f).len(), 3);
    // A mark after a drawn fence still lands at the relation.
    let f = inline("((a)/(b)) mark = c");
    let eq = text(&texts(&f), "=").ink().0;
    assert!(close(f.mark_x.unwrap(), eq));
}

#[test]
fn glyph_fence_round_scripts() {
    // A script reaching past its base's ink does not stretch the bracket round it,
    // as TeX never stretches a text parenthesis.
    for src in [
        "F(t, q_i)",
        "(x^2)",
        "F_2(t; r, theta; p_x, p_y)",
        "{A^i, B_j}",
        "(t, q)",
    ] {
        for f in [inline(src), display(src)] {
            assert!(paths(&f).is_empty(), "{src}");
            let t = texts(&f);
            let (open, close_) = if src.starts_with('{') {
                ("{", "}")
            } else {
                ("(", ")")
            };
            assert_eq!((count(&t, open), count(&t, close_)), (1, 1), "{src}");
        }
    }
}

#[test]
fn script_overshoot_is_ignored() {
    // Deliberate: even a tall superscript is overshoot, so the bracket is the glyph.
    for f in [inline("(e^((a)/(b)))"), display("(e^((a)/(b)))")] {
        let t = texts(&f);
        assert_eq!((count(&t, "("), count(&t, ")")), (1, 1));
        assert_eq!(paths(&f).len(), 1, "the fraction's rule only");
    }
}

#[test]
fn tall_content_still_draws() {
    for f in [inline("((a)/(b))"), display("((a)/(b))")] {
        let t = texts(&f);
        assert_eq!((count(&t, "("), count(&t, ")")), (0, 0));
        assert_eq!(paths(&f).len(), 3);
    }
}

#[test]
fn sub_sup_pair_height() {
    let m = BuiltinMetrics;
    let f = inline("x_i^2");
    let t = texts(&f);
    let (i, two) = (text(&t, "i"), text(&t, "2"));
    let rise = f.scene.baseline - two.y;
    let shift = C.sup_shift_up * SIZE;
    assert!(rise >= shift - EPS, "{rise}");
    // Raised past the shift only by rule 18f: to a bottom at `sup_bottom_max_with_sub`.
    let two_bottom = two.y + m.ink(two.role, '2').descent * two.size;
    if rise > shift + EPS {
        assert!(
            close(
                f.scene.baseline - two_bottom,
                C.sup_bottom_max_with_sub * SIZE
            ),
            "{rise}"
        );
    }
    // The 2's ink bottom is above the i's ink top, by the gap.
    let i_top = i.y - m.ink(i.role, 'i').ascent * i.size;
    assert!(
        i_top - two_bottom >= C.sub_sup_gap_min * SIZE - EPS,
        "{two_bottom} {i_top}"
    );
}

#[test]
fn drawn_fence_sides_are_open_close() {
    // Ord then Open, and Close then Ord, have no space: a drawn bracket after `F` is
    // set as a glyph one is.
    let f = inline("F((a)/(b)) x");
    let t = texts(&f);
    let p = paths(&f);
    assert_eq!(p.len(), 3);
    let (open, close_) = (extent(&p[0]), extent(&p[2]));
    let h = (open.3 - open.1) / SIZE;
    let bearing = |left: bool| {
        let (ops, w) = eqn_svg::templates::paren(h, left);
        let (l, _, r, _) = extent(&ops);
        if left { l } else { w - r }
    };
    let gap = open.0 - text(&t, "F").ink().1;
    assert!(close(gap, bearing(true) * SIZE), "{gap}");
    let gap = text(&t, "x").ink().0 - close_.2;
    assert!(close(gap, bearing(false) * SIZE), "{gap}");
}

#[test]
fn display_sum_limits_under_over() {
    let f = display("sum_(i=0)^n x_i");
    let p = paths(&f);
    assert_eq!(p.len(), 1);
    let (l, t, r, b) = extent(&p[0]);
    // The sign is the display height, centred on the axis.
    assert!(
        close((b - t) / SIZE, C.display_operator_min_height),
        "{}",
        (b - t) / SIZE
    );
    assert!(close((t + b) / 2.0, axis_y(&f)));
    let g = texts(&f);
    // `i=0` is three items, `n` is the upper limit, and `x_i` the term.
    let n = text(&g, "n");
    let zero = text(&g, "0");
    let ni = BuiltinMetrics.ink(n.role, 'n');
    let zi = BuiltinMetrics.ink(zero.role, '0');
    let size = SIZE * C.script_scale;
    assert!(close(n.size, size));
    let n_bottom = n.y + ni.descent * n.size;
    assert!(
        t - n_bottom >= C.upper_limit_gap_min * size - EPS,
        "{}",
        t - n_bottom
    );
    let zero_top = zero.y - zi.ascent * zero.size;
    assert!(
        zero_top - b >= C.lower_limit_gap_min * size - EPS,
        "{}",
        zero_top - b
    );
    // Each limit is centred on the sign.
    assert!(
        (centre(n) - (l + r) / 2.0).abs() < 1.0,
        "{} {}",
        centre(n),
        (l + r) / 2.0
    );
    let lower: Vec<&Glyphs> = g.iter().filter(|g| g.y > b).collect();
    let (ll, lr) = (
        lower
            .iter()
            .map(|g| g.ink().0)
            .fold(f64::INFINITY, f64::min),
        lower
            .iter()
            .map(|g| g.ink().1)
            .fold(f64::NEG_INFINITY, f64::max),
    );
    assert!(
        ((ll + lr) / 2.0 - (l + r) / 2.0).abs() < 1.0,
        "{} {}",
        (ll + lr) / 2.0,
        (l + r) / 2.0
    );
    // The term follows the sign, past its limits.
    assert!(text(&g, "x").ink().0 >= r);
}

#[test]
fn inline_sum_limits_beside() {
    let f = inline("sum_(i=0)^n x_i");
    let p = paths(&f);
    let (_, t, r, b) = extent(&p[0]);
    assert!(close((b - t) / SIZE, C.text_operator_height));
    assert!(close((t + b) / 2.0, axis_y(&f)));
    let g = texts(&f);
    let n = text(&g, "n");
    let zero = text(&g, "0");
    assert!(
        n.ink().0 >= r - EPS && zero.ink().0 >= r - EPS,
        "{r} {} {}",
        n.ink().0,
        zero.ink().0
    );
    assert!(n.y < zero.y);
}

#[test]
fn sum_in_fraction_is_text_size() {
    let f = display("(sum_i a_i)/(sum_i b_i)");
    let p = paths(&f);
    assert_eq!(p.len(), 3, "two signs and the bar");
    let signs: Vec<_> = p
        .iter()
        .map(|o| extent(o))
        .filter(|e| e.3 - e.1 > SIZE / 2.0)
        .collect();
    assert_eq!(signs.len(), 2);
    let g = texts(&f);
    for (l, t, r, b) in signs {
        assert!(
            close((b - t) / SIZE, C.text_operator_height),
            "{}",
            (b - t) / SIZE
        );
        // Its own limit is beside it: the nearest `i` at this sign's height stands
        // right of the sign's edge, and its baseline no lower than rule 18a drops a
        // script from the sign's bottom (a stacked limit is further, by the drop minimum).
        let own = g
            .iter()
            .filter(|g| g.text == "i" && (g.y - (t + b) / 2.0).abs() <= SIZE)
            .min_by(|a, c| a.ink().0.total_cmp(&c.ink().0))
            .unwrap_or_else(|| panic!("no limit near the sign at {l}"));
        assert!(
            own.ink().0 >= r - EPS,
            "limit at {} not right of {r}",
            own.ink().0
        );
        let drop = C.sub_baseline_drop_min * SIZE;
        assert!(
            own.y <= b + drop + EPS,
            "limit baseline {} below sign bottom {b}",
            own.y
        );
    }
}

#[test]
fn integral_limits_beside_always() {
    for style in [Style::Display, Style::Inline] {
        let f = lay("int_(x_0)^x", style);
        let p = paths(&f);
        let (_, t, r, b) = extent(&p[0]);
        let want = if style == Style::Display {
            C.display_integral_height
        } else {
            C.text_integral_height
        };
        assert!(close((b - t) / SIZE, want), "{}", (b - t) / SIZE);
        assert!(close((t + b) / 2.0, axis_y(&f)));
        let g = texts(&f);
        let (mut xs, zero) = (g.iter().filter(|g| g.text == "x"), text(&g, "0"));
        let (first, second) = (xs.next().unwrap(), xs.next().unwrap());
        assert!(xs.next().is_none());
        let (upper, lower) = if first.y < second.y {
            (first, second)
        } else {
            (second, first)
        };
        // As TeX sets them: the upper beside the top hook, a little clear of it, and
        // the lower back under the top hook by the slant, beside the bottom hook (5.90).
        let slant = 0.2 * (b - t);
        assert!(
            (upper.x - lower.x - slant - 0.08 * SIZE).abs() < 1e-6,
            "{} {}",
            upper.x,
            lower.x
        );
        assert!(upper.ink().0 >= r + 0.08 * SIZE - EPS, "{}", upper.ink().0);
        assert!(
            lower.ink().0 < r,
            "lower limit {} not tucked under the hook {r}",
            lower.ink().0
        );
        assert!(zero.y >= lower.y - EPS && lower.y > upper.y);
        // The lower limit clears the sign: no point of the outline at the limit's
        // height (control points included) stands right of the limit's left edge.
        let ink = BuiltinMetrics.ink(lower.role, 'x');
        let (top, bottom) = (
            lower.y - ink.ascent * lower.size,
            lower.y + ink.descent * lower.size,
        );
        for q in points(&p[0]).iter().filter(|q| q.y >= top && q.y <= bottom) {
            assert!(
                q.x < lower.ink().0,
                "{style:?}: outline at ({}, {}) under the limit at {}",
                q.x,
                q.y,
                lower.ink().0
            );
        }
        // A tall lower limit reaches higher up the stem, where it leans further right,
        // and still clears it.
        for src in ["int_(B)", "int_(del R)"] {
            let f = lay(src, style);
            let p = paths(&f);
            assert_eq!(p.len(), 1, "{src}");
            let g = texts(&f);
            let left = g.iter().map(|g| g.ink().0).fold(f64::INFINITY, f64::min);
            let (mut top, mut bottom) = (f64::INFINITY, f64::NEG_INFINITY);
            for t in &g {
                let ink = BuiltinMetrics.ink(t.role, t.text.chars().next().unwrap());
                top = top.min(t.y - ink.ascent * t.size);
                bottom = bottom.max(t.y + ink.descent * t.size);
            }
            for q in points(&p[0]).iter().filter(|q| q.y >= top && q.y <= bottom) {
                assert!(
                    q.x < left,
                    "{src} {style:?}: outline at ({}, {}) under the limit at {left}",
                    q.x,
                    q.y
                );
            }
        }
    }
}

#[test]
fn adjacent_ops_do_not_touch() {
    let f = display("oint_(del R) sum_i p_i d q^i");
    let p = paths(&f);
    assert_eq!(p.len(), 2);
    let (_, _, oint_right, _) = extent(&p[0]);
    let (sum_left, ..) = extent(&p[1]);
    let g = texts(&f);
    let mut right = oint_right;
    for s in ["\u{2202}", "R"] {
        right = right.max(text(&g, s).ink().1);
    }
    assert!(
        sum_left - right >= SIZE * 3.0 / 18.0 - EPS,
        "{}",
        sum_left - right
    );
    // Vertically too: the sum's limits are beneath and above its sign.
    let (sl, st, sr, sb) = extent(&p[1]);
    let i = g.iter().find(|g| g.text == "i").unwrap();
    assert!(
        i.y > sb && i.ink().0 >= sl - 1.0 && i.ink().1 <= sr + 1.0,
        "{st}"
    );
}

/// The built-in metrics, but with an italic `x` whose ink is `.0` em tall.
struct InkX(f64);

impl Metrics for InkX {
    fn advance(&self, role: FontRole, text: &str) -> f64 {
        BuiltinMetrics.advance(role, text)
    }
    fn font(&self, role: FontRole) -> FontMetrics {
        BuiltinMetrics.font(role)
    }
    fn overhang(&self, role: FontRole, c: char) -> Overhang {
        BuiltinMetrics.overhang(role, c)
    }
    fn ink(&self, role: FontRole, c: char) -> Ink {
        match (role, c) {
            (FontRole::MathItalic, 'x') => Ink {
                ascent: self.0,
                descent: 0.0,
            },
            _ => BuiltinMetrics.ink(role, c),
        }
    }
}

#[test]
fn bars_and_parens_are_drawn_from_the_same_height() {
    // A delimiter no taller than the font's `(` is bounded by the `(`: the font's
    // shorter `|` stands for a text bar as its `(` does for a text paren. Contents that
    // ask for a height between the two keep glyphs of both kinds.
    let height = |c| {
        let ink = BuiltinMetrics.ink(FontRole::MathUpright, c);
        ink.ascent + ink.descent
    };
    let (bar, paren) = (height('|'), height('('));
    assert!(bar < paren, "{bar} {paren}");
    let axis = BuiltinMetrics.font(FontRole::MathSymbol).axis_height;
    let lay = |m: &InkX, src: &str| {
        let o = LayoutOptions {
            font_size: 1.0,
            metrics: m,
            ..opts(Style::Inline, Limits::default())
        };
        expr(src, Style::Inline, &Limits::default())
            .layout(&o)
            .unwrap()
            .value
    };
    let between = InkX((bar + paren) / 2.0 / 0.901 / 2.0 + axis);
    let f = lay(&between, "(x)");
    let t = texts(&f);
    assert_eq!((count(&t, "("), count(&t, ")"), paths(&f).len()), (1, 1, 0));
    let f = lay(&between, "|x|");
    assert_eq!((count(&texts(&f), "|"), paths(&f).len()), (2, 0));
    // Past the `(`, both are drawn.
    let above = InkX((paren + 0.01) / 0.901 / 2.0 + axis);
    assert_eq!(paths(&lay(&above, "(x)")).len(), 2);
    assert_eq!(paths(&lay(&above, "|x|")).len(), 2);
}

#[test]
fn letters_and_scripts_keep_glyph_fences() {
    // Every fence kind round a tall letter, a descender, or a letter with scripts or
    // a prime stays the font's glyphs, inline and in display: a line of letters never
    // draws its delimiters. DejaVu's `|` is 0.844 em, so a bound by its own ink drew
    // the bars of `|d|` and the norm of `||y||` at 1.5 em; and an unmeasured `…` took
    // the face's box for its ink and drew the parens of (5.291).
    let fences = [
        ("(", ")", "(", ")"),
        ("[", "]", "[", "]"),
        ("{", "}", "{", "}"),
        ("|", "|", "|", "|"),
        ("||", "||", "\u{2016}", "\u{2016}"),
    ];
    let contents = [
        "d",
        "f",
        "b",
        "l",
        "k",
        "h",
        "y",
        "j",
        "g",
        "theta",
        "beta",
        "d f",
        "d_i",
        "f^2",
        "k_i^2",
        "f'",
        "l_(i j)",
        "b^(k)",
        "d x",
        "q^0, ..., q^n",
        "b_0, cdots, b_k",
        "x in y",
        "x mapsto y",
    ];
    for (open, close, o, c) in fences {
        for body in contents {
            let src = format!("{open}{body}{close}");
            for f in [inline(&src), display(&src)] {
                let t = texts(&f);
                let glyphs = if o == c {
                    (count(&t, o), 0)
                } else {
                    (count(&t, o), count(&t, c))
                };
                let want = if o == c { (2, 0) } else { (1, 1) };
                assert_eq!((glyphs, paths(&f).len()), (want, 0), "{src}");
            }
        }
    }
}

#[test]
fn bigop_height_counts_in_full_for_fences() {
    // `(sum_i a_i)` inline: the operator's own height counts in full.
    let f = inline("(sum_i a_i)");
    let t = texts(&f);
    assert_eq!((count(&t, "("), count(&t, ")"), paths(&f).len()), (1, 1, 1));
    // Taller operators draw: display height, and a text-size integral.
    assert!(paths(&display("(sum_i a_i)")).len() > 1);
    assert!(paths(&inline("(int_i a_i)")).len() > 2);
}

// Display rows (notation rules §7). Each row of a display is laid out as it would be
// alone, and then moved: so the offset of a row is the offset of its glyphs from the
// same row laid out by itself.

const R5_3: &str = "p' = del_2 L'(t, q', v')
   = del_2 L(t, F(t, q'), del_0 F(t, q') + del_1 F(t, q') v') del_1 F(t, q')
   = p del_1 F(t, q'),";
const R5_7: &str = "H'(t, q', p')
  = p' v' - L'(t, q', v')
  = p v - L(t, q, v) - p del_0 F(t, q')";
const R5_50: &str = "J * D H(C_\"H\"(s'))
  = D C_\"H\"(s') * J * ((D C_\"H\"(s'))^(script T) * D H(C_\"H\"(s'))).";
const R5_113: &str = "-(del_2 H')^j (del_1 (del_2 F_1)_j)_i
  = (del_1 H)_i + (del_2 H)^j (del_1 (del_1 F_1)_j)_i + (del_1 del_0 F_1)_i
(del_1 H')_i - (del_2 H')^j (del_2 (del_2 F_1)_j)_i
  = (del_2 H)^j (del_2 (del_1 F_1)_j)_i + (del_2 del_0 F_1)_i";
const R5_173: &str = "(x, y)         = del_2 F_2(t; r, theta; p_x, p_y)
               = (r cos theta, r sin theta)
[p_r, p_theta] = del_1 F_2(t; r, theta; p_x, p_y)
               = [p_x cos theta + p_y sin theta, -p_x r sin theta + p_y r cos theta].";
const R5_8: &str = "H'(t, q', p') = H(t, F(t, q'), p' (del_1 F(t, q'))^(-1))
                - (p' (del_1 F(t, q'))^(-1)) del_0 F(t, q').";
const MARKED: &str = "(x+1)^2 mark = (x+1)(x+1)\nlineup = x^2 + 2x + 1";

/// The displays of the rules, each of several rows.
const DISPLAYS: &[&str] = &[R5_3, R5_7, R5_50, R5_113, R5_173, R5_8, MARKED, "= a\n+ b"];

/// The `(dx, dy)` of each row of the display `src`: where its glyphs are, against the
/// same row laid out alone in display.
fn row_offsets(src: &str) -> Vec<(f64, f64)> {
    let all = texts(&display(src));
    let mut at = 0;
    let mut out = Vec::new();
    for row in src.lines() {
        let alone = display(row);
        let t = texts(&alone);
        let (first, mine) = (&t[0], &all[at]);
        assert_eq!(first.text, mine.text, "{row}");
        let dy = (mine.y - display(src).scene.baseline) - (first.y - alone.scene.baseline);
        out.push((mine.x - first.x, dy));
        at += t.len();
    }
    assert_eq!(at, all.len(), "{src}");
    out
}

/// The atom x of every `=` in a figure, which is the left of its ink box.
fn equals(f: &Figure) -> Vec<f64> {
    texts(f)
        .iter()
        .filter(|g| g.text == "=")
        .map(|g| g.ink().0)
        .collect()
}

fn all_close(xs: &[f64]) -> bool {
    xs.windows(2).all(|w| close(w[0], w[1]))
}

#[test]
fn first_relations_share_a_column() {
    let eq = equals(&display(R5_3));
    assert_eq!(eq.len(), 3);
    assert!(all_close(&eq), "{eq:?}");
    assert!(eq[0] > 0.0);
}

#[test]
fn standalone_first_row() {
    let rows = row_offsets(R5_7);
    assert!(close(rows[0].0, 0.0), "{rows:?}");
    let eq = equals(&display(R5_7));
    assert_eq!(eq.len(), 2);
    assert!(all_close(&eq), "{eq:?}");
    let first = display(R5_7.lines().next().unwrap());
    assert!(eq[0] > 0.0 && eq[0] < first.width, "{eq:?} {}", first.width);
}

#[test]
fn second_left_side() {
    let rows = row_offsets(R5_113);
    assert!(close(rows[0].0, 0.0) && close(rows[2].0, 0.0), "{rows:?}");
    let eq = equals(&display(R5_113));
    assert_eq!(eq.len(), 2);
    assert!(all_close(&eq) && eq[0] > 0.0, "{eq:?}");
}

#[test]
fn two_left_sides_one_column() {
    let eq = equals(&display(R5_173));
    assert_eq!(eq.len(), 4);
    assert!(all_close(&eq), "{eq:?}");
    let widest = display("(x, y)").width.max(display("[p_r, p_theta]").width);
    let thick = 5.0 / 18.0 * SIZE;
    assert!(close(eq[0], widest + thick), "{} {}", eq[0], widest + thick);
}

#[test]
fn continuation_starts_rhs() {
    let f = display(R5_8);
    let t = texts(&f);
    let eq = t.iter().position(|g| g.text == "=").unwrap();
    let rhs = &t[eq + 1];
    assert_eq!(rhs.text, "H");
    let rows = row_offsets(R5_8);
    let minus = t.iter().find(|g| g.text == "−" && g.y > t[0].y).unwrap();
    assert!(
        close(minus.ink().0, rhs.ink().0),
        "{} {}",
        minus.ink().0,
        rhs.ink().0
    );
    assert!(close(rows[1].0, rhs.ink().0));
    // A continuation with nothing to continue has a fixed indent of 2 em.
    let rows = row_offsets("a\n+ b");
    assert!(
        close(rows[0].0, 0.0) && close(rows[1].0, 2.0 * SIZE),
        "{rows:?}"
    );
}

#[test]
fn fragment_first_row() {
    let f = display("= a\n+ b");
    let t = texts(&f);
    assert!(close(text(&t, "=").ink().0, 0.0));
    // Its continuation sits just past the relation, where `a` begins.
    assert!(close(text(&t, "+").ink().0, text(&t, "a").ink().0));
    // (5.237): a first row opened by `lineup +` aligns at its start, and a row after
    // it continues at that point.
    let src = "lineup + xi_0 col(1, -2 A t)\n+ x";
    assert_eq!(display(src).mark_x, Some(0.0));
    let rows = row_offsets(src);
    assert!(close(rows[0].0, 0.0) && close(rows[1].0, 0.0), "{rows:?}");
}

#[test]
fn mark_x_follows_has_mark() {
    let f = display(MARKED);
    let eq = equals(&f);
    assert_eq!(eq.len(), 2);
    assert!(all_close(&eq), "{eq:?}");
    assert!(close(f.mark_x.unwrap(), eq[0]));
    assert_eq!(display("(a)/(b) = c").mark_x, None);
    assert_eq!(display(R5_3).mark_x, None);
    // Inline, the marked point is exactly the x of the marked `=`.
    let f = inline("a mark = b");
    assert_eq!(f.mark_x, Some(equals(&f)[0]));
}

/// Rule 3 over rule 6 (design §8): a first row that begins at `=` sits in the column
/// when a later row has a left side, not at the margin.
#[test]
fn rule_3_wins_over_rule_6() {
    let f = display("= a\nbb = c");
    let eq = equals(&f);
    assert_eq!(eq.len(), 2);
    assert!(all_close(&eq), "{eq:?}");
    assert!(eq[0] > 0.0, "{eq:?}");
}

/// Rule 7: a mark replaces the first relation as the row's point.
#[test]
fn a_mark_overrides_the_first_relation() {
    let f = display("a = b mark = c\nlineup = d");
    let eq = equals(&f);
    assert_eq!(eq.len(), 3);
    assert!(close(eq[1], eq[2]), "{eq:?}");
    assert!(!close(eq[0], eq[1]), "{eq:?}");
    assert!(close(f.mark_x.unwrap(), eq[1]), "{eq:?}");
}

#[test]
fn rows_do_not_overlap() {
    for src in DISPLAYS {
        let rows = row_offsets(src);
        let inks: Vec<(f64, f64)> = src.lines().map(|r| ink_of(&display(r))).collect();
        for i in 1..rows.len() {
            let (above, below) = (rows[i - 1].1, rows[i].1);
            let gap = (below - inks[i].0) - (above + inks[i - 1].1);
            assert!(
                gap >= C.row_gap_min * SIZE - EPS,
                "{src}: row {i}, gap {gap}"
            );
            assert!(
                below - above >= C.row_baseline_min * SIZE - EPS,
                "{src}: row {i}"
            );
        }
    }
}

#[test]
fn display_baseline_is_the_first_rows() {
    let f = display(R5_3);
    let first = display(R5_3.lines().next().unwrap());
    let (t, t1) = (texts(&f), texts(&first));
    assert!(close(
        t[0].y - f.scene.baseline,
        t1[0].y - first.scene.baseline
    ));
    assert!(close(f.ascent, first.ascent));
    assert!(f.descent >= 2.0 * C.row_baseline_min * SIZE);
}

#[test]
fn every_corpus_case_lays_out() {
    let Some((cases, defs_text)) = common::corpus() else {
        return;
    };
    let limits = Limits::default();
    let defs = Defs::compile(&[], &[(Origin(1), defs_text.as_str())], &limits)
        .unwrap()
        .value;
    let mut failed = Vec::new();
    for case in &cases {
        let style = case.style;
        let laid = parse(&defs, &case.source, style, &limits)
            .map_err(|d| d[0].code.0)
            .and_then(|e| {
                e.value
                    .layout(&opts(style, limits.clone()))
                    .map_err(|d| d[0].code.0)
            });
        if let Err(code) = laid {
            failed.push(format!("{}: {code}", case.id));
        }
    }
    assert_eq!(cases.len(), 1088);
    assert!(failed.is_empty(), "{} failed: {failed:?}", failed.len());
}

#[test]
fn cases_columns_align_left_a_quad_apart() {
    let f = display("cases((a, bb), (ccc, d))");
    let t = texts(&f);
    let (a, bb, ccc, d) = (
        text(&t, "a"),
        text(&t, "bb"),
        text(&t, "ccc"),
        text(&t, "d"),
    );
    // Left edges, not centres.
    assert!(close(a.x, ccc.x) && close(bb.x, d.x));
    assert!(close(a.y, bb.y) && close(ccc.y, d.y) && ccc.y > a.y);
    // The second column starts one quad past the first column's widest cell.
    let ccc_box = BuiltinMetrics.advance(FontRole::MathItalic, "ccc") * SIZE;
    assert!(close(bb.x - ccc.x, ccc_box + SIZE), "{}", bb.x - ccc.x);
    assert!(paths(&f).is_empty(), "cases draws no brackets");
}

#[test]
fn cases_text_cells_line_up() {
    let f = display("left { cases((x, \"if\" x >= 0), (-x, \"if\" x < 0))");
    let t = texts(&f);
    let ifs: Vec<_> = t.iter().filter(|g| g.text == "if").collect();
    assert_eq!(ifs.len(), 2);
    assert!(close(ifs[0].x, ifs[1].x), "{} {}", ifs[0].x, ifs[1].x);
}

#[test]
fn a_one_row_cases_keeps_the_baseline() {
    assert!(close(inline("cases((a, b))").ascent, inline("a").ascent));
}

#[test]
fn a_one_sided_bracket_draws_one_side() {
    // Tall: the drawn template, left of every glyph.
    let f = display("left { cases((a, b), (c, d), (e, f))");
    let p = paths(&f);
    assert_eq!(p.len(), 1);
    let right_of_brace = extent(&p[0]).2;
    assert!(texts(&f).iter().all(|g| g.x > right_of_brace));
    // A lone right: one template, right of every glyph.
    let f = display("cases((a, b), (c, d), (e, f)) right }");
    let p = paths(&f);
    assert_eq!(p.len(), 1);
    let left_of_brace = extent(&p[0]).0;
    assert!(texts(&f).iter().all(|g| g.ink().1 < left_of_brace));
    // Both sides, unmatched.
    assert_eq!(
        paths(&display("left [ cases((a, b), (c, d), (e, f)) right )")).len(),
        2
    );
}

#[test]
fn a_short_one_sided_bracket_is_a_glyph() {
    let f = inline("left { a");
    assert!(paths(&f).is_empty());
    let t = texts(&f);
    assert_eq!(t.iter().filter(|g| g.text == "{").count(), 1);
    assert!(!t.iter().any(|g| g.text == "}"));
    // No width for the missing side.
    assert!(f.width < inline("{a}").width);
}

#[test]
fn angle_brackets_are_drawn() {
    // P6: the built-in metrics do not measure `⟨ ⟩`, so both are always the drawn
    // template, and a small one is as tall as the font's `(`.
    for style in [Style::Inline, Style::Display] {
        let small = lay("langle a rangle", style);
        let paren = lay("(a)", style);
        assert!(close(small.scene.height, paren.scene.height), "{style:?}");
        assert!(close(small.ascent, paren.ascent) && close(small.descent, paren.descent));
        let t = texts(&small);
        assert!(!t.iter().any(|g| g.text.contains(['⟨', '⟩'])), "{t:?}");
        let p = paths(&small);
        assert_eq!(p.len(), 2, "two drawn delimiters");
        for ops in &p {
            let (_, top, _, bottom) = extent(ops);
            assert!(close(bottom - top, SIZE * glyph_bound()));
            assert!(
                close((top + bottom) / 2.0, axis_y(&small)),
                "centred on the axis"
            );
        }
        let tall = lay("langle pile(a, b, c) rangle", style);
        let p = paths(&tall);
        assert_eq!(p.len(), 2, "two drawn delimiters");
        let (open, close_) = (extent(&p[0]), extent(&p[1]));
        assert!(open.3 - open.1 > SIZE * 1.5 - EPS);
        assert!(close(open.3 - open.1, close_.3 - close_.1));
        let a = text(&texts(&tall), "a").ink();
        assert!(open.2 <= a.0 + EPS && close_.0 >= a.1 - EPS);
    }
}

#[test]
fn faces_on_quoted_text() {
    for (src, role) in [
        (r#"mono "ab""#, FontRole::Mono),
        (r#"italic "ab""#, FontRole::MathItalic),
        (r#"bold "ab""#, FontRole::MathBold),
    ] {
        let t = texts(&inline(src));
        assert_eq!(t.len(), 1, "{src}");
        assert_eq!(t[0].text, "ab");
        assert_eq!(t[0].role, role, "{src}");
    }
    // `mono` text takes no word space; plain quoted text keeps its two.
    let word = SIZE * BuiltinMetrics.advance(FontRole::MathUpright, " ");
    let plain = gaps(&inline(r#"a "b" c"#));
    assert_eq!(plain.len(), 2);
    assert!(plain.iter().all(|g| close(*g, word)), "{plain:?}");
    let mono = gaps(&inline(r#"a mono "b" c"#));
    assert_eq!(mono.len(), 2);
    assert!(mono.iter().all(|g| *g < word - 1.0), "{mono:?}");
    // `italic` text is spaced as plain text is.
    let italic = gaps(&inline(r#"a italic "b" c"#));
    assert!(italic.iter().all(|g| *g > word - 1.0), "{italic:?}");
}

/// Decision 34 holds for italic and bold text as for plain: text that begins with a
/// hyphen goes on from the term before it.
#[test]
fn faced_text_keeps_the_hyphen_rule() {
    let word = SIZE * BuiltinMetrics.advance(FontRole::MathUpright, " ");
    for src in [
        r#"p "-part""#,
        r#"p italic "-part""#,
        r#"p bold "-part""#,
        r#"italic "a" "-part""#,
        r#"bold "a" "-part""#,
        r#"italic "a" italic "-part""#,
        r#""a" bold "-part""#,
    ] {
        let g = gaps(&inline(src));
        assert_eq!(g.len(), 1, "{src}");
        assert!(g[0] < word - 1.0, "{src}: {g:?}");
    }
    // The space after it stays.
    let g = gaps(&inline(r#"p italic "-part" q"#));
    assert!(g[1] > word - 1.0, "{g:?}");
}

#[test]
fn frac_has_no_parentheses_to_draw() {
    let bare = inline("sin frac(x/3)");
    let fenced = inline("sin(x/3)");
    assert!(
        bare.width < fenced.width,
        "{} !< {}",
        bare.width,
        fenced.width
    );
}
