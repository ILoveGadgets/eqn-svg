//! What attaches to a base: scripts, primes and accents.
//!
//! Scripts follow TeX's rules 18a to 18f (The TeXbook, appendix G) with the OpenType
//! names of its parameters, on ink: the base's ink height and depth, and the
//! scripts', as TeX uses glyph heights. A script box keeps its face extents for
//! everything else, and its body, what a bracket round it covers, is its base's: a
//! script or an accent reaching past its base is overshoot.

use super::atoms;
use super::boxes::{self, HBox};
use super::spacing::AtomClass;
use super::templates;
use super::{Ctx, MathStyle, node};
use crate::ast::Node;
use crate::font::{ident_role, symbol_role};
use crate::symbols::Sym;
use alloc::string::String;
use figure_base::{Diagnostic, FontRole};

/// Whether `n` is one character box to TeX, whose scripts are placed from the
/// baseline (rule 18a), not dropped from its ink. A name or number is one atom, and a
/// primed one keeps its base's kind.
fn is_char(n: &Node) -> bool {
    match n {
        Node::Ident(_) | Node::Number(_) | Node::Symbol(_) | Node::Punct(_) | Node::Text(_) => true,
        Node::StyledText { .. } => true,
        Node::Prime { base, .. } => is_char(base),
        _ => false,
    }
}

/// Whether `n` is drawn italic, so that a prime after it needs a gap.
fn is_italic(n: &Node) -> bool {
    match n {
        Node::Ident(name) => ident_role(name) == FontRole::MathItalic,
        Node::Symbol(s) => symbol_role(*s) == FontRole::MathItalic,
        Node::Accent { base, .. } => is_italic(base),
        _ => false,
    }
}

/// `count` primes at `prime_scale`, raised by `prime_shift_up`, as a box at the origin.
fn primes(ctx: &mut Ctx, count: u8, style: MathStyle) -> Result<HBox, Diagnostic> {
    let text: String = core::iter::repeat_n('\u{2032}', usize::from(count)).collect();
    let size = ctx.size(style);
    let mut b = atoms::glyphs_at(
        ctx,
        &text,
        FontRole::MathSymbol,
        size * ctx.consts.prime_scale,
        AtomClass::Ord,
    )?;
    b.raise(ctx.consts.prime_shift_up * size);
    Ok(b)
}

/// `base′`, and the x of its primes: they follow the base, after a gap on an italic
/// one.
fn primed(
    ctx: &mut Ctx,
    base: &Node,
    count: u8,
    style: MathStyle,
) -> Result<(HBox, f64), Diagnostic> {
    let core = ctx.descend(|ctx| node(ctx, base, style))?;
    let gap = if is_italic(base) {
        ctx.consts.prime_italic_gap * ctx.size(style)
    } else {
        0.0
    };
    let x = core.width + gap;
    let p = primes(ctx, count, style)?;
    let mut out = HBox::empty(core.class);
    out.width = x + p.width;
    out.place(core, 0.0, 0.0);
    out.place(p, x, 0.0);
    Ok((out, x))
}

pub(crate) fn prime(
    ctx: &mut Ctx,
    base: &Node,
    count: u8,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    Ok(primed(ctx, base, count, style)?.0)
}

/// `base_sub^sup`. A subscript on a primed base sits under the primes, at their x, as
/// `p′ᵢ` in the book. The box keeps its base's class.
pub(crate) fn script(
    ctx: &mut Ctx,
    base: &Node,
    sub: Option<&Node>,
    sup: Option<&Node>,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let (out, sub_x, sup_x) = match (base, sub) {
        // The primes are the base's own, one level down, as `prime` would set them.
        (Node::Prime { base: inner, count }, Some(_)) => {
            let (out, x) = ctx.descend(|ctx| primed(ctx, inner, *count, style))?;
            let width = out.width;
            (out, x, width)
        }
        _ => {
            let b = ctx.descend(|ctx| node(ctx, base, style))?;
            let (sub_x, sup_x) = (b.width - b.italic, b.width);
            let mut out = HBox::empty(b.class);
            out.width = b.width;
            out.place(b, 0.0, 0.0);
            (out, sub_x, sup_x)
        }
    };
    attach(ctx, out, is_char(base), (sub_x, sup_x), sub, sup, style)
}

