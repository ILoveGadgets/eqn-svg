# Fuzz targets

`cargo-fuzz` targets for eqn-svg and figure-base, one per public entry point. The
targets run the invariant checkers of eqn-svg's property tests,
`eqn-svg/tests/common/invariants.rs` (included by `#[path]` in `src/lib.rs`), and panic
with the checker's message when one fails. A panic, an abort, a timeout or an
allocation over the RSS limit is a finding (figure-base §3).

The crate is its own workspace, outside the repository's. It needs nightly and
`cargo-fuzz` 0.13 (`cargo install cargo-fuzz`). Run every command here from the
repository root.

## Targets and their inputs

| Target | Entry point | Input |
| --- | --- | --- |
| `eqn_pipeline` | `Defs::compile`, `parse`, `layout`, `render_svg_with` and every writer, through `check_all`, default limits | A style byte (even inline, odd display), then UTF-8: a document defs text, a NUL, the source. No NUL: all source, no defs. |
| `eqn_limits` | The same under caller `Limits`, and `render_svg_with` under them against the default limits | 24 bytes of limits, then an `eqn_pipeline` input |
| `eqn_defs` | `Defs::compile` of a package and a document layer, then `parse` of a source that uses every name defined | UTF-8: the package, a NUL, the document |
| `eqn_highlight` | `highlight`, through `check_highlight` | UTF-8 |
| `eqn_lex` | `lex` with the default limits and tiny ones, through `check_spans` | UTF-8 |
| `eqn_terminal` | `terminal::field`, `excerpt` and `document`, against D67 | UTF-8 |
| `figure_svg` | `to_svg` of a `Scene` built by `arbitrary`, through `check_xml_balanced`, twice | Any bytes |
| `figure_text` | `fmt_fixed` and `escape_xml` | A byte of places, eight of an `f64` (little-endian), then UTF-8 |
| `figure_format` | `format::sprintf`: it returns, twice alike, error spans on char boundaries, output under 464 bytes plus the strings' per `%` | Read by `Unstructured`: a byte (mod 5) of argument count; per argument a tag byte, odd for a string, even for a number and its eight bytes (little-endian); then UTF-8 split at NULs into the format and the strings |

An input that is not UTF-8 where UTF-8 is wanted returns at once. So that mutation does
not waste inputs on that, `eqn_pipeline` and `eqn_limits` have a custom mutator
(`fuzz_mutator!`, through `mutate_utf8`): libFuzzer's own mutation, then `repair_utf8`,
which leaves the header (the style byte, and the 24 bytes of limits) alone and replaces
each byte of an invalid UTF-8 sequence with a character of the notation, cut to the size
allowed on a char boundary. On three mutations in four it then calls `mend_bad_chars`,
which replaces each character the lexer refuses as `eqn.bad-char` with one of the
notation, outside a quoted text (inside one, the lexer takes any character). So most
inputs get past the lexer, and a quarter still bring it a bad character. A custom
mutator also turns off libFuzzer's `-len_control`, and inputs would then soon fill
`-max_len`, far longer than any notation that parses. So a mutation may grow an input by
a quarter, or to 256 bytes, and only one in sixteen may grow it to `-max_len`.

`eqn_limits` reads six little-endian `u32`s: `max_tokens`, `max_depth`, `max_steps`,
`max_items`, `max_output_bytes`, `max_input_bytes`. `max_depth` and `max_input_bytes`
take any value, `u32::MAX` included. `max_tokens`, `max_items` and `max_output_bytes` are
taken modulo one more than their default, so none exceeds it. A caller who allows four
billion tokens is given them, and a definition that doubles at each level then fills
any memory, which is the caller's choice, not a defect. With limits no wider than the
defaults, `render_svg_with` must give the default's SVG byte for byte, or the default's
outcome exactly when it crosses no limit, or fail with a `limit.*` code or the
default's first code first. A `max_depth` over the default is no wider in effect,
because `parse` and `layout` hold it to `Limits::DEPTH_CEILING`, which equals the
default's `max_depth`. The target asserts that the two are equal, so if either changes
it fails at once and says why.

## Seed

```sh
python3 -I fuzz/seed.py
```

It writes one seed per case of the SICM corpus (`sicm-ch5-cases.jsonl`, with
`mechanics.defs`) and per case of `corpus/eqn/diagnostics.jsonl` into
`fuzz/corpus/<target>/`, in each target's format, and rewrites `fuzz/eqn.dict` from
`symbols::spellings()` and `structural_words()` through the ignored test
`print_dictionary_words`.

