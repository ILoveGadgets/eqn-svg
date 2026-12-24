//! The pipeline under caller limits. Input: 24 bytes of `Limits` (`limits_from`), then
//! a `PipelineInput`. `check_all` runs under those limits; then `render_svg_with` under
//! them must give the SVG it gives under the default limits, or fail where that fails,
//! and the limits it is given never exceed the defaults where they matter, so:
//!
//! - an `Ok` is the default's `Ok`, byte for byte;
//! - an `Err` with no `limit.*` code is the default's outcome exactly;
//! - any other `Err` starts with a `limit.*` code or with the default's first code.
//!
//! Both renders read defs compiled under the default limits, so only the source's
//! limits differ.
//!
//! `max_depth` takes any `u32`, so a fuzzed limit may be wider than the default's. It
//! is no wider in effect only because `parse` and `layout` hold it to
//! `Limits::DEPTH_CEILING`, which is the default's `max_depth`. The target asserts that
//! the two are equal, so that if either moves it fails at once with the reason, rather
//! than report a false finding.
#![no_main]

use eqn_fuzz::invariants::check_all;
use eqn_fuzz::{PipelineInput, limits_from};
use eqn_svg::{Defs, Diagnostic, Limits, Outcome, SvgOptions, render_svg_with};
use libfuzzer_sys::fuzz_target;

fn is_limit(d: &Diagnostic) -> bool {
    d.code.0.starts_with("limit.")
}

fn first_code(o: &Outcome<String>) -> Option<&'static str> {
    o.as_ref().err().and_then(|d| d.first()).map(|d| d.code.0)
}

fuzz_target!(|data: &[u8]| {
    assert_eq!(
        Limits::DEPTH_CEILING,
        Limits::default().max_depth,
        "the oracle needs the default max_depth at the ceiling: cap max_depth in limits_from"
    );
    let Some((limits, rest)) = limits_from(data) else {
        return;
    };
    let Some(input) = PipelineInput::decode(rest) else {
        return;
    };
    let texts = input.defs_texts();
    if let Err(e) = check_all(&texts, input.source, input.style, &limits) {
        panic!("{limits:?}: {e}");
    }

    let default = Limits::default();
    // Only an input under the default's `max_input_bytes` is bounded by it alone.
    if rest.len() > default.max_input_bytes as usize {
        return;
    }
    let defs = Defs::compile(&[], &texts, &default)
        .map(|o| o.value)
        .unwrap_or_default();
    let render =
        |l: &Limits| render_svg_with(&defs, input.source, input.style, &SvgOptions::default(), l);
    let wide = render(&default);
    let narrow = render(&limits);
    match &narrow {
        Ok(svg) => {
            if wide.as_ref().map(|o| &o.value) != Ok(&svg.value) {
                panic!("{limits:?}: Ok under the limits, but {wide:?} under the defaults");
            }
        }
        Err(diags) if !diags.iter().any(is_limit) => {
            if narrow != wide {
                panic!(
                    "{limits:?}: {narrow:?}, with no limit crossed, but {wide:?} under the defaults"
                );
            }
        }
        Err(diags) => {
            let first = &diags[0];
            if !is_limit(first) && first_code(&wide) != Some(first.code.0) {
                panic!(
                    "{limits:?}: first {}, but {wide:?} under the defaults",
                    first.code.0
                );
            }
        }
    }
});

// libFuzzer's mutation, then the bytes after the header mended to UTF-8, so that no
// input is lost to the early return above, and mostly to characters the lexer takes.
libfuzzer_sys::fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {
    eqn_fuzz::mutate_utf8(data, size, max_size, seed, eqn_fuzz::LIMITS_BYTES + 1)
});
