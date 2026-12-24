//! Deterministic elementary functions: equal inputs give equal bits on every platform.
//!
//! `core` has no `floor`, `sqrt` or `exp` for `f64` without `std`, and `std`'s defer to
//! the platform's libm, whose results differ between platforms in the last bit. These
//! are ported instead from the generic Rust of rust-lang/libm 0.2.16, which follows
//! musl and fdlibm. Only plain `f64` arithmetic and integer operations are used, which
//! IEEE 754 fixes: no target `cfg`, no `core::arch`, no fused multiply-add. Each port
//! keeps its origin line and copyright notice; `LICENSE-libm` has the licences.
//!
//! Accuracy is measured against glibc, through Python, by `tests/determinism.rs` and the
//! vectors in `corpus/figure/`: [`floor`], [`ceil`], [`trunc`] and [`sqrt`] are exact,
//! equal to glibc's; [`exp`], [`ln`], [`log10`], [`pow`], [`sin`], [`cos`] and [`atan2`]
//! are within 1 ulp of it.
//!
//! What the bits of a NaN result are is not fixed, by Rust or by these functions: a NaN
//! result is only some NaN.

// The fdlibm ports keep libm's text, constants as fdlibm wrote them and `(x - x) / 0.0`
// for a NaN included, so they take the lints libm itself allows.
#[allow(clippy::approx_constant, clippy::excessive_precision)]
mod atan;
#[allow(clippy::approx_constant, clippy::excessive_precision)]
mod atan2;
#[allow(clippy::eq_op, clippy::excessive_precision)]
mod cos;
#[allow(
    clippy::approx_constant,
    clippy::eq_op,
    clippy::excessive_precision,
    clippy::needless_late_init
)]
mod exp;
mod floor;
#[allow(clippy::excessive_precision)]
mod k_cos;
#[allow(clippy::excessive_precision)]
mod k_sin;
#[allow(clippy::eq_op, clippy::excessive_precision)]
mod log;
#[allow(clippy::eq_op, clippy::excessive_precision, clippy::needless_late_init)]
mod log10;
#[allow(
    clippy::approx_constant,
    clippy::eq_op,
    clippy::excessive_precision,
    clippy::needless_late_init
)]
mod pow;
#[allow(
    clippy::approx_constant,
    clippy::eq_op,
    clippy::excessive_precision,
    clippy::needless_late_init,
    clippy::needless_range_loop
)]
mod rem_pio2;
#[allow(
    clippy::excessive_precision,
    clippy::needless_late_init,
    clippy::needless_range_loop,
    clippy::explicit_counter_loop
)]
mod rem_pio2_large;
mod scalbn;
#[allow(clippy::eq_op)]
mod sin;
mod sqrt;

pub use atan2::atan2;
pub use cos::cos;
pub use exp::exp;
pub use floor::{ceil, floor, trunc};
pub use log::ln;
pub use log10::log10;
pub use pow::pow;
pub use sin::sin;
pub use sqrt::sqrt;

/// The version of these functions' results. It is bumped whenever any function here
/// changes the bits it returns for any input, so that a pinned result names the version
/// that made it.
pub const MATH_VERSION: u32 = 1;

/// The high 32 bits of `x`.
fn get_high_word(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32
}

/// `f` with its high 32 bits replaced by `hi`.
fn with_set_high_word(f: f64, hi: u32) -> f64 {
    let mut tmp = f.to_bits();
    tmp &= 0x00000000_ffffffff;
    tmp |= (hi as u64) << 32;
    f64::from_bits(tmp)
}

