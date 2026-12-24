//! Brackets: the font's glyphs while the contents are a line high, and drawn paths,
//! by the size classes of the layout parameters, when the contents outgrow them.
//!
//! Every bracket in the notation stretches, so each stands for the book's text
//! parenthesis, which TeX never enlarges for a script. A bracket covers its contents'
//! body: their ink, less any script's or accent's overshoot beyond its base. It is
//! the glyph if the glyph covers what TeX's rule 19 asks of a delimiter, and drawn
//! otherwise. A glyph shorter than the font's `(` counts as tall as the `(`, so a
//! bar round a line of letters stays a glyph wherever a paren would. A drawn one
//! covers the whole body, and a pad more above and below: at TeX's 90.1% the ends of
//! a drawn bracket fall short of a column's outer rows (Task 11, 5.238).
//!
//! Either way the fence is set in the parent row as an Open atom, the items' atoms
//! with each separator a Punct between them, and a Close atom. A drawn delimiter is
//! as tall as its own contents need, centred on the axis, and never matched to its
//! neighbours.

use super::atoms;
use super::boxes::{self, HBox};
use super::spacing::{Atom, AtomClass};
use super::templates;
use super::{Ctx, MathStyle, flatten};
use crate::ast::Node;
use alloc::vec::Vec;
use figure_base::{Diagnostic, FontRole, PathOp};

/// TeX's `\delimiterfactor`, 901: a delimiter covers this much of its contents...
const FACTOR: f64 = 0.901;

/// ...or all of them but TeX's `\delimitershortfall`, 5 pt at 10 pt, in em.
const SHORTFALL: f64 = 0.5;

/// The heights of drawn delimiters, in em. Taller contents get their own height.
const CLASSES: [f64; 4] = [1.5, 1.8, 2.4, 3.0];

/// The drawn height, in em, of a delimiter round contents `h` em tall, or `None` for
/// the glyph, which covers `glyph` em: the glyph if it covers what TeX's rule 19
/// asks, `tolerated(h)`. A drawn one covers all of `h` and has `pad` em more above
/// and below. The choice is an exact comparison against the table. A height that is
/// not finite is set as the glyph: an empty fence's, whose body folds from −∞, and
/// any the limits did not keep finite.
pub(crate) fn size_class(h: f64, glyph: f64, pad: f64) -> Option<f64> {
    if !h.is_finite() || tolerated(h) <= glyph {
        return None;
    }
    let need = h + 2.0 * pad;
    Some(CLASSES.iter().copied().find(|&c| c >= need).unwrap_or(need))
}

/// What TeX's rule 19 asks a delimiter to cover of contents `h` em tall.
fn tolerated(h: f64) -> f64 {
    (FACTOR * h).max(h - SHORTFALL)
}

/// The height in em of contents whose body has this ascent and descent in user
/// units, for a delimiter centred on the axis: twice their larger reach from it.
fn contents(ctx: &Ctx, ascent: f64, descent: f64, style: MathStyle) -> f64 {
    let axis = ctx.axis(style);
    2.0 * (ascent - axis).max(descent + axis) / ctx.size(style)
}

/// The height in em that the font's own `open` and `close` cover, as `mark` sets
/// them: the shorter of the two glyphs' ink. A bracket that is never a glyph is
/// measured as the `(`, whose size it is drawn at.
fn glyph_height(ctx: &Ctx, open: char, close: char) -> f64 {
    let height = |c| {
        let c = if never_glyph(c) { '(' } else { c };
        let ink = ctx.ink(FontRole::MathUpright, c);
        ink.ascent + ink.descent
    };
    height(open).min(height(close))
}

/// The height in em up to which `open` and `close` stay glyphs: their own ink, or
/// the font's `(` where that is taller. The font's `(` is the measure of a line of
/// text, and a shorter bar or bracket of the same font is still its text delimiter:
/// DejaVu's `|` is 0.844 em against its `(`'s 0.902, and its own ink would draw the
/// bars of `|d|` and the norm of `‖y‖`. A taller delimiter keeps its own bound.
fn glyph_bound(ctx: &Ctx, open: char, close: char) -> f64 {
    glyph_height(ctx, open, close).max(glyph_height(ctx, '(', ')'))
}

/// Append a delimiter or a separator as a glyph. Out of line, so that `atoms`, which
/// recurses, keeps a small frame.
fn mark(
    ctx: &mut Ctx,
    c: char,
    style: MathStyle,
    class: AtomClass,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    let mut buf = [0; 4];
    let b = atoms::glyphs(
        ctx,
        c.encode_utf8(&mut buf),
        FontRole::MathUpright,
        style,
        class,
    )?;
    out.push(Atom::plain(b));
    Ok(())
}

