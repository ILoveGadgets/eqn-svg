//! `lex` of any UTF-8 text with the default limits and with tiny ones. Diagnostics go
//! through `check_spans` and `check_input_cut`. Tokens lie in the text, on char
//! boundaries, in order, and a lex the tiny limits allow gives the default's tokens.
#![no_main]

use eqn_fuzz::invariants::{check_input_cut, check_spans};
use eqn_svg::lex::{Token, lex};
use eqn_svg::{Limits, Origin};
use libfuzzer_sys::fuzz_target;

fn check_tokens(source: &str, tokens: &[Token]) -> Result<(), String> {
    let mut last = 0;
    for t in tokens {
        let (start, end) = (t.span.start as usize, t.span.end as usize);
        if t.origin != Origin(0) || t.level != 0 {
            return Err(format!("{t:?} is not the source's own"));
        }
        if !(last <= start && start <= end && end <= source.len()) {
            return Err(format!(
                "{t:?} out of order or outside {} bytes",
                source.len()
            ));
        }
        if !source.is_char_boundary(start) || !source.is_char_boundary(end) {
            return Err(format!("{t:?} splits a char"));
        }
        last = start;
    }
    Ok(())
}

fuzz_target!(|data: &[u8]| {
    let Ok(source) = core::str::from_utf8(data) else {
        return;
    };
    let tiny = Limits {
        max_tokens: 8,
        max_input_bytes: 64,
        ..Limits::default()
    };
    let texts = [(Origin(0), source)];
    let mut lexed = Vec::new();
    for limits in [Limits::default(), tiny] {
        let out = lex(source, &limits);
        let r = match &out {
            Ok(tokens) => check_tokens(source, tokens),
            Err(diags) if diags.is_empty() => Err("an Err with no diagnostic".to_string()),
            Err(diags) => {
                check_spans(diags, &texts).and_then(|()| check_input_cut(diags, &texts, &limits))
            }
        };
        if let Err(e) = r {
            panic!("{limits:?}: {e}");
        }
        lexed.push(out);
    }
    if lexed[1].is_ok() {
        assert_eq!(lexed[0], lexed[1], "the tiny limits changed the tokens");
    }
});
