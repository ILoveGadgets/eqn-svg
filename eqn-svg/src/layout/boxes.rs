//! Boxes: what every node lays out to.

use super::spacing::AtomClass;
use super::{Ctx, MathStyle};
use alloc::vec::Vec;
use figure_base::{ColourRole, Diagnostic, Item, Paint, PathOp, Point};

/// How far something reaches above and below the baseline, in user units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Extent {
    pub ascent: f64,
    pub descent: f64,
}

impl Extent {
    /// The baseline alone: where an empty box's union starts, as TeX's boxes do.
    pub const ZERO: Extent = Extent {
        ascent: 0.0,
        descent: 0.0,
    };

    /// The union with `other` moved down by `dy`.
    pub fn with(self, other: Extent, dy: f64) -> Extent {
        Extent {
            ascent: self.ascent.max(other.ascent - dy),
            descent: self.descent.max(other.descent + dy),
        }
    }
}

/// A laid-out piece, in user units. The origin is the left end of the baseline, and y
/// grows downward, so ink above the baseline has negative y.
///
/// A box has three vertical extents. `ascent` and `descent` are the face's: a line of
/// text is as tall as its font, so baselines and the figure's box come from them.
/// `ink` is what is drawn, each glyph's own height and depth as TeX takes them, which
/// scripts are placed against. `body` is the ink less any script's overshoot beyond
/// its base: what a bracket round the box must cover.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HBox {
    pub width: f64,
    /// Above the baseline, `>= 0` in practice.
    pub ascent: f64,
    /// Below the baseline.
    pub descent: f64,
    pub ink: Extent,
    pub body: Extent,
    /// Relative to the box's origin.
    pub items: Vec<Item>,
    /// How the box is spaced against its neighbours in a row.
    pub class: AtomClass,
    /// The right overhang of the ink, TeX's italic correction, inside `width`. A
    /// following superscript tucks against it, at `width`, and a subscript tucks back
    /// under it, at `width − italic`.
    pub italic: f64,
}

impl HBox {
    /// An empty box of class `class`, to place others in.
    pub fn empty(class: AtomClass) -> HBox {
        HBox {
            width: 0.0,
            ascent: 0.0,
            descent: 0.0,
            ink: Extent::ZERO,
            body: Extent::ZERO,
            items: Vec::new(),
            class,
            italic: 0.0,
        }
    }

    /// Put `child` with its origin at `(dx, dy)` of this box, and grow the vertical
    /// extents to hold it. The width is the caller's to set.
    pub fn place(&mut self, child: HBox, dx: f64, dy: f64) {
        self.ascent = self.ascent.max(child.ascent - dy);
        self.descent = self.descent.max(child.descent + dy);
        self.ink = self.ink.with(child.ink, dy);
        self.body = self.body.with(child.body, dy);
        let mut items = child.items;
        shift(&mut items, dx, dy);
        self.items.append(&mut items);
    }
}

impl HBox {
    /// Grow every extent, face, ink and body, to hold something drawn from `top`
    /// above the baseline to `bottom` below it.
    pub fn cover(&mut self, top: f64, bottom: f64) {
        let drawn = Extent {
            ascent: top,
            descent: bottom,
        };
        self.ascent = self.ascent.max(top);
        self.descent = self.descent.max(bottom);
        self.ink = self.ink.with(drawn, 0.0);
        self.body = self.body.with(drawn, 0.0);
    }

    /// Move the contents up by `rise`, and every extent with them.
    pub fn raise(&mut self, rise: f64) {
        shift(&mut self.items, 0.0, -rise);
        self.ascent += rise;
        self.descent -= rise;
        for e in [&mut self.ink, &mut self.body] {
            e.ascent += rise;
            e.descent -= rise;
        }
    }
}

/// A path filled in the foreground colour, as every drawn part of an equation is.
pub(crate) fn filled(ops: Vec<PathOp>) -> Item {
    Item::Path {
        ops,
        stroke: None,
        fill: Some(Paint::Role(ColourRole::Foreground)),
    }
}

