//! Deterministic number formatting.

use alloc::format;
use alloc::string::String;

/// Formats `value` with exactly `places` decimals, never in exponent form.
/// Non-finite values format as `0`; a negative result that rounds to zero loses its sign.
pub fn fmt_fixed(value: f64, places: u8) -> String {
    if !value.is_finite() {
        return String::from("0");
    }
    let s = format!("{:.*}", places as usize, value);
    if s.starts_with('-') && s[1..].bytes().all(|b| b == b'0' || b == b'.') {
        return String::from(&s[1..]);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_formatting() {
        assert_eq!(fmt_fixed(1.005, 2), "1.00");
        assert_eq!(fmt_fixed(-0.001, 2), "0.00");
        assert_eq!(fmt_fixed(1e21, 2), "1000000000000000000000.00");
        assert_eq!(fmt_fixed(3.0, 0), "3");
        assert_eq!(fmt_fixed(-1.5, 1), "-1.5");
        assert_eq!(fmt_fixed(f64::NAN, 2), "0");
        assert_eq!(fmt_fixed(f64::INFINITY, 2), "0");
    }
}
