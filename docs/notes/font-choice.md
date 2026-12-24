# Font choice: DejaVu

## Owner's decision

On 6 November 2026, after stage A4, the owner made DejaVu the built-in font, reversing Task 10's choice of STIX Two:

> Let's proceed with DejaVu as the font for now as it is slightly more readable on screen, which is where the vast majority of documents will be read - legibility is more important than reproducing a previous printed version.

So the third criterion below, legibility at 16 px, now outranks the second, closeness to the book. `BuiltinMetrics`, `MathConstants::BUILTIN` and `FontStacks::BUILTIN` come from DejaVu, and `METRICS_VERSION` is 7:

| Role | Stack |
| --- | --- |
| `MathItalic` | `'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif` with `font-style="italic"` |
| `MathUpright`, `MathSymbol` | `'DejaVu Math TeX Gyre', 'DejaVu Serif', 'Noto Serif', 'Liberation Serif', 'STIX Two Math', 'Noto Sans Math', serif` |
| `MathBold` | `'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif` with `font-weight="bold"` |

The metrics come from DejaVuSerif-Italic.ttf, DejaVuMathTeXGyre.ttf and DejaVuSerif-Bold.ttf. The vertical metrics and `MATH` constants come from DejaVu Math TeX Gyre: ascent 0.792, descent 0.208, x-height 0.519 and axis 0.275. The script scales are 0.8 and 0.65.

**The fallbacks,** by the stack rule below. DejaVu is wider than STIX Two, so both measured fallbacks now qualify, in every role. Noto Serif, the nearer in width, comes first. The rule is now a test, `test_fallbacks_are_no_wider_than_the_font` in test_fonts.py, over every candidate's stacks.

| Mean Latin advance | Italic | Upright | Bold |
| --- | --- | --- | --- |
| DejaVu | 0.656 | 0.656 | 0.714 |
| Noto Serif | 0.599 | 0.609 | 0.646 |
| Liberation Serif | 0.538 | 0.563 | 0.597 |
| STIX Two Math | | 0.571 | |
| Noto Sans Math | | 0.582 | |

STIX Two Math and Noto Sans Math end the upright stack, after the serif faces. They are maths faces, there for the symbols no serif fallback has (below), and both are narrower than DejaVu, so the stack rule admits them. They are not listed for italic or bold.

**Absence,** simulated as Task 10 did, on the Task 9 sample of 88 cases at 32 px, with a private `FONTCONFIG_FILE`:
- **Liberation Serif only:** no collision, and loose, as Liberation is 18% narrower than DejaVu in italic. Six characters are tofu in the sample, as Liberation Serif lacks them:
  - `∘`: 5.12, 5.14, 5.53, 5.259/i27, 5.263/i2
  - `∝`: 5.240, 5.242/i5
  - `𝒯`: 5.84, 5.84/i1
  - `𝒫`: 5.244
  - `ℰ`: 5.270
  - `ℒ`: 5.326/i8

  Task 10 reported only `∘`, but Liberation Serif lacks `∝` and the script capitals as well, so they were tofu under STIX Two's stacks too. `∂`, `∑`, `∫` and `∮` are present: the operators are paths.
- **Noto Serif with Noto Sans Math:** complete, with no tofu and no collision. A little loose. This was run before Noto Sans Math was in the stack: fontconfig's per-glyph fallback found it, not the stack. It is in the stack now.

**Across the whole corpus,** checked against each face's character map (`cmap`) over the text of all 1088 SVGs, Liberation Serif and Noto Serif also lack these:
- `⋯`: 5.224, 5.225, 5.226, 5.227, 5.230, 5.231, 5.330
- `∈`: 5.330/i21
- `↦`: 5.259/x4
- `⋆`: 5.48, 5.48/i1, 5.48/i4, 5.330/i17, 5.330/i32
- `𝒟`: 5.36 and twelve more

Noto Serif also lacks `∂`, `−`, `→` and `≠`. DejaVu Math TeX Gyre and STIX Two Math have every character the corpus sets. Noto Sans Math has all the symbols the serif faces lack. It lacks only `·`, `ˆ`, `˙`, `˜`, `‖` and `…`, which the serif faces have.

