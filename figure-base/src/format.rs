//! A deterministic subset of C's `sprintf`, for the notations that format numbers.
//!
//! The grammar is `%` \[flags `-` `+` space `#` `0`\] \[width\] \[`.` \[precision\]\] and a
//! conversion from `d i f e g s %`. Width and precision are at most [`MAX_WIDTH`] and
//! [`MAX_PRECISION`]. Length modifiers and `*` are errors. C99 is the authority where
//! a case is surprising: `%08.3d` of 7 is `"     007"` and `%.0d` of 0 is empty.
//!
//! `%f`, `%e` and `%g` follow C99 7.19.6.1, with 6 as the default precision. Their digits
//! are `core::fmt`'s, which are exact: `{:.p$}` and `{:.p$e}`, reshaped to C's form. An
//! infinity is `inf` and a NaN `nan`, lower case; they ignore `0` and the precision, and
//! a NaN never shows a `-`, whatever its sign bit.
//!
//! Every error carries the byte span of the offending text in the format string, always
//! on char boundaries, and the first error from left to right is the one returned.
//! Arguments beyond the conversions are ignored, as in C.

use crate::math::trunc;
use alloc::format;
use alloc::string::String;

/// The largest width a conversion may ask for.
pub const MAX_WIDTH: usize = 64;
/// The largest precision a conversion may ask for.
pub const MAX_PRECISION: usize = 64;

/// One argument to [`sprintf`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg<'a> {
    /// A number, taken by `%d %i %f %e %g`.
    Num(f64),
    /// A string, taken by `%s`.
    Str(&'a str),
}

/// What went wrong in a format string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormatErrorKind {
    /// The format has no conversion. The span is the whole format.
    NoConversion,
    /// An unknown conversion char, a length modifier, `*`, or `%` at the end. The span
    /// runs from the `%` through the offending char.
    BadConversion,
    /// The width is above [`MAX_WIDTH`]. The span is the digits.
    WidthTooLarge,
    /// The precision is above [`MAX_PRECISION`]. The span is the digits.
    PrecisionTooLarge,
    /// There are fewer arguments than conversions. The span is the conversion.
    MissingArgument,
    /// A string was given to a numeric conversion, or a number to `%s`. The span is the
    /// conversion.
    WrongArgument,
    /// NaN or an infinity was given to `%d` or `%i`. The span is the conversion.
    NotFinite,
}

/// A format error, with the byte span of its cause in the format string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatError {
    /// What went wrong.
    pub kind: FormatErrorKind,
    /// The byte offset where the cause starts.
    pub start: usize,
    /// The byte offset just past the cause.
    pub end: usize,
}

fn err<T>(kind: FormatErrorKind, start: usize, end: usize) -> Result<T, FormatError> {
    Err(FormatError { kind, start, end })
}

/// The flags, width and precision shared by every conversion.
#[derive(Clone, Copy, Default)]
struct Spec {
    left: bool,
    plus: bool,
    space: bool,
    zero: bool,
    /// The `#` flag: it keeps the point, and `%g`'s trailing zeros. Ignored by `d i s`.
    alt: bool,
    width: usize,
    precision: Option<usize>,
}

/// Reads decimal digits from `bytes` at `*i`, saturating. Returns the value and the span.
fn digits(bytes: &[u8], i: &mut usize) -> (usize, usize, usize) {
    let start = *i;
    let mut v = 0usize;
    while let Some(d) = bytes.get(*i).filter(|b| b.is_ascii_digit()) {
        v = v.saturating_mul(10).saturating_add(usize::from(d - b'0'));
        *i += 1;
    }
    (v, start, *i)
}

/// Writes `sign` and `body` in a field of the spec's width. With `zero_fill` the
/// padding is zeros between the two, otherwise spaces on the side the `-` flag picks.
/// The width counts chars.
fn emit(out: &mut String, spec: &Spec, sign: &str, body: &str, zero_fill: bool) {
    let len = sign.chars().count() + body.chars().count();
    let pad = spec.width.saturating_sub(len);
    if spec.left {
        out.push_str(sign);
        out.push_str(body);
        out.extend(core::iter::repeat_n(' ', pad));
    } else if zero_fill {
        out.push_str(sign);
        out.extend(core::iter::repeat_n('0', pad));
        out.push_str(body);
    } else {
        out.extend(core::iter::repeat_n(' ', pad));
        out.push_str(sign);
        out.push_str(body);
    }
}

