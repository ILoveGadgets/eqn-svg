//! The rows of an expression, one under another (notation rules §7).
//!
//! Each row is laid out alone and then moved. Every row with an alignment point, its
//! first top-level relation or a written `mark`, puts that point in the one column,
//! which clears the widest left side (rules 3, 7 and 8). A row that continues a
//! right-hand side starts where that right-hand side starts, just past the relation
//! and its space (rule 4), and one with nothing to continue is indented. Any other row
//! stands at the margin (rule 5): so does a first row that begins at its relation,
//! when nothing else stands left of the column (rule 6).
//!
//! Baselines are at least `row_baseline_min` apart, and the ink of one row at least
//! `row_gap_min` clear of the next. The first row's baseline is the box's.

use super::boxes::HBox;
use super::spacing::AtomClass;
use super::{Ctx, MathStyle, row_box};
use crate::ast::{Node, Row};
use crate::rows::anchored;
use crate::symbols::SymClass;
use alloc::vec::Vec;
use figure_base::Diagnostic;

/// The indent, in em, of a continuation with no right-hand side to continue, and the
/// least column after a first row that stands alone, as in (5.7). `to_text` keeps the
/// same floor in characters, text.rs's `INDENT`, so the two writers align alike.
const INDENT: f64 = 2.0;

/// A row laid out alone.
struct Laid {
    hbox: HBox,
    /// The x of its alignment point.
    point: Option<f64>,
    /// The x where the right-hand side after that point begins.
    rhs: Option<f64>,
}

fn laid(ctx: &mut Ctx, row: &Row, style: MathStyle) -> Result<Laid, Diagnostic> {
    let (hbox, starts) = row_box(ctx, &row.node, style)?;
    let at = |i: usize| starts.get(i).copied().unwrap_or(hbox.width);
    let point = row.mark.map(at);
    // Past the relation, or, for a row opened by `lineup +`, at the point itself.
    let rhs = row.mark.map(|i| match is_relation(&row.node, i) {
        true => at(i.saturating_add(1)),
        false => at(i),
    });
    Ok(Laid { hbox, point, rhs })
}

fn is_relation(node: &Node, i: usize) -> bool {
    let Node::Seq(items) = node else {
        return false;
    };
    matches!(items.get(i), Some(Node::Symbol(s)) if s.class() == SymClass::Relation)
}

/// `rows` as one box, with the column's x when any row aligns.
pub(super) fn rows(
    ctx: &mut Ctx,
    rows: &[Row],
    style: MathStyle,
) -> Result<(HBox, Option<f64>), Diagnostic> {
    let mut all = Vec::with_capacity(rows.len());
    for row in rows {
        all.push(laid(ctx, row, style)?);
    }
    let size = ctx.size(style);
    let indent = INDENT * size;
    let mut column = all.iter().filter_map(|l| l.point).reduce(f64::max);
    if rows.first().is_some_and(|r| r.mark.is_none()) {
        column = column.map(|c| c.max(indent));
    }

    let sits = anchored(rows);
    let (gap, least) = (
        ctx.consts.row_gap_min * size,
        ctx.consts.row_baseline_min * size,
    );
    let mut out = HBox::empty(AtomClass::Ord);
    let mut rhs = None;
    let mut y = 0.0;
    let mut above: Option<f64> = None;
    for (i, (row, l)) in rows.iter().zip(all).enumerate() {
        let x = match (l.point, column) {
            (Some(point), Some(column)) => column - point,
            _ if i == 0 => 0.0,
            _ if sits.get(i).copied().unwrap_or(false) => rhs.unwrap_or(indent),
            _ if row.continuation => indent,
            _ => 0.0,
        };
        if let Some(r) = l.rhs {
            rhs = Some(x + r);
        }
        if let Some(descent) = above {
            y += least.max(descent + gap + l.hbox.ink.ascent);
        }
        above = Some(l.hbox.ink.descent);
        out.width = out.width.max(x + l.hbox.width);
        out.place(l.hbox, x, y);
    }
    Ok((out, column))
}
