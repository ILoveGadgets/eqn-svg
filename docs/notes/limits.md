# Limits, from the corpus

The test `corpus_measurements` (`eqn-svg/tests/limits.rs`) lays out all 1088 SICM chapter 5 cases and prints the maximum of each measure. Run it with `cargo test -p eqn-svg --test limits corpus_measurements -- --nocapture`. It asserts that each maximum is at most 1/100 of the matching default, and tree height at most the ceiling.

| Measure | Corpus maximum | Case | Default | Headroom | Kept or changed |
|---|---|---|---|---|---|
| Source bytes | 242 | 5.268 | `max_input_bytes` 1 MiB (new) | 4,333x | new field |
| Tokens after expansion | 156 | 5.138 | `max_tokens` 100,000 | 641x | kept |
| Tree height | 14 | 5.301 | `max_depth` 256 | 18x | kept: it is `DEPTH_CEILING` |
| Scene items | 124 | 5.138 | `max_items` 100,000 | 806x | kept |
| SVG bytes | 25,402 | 5.138 | `max_output_bytes` 16 MiB | 660x | kept |
| MathML bytes | 3,042 | 5.138 | `max_output_bytes` 16 MiB | 5,515x | kept |
| Text bytes | 289 | 5.138 | `max_output_bytes` 16 MiB | 58,000x | kept |
| LaTeX bytes | 417 | 5.66 | `max_output_bytes` 16 MiB | 40,000x | kept |

How the measures are taken. "Tokens after expansion" is the least `max_tokens` under which the case parses, which is every token the expander writes, as it writes it. "Tree height" is the least `max_depth` under which the case parses and lays out. "Scene items" is the least `max_items` under which it lays out. No limit is lowered by a measurement here, so none changes.

`max_steps` (1,000,000) is not read by eqn-svg: expansion is bounded by `max_tokens` and `max_depth`, and so the table has no row for it. It is kept for grap.

The 100x rule needs a default of at least 100 times the maximum, rounded up to a power of two or of ten. The smallest such values are 32,768 for source bytes, 16,384 for tokens, 16,384 for items and 4 MiB for output. Every current default is above them, so every default is kept. `max_input_bytes` is 1 MiB, since the measurement does not argue for more: the largest source is 242 bytes, and the defs file is `corpus/sicm/mechanics.defs`.

## `max_input_bytes`

It bounds any single source text, before lexing: an eqn expression, a defs text, and later a grap program. Over it, the error is `limit.input`, at the span `max_input_bytes..len` of that text. The CLI applies it to the defs files it reads, as `limit.input` with the defs origin. `eqn.source-too-large` remains for a source over 4 GiB when `max_input_bytes` is set above `u32::MAX`, which `u32` spans cannot express.

## Accepted: a chain of binary operators is nesting

`x + x + … + x` with about 257 terms is `limit.depth`, because the parser builds `+` as a right-nested `Infix` and the layout walks it with one level each. The corpus maximum tree height is 14, far below 256, and a person does not write a 257-term sum in a figure. The parser is not changed. A flatter parser would also need the layout to stop counting a chain of binary operators as nesting.

## Output bounds

`max_output_bytes` applies to every output mode: `render_svg_with` and the CLI's `--svg`, `--mathml`, `--text`, `--figure` and `--tree`. Over it, the error is `limit.output` at the whole source span, `0..len`. The library's `to_text`, `to_mathml` and `to_latex` are infallible, so the bound that matters for them is memory: `max_tokens` times the most one charged token can write.

### How tokens are charged

A token counts against `max_tokens` as one, and one more for each 64 bytes of its name, number or text (integer division). Expansion charges every token it writes, as it writes it and before it allocates: the source, each body token, and each copy of an argument, however many times a body uses it. A long string that a macro repeats is therefore paid for at every copy, and `limit.tokens` stops it. Expanded memory is then within about 64 bytes of payload per counted token, plus the token itself. Short payloads cost nothing extra: no name, number or text in the corpus or in `mechanics.defs` reaches 64 bytes, so the corpus maximum of 156 is the same as before charging (`short_payloads_are_charged_one_each`). `long_argument_repeated_is_bounded` pins the case that motivated this: a 100 KB string through three nested definitions that repeat their argument ten times is `limit.tokens` at once.

