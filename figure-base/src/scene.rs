//! The display list both crates lay out into (figure-base spec 8.1).

use crate::metrics::FontRole;
use alloc::string::String;
use alloc::vec::Vec;

/// A point in scene units (1 unit = 1/96 in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Distance to the right of the scene's origin.
    pub x: f64,
    /// Distance below the scene's origin; y grows downwards, as in SVG.
    pub y: f64,
}

/// Text anchoring along the baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The text starts at its point.
    Start,
    /// The text is centred on its point.
    Middle,
    /// The text ends at its point.
    End,
}

/// A colour role resolved by the colour mode. `Series(n)` is zero-based and
/// wraps modulo eight, so `Series(0)` is `--figure-series1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourRole {
    /// Text and ink.
    Foreground,
    /// The page behind the figure.
    Background,
    /// Grid lines.
    Grid,
    /// Secondary ink, less prominent than the foreground.
    Muted,
    /// One of eight data colours, chosen by number modulo eight.
    Series(u8),
}

/// How a shape is filled or stroked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    /// A role, resolved by the [`ColourMode`](crate::ColourMode) when written.
    Role(ColourRole),
    /// A fixed colour, as red, green and blue bytes.
    Rgb(u8, u8, u8),
}

/// How a line or outline is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// The colour.
    pub paint: Paint,
    /// The width in scene units.
    pub width: f64,
    /// Alternating dash and gap lengths in scene units, or `None` for a solid line.
    pub dash: Option<Vec<f64>>,
}

/// One step of a path, as in SVG's path data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathOp {
    /// Starts a new subpath at the point.
    Move(Point),
    /// A straight line to the point.
    Line(Point),
    /// A quadratic curve: control point, then end point.
    Quad(Point, Point),
    /// A cubic curve: two control points, then the end point.
    Cubic(Point, Point, Point),
    /// Closes the subpath.
    Close,
}

/// One drawing element of a [`Scene`].
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// Items drawn together, as an SVG `<g>` with a CSS class.
    Group {
        /// The class, written into the SVG.
        class: &'static str,
        /// The members, in drawing order.
        items: Vec<Item>,
    },
    /// A straight line.
    Line {
        /// One end.
        a: Point,
        /// The other end.
        b: Point,
        /// How it is drawn.
        stroke: Stroke,
    },
    /// A path.
    Path {
        /// The steps.
        ops: Vec<PathOp>,
        /// The outline, or `None` for none.
        stroke: Option<Stroke>,
        /// The fill, or `None` for none.
        fill: Option<Paint>,
    },
    /// A circle.
    Circle {
        /// The centre.
        c: Point,
        /// The radius.
        r: f64,
        /// The outline, or `None` for none.
        stroke: Option<Stroke>,
        /// The fill, or `None` for none.
        fill: Option<Paint>,
    },
    /// A run of text.
    Text {
        /// Where it is anchored, on its baseline.
        at: Point,
        /// The characters.
        text: String,
        /// The font role, which picks the font stack.
        role: FontRole,
        /// The size in scene units.
        size: f64,
        /// How `at` relates to the text.
        anchor: Anchor,
        /// The colour of the glyphs, written as the text's `fill`: a role becomes a
        /// `fill-…` class in themeable mode, as a shape's fill does, and a fixed colour
        /// a `fill` attribute. Text that is not coloured is
        /// `Paint::Role(ColourRole::Foreground)`.
        paint: Paint,
    },
}

/// A finished drawing: a size and the items in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Width in scene units.
    pub width: f64,
    /// Height in scene units.
    pub height: f64,
    /// Distance from the top to the text baseline, so that a caller can align the
    /// figure with surrounding text.
    pub baseline: f64,
    /// The items, in drawing order.
    pub items: Vec<Item>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_is_constructible_and_comparable() {
        let s = Scene {
            width: 10.0,
            height: 5.0,
            baseline: 4.0,
            items: alloc::vec![Item::Group {
                class: "axis",
                items: Vec::new()
            }],
        };
        assert_eq!(s.clone(), s);
        assert_eq!(ColourRole::Series(2), ColourRole::Series(2));
    }
}