**What a stack can and cannot do.** A stack cannot prevent tofu when no installed font has the glyph. The browser falls back one glyph at a time: for each character it takes the first face in the stack that has it, then any installed face. The stack only chooses which face draws a glyph, so naming STIX Two Math and Noto Sans Math helps only where one of them is installed. Where neither is, and nor is DejaVu Math TeX Gyre, the symbols above are tofu, or are drawn by a face the layout did not measure.

![DejaVu](font-choice/dejavu-32.png)

![Liberation Serif only](font-choice/dejavu-abs-lib-32.png)

![Noto Serif and Noto Sans Math](font-choice/dejavu-abs-noto-32.png)

**What the change brought with it:**
- **A bar round a letter stays a glyph.** With each delimiter bounded by its own ink, DejaVu's `|` (0.844 em, against its `(`'s 0.902) drew the bars of `|d|`, `|f|` and the norm of `‖y‖` at 1.5 em. A delimiter shorter than the font's `(` is now bounded by the `(`: `glyph_bound` in fence.rs. See `layout-review.md`, "DejaVu re-check".
- **Four more glyphs are measured:** `…`, `⋯`, `∈` and `↦`. Unmeasured, the `…` took the face's box for its ink and drew the parens of (5.291) and seven other cases.

The rest of this note is the record of Task 10's comparison, which chose STIX Two.

## Task 10's decision: STIX Two

Chosen 6 November 2026 in stage A4, Task 10, and reversed by the owner the same day (above).

`BuiltinMetrics`, `MathConstants::BUILTIN` and `FontStacks::BUILTIN` came from STIX Two:

| Role | Stack |
| --- | --- |
| `MathItalic` | `'STIX Two Text', 'Liberation Serif', serif` with `font-style="italic"` |
| `MathUpright`, `MathSymbol` | `'STIX Two Math', 'STIX Two Text', 'Liberation Serif', serif` |
| `MathBold` | `'STIX Two Text', 'Liberation Serif', serif` with `font-weight="bold"` |

The metrics come from STIXTwoText-Italic.otf, STIXTwoMath-Regular.otf and STIXTwoText-Bold.otf. The vertical metrics and `MATH` constants come from STIX Two Math: ascent 0.762, descent 0.238, x-height 0.473 and axis 0.258. The script scales are 0.7 and 0.55. `METRICS_VERSION` is 5.

The candidates were judged against the brief's criteria, in order:

1. **The spike's bar:** glyphs present, scripts and primes placed, and no collision.
   - DejaVu and STIX Two pass.
   - Latin Modern fails. Latin Modern Roman Italic has no lowercase Greek (24 Greek characters, against 49 in the other two), so σ, ω, θ and α come from whatever serif the viewer's machine falls back to. They come in a different design and at a width the layout did not measure. In the sample, `ω=` is cramped and the Greek is visibly heavier than the Latin around it.
2. **Closeness to the book:** STIX Two is the closer of the two that pass.
   - The book sets its text in Adobe Caslon Pro and its mathematics as MathML.
   - STIX Two is a Times-like book face with a moderate x-height and weight. It sits beside that text the way the book's own mathematics does.
   - DejaVu is a wide screen face, 19% wider in italic (mean Latin advance 0.656 em, against 0.552). Its large x-height makes each line of mathematics louder than the prose around it.
3. **Legibility of third-level scripts at 16 px:** DejaVu wins this, and STIX Two is behind.
   - STIX Two's scriptscript size is 0.55 (8.8 px at 16 px), with an x-height of 0.473.
   - DejaVu's is 0.65 (10.4 px), with an x-height of 0.519.
   - In (5.90) and (5.91), the `i` in R sub (q^i, p_i) is a few pixels high in STIX Two. It is readable, but only just. It is no smaller than the book's own MathML in Firefox. Latin Modern is smaller still (0.5).

STIX Two wins on the second criterion, which comes before the third. It also behaves best when the font is absent (below), because the commonest fallback, a Times-metric face, is almost exactly its width.

## The candidates

The tools: `tools/fontcmp`, with `fontcmp --font NAME [--display] [--defs FILE]… EXPR`, lays out with a candidate's own metrics and `MATH` constants and names it with that candidate's stacks. `tools/sicm/font_page.py --ids FILE -o OUT.html` puts the three side by side, with the book's MathML or HTML as a fourth column.

