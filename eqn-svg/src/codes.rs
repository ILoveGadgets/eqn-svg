//! The diagnostic codes of eqn-svg, with the `limit.*` codes of figure-base.
//!
//! The catalogue is stable. A code is never renamed or reused, and a retired one
//! stays documented here as retired. None is retired yet.
//!
//! Each constant says when its code fires and where the diagnostic is located, with
//! one example source.

use figure_base::Code;

pub use figure_base::codes::{
    LIMIT_DEPTH, LIMIT_INPUT, LIMIT_ITEMS, LIMIT_OUTPUT, LIMIT_STEPS, LIMIT_TOKENS,
};

/// A bare `sqrt` operand is followed by a script, so it is unclear whether the script sits under the root. Located at the script mark. Example: `sqrt x_1`.
pub const AMBIGUOUS_ROOT: Code = Code("eqn.ambiguous-root");

/// A defined name is called with the wrong number of arguments. Located at the call. Example: `f(a)` after `define f(x, y) { x y }`.
pub const BAD_ARGS: Code = Code("eqn.bad-args");

/// The source contains a character eqn does not use. Located at the character. Example: `a ~ b`.
pub const BAD_CHAR: Code = Code("eqn.bad-char");

/// A defs text is malformed: a bad name, parameter list or body. Located at the offending token, or over the whole of a name with letters or digits glued on. Example: `define a0 { x }` in a defs text, located at `a0`.
pub const BAD_DEF: Code = Code("eqn.bad-def");

/// `left` is not followed by `(`, `[`, `{` or `langle` (`⟨`), or `right` by `)`, `]`, `}` or `rangle` (`⟩`). Located at the word. Example: `left a`.
pub const BAD_DELIMITER: Code = Code("eqn.bad-delimiter");

/// A font word (`bold`, `script`, ...) is followed by something it cannot style. Located at the font word. Example: `bold xy`.
pub const BAD_FONT: Code = Code("eqn.bad-font");

/// The font size in the layout options is not a positive finite number. Located at the start of the source (an empty span). Reached through `Expr::layout`, not from source text. Example: `LayoutOptions { font_size: 0.0, .. }` laying out `x`.
pub const BAD_FONT_SIZE: Code = Code("eqn.bad-font-size");

/// `frac(…)` does not hold exactly one built fraction, or has a script, prime or `!` straight after it. Located at the word. Example: `frac(a + b)`.
pub const BAD_FRAC: Code = Code("eqn.bad-frac");

/// `mark` or `lineup` is where a display cannot align on it: not just before a top-level relation, or a second one in a row. Located at the word. Example: `lineup + x`.
pub const BAD_MARK: Code = Code("eqn.bad-mark");

/// A row of a `matrix` is not a parenthesised group. Located at the matrix. Example: `matrix(a, b)`.
pub const BAD_MATRIX_ROW: Code = Code("eqn.bad-matrix-row");

/// The script of an operator takes one operand and stops there, so more operand after it is an error. Located at the script mark (`^` or `_`). Example: `x^-1`. Also a prime or script straight after a factorial `!`, located at that `'`, `_` or `^`: `n!^2`.
pub const BAD_SCRIPT: Code = Code("eqn.bad-script");

/// Definitions use each other in a cycle. Located at a definition in the cycle. Example: `define a { a }` in a defs text.
pub const DEF_CYCLE: Code = Code("eqn.def-cycle");

/// A name is defined twice in the defs texts. Reported at the later definition, with a note at the first. Example: `define a { x }` twice in a defs text.
pub const DUPLICATE_DEF: Code = Code("eqn.duplicate-def");

/// The expression has no content. Located over the whole source: an empty span at the start of an empty one, and all of a blank one. Example: an empty source.
pub const EMPTY: Code = Code("eqn.empty");

/// A closing bracket does not match its opener. Located at the closing bracket. Example: `(a]`.
pub const MISMATCHED_CLOSE: Code = Code("eqn.mismatched-close");

/// An operator, script or bracket lacks the operand it needs. Located where the operand should be. Example: `a +`.
pub const MISSING_OPERAND: Code = Code("eqn.missing-operand");

/// A quoted text runs over a line. Located at the newline. Example: a quote, `a`, a newline, `b`, a quote.
pub const NEWLINE_IN_TEXT: Code = Code("eqn.newline-in-text");

/// A prime follows a script, so it is unclear whose prime it is. Located at the prime. Example: `x_q'`.
pub const PRIME_AFTER_SCRIPT: Code = Code("eqn.prime-after-script");

/// A script slot is filled twice. Located at the second script. Example: `x^a^b`.
pub const REPEATED_SCRIPT: Code = Code("eqn.repeated-script");

/// The source holds `{:` or `:}`, which the output format reserves, in quoted text or from a `:` touching a brace. Located at the offending text: the quoted text, or the `:` with the brace it touches. Example: `{: a`.
pub const RESERVED_SEQUENCE: Code = Code("eqn.reserved-sequence");

/// A source is longer than 4 GiB, which spans cannot address. Located at the start. Never raised: `max_input_bytes` is a `u32`, and the lexer refuses any longer text with `limit.input` first, so the lexer's own check for this code is dead and kept only to hold the code. Example: none.
pub const SOURCE_TOO_LARGE: Code = Code("eqn.source-too-large");

/// A run of more than 255 primes. Located at the 256th prime, the one that overflows the count. Example: `x` followed by 256 `'`.
pub const TOO_MANY_PRIMES: Code = Code("eqn.too-many-primes");

/// A bracket is never closed. Located at the opening bracket. Example: `(a`.
pub const UNCLOSED_GROUP: Code = Code("eqn.unclosed-group");

/// A quoted text has no closing quote. Located from the opening quote to the end. Example: a quote then `abc`.
pub const UNCLOSED_TEXT: Code = Code("eqn.unclosed-text");

/// A token appears where nothing can start or continue. Located at the token. Example: `a . b`.
pub const UNEXPECTED_TOKEN: Code = Code("eqn.unexpected-token");

/// A closing bracket has no opener. Located at the closing bracket. Example: `a)`.
pub const UNMATCHED_CLOSE: Code = Code("eqn.unmatched-close");

/// Every code, `eqn.*` and `limit.*`, sorted by string.
pub const ALL: &[Code] = &[
    AMBIGUOUS_ROOT,
    BAD_ARGS,
    BAD_CHAR,
    BAD_DEF,
    BAD_DELIMITER,
    BAD_FONT,
    BAD_FONT_SIZE,
    BAD_FRAC,
    BAD_MARK,
    BAD_MATRIX_ROW,
    BAD_SCRIPT,
    DEF_CYCLE,
    DUPLICATE_DEF,
    EMPTY,
    MISMATCHED_CLOSE,
    MISSING_OPERAND,
    NEWLINE_IN_TEXT,
    PRIME_AFTER_SCRIPT,
    REPEATED_SCRIPT,
    RESERVED_SEQUENCE,
    SOURCE_TOO_LARGE,
    TOO_MANY_PRIMES,
    UNCLOSED_GROUP,
    UNCLOSED_TEXT,
    UNEXPECTED_TOKEN,
    UNMATCHED_CLOSE,
    LIMIT_DEPTH,
    LIMIT_INPUT,
    LIMIT_ITEMS,
    LIMIT_OUTPUT,
    LIMIT_STEPS,
    LIMIT_TOKENS,
];