fn integer(out: &mut String, spec: &Spec, x: f64) {
    let t = trunc(x);
    let neg = t < 0.0;
    // `+ 0.0` turns -0.0 into 0.0, whose digits carry no sign.
    let magnitude = if neg { -t } else { t + 0.0 };
    let sign = if neg {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    };
    let raw = if magnitude == 0.0 && spec.precision == Some(0) {
        String::new()
    } else {
        format!("{magnitude:.0}")
    };
    let mut body = String::new();
    if let Some(p) = spec.precision {
        body.extend(core::iter::repeat_n('0', p.saturating_sub(raw.len())));
    }
    body.push_str(&raw);
    emit(
        out,
        spec,
        sign,
        &body,
        spec.zero && !spec.left && spec.precision.is_none(),
    );
}

/// `%e`'s form of `magnitude`, finite and not negative, with `precision` digits after the
/// point: `d.ddde±dd`, the point dropped when the precision is 0 unless `alt`. Returns
/// the text and the exponent.
fn exponential(magnitude: f64, precision: usize, alt: bool) -> (String, i32) {
    // core::fmt writes `1.25e-7` or `1e300`: the mantissa, `e`, and the bare exponent.
    // For a finite value there is always one `e` and an exponent in -324..=308, so the
    // two fallbacks below are never taken; they are there only so that nothing panics.
    let s = format!("{magnitude:.precision$e}");
    let (mantissa, exp) = s.split_once('e').unwrap_or((&s, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let point = if alt && precision == 0 { "." } else { "" };
    let sign = if exp < 0 { '-' } else { '+' };
    let text = format!("{mantissa}{point}e{sign}{:02}", exp.unsigned_abs());
    (text, exp)
}

/// `%f`'s form of `magnitude`, finite and not negative, with `precision` digits after the
/// point, the point dropped when the precision is 0 unless `alt`.
fn fixed(magnitude: f64, precision: usize, alt: bool) -> String {
    let mut s = format!("{magnitude:.precision$}");
    if alt && precision == 0 {
        s.push('.');
    }
    s
}

/// `digits` without the zeros after its point, and the point too if nothing follows it.
fn strip_zeros(digits: &str) -> &str {
    if digits.contains('.') {
        digits.trim_end_matches('0').trim_end_matches('.')
    } else {
        digits
    }
}

/// `%g`'s form of `magnitude`, finite and not negative (C99 7.19.6.1): `%f` or `%e` by
/// the exponent `%e` would have, then without trailing zeros unless `alt`.
fn general(magnitude: f64, precision: usize, alt: bool) -> String {
    let p = precision.max(1);
    let (e, x) = exponential(magnitude, p - 1, alt);
    // p is at most MAX_PRECISION, so the conversion's fallback is never taken either.
    let (p, x) = (i64::try_from(p).unwrap_or(i64::MAX), i64::from(x));
    if (-4..p).contains(&x) {
        // P > X >= -4: `%f` with P - 1 - X digits after the point.
        let s = fixed(magnitude, usize::try_from(p - 1 - x).unwrap_or(0), alt);
        if alt {
            s
        } else {
            String::from(strip_zeros(&s))
        }
    } else if alt {
        e
    } else {
        // `exponential` always writes an `e`; the fallback is never taken.
        let (mantissa, exp) = e.split_once('e').unwrap_or((&e, ""));
        format!("{}e{exp}", strip_zeros(mantissa))
    }
}

fn float(out: &mut String, spec: &Spec, conv: char, x: f64) {
    let neg = x.is_sign_negative() && !x.is_nan();
    let sign = if neg {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    };
    if !x.is_finite() {
        let body = if x.is_nan() { "nan" } else { "inf" };
        emit(out, spec, sign, body, false);
        return;
    }
    let magnitude = x.abs();
    let precision = spec.precision.unwrap_or(6);
    let body = match conv {
        'f' => fixed(magnitude, precision, spec.alt),
        'e' => exponential(magnitude, precision, spec.alt).0,
        _ => general(magnitude, precision, spec.alt),
    };
    emit(out, spec, sign, &body, spec.zero && !spec.left);
}

fn string(out: &mut String, spec: &Spec, s: &str) {
    let end = match spec.precision {
        Some(p) => s.char_indices().nth(p).map_or(s.len(), |(i, _)| i),
        None => s.len(),
    };
    emit(out, spec, "", &s[..end], false);
}

/// Formats `args` into `format` as C's `sprintf` would, within the limits above.
///
/// # Errors
///
/// Returns the first [`FormatError`] from left to right; see [`FormatErrorKind`].
/// Nothing panics on any input.
///
/// ```
/// use figure_base::format::{sprintf, Arg};
/// assert_eq!(sprintf("%05d|%-4s|", &[Arg::Num(-42.9), Arg::Str("ab")]).unwrap(), "-0042|ab  |");
/// ```
pub fn sprintf(format: &str, args: &[Arg<'_>]) -> Result<String, FormatError> {
    let bytes = format.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    let mut used = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            // Copy the literal run up to the next `%` (a char boundary, as `%` is ASCII).
            let run = format[i..].find('%').map_or(format.len(), |n| i + n);
            out.push_str(&format[i..run]);
            i = run;
            continue;
        }
        let start = i;
        i += 1;
        let mut spec = Spec::default();
        while let Some(&b) = bytes.get(i) {
            match b {
                b'-' => spec.left = true,
                b'+' => spec.plus = true,
                b' ' => spec.space = true,
                b'0' => spec.zero = true,
                b'#' => spec.alt = true,
                _ => break,
            }
            i += 1;
        }
        let (w, ws, we) = digits(bytes, &mut i);
        if w > MAX_WIDTH {
            return err(FormatErrorKind::WidthTooLarge, ws, we);
        }
        spec.width = w;
        if bytes.get(i) == Some(&b'.') {
            i += 1;
            let (p, ps, pe) = digits(bytes, &mut i);
            if p > MAX_PRECISION {
                return err(FormatErrorKind::PrecisionTooLarge, ps, pe);
            }
            spec.precision = Some(p);
        }
        let Some(conv) = format[i..].chars().next() else {
            return err(FormatErrorKind::BadConversion, start, format.len());
        };
        i += conv.len_utf8();
        if conv == '%' {
            out.push('%');
            continue;
        }
        if !matches!(conv, 'd' | 'i' | 's' | 'f' | 'e' | 'g') {
            return err(FormatErrorKind::BadConversion, start, i);
        }
        let Some(&arg) = args.get(used) else {
            return err(FormatErrorKind::MissingArgument, start, i);
        };
        used += 1;
        match (conv, arg) {
            ('s', Arg::Str(s)) => string(&mut out, &spec, s),
            ('d' | 'i', Arg::Num(x)) => {
                if !x.is_finite() {
                    return err(FormatErrorKind::NotFinite, start, i);
                }
                integer(&mut out, &spec, x);
            }
            ('f' | 'e' | 'g', Arg::Num(x)) => float(&mut out, &spec, conv, x),
            _ => return err(FormatErrorKind::WrongArgument, start, i),
        }
    }
    if used == 0 {
        return err(FormatErrorKind::NoConversion, 0, format.len());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::FormatErrorKind::*;
    use super::*;

    fn n(f: &str, x: f64) -> String {
        sprintf(f, &[Arg::Num(x)]).unwrap()
    }
    fn s(f: &str, x: &str) -> String {
        sprintf(f, &[Arg::Str(x)]).unwrap()
    }
    fn e(f: &str, args: &[Arg<'_>]) -> (FormatErrorKind, usize, usize) {
        let r = sprintf(f, args).unwrap_err();
        (r.kind, r.start, r.end)
    }

    #[test]
    fn integers() {
        assert_eq!(n("%d", 3.7), "3");
        assert_eq!(n("%d", -3.7), "-3");
        assert_eq!(n("%d", -0.5), "0");
        assert_eq!(n("%d", -0.0), "0");
        assert_eq!(n("%i", 1e20), "100000000000000000000");
        assert_eq!(n("%5d", 42.0), "   42");
        assert_eq!(n("%-5d|", 42.0), "42   |");
        assert_eq!(n("%05d", -42.0), "-0042");
        assert_eq!(n("%+d", 5.0), "+5");
        assert_eq!(n("% d", 5.0), " 5");
        assert_eq!(n("%.3d", 7.0), "007");
        assert_eq!(n("%.0d", 0.0), "");
        assert_eq!(n("%08.3d", 7.0), "     007");
        assert_eq!(n("%-05d|", 3.0), "3    |");
        assert_eq!(n("%#d", 3.0), "3");
        assert_eq!(n("%.d", 0.0), "");
        assert_eq!(n("%d", f64::MAX).len(), 309);
    }

    #[test]
    #[allow(clippy::approx_constant)] // -3.14159 is a value to format, not an approximation of π
    fn floats() {
        assert_eq!(n("%f", 1.5), "1.500000");
        assert_eq!(n("%e", 1234.5), "1.234500e+03");
        assert_eq!(n("%e", 1e-300), "1.000000e-300");
        assert_eq!(n("%#.0f", 1.0), "1.");
        assert_eq!(n("%#.0e", 1.0), "1.e+00");
        assert_eq!(n("%.0e", 1.0), "1e+00");
        assert_eq!(n("%.0f", 2.5), "2");
        // %g: the boundaries of C99 7.19.6.1.
        assert_eq!(n("%g", 9.9999995), "10");
        assert_eq!(n("%g", 0.0001), "0.0001");
        assert_eq!(n("%g", 0.00001), "1e-05");
        assert_eq!(n("%.0g", 123.0), "1e+02");
        assert_eq!(n("%#g", 1.0), "1.00000");
        assert_eq!(n("%g", 100000.0), "100000");
        assert_eq!(n("%g", 1000000.0), "1e+06");
        // The binary value of 0.0009995 is just below the tie, so it rounds down.
        assert_eq!(n("%.3g", 0.0009995), "0.000999");
        assert_eq!(n("%g", 0.0), "0");
        assert_eq!(n("%g", -0.0), "-0");
        assert_eq!(n("%#g", 999999.5), "1.00000e+06");
        // Flags, signs and the non-finite values.
        assert_eq!(n("%010.2f", -3.14159), "-000003.14");
        assert_eq!(n("%+.1e", -0.0), "-0.0e+00");
        assert_eq!(n("% f", 1.0), " 1.000000");
        assert_eq!(n("%5f", f64::NAN), "  nan");
        assert_eq!(n("%-+6f|", f64::INFINITY), "+inf  |");
        assert_eq!(n("%05.2e", f64::NEG_INFINITY), " -inf");
        assert_eq!(n("%+g", -f64::NAN), "+nan");
        assert_eq!(n("%f", f64::MAX).len(), 309 + 7);
    }

    #[test]
    fn strings() {
        assert_eq!(s("%s", "héllo"), "héllo");
        assert_eq!(s("%7s", "héllo"), "  héllo");
        assert_eq!(s("%.2s", "héllo"), "hé");
        assert_eq!(s("%-6s|", "ab"), "ab    |");
        assert_eq!(s("%05s", "ab"), "   ab");
        assert_eq!(s("%+ #s", "ab"), "ab");
    }

    #[test]
    fn percent() {
        assert_eq!(n("%d%%", 50.0), "50%");
        assert_eq!(e("100%%", &[]), (NoConversion, 0, 5));
    }

    #[test]
    fn errors() {
        let one = [Arg::Num(1.0)];
        assert_eq!(e("%65d", &one), (WidthTooLarge, 1, 3));
        assert_eq!(e("%.065f", &one), (PrecisionTooLarge, 2, 5));
        assert_eq!(e("%99999999999999999999d", &one).0, WidthTooLarge);
        assert_eq!(e("%*d", &one), (BadConversion, 0, 2));
        assert_eq!(e("%ld", &one), (BadConversion, 0, 2));
        assert_eq!(e("abc%", &[]), (BadConversion, 3, 4));
        assert_eq!(e("%é", &[]), (BadConversion, 0, 3));
        assert_eq!(e("%d %d", &one), (MissingArgument, 3, 5));
        assert_eq!(e("%s", &one), (WrongArgument, 0, 2));
        assert_eq!(e("%d", &[Arg::Str("x")]), (WrongArgument, 0, 2));
        assert_eq!(e("%d", &[Arg::Num(f64::NAN)]), (NotFinite, 0, 2));
        assert_eq!(e("%d", &[Arg::Num(f64::INFINITY)]), (NotFinite, 0, 2));
        assert_eq!(e("%d", &[Arg::Num(f64::NEG_INFINITY)]), (NotFinite, 0, 2));
    }

    #[test]
    fn extra_arguments_are_ignored() {
        assert_eq!(sprintf("%d", &[Arg::Num(1.0), Arg::Num(2.0)]).unwrap(), "1");
    }
}