- **The sample:** Task 9's 88 cases, rendered in headless Firefox 159 at 16 px and at 32 px. The 32 px renders are the 16 px SVGs scaled ×2.
- **The book column:** this is Firefox's default maths font. Its UA stylesheet gives `<math>` its own `font-family`, so the page's stack does not reach it. Here that font looks like Latin Modern Math. This was true of the Task 10 run only: Task 11 set the column in the book's own faces (`layout-review.md`, "The book column, fixed first").
- **Byte check:** `fontcmp --font dejavu` reproduced `eqnsvg`'s SVG byte for byte on all 88 cases.

Below are four representative cases: (5.14) with Greek, (5.53) with brackets and an accent, (5.91) with third-level scripts, and (5.239) with a fraction.

![16 px](font-choice/cand-16.png)

![32 px](font-choice/cand-32.png)

| | DejaVu | STIX Two | Latin Modern |
| --- | --- | --- | --- |
| Glyphs present | all | all | **no lowercase Greek in the italic** |
| Scripts and primes | right | right; `x_i^2` takes rule 18f, raising the 2 to `sup_bottom_max_with_sub` 0.38 | right |
| Collision | none | none | Greek fallback crowds its neighbours (`ω=`) |
| Mean italic Latin advance | 0.656 em | 0.552 | 0.588 |
| Script scales | 0.8, 0.65 | 0.7, 0.55 | 0.7, 0.5 |
| x-height | 0.519 | 0.473 | 0.431 |
| Look | wide, dark, screen-flavoured | a book face; closest to the page | closest to Computer Modern, but thin and spindly at 16 px |
| Third-level scripts at 16 px | clearly legible | small, just legible | smallest |
| `(` ink height (glyph bound) | 0.902 | 0.932 | 0.996 |
| Italic slant (`hhea` caret) | 0.19 | 0.213 | 0.25 |

Inline `(sum_i a_i)` needs a delimiter of 0.901 em in every candidate: the operator is a 1.0 em path centred on the axis, and its limit does not count. All three keep glyph parens, with margins of:
- DejaVu: 0.001 em, the knife-edge noted in Task 5b;
- STIX Two: 0.031 em;
- Latin Modern: 0.095 em.

## When the font is absent

This was simulated as the spike did it: Firefox ran against a private `FONTCONFIG_FILE` that lists only the fallback fonts, while each candidate's own metrics stayed in force.

**Liberation Serif only, the Times-metric case:**
- No collision in any candidate. `∘` (U+2218) is tofu in all three, because Liberation Serif lacks it. `∂`, `∑` and `∮` are present: the operators are paths.
- DejaVu's layout is very loose, and Latin Modern's is loose.
- STIX Two keeps almost exactly its own spacing, since Liberation Serif's advances are within 5% of STIX Two's in every role, and a little narrower.

![Liberation Serif only](font-choice/abs-lib-32.png)

**Noto Serif with Noto Sans Math:**
- Complete, with no tofu.
- DejaVu is loose and has no collision.
- STIX Two and Latin Modern **collide**: `g` runs into `}` and `)` in (5.53), as Noto Serif Italic (0.599) is wider than both.

![Noto Serif and Noto Sans Math](font-choice/abs-noto-32.png)

**The fallback rule:** a stack lists a fallback only if its mean italic advance over the Latin letters is no greater than the chosen font's, since a wider fallback collides.

| Mean Latin advance | Italic | Upright | Bold |
| --- | --- | --- | --- |
| STIX Two | 0.552 | 0.571 | 0.623 |
| Liberation Serif | 0.538 | 0.563 | 0.597 |
| Noto Serif | 0.599 | 0.609 | 0.646 |

- **Liberation Serif** is narrower in every role, so it is listed in all three stacks. It also matters on Linux, where `serif` is often DejaVu Serif or Noto Serif, both wider than STIX Two.
- **Noto Serif** is wider, so it is not listed. A viewer whose `serif` is Noto Serif, and who has no STIX Two and no Liberation Serif, gets collisions like those above.
- **Times New Roman** has the same advances as Liberation Serif, which was made metric-compatible with it. So it would pass the rule too, but it was not measured or rendered here, and it is not listed. The owner may add it.
- **Real machines:** these one-family tests deny the per-glyph fallback a real machine has, so tofu should be rarer there. STIX Two was not checked on Windows or macOS.

