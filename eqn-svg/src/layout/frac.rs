//! Fractions and roots: TeX's rules 15 and 11, with the OpenType names of their
//! parameters. They are placed from their parts' face extents; their ink and body
//! are their parts' and their own rule and sign.

use super::boxes::{self, HBox};
use super::spacing::AtomClass;
use super::templates;
use super::{Ctx, MathStyle, node};
use crate::ast::Node;
use figure_base::Diagnostic;

/// Space each side of a fraction's rule, in em.
const FRAC_SIDE: f64 = 0.1;

/// `num/den`, centred on the axis. The parts are in `num()` and `den()` style, each
/// clear of the rule by its gap, and centred on it. The rule is a filled rectangle.
/// A fraction is Inner for spacing.
pub(crate) fn fraction(
    ctx: &mut Ctx,
    num: &Node,
    den: &Node,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let n = ctx.descend(|ctx| node(ctx, num, style.num()))?;
    let d = ctx.descend(|ctx| node(ctx, den, style.den()))?;
    let c = ctx.consts;
    let size = ctx.size(style);
    let axis = ctx.axis(style);
    let half = c.frac_rule * size / 2.0;
    let (shift_up, shift_down, gap_num, gap_den) = if style.is_display() {
        (
            c.frac_num_display_shift_up,
            c.frac_den_display_shift_down,
            c.frac_num_display_gap_min,
            c.frac_den_display_gap_min,
        )
    } else {
        (
            c.frac_num_shift_up,
            c.frac_den_shift_down,
            c.frac_num_gap_min,
            c.frac_den_gap_min,
        )
    };
    let up = (shift_up * size).max(axis + half + gap_num * size + n.descent);
    let down = (shift_down * size).max(gap_den * size + d.ascent - (axis - half));
    let side = FRAC_SIDE * size;
    let inner = n.width.max(d.width);
    let width = inner + 2.0 * side;
    let (nx, dx) = ((width - n.width) / 2.0, (width - d.width) / 2.0);
    let mut out = HBox::empty(AtomClass::Inner);
    out.place(n, nx, -up);
    out.place(d, dx, down);
    let rule = templates::rule(side, -(axis + half), side + inner, -(axis - half));
    out.items.push(ctx.item(boxes::filled(rule))?);
    out.cover(axis + half, half - axis);
    out.width = width;
    Ok(out)
}

/// `sqrt x`: the radical sign covers the content and the gap above it, in cramped
/// style, and the vinculum, `radical_rule` thick, runs from the sign's top over the
/// content. `radical_extra_ascender` is kept clear above.
pub(crate) fn root(ctx: &mut Ctx, inner: &Node, style: MathStyle) -> Result<HBox, Diagnostic> {
    let content = ctx.descend(|ctx| node(ctx, inner, style.cramp()))?;
    let c = ctx.consts;
    let size = ctx.size(style);
    let gap = if style.is_display() {
        c.radical_display_gap
    } else {
        c.radical_gap
    } * size;
    let rule = c.radical_rule * size;
    // The sign's height in em. A sign shorter than an em would have no room for its
    // hook, so it is never drawn shorter.
    let height = ((content.ascent + content.descent + gap + rule) / size).max(1.0);
    let (sign, sign_width) = templates::radical(height);
    let mut sign = boxes::filled(templates::scaled(&sign, size));
    boxes::shift(core::slice::from_mut(&mut sign), 0.0, content.descent);
    let x = sign_width * size;
    let top = height * size - content.descent;
    let vinculum = templates::rule(
        x - templates::RADICAL_STROKE * size,
        -top,
        x + content.width,
        rule - top,
    );
    let mut out = HBox::empty(AtomClass::Ord);
    out.width = x + content.width;
    out.place(content, x, 0.0);
    out.items.push(ctx.item(sign)?);
    out.items.push(ctx.item(boxes::filled(vinculum))?);
    out.cover(top, height * size - top);
    out.ascent = out.ascent.max(top + c.radical_extra_ascender * size);
    Ok(out)
}