/// Set `sub` and `sup` on `out`, the laid-out base, with the TeX rules on ink. They
/// start at the x of `at`, `(sub_x, sup_x)`. `char_base` says whether the base is one
/// character to TeX (rule 18a). Large operators set their limits beside through this.
pub(crate) fn attach(
    ctx: &mut Ctx,
    mut out: HBox,
    char_base: bool,
    at: (f64, f64),
    sub: Option<&Node>,
    sup: Option<&Node>,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let (sub_x, sup_x) = at;
    let sup = match sup {
        Some(n) => Some(ctx.descend(|ctx| node(ctx, n, style.sup()))?),
        None => None,
    };
    let sub = match sub {
        Some(n) => Some(ctx.descend(|ctx| node(ctx, n, style.sub()))?),
        None => None,
    };
    let (up, down) = shifts(ctx, &out, char_base, sup.as_ref(), sub.as_ref(), style);
    let body = out.body;
    let mut right = out.width;
    if let Some(b) = sup {
        right = right.max(sup_x + b.width);
        out.place(b, sup_x, -up);
    }
    if let Some(b) = sub {
        right = right.max(sub_x + b.width);
        out.place(b, sub_x, down);
    }
    out.width = right + ctx.consts.space_after_script * ctx.size(style);
    out.italic = 0.0;
    out.body = body;
    Ok(out)
}

/// How far the superscript's baseline rises and the subscript's falls, in user units,
/// all from ink.
fn shifts(
    ctx: &Ctx,
    base: &HBox,
    char_base: bool,
    sup: Option<&HBox>,
    sub: Option<&HBox>,
    style: MathStyle,
) -> (f64, f64) {
    let c = ctx.consts;
    let size = ctx.size(style);
    // Rule 18a: from a character's baseline, and otherwise from just below the
    // base's ink top and just below its ink bottom.
    let (from_up, from_down) = match char_base {
        true => (0.0, 0.0),
        false => (
            base.ink.ascent - c.sup_baseline_drop_max * size,
            base.ink.descent + c.sub_baseline_drop_min * size,
        ),
    };
    // Rule 18c: a superscript rises at least by the shift, and its ink bottom clears
    // the baseline by `sup_bottom_min`.
    let shift_up = if style.cramped {
        c.sup_shift_up_cramped
    } else {
        c.sup_shift_up
    };
    let mut up = match sup {
        Some(b) => from_up
            .max(shift_up * size)
            .max(b.ink.descent + c.sup_bottom_min * size),
        None => 0.0,
    };
    // Rule 18b: a subscript falls by the shift, and its ink top is no higher than
    // `sub_top_max`.
    let mut down = match sub {
        Some(b) => from_down
            .max(c.sub_shift_down * size)
            .max(b.ink.ascent - c.sub_top_max * size),
        None => 0.0,
    };
    // Rules 18e and 18f: with both, keep `sub_sup_gap_min` between their ink, first
    // by lowering the subscript, then by raising the superscript until its bottom is
    // at `sup_bottom_max_with_sub`, and lowering the subscript by as much less.
    if let (Some(p), Some(b)) = (sup, sub) {
        let gap = (up - p.ink.descent) - (b.ink.ascent - down);
        let min = c.sub_sup_gap_min * size;
        if gap < min {
            down += min - gap;
            let room = c.sup_bottom_max_with_sub * size - (up - p.ink.descent);
            if room > 0.0 {
                up += room;
                down -= room;
            }
        }
    }
    (up, down)
}

