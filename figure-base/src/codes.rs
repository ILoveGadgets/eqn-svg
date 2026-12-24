//! The diagnostic codes both crates share: the `limit.*` family.
//!
//! The catalogue is stable. A code is never renamed or reused, and a retired one
//! stays documented here as retired.

use crate::diag::Code;

/// Fires when a text expands to more than `max_tokens` tokens, counting each copied
/// token by its payload length. Located at the token or call that crossed the limit.
/// Example: `define f(x) { x x x x }` used as `f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(a)))))))))))))))))`
/// under a small `max_tokens`.
pub const LIMIT_TOKENS: Code = Code("limit.tokens");

/// Fires when syntactic nesting, expansion recursion or tree height exceeds
/// `max_depth`. Located at the bracket, call or node that went too deep.
/// Example: 100,000 opening parentheses.
pub const LIMIT_DEPTH: Code = Code("limit.depth");

/// Fires when loops, expansions, data rows or statements exceed `max_steps`.
/// Reserved for grap: eqn-svg does not use it yet, because definition expansion is
/// bounded by `limit.tokens` and `limit.depth` instead. Located at the statement that
/// crossed the limit.
pub const LIMIT_STEPS: Code = Code("limit.steps");

/// Fires when a figure needs more than `max_items` scene items. Located at the start
/// of the source (an empty span), since layout works on the tree. Example: `a + b + c`
/// under `max_items` of 1.
pub const LIMIT_ITEMS: Code = Code("limit.items");

/// Fires when serialised output is longer than `max_output_bytes`. Located over the
/// whole source. Example: `x^2` under `max_output_bytes` of 1.
pub const LIMIT_OUTPUT: Code = Code("limit.output");

/// Fires when a single source or defs text is longer than `max_input_bytes`, before it
/// is lexed. Located over the excess, from `max_input_bytes` to the end of the text.
/// Example: a source of `max_input_bytes + 1` bytes of `x`.
pub const LIMIT_INPUT: Code = Code("limit.input");

/// Every code in this module, sorted.
pub const ALL: &[Code] = &[
    LIMIT_DEPTH,
    LIMIT_INPUT,
    LIMIT_ITEMS,
    LIMIT_OUTPUT,
    LIMIT_STEPS,
    LIMIT_TOKENS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_is_sorted_unique_and_complete() {
        let names: alloc::vec::Vec<&str> = ALL.iter().map(|c| c.0).collect();
        assert!(names.windows(2).all(|w| w[0] < w[1]), "{names:?}");
        let each = [
            LIMIT_DEPTH,
            LIMIT_INPUT,
            LIMIT_ITEMS,
            LIMIT_OUTPUT,
            LIMIT_STEPS,
            LIMIT_TOKENS,
        ];
        assert_eq!(ALL, &each);
        assert!(names.iter().all(|n| n.starts_with("limit.")));
    }
}
