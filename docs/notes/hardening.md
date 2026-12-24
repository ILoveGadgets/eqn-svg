# Hardening (stage A6): the gate

The A6 release gate was run on 8 November 2026, on branch `hardening` at b8086b3 plus the regression test 61343a2. The host was x86-64 Linux with 8 cores. Every result below is from that day. The gate found no library defect, so no output changed and `corpus/sicm/snapshots.tsv` is untouched.

Before the gate, the stage fixed four span defects in the library, each with a regression test, and none changed a corpus output: a reserved sequence located at its `:` alone (`a_colon_may_not_touch_a_brace`, `tests/lex.rs`), an unclosed `||` at its first bar (`errors_point_at_the_bracket`, `tests/parse.rs`), a bad name with digits glued on at the digits (`a_bad_name_is_located_over_all_of_it`, `tests/defs.rs`), and a statement cut short by its line located over the newline rather than where it starts (3f4b490, `a_statement_cut_short_by_its_line_is_refused_at_the_line_end`, `tests/defs.rs`). It also fixed one lexer defect, a reserved sequence that held half a token (b5200a2, `a_reserved_sequence_holds_no_token`, `tests/lex.rs`). `snapshots.md` tells how the first three were found.

There is no C API: the owner dropped `eqn-svg-capi` on 6 November 2026 (design §8).

## Fuzzing: an hour per entry point

The eight targets of `fuzz/README.md` ran for `-max_total_time=3600` each, at most four at once. Each was seeded with `python3 -I fuzz/seed.py`, which kept the corpora grown in Task 4 and added the seeds. Each ran with `-dict=fuzz/eqn.dict` (177 words). The ruled settings were `-rss_limit_mb=1024 -timeout=10`. Two targets could not pass under them, though neither had a library defect, so `eqn_pipeline` and `eqn_limits` ran their final hours with `-rss_limit_mb=2048 -timeout=60` and `ASAN_OPTIONS=quarantine_size_mb=32`. The findings below explain why.

| Target | Passing hour | Runs | exec/s | Coverage (cov / ft) | Corpus at start → end | Peak RSS | Result |
| --- | --- | ---: | ---: | --- | --- | ---: | --- |
| `eqn_pipeline` | 21:46–22:46 (3rd run) | 232,196 | 64 | 7,602 / 32,460 | 8,973 files → 3,499 units (486 KB) | 1,142 MB | Done, exit 0 |
| `eqn_limits` | 21:47–22:47 (3rd run) | 295,263 | 81 | 7,771 / 42,283 | 10,549 files → 4,253 units (594 KB) | 1,036 MB | Done, exit 0 |
| `eqn_defs` | 19:46–20:46 | 266,427 | 73 | 7,004 / 26,531 | 1,213 → 2,655 (438 KB) | 515 MB | Done, exit 0 |
| `eqn_highlight` | 19:46–20:46 | 59,930,907 | 16,642 | 542 / 2,744 | 2,599 → 857 (144 KB) | 466 MB | Done, exit 0 |
| `eqn_lex` | 20:46–21:46 | 33,731,173 | 9,367 | 902 / 5,000 | 2,778 → 1,150 (137 KB) | 134 MB | Done, exit 0 |
| `eqn_terminal` | 20:46–21:46 | 81,363,198 | 22,594 | 263 / 1,254 | 1,211 → 301 (36 KB) | 135 MB | Done, exit 0 |
| `figure_svg` | 20:56–21:56 | 4,273,716 | 1,186 | 1,228 / 5,458 | 1,820 → 823 (416 KB) | 156 MB | Done, exit 0 |
| `figure_text` | 21:16–22:16 | 71,317,291 | 19,804 | 414 / 1,676 | 1,213 → 326 (20 KB) | 128 MB | Done, exit 0 |

The start count is the files libFuzzer read. At load it keeps only the files that add a feature, so most of the drop happens there. The end count is the units in its corpus in memory when the run stopped. libFuzzer does not merge at the end of a run. Fuzzing ran from 19:46 to 22:47. The six other targets ran under the ruled settings: `eqn_defs` and `eqn_highlight` with ASan's defaults, and `eqn_lex`, `eqn_terminal`, `figure_svg` and `figure_text` with the 32 MB quarantine as well. No target wrote a crash, timeout or OOM in its passing hour. `eqn_pipeline` wrote one `slow-unit` file, the 11 s input of finding 3, now in its corpus, which is under the 60 s timeout. No LeakSanitizer report appeared in any run.

