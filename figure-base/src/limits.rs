//! Resource limits (figure-base spec section 5).

/// Counters bounding every resource; exceeding one is an error diagnostic.
///
/// Each field names the code it raises, from [`codes`](crate::codes). `Default` gives
/// the values in [`Limits::default`]: 100,000 tokens, depth 256, a million steps,
/// 100,000 items, 16 MiB of output and 1 MiB of input. The corpus measurements behind
/// them are in `docs/notes/limits.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// After macro or definition expansion. Refused with
    /// [`LIMIT_TOKENS`](crate::codes::LIMIT_TOKENS).
    pub max_tokens: u32,
    /// Syntactic nesting and expansion recursion, and the height of any tree built.
    /// A parser treats anything above [`Limits::DEPTH_CEILING`] as that ceiling.
    /// Refused with [`LIMIT_DEPTH`](crate::codes::LIMIT_DEPTH).
    pub max_depth: u32,
    /// Loop iterations, expansions, data rows, statements executed. Refused with
    /// [`LIMIT_STEPS`](crate::codes::LIMIT_STEPS). Reserved for grap: eqn-svg never
    /// reads it.
    pub max_steps: u64,
    /// Scene items produced. Refused with [`LIMIT_ITEMS`](crate::codes::LIMIT_ITEMS).
    pub max_items: u32,
    /// Any serialised output. Refused with [`LIMIT_OUTPUT`](crate::codes::LIMIT_OUTPUT).
    pub max_output_bytes: u32,
    /// Bytes of any single source text a caller passes: an eqn expression, a defs text
    /// and a grap program. It is checked before the text is lexed, so an oversized one
    /// is refused at once with [`LIMIT_INPUT`](crate::codes::LIMIT_INPUT).
    pub max_input_bytes: u32,
}

impl Limits {
    /// The most `max_depth` can mean, so that no caller can ask for a stack overflow.
    ///
    /// A parser and the walks of what it builds recurse, about ten frames per level, and
    /// a library does not choose its caller's stack. This is safe on a 2 MiB thread, the
    /// default for a spawned one, in a debug build. Measured there, 384 levels were safe
    /// and 448 overflowed. A lower `max_depth` still wins, and so a caller with less
    /// stack should set one.
    pub const DEPTH_CEILING: u32 = 256;
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_tokens: 100_000,
            max_depth: 256,
            max_steps: 1_000_000,
            max_items: 100_000,
            max_output_bytes: 16 * 1024 * 1024,
            max_input_bytes: 1024 * 1024,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let l = Limits::default();
        assert_eq!(l.max_tokens, 100_000);
        assert_eq!(l.max_depth, 256);
        assert!(l.max_depth <= Limits::DEPTH_CEILING);
        assert_eq!(l.max_steps, 1_000_000);
        assert_eq!(l.max_items, 100_000);
        assert_eq!(l.max_output_bytes, 16 * 1024 * 1024);
        assert_eq!(l.max_input_bytes, 1024 * 1024);
        assert_eq!(l.clone(), l);
    }
}