The SICM corpus is in a separate repository, `sicm-eqn-corpus`. `seed.py` reads it from
the directory that the environment variable `SICM_CORPUS` names, or else from
`../sicm-eqn-corpus/corpus/sicm` beside this repository. Without it, the seeds come from
the diagnostics corpus alone. The SICM corpus is CC BY-NC-SA 3.0 and the seeds made from
it derive from it, so the seeds and everything a run writes (`fuzz/corpus/`,
`fuzz/artifacts/`, `fuzz/coverage/`) stay untracked. The dictionary comes from the
crate's own tables and is tracked. `--no-dict` writes the seeds alone. `figure_format`'s
seeds are one per format of `corpus/figure/format.tsv`, with that format's first row's
arguments.

## Run

```sh
cargo +nightly fuzz build
cargo +nightly fuzz run <target> fuzz/corpus/<target> -- \
    -rss_limit_mb=2048 -timeout=10 -dict=fuzz/eqn.dict -max_total_time=120
```

With `EQN_FUZZ_STATS=1`, `eqn_pipeline` prints, at every power of two from 1,024 inputs,
how many of them parse `Ok` (Review Focus 5). Below 20% the harness or the seeds need
work.

### The one-hour gate

Each target runs for an hour, at most four at once:

```sh
for t in eqn_pipeline eqn_limits; do
  ASAN_OPTIONS=quarantine_size_mb=32 cargo +nightly fuzz run "$t" "fuzz/corpus/$t" -- \
      -rss_limit_mb=2048 -timeout=60 -dict=fuzz/eqn.dict -max_total_time=3600
done
for t in eqn_defs eqn_highlight eqn_lex eqn_terminal figure_svg figure_text figure_format; do
  cargo +nightly fuzz run "$t" "fuzz/corpus/$t" -- \
      -rss_limit_mb=1024 -timeout=10 -dict=fuzz/eqn.dict -max_total_time=3600
done
```

Each loop runs its targets one after another. To run four at once, run each
`cargo +nightly fuzz run …` line as its own job. A target passes when it exits 0 with
`Done` and writes no artifact other than a `slow-unit-…`, which libFuzzer writes for
any input over 10 seconds, under the timeout.

`eqn_pipeline` and `eqn_limits` need more than the others, hence the first loop's
settings. Under the default limits, a few hundred bytes can expand to 12 MB of output
before `limit.tokens` or `limit.output` stops them. The library does that in 0.4 s in
release, but the instrumented build runs it twice, checks every output, and takes up
to 30 seconds. A run's RSS also creeps past 1 GB within the hour, though no single
input there uses more than about 150 MB; ASan holding freed memory is most of it. The
2048 MB limit raises libFuzzer's limit on one input's allocation to 2048 MB too, since
`-malloc_limit_mb` defaults to `-rss_limit_mb`; add `-malloc_limit_mb=1024` to keep that
at 1 GB. The A6 gate's measurements are in `docs/notes/hardening.md`.

## Minimise a finding and make it a regression test

A finding is written to `fuzz/artifacts/<target>/crash-…` (or `timeout-…`, `oom-…`).

1. Reproduce it: `cargo +nightly fuzz run <target> fuzz/artifacts/<target>/crash-…`.
2. Minimise it: `cargo +nightly fuzz tmin <target> fuzz/artifacts/<target>/crash-…`,
   which writes `minimized-from-…` beside it. It writes nothing when the input is
   already minimal: it reports that it failed to minimise beyond the input and exits
   0, and the artifact itself is then the input to use.
3. Decode it into the entry point's arguments by the table above, for example with
   `xxd`: for `eqn_pipeline`, the first byte is the style and the rest splits at the
   first NUL into defs and source.
4. Fix the library, and add a test to the library's tests that calls the entry point
   with those arguments and asserts what the checker asserted: for a pipeline finding,
   `common::invariants::check_all(&texts, source, style, &limits) == Ok(())` in
   `eqn-svg/tests/properties.rs`, or the exact output in the test file of the module at
   fault. Write the input as a Rust string literal, escapes and all, not as a file: the
   test is the regression's record.
5. If the fix changes output, regenerate the snapshots in the same commit:
   `EQN_SNAPSHOT_UPDATE=1 cargo test -p eqn-svg --test snapshots`.

A finding that is a checker's false positive is a bug in `invariants.rs`: fix the
checker there, with a property or unit test that shows the case, and never weaken a
rule without that evidence.

## Is the harness live? The planted defect

On a scratch copy of the repository (never committed), this was put at the top of
`parse`:

```rust
if source.contains("zzplant") {
    panic!()
}
```

and `eqn_pipeline` was run for 60 seconds from the one seed `\x00a + zzpl b`, with the
dictionary. It found the panic after about 1,040 inputs, in under a second: the
artifact was `muzzplant.b` (style byte `m`, source `uzzplant.b`).
