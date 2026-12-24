//! Large operators: `∑ ∏ ∫ ∮`, drawn from the path templates (notation rules §6,
//! Decision 31).
//!
//! Every operator is centred on the axis and is Op for spacing. In display style,
//! outside fractions and scripts, `∑` and `∏` are `display_operator_min_height` tall
//! and set their limits beneath and above, each centred on the sign. Anywhere else
//! they are `text_operator_height` tall with limits beside, as scripts. `∫` and `∮`
//! are `display_integral_height` or `text_integral_height` tall and always set their
//! limits beside: the upper one past the top hook, and the lower one `INTEGRAL_SLANT`
//! of the height left of the sign's right edge, past the bottom hook.

use super::boxes::{self, HBox};
use super::scripts;
use super::spacing::AtomClass;
use super::templates;
use super::{Ctx, MathStyle, node};
use crate::ast::Node;
use crate::symbols::LargeOp;
use alloc::vec::Vec;
use figure_base::{Diagnostic, PathOp};

/// How far left of the sign's right edge an integral's lower limit starts, per unit of
/// the sign's height: just clear of the bottom hook, as TeX sets a subscript back by
/// an integral's italic correction. Task 11 set it by eye from 0.3, which left the
/// lower limit a whole slant clear of the hook (5.90, 5.91).
const INTEGRAL_SLANT: f64 = 0.2;

/// The gap in em between an integral's top hook and its upper limit, which would
/// otherwise touch the hook's end.
const INTEGRAL_LIMIT_GAP: f64 = 0.08;

/// A template: its ops and width for a height in em.
type Draw = fn(f64) -> (Vec<PathOp>, f64);

/// The sign for `op`, its height in em of `style`, and whether it is an integral.
fn template(ctx: &Ctx, op: LargeOp, style: MathStyle) -> (Draw, f64, bool) {
    let c = ctx.consts;
    let display = style.is_display();
    let integral = pick(display, c.display_integral_height, c.text_integral_height);
    let summing = pick(
        display,
        c.display_operator_min_height,
        c.text_operator_height,
    );
    match op {
        LargeOp::Int => (templates::integral, integral, true),
        LargeOp::Oint => (templates::contour, integral, true),
        LargeOp::Prod => (templates::prod, summing, false),
        LargeOp::Sum => (templates::sum, summing, false),
    }
}

fn pick(display: bool, display_value: f64, text_value: f64) -> f64 {
    if display { display_value } else { text_value }
}

/// The sign alone, centred on the axis, as an Op box. Its italic correction is the
/// integral's slant: how far left of the sign's right edge the lower limit starts.
fn sign(ctx: &mut Ctx, op: LargeOp, style: MathStyle) -> Result<HBox, Diagnostic> {
    let (draw, h, integral) = template(ctx, op, style);
    let mut out = boxes::centred_on_axis(ctx, draw(h), h, AtomClass::Op, style)?;
    if integral {
        out.italic = INTEGRAL_SLANT * h * ctx.size(style);
    }
    Ok(out)
}

pub(crate) fn bigop(
    ctx: &mut Ctx,
    op: LargeOp,
    lower: Option<&Node>,
    upper: Option<&Node>,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let sign = sign(ctx, op, style)?;
    let stacked = style.is_display() && op.limits_beneath();
    match (stacked, lower.is_some() || upper.is_some()) {
        (_, false) => Ok(sign),
        (true, true) => stacked_limits(ctx, sign, lower, upper, style),
        (false, true) => {
            // As TeX sets scripts on an integral: the upper one beside the top hook,
            // the lower one back by the italic correction, beside the bottom hook.
            let gap = if sign.italic > 0.0 {
                INTEGRAL_LIMIT_GAP * ctx.size(style)
            } else {
                0.0
            };
            let (sub_x, sup_x) = (sign.width - sign.italic, sign.width + gap);
            let mut out = HBox::empty(AtomClass::Op);
            out.width = sign.width;
            out.place(sign, 0.0, 0.0);
            scripts::attach(ctx, out, false, (sub_x, sup_x), lower, upper, style)
        }
    }
}

/// `sign` with `lower` beneath and `upper` above, each centred on it, at least
/// `lower_limit_gap_min` and `upper_limit_gap_min` of ink clear of it, and the limit's
/// baseline no nearer than the baseline rise and drop minima.
fn stacked_limits(
    ctx: &mut Ctx,
    sign: HBox,
    lower: Option<&Node>,
    upper: Option<&Node>,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let c = ctx.consts;
    let size = ctx.size(style);
    let up = match upper {
        Some(n) => Some(ctx.descend(|ctx| node(ctx, n, style.sup()))?),
        None => None,
    };
    let low = match lower {
        Some(n) => Some(ctx.descend(|ctx| node(ctx, n, style.sub()))?),
        None => None,
    };
    let width = [
        Some(sign.width),
        up.as_ref().map(|b| b.width),
        low.as_ref().map(|b| b.width),
    ]
    .into_iter()
    .flatten()
    .fold(0.0, f64::max);
    let (top, bottom) = (sign.ink.ascent, sign.ink.descent);
    let mut out = HBox::empty(AtomClass::Op);
    out.width = width;
    let x = (width - sign.width) / 2.0;
    out.place(sign, x, 0.0);
    if let Some(b) = up {
        let rise = (c.upper_limit_gap_min * size + b.ink.descent)
            .max(c.upper_limit_baseline_rise_min * size);
        let x = (width - b.width) / 2.0;
        out.place(b, x, -(top + rise));
    }
    if let Some(b) = low {
        let drop = (c.lower_limit_gap_min * size + b.ink.ascent)
            .max(c.lower_limit_baseline_drop_min * size);
        let x = (width - b.width) / 2.0;
        out.place(b, x, bottom + drop);
    }
    Ok(out)
}
