//! `scalbn`: the generic algorithm of rust-lang/libm 0.2.16, `src/math/generic/scalbn.rs`,
//! written out for `f64` (the `f16` branch is dropped). See `LICENSE-libm`.

/// 2 ^ Emax, maximum positive with null significand (0x1p1023).
const F_EXP_MAX: f64 = f64::from_bits(0x7fe0_0000_0000_0000);
/// 2 ^ Emin, minimum positive normal with null significand (0x1p-1022).
const F_EXP_MIN: f64 = f64::from_bits(0x0010_0000_0000_0000);
/// 2 ^ sig_total_bits, multiplier to normalize subnormals (0x1p53).
const F_POW_SUBNORM: f64 = f64::from_bits(0x4340_0000_0000_0000);
const EXP_MAX: i32 = 1023;
const EXP_MIN: i32 = -1022;
const SIG_TOTAL_BITS: i32 = 53;

/// Scale the exponent: `x * 2^n`, exact unless it overflows or underflows.
///
/// - `scalbn(±0, n)` returns `±0`.
/// - `scalbn(x, 0)` returns `x`.
/// - `scalbn(±∞, n)` returns `±∞`.
pub(crate) fn scalbn(mut x: f64, mut n: i32) -> f64 {
    // The goal is to multiply `x` by a scale factor that applies `n`. However, there are
    // cases where `2^n` is not representable by `F` but the result should be, e.g.
    // `x = 2^Emin` with `n = -EMin + 2` (one out of range of 2^Emax). To get around this,
    // reduce the magnitude of the final scale operation by prescaling by the max/min power
    // representable by `F`.
    if n > EXP_MAX {
        // Worse case positive `n`: `x`  is the minimum subnormal value, the result is
        // `F::MAX`. This can be reached by three scaling multiplications (two here and one
        // final).
        x *= F_EXP_MAX;
        n -= EXP_MAX;
        if n > EXP_MAX {
            x *= F_EXP_MAX;
            n -= EXP_MAX;
            if n > EXP_MAX {
                n = EXP_MAX;
            }
        }
    } else if n < EXP_MIN {
        // When scaling toward 0, the prescaling is limited to a value that does not allow
        // `x` to go subnormal. This avoids double rounding.
        //
        // `mul` s.t. `!(x * mul).is_subnormal() ∀ x`
        let mul = F_EXP_MIN * F_POW_SUBNORM;
        let add = -EXP_MIN - SIG_TOTAL_BITS;

        // Worse case negative `n`: `x`  is the maximum positive value, the result is
        // `F::MIN`. This must be reachable by three scaling multiplications (two here and
        // one final).
        x *= mul;
        n += add;
        if n < EXP_MIN {
            x *= mul;
            n += add;
            if n < EXP_MIN {
                n = EXP_MIN;
            }
        }
    }

    let scale = f64::from_bits(((EXP_MAX + n) as u64) << 52);
    x * scale
}
