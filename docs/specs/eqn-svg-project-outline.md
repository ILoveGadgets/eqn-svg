# eqn-svg — Project Outline

**A Rust crate for mathematical notation, native to the {: :} Structured Document System.**
**AsciiMath expression syntax · eqn structural control · scene, SVG, MathML, LaTeX and Unicode text output.**

Status: Exploratory — v5.3, 11 October 2026. §5.1 hand-encoded: see `sicm-5.1-notes.md`. Phase 0 (notation design) should start now.
Test document: Sussman and Wisdom, *Structure and Interpretation of Classical Mechanics*, chapter 5, Canonical Transformations (§2.2). Source: MIT Press's HTML second edition (`sicm_edition_2.zip/chapter005.html` on mitp-content-server.mit.edu), chosen because it encodes every expression as MathML rather than as images.
Shared rules, diagnostics, metrics and output model: `figure-base.md`.

---

## 1. The gap

No standalone, embeddable native library takes human-readable mathematical notation and produces typeset output without TeX, JavaScript or Python.

| Tool | Language | Input | Output | Problem |
| --- | --- | --- | --- | --- |
| MathJax, KaTeX | JavaScript | TeX, AsciiMath | SVG, HTML, MathML | JavaScript runtime; excluded by design rule 17 |
| eqn (groff) | C | eqn | troff, MathML | Bound to the troff pipeline |
| Lasem | C (GObject) | MathML | SVG | GLib dependency; MathML input only |
| mathemascii | Rust | AsciiMath | MathML | No layout, no SVG, incomplete |
| Python tools | Python | TeX, AsciiMath | SVG, MathML | Python runtime |

What BCCB needs: Pikchr's delivery model applied to equations, as a zero-dependency Rust crate called natively by BCCB's renderers, with no FFI boundary on the main path.

## 2. Core idea

The notation fuses two predecessors. **AsciiMath** supplies expression syntax: operator-delimited (`^`, `_`, `/`), compact, TeX-adjacent symbol names, whitespace for readability rather than structure. **eqn** supplies structural control: `define` for macros, `mark` and `lineup` for alignment, `pile` and `matrix` for explicit layout, `left` and `right` for delimiters. The parsing model is AsciiMath's; eqn's words are commands within it, not a second whitespace-sensitive grammar.

```
sum_(i=0)^n x_i^2          hat v + vec u          (a+b)/(c+d)
define norm(x) { ||x|| }   f(x) mark = (x+1)^2    matrix((a,b),(c,d))    col(t, q, p)
```

### 2.1 Constraints from BCCB

The format places five constraints on the notation. Phase 0 must design to them, not discover them.

**The source is the floor.** §12.4 makes "display the source expression as written" the minimum obligation for `eqn` on every target, so on a plain-text target, or on any target where rendering fails, the reader sees exactly what the author typed. Source readability is therefore a hard design criterion, not a courtesy. Every Phase 0 corpus expression is judged on how it reads raw, as well as on how it renders. This argues against eqn's verbose structural forms where a compact one exists: `matrix { col { … } }` reads poorly as text, AsciiMath's `[(a,b),(c,d)]` reads well, and the notation should offer the readable form and keep eqn's only where it says something the compact form cannot.

**No `{:` or `:}` tokens.** AsciiMath uses `{:` and `:}` as invisible grouping brackets (`{:(x,y):}`). They collide with BCCB's markers directly, so the notation drops them. Grouping is done with parentheses, under AsciiMath's dropping rule, and braces in an expression are always visible (§2.2). More generally, no notation token may contain `:}`, because it would close an inline `eqn` node. The format's longer fences (`{::eqn … ::}`) remain the escape for the rare expression that needs a `:}` sequence.

**Leading `|` and `:` in inline nodes.** In an inline `{:eqn …:}`, a body beginning with `|` (`|x| < 1`) or `:` risks being read as the head's separator or a key (figure-base §11, question 5). The documented form is the explicit separator: `{:eqn | |x| < 1:}`. The notation also provides `abs(x)` and `norm(x)`, which read well and need no separator.