## Licences

The project ships no font. It names the fonts in a stack and stores measured numbers only: advances, overhangs, ink extents and `MATH` constants. The quotations are from the installed copies.

**STIX Two: SIL Open Font License 1.1.** From `~/.local/share/fonts/stix-two/OFL.txt`:

> Copyright 2001-2021 The STIX Fonts Project Authors (https://github.com/stipub/stixfonts), with Reserved Font Name "TM Math". STIX Fonts™ is a trademark of The Institute of Electrical and Electronics Engineers, Inc.
>
> This Font Software is licensed under the SIL Open Font License, Version 1.1.

**Latin Modern: GUST Font License.**

From `~/.local/share/fonts/latin-modern/README-Latin-Modern-Math.txt`:

> This work can be freely used and distributed under the GUST Font License (GFL -- see GUST-FONT-LICENSE.txt) which is actually an instance of the LaTeX Project Public License (LPPL -- see http://www.latex-project.org/lppl.txt).

From `GUST-FONT-LICENSE.txt`:

> This work may be distributed and/or modified under the conditions of the LaTeX Project Public License, either version 1.3c of this license or (at your option) any later version.

**DejaVu: the Bitstream Vera terms.** From `/usr/share/doc/fonts-dejavu-extra/copyright`:

> Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc. DejaVu changes are in public domain.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license ("Fonts") and associated documentation files (the "Font Software"), to reproduce and distribute the Font Software, …
>
> The Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.

**Liberation Serif:** the fallback is only named in a stack. Its advances were measured for the rule above and are not stored.

## Font-dependent numbers outside the tables

Two numbers were constants in `layout/scripts.rs` and are now *ours* fields of `MathConstants`, generated per candidate from `OURS_BY_FONT` in `tools/fonts/gen_tables.py`.

| Field | DejaVu | STIX Two | Latin Modern | What it is |
| --- | --- | --- | --- | --- |
| `italic_slant` | 0.19 | 0.213 | 0.25 | the italic face's `hhea` caret slope, run over rise; an accent on an italic letter moves right by it |
| `accent_headroom` | 0.05 | 0.0 | 0.0 | room kept above a spacing accent whose ink passes the ascent. DejaVu's `ˆ` reaches 0.800 against 0.792. STIX Two's and Latin Modern's accents stay well below their ascents |

A fence's glyph bound is now each delimiter's own ink. It is the shorter of the opening and closing glyphs, in MathUpright, where it was `(` for every delimiter. In STIX Two:
- `(` and `[` are 0.932;
- `{` is 0.933;
- `|` and `‖` are 0.926.

This changes no corpus case. In DejaVu (`|` 0.844) it would draw the bars of `|f|` and `|d|`, and it did, until a delimiter shorter than the `(` was bounded by the `(` (above).

## Reversing

To move to STIX Two or Latin Modern (this is how DejaVu came back):

1. Run `python3 -I tools/fonts/gen_tables.py tools/fonts/candidates/NAME.json --in-place figure-base/src/metrics.rs`.
2. Set `FontStacks::BUILTIN` in `figure-base/src/svg.rs` to the candidate's `stacks`.
3. Set `BUILTIN` in `tools/fonts/test_fonts.py`.
4. Bump `METRICS_VERSION`.
5. Restate the tests that pin the font's numbers:
   - fence.rs: `each_delimiter_covers_its_own_ink`;
   - tests/layout.rs: `single_letter_metrics`, `fences_and_norms`, and the `ink_top` and `accent_bottom` tables used by `accent_over_base`;
   - metrics.rs: `builtin_constants_are_dejavus`, `ink_is_dejavus`, `overhangs_are_dejavus` and `maths_roles_use_the_fonts_own_advances`;
   - svg.rs: `each_role_names_its_font_stack` and `font_stacks_are_written_and_escaped`.

   The `//!` line at the top of metrics.rs and these tests' names also name DejaVu.
6. Check the stacks against the fallback rule, which `test_fallbacks_are_no_wider_than_the_font` does, and simulate absence.

For Latin Modern, the italic stack would also need a face with Greek. The tests check that the committed tables, constants, stacks, measurements and fontcmp modules match the generators.
