//! eqn-svg: one notation for mathematics, written as SVG, MathML, Unicode text or
//! LaTeX.
//!
//! The notation is AsciiMath-like with eqn's structural words: `x^2 + y^2 = r^2`,
//! `sqrt x`, `sum_(i=1)^n a_i`, `matrix(...)`. Its rules are in `docs/specs/eqn-notation.md`
//! and the API's outline in `docs/specs/eqn-svg-project-outline.md`. Definitions
//! (`define`, `function`, `operator`) compile once into a [`Defs`], which parses of any
//! source then share.
//!
//! # Pipeline
//!
//! [`Defs::compile`] reads definitions; [`parse`] reads a source into an [`Expr`], a tree
//! with the definitions expanded; and the expression is then written by:
//!
//! | Output | Call | Notes |
//! | --- | --- | --- |
//! | Scene | [`Expr::layout`] | A [`Figure`]: a [`Scene`] with width, ascent and descent |
//! | SVG | [`render_svg`], [`render_svg_with`] | Parse, lay out and serialise in one call |
//! | MathML | [`Expr::to_mathml`] | Presentation MathML |
//! | LaTeX | [`Expr::to_latex`] | Maths-mode content for LaTeX 2e, release 2020-02-02 or later (TeX Live 2020 on), with `amsmath` and `mathtools`, under the default OT1 encoding; the caller wraps it in `$…$` or a display |
//! | Text | [`Expr::to_text`] | Unicode, one line per row |
//! | Highlight | [`highlight`] | Syntax classes for an editor, which never fails |
//!
//! A display of several rows aligns them at a relation or at a written `mark` or `lineup`:
//! as columns in text, an `mtable` in MathML, and `aligned` (or `gathered`, with no point)
//! in LaTeX.
//!
//! # Untrusted input
//!
//! A source, a defs text and the options are all treated as hostile.
//!
//! - **Limits.** [`Limits`] bounds each resource, and the `limit.*` codes in [`codes`] say
//!   which one was crossed. A source or defs text over `max_input_bytes` is refused before
//!   it is lexed, so an oversized one costs nothing. `eqn.source-too-large` and
//!   `limit.steps` are in the catalogue but cannot fire here.
//! - **No panics.** No input, however hostile or half-typed, panics. A failure is a
//!   [`Diagnostic`] with a stable [`Code`]. Nesting is bounded by `max_depth`, held to
//!   [`Limits::DEPTH_CEILING`], so no input overflows the stack.
//! - **LaTeX.** No raw TeX passes through. Symbol names map through a fixed table, and
//!   identifiers and text are escaped, so no `\newcommand`, `\def`, `\input`,
//!   `\write`, `\catcode` or `^^` can appear in the output.
//! - **Terminals.** The libraries write no terminal output. The `eqnsvg` binary follows
//!   D67: reports and diagnostics are always cleaned, and a document on standard output
//!   is byte-exact through a pipe and cleaned on a terminal, through [`terminal`], whose
//!   helpers a caller may use for the same.
//!
//! # Determinism
//!
//! Equal inputs give equal bytes, on every run. The crate uses `Vec` and `BTreeMap` only
//! and no transcendental functions. The crate is `no_std` with `alloc`, does no I/O and
//! has no global state, and its code is `forbid(unsafe_code)`.
//!
//! # The built-in font
//!
//! Layout uses the metrics of DejaVu, and the SVG names DejaVu first: the owner's choice
//! of 6 November 2026, because it reads better on screen and legibility outranks matching
//! the printed book (`docs/notes/font-choice.md`). The stacks are in
//! [`FontStacks::BUILTIN`]: DejaVu Serif for italic and bold, and DejaVu Math TeX Gyre for
//! upright letters and symbols, each followed by open-licence fallbacks.
//!
//! # Examples
//!
//! Definitions, then a parse, then each output:
//!
//! ```
//! use eqn_svg::{
//!     highlight, parse, render_svg, Defs, LatexOptions, Limits, Origin, Style, SvgOptions,
//!     TokenClass,
//! };
//!
//! let limits = Limits::default();
//! let defs = Defs::compile(&[], &[(Origin(1), "define half(x) { (x)/2 }")], &limits)
//!     .unwrap()
//!     .value;
//! let expr = parse(&defs, "half(a+b) = c", Style::Inline, &limits).unwrap().value;
//!
//! assert_eq!(expr.to_text(), "(a+b)/2 = c");
//! assert!(expr.to_mathml(Style::Inline).starts_with("<math"));
//! assert!(expr.to_latex(&LatexOptions::default()).contains("\\frac"));
//!
//! let svg = render_svg(&defs, "half(a+b) = c", Style::Inline, &SvgOptions::default())
//!     .unwrap()
//!     .value;
//! assert!(svg.starts_with("<svg"));
//!
//! assert_eq!(highlight("sqrt x")[0].1, TokenClass::Keyword);
//! ```
//!
//! A refusal names its code and its place:
//!
//! ```
//! use eqn_svg::{codes, parse, Defs, Limits, Style};
//!
//! let errs = parse(&Defs::empty(), "a +", Style::Inline, &Limits::default()).unwrap_err();
//! assert_eq!(errs[0].code, codes::MISSING_OPERAND);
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

mod ast;
pub mod codes;
mod defs;
mod font;
mod highlight;
mod latex;
mod layout;
#[doc(hidden)]
pub mod lex;
mod mathml;
mod parse;
mod render;
mod rows;
pub mod symbols;
pub use figure_base::terminal;
mod text;

pub use ast::{Expr, Node, Row, StackKind, TextFace};
pub use defs::Defs;
pub use highlight::{TokenClass, highlight};
pub use latex::LatexOptions;
/// The path templates, for tests and the tools that view them.
#[doc(hidden)]
pub use layout::templates;
pub use layout::{Figure, LayoutOptions};
pub use parse::{Style, parse};
#[doc(hidden)]
pub use render::output_too_large;
pub use render::{FONT_SIZE, render_svg, render_svg_with};

/// figure-base's types that eqn-svg's own signatures name, so a caller needs only
/// this crate.
pub use figure_base::{
    Anchor, BuiltinMetrics, Code, ColourMode, ColourRole, Diagnostic, FontMetrics, FontRole,
    FontStacks, Ink, Item, Limits, Location, MathConstants, Metrics, Origin, Outcome, Output,
    Overhang, Paint, Palette, PathOp, Point, Rgb, Scene, Severity, Span, Stroke, SvgOptions,
};
