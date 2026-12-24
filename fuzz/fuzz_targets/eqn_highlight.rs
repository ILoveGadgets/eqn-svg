//! `highlight` of any UTF-8 text, through `invariants::check_highlight`, twice.
#![no_main]

use eqn_fuzz::invariants::check_highlight;
use eqn_svg::highlight;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(source) = core::str::from_utf8(data) else {
        return;
    };
    let spans = highlight(source);
    if let Err(e) = check_highlight(source, &spans) {
        panic!("{e}");
    }
    assert_eq!(spans, highlight(source), "not deterministic");
});
