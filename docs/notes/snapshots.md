# Conformance snapshots and the diagnostics corpus

The SICM corpus and its manifest, `corpus/sicm/` below, are in the `sicm-eqn-corpus` repository, which the tests read from beside this one (see the README). The grap corpus's snapshots are described in the `grap-svg` repository's `docs/notes/snapshots.md`.

Two files pin what eqn-svg writes. The test `eqn-svg/tests/snapshots.rs` checks both. It reads every file relative to `CARGO_MANIFEST_DIR`, so it runs the same under `cargo test` and under Miri.

| File | Pins | Test |
|---|---|---|
| `corpus/sicm/snapshots.tsv` | the bytes of every corpus case in every output | `corpus_snapshots_match`, `stale_manifest_is_readable` |
| `corpus/eqn/diagnostics.jsonl` | the code, origin and span of every refusal | `diagnostics_match`, `every_reachable_code_has_a_case` |

Both files are corpus data, outside the crates. The manifest is derived from the SICM corpus, so it is under CC BY-NC-SA 3.0, as the corpus is.

## What the manifest pins

There is one row per case and output, `id<TAB>mode<TAB>bytes<TAB>sha256hex`, in corpus order and then by mode. The modes are `latex`, `mathml`, `svg` and `text`. `bytes` is the output's length, and the digest is the SHA-256 of its exact bytes. Lines starting `#` are comments. The first records `METRICS_VERSION` and the command that writes the file.

Each of the 1088 cases is rendered as `tools/sicm/render_corpus.py` renders it:

- the package defs `corpus/sicm/mechanics.defs` are compiled as `eqnsvg --defs` compiles them, as one document layer with `Origin(1)`;
- `Style::Display` is used for `kind == "display"`, and `Style::Inline` otherwise;
- the options are the defaults: `SvgOptions::default()`, `LatexOptions::default()` and `Limits::default()`.

Each output is what `eqnsvg --svg`, `--mathml`, `--text` or `--latex` prints, without its final newline. Like `eqnsvg`, the test bounds MathML, text and LaTeX by `max_output_bytes`. Twenty cases were checked against `eqnsvg` itself, in all four modes, when the manifest was first written.

A case whose render fails gets a single row with mode `error`. That covers a failed parse or any one output that fails. The row digests the diagnostics of the first failure in mode order, one `code start end` line each. No corpus case fails today.

So the manifest pins:

- the layout and serialisation of every case;
- the MathML, text and LaTeX writers;
- the built-in metrics.

Bumping `METRICS_VERSION` means a metric changed, so every `svg` row is expected to change. The test also fails when the version recorded in the manifest is not the library's.

### Environment

- `EQN_SNAPSHOT_UPDATE=1` rewrites the manifest from a fresh render, and passes. It refuses to run with a sample, and any value other than `1` is an error.
- `EQN_SNAPSHOT_SAMPLE=N` checks only every N-th case, starting with the first, and prints how many cases it checked, on standard error. A passing test's output is captured, so pass `-- --nocapture` to see it. Rows for the other cases are ignored, and are not even parsed. `tools/check_platforms.py` uses it under Miri.

### A mismatch

The test lists at most 20 rows. Each gives the id, the mode, the old and new lengths, and one of these:

- **When the old output is kept**, the first line of the new output that differs from the old one, shown from just before the first byte that differs.
- **When it is not kept**, the first 200 bytes of the new output.

Every excerpt is cleaned through `eqn_svg::terminal`.

Outputs are kept by digest under `target/tmp/snapshot-outputs/`. Every run outside Miri adds the outputs it renders, each written to a temporary name and renamed. A stored file is used only if its bytes have the digest it is named by. So after one run on a clean tree, a later mismatch can show its first differing line. The store is scratch: it is never committed, and deleting it only loses those excerpts.

The ids that changed go to `target/tmp/snapshot-changed-ids.txt`, each once, one per line, in corpus order. A passing run deletes the file.

## Updating after an intentional change

