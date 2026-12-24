//! `sprintf` of any format and up to four arguments, read by `arbitrary`'s `Unstructured`:
//! a byte whose value modulo 5 is the argument count; for each argument a byte whose low
//! bit picks a string (1) or a number (0), and for a number the eight bytes of its bits,
//! little-endian; then the rest, as UTF-8, split at each NUL into the format and the
//! string arguments in order, an empty string for any missing.
//!
//! `sprintf` must return, give the same result when called again, put an error's span
//! on char boundaries within the format, and keep its output under the format's length
//! plus `64 + 400 + the strings' lengths` bytes for each `%` in the format.
#![no_main]

use arbitrary::Unstructured;
use figure_base::format::{Arg, sprintf};
use libfuzzer_sys::fuzz_target;

/// The most arguments an input carries.
const MAX_ARGS: u8 = 4;

/// An argument before the text is read: a number, or the next string.
enum Kind {
    Num(f64),
    Str,
}

fuzz_target!(|data: &[u8]| {
    let mut u = Unstructured::new(data);
    let count = u.int_in_range(0..=MAX_ARGS).unwrap_or(0);
    let mut kinds = Vec::new();
    for _ in 0..count {
        let tag: u8 = u.arbitrary().unwrap_or(0);
        kinds.push(if tag & 1 == 1 {
            Kind::Str
        } else {
            Kind::Num(f64::from_bits(u.arbitrary().unwrap_or(0)))
        });
    }
    let Ok(text) = core::str::from_utf8(u.take_rest()) else {
        return;
    };
    let mut pieces = text.split('\0');
    let format = pieces.next().unwrap_or("");
    let args: Vec<Arg<'_>> = kinds
        .iter()
        .map(|k| match k {
            Kind::Num(x) => Arg::Num(*x),
            Kind::Str => Arg::Str(pieces.next().unwrap_or("")),
        })
        .collect();
    let strings: usize = args
        .iter()
        .map(|a| if let Arg::Str(s) = a { s.len() } else { 0 })
        .sum();
    let result = sprintf(format, &args);
    assert_eq!(result, sprintf(format, &args), "{format:?} {args:?}");
    match result {
        Ok(out) => {
            let bound = format.len()
                + (format.matches('%').count() - 2 * format.matches("%%").count())
                    * (64 + 400 + strings);
            assert!(
                out.len() <= bound,
                "{format:?} {args:?}: {} bytes, over {bound}",
                out.len()
            );
        }
        Err(e) => {
            assert!(
                e.start <= e.end && e.end <= format.len(),
                "{format:?}: {e:?}"
            );
            assert!(
                format.is_char_boundary(e.start) && format.is_char_boundary(e.end),
                "{format:?}: {e:?}"
            );
        }
    }
});
