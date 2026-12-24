# figure-base test vectors

Vectors that `figure-base/tests/determinism.rs` checks the crate against.

## The maths vectors

`math-oracle.tsv` and `math-pinned.tsv` test `figure_base::math`. Both are tab-separated, with `#` comment lines at the top, and one row per input:

| Column | Meaning |
| --- | --- |
| `fn` | `floor`, `ceil`, `trunc`, `sqrt`, `exp`, `log` (our `ln`), `log10`, `pow`, `sin`, `cos` or `atan2` |
| `x`, `y` | the inputs, as the 16 lowercase hex digits of their bits; the first and second argument, in call order (`atan2(y, x)` has its y first); the second is empty for a one-argument function |
| `glibc` (oracle) | the bits of Python's result, which is glibc's on the host that wrote the file |
| `ours` (pinned) | the bits of our result, or `nan` for any NaN |

Rows are in function order (as the first column lists them), then in the order the inputs were drawn; an input repeated within a function is kept once.

- **`math-oracle.tsv`** has only the inputs on which Python returns a finite value without raising. Python raises on a domain error or an overflow, so those cases are in the `special_values` unit test in `figure-base/src/math/mod.rs` instead. `floor`, `ceil`, `trunc` and `sqrt` must equal the oracle bit for bit; the others must be within 1 ulp, counted along the ordered floats. Its second line records the Python version and `platform.libc_ver()`.
- **`math-pinned.tsv`** has every input, those Python refuses included, and pins our own bits so that they cannot change unnoticed on any platform. Its first line records `math::MATH_VERSION`.

### Inputs

`tools/figure/math_vectors.py` draws them from `random.Random(seed)`, `--seed` 20261109 and `--per-fn` 2000 by default:

- for every one-argument function: `±0`, `±inf`, a NaN, the least and greatest subnormals and 64 more, and the floats within 4 ulp of 1, 0.5 and 2, each with either sign;
- half of `--per-fn` drawn as uniform bits over the whole finite range;
- the rest from the function's band: [-1e6, 1e6] for the roundings, [0, 1e6] for `sqrt`, [-745, 710] for `exp`, and [1e-3, 1e3] for `log` and `log10`;
- for the roundings, a quarter of `--per-fn` random integers up to 2^53 in magnitude, each with the half above it while that is representable, and 2^52, 2^53, 2^53 - 1 and 2^52 - 0.5 with either sign; the band then takes only a quarter;
- for `log10`, every power of ten from 1e-22 to 1e22;
- for `pow`: 10 to every integer power from -22 to 22; 2 to integer powers from -1080 to 1026 in steps of 9; the neighbours of 1, 0.5 and 2 and 16 subnormals, each to 0.5, 3, -2.5 and a power drawn from [-50, 50]; every pair of `±0`, `±1`, `±inf` and NaN, and each of those to 2, 3, -2, -3 and 0.5; then a quarter of `--per-fn` pairs of uniform bits, a quarter of negative x in [-10, -0.1] to an integer power in [-40, 40], and the rest with x in [1e-3, 1e3] and y in [-50, 50].

Python's `math.floor`, `ceil` and `trunc` return an int, which loses the sign of a zero result. The tool gives a zero result the sign of x, as C does, so that the oracle has glibc's `ceil(-0.5) = -0`.

For `sin` and `cos`: the edges above; `--per-fn` / 2 uniform values in [-10, 10] and as many in [-1e6, 1e6]; the floats within 4 ulp of k*pi/2 for k from -64 to 64; and, with either sign, 1e22, 1e100, 1e300, `f64::MAX`; 200 uniform values in [1e15, 1e308] and 200 log-uniform values over [1e7, 1e308]. For `atan2`: every pair of `±0`, `±1`, `±inf` and NaN, each of those with `±2`, `±0.5`, `±1e300` and `±1e-300` in either order, `--per-fn` / 2 uniform pairs in [-10, 10] and `--per-fn` / 4 pairs of uniform bits.

### Regenerating

```sh
python3 -I tools/figure/math_vectors.py
FIGURE_MATH_UPDATE=1 cargo test -p figure-base --test determinism
cargo test -p figure-base --test determinism
```

The tool writes the oracle and the keys of the pinned file. A pinned row whose key was already in the file keeps its `ours`; a new row is `pending` until `FIGURE_MATH_UPDATE=1` fills it, and the test fails on `pending`. Rewriting the pinned file after a change to any `math` function is a change of results: bump `math::MATH_VERSION` first, and review the difference.

`FIGURE_SAMPLE=N` checks every N-th row of each file only, and prints `checked K of M math rows` on standard error.

## The format vectors

`format.tsv` tests `figure_base::format::sprintf`. It is tab-separated, with `#` comment lines at the top, and one row per case:

| Column | Meaning |
| --- | --- |
| `id` | the group and a count: `grid.N`, `nan.N`, `random.N`, `int.N`, `str.N` or `mixed.N` |
| `format` | the format string |
| `expected` | C99's output |
| then one per argument | `n:` and the 16 lowercase hex digits of a number's bits, or `s:` and a string |

Text fields escape `\` as `\\`, a tab as `\t`, a line feed as `\n`, and every other control character, U+0000 to U+001F and U+007F to U+009F, as `\xHH`. Only successful cases are here; the errors are `format.rs`'s unit tests.

`tools/figure/format_vectors.py` writes it, `--seed` 20261109 by default, with Python's `%` operator as the oracle:

- `grid`: every combination of the flags none, `-`, `+`, space, `#`, `0`, `+0` and `-#`, the widths none, 1, 8 and 64, and the precisions none, `.`, 0, 1, 3, 17 and 64, for `f`, `e` and `g`, over 0, -0, ±1, 0.5, 0.125, 2.5, 1e-5, 1e-4, 9.9999995, 999999.5, 1e15, 1e16, 1e21, 1e22, 1e100, 1e308, the least subnormal, the least normal, ±π, ±inf and NaN;
- `nan`: the same grid over three NaNs with other bits: the sign bit set (`fff8000000000000`), a payload (`7ff0000000000001`), and both (`fff0000000000001`); each prints as `nan`, never with a `-`;
- `random`: 2,000 formats drawn from that grammar (any width and precision up to 64), each with a value of uniform bits;
- `int`: `d` and `i` over the same grid, over integers and fractions below 2^53, and ±1e20 and 1e300;
- `str`: `s` over the same grid, over ASCII and multibyte strings;
- `mixed`: formats with literal text and two or three conversions, with drawn values.

Where Python and C99 disagree, the row follows C99; the script lists the rules (`C99_FIXES`) and the header counts the rows they changed. `--check-printf` also runs `/usr/bin/printf` (glibc, with hex-float arguments) on every row it can express, and fails on a difference. glibc itself departs from C99 in one place, `%#g` of a value that rounds up to a power of ten (`1.e+06` for 999999.5, where C99 gives `1.00000e+06`); those rows stay C99 and are counted apart, and glibc's text must then be exactly `1.e+06` in the row's field. printf must also exit 0 and print one line per row of a batched call. Our `%s` width and precision count chars, as Python's do, where C counts bytes.

`FIGURE_SAMPLE=N` checks every N-th row only, and `format_vectors_match` prints `checked K of M format rows` on standard error.

```sh
python3 -I tools/figure/format_vectors.py --check-printf
cargo test -p figure-base --test determinism format_vectors_match
```