1. Run `cargo test -p eqn-svg --test snapshots corpus_snapshots_match` and read the list.
2. Review the changed cases by eye before accepting them. Pass the changed-ids file, or a sample from `sample_layout.py`, to the review pages with `--ids`:

   ```sh
   python3 -I tools/sicm/compare_page.py --ids target/tmp/snapshot-changed-ids.txt -o /tmp/changed.html
   ```

   A change that touches many cases, such as a metrics change, is reviewed through `sample_layout.py`'s sample instead of the whole list.
3. Rewrite the manifest:

   ```sh
   EQN_SNAPSHOT_UPDATE=1 cargo test -p eqn-svg --test snapshots
   ```

4. Commit the manifest with the change that caused it, and name the changed ids in the commit or report. The manifest must pass on every commit.

## Other targets, under Miri

A platform passes when its digests equal the committed ones, so adding one means running the same test there. It never needs a new file. `tools/check_platforms.py` does it for the default targets:

```sh
python3 -I tools/check_platforms.py [--sample N] [--target T]... [--json]
```

For each target it runs `cargo +nightly miri test -p eqn-svg --target T --test snapshots -- --nocapture corpus_snapshots_match diagnostics_match`, with `MIRIFLAGS=-Zmiri-disable-isolation` (the test reads the corpus) and `EQN_SNAPSHOT_SAMPLE=N`.

It runs three more suites on each target. The second is figure-base's determinism suite: `cargo +nightly miri test -p figure-base --target T --test determinism -- --nocapture math_vectors_match prng_known_answers format_vectors_match`. `math_vectors_match` checks the maths functions against the vectors in `corpus/figure/`, `prng_known_answers` checks the SplitMix64 stream against Vigna's reference values, and `format_vectors_match` checks `sprintf` against the format vectors.

The third and fourth are grap-svg's (B5): `cargo +nightly miri test -p grap-svg --target T --test corpus_library -- --nocapture library_snapshots_match`, the grap corpus through the library (see "The grap corpus" below), and `--test diagnostics -- --nocapture each_case_fires each_option_case_fires`, which call the library, not the binary. `deep_nesting_is_limit_depth` is left out. Under `cfg(miri)` `each_case_fires` skips its three cases that run to a default limit of 100,000 or more, `limit.items`, `limit.steps` and `limit.tokens` (`MIRI_SKIPS` in `tests/diagnostics.rs`); they still run natively. On i686, with them, the suite ran 2,899 s and then failed: the million steps of `limit.steps` ran Miri out of 32-bit address space (`resource exhaustion: there are no more free addresses`, in a temporary `Vec` of `eval`), because Miri does not reuse freed addresses dependably. That is Miri's, not the library's: each step's memory is freed. Without them, the suite took 125 s, at a peak of 225 MiB. On `x86_64-pc-windows-gnu`, `library_snapshots_match` skips, and counts, a case that reads a named copy (`copy "FILE"`; `bar-stacked` in the sample of 50): Miri's Windows shim does not support the `symlink_metadata` that the binary's named-copy walk calls on each component (`CreateFileW` with `FILE_FLAG_OPEN_REPARSE_POINT` and not `CREATE_NEW`), and stopped the suite there at the B5 gate. The test answers a named copy with none under `cfg(all(miri, windows))` and skips the case that asked for one; the other four targets read it.

The B5 smoke run, `--sample 50 --target i686-unknown-linux-gnu`, on the 8-core host: eqn-svg's snapshots 510 s (22 of 1,088 cases), figure-base's determinism 592 s (1,904 of 95,125 rows), grap-svg's library corpus 53 s (4 of 158 cases, one of them reading a named copy), all passing; the diagnostics suite as above. The peak resident set of any one child was under 1 GiB.

Each suite runs in its own `systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0`, under `timeout -k 10` of the per-suite limit (an hour by default; `--timeout` is hidden). The machine has no swap, and the cap is per suite, so the suites of one target run one after another, and two runs of the tool must not overlap.

