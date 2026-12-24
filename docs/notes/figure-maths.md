# figure-base maths and formats (stage B1)

Stage B1 gave figure-base the maths and the formats that grap-svg needs: `math`, `rand` and `format`. The gate was run on 9 November 2026, on branch `figure-maths`, on x86-64 Linux with 8 cores. Every result below is from that day, unless it says otherwise. The gate found no defect.

## What was built

- `figure_base::math`: `floor`, `ceil`, `trunc`, `sqrt`, `exp`, `ln`, `log10`, `pow`, `sin`, `cos` and `atan2`, and `MATH_VERSION` (1). They give equal bits on every platform. Changing the output of any of them bumps `MATH_VERSION`.
- `figure_base::rand`: `SplitMix64` and `PRNG_VERSION` (1). Changing the stream bumps `PRNG_VERSION`. Seeding rules (what `srand(x)` means) stay in grap-svg.
- `figure_base::format`: `sprintf`, with `%d %i %s %% %f %e %g`, flags, width and precision, by C99. Width and precision above 64 are errors.

## Provenance of the port

The maths is ported from rust-lang/libm 0.2.16, which derives from musl and fdlibm. Only the generic paths are taken. There is no target `cfg`, no `core::arch` and no `mul_add`, so no platform can fuse a multiply and an add.

| Our file | libm file |
| --- | --- |
| `floor.rs` (`floor`, `ceil`, `trunc`) | `generic/{floor,ceil,trunc}.rs`, written out for f64 |
| `sqrt.rs` | `generic/sqrt.rs`, the bitwise version: integer Goldschmidt, no hardware `sqrt` |
| `exp.rs`, `log.rs`, `log10.rs`, `pow.rs` | the same names |
| `scalbn.rs` (private) | `generic/scalbn.rs` for f64 |
| `sin.rs`, `cos.rs`, `atan2.rs`, `atan.rs` (private) | the same names |
| `k_sin.rs`, `k_cos.rs`, `rem_pio2.rs`, `rem_pio2_large.rs` (private) | the same names |

What was changed from libm's text:

- The x87 `select_implementation!` blocks and `no_panic` attributes are dropped.
- `i!` is plain indexing, `div!` is `/`, and `fabs` is `f64::abs`.
- The `force_eval!` lines, which only raise floating-point flags, are comments.
- Only the 64-bit `IPIO2` table is kept in `rem_pio2_large.rs`.
- The doc comments are ours: each gives the origin, the accuracy against glibc and the special values.

Each file keeps its origin line and its Sun Microsystems notice verbatim. `figure-base/LICENSE-libm` holds libm's MIT text, the musl copyright notice and both fdlibm notices (1993 and 2004). libm 0.2.16 ships no separate musl COPYRIGHT file, so the musl text is the one in its `LICENSE.txt`. The README's Licence section names the file.

`SplitMix64` is Vigna's algorithm. The known answers in `prng_known_answers` were computed from it in Python, not recalled.

## Accuracy against glibc

The oracle is `corpus/figure/math-oracle.tsv`: 26,204 rows from Python 3.12.3 on glibc 2.39. `floor`, `ceil`, `trunc` and `sqrt` are exact operations, and must equal glibc bit for bit. The others must be within 1 ulp, counted along the ordered floats.

| Function | Rows at 0 ulp | Rows at 1 ulp | Over 1 ulp |
| --- | ---: | ---: | ---: |
| `floor`, `ceil`, `trunc`, `sqrt` | all (8,929 rows together) | 0 | 0 |
| `exp` | 1,806 | 110 | 0 |
| `ln` | 1,563 | 24 | 0 |
| `log10` | 1,581 | 42 | 0 |
| `pow` | 2,064 | 157 | 0 |
| `sin` | 4,075 | 73 | 0 |
| `cos` | 4,069 | 79 | 0 |
| `atan2` | 1,467 | 165 | 0 |

So the maximum is 1 ulp for each of the seven, and 650 rows are at 1 ulp. `sin` and `cos` hold at 1 ulp on huge arguments too, including 200 log-uniform values between 1e7 and 1e308, where the argument reduction walks its table. `pow(10, n)` is exactly 10^n and `log10(10^n)` is exactly n for n from 0 to 22.

Values libm and glibc differ on are rounded differently in the last place, not wrong. The 1 ulp bound is the library's promise. What the library promises across platforms is stronger: the bits do not change. `corpus/figure/math-pinned.tsv` (28,649 rows) pins our own bits, those of inputs Python refuses included, and every NaN is written `nan` because Rust and Miri do not fix a NaN's bits. A change to any bit needs a `MATH_VERSION` bump.

## Where we depart from Python and from glibc

`corpus/figure/format.tsv` has 40,272 rows. Python's `%` is the oracle, because it runs on every host. Python is not C99 in three ways, so 2,305 rows are fixed to C99 (`tools/figure/format_vectors.py` lists them in `C99_FIXES`):

1. With a precision, C99 ignores the `0` flag for `%d`. Python does not: `'%08.3d' % 7` is `00000007` in Python and `     007` in C.
2. `%.0d` of 0 has no digits in C99. Python prints `0`, and `+0` for `%+.0d`.
3. Python zero-pads `inf` and `nan`: `'%05f' % inf` is `00inf`. C99 pads them with spaces: `  inf`. They never take `0` padding, and a NaN never takes a `-`.

`python3 -I tools/figure/format_vectors.py --check-printf` runs `/usr/bin/printf` on every row it can express, as a second opinion on the fixes. It agrees on 37,972 rows, and differs on none. Eight more are a glibc defect:

- glibc prints `%#g` of 999999.5 (precision 6) as `1.e+06`. C99 says `1.00000e+06`. That is what Python gives and what we give. A compiled C program shows the same defect, so it is not `printf(1)` alone. The check pins the eight rows by their exact text, and any other difference is a failure.