/// `f` with its low 32 bits replaced by `lo`.
fn with_set_low_word(f: f64, lo: u32) -> f64 {
    let mut tmp = f.to_bits();
    tmp &= 0xffffffff_00000000;
    tmp |= lo as u64;
    f64::from_bits(tmp)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INF: f64 = f64::INFINITY;
    const NAN: f64 = f64::NAN;

    /// A one-argument function under test, by name.
    type Named = (&'static str, fn(f64) -> f64);

    /// `got` is `want` bit for bit, or both are NaN.
    fn same(got: f64, want: f64) -> bool {
        (got.is_nan() && want.is_nan()) || got.to_bits() == want.to_bits()
    }

    /// C99 Annex F results, each compared bitwise except NaN.
    #[test]
    fn special_values() {
        // (function, x, the result)
        let one: &[(Named, f64, f64)] = &[
            (("exp", exp), -INF, 0.0),
            (("exp", exp), INF, INF),
            (("exp", exp), 709.8, INF),
            (("exp", exp), -746.0, 0.0),
            (("exp", exp), 0.0, 1.0),
            (("exp", exp), -0.0, 1.0),
            (("ln", ln), 0.0, -INF),
            (("ln", ln), -0.0, -INF),
            (("ln", ln), -1.0, NAN),
            (("ln", ln), -INF, NAN),
            (("ln", ln), INF, INF),
            (("ln", ln), 1.0, 0.0),
            (("log10", log10), 0.0, -INF),
            (("log10", log10), -0.0, -INF),
            (("log10", log10), -1.0, NAN),
            (("log10", log10), INF, INF),
            (("log10", log10), 1.0, 0.0),
            (("sqrt", sqrt), -0.0, -0.0),
            (("sqrt", sqrt), 0.0, 0.0),
            (("sqrt", sqrt), -1.0, NAN),
            (("sqrt", sqrt), -INF, NAN),
            (("sqrt", sqrt), INF, INF),
            (("floor", floor), 0.0, 0.0),
            (("floor", floor), -0.0, -0.0),
            (("floor", floor), INF, INF),
            (("floor", floor), -INF, -INF),
            (("floor", floor), -0.5, -1.0),
            (("floor", floor), 0.5, 0.0),
            (("ceil", ceil), 0.0, 0.0),
            (("ceil", ceil), -0.0, -0.0),
            (("ceil", ceil), INF, INF),
            (("ceil", ceil), -INF, -INF),
            (("ceil", ceil), -0.5, -0.0),
            (("ceil", ceil), 0.5, 1.0),
            (("trunc", trunc), 0.0, 0.0),
            (("trunc", trunc), -0.0, -0.0),
            (("trunc", trunc), INF, INF),
            (("trunc", trunc), -INF, -INF),
            (("trunc", trunc), -0.5, -0.0),
            (("sin", sin), 0.0, 0.0),
            (("sin", sin), -0.0, -0.0),
            (("sin", sin), INF, NAN),
            (("sin", sin), -INF, NAN),
            (("cos", cos), 0.0, 1.0),
            (("cos", cos), -0.0, 1.0),
            (("cos", cos), INF, NAN),
            (("cos", cos), -INF, NAN),
        ];
        let named: &[Named] = &[
            ("floor", floor),
            ("ceil", ceil),
            ("trunc", trunc),
            ("sqrt", sqrt),
            ("exp", exp),
            ("ln", ln),
            ("log10", log10),
            ("sin", sin),
            ("cos", cos),
        ];
        let mut failures = Vec::new();
        for &((name, f), x, want) in one {
            let got = f(x);
            if !same(got, want) {
                failures.push(format!("{name}({x:?}) = {got:?}, not {want:?}"));
            }
        }
        // NaN in gives NaN out, whatever the sign of the NaN.
        for &(name, f) in named {
            for x in [NAN, -NAN] {
                if !f(x).is_nan() {
                    failures.push(format!("{name}({x:?}) = {:?}, not NaN", f(x)));
                }
            }
        }
        let mut two: Vec<(f64, f64, f64)> = Vec::new();
        for x in [0.0, -0.0, 1.0, -1.0, 2.5, -2.5, INF, -INF, NAN] {
            two.push((x, 0.0, 1.0));
            two.push((x, -0.0, 1.0));
        }
        for y in [0.0, -0.0, 1.0, -1.0, 2.5, -2.5, INF, -INF, NAN] {
            two.push((1.0, y, 1.0));
        }
        two.extend([
            (-1.0, INF, 1.0),
            (-1.0, -INF, 1.0),
            (0.0, -3.0, INF),
            (-0.0, -3.0, -INF),
            (0.0, -2.0, INF),
            (-0.0, -2.0, INF),
            (-8.0, 1.0 / 3.0, NAN),
            (-2.0, 3.0, -8.0),
            (2.0, 1024.0, INF),
            (2.0, -1075.0, 0.0),
            (NAN, 1.0, NAN),
            (2.0, NAN, NAN),
        ]);
        for (x, y, want) in two {
            let got = pow(x, y);
            if !same(got, want) {
                failures.push(format!("pow({x:?}, {y:?}) = {got:?}, not {want:?}"));
            }
        }
        // atan2(y, x), with pi as the f64 constant.
        use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
        let atan2s = [
            (0.0, 0.0, 0.0),
            (-0.0, 0.0, -0.0),
            (0.0, -0.0, PI),
            (-0.0, -0.0, -PI),
            (0.0, -1.0, PI),
            (-0.0, -1.0, -PI),
            (1.0, 0.0, FRAC_PI_2),
            (-1.0, 0.0, -FRAC_PI_2),
            (1.0, -0.0, FRAC_PI_2),
            (-1.0, -0.0, -FRAC_PI_2),
            (1.0, -INF, PI),
            (-1.0, -INF, -PI),
            (1.0, INF, 0.0),
            (-1.0, INF, -0.0),
            (INF, INF, FRAC_PI_4),
            (-INF, INF, -FRAC_PI_4),
            (INF, -INF, 3.0 * FRAC_PI_4),
            (-INF, -INF, -3.0 * FRAC_PI_4),
            (INF, 1.0, FRAC_PI_2),
            (-INF, 1.0, -FRAC_PI_2),
            (NAN, 1.0, NAN),
            (1.0, NAN, NAN),
        ];
        for (y, x, want) in atan2s {
            let got = atan2(y, x);
            if !same(got, want) {
                failures.push(format!("atan2({y:?}, {x:?}) = {got:?}, not {want:?}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// `10^n` is exact for n up to 22, and `log10` takes it back to `n` exactly.
    #[test]
    fn powers_of_ten_are_exact() {
        let mut failures = Vec::new();
        let mut ten_n = 1.0_f64;
        for n in 0..=22 {
            let p = pow(10.0, f64::from(n));
            if p.to_bits() != ten_n.to_bits() {
                failures.push(format!("pow(10, {n}) = {p:?}, not {ten_n:?}"));
            }
            let l = log10(ten_n);
            if l.to_bits() != f64::from(n).to_bits() {
                failures.push(format!("log10({ten_n:?}) = {l:?}, not {n}"));
            }
            // Exact: 10^n has at most 53 significant bits for n <= 22.
            ten_n *= 10.0;
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