/// Append a fence to a row: its items, with each separator a Punct between them,
/// inside `open` and `close`.
pub(crate) fn atoms(
    ctx: &mut Ctx,
    open: char,
    close: char,
    items: &[Node],
    seps: &[char],
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    let mut inner = Vec::new();
    for (i, item) in items.iter().enumerate() {
        ctx.descend(|ctx| flatten(ctx, item, style, &mut inner))?;
        if let Some(&sep) = seps.get(i) {
            mark(ctx, sep, style, AtomClass::Punct, &mut inner)?;
        }
    }
    delimit(ctx, Some(open), Some(close), inner, style, out)
}

/// Append `inner` to a row inside `open` and `close`, as glyphs if they cover it, and
/// otherwise as drawn delimiters. A side that is `None` is neither drawn nor given
/// width. A lone side is sized against its own glyph, mirrored as `(c, c)`, since it
/// has no partner to bound it.
pub(crate) fn delimit(
    ctx: &mut Ctx,
    open: Option<char>,
    close: Option<char>,
    inner: Vec<Atom>,
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    // The pair that bounds the glyph size: a lone side stands for both.
    let Some((bound_open, bound_close)) = open
        .or(close)
        .map(|c| (open.unwrap_or(c), close.unwrap_or(c)))
    else {
        out.extend(inner);
        return Ok(());
    };
    let ascent = inner
        .iter()
        .map(|a| a.hbox.body.ascent)
        .fold(f64::NEG_INFINITY, f64::max);
    let descent = inner
        .iter()
        .map(|a| a.hbox.body.descent)
        .fold(f64::NEG_INFINITY, f64::max);
    let h = contents(ctx, ascent, descent, style);
    let drawn = size_class(
        h,
        glyph_bound(ctx, bound_open, bound_close),
        ctx.consts.delimiter_pad,
    );
    // A side with no glyph is drawn at the glyph's size while a glyph would do.
    let small = glyph_bound(ctx, '(', ')');
    match (drawn, open) {
        (None, Some(c)) if never_glyph(c) => {
            out.push(Atom::plain(delimiter(ctx, c, true, small, style)?));
        }
        (None, Some(c)) => mark(ctx, c, style, AtomClass::Open, out)?,
        (Some(h), Some(c)) => out.push(Atom::plain(delimiter(ctx, c, true, h, style)?)),
        (_, None) => {}
    }
    out.extend(inner);
    match (drawn, close) {
        (None, Some(c)) if never_glyph(c) => {
            out.push(Atom::plain(delimiter(ctx, c, false, small, style)?));
        }
        (None, Some(c)) => mark(ctx, c, style, AtomClass::Close, out)?,
        (Some(h), Some(c)) => out.push(Atom::plain(delimiter(ctx, c, false, h, style)?)),
        (_, None) => {}
    }
    Ok(())
}

/// Whether `c` is always drawn, never set as a glyph: the angle brackets, which the
/// built-in metrics do not measure (plan ruling P6), so a glyph's width and ink would
/// be guesses.
fn never_glyph(c: char) -> bool {
    matches!(c, '⟨' | '⟩')
}

/// Delimiter `c` drawn `h` em tall and centred on the axis, as an Open atom on the
/// left or a Close one on the right.
fn delimiter(
    ctx: &mut Ctx,
    c: char,
    left: bool,
    h: f64,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let class = if left {
        AtomClass::Open
    } else {
        AtomClass::Close
    };
    boxes::centred_on_axis(ctx, template(c, left, h), h, class, style)
}