The check leaves out what it cannot compare. `#` with `d`, `i` or `s`, and `0` with `s`, are undefined in C, and we ignore them. A non-ASCII `%s` counts bytes in C and characters in our format. `%d` beyond 2^63 is out of range for `printf(1)`. The four conversions the book needs are all inside what is compared.

The digits come from Rust's `core::fmt`, which is exact. It matched the oracle on every row, so no decimal conversion of our own was needed.

Where grap-svg's specification (§3.4) is silent or differs, the decisions are in design §8.

## Miri

`python3 -I tools/check_platforms.py --sample 50` ran from 03:30 to about 04:48 (4,674 s in all), with nothing else running. Each target ran the two eqn-svg snapshot tests as one suite and the three figure-base determinism tests as another, under `cargo +nightly miri test`. Of the 1,088 snapshot cases it checked 22, and of the 95,125 figure-base rows (math oracle and pinned, and format) it checked 1,904, one in 50.

| Target | What it stands for | Result | Total | Snapshots | Determinism |
| --- | --- | --- | ---: | ---: | ---: |
| `i686-unknown-linux-gnu` | 32-bit `usize`, SSE2 floats | pass | 962 s | 473 s | 489 s |
| `arm-unknown-linux-gnueabi` | 32-bit ARM, soft-float ABI | pass | 966 s | 478 s | 488 s |
| `s390x-unknown-linux-gnu` | big-endian | pass | 953 s | 467 s | 485 s |
| `aarch64-apple-darwin` | macOS on Apple silicon | pass | 895 s | 468 s | 427 s |
| `x86_64-pc-windows-gnu` | Windows | pass | 899 s | 468 s | 431 s |

Times are as measured, rounded to whole seconds, so a total can differ by 1 s from the sum of its rounded parts. 5 passed, 0 failed, 0 skipped. So the maths, the generator and the formatter give the oracle's results and the pinned bits on every target, at this sample. The tasks' own runs at `--sample 200` also passed: Task 3 (maths and generator only) on 5 of 5 targets in 43 min 34 s, and Task 5 (with the format vectors) on 5 of 5 in 55 min 52 s, 468 of 93,109 rows on each. After the last fix round, i686 passed again at `--sample 200` in 11 min 56 s.

## Fuzzing

The target `figure_format` (`fuzz/fuzz_targets/figure_format.rs`) ran for 10 minutes: `cargo +nightly fuzz run figure_format target/b1-fuzz/figure_format -- -max_total_time=600 -rss_limit_mb=1024 -timeout=10`. It made 40,317,052 runs and ended with exit 0 (cov 434, ft 1312, corpus 408, peak RSS 529 MB). No crash, timeout or out-of-memory artifact was written.

For each input it checks that `sprintf` returns, gives the same result when run twice, keeps its error spans on character boundaries inside the format, and keeps its output within the bound of `format.len() + count('%') * (464 + string lengths)`. It was seeded with `fuzz/seed.py`: one seed for each distinct format in `format.tsv`, 2,522 in all. It was not run for the hour that the A6 targets got, and it was added to the hour loop of `fuzz/README.md`. The run was not repeated after the fix round, which changed no fuzz code and only added NaN rows built from existing formats.

## The B1 gate

| Check | Result |
| --- | --- |
| `cargo test --workspace` | 424 passed, 0 failed, 0 ignored, over 24 test runs (doctests included), in about 2 min 20 s |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p figure-base --no-deps` | clean |
| `python3 -I tools/figure/test_figure_tools.py` | 8 tests OK |
| `python3 -I tools/test_check_platforms.py` | 19 tests OK |
| `python3 -I tools/fonts/test_fonts.py` | 12 tests OK |
| `python3 -I tools/sicm/test_tools.py`, `test_mathml_norm.py`, `test_chapter_tools.py` | 50, 19 and 101 tests, all OK |
| `PROPTEST_CASES=20000 cargo test --release -p figure-base --test properties` | 4 passed, 0 failed, 15 s |
| `python3 -I tools/check_platforms.py --sample 50` | 5 passed, 0 failed, 0 skipped (see Miri) |
| `cargo test -p eqn-svg --test snapshots`, no sample | 4 passed, all 1,088 cases: `corpus/sicm/snapshots.tsv` is unchanged, as B1 touches nothing eqn-svg renders |

The Python suites run as `python3 -I FILE`. The `-m unittest PATH` form cannot import the file under `-I`, because `-I` drops the current directory from the path (as in A6's gate).

## What is not covered

- **Real FPUs.** Miri emulates IEEE operations. It cannot see a difference in hardware, such as a fused multiply-add. The port has no `mul_add` and no `core::arch`, so none is used by us; but nothing has run on a real i686, ARM, s390x, Apple-silicon or Windows machine. Only x86-64 Linux has run the tests natively.
- **x87.** On a target that evaluates in extended precision, a double operation can round twice. Rust's `i686-unknown-linux-gnu` target uses SSE2 for floating point, not x87. This was confirmed: `rustc --print cfg --target i686-unknown-linux-gnu | grep sse2` prints `target_feature="sse2"`. The Miri run on that target therefore stands for the common 32-bit case. A custom target without SSE2 (`i586`) is not covered.
- **Other libms.** The oracle is glibc 2.39 only. Since our maths is our own port, another libc cannot change our bits. It could only differ from the oracle, and that does not matter at run time.
- **The sample.** The Miri runs check one row in 50 or 200, not every row. The native tests check them all.
- **Fuzzing the maths.** `math` and `rand` have no fuzz target. They have no parser and no untrusted structure: every `f64` is a valid input, and the vectors include the edges.
