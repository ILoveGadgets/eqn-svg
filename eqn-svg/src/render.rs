//! `render_svg`: source text to a standalone SVG document.

use crate::codes;
use crate::defs::Defs;
use crate::layout::LayoutOptions;
use crate::parse::{Style, parse};
use alloc::string::String;
use alloc::vec::Vec;
use figure_base::{
    BuiltinMetrics, Diagnostic, Limits, Origin, Outcome, Output, Span, SvgOptions, to_svg,
};

/// User units per em for `render_svg`, and for `eqnsvg --figure`.
pub const FONT_SIZE: f64 = 16.0;

/// Parses `source`, lays it out with the built-in metrics (DejaVu) at 16 units per em,
/// and serialises it as a standalone SVG document. Without `svg.label` the accessible
/// name is the expression's `to_text()`. Limits are `Limits::default()`; for others,
/// see [`render_svg_with`], which this calls.
///
/// # Errors
///
/// As [`render_svg_with`].
///
/// # Example
///
/// ```
/// use eqn_svg::{render_svg, Defs, Style, SvgOptions};
///
/// let svg = render_svg(&Defs::empty(), "x^2 + y^2 = r^2", Style::Inline, &SvgOptions::default())
///     .unwrap()
///     .value;
/// assert!(svg.starts_with("<svg"));
/// assert!(svg.contains("aria-label=\"x² + y² = r²\""));
/// ```
pub fn render_svg(defs: &Defs, source: &str, style: Style, svg: &SvgOptions) -> Outcome<String> {
    render_svg_with(defs, source, style, svg, &Limits::default())
}

/// `limit.output`, over the whole of `source`. Shared with `eqnsvg`, which applies the
/// limit to the other modes.
#[doc(hidden)]
pub fn output_too_large(source: &str) -> Diagnostic {
    Diagnostic::error(
        codes::LIMIT_OUTPUT,
        Origin(0),
        Span {
            start: 0,
            end: source.len().min(u32::MAX as usize) as u32,
        },
        "the output is larger than the output limit",
    )
}

/// [`render_svg`] under the caller's limits.
///
/// The steps are [`parse`], [`Expr::layout`](crate::Expr::layout) and [`figure_base::to_svg`], and the
/// colours, class, label, precision and font stacks come from `svg`.
///
/// # Errors
///
/// `Err` holds at least one error and any warnings. Every code that [`parse`] and
/// [`Expr::layout`](crate::Expr::layout) list may fire, but for those named below, and
/// one more:
///
/// - `limit.output`, for a document longer than `max_output_bytes`, located over the
///   whole source.
///
/// `eqn.source-too-large` and `limit.steps` cannot fire. Nor can `eqn.bad-font-size`,
/// because this always lays out at [`FONT_SIZE`]. Nothing panics on any input.
///
/// # Example
///
/// ```
/// use eqn_svg::{render_svg_with, Defs, Limits, Style, SvgOptions};
///
/// let tiny = Limits { max_output_bytes: 1, ..Limits::default() };
/// let errs = render_svg_with(&Defs::empty(), "x^2", Style::Inline, &SvgOptions::default(), &tiny)
///     .unwrap_err();
/// assert_eq!(errs.last().unwrap().code, eqn_svg::codes::LIMIT_OUTPUT);
/// ```
pub fn render_svg_with(
    defs: &Defs,
    source: &str,
    style: Style,
    svg: &SvgOptions,
    limits: &Limits,
) -> Outcome<String> {
    let parsed = parse(defs, source, style, limits)?;
    let mut warnings: Vec<Diagnostic> = parsed.warnings;
    let expr = parsed.value;
    let opts = LayoutOptions {
        style,
        font_size: FONT_SIZE,
        metrics: &BuiltinMetrics,
        limits: limits.clone(),
    };
    let laid = expr.layout(&opts).map_err(|mut errs| {
        let mut all = core::mem::take(&mut warnings);
        all.append(&mut errs);
        all
    })?;
    warnings.extend(laid.warnings);
    let text;
    let mut options: SvgOptions = svg.clone();
    if options.label.is_none() {
        text = expr.to_text();
        options.label = Some(&text);
    }
    let out = to_svg(&laid.value.scene, &options);
    if out.len() as u64 > u64::from(limits.max_output_bytes) {
        warnings.push(output_too_large(source));
        return Err(warnings);
    }
    Ok(Output {
        value: out,
        warnings,
    })
}