/// A drawn template, `h` em tall and `w` em wide at the size of `style`, as a box of
/// `class` whose middle is on the axis: a drawn delimiter, or a large operator's sign.
pub(crate) fn centred_on_axis(
    ctx: &mut Ctx,
    (ops, w): (Vec<PathOp>, f64),
    h: f64,
    class: AtomClass,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let size = ctx.size(style);
    let mut item = filled(super::templates::scaled(&ops, size));
    // The template's foot is on the baseline: lower it until its middle is on the axis.
    let foot = h * size / 2.0 - ctx.axis(style);
    shift(core::slice::from_mut(&mut item), 0.0, foot);
    let mut out = HBox::empty(class);
    out.items.push(ctx.item(item)?);
    out.cover(h * size - foot, foot);
    out.width = w * size;
    Ok(out)
}

fn moved(p: &mut Point, dx: f64, dy: f64) {
    p.x += dx;
    p.y += dy;
}

/// Move every item by `(dx, dy)`. Groups nest no deeper than the tree that made them.
pub(crate) fn shift(items: &mut [Item], dx: f64, dy: f64) {
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    for item in items {
        match item {
            Item::Group { items, .. } => shift(items, dx, dy),
            Item::Line { a, b, .. } => {
                moved(a, dx, dy);
                moved(b, dx, dy);
            }
            Item::Path { ops, .. } => {
                for op in ops {
                    match op {
                        PathOp::Move(p) | PathOp::Line(p) => moved(p, dx, dy),
                        PathOp::Quad(a, b) => {
                            moved(a, dx, dy);
                            moved(b, dx, dy);
                        }
                        PathOp::Cubic(a, b, c) => {
                            moved(a, dx, dy);
                            moved(b, dx, dy);
                            moved(c, dx, dy);
                        }
                        PathOp::Close => {}
                    }
                }
            }
            Item::Circle { c, .. } => moved(c, dx, dy),
            Item::Text { at, .. } => moved(at, dx, dy),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use figure_base::{Anchor, ColourRole, FontRole, Paint};

    #[test]
    fn place_shifts_and_grows() {
        let text = Item::Text {
            at: Point { x: 1.0, y: 0.0 },
            text: "x".into(),
            role: FontRole::MathItalic,
            size: 10.0,
            anchor: Anchor::Start,
            paint: Paint::Role(ColourRole::Foreground),
        };
        let path = Item::Path {
            ops: vec![
                PathOp::Move(Point { x: 0.0, y: -1.0 }),
                PathOp::Cubic(
                    Point { x: 0.0, y: 0.0 },
                    Point { x: 1.0, y: 0.0 },
                    Point { x: 1.0, y: 1.0 },
                ),
                PathOp::Close,
            ],
            stroke: None,
            fill: Some(Paint::Role(ColourRole::Foreground)),
        };
        let child = HBox {
            width: 2.0,
            ascent: 3.0,
            descent: 1.0,
            ink: Extent {
                ascent: 2.0,
                descent: -0.5,
            },
            body: Extent {
                ascent: 1.0,
                descent: 0.5,
            },
            items: vec![
                Item::Group {
                    class: "eqn",
                    items: vec![text],
                },
                path,
            ],
            class: AtomClass::Ord,
            italic: 0.0,
        };
        let mut outer = HBox::empty(AtomClass::Ord);
        outer.place(child, 5.0, -2.0);
        assert_eq!(outer.ascent, 5.0);
        assert_eq!(outer.descent, 0.0);
        assert_eq!(
            outer.ink,
            Extent {
                ascent: 4.0,
                descent: 0.0
            }
        );
        assert_eq!(
            outer.body,
            Extent {
                ascent: 3.0,
                descent: 0.0
            }
        );
        let Item::Group { items, .. } = &outer.items[0] else {
            panic!()
        };
        let Item::Text { at, .. } = &items[0] else {
            panic!()
        };
        assert_eq!(*at, Point { x: 6.0, y: -2.0 });
        let Item::Path { ops, .. } = &outer.items[1] else {
            panic!()
        };
        assert_eq!(ops[0], PathOp::Move(Point { x: 5.0, y: -3.0 }));
        assert_eq!(ops[2], PathOp::Close);
    }
}