**Parse-Ok share** (`EQN_FUZZ_STATS=1`, `eqn_pipeline`). Over the passing hour, the window of inputs 65,536 to 131,072 parsed `Ok` at 29.5% (32,768 to 65,536: 29.5%; cumulative 32.1% at 131,072). The run ended at 232,196 inputs, before the next power of two. In the first run, which reached 262,144 inputs, the last window (131,072 to 262,144) was 30.0%. Both are above the 20% floor, and a little above the 25–28% that Task 4's trend predicted.

### Findings and what was done

There were four, none of them a library defect.

1. **`eqn_limits`, run 1: OOM at 33 minutes** (19:46–20:19, 1,049 MB against 1,024). Its input, run alone, took 7 ms and peaked at 42 MB. The process had crept to 1,013 MB before it. Replaying the whole corpus once (7,649 inputs, the same coverage) took 659 MB with ASan's default 256 MB quarantine, 294 MB with a 32 MB quarantine, and 194 MB with none. So most of the creep is ASan holding freed memory. The rest is not explained: with the 32 MB quarantine the passing hours still peaked at 1,036 and 1,142 MB, though no single input took more than about 154 MB, and the in-memory corpus and the allocator's fragmentation may account for it. It is not a leak in the library, which has no `Rc`, no global state and no `mem::forget` outside one test. The hour restarted with `ASAN_OPTIONS=quarantine_size_mb=32`, which still catches a recent use-after-free. `-malloc_limit_mb` defaults to the RSS limit, so at 1,024 MB a single input that asks for more still fails. The passing hours ran at 2,048 MB, so there one input could allocate up to 2 GB unflagged; `-malloc_limit_mb=1024` would have kept the old bound.
2. **`eqn_pipeline`, run 1: OOM at 35 minutes** (19:46–20:21, 1,084 MB). The same creep. Its input alone took 93 ms and peaked at 57 MB. The hour restarted as for 1.
3. **`eqn_pipeline`, run 2: timeout at 32 minutes** (20:24–20:56). The timed-out input, 355 bytes, came from a 352-byte parent that libFuzzer had reported as an 11-second slow unit. The parent is a definition that uses its parameter about a dozen times, applied three deep: `f(f(f(a000…-0000000)))`. Under the default limits it expands to 9.4 MB of SVG, 1.2 MB of MathML and 0.5 MB of LaTeX. That is allowed, and the work is bounded: with a longer argument the expansion meets `limit.output`, and then `limit.tokens` (100,000 tokens).
   - **Native release.** `eqnsvg --svg` takes 0.11 s on it, and 0.39 s on the largest argument that still passes `limit.tokens`, where `limit.output` refuses the SVG. `check_all`, which runs every entry point twice and checks every output, takes 0.8 s on the found input and grows linearly.
   - **The instrumented ASan build.** One pass of the library takes 4.5 s (`render_svg_with` 2.4 s) and `check_all` 11.7 s. On the largest passing argument, a single pass takes 12 s and `check_all` 30 s.
   - **So no `-timeout=10` can hold.** The time is the instrumentation, about 18 times slower, multiplied by the checker's double run. It is not a hang. The regression test `a_nested_definition_expands_within_the_limits` (`eqn-svg/tests/properties.rs`, 61343a2) holds `check_all` to the found input as a Rust literal. It also holds a longer argument to `limit.output` and then `limit.tokens`. The input was not minimised with `tmin`: for a timeout, `tmin` keeps an input that is still slow, and a smaller expansion no longer shows the finding. The hour restarted with `-timeout=60`, twice the measured worst case.
4. **`eqn_limits`, run 2: OOM at 52 minutes** (20:24–21:16, 1,026 MB, with the 32 MB quarantine). Its input is another large expansion: alone it took 6.3 s and peaked at 154 MB. So 1,024 MB is too little for these two targets over an hour even with the smaller quarantine. The third runs used 2,048 MB, the figure the brief and `fuzz/README.md` give, and peaked at 1,142 and 1,036 MB.

The fuzz logs, the artifacts, `times.txt` and the outputs of the tests and tools are kept, untracked, under `target/a6-gate/`. The instrumented timings and the replay RSS figures in findings 1, 3 and 4 were measured by hand and have no log there, and nor has the `check_latex.py --generated 2000 --singly` run below (a reviewer re-ran it with the same result).

## Property tests at 20,000 cases

| Command | Result | Time |
| --- | --- | ---: |
| `PROPTEST_CASES=20000 cargo test --release -p eqn-svg --test properties` | 9 passed, 0 failed | 201 s (22:48–22:52) |
| `PROPTEST_CASES=20000 cargo test --release -p figure-base --test properties` | 3 passed, 0 failed | 16 s (22:52) |

No failure was saved to `proptest-regressions/`.

## Other platforms under Miri

