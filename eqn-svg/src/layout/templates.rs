//! Path templates: stretchy delimiters, the radical sign and large operators.
//!
//! Each function draws its shape for a height `h` in em and gives the ops and the
//! width. The origin is the left end of the baseline, and y grows downward, so every
//! point lies in `[0, width] × [−h, 0]`, control points included. Every subpath is
//! closed and filled, not stroked, so a shape scales with the font size.
//!
//! The shapes are drawn by hand to read as a book's: thick-thin strokes for brackets
//! and the integral, serifs on `∑` and `∏`. They are not traced from any font. They
//! are plain arithmetic on constants, so they are the same bytes everywhere.

use alloc::vec;
use alloc::vec::Vec;
use figure_base::{PathOp, Point};

/// Point `(x, −v)`: the shapes are drawn with `v` upward from the baseline.
fn pt(x: f64, v: f64) -> Point {
    Point { x, y: -v }
}

fn mv(x: f64, v: f64) -> PathOp {
    PathOp::Move(pt(x, v))
}

fn ln(x: f64, v: f64) -> PathOp {
    PathOp::Line(pt(x, v))
}

fn cu(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> PathOp {
    PathOp::Cubic(pt(a.0, a.1), pt(b.0, b.1), pt(c.0, c.1))
}

/// Mirror a shape of width `w` left to right.
fn mirrored(ops: Vec<PathOp>, w: f64) -> Vec<PathOp> {
    let f = |p: Point| Point { x: w - p.x, y: p.y };
    ops.into_iter()
        .map(|op| match op {
            PathOp::Move(p) => PathOp::Move(f(p)),
            PathOp::Line(p) => PathOp::Line(f(p)),
            PathOp::Quad(a, b) => PathOp::Quad(f(a), f(b)),
            PathOp::Cubic(a, b, c) => PathOp::Cubic(f(a), f(b), f(c)),
            PathOp::Close => PathOp::Close,
        })
        .collect()
}

/// A rectangle `[x0, x1] × [v0, v1]`, wound as the other shapes are.
fn rect(out: &mut Vec<PathOp>, x0: f64, v0: f64, x1: f64, v1: f64) {
    out.extend([
        mv(x0, v1),
        ln(x0, v0),
        ln(x1, v0),
        ln(x1, v1),
        PathOp::Close,
    ]);
}

/// `ops`, scaled from em to user units at font size `size`.
pub(crate) fn scaled(ops: &[PathOp], size: f64) -> Vec<PathOp> {
    let f = |p: Point| Point {
        x: p.x * size,
        y: p.y * size,
    };
    ops.iter()
        .map(|op| match *op {
            PathOp::Move(p) => PathOp::Move(f(p)),
            PathOp::Line(p) => PathOp::Line(f(p)),
            PathOp::Quad(a, b) => PathOp::Quad(f(a), f(b)),
            PathOp::Cubic(a, b, c) => PathOp::Cubic(f(a), f(b), f(c)),
            PathOp::Close => PathOp::Close,
        })
        .collect()
}

/// A rectangle in user units, for rules: `[x0, x1] × [y0, y1]` with y downward.
pub(crate) fn rule(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<PathOp> {
    let mut out = Vec::with_capacity(5);
    rect(&mut out, x0, -y1, x1, -y0);
    out
}

/// A parenthesis, `(` when `left`: a crescent, thick at the middle and thin at the tips.
pub fn paren(h: f64, left: bool) -> (Vec<PathOp>, f64) {
    let w = 0.26 + 0.07 * h;
    let side = 0.05;
    // The tips are at the right of a left parenthesis, and its belly at the left.
    let (tip, belly) = (w - side, side);
    let thick = 0.07 + 0.012 * h;
    let blunt = 0.025;
    let mid = h / 2.0;
    let reach = tip - belly;
    let ops = vec![
        mv(tip, h),
        cu(
            (tip - 0.55 * reach, h - 0.1 * h),
            (belly, mid + 0.28 * h),
            (belly, mid),
        ),
        cu(
            (belly, mid - 0.28 * h),
            (tip - 0.55 * reach, 0.1 * h),
            (tip, 0.0),
        ),
        ln(tip - blunt, 0.0),
        cu(
            (tip - blunt - 0.5 * (reach - thick), 0.12 * h),
            (belly + thick, mid - 0.26 * h),
            (belly + thick, mid),
        ),
        cu(
            (belly + thick, mid + 0.26 * h),
            (tip - blunt - 0.5 * (reach - thick), h - 0.12 * h),
            (tip - blunt, h),
        ),
        PathOp::Close,
    ];
    if left {
        (ops, w)
    } else {
        (mirrored(ops, w), w)
    }
}

/// A square bracket, `[` when `left`.
pub fn bracket(h: f64, left: bool) -> (Vec<PathOp>, f64) {
    let w = 0.3 + 0.02 * h;
    let side = 0.07;
    let stem = 0.06 + 0.008 * h;
    let arm = 0.04;
    let ops = vec![
        mv(w - side, h),
        ln(side, h),
        ln(side, 0.0),
        ln(w - side, 0.0),
        ln(w - side, arm),
        ln(side + stem, arm),
        ln(side + stem, h - arm),
        ln(w - side, h - arm),
        PathOp::Close,
    ];
    if left {
        (ops, w)
    } else {
        (mirrored(ops, w), w)
    }
}

/// An angle bracket, `⟨` when `left`: two strokes meeting at the middle of the height.
pub fn angle(h: f64, left: bool) -> (Vec<PathOp>, f64) {
    let w = 0.28 + 0.06 * h;
    let side = 0.05;
    let (point, ends) = (side, w - side);
    let mid = h / 2.0;
    // The stroke's breadth, measured across at the middle; each end is cut flat, the
    // outer edge ending that far left of the inner, so the two edges are parallel.
    let inset = (0.08 + 0.01 * h).min((ends - point) / 2.0);
    let ops = vec![
        mv(ends - inset, h),
        ln(point, mid),
        ln(ends - inset, 0.0),
        ln(ends, 0.0),
        ln(point + inset, mid),
        ln(ends, h),
        PathOp::Close,
    ];
    if left {
        (ops, w)
    } else {
        (mirrored(ops, w), w)
    }
}

/// A curly brace, `{` when `left`: thin tips, thick stems and a point at the middle.
pub fn brace(h: f64, left: bool) -> (Vec<PathOp>, f64) {
    let w = 0.36 + 0.06 * h;
    let side = 0.04;
    let (point, tips) = (side, w - side);
    let stem = 0.05 + 0.01 * h;
    let centre = (point + tips) / 2.0;
    let (outer, inner) = (centre - stem / 2.0, centre + stem / 2.0);
    let mid = h / 2.0;
    let hook = 0.18 * h;
    let knee = 0.13 * h;
    let tip = 0.03;
    let reach = tips - centre;
    let ops = vec![
        mv(tips, h),
        cu(
            (outer + 0.4 * reach, h),
            (outer, h - 0.4 * hook),
            (outer, h - hook),
        ),
        ln(outer, mid + knee),
        cu(
            (outer, mid + 0.4 * knee),
            (point + 0.5 * (outer - point), mid),
            (point, mid),
        ),
        cu(
            (point + 0.5 * (outer - point), mid),
            (outer, mid - 0.4 * knee),
            (outer, mid - knee),
        ),
        ln(outer, hook),
        cu((outer, 0.4 * hook), (outer + 0.4 * reach, 0.0), (tips, 0.0)),
        ln(tips, tip),
        cu(
            (inner + 0.3 * reach, tip),
            (inner, 0.4 * hook),
            (inner, hook),
        ),
        ln(inner, mid - knee),
        cu(
            (inner, mid - 0.5 * knee),
            (point + 0.6 * (inner - point), mid),
            (point, mid),
        ),
        cu(
            (point + 0.6 * (inner - point), mid),
            (inner, mid + 0.5 * knee),
            (inner, mid + knee),
        ),
        ln(inner, h - hook),
        cu(
            (inner, h - 0.4 * hook),
            (inner + 0.3 * reach, h - tip),
            (tips, h - tip),
        ),
        PathOp::Close,
    ];
    if left {
        (ops, w)
    } else {
        (mirrored(ops, w), w)
    }
}

const BAR_SIDE: f64 = 0.1;
const BAR_STEM: f64 = 0.06;

/// A vertical bar, as in `|x|`.
pub fn bar(h: f64) -> (Vec<PathOp>, f64) {
    let mut ops = Vec::with_capacity(5);
    rect(&mut ops, BAR_SIDE, 0.0, BAR_SIDE + BAR_STEM, h);
    (ops, 2.0 * BAR_SIDE + BAR_STEM)
}

/// A double bar, as in `‖x‖`.
pub fn double_bar(h: f64) -> (Vec<PathOp>, f64) {
    let gap = 0.08;
    let mut ops = Vec::with_capacity(10);
    rect(&mut ops, BAR_SIDE, 0.0, BAR_SIDE + BAR_STEM, h);
    let second = BAR_SIDE + BAR_STEM + gap;
    rect(&mut ops, second, 0.0, second + BAR_STEM, h);
    (ops, second + BAR_STEM + BAR_SIDE)
}

/// The thickness of the radical's long stroke where it meets the vinculum.
pub(crate) const RADICAL_STROKE: f64 = 0.06;

/// A radical sign whose top, at the right, is where the vinculum begins. The hook
/// stays near the bottom, and a taller sign is a steeper long stroke.
pub fn radical(h: f64) -> (Vec<PathOp>, f64) {
    let w = 0.56 + 0.04 * h;
    // The thick stroke falls from the hook's top to the bottom vertex.
    let bottom = 0.3 + 0.02 * h;
    let hook = 0.42_f64.min(0.45 * h);
    let (kx, kv) = (0.13, hook + 0.06);
    let thick = 0.09;
    // The long stroke rises from the bottom vertex to the top right corner. Its
    // upper-left edge is the lower-right edge moved left by the stroke.
    let thin = RADICAL_STROKE;
    // The thick stroke's right edge, x = kx + thick + (bottom − kx)(kv − v)/kv, meets
    // the long stroke's left edge, x = bottom − thin + (w − bottom) v / h, at height v.
    let v = (thick + thin) / ((bottom - kx) / kv + (w - bottom) / h);
    let v = v.clamp(0.0, kv);
    let x = bottom - thin + (w - bottom) * v / h;
    let ops = vec![
        // The strokes, down the left, along the bottom and up the right.
        mv(kx, kv),
        ln(bottom, 0.0),
        ln(w, h),
        ln(w - thin, h),
        ln(x, v),
        ln(kx + thick, kv),
        PathOp::Close,
        // The tick into the hook, wound the same way.
        mv(kx + 0.03, kv),
        ln(0.0, hook - 0.02),
        ln(0.02, hook - 0.06),
        ln(kx + 0.05, kv - 0.05),
        PathOp::Close,
    ];
    (ops, w)
}

/// A serifed `∑`, as tall as it is wide or a little more.
pub fn sum(h: f64) -> (Vec<PathOp>, f64) {
    let w = 0.84 * h;
    let x = |u: f64| u * h;
    let v = |u: f64| u * h;
    let ops = vec![
        mv(x(0.0), v(0.0)),
        ln(x(0.80), v(0.0)),
        ln(x(0.84), v(0.25)),
        ln(x(0.81), v(0.25)),
        ln(x(0.74), v(0.06)),
        ln(x(0.11), v(0.06)),
        ln(x(0.50), v(0.50)),
        ln(x(0.23), v(0.935)),
        ln(x(0.72), v(0.935)),
        ln(x(0.79), v(0.77)),
        ln(x(0.82), v(0.77)),
        ln(x(0.79), v(1.0)),
        ln(x(0.04), v(1.0)),
        ln(x(0.38), v(0.50)),
        PathOp::Close,
    ];
    (ops, w)
}

/// A serifed `∏`.
pub fn prod(h: f64) -> (Vec<PathOp>, f64) {
    let w = 0.86 * h;
    let s = |u: f64| u * h;
    let mut ops = Vec::with_capacity(25);
    rect(&mut ops, s(0.0), s(0.93), s(0.86), s(1.0));
    rect(&mut ops, s(0.13), s(0.03), s(0.23), s(0.94));
    rect(&mut ops, s(0.63), s(0.03), s(0.73), s(0.94));
    rect(&mut ops, s(0.03), s(0.0), s(0.33), s(0.04));
    rect(&mut ops, s(0.53), s(0.0), s(0.83), s(0.04));
    (ops, w)
}

/// The integral's outline and width. The shape is symmetric under a half turn about
/// its centre, so the second half is the first turned.
fn integral_outline(h: f64) -> (Vec<PathOp>, f64) {
    let w = 0.2 + 0.32 * h;
    let apex = w - 0.2;
    let thick = 0.07 + 0.025 * h;
    let drop = 0.14 + 0.03 * h;
    let end = 0.07;
    let thin = 0.04;
    let mid = (w / 2.0 - thick / 2.0, h / 2.0);
    // The middle's slant, as dx per unit height, and its control arms.
    let slant = (2.0 * apex - w) / h * 1.2;
    let arm = 0.25 * h;
    let turn = |p: (f64, f64)| (w - p.0, h - p.1);
    // From the top end's outer corner, over the top, down the left side to the middle.
    let top_outer = (w, h - drop);
    let top_apex = (apex, h);
    let a1 = [(w, h - 0.5 * drop), (apex + 0.5 * (w - apex), h), top_apex];
    let a2 = [
        (apex - 0.1 * apex, h),
        (mid.0 + slant * arm, mid.1 + arm),
        mid,
    ];
    // From the middle, down to the inside of the bottom hook and its end.
    let low = (w - apex + 0.02, thin);
    let low_end = (end, drop);
    let b1 = [
        (mid.0 - slant * arm, mid.1 - arm),
        (low.0 + 0.06, low.1),
        low,
    ];
    let b2 = [
        (low.0 - 0.5 * (low.0 - end), low.1),
        (end, 0.5 * (drop + thin)),
        low_end,
    ];
    // Each end is rounded below, from its inner corner to its outer one.
    let ball = [
        (w - end, h - drop - 0.8 * end),
        (w, h - drop - 0.8 * end),
        top_outer,
    ];
    let half =
        |c: [(f64, f64); 3], f: &dyn Fn((f64, f64)) -> (f64, f64)| cu(f(c[0]), f(c[1]), f(c[2]));
    let same = |p: (f64, f64)| p;
    let ops = vec![
        mv(top_outer.0, top_outer.1),
        half(a1, &same),
        half(a2, &same),
        half(b1, &same),
        half(b2, &same),
        half(ball, &turn),
        half(a1, &turn),
        half(a2, &turn),
        half(b1, &turn),
        half(b2, &turn),
        half(ball, &same),
        PathOp::Close,
    ];
    (ops, w)
}

/// An integral sign: thin hooked ends and a thick slanted middle.
pub fn integral(h: f64) -> (Vec<PathOp>, f64) {
    integral_outline(h)
}

/// The quarter-circle constant for cubic arcs.
const KAPPA: f64 = 0.552_284_75;

/// A circle about `(cx, cv)` of radius `r`, wound with the integral when `with` and
/// against it otherwise, so a ring is two circles.
fn circle(out: &mut Vec<PathOp>, cx: f64, cv: f64, r: f64, with: bool) {
    let k = KAPPA * r;
    // Top, left, bottom, right in the drawing's terms, v upward.
    let (t, l, b, rt) = ((cx, cv + r), (cx - r, cv), (cx, cv - r), (cx + r, cv));
    out.push(mv(t.0, t.1));
    if with {
        out.push(cu((t.0 - k, t.1), (l.0, l.1 + k), l));
        out.push(cu((l.0, l.1 - k), (b.0 - k, b.1), b));
        out.push(cu((b.0 + k, b.1), (rt.0, rt.1 - k), rt));
        out.push(cu((rt.0, rt.1 + k), (t.0 + k, t.1), t));
    } else {
        out.push(cu((t.0 + k, t.1), (rt.0, rt.1 + k), rt));
        out.push(cu((rt.0, rt.1 - k), (b.0 + k, b.1), b));
        out.push(cu((b.0 - k, b.1), (l.0, l.1 - k), l));
        out.push(cu((l.0, l.1 + k), (t.0 - k, t.1), t));
    }
    out.push(PathOp::Close);
}

/// A contour integral: the integral with a ring about its middle.
pub fn contour(h: f64) -> (Vec<PathOp>, f64) {
    let (mut ops, w) = integral_outline(h);
    let r = (0.16 + 0.04 * h).min(0.45 * w);
    let ring = 0.04 + 0.008 * h;
    circle(&mut ops, w / 2.0, h / 2.0, r, true);
    circle(&mut ops, w / 2.0, h / 2.0, r - ring, false);
    (ops, w)
}