**Line breaks start rows in displays, and are whitespace inline.** (Revised by the §5.1 encoding; v5 said line breaks were always whitespace.) In a display body each newline starts a row, so the source is laid out like the output. Rows align at their first top-level relation. A row that begins with a binary operator continues the previous row's right-hand side. `mark` overrides both rules. In an inline body, newlines are ordinary whitespace, because prose wraps. See §2.2 and `sicm-5.1-notes.md`.

**Definitions use the notation's own statements.** Definitions in a document (`eqn :class defs` blocks) and in a package are written in the notation itself, so a definition reads identically wherever it lives, and the crate has one definition parser. There are two statements: `define` for macros, and `function` for declaring which names are functions. A declared function followed by `(` is application; any other juxtaposition is multiplication. Rendering is unaffected, but MathML needs the distinction (U+2061 against U+2062), and syntax alone cannot supply it: SICM writes both `F(t, q')` and `p'(del_1 F(t, q'))^(-1)`. A mechanics package declares the usual names.

### 2.2 Requirements from the test document

The Phase 0 test document is chapter 5 of Sussman and Wisdom's *Structure and Interpretation of Classical Mechanics*, Canonical Transformations, in MIT Press's HTML second edition. It does for mathematical notation what SICP does for code. SICM's functional notation was designed so that every expression has exactly one reading, and a notation that cannot carry it without loss fails.

**Source facts** (from a survey of `chapter005.html`, 11 October 2026). The chapter runs from §5.1 Point Transformations to §5.8 Projects. It has 330 numbered display equations, (5.1) to (5.330), and 7 unnumbered ones. Every display is Presentation MathML. Of the 625 inline expressions, only 67 are MathML; the other 558 are set as HTML italics with `<sub>`/`<sup>` (`<em>C</em><sub>H</sub>`). Of all inline expressions, 67% are a single symbol, possibly subscripted or primed (L, q′, C_H). There are 168 lines of Scheme, using `up` 57 times and `down` 16 times, and 28 endnotes. The licence is settled: © 2014 MIT, Creative Commons Attribution-NonCommercial-ShareAlike 3.0 Unported, per the edition's copyright page. A corpus built from the chapter is a derivative work, to be shared only under the same licence.

The chapter's demands follow, several of them correcting v5.1, which was written before the text had been surveyed.

**Functional notation is first-class.** The book uses:

- operators applied by juxtaposition, with subscripts: ∂₁F, ∂₂L, D_s H;
- composition (∘, 76 occurrences) and an explicit product dot (·, 62), as in `D_s H ∘ C_H = DC_H · D_s H′`;
- curried application, as in `K(Ω)(t; x′, y′, z′; p′_x, p′_y, p′_z)` and `R(Ω)(t, q′)`;
- nested subscripts: `∂_1 F_1(t, q, q′)`.

Precedence is fixed and documented. Subscripted operator application binds tighter than composition, which binds tighter than `·`, then multiplication, then addition. So `del_1 F @ C_H` needs no extra parentheses, and neither does anything the book writes.

**Tuples are horizontal, and semicolons are part of the notation.** v5.1 claimed that SICM sets up tuples as columns and that much of the chapter is written that way. The survey says otherwise:

- In the mathematics, up tuples are horizontal in parentheses, `(x, y)`, and down tuples horizontal in square brackets, `[p_r, p_θ]`.
- Semicolons separate a state's parts: `(t; r, θ; p_x, p_y)`, 116 occurrences.
- The column form appears exactly once: in (5.172), `[p_x p_y]` multiplies a column `(r cos θ; r sin θ)`, where the row-times-column shape is the point.

So the notation needs `;` inside tuples, and `[…]` for down tuples. That is the same glyph as the bracket of path application (Γ[q]), which SICM tolerates; only MathML semantics would distinguish them. It needs `col(…)` and `row(…)` for the one contraction. It does not need variadic `define` for ordinary use. A mechanics package that defines `up` and `down` is still worthwhile, so that MathML can record which kind of tuple is meant, but it is a refinement, not the core requirement v5.1 made it.

**Multi-line displays are one equation with internal alignment.** 81 of the 337 displays span two or more lines, and each carries a single number. Two layouts occur:

- **aligned rows** (25 displays, such as (5.3) and (5.173)): `p′ = …` on the first line, `= …` on the following lines, aligned at the relation;
- **continuation lines** (53 displays): long expressions broken and indented, which the book's MathML fakes with runs of thin spaces.

Neither is `{:group :class align}`. That construct is for several separately numbered equations (LaTeX `align`), and this is one numbered equation with several lines (LaTeX `aligned` inside an `equation`). The notation handles both layouts itself, by the display-row rule in §2.1. Newlines start rows; rows align at their first relation; a row that begins with a binary operator is a continuation; `mark` overrides. All six multi-line displays in §5.1 needed no alignment markup. This replaces the `break` keyword proposed in v5.1.

The crate does the row layout internally; `mark_x` stays reserved for group alignment across equations. `to_latex` emits `aligned` or `multlined` accordingly. `to_text` writes one line per row and pads with spaces to align at the marks.

**Visible braces.** Poisson brackets ({A^i, B_j}, 15 pairs) need braces that render. That contradicts v5, which kept eqn's invisible brace grouping after dropping AsciiMath's `{: :}`. The resolution:

- braces in an expression are always visible;
- grouping uses parentheses, which are dropped under AsciiMath's rule when they are the sole operand of `/`, `^` or `_`;
- structural forms take call syntax (`col(…)`, `row(…)`, `pile(…)`, `matrix(…)`).

Braces remain syntax only as the body delimiter of a `define` statement, which is not an expression.

**Other vocabulary the corpus needs:**

- **Integrals:** ∫, ∮ (12, Poincaré integral invariants) and ∑, with compound limits, as in `∮_(∂R) ∑_i p_i dq^i`.
- **Accents:** tilde J̃, dot, bar and hat.
- **Primes:** single, double and triple, in both positions (`q′^i`, `p′_x`).
- **Upright text:** labels as subscripts (`C_H`, 88 occurrences as `<mtext>H</mtext>`, written `C_"H"`) and words inside equations ("and", "such that").
- **Upright function names:** sin, cos, cot, det.
- **Other symbols:** ∝, →, ⋆, ×.

**Every display is numbered: a package counting rule.** The book numbers all 330 displays, and the prose cites them by number. Spec §6.7 counts a display `eqn` only if it has an `:ident`. Reproducing the book that way would mean minting 330 idents, most never referred to. §6.7 already allows counting by class through the schema, so the publishing package should declare that every display `eqn` advances the equation counter, with `:unnumbered` as the exception. Until schemas exist (Phase 4), the Phase 0 encoding gives an `:ident` only to equations the prose refers to, and accepts the numbering mismatch.

**Inline density: measured.** The open question (figure-base §11, question 9) was whether `{:eqn …:}` at SICM's inline density fails CAT. Counting over the 407 prose paragraphs of eight words or more, with adjacent italic runs merged into one expression:

- 1.36 inline expressions per paragraph, or 4.2 per 100 words;
- 183 paragraphs have none;
- marker bytes (8 per expression) as a share of prose bytes: median 3.6%, 90th percentile 19%, maximum 60%;
- the worst cases are ten-word lead-ins to display equations.

Mathematics is a sentence-level construct here, not the per-phrase density that pushed SICP's code to backticks. The aggregate passes CAT, and the cost is concentrated in the worst tenth of paragraphs. **Recommendation: keep §8.2 (no maths shorthand)**, and reopen it only if the hand-encoded §5.1 reads badly in practice. The measurement is a heuristic over the book's HTML italics, so read it as an estimate, not a count.

**The oracle is noisy, and normalisation is real work.** The book's MathML was machine-generated, and it differs from clean Presentation MathML in ways the comparison must absorb:

- equation numbers in a trailing `mtd`, which the extractor strips;
- layout tables nested two deep;
- runs of thin-space `mtext` used for indentation (481);
- `stretchy='false'` on ordinary parentheses;
- primes encoded both as a following `<mo>′</mo>` and as a superscript in `msubsup`;
- U+2061 FUNCTION APPLICATION used only some of the time (58);
- 136 `mstyle` wrappers.

The comparison works on the expression, after normalising these, never on bytes. Where the book's own encoding is inconsistent, the corpus records the intended expression, not the book's encoding of it.

**Semantics, not only pictures.** Because SICM's notation is unambiguous, the crate's MathML records function application (U+2061) and multiplication (U+2062) consistently, from the parse, even where the book's MathML does not. Screen readers voice the two differently.

**Numbering confirms the counter model.** Labels such as (5.1) come from `({section:1}.{self})` under spec §6.7, as long as the counting rule above is in place.

The chapter's Scheme goes in `code :class repl`, as SICP's does; eqn-svg never parses Scheme.

## 3. Output targets

One parse produces an expression tree; each output walks it.

| Output | BCCB targets | Notes |
| --- | --- | --- |
| Scene (figure-base §8.1) | Editor screen; native print | Laid out against the caller's `Metrics`, so the native renderer's fonts and the layout agree |
| SVG | HTML, EPUB | Serialised from the scene; accessible name from the Unicode text output |
| MathML (Presentation) | HTML, EPUB | Native in current browsers; carries the semantics screen readers use |
| LaTeX | TeX print backend, if chosen in Phase 7 | Math-mode content only; BCCB wraps it |
| Unicode linear text | Plain text, Markdown, the browserless machine's text surfaces | Improves on the §12.4 minimum; never worse than the source |

**LaTeX translation lives in the crate** (work list 3.2). Before, BCCB's LaTeX renderer would have translated the notation itself: a second parser for the same grammar, guaranteed to drift. Now there is one grammar, and the print-backend decision (native or TeX, open until Phase 7) does not affect it.

**Unicode linear text is a required target** (work list 3.3). It is a prettified source, not a two-dimensional layout: `x^2 + y^2` → `x² + y²`, `sqrt(x+1)` → `√(x+1)`, `alpha -> oo` → `α → ∞`. Super- and subscript code points are used only when every character of the script has one: `x^(2n)` → `x²ⁿ`, but `x^(q+1)` keeps its source form, because Unicode has no superscript q and a partly raised script would misread. Parentheses that were only grouping in the source are kept wherever removing them would change the linear reading: `(a+b)/(c+d)` stays exactly that. The rule is that the text output is never less clear than the source, so a reader on a text target is never worse off than the §12.4 minimum guarantees.

## 4. API (tentative)

Shared types (`Outcome`, `Diagnostic`, `Origin`, `Span`, `Limits`, `Metrics`, `Scene`, `SvgOptions`) are defined in figure-base.

```rust
pub enum Style { Inline, Display }

