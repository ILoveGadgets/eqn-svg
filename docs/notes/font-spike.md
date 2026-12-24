# Font spike: can equations be drawn as SVG `<text>` with a named font?

> The built-in font is DejaVu again, by the owner's decision of 6 November 2026, after a spell as STIX Two: see [font-choice.md](font-choice.md). This note is the record of the spike.

Run 1 November 2026 in Firefox 158 headless, at 16 px and 32 px.

## Decision

Yes. The chosen font is DejaVu, used by role:

| Role | First in the stack | Stack |
| --- | --- | --- |
| `MathItalic` | DejaVu Serif Italic | `'DejaVu Serif', serif` with `font-style="italic"` |
| `MathUpright`, `MathSymbol` | DejaVu Math TeX Gyre | `'DejaVu Math TeX Gyre', 'DejaVu Serif', serif` |
| `MathBold` | DejaVu Serif Bold | `'DejaVu Serif', serif` with `font-weight="bold"`, chosen on the same reasoning but not rendered in this spike |

`Text` stays the page's font and `Mono` stays `monospace`. The italic comes from DejaVu Serif because DejaVu Math TeX Gyre has one face: asked for italic, the browser slants the upright letters.

It meets the bar at both sizes, with one italic rule added to the layout (below). It does not look like the book. It is wide and screen-flavoured, not Computer Modern, but a reader would accept it.

![The four displays in DejaVu at 32 px](font-spike/dejavu-32px.png)

![The same at 16 px](font-spike/dejavu-16px.png)

## What was rendered

Hand-laid `<text>`, one element per atom, as the scene will emit it, at positions computed from each font's own `hmtx`. `∑` and `∮` are paths per outline §5.5, from rough templates drawn for the spike. Script sizes are DejaVu's own `MATH` values, 80% and 65%, after 71% and 55% looked small at 16 px.

- (5.3): primes, scripts on `∂`, three aligned rows.
- (5.91): the largest `∮`, with a primed nested script, `∂R′` sub `q′^i, p′_i`.
- (5.47): the task named this for a Poisson bracket, but (5.47) is the shuffle function `tilde J([a, b, c]) = (0, c, -b)`. It was kept as a test of the accent.
- (5.53): added, since it has the actual bracket: `{f, g} = (D f) * (tilde J @ (D g)) = (D f) * J * (D g),`.

## Results

STIX Two Math and Latin Modern Math were not tried: neither is installed, and this task was not to install or download anything. So the task's two named candidates are both untested. An `fc-list` query found one further free family, the MathJax TeX fonts, which were tried as well.

| Candidate | 32 px | 16 px | Verdict |
| --- | --- | --- | --- |
| DejaVu Math, ASCII with `font-style="italic"` | All glyphs present. Slanted upright letters, poor: `f` runs into `)` in `(Df)` | Same collision, smaller | Fails on collision and looks |
| DejaVu Math, Unicode mathematical italic letters | True italics, primes and scripts right, no collision. Letters loose: `D f`, `d q`, `F (t` | Clean and legible, slightly gappy | Passes the bar, then fails when absent: see below |
| DejaVu Serif Italic plus DejaVu Math, before the rule below | Good, but `f` touches `)` and `J` touches `(` | Same | Fails until the rule is applied |
| **DejaVu Serif Italic plus DejaVu Math, with the rule** | No collision. Primes, scripts, stacked `p′_i`, tilde and braces all right | Everything legible. Third-level scripts in (5.91) are small but readable, and the prime in `p′_i` there is faint | **Chosen** |
| Noto Sans Math, either way | Sans letters; `J(` collides, and `F(` too when slanted; `·` is not in the font, so it comes from a fallback with a different width and leaves uneven gaps. No `MATH` table, no U+02DC | Same | Fails |
| Noto Serif, the system default | The most bookish of the system fonts, but `∂ ∘ − ∑ ∮` are not in it. The fallback's `−` is wider than measured and hits `b` in `−b` | Same collision | Fails alone |
| Noto Serif Italic plus DejaVu Math | Attractive, no collision seen | `∘` crowded by `J̃`, otherwise fine | Close second. See the choice below |
| MathJax TeX fonts | Much the closest to the book. Its prime glyph is at the baseline, so it first drew as a slash through the letter. Scaled and raised by hand it is right, though `p′_i` is tight | Good, once the prime is handled | Best looking, not chosen |

DejaVu beat Noto Serif plus DejaVu Math for two reasons: it is one design, and it is the wider. Its mean italic advance over the Latin letters is 0.656 em, against 0.599 for Noto Serif and 0.538 for Liberation Serif. Each atom is placed separately, so narrower fallbacks leave gaps where a wider one would collide.

MathJax lost because readers do not have it installed. It also has more than a dozen separate families, and a prime that must be raised by us would be raised twice in a fallback font. It would need the page to embed it with `@font-face`, which is a question for the owner.

## The italic rule

`hmtx` is not enough for italics, because some letters' ink leaves the advance box: `f` by 0.147 em on the right, `J` by 0.169 em and `j` by 0.183 em on the left. The spike pads such a letter by its overhang, and puts 0.05 em before a prime on an italic base. The trait has no way to report this, so eqn-svg's layout will need its own small table, TeX's italic correction in effect. The padded values are not in `BuiltinMetrics`, which holds only `hmtx`.

## When the font is absent

Simulated by running Firefox against a fontconfig holding only the named fonts, with DejaVu's metrics unchanged.

- **Liberation Serif only, the Times-like case:** every atom lands where it was put. Spacing is visibly loose, more so at 16 px, and there is no collision. Primes and scripts stay right, because each is placed separately. `∘` was tofu, because that font lacks it.
- **Noto Serif only:** the same looseness, and `∂ − ∘` are tofu.
- **Noto Serif plus Noto Sans Math:** complete, and loose.
- **Unicode mathematical italics with Liberation Serif only:** every letter is tofu. That is why the writer uses `font-style`, and it rules out the second row of the table.

So absence costs spacing, and a viewer needs some font with the symbols. A real machine has per-glyph fallback across all its fonts, which these one-family tests deny, so tofu should be rarer there. Neither DejaVu family ships with Windows or macOS as far as I know, and this was not tested on either, so many readers will get the loose form. A fallback font wider than DejaVu was not tested and would collide.

## Licence

DejaVu is free but is not SIL OFL, which the plan assumed for its candidates. Checked on the installed version 2.37. The `name` tables of `DejaVuMathTeXGyre.ttf` and `DejaVuSerif-Italic.ttf` read "Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved", with DejaVu's changes, and in the Math font the math extensions, in the public domain, and point to the DejaVu licence page. `/usr/share/doc/fonts-dejavu-extra/copyright` gives the Bitstream Vera licence: free to use, modify and redistribute, renamed if modified, not sold alone.

The project ships no font. It names the fonts in a stack and stores their advance widths as numbers. Noto Sans Math and the MathJax fonts are SIL OFL 1.1, by their own name tables.

## What changed in the code

`METRICS_VERSION` is 2. `BuiltinMetrics` has `hmtx` tables for the italic, upright and symbol, and bold roles, and vertical metrics from DejaVu Math: ascent 0.792, descent 0.208, x-height 0.519, axis height 0.275. `Text` keeps the approximation, since its font is the page's. The writer's stacks are the ones in the table at the top.
