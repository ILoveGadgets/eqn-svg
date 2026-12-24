//! The whole pipeline on a source and a document defs text, under default limits,
//! through `invariants::check_all`. Input: `PipelineInput` (a style byte, then defs,
//! a NUL and the source, as UTF-8). With `EQN_FUZZ_STATS` set, it
//! prints the share of its inputs that parse `Ok`, a non-UTF-8 one counted as not.
#![no_main]

use eqn_fuzz::invariants::check_all;
use eqn_fuzz::{PipelineInput, tally};
use eqn_svg::{Defs, Limits, parse};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some(input) = PipelineInput::decode(data) else {
        tally(|| false);
        return;
    };
    tally(|| {
        let limits = Limits::default();
        let defs = Defs::compile(&[], &input.defs_texts(), &limits)
            .map(|o| o.value)
            .unwrap_or_default();
        parse(&defs, input.source, input.style, &limits).is_ok()
    });
    if let Err(e) = check_all(
        &input.defs_texts(),
        input.source,
        input.style,
        &Limits::default(),
    ) {
        panic!("{e}");
    }
});

// libFuzzer's mutation, then the bytes after the header mended to UTF-8, so that no
// input is lost to the early return above, and mostly to characters the lexer takes.
libfuzzer_sys::fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {
    eqn_fuzz::mutate_utf8(data, size, max_size, seed, 1)
});