`python3 -I tools/check_platforms.py --sample 50` ran from 22:52 to 23:36 (2,607 s), with nothing else running. The default is `--sample 200`; the gate's ruling was 50. Each target ran both snapshot tests, `corpus_snapshots_match` and `diagnostics_match`, under `cargo +nightly miri test`, and each checked every 50th corpus case, 22 of the 1,088.

| Target | What it stands for | Result | Time |
| --- | --- | --- | ---: |
| `i686-unknown-linux-gnu` | 32-bit `usize` | pass, 22 of 1088 | 519 s |
| `arm-unknown-linux-gnueabi` | 32-bit ARM, soft-float ABI | pass, 22 of 1088 | 533 s |
| `s390x-unknown-linux-gnu` | big-endian | pass, 22 of 1088 | 525 s |
| `aarch64-apple-darwin` | macOS on Apple silicon | pass, 22 of 1088 | 526 s |
| `x86_64-pc-windows-gnu` | Windows | pass, 22 of 1088 | 505 s |

5 passed, 0 failed, 0 skipped. Every sampled output had the digest in `snapshots.tsv`, so no case differed by word size, byte order or target `cfg`.

### What Miri does not cover

Miri runs the snapshot test as each target sees it: the width of `usize`, the byte order, and `cfg(target_*)`. It does not cover these (`snapshots.md`):

- **Hardware floating point.** Miri emulates IEEE operations, so it cannot see a difference from a particular FPU, fused multiply-add or x87 extended precision. i686 is the target where x87 would matter. The soft-float ABI of `arm-unknown-linux-gnueabi` is a calling convention, not arithmetic.
- **The real OS.** Miri's shims stand in for file reads on Windows and macOS, and the test only reads the corpus.
- **Speed and memory** on the real platform.
- **The sample.** Each target checked only every 50th case, not all 1,088.
- **The rest of the suite.** Miri ran only the two snapshot tests, not the property tests, the CLI or the fuzz targets.

### Platforms still unchecked on real hardware

Only x86-64 Linux has run the tests natively. Not one of the five Miri targets has run on real hardware: i686 Linux, 32-bit ARM Linux (`arm-unknown-linux-gnueabi`), big-endian s390x Linux, Apple-silicon macOS (`aarch64-apple-darwin`) and Windows (`x86_64-pc-windows-gnu`). Nor have 64-bit ARM Linux, Windows with MSVC, or WebAssembly. SVG has been viewed only in Firefox on Linux. Windows and macOS have never shown it, with or without the chosen font (carry-over).

## The rest of the gate

| Check | Result | Time |
| --- | --- | ---: |
| `python3 -I tools/sicm/check_latex.py --compile --generated 2000 --singly` | 2000 cases checked, 0 findings (2,047 overfull boxes, reported, not findings) | 66 s (22:47–22:48) |
| `cargo test --workspace` | 406 passed, 0 failed, 0 ignored, over 23 test runs (doctests included) | about 3 min |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean | |
| `cargo fmt --all --check` | clean | |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | clean | |
| Python tests: `test_tools.py`, `test_mathml_norm.py`, `test_chapter_tools.py`, `test_check_platforms.py`, `test_fonts.py` | 50, 19, 101, 13 and 12 tests, all OK | |
| `render_corpus.py` | 1088 cases, 1088 ok, 0 failed | 6 s |
| `check_corpus.py` | `no-oracle=684, ok=384, overridden=20`, unchanged | 2 s |
| `check_latex.py --compile --sample corpus/sicm/sicm-ch5-latex-sample.jsonl` | 1088 cases checked, 0 findings | 4 s |
| `check_chapter.py corpus/sicm/sicm-ch5.bccb` | 0 findings | |
| `check_prose.py corpus/sicm/sicm-ch5.bccb` | 0 findings | |
| `bccb check corpus/sicm/sicm-ch5.bccb` (Lamina's release build, read-only) | 0 errors, 7 warnings (W0108), 7 hints (H0101), as at A5 | |

The cargo and tool checks ran between 21:17 and 21:30, alongside the light fuzz targets. The tree held only the docs after that, so they stand for the final commit.

## What the gate leaves

- **The two pipeline targets need wider settings than the other six:** `-timeout=60`, `-rss_limit_mb=2048` and `ASAN_OPTIONS=quarantine_size_mb=32`. `fuzz/README.md` says so. A cheaper checker would not avoid this, because a single instrumented pass of the library at the token limit already takes 12 s.
- **The new regression test is slow.** It takes 15 s in a debug `cargo test`, because it checks 9.4 MB of output twice.
- `eqn_pipeline`'s exec/s fell from 110–125 in its first two runs to 64 in its third. The corpus now holds more of the large expansions, and the 60 s timeout lets them run.
