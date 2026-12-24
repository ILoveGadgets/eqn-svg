//! Stacks: `col`, `row`, `pile`, `matrix` and `cases`.
//!
//! Every kind is a grid of cells, each in the stack's own style and centred in its
//! column, except `cases`, whose cells sit at their column's left edge, a quad
//! apart. Rows are `stack_baseline_min` apart at least, baseline to baseline, and
//! their ink `stack_gap_min` apart, and the grid's face box is centred on the axis,
//! unless it has one row, which keeps the baseline.
//! A bracket round a grid covers its cells' bodies. `col` and
//! `matrix` sit inside parentheses, as a fence's contents do, and `row`, `pile` and
//! `cases` have no delimiters (a `cases` takes its brace from `left {`).

use super::boxes::HBox;
use super::fence;
use super::spacing::{Atom, AtomClass};
use super::{Ctx, MathStyle, node};
use crate::ast::{Node, StackKind};
use alloc::vec::Vec;
use figure_base::Diagnostic;

/// Append a stack to a row.
pub(crate) fn atoms(
    ctx: &mut Ctx,
    kind: StackKind,
    rows: &[Vec<Node>],
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    let (align, gap) = match kind {
        StackKind::Cases => (Align::Left, ctx.size(style)),
        _ => (
            Align::Centre,
            ctx.consts.matrix_column_gap * ctx.size(style),
        ),
    };
    let hbox = grid(ctx, rows, style, align, gap)?;
    match kind {
        StackKind::Col | StackKind::Matrix => fence::delimit(
            ctx,
            Some('('),
            Some(')'),
            alloc::vec![Atom::plain(hbox)],
            style,
            out,
        ),
        StackKind::Row | StackKind::Pile | StackKind::Cases => {
            out.push(Atom::plain(hbox));
            Ok(())
        }
    }
}

/// Where a cell sits in its column.
#[derive(Clone, Copy)]
enum Align {
    Centre,
    Left,
}

/// The cells of `rows` as one Ord box, centred on the axis, `column_gap` apart.
fn grid(
    ctx: &mut Ctx,
    rows: &[Vec<Node>],
    style: MathStyle,
    align: Align,
    column_gap: f64,
) -> Result<HBox, Diagnostic> {
    let mut cells: Vec<Vec<HBox>> = Vec::with_capacity(rows.len());
    for row in rows {
        let mut boxes = Vec::with_capacity(row.len());
        for cell in row {
            boxes.push(ctx.descend(|ctx| node(ctx, cell, style))?);
        }
        cells.push(boxes);
    }
    let size = ctx.size(style);
    let c = ctx.consts;
    let (min_baseline, min_gap) = (c.stack_baseline_min * size, c.stack_gap_min * size);

    // Each column is as wide as its widest cell.
    let mut widths: Vec<f64> = Vec::new();
    for row in &cells {
        for (j, cell) in row.iter().enumerate() {
            match widths.get_mut(j) {
                Some(w) => *w = w.max(cell.width),
                None => widths.push(cell.width),
            }
        }
    }
    let mut lefts = Vec::with_capacity(widths.len());
    let mut x = 0.0;
    for (j, w) in widths.iter().enumerate() {
        if j > 0 {
            x += column_gap;
        }
        lefts.push(x);
        x += w;
    }
    let width = x;

    // Each baseline is below the last by the minimum, or more to keep the ink apart.
    // The grid's top and bottom, which centre it, are its face's.
    let extent = |row: &[HBox]| {
        let ascent = row.iter().map(|b| b.ascent).fold(0.0, f64::max);
        let descent = row.iter().map(|b| b.descent).fold(0.0, f64::max);
        let ink_ascent = row.iter().map(|b| b.ink.ascent).fold(0.0, f64::max);
        let ink_descent = row.iter().map(|b| b.ink.descent).fold(0.0, f64::max);
        (ascent, descent, ink_ascent, ink_descent)
    };
    let mut baselines = Vec::with_capacity(cells.len());
    let mut y = 0.0;
    let mut above: Option<f64> = None;
    let (mut top, mut bottom) = (0.0, 0.0);
    for (i, row) in cells.iter().enumerate() {
        let (ascent, descent, ink_ascent, ink_descent) = extent(row);
        if let Some(descent_above) = above {
            y += min_baseline.max(descent_above + min_gap + ink_ascent);
        }
        if i == 0 {
            top = -ascent;
        }
        bottom = y + descent;
        above = Some(ink_descent);
        baselines.push(y);
    }

    // The middle of the grid is on the axis, but one row is a line and keeps the
    // baseline.
    let shift = if baselines.len() > 1 {
        -ctx.axis(style) - (top + bottom) / 2.0
    } else {
        0.0
    };
    let mut out = HBox::empty(AtomClass::Ord);
    for (row, y) in cells.into_iter().zip(baselines) {
        for ((cell, left), w) in row.into_iter().zip(&lefts).zip(&widths) {
            let dx = match align {
                Align::Centre => left + (w - cell.width) / 2.0,
                Align::Left => *left,
            };
            out.place(cell, dx, y + shift);
        }
    }
    out.width = width;
    Ok(out)
}