/// `accent base`. `tilde`, `hat` and `dot` are the font's spacing accents, which sit
/// over a base as tall as `accent_base_height`, so they are lifted by however much the
/// base's ink is taller. `bar` and `vec` are drawn, as far above the base's ink as
/// `radical_gap`.
/// Each is centred over the base's ink, and over an italic base moved right by
/// `italic_slant` to the middle of its top. A spacing accent keeps `accent_headroom`
/// above its face's ascent. A script after the accent goes outside it. The body is
/// the base's: a bracket does not grow for the accent.
pub(crate) fn accent(
    ctx: &mut Ctx,
    accent: Sym,
    base: &Node,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let b = ctx.descend(|ctx| node(ctx, base, style))?;
    let size = ctx.size(style);
    let c = ctx.consts;
    let top = b.ink.ascent;
    let clear = c.accent_base_height * size;
    let skew = if is_italic(base) {
        c.italic_slant * top / 2.0
    } else {
        0.0
    };
    let centre = b.width / 2.0 + skew;
    // What is drawn, and its left and right edges, before any shift.
    let (mark, left, right) = match accent.name() {
        "bar" | "vec" => {
            let bottom = top.max(clear) + c.radical_gap * size;
            let rule = c.radical_rule * size;
            let (ops, left, right, height) = if accent.name() == "bar" {
                let ops = templates::rule(skew, -(bottom + rule), skew + b.width, -bottom);
                (ops, skew, skew + b.width, rule)
            } else {
                arrow(b.width.max(0.4 * size), centre, bottom, rule, size)
            };
            let mut mark = HBox::empty(AtomClass::Ord);
            mark.items.push(ctx.item(boxes::filled(ops))?);
            mark.cover(bottom + height, -bottom);
            (mark, left, right)
        }
        _ => {
            let mut buf = [0; 4];
            let glyph = accent.glyph().encode_utf8(&mut buf);
            let mut g = atoms::glyphs(ctx, glyph, FontRole::MathSymbol, style, AtomClass::Ord)?;
            let lift = (top - clear).max(0.0);
            let dx = centre - g.width / 2.0;
            let (left, right) = (dx, dx + g.width);
            boxes::shift(&mut g.items, dx, 0.0);
            g.raise(lift);
            g.ascent += c.accent_headroom * size;
            g.descent = g.descent.max(0.0);
            (g, left, right)
        }
    };
    // Keep every mark at x >= 0: a base narrower than its accent moves right.
    let dx = (-left).max(0.0);
    let width = b.width.max(right) + dx;
    let italic = if right > b.width { 0.0 } else { b.italic };
    // The accent is overshoot, as a script is: a bracket covers the base's body and
    // the mark may stand above it, as over the book's plain parentheses (5.53).
    let body = b.body;
    let mut out = HBox::empty(b.class);
    out.place(b, dx, 0.0);
    out.place(mark, dx, 0.0);
    out.width = width;
    out.italic = italic;
    out.body = body;
    Ok(out)
}

/// An arrow `length` long centred at `centre`, its bottom at height `bottom`: a rule
/// `rule` thick and a filled head. Gives its ops, left and right edges and height.
fn arrow(
    length: f64,
    centre: f64,
    bottom: f64,
    rule: f64,
    size: f64,
) -> (alloc::vec::Vec<figure_base::PathOp>, f64, f64, f64) {
    use figure_base::{PathOp, Point};
    let half = 0.08 * size;
    let head = 0.18 * size;
    let (x0, x1) = (centre - length / 2.0, centre + length / 2.0);
    let mid = bottom + half;
    let mut ops = templates::rule(
        x0,
        -(mid + rule / 2.0),
        x1 - 0.5 * head,
        -(mid - rule / 2.0),
    );
    let p = |x: f64, v: f64| Point { x, y: -v };
    ops.extend([
        PathOp::Move(p(x1 - head, mid + half)),
        PathOp::Line(p(x1 - head, mid - half)),
        PathOp::Line(p(x1, mid)),
        PathOp::Close,
    ]);
    (ops, x0, x1, 2.0 * half)
}