/// Compiled definitions: immutable, Send + Sync, built once per document.
pub struct Defs { /* … */ }

impl Defs {
    pub fn empty() -> Defs;
    /// `package` sources first, then `document` sources, each tagged with a caller origin.
    /// A document definition may override a package one; a duplicate within either layer is an error.
    pub fn compile(package: &[(Origin, &str)], document: &[(Origin, &str)], limits: &Limits) -> Outcome<Defs>;
}

/// A parsed, fully expanded expression.
pub struct Expr { /* … */ }

/// Parse one expression. The source is Origin(0); diagnostics in definitions carry their own origins.
pub fn parse(defs: &Defs, source: &str, limits: &Limits) -> Outcome<Expr>;

pub struct LayoutOptions<'a> {
    pub style: Style,              // decided by the caller: BCCB knows inline from display by position
    pub font_size: f64,            // user units; BCCB passes the surrounding body size
    pub metrics: &'a dyn Metrics,
    pub limits: Limits,
}

pub struct Figure {
    pub scene: Scene,
    pub width: f64,
    pub ascent: f64,               // above the baseline
    pub descent: f64,              // below the baseline
    pub mark_x: Option<f64>,       // alignment point, if the expression has `mark` or `lineup`
}

pub struct LatexOptions { pub align_mark: bool }   // emit `&` at the mark, for an align environment

