//! Diagnostics shared by both crates (figure-base spec section 6).

use alloc::string::String;
use alloc::vec::Vec;

/// One problem found in a caller's input.
///
/// A diagnostic names what went wrong by a stable [`Code`], says where, and explains
/// it in a sentence. Every fallible entry point returns these, never a panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Stable code, e.g. "eqn.unclosed-group".
    pub code: Code,
    /// How serious it is. Every diagnostic in an `Err` has at least one `Error`.
    pub severity: Severity,
    /// Where it was found.
    pub location: Location,
    /// Plain English; no control characters.
    pub message: String,
}

/// A stable diagnostic code such as `"limit.depth"` or `"eqn.unclosed-group"`.
///
/// The families are `limit.*` ([`crate::codes`]) and `eqn.*` (`eqn_svg::codes`). A
/// code, once in the catalogue, is never renamed, so a caller may match on the string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code(pub &'static str);

/// How serious a [`Diagnostic`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The input was refused; no value is produced.
    Error,
    /// The input was accepted, but something in it is probably not what was meant.
    Warning,
    /// Information only.
    Note,
}

/// Where a [`Diagnostic`] points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    /// A byte span in a text the caller supplied, identified by the caller's origin.
    Source {
        /// Which text: the caller's own number for it.
        origin: Origin,
        /// The bytes in that text.
        span: Span,
    },
    /// A field of a data row. `name` is None for the default data source.
    Data {
        /// The data source, or `None` for the default one.
        name: Option<String>,
        /// The row, counting from zero.
        row: u32,
        /// The field in that row, counting from zero.
        field: u32,
    },
}

/// Caller-assigned; `Origin(0)` is the main source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Origin(pub u32);

/// UTF-8 byte offsets, on char boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The first byte of the span.
    pub start: u32,
    /// One past the last byte; equal to `start` for an empty span.
    pub end: u32,
}

/// A successful result and the warnings found on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output<T> {
    /// What was produced.
    pub value: T,
    /// Diagnostics of severity `Warning` or `Note`; empty when the input was clean.
    pub warnings: Vec<Diagnostic>,
}

/// `Err` holds at least one error, plus any warnings.
pub type Outcome<T> = Result<Output<T>, Vec<Diagnostic>>;

impl Diagnostic {
    /// An error located in a source text. Control characters in the message become spaces.
    pub fn error(code: Code, origin: Origin, span: Span, message: impl Into<String>) -> Self {
        let message: String = message
            .into()
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        Diagnostic {
            code,
            severity: Severity::Error,
            location: Location::Source { origin, span },
            message,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_constructor() {
        let d = Diagnostic::error(Code("eqn.x"), Origin(0), Span { start: 1, end: 2 }, "bad");
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.code, Code("eqn.x"));
        assert_eq!(d.message, "bad");
        assert_eq!(
            d.location,
            Location::Source {
                origin: Origin(0),
                span: Span { start: 1, end: 2 }
            }
        );
    }
}