`--sample N` sets `FIGURE_SAMPLE` and `GRAP_SNAPSHOT_SAMPLE` as well as `EQN_SNAPSHOT_SAMPLE`, so the maths and format tests check every N-th row and print "checked K of M math rows" and "checked K of M format rows"; a suite's rows are the sum of its lines. The suites run one after another, and none is run after one that does not pass. A target passes only if every suite passes, each with all its tests passed (`test result: ok. 2 passed` for the eqn snapshots and the grap diagnostics, `3 passed` for figure-base, `1 passed` for the grap corpus) and, when sampled, exactly one "checked" line per sampled test ("cases" for the eqn snapshots and the grap corpus; "math rows" and "format rows" for figure-base; none for the grap diagnostics, which are never sampled), each with K of at least 1, so a test that ran nothing, or stopped saying what it checked, is a failure. A skip in any suite makes the target skipped, and a failure names the suite. With `--json`, each target has a `suites` list with the same fields per suite.

The result per target is `pass`, `fail` or `skipped: <reason>`. A skip is shown and never counts as a pass. The tool exits 0 only if no target failed and at least one ran, 1 on a failure or when no target ran, and 2 on a usage error. A skip is read from Miri's own message, such as "unsupported operation". That message would also hide a library change that starts using a shim Miri lacks, so a new skip on a target that passed before needs a look, not an accepting nod.

Times, on the 8-core host, for the five targets:

- At `--sample 200` with the determinism suite's maths and generator only, the run took 43 min 34 s: 485 to 556 s per target, of which 164 to 207 s is the determinism suite (276 of 54,853 math rows checked). All five passed.
- With `format_vectors_match` added (Task 5 of B1), `--sample 200` took 55 min 52 s, partly alongside a 10-minute fuzz run: 629 to 733 s per target, of which 328 to 429 s is the determinism suite (468 of 93,109 rows: 276 math, 192 format). All five passed.
- At `--sample 50` with both suites, the run took 4,674 s in all (the table below).

One-time setup: `rustup component add miri rust-src --toolchain nightly`, then `cargo +nightly miri setup --target T` per target.

### Targets, sample and time

The first table is the snapshot suite alone, at `--sample 200`. The second is both suites at `--sample 50`, from `docs/notes/figure-maths.md`.

| Target | Why | Result | Wall time |
|---|---|---|---|
| `i686-unknown-linux-gnu` | 32-bit `usize` | pass | 339 s |
| `arm-unknown-linux-gnueabi` | 32-bit, soft-float ABI | pass | 351 s |
| `s390x-unknown-linux-gnu` | big-endian, 64-bit | pass | 357 s |
| `aarch64-apple-darwin` | macOS target cfg | pass | 336 s |
| `x86_64-pc-windows-gnu` | Windows target cfg | pass | 307 s |

Both suites, at `--sample 50`:

| Target | Result | Total | Snapshots | Determinism |
|---|---|---:|---:|---:|
| `i686-unknown-linux-gnu` | pass | 962 s | 473 s | 489 s |
| `arm-unknown-linux-gnueabi` | pass | 966 s | 478 s | 488 s |
| `s390x-unknown-linux-gnu` | pass | 953 s | 467 s | 485 s |
| `aarch64-apple-darwin` | pass | 895 s | 468 s | 427 s |
| `x86_64-pc-windows-gnu` | pass | 899 s | 468 s | 431 s |

The sample 50 run checked 22 of 1,088 snapshot cases and 1,904 of 95,125 figure-base rows. Times are as measured, rounded to whole seconds, so a total can differ by 1 s from the sum of its rounded parts.

The default is `--sample 200`: every 200th case, 6 of 1088, in all four outputs, so 24 digests per target (plus `diagnostics_match`, which is never sampled). The snapshot suite alone took about 28 minutes on the 8-core host, run one target after another. Where its time goes, per target on x86-64 Linux:

- about 90 s fixed: reading the corpus and the manifest, and compiling the package defs;
- about 150 s for `diagnostics_match`, which always runs every case;
- about 18 s for each sampled case.

So a sample of 1 in 109 (10 cases) takes about 4.5 minutes per target, and the full corpus would take hours. To keep the fixed cost low, a sampled run parses only the sampled cases (it reads just the id of the others) and only the manifest rows it compares. A different sample (`--sample 50`, say) checks other cases, and the digests are the same file.

`sha2` is used with default features. Miri ran its default dispatch on every target, including the x86 targets (`cpufeatures` falls back to the portable code), so `force-soft` was not needed.

### What Miri does and does not check

Miri runs the test as the target sees it, so it covers:

