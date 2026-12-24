//! `escape_xml` and `fmt_fixed`. Input: one byte of decimal places and eight of an
//! `f64`'s bits, little-endian, for `fmt_fixed`; the rest, as UTF-8, for `escape_xml`.
//!
//! - `escape_xml` drops exactly the characters XML cannot carry, writes no raw `<`,
//!   `>`, `"` or `'`, reads back to what it kept, and is balanced in content and in an
//!   attribute;
//! - `fmt_fixed` writes `0` for a non-finite value, and otherwise digits with exactly
//!   that many places, never an exponent or a negative zero, within half a unit in
//!   the last place of the value.
#![no_main]

use eqn_fuzz::invariants::check_xml_balanced;
use figure_base::num::fmt_fixed;
use figure_base::xml::escape_xml;
use libfuzzer_sys::fuzz_target;

fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// The five entities `escape_xml` writes, read back. Any other `&` is an error.
fn unescape(s: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let (entity, c) = [
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&amp;", '&'),
            ("&quot;", '"'),
            ("&apos;", '\''),
        ]
        .into_iter()
        .find(|(e, _)| rest.starts_with(e))
        .ok_or_else(|| format!("a bare & in {s:?}"))?;
        out.push(c);
        rest = &rest[entity.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

fn check_escape(s: &str) {
    let escaped = escape_xml(s);
    let kept: String = s.chars().filter(|&c| xml_char(c)).collect();
    assert_eq!(unescape(&escaped), Ok(kept), "{s:?}");
    assert!(!escaped.contains(['<', '>', '"', '\'']), "{escaped:?}");
    let doc = format!("<t a=\"{escaped}\">{escaped}</t>");
    if let Err(e) = check_xml_balanced(&doc) {
        panic!("{s:?}: {e}");
    }
}

fn check_fixed(v: f64, places: u8) {
    let s = fmt_fixed(v, places);
    if !v.is_finite() {
        assert_eq!(s, "0", "{v}");
        return;
    }
    let at = format!("{v:e} at {places}: {s}");
    let digits = s.strip_prefix('-').unwrap_or(&s);
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
    assert!(
        !whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit()),
        "{at}"
    );
    assert!(frac.bytes().all(|b| b.is_ascii_digit()), "{at}");
    assert_eq!(frac.len(), usize::from(places), "{at}");
    assert_eq!(digits.contains('.'), places > 0, "{at}");
    assert!(
        !(s.starts_with('-') && digits.bytes().all(|b| b == b'0' || b == b'.')),
        "negative zero: {at}"
    );
    let back: f64 = s.parse().unwrap_or(f64::NAN);
    let tolerance = 0.5 * 10f64.powi(-i32::from(places)) + v.abs() * f64::EPSILON;
    assert!((back - v).abs() <= tolerance, "{at}");
}

fuzz_target!(|data: &[u8]| {
    if let [places, b0, b1, b2, b3, b4, b5, b6, b7, rest @ ..] = data {
        let v = f64::from_le_bytes([*b0, *b1, *b2, *b3, *b4, *b5, *b6, *b7]);
        check_fixed(v, *places);
        if let Ok(s) = core::str::from_utf8(rest) {
            check_escape(s);
        }
    } else if let Ok(s) = core::str::from_utf8(data) {
        check_escape(s);
    }
});