/// The template that draws `c`. The parser opens a fence with one of `( [ { ⟨ | ‖`
/// and closes it with its partner, and each has its arm. A delimiter is a `char`,
/// so the match cannot be closed by the type: anything else, which the parser does
/// not make, is drawn as a bar rather than panic.
fn template(c: char, left: bool, h: f64) -> (Vec<PathOp>, f64) {
    match c {
        '(' | ')' => templates::paren(h, left),
        '[' | ']' => templates::bracket(h, left),
        '{' | '}' => templates::brace(h, left),
        '⟨' | '⟩' => templates::angle(h, left),
        '‖' => templates::double_bar(h),
        '|' => templates::bar(h),
        _ => templates::bar(h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_classes_are_exact() {
        // The glyph while TeX's 90.1% of the contents is within its height...
        let (glyph, pad) = (0.9, 0.08);
        // The largest height whose tolerance is within the glyph, found by stepping
        // from glyph / FACTOR, so the bound holds however that quotient rounds.
        let mut bound = glyph / FACTOR;
        while tolerated(bound) > glyph {
            bound = bound.next_down();
        }
        while tolerated(bound.next_up()) <= glyph {
            bound = bound.next_up();
        }
        assert_eq!(size_class(0.5, glyph, pad), None);
        assert_eq!(size_class(bound, glyph, pad), None);
        assert_eq!(size_class(bound.next_up(), glyph, pad), Some(1.5));
        // ...and drawn over all of them, and a pad each side, once it is not.
        for (i, &c) in CLASSES.iter().enumerate() {
            let at = c - 2.0 * pad;
            assert_eq!(size_class(at, glyph, pad), Some(c));
            let next = CLASSES
                .get(i + 1)
                .copied()
                .unwrap_or(at.next_up() + 2.0 * pad);
            assert_eq!(size_class(at.next_up(), glyph, pad), Some(next));
        }
        assert_eq!(size_class(4.25, glyph, pad), Some(4.25 + 2.0 * pad));
        assert_eq!(size_class(f64::NAN, glyph, pad), None);
        assert_eq!(size_class(f64::INFINITY, glyph, pad), None);
    }

    #[test]
    fn tex_tolerance() {
        // 90.1% of the contents, or all but half an em once that is more.
        assert!((tolerated(1.0) - 0.901).abs() < 1e-12);
        assert!((tolerated(10.0) - 9.5).abs() < 1e-12);
        // Contents are measured from the axis, the larger reach doubled.
        let metrics = figure_base::BuiltinMetrics;
        let limits = figure_base::Limits::default();
        let consts = figure_base::MathConstants::BUILTIN;
        let ctx = Ctx::new(&metrics, &consts, 1.0, &limits);
        let axis = ctx.axis(MathStyle::TEXT);
        assert!((contents(&ctx, axis + 0.5, 0.0, MathStyle::TEXT) - 1.0).abs() < 1e-12);
        assert!((contents(&ctx, 0.0, 0.7 - axis, MathStyle::TEXT) - 1.4).abs() < 1e-12);
    }

    #[test]
    fn each_delimiter_covers_its_own_ink() {
        // DejaVu: `(` 0.902, `[` and `{` 0.896, `|` and `‖` 0.844.
        let metrics = figure_base::BuiltinMetrics;
        let limits = figure_base::Limits::default();
        let consts = figure_base::MathConstants::BUILTIN;
        let ctx = Ctx::new(&metrics, &consts, 1.0, &limits);
        for (open, close, h) in [
            ('(', ')', 0.902),
            ('[', ']', 0.896),
            ('{', '}', 0.896),
            ('|', '|', 0.844),
            ('‖', '‖', 0.844),
        ] {
            assert!(
                (glyph_height(&ctx, open, close) - h).abs() < 1e-12,
                "{open}"
            );
        }
        // Mismatched, the shorter one bounds the pair.
        assert!((glyph_height(&ctx, '{', '|') - 0.844).abs() < 1e-12);
    }

    /// The built-in metrics, with a `{` and `}` 1.2 em tall.
    struct TallBrace;

    impl figure_base::Metrics for TallBrace {
        fn advance(&self, role: FontRole, text: &str) -> f64 {
            figure_base::BuiltinMetrics.advance(role, text)
        }
        fn font(&self, role: FontRole) -> figure_base::FontMetrics {
            figure_base::BuiltinMetrics.font(role)
        }
        fn ink(&self, role: FontRole, c: char) -> figure_base::Ink {
            match c {
                '{' | '}' => figure_base::Ink {
                    ascent: 0.9,
                    descent: 0.3,
                },
                _ => figure_base::BuiltinMetrics.ink(role, c),
            }
        }
    }

    #[test]
    fn a_shorter_delimiter_is_bounded_by_the_paren() {
        let limits = figure_base::Limits::default();
        let consts = figure_base::MathConstants::BUILTIN;
        let ctx = Ctx::new(&figure_base::BuiltinMetrics, &consts, 1.0, &limits);
        let paren = glyph_height(&ctx, '(', ')');
        for (open, close) in [('(', ')'), ('[', ']'), ('{', '}'), ('|', '|'), ('‖', '‖')] {
            assert_eq!(glyph_bound(&ctx, open, close), paren, "{open}");
        }
        // A delimiter taller than the `(` keeps its own ink as its bound.
        let ctx = Ctx::new(&TallBrace, &consts, 1.0, &limits);
        assert!((glyph_bound(&ctx, '{', '}') - 1.2).abs() < 1e-12);
        assert_eq!(glyph_bound(&ctx, '|', '|'), paren);
    }
}