- `usize`/`isize` width (32 or 64 bits), including every `as` cast and every size limit;
- byte order (big-endian s390x), wherever the code reads or writes bytes;
- `cfg(target_*)` branches, since the code is compiled for that target.

It does not cover:

- hardware floating point. Miri emulates IEEE operations, so a difference that comes from a particular FPU, fused multiply-add or x87 extended precision is not seen. The soft-float ABI of `arm-unknown-linux-gnueabi` is a calling convention, not an arithmetic difference;
- real OS shims, such as file reads on Windows or macOS. Miri's shims stand in, and the test only reads the corpus;
- the speed or memory of the real platform.

A different digest on a platform is a portability defect, such as a `usize` width, an endianness or a `cfg(target_*)` leak, and it is fixed in the library. It is never fixed with a second manifest. Under Miri the output store is not read or written.

## The diagnostics corpus

`corpus/eqn/diagnostics.jsonl` has one case per line:

```json
{"id": "...", "source": "...", "defs": ["..."], "style": "display", "limits": {"max_depth": 3}, "font_size": 0, "expect": [{"code": "...", "origin": 0, "start": 0, "end": 0}]}
```

| Field | Required | Meaning |
|---|---|---|
| `id` | yes | unique within the file |
| `source` | yes | the eqn source, with `Origin(0)` |
| `defs` | no | defs texts, each a document layer: the first is `Origin(1)`, the next `Origin(2)`, and so on |
| `style` | no | `"inline"` (the default) or `"display"` |
| `limits` | no | any of `max_tokens`, `max_depth`, `max_steps`, `max_items`, `max_output_bytes` and `max_input_bytes`; the rest stay at their defaults |
| `font_size` | no | lay out through `parse` and `Expr::layout` at this size, instead of through `render_svg_with` |
| `expect` | yes | every diagnostic, in order, warnings and notes included: code, origin, and byte span |

A case compiles its defs under its limits. If that fails, the case's diagnostics are those errors. If it succeeds, they are the compile warnings followed by what `render_svg_with` gives, or, with `font_size`, what `parse` and `Expr::layout` give. Messages are not pinned. Codes, origins and spans are. A duplicate definition gives two entries: the error at the later definition, then its note at the first.

`font_size` exists for `eqn.bad-font-size`. `render_svg` always lays out at `FONT_SIZE`, so it cannot raise that code, but `Expr::layout` with a font size of 0 or below can.

Each `expect` was written by hand, as the span a reader would point at, and not copied from the library's output. Writing and reviewing them found three span defects, all fixed with regression tests:

- **`eqn.reserved-sequence` from a colon touching a brace** covered only the `:`. It now covers the whole sequence, `{:`, `:}` or `{:}`, as `highlight` marks it (`a_colon_may_not_touch_a_brace` in `tests/lex.rs`).
- **An unclosed `||`** was located at its first bar only. It now covers both bars, so a `||` opener is located as one bracket, like `‖` (`fences` and `errors_point_at_the_bracket` in `tests/parse.rs`).
- **`eqn.bad-def` for a name with digits glued on**, as in `define a0`, was located at the `0` alone. It now covers the whole name as written, `a0` (`a_bad_name_is_located_over_all_of_it` in `tests/defs.rs`).

The fuzz targets later found a fourth, also fixed with a regression test:

- **`eqn.bad-def` for a statement cut short by its line**, as in `define` alone on a line, was located over the newline. It is now an empty span where the newline starts, as a row of a source that runs out is located (3f4b490, `a_statement_cut_short_by_its_line_is_refused_at_the_line_end` in `tests/defs.rs`).

No fix changed any corpus output.

`every_reachable_code_has_a_case` requires at least one case for every code in `eqn_svg::codes::ALL` and `figure_base::codes::ALL`, with two exceptions, which it holds in constants with their reasons:

- **`UNREACHABLE`**: `eqn.source-too-large`, which needs a source over 4 GiB, and `limit.input` refuses that first; and `limit.steps`, which is reserved for grap. No case may raise either.
- **`LAYOUT_ONLY`**: `eqn.bad-font-size`. Only a case with `font_size` may raise it.

The corpus also has these sources:

