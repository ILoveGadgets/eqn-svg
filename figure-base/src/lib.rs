//! figure-base: the foundation both figure crates share.
//!
//! It holds what a notation-to-picture crate needs and nothing about any one notation:
//!
//! - [`Scene`] and [`Item`], the display list a layout produces;
//! - [`to_svg`], which writes a scene as a standalone SVG document;
//! - [`Metrics`] and [`BuiltinMetrics`], the text measures layout uses;
//! - [`Diagnostic`], [`Code`], [`Outcome`] and the rest of the error model;
//! - [`Limits`], the resource bounds, and [`codes`], the `limit.*` codes they raise;
//! - [`math`], elementary functions that give equal bits on every platform;
//! - [`rand`], a seeded generator that gives the same stream on every platform;
//! - [`format`], a deterministic `sprintf` subset.
//! - [`terminal`], which pictures control characters so that text is safe to show on a terminal.
//!
//! The crate is `no_std` with `alloc`, does no I/O, holds no global state and has no
//! unsafe code. `eqn-svg` builds on it and re-exports what its own signatures name.
//!
//! # Untrusted input and determinism
//!
//! Nothing here panics on any input. [`to_svg`] escapes every string it writes, walks
//! groups with an explicit stack so that depth cannot overflow the call stack, and
//! gives equal bytes for equal inputs. Numbers go through [`num::fmt_fixed`], never in
//! exponent form. The limits are checked by the crates that read untrusted text; the
//! `limit.*` codes in [`codes`] are the stable names of what they refuse. Which crate
//! can raise which code is documented on each entry point.
//!
//! # Maths, random numbers and formats
//!
//! [`math`] is ported from the generic paths of rust-lang/libm, with no target `cfg` and
//! no fused multiply-add, so equal inputs give equal bits on every platform. Rust and
//! Miri do not fix the bits of a NaN, so compare every NaN as one value; [`format`]
//! prints a NaN as `nan`, never with a `-`. A change to the output of any [`math`] function
//! bumps [`math::MATH_VERSION`]. A change to the stream of [`rand::SplitMix64`] bumps
//! [`rand::PRNG_VERSION`]. Both start at 1. `docs/notes/figure-maths.md` has the
//! provenance, the accuracy measured against glibc, and what is not covered.
//!
//! # The built-in font
//!
//! The built-in metrics measure DejaVu, which is also what [`FontStacks::BUILTIN`]
//! names first. That was the owner's choice on 6 November 2026, taken because the
//! fonts must be open-licence (`docs/notes/font-choice.md`). `FontRole::Text` is drawn
//! in the page's own font, which is unknown, so its measures are approximate.
//!
//! # Example
//!
//! ```
//! use figure_base::{to_svg, Item, Point, Scene, FontRole, Anchor, SvgOptions, Paint, ColourRole};
//!
//! let scene = Scene {
//!     width: 40.0,
//!     height: 20.0,
//!     baseline: 15.0,
//!     items: vec![Item::Text {
//!         at: Point { x: 0.0, y: 15.0 },
//!         text: "x".into(),
//!         role: FontRole::MathItalic,
//!         size: 16.0,
//!         anchor: Anchor::Start,
//!         paint: Paint::Role(ColourRole::Foreground),
//!     }],
//! };
//! let svg = to_svg(&scene, &SvgOptions::default());
//! assert!(svg.starts_with("<svg"));
//! assert_eq!(svg, to_svg(&scene, &SvgOptions::default()));
//! ```

#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

/// Makes `cargo test --doc` run the README's example, so that it cannot drift.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

pub mod codes;
pub mod diag;
pub mod format;
pub mod limits;
pub mod math;
pub mod metrics;
pub mod num;
pub mod rand;
pub mod scene;
pub mod svg;
pub mod terminal;
pub mod xml;

pub use diag::{Code, Diagnostic, Location, Origin, Outcome, Output, Severity, Span};
pub use limits::Limits;
pub use metrics::{
    BuiltinMetrics, FontMetrics, FontRole, Ink, METRICS_VERSION, MathConstants, Metrics, Overhang,
};
pub use scene::{Anchor, ColourRole, Item, Paint, PathOp, Point, Scene, Stroke};
pub use svg::{ColourMode, FontStacks, Palette, Rgb, SvgOptions, to_svg};
