//! `floor`, `ceil` and `trunc`: the generic algorithms of rust-lang/libm 0.2.16,
//! `src/math/generic/{floor,ceil,trunc}.rs`, written out for `f64`. The status (inexact
//! flag) half of each is dropped; the value is unchanged. See `LICENSE-libm`.

/* SPDX-License-Identifier: MIT
 * origin: musl src/math/floor.c */

/* SPDX-License-Identifier: MIT */
/* origin: musl src/math/ceilf.c */

/* SPDX-License-Identifier: MIT
 * origin: musl src/math/trunc.c */

/// Bits of the significand, without the implicit bit.
const SIG_BITS: i32 = 52;
const SIG_MASK: u64 = (1 << SIG_BITS) - 1;
const SIGN_MASK: u64 = 1 << 63;

/// The unbiased exponent of `x`: 1024 for an infinity or a NaN, -1023 for zero or a
/// subnormal.
fn exp_unbiased(x: f64) -> i32 {
    ((x.to_bits() >> SIG_BITS) & 0x7ff) as i32 - 1023
}

/// The greatest integer not above `x`.
///
/// Port of musl's `floorf.c` algorithm, through rust-lang/libm 0.2.16
/// (`generic/floor.rs`). Exact, as glibc's is: 0 ulp.
///
/// Special values: `±0`, `±inf` and NaN are returned as they are; `floor(-0.5)` is `-1`
/// and `floor(0.5)` is `+0`.
pub fn floor(x: f64) -> f64 {
    let mut ix = x.to_bits();
    let e = exp_unbiased(x);

    // If the represented value has no fractional part, no truncation is needed.
    if e >= SIG_BITS {
        return x;
    }

    if e >= 0 {
        // |x| >= 1.0
        let m = SIG_MASK >> e;
        if ix & m == 0 {
            // Portion to be masked is already zero; no adjustment needed.
            return x;
        }

        if x.is_sign_negative() {
            ix += m;
        }

        ix &= !m;
        f64::from_bits(ix)
    } else if x.is_sign_positive() {
        // 0.0 <= x < 1.0; rounding down goes toward +0.0.
        0.0
    } else if ix << 1 != 0 {
        // -1.0 < x < 0.0; rounding down goes toward -1.0.
        -1.0
    } else {
        // -0.0 remains unchanged
        x
    }
}

/// The least integer not below `x`.
///
/// Port of musl's `ceilf.c` algorithm, through rust-lang/libm 0.2.16
/// (`generic/ceil.rs`). Exact, as glibc's is: 0 ulp.
///
/// Special values: `±0`, `±inf` and NaN are returned as they are; `ceil(-0.5)` is `-0`
/// and `ceil(0.5)` is `1`.
pub fn ceil(x: f64) -> f64 {
    let mut ix = x.to_bits();
    let e = exp_unbiased(x);

    // If the represented value has no fractional part, no truncation is needed.
    if e >= SIG_BITS {
        return x;
    }

    if e >= 0 {
        // |x| >= 1.0
        let m = SIG_MASK >> e;
        if (ix & m) == 0 {
            // Portion to be masked is already zero; no adjustment needed.
            return x;
        }

        if x.is_sign_positive() {
            ix += m;
        }

        ix &= !m;
        f64::from_bits(ix)
    } else if x.is_sign_negative() {
        // -1.0 < x <= -0.0; rounding up goes toward -0.0.
        -0.0
    } else if ix << 1 != 0 {
        // 0.0 < x < 1.0; rounding up goes toward +1.0.
        1.0
    } else {
        // +0.0 remains unchanged
        x
    }
}

/// `x` with its fraction dropped: the integer nearest `x` toward zero.
///
/// Port of musl's `trunc.c`, through rust-lang/libm 0.2.16 (`generic/trunc.rs`). Exact,
/// as glibc's is: 0 ulp.
///
/// Special values: `±0`, `±inf` and NaN are returned as they are; a result of zero keeps
/// the sign of `x`, so `trunc(-0.5)` is `-0`.
pub fn trunc(x: f64) -> f64 {
    let mut xi = x.to_bits();
    let e = exp_unbiased(x);

    // C1: The represented value has no fractional part, so no truncation is needed
    if e >= SIG_BITS {
        return x;
    }

    let mask = if e < 0 {
        // C2: If the exponent is negative, the result will be zero so we mask out everything
        // except the sign.
        SIGN_MASK
    } else {
        // C3: Otherwise, we mask out the last `e` bits of the significand.
        !(SIG_MASK >> e)
    };

    // C4: If the to-be-masked-out portion is already zero, we have an exact result
    if (xi & !mask) == 0 {
        return x;
    }

    // C5: Otherwise the result is inexact and we will truncate.
    xi &= mask;
    f64::from_bits(xi)
}