- every source in A5's partial-input list, from `highlight_survives_partial_input`;
- every source in A5's hostile-text lists, all 25 from `text_is_inert` and both from `test_compile_hostile_text_is_inert`, in both styles; all are accepted. Three of the 25 come from corpus cases (5.296, 5.259/u1 and 5.42/i1). Here they are parsed without the package defs, and with the defs the snapshots pin their output;
- defs errors in the second layer;
- errors in a definition's body found when a source uses it;
- limits at their extremes: 0, 1 and the maximum.

## The Linux snapshot job

`tools/snapshot_job.py` runs every snapshot and determinism suite on the host, in debug and release, and the no_std build, and with `--miri` the suites under Miri on the other targets:

```sh
python3 -I tools/snapshot_job.py [--miri] [--sample N] [--json]
```

In order, each in its own `systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0`, under `timeout -k 10 1800`:

1. `cargo test -p eqn-svg --test snapshots`;
2. the same with `--release`;
3. `cargo test -p figure-base --test determinism`;
4. the no_std build, `cargo +nightly build --offline -Zbuild-std=core,alloc --target thumbv7em-none-eabihf -p figure-base -p eqn-svg --lib`, from nightly's installed `rust-src`. `--offline` means it never downloads;
5. with `--miri`, `python3 -I tools/check_platforms.py --sample N` (default 200), under `timeout -k 10 21600`, since five targets take about an hour at the default sample and longer at a smaller one. Each of its suites has its own 6G scope.

The grap-svg repository has its own copy of the job, for grap's corpus suites. Before the repositories were split, one job ran both, and the measurements in this note are from that job.

It prints one line per suite, `pass`, `fail` or `skipped: <reason>`, with its time, then, after a passing Miri step, `check_platforms.py`'s report (each target and each of its suites, with its result, time and rows checked), then the tail of each failure's output, cleaned. Before the B5 gate a passing Miri step showed only `pass`, so a skipped target or the rows checked could not be seen. A failure does not stop the job. The no_std build is skipped, not failed, when nightly or its `rust-src` is not installed, with cargo's message as the reason, and Miri is skipped without `--miri`. Every other suite must run: Miri with `--miri` that ran no target counts against the job. It exits 0 only if no suite failed and every suite that must run ran, 1 otherwise, and 2 for a usage error. With `--json` each suite has its name, command, `optional`, result, seconds and detail. It clears the suites' sampling and update variables (`GRAP_SNAPSHOT_SAMPLE`, `EQN_SNAPSHOT_UPDATE` and the rest), so each checks everything and writes nothing.

The job runs one suite at a time, as the machine needs: never start a cargo build beside it.

### Adding a platform

A platform passes when its digests equal the committed ones, so it needs no manifest of its own. Under Miri: run `check_platforms.py --target T` once, and add `T` to `DEFAULT_TARGETS` with what it stands for in the table above. A skip is not a pass: a new target that skips needs its Miri support looked at. Natively: run `snapshot_job.py` on the platform. Its suites read every file relative to `CARGO_MANIFEST_DIR`, and the scope needs systemd. Elsewhere run the cargo commands above under the platform's own memory limit.

### What Miri does not cover

As A6's gate recorded (`docs/notes/hardening.md`, "What Miri does not cover"), Miri sees each target's `usize` width, byte order and `cfg(target_*)`, and not its hardware floating point, its real OS, its speed or memory, the cases outside the sample, or the suites it does not run. Nor, under Miri, grap's three diagnostics cases that run to a default limit (`limit.items`, `limit.steps`, `limit.tokens`, above), which run natively only. Nor, under Miri on Windows, a grap case that reads a named copy (above). Nor the four `math-typeset` corpus cases (`math-typeset-labels`, `math-typeset-defs`, `math-typeset-error`, `bccb-out-mechanics-fig-orbit`): `check_platforms.py` runs `corpus_library` without `--features math`, so it skips them, and eqn-svg's typesetting reaches each target only through eqn's own snapshots. Under Miri the grap corpus runs through the library, so the binary's argument parsing, its output writing and its diagnostics' text are checked on the host only, by `corpus.rs`; the binary's data reading is shared, so it is checked on each target. The no_std build compiles the three libraries for a bare-metal target; it runs nothing there.