### The bound

Each writer's output is bounded by two terms and a fixed part:

    bytes <= A * charged_tokens + B * payload_bytes + K

where `payload_bytes` is the bytes of names, numbers and text. The constants are each near the measured worst, so that a tenfold regression in any writer fails the tests. `output_is_linear_in_tokens` pins A and K over the corpus and the generated nests, flat runs and displays. `every_symbol_run_is_linear_in_tokens` pins A again over every spelling in the symbol table (each name, Unicode form and alias, alone and with an operand) and over each kind of atom and structure (a letter, `bold x`, `script P`, a number, a text, `sqrt`, `col`, `row`, `pile`, `matrix`, a prime, a script), each as a flat run of 1, 64 and 200, inside a script and inside a fraction: 1845 runs that parse. `payload_is_linear_in_charged_tokens` pins B, with every printable ASCII character (but the quote), `é`, `😀`, `‖`, a control character and a tab, each as a whole text of 1, 1000 and 6400 characters.

| Writer | A (per token) | B (per payload byte) | K (fixed) | Worst measured A | Worst measured B |
|---|---|---|---|---|---|
| SVG | 1024 | 19 | 2048 | 825 (a flat run of `oint`) | 18 (`'`) |
| MathML | 64 | 7 | 256 | 48 (a flat run of a capital Greek letter) | 6 (`'`) |
| Text | 8 | 1 | 64 | 4 (a flat run of `sum`) | 1 |
| LaTeX | 18 | 20 | 64 | 17.8 (a flat run of `tilde` nests, as `\mathaccent"707E`) | 18 (`^` and `'`) |

In SVG `'` is the worst character at 18 bytes per payload byte (`&` takes 15). In LaTeX `^` and `'` are, at 18, as `\textasciicircum{}` and `\textquotesingle{}`; no escape in the writer's `text` is longer (a non-ASCII symbol glyph, as `\ensuremath{\varepsilon}`, is at most 13 per byte), so 18 is also its ceiling. The deepest nests that parse are pinned against the same LaTeX bound by `latex_at_the_limits` (`eqn-svg/tests/latex.rs`), with a flat source at `max_tokens`. The most structure per token is a nest of accents, `hat hat … x`, at about 17.9: each accent but the innermost two holds two accents or more, so it is TeX's primitive `\mathaccent"705E{…}`, 18 bytes for one token. Next is a nest of sized fences round `sum`, `(sum (sum … x))`, at about 13.6; a `col` nest writes about 21 per token, but its names are payload, which the B term covers. Displays are pinned by `latex_rows_within_the_bound`, over up to 1001 one-token rows of each placement, each adding a `\\` and its `&\phantom{…}`, `&\qquad` or `\MoveEqLeft`: the most is a continuation `+ epsilon` under `a prop b`, about 13.6 per token, as each row repeats `\phantom{{} \propto {}}`. The bounds live in `eqn-svg/tests/common/mod.rs`, which both test files read. The fixed part of an SVG is its `<style>` and `<defs>`, about 1.5 KB.

Since the charge makes `payload_bytes` at most 64 per charged token, the bound for memory is, per charged token, at most A + 64 B: 2240 bytes of SVG, 512 of MathML, 72 of text and 1298 of LaTeX. At the default 100,000 tokens that is at most about 224 MB of SVG, 51 MB of MathML, 7 MB of text and 130 MB of LaTeX, before `max_output_bytes` (16 MiB) refuses it. That is the memory bound for every infallible `to_*`; the CLI and `render_svg_with` never hold more than that.