impl Expr {
    pub fn layout(&self, opts: &LayoutOptions) -> Outcome<Figure>;
    pub fn to_mathml(&self, style: Style) -> String;
    pub fn to_latex(&self, opts: &LatexOptions) -> String;
    pub fn to_text(&self) -> String;
    pub fn has_mark(&self) -> bool;
}

/// Token classes for editor highlighting inside eqn bodies.
pub fn highlight(source: &str) -> Vec<(Span, TokenClass)>;

/// Convenience: parse, lay out with built-in metrics, serialise.
pub fn render_svg(defs: &Defs, source: &str, style: Style, svg: &SvgOptions) -> Outcome<String>;
```

Three corrections to v4's API are worth stating. **Baseline:** v4 returned only width and height. An inline equation set in a line of prose has to sit on that line's baseline, which needs ascent and descent separately; without them every inline equation is vertically misplaced. **Definitions are compiled once and keep their origins:** v4 concatenated package and document definitions into one string per call. That re-parsed them for every equation, and it made an error in a definition impossible to report against the block it came from. **No dark-mode flag:** colour is a render-profile option (figure-base §8.2, design rule 16).

## 5. Design decisions

**eqn-svg targets screen quality, not press quality.** Its layout is good, readable mathematics for screens, HTML, documentation and ordinary print. It does not try to match TeX. If BCCB's print backend is TeX, `to_latex` hands the expression to TeX for press quality. If the backend is native, see §5.4.

### 5.1 Parsing

A new notation borrowing from both parents, designed so that a technical reader can guess their way to a correct expression without documentation (§2). The parser is a hand-written recursive-descent parser with precedence climbing for operators. The grammar is small enough that a combinator library would add dependency weight for nothing. Unknown identifiers render as upright multi-letter names (`sin`, `max`) or italic variables by a fixed rule, with a warning only where the rule is genuinely ambiguous.

### 5.2 Alignment

Alignment belongs to the document system. The crate's only obligation is to report `mark_x`. BCCB's `{:group :class align` (spec §8.1) holds display `eqn` nodes. The renderer lays each one out, reads the `mark_x` values, and shifts each figure horizontally so the marks line up; each equation keeps its own `:ident` and counter. `lineup` is accepted as a synonym for `mark`, for eqn familiarity; in a group every equation marks its own alignment point. An equation in an align group with no mark draws a renderer warning and is aligned at its left edge. For LaTeX, `align_mark` emits `&` at the mark and BCCB wraps the group in `align*` (or numbered `align`).

### 5.3 Definitions

The library accepts compiled `Defs`; it never accumulates them itself. The order is: package definitions first, then document `eqn :class defs` blocks, which may override package names (work list 3.5). Two decisions refine this:

**Whole-document scope.** eqn's original definitions took effect from their position onward. Recommend instead that all of a document's defs blocks apply to every equation in it, regardless of position. Position-dependent definitions make moving a defs block silently change the rendering of distant equations. They also make the editor's live preview of an equation depend on where it sits, and make a document's meaning depend on a reading order the semantic tree does not otherwise have. A duplicate definition within the document is an error that names both origins.

**Lazy expansion with cycle detection.** A definition may use another defined later in scope. Expansion happens at use, bounded by `max_depth` and `max_tokens`; a definition cycle is an error at definition time.

Package composition (several packages each contributing definitions) is a Phase 4 package question. The `package` parameter receives whatever ordered list composition produces.

### 5.4 Metrics

Glyph extents come from the caller's `Metrics` (figure-base §7), defaulting to the built-in approximation table. On the editor screen, the native renderer supplies real metrics from the font it draws with, so layout matches drawing exactly. HTML uses the built-in table, since the browser's font is unknown.

**Consequence for Phase 7** (work list 3.6): if the print backend is native rather than TeX, the remaining approximation is in the layout rules (script shifts, fraction gaps, radical clearance), not in glyph widths. Those rules are tuned for screen. Native print would put screen-quality mathematics on paper unless the backend supplies OpenType MATH constants through `Metrics::math_constants`, which the trait reserves so that this later step needs no API change. Record this against the Phase 7 print-backend decision.

### 5.5 Stretchy delimiters

Parentheses, brackets, braces, radicals, integrals and large operators are drawn as scaled paths from a small template set, with size classes chosen by exact comparison of content height against a table (figure-base §4). No OpenType MATH table, no multi-piece glyph assembly, no font dependency.

### 5.6 Scope

The scope is what technical documentation needs, not everything mathematics can express. An expression too complex for the notation belongs to a paper written for TeX. SICM chapter 5 is the first measure of what "enough" means: a whole chapter of serious mathematics, written in a notation built for precision.

### 5.7 LaTeX output is untrusted-input safe

If TeX becomes a print backend, `to_latex` output is fed to TeX from a document nobody has vetted. The notation has no raw-TeX pass-through. Symbol names map through a fixed table. Identifiers and text are escaped, so a document can never inject `\input`, `\write18` or catcode changes. Definitions are expanded into the tree before translation, so no `\newcommand` is emitted.

## 6. BCCB integration

eqn-svg is a dependency of BCCB's renderer crates (Phase 7). The glue lives there; the crate knows nothing of BCCB.

```
The sum {:eqn sum_(i=1)^n i = n(n+1)/2:} is due to Gauss.

{:eqn :class defs
define avg(x) { bar x }
define norm(x) { ||x|| }
:}

{:eqn :ident eq-newton
y_(n+1) = 1/2 (y_n + x/y_n)
:}

{:group :class align
{:eqn :ident eq-square-a
(x+1)^2 mark = (x+1)(x+1)
:}
{:eqn :ident eq-square-b
lineup = x^2 + 2x + 1
:}
:}
```

**Inline or display by position** (spec §4.1): a marker within a line of prose is inline, an opener alone on its line is display. The renderer passes the corresponding `Style`. There is no `:display` flag.

**Definitions** (work list 1.1): `{:eqn :class defs` blocks replace v4's `{:eqn-define:}` node. That node could not exist, because the verbatim set is fixed and core. The renderer compiles one `Defs` per document from package definitions and every defs block in document order, each block tagged with an `Origin` that maps back to its node.

**Counters and references**: a display `eqn` with `:ident` advances the equation counter (spec §6.7) and is referred to with `{:ref :ident eq-newton:}`. Labels come from the stylesheet. A defs block is never counted (figure-base §11, question 2).

**Amendments**: edit tags apply to `eqn` nodes like any other editable node.

**Diagnostics**: spans map to file positions by adding the body's start offset. A definition error maps through its origin to its defs block. Whether eqn syntax errors are validation diagnostics or render-time only is figure-base §11, question 6; the recommendation is validation.

**Failure fallback**: an expression with errors renders on every target as its source, as written, marked as an error in draft. That is the §12.4 minimum, so even a broken equation keeps its meaning to a reader.

**Editor support** (Phase 3): highlighting inside eqn bodies via `highlight()`; the equation preview via `layout()` with the editor's own metrics.

## 7. Standalone

**CLI**: `eqnsvg [--svg | --mathml | --latex | --text] [--display] [--defs FILE]… EXPR`, a binary target in the crate. The binary does the file I/O; the library does none. Diagnostics and exit statuses follow BCCB's command-line conventions (D54, D62, D66, D67) so tooling treats both alike.

**Rust**: any program adds the crate.

**C**: the separate `eqn-svg-capi` crate (figure-base §2) builds a static or shared library with a generated header exposing a Pikchr-style `eqnsvg()` that returns SVG, and `eqnsvg_free()`.

## 8. Phasing

**Phase 0: notation design, driven by SICM chapter 5. Start now.** The extraction is done. `extract_sicm.py` is dev tooling, so the crate's zero-dependency rule does not apply to it. It reads `chapter005.html` and writes `sicm-ch5-cases.jsonl`: 907 skeleton cases in document order, made up of 337 displays, 67 inline MathML expressions and 503 inline HTML-italic expressions. Each case has:

- an id: `5.3` for numbered displays, `5.3/u1` for unnumbered ones, `5.3/i2` for inline expressions after (5.3);
- the section it appears in;
- the line count, for displays;
- the preceding prose;
- the book's MathML with its number cell stripped, or for HTML-italic cases the original HTML fragment;
- a crude linear preview of the book's expression;
- empty `source` and `notes` fields.

A person writes each `source` by hand. Hand-writing is deliberate: the source is the test of guessability, so it must never be machine-generated from MathML. The automatic check compares the crate's `to_mathml` with the book's MathML after the normalisation §2.2 describes. The 503 HTML-italic cases have no MathML oracle; they are checked by `to_text` and by eye. (Correction to v5.1: the book has no plain-text fallbacks. The fallback quoted earlier was the web-fetch tool's own flattening, not the book's.)

Work in this order:

1. Hand-encode §5.1 as a BCCB document, using the publishing package and a first mechanics package, and fill in its cases.
2. Check, against the real text, the inline-density recommendation in §2.2.
3. Write the notation rules as the cases demand them, judging every case on how its source reads raw (§2.1).
4. Build a prototype parser, the Unicode text writer, and the MathML normaliser and comparator. All three are cheap, and together they test readability and fidelity.
5. Continue through §5.8, the multi-line displays especially.
6. Last, build a rough layout and compare it by eye with the book, for readability rather than identity.

The SICP corpus's placeholder mathematics, in D46's interim notation, is converted the same way; it is the easy subset.

Every case, once filled in, records:

- the book's expression;
- the source in the new notation;
- the expected `to_text` and `to_latex`;
- the result of the MathML comparison;
- once layout exists, an SVG snapshot.

**Gate:** all 907 cases have sources that parse. Every MathML case matches the book after normalisation, or carries a note explaining why the book's encoding is wrong. The chapter's BCCB source passes CAT, GREP and NOTEPAD with its mathematics in place. Every `to_text` output is no less clear than its source.

**Phase 1: the crate.** Complete parser, `define` with cycle detection and limits, layout against `Metrics`, the scene, SVG via figure-base, MathML, LaTeX, Unicode text, `highlight`, CLI, the `-capi` crate, fuzz targets, the conformance corpus and the cross-platform snapshot job.

**Phase 2: BCCB integration (in BCCB Phase 7).** Renderer glue: defs compilation with origins, style by position, align groups, counters, the LaTeX path if TeX is chosen, the fallback, and the validation hook if adopted.

**Phase 3: the render test (BCCB Phase 8).** SICP has little mathematics, so it exercises eqn-svg only lightly. Propose that Phase 8 also renders SICM chapter 5 to screen, web and print, as eqn-svg's own acceptance test, alongside the SICP chapter. Tune metrics and layout rules from what it shows.

Neither eqn-svg nor grap-svg blocks BCCB Phase 2 or 3. But the corpus already contains placeholder mathematics that must convert before Phase 8, and the notation is the long pole, so Phase 0 runs now in parallel with BCCB Phase 2.

## 9. Heritage

**Gerald Jay Sussman and Jack Wisdom**, *Structure and Interpretation of Classical Mechanics*: the test document, and the argument that mathematical notation should be as unambiguous as a program. **Brian Kernighan and Lorinda Cherry**, eqn (1974): readable mathematics notation, and the structural and positional ideas. **Peter Jipsen**, AsciiMath (2005): compact expression notation for the web. **D. Richard Hipp**, Pikchr: the delivery model, meaning no dependencies, one call, embeddable everywhere, here adapted as a zero-dependency crate. **Lasem**: MathML-to-SVG layout techniques. **MathJax**: the layout-quality reference, though the approach is entirely different.

## 10. Work-list disposition

| Item | Where addressed |
| --- | --- |
| 1.1 Current BCCB syntax; defs as `eqn :class defs` | §6 |
| 1.2 Lamina remnants removed (Lua lexer, "BCCB editor (Lamina)", TUI) | Throughout; highlighting via `highlight()` for the Phase 3 editor |
| 1.3 Standalone crate, zero deps, no unsafe, no I/O, no global state | figure-base §2–3; `-capi` crate instead of a feature gate |
| 1.4 Deterministic output | figure-base §4 |
| 1.5 Bounded resources, fuzzing, corpus | figure-base §5, §10; definition expansion bounded (§5.3) |
| 1.6 Errors with spans, one shared type | figure-base §6; origins for definitions |
| 1.7 Rule 16 colour; no dark flag | figure-base §8.2; §4 |
| 1.8 Shared metrics | figure-base §7, as a trait with the shared table as default |
| 3.1 Corpus-driven notation design | §2.2, §8 Phase 0: SICM chapter 5 as the test document; SICP placeholders as a subset |
| 3.2 LaTeX translation in the crate | §3, §4, §5.7 |
| 3.3 Unicode text output required | §3 |
| 3.4 Alignment groups | §5.2, §6 |
| 3.5 Definitions: package, then document | §5.3 (with whole-document scope recommended) |
| 3.6 Approximate metrics and native print | §5.4 |

---

*The architecture is settled: the crate parses one expression against compiled definitions and emits a scene, SVG, MathML, LaTeX or Unicode text; the document system owns alignment, definitions, counters and presentation. The open work is the notation itself, which the corpus now drives.*
