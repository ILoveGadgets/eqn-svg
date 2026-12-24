//! `Defs::compile` of two layers, a package and a document, then `parse` of a source
//! that uses every name they define (`source_using_defs`). Input: the package text, a
//! NUL, then the document text, as UTF-8; with no NUL, the whole is the package.
//! The two texts then go through `check_all` as one document layer.
#![no_main]

use eqn_fuzz::invariants::{check_all, check_input_cut, check_outcome, check_spans};
use eqn_fuzz::source_using_defs;
use eqn_svg::{Defs, Limits, Origin, Outcome, Style, parse};
use libfuzzer_sys::fuzz_target;

fn checked<T>(step: &str, o: &Outcome<T>, texts: &[(Origin, &str)], limits: &Limits) {
    let diags = match o {
        Ok(out) => &out.warnings,
        Err(diags) => diags,
    };
    let r = check_outcome(o)
        .and_then(|()| check_spans(diags, texts))
        .and_then(|()| check_input_cut(diags, texts, limits));
    if let Err(e) = r {
        panic!("{step}: {e}");
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else {
        return;
    };
    let (package, document) = text.split_once('\0').unwrap_or((text, ""));
    let limits = Limits::default();
    let layers = [(Origin(1), package), (Origin(2), document)];
    let compiled = Defs::compile(&layers[..1], &layers[1..], &limits);
    checked("defs", &compiled, &layers, &limits);

    let source = source_using_defs(&[package, document]);
    let defs = compiled.map(|o| o.value).unwrap_or_default();
    let texts = [(Origin(0), source.as_str()), layers[0], layers[1]];
    for style in [Style::Inline, Style::Display] {
        checked(
            "parse",
            &parse(&defs, &source, style, &limits),
            &texts,
            &limits,
        );
    }

    if let Err(e) = check_all(&layers, &source, Style::Inline, &limits) {
        panic!("{source:?}: {e}");
    }
});
