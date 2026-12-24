# figure-base — Shared Foundation for eqn-svg and grap-svg

Status: Proposal, 1 October 2026
Applies to: `eqn-svg` project outline (v5) and `grap-svg` specification (v3)
Against: {: :} Structured Document System, Consolidated Specification v2; eqn-svg and grap-svg work list of 1 October 2026

Both libraries are Rust crates that BCCB consumes natively. Pikchr remains the only C component, called through FFI and unchanged. This document fixes what the two crates share: the rules they follow, the diagnostic type, the text metrics, the output model and the determinism discipline. The work list asks for one agreed error type and one metrics table; agreeing them in a shared crate is the only way to make "one" mean one. The crate name `figure-base` is provisional.

---

## 1. Boundary

The crates know nothing about BCCB. They take a source string (an `eqn` body or a grap program), optional caller-supplied context (definitions, data rows, metrics, limits) and return values. BCCB-specific glue — collecting definitions from packages and `eqn :class defs` blocks, resolving `:data` to a table, mapping spans to file positions, counters, alignment groups, stylesheets — lives in BCCB's renderer crates, built in BCCB Phase 7. Nothing in this workspace imports a BCCB type, and nothing in BCCB reaches inside these crates beyond their public API.

## 2. Workspace

A separate repository, so independence from BCCB is structural rather than conventional:

| Crate | Role | `unsafe` | `std` |
| --- | --- | --- | --- |
| `figure-base` | Diagnostics, limits, metrics, scene, SVG writer, number formatting, deterministic maths, XML escaping | forbidden | `no_std` + `alloc` |
| `eqn-svg` | Notation parser, definitions, layout, MathML, LaTeX and Unicode text writers | forbidden | `no_std` + `alloc`; CLI binary uses `std` |
| `grap-svg` | grap parser, interpreter, auto-scaling, layout | forbidden | `no_std` + `alloc`; CLI binary uses `std` |
| `eqn-svg-capi`, `grap-svg-capi` | Optional C API (`cdylib`/`staticlib`) | permitted, confined here | `std` |
| `corpus/`, `fuzz/` | Conformance corpus and `cargo-fuzz` targets | — | — |

The work list allows `unsafe` "behind an optional `capi` feature". Separate `-capi` crates are the stronger form of the same rule: the library crates carry `#![forbid(unsafe_code)]` unconditionally, no feature combination can weaken it, and the `cdylib` crate type never touches the library's build. Recommend adopting this instead of a feature gate.

## 3. Crate rules

Zero third-party dependencies outside `[dev-dependencies]`; workspace-internal dependencies on `figure-base` are permitted, which is the only reading of "zero dependencies" under which a shared error type can exist. No I/O: the library never opens a file, reads a clock, an environment variable or a random source. No global or thread-local state: every input arrives through parameters, so every call is `Send + Sync`-safe and re-entrant. `&str` in, values out. No panics on any input: malformed source, hostile data and exhausted limits all produce diagnostics; the fuzz targets treat a panic, an abort, a timeout or an allocation beyond the output cap as a failure.

`no_std` + `alloc` costs almost nothing because the determinism rules (§4) already forbid the two things `std` would add here, `HashMap` and the platform maths library. It keeps the crates buildable for the browserless machine's onboard help viewer whatever its runtime ends up being.

## 4. Determinism

The same input, options and metrics produce the same bytes on every platform. This underwrites snapshot tests, reproducible builds and an onboard corpus rendered once and shipped. The hazards are specific and each has a rule:

- **Iteration order.** `std::collections::HashMap` iterates in an order seeded randomly per process. Only `Vec` and `BTreeMap` are used. (`no_std` + `alloc` enforces this: `alloc` has no `HashMap`.)
- **Transcendental functions.** Basic IEEE operations (+, −, ×, ÷, √) are correctly rounded everywhere; `sin`, `cos`, `exp`, `ln`, `log10`, `atan2` and `powf` delegate to the platform's libm and may differ in the last place between glibc, musl, macOS and Windows. `figure-base` carries its own implementations, ported from a permissively licensed libm (fdlibm or musl; licence recorded per §9), so every platform computes the same bits. `no_std` requires this anyway, since `core` has no transcendental functions.
- **Decisions on floating results.** A last-place difference matters most when it flips a discrete decision. The classic case: `ln(1000)/ln(10)` is 2.9999999999999996 in IEEE arithmetic, so `floor` of it gives 2 and grap would pick a completely different set of ticks. Discrete layout decisions (tick decades, nice-number steps, delimiter size classes) are made by exact comparison against tables of exact values, never by `floor` or `round` of a transcendental result.
- **Number formatting.** All coordinates are written at a fixed precision (default two decimal places in SVG user units) by `figure-base`'s own formatter: no exponent notation, no `-0`, no locale.
- **Randomness.** grap's `rand` uses a generator whose algorithm and seeding are part of the specification (grap-svg §3.4), not an implementation detail.
- **Versioned tables.** The built-in metrics table and the PRNG carry version numbers. Changing either changes output bytes and is a breaking change for snapshot consumers.
- **No time-based limits.** Resource limits (§5) count work, never wall-clock time, so a limit fires at the same point on every machine.

## 5. Limits

Both crates take untrusted input: a document received from someone else is rendered without anyone reading its maths or its plots first. Every resource is bounded by a counter that the caller can set:

```rust
pub struct Limits {
    pub max_tokens: u32,        // after macro or definition expansion
    pub max_depth: u32,         // syntactic nesting and expansion recursion
    pub max_steps: u64,         // loop iterations, expansions, data rows, statements executed
    pub max_items: u32,         // scene items produced
    pub max_output_bytes: u32,  // any serialised output
}
```

Exceeding a limit is an error diagnostic (`limit.tokens`, `limit.depth`, and so on) located at the construct that crossed it, never a panic or a truncated output. Defaults are set from the conformance corpus with generous headroom. eqn needs these as much as grap does: parameterised `define` macros expand exponentially (`define a {b b}`, `define b {c c}`, …), so an eqn expression of forty bytes can demand gigabytes without `max_tokens`. Printf-style width and precision fields are capped too (grap-svg §3.4).

## 6. Diagnostics

One type, used by both crates and mapped by BCCB onto its own diagnostics:

```rust
pub struct Diagnostic {
    pub code: Code,            // stable, e.g. "eqn.unclosed-group", "grap.bad-number"
    pub severity: Severity,    // Error | Warning | Note
    pub location: Location,
    pub message: String,       // plain English; no control characters
}

pub struct Code(pub &'static str);

pub enum Location {
    /// A byte span in a text the caller supplied, identified by the caller's origin.
    Source { origin: Origin, span: Span },
    /// A field of a data row. `name` is None for the default data source.
    Data { name: Option<String>, row: u32, field: u32 },
}

pub struct Origin(pub u32);          // caller-assigned; Origin(0) is the main source
pub struct Span { pub start: u32, pub end: u32 }   // UTF-8 byte offsets, on char boundaries

pub struct Output<T> { pub value: T, pub warnings: Vec<Diagnostic> }
pub type Outcome<T> = Result<Output<T>, Vec<Diagnostic>>;   // Err holds ≥1 error, plus any warnings
```

Spans are relative to the text the caller passed. Because BCCB preserves verbatim bodies byte for byte (§4.3), mapping a span to a file position is an addition: the body's start offset plus the span. `Origin` exists so that one call can report errors in several texts: an eqn expression and the definitions it used, which BCCB supplied from different nodes and possibly a package file. `Location::Data` reports a bad cell by row and field; BCCB built the rows from a table, so it can map them back to the cell. Codes are stable strings namespaced by crate; their exact scheme should match whatever BCCB's Phase 1 diagnostics use, so a code reads the same in `bccb validate` output whichever crate raised it.

## 7. Text metrics

Both crates estimate text extents: eqn for every glyph, grap for labels and tick values. The work list asks for one table so labels and equations in one figure agree. The proposal goes one step further and makes the table a default implementation of a trait:

```rust
pub enum FontRole { Text, MathItalic, MathUpright, MathBold, MathSymbol, Mono }

pub struct FontMetrics { pub ascent: f64, pub descent: f64, pub x_height: f64, pub axis_height: f64 }  // in em

pub trait Metrics {
    /// Advance width of `text` set in `role`, in em. Whole strings, so a caller can shape.
    fn advance(&self, role: FontRole, text: &str) -> f64;
    fn font(&self, role: FontRole) -> FontMetrics;
    /// Reserved: OpenType MATH constants, when a real maths font is available.
    fn math_constants(&self) -> Option<&MathConstants> { None }
}

pub struct BuiltinMetrics;   // the versioned approximation table; the default everywhere
```

Rule 17 makes this matter. The editor screen and any native print backend draw text with a real font through a native shaper (Parley, in the Phase 3 direction). If the crates lay out against an approximate table while the renderer draws with real fonts, a label overruns its tick or a fraction bar misses its numerator. With the trait, the native renderer passes metrics from the font it actually draws with, and layout is exact on that target; HTML output, where the browser's font is unknown, uses the built-in table, and so do all snapshot tests. Determinism holds for any given metrics value. The `math_constants` hook means a later print backend can supply real OpenType MATH parameters without an API change (eqn-svg §5.4).

## 8. Output model

### 8.1 Scene

Both crates lay out into one display-list type. SVG is a serialisation of it, not the layout's native form:

```rust
pub struct Scene { pub width: f64, pub height: f64, pub baseline: f64, pub items: Vec<Item> }  // 1 unit = 1/96 in

pub enum Item {
    Group  { class: &'static str, items: Vec<Item> },
    Line   { a: Point, b: Point, stroke: Stroke },
    Path   { ops: Vec<PathOp>, stroke: Option<Stroke>, fill: Option<Paint> },
    Circle { c: Point, r: f64, stroke: Option<Stroke>, fill: Option<Paint> },
    Text   { at: Point, text: String, role: FontRole, size: f64, anchor: Anchor },
}

pub enum Paint { Role(ColourRole), Rgb(u8, u8, u8) }
pub enum ColourRole { Foreground, Background, Grid, Muted, Series(u8) }
```

Group classes are `&'static str` from a fixed vocabulary, so no class name in output ever comes from the document. The native renderer (editor screen, native print) draws the scene directly with the same fonts that supplied the metrics. The HTML renderer serialises it to SVG. One honest qualification: BCCB's native renderer will need an SVG rasteriser anyway, for Pikchr's output and for `pic :lang svg`, so the scene is justified by layout fidelity, not by avoiding that rasteriser.

### 8.2 SVG writer

```rust
pub enum ColourMode { Themeable(Palette), Resolved(Palette) }

pub struct SvgOptions<'a> {
    pub colours: ColourMode,
    pub class: Option<&'a str>,   // must match [a-z][a-z0-9-]*, otherwise omitted
    pub label: Option<&'a str>,   // accessible name: role="img", aria-label and <title>
    pub precision: u8,            // decimal places, default 2
}

pub fn to_svg(scene: &Scene, opts: &SvgOptions) -> String;
```

Text is `<text>` elements, XML-escaped. Elements are grouped with class names. Axis and tick lines carry `shape-rendering="crispEdges"`.

**Colour under design rule 16.** The colour scheme is a render-profile option passed by the caller, never written in the source, and there is no dark-mode flag. In `Themeable` mode, colour roles become classes in an embedded `<style>` block whose rules read `var(--figure-fg, <palette value>)` and similar, so an HTML page's stylesheet can retheme every figure, and the palette supplies the fallbacks. The HTML renderer may hoist the identical style blocks into the page. In `Resolved` mode, roles are written as literal colours. This is for native SVG consumers: rasterisers such as resvg support only a subset of CSS, and custom properties should not be relied on there. Literal colours in grap source (`color "#2E75B6"`) pass through every scheme unchanged; grap-svg §3.3 discusses the consequence.

## 9. Licences

| Component | Where | Terms | Action |
| --- | --- | --- | --- |
| Pikchr | BCCB's FFI crate, not this workspace | 0-clause BSD, per pikchr.org | Confirm against the vendored copy's header; record it in BCCB's licence inventory |
| Transcendental functions | `figure-base` | fdlibm (Sun permissive notice) or musl (MIT), whichever is ported | Carry the notice in the source and in the crate's licence file |
| Ted Faber's grap | Reference only | BSD-style; confirm from the distribution's COPYRIGHT file | Reimplement from CSTR 114 and the man page; use Faber's program only as a black-box oracle for comparison outputs. If any code is ported, carry his terms |
| CSTR 114 examples | grap corpus | Bell Labs copyright | grap-svg §10.2 |

## 10. Testing discipline

Following BCCB Phase 1. Each crate has a conformance corpus of input, expected diagnostics and expected output (SVG snapshot, and for eqn also MathML, LaTeX and Unicode text) checked byte for byte; a `cargo-fuzz` target per public entry point, run for an hour before each release gate as in BCCB Phase 1; property tests (dev-dependency only) for invariants such as "every successful parse lays out within limits" and "every diagnostic span lies on char boundaries inside its origin's text"; and a cross-platform CI job comparing snapshot bytes on x86-64 Linux, AArch64 macOS, Windows, and a 32-bit ARM soft-float target, which is where a determinism leak would show first.

The crates also expose `highlight(source) -> Vec<(Span, TokenClass)>` for the Phase 3 editor's syntax highlighting inside verbatim bodies. The editor then needs no second lexer for either language, for the same reason LaTeX translation moves into eqn-svg: one grammar per notation.

## 11. Questions raised for the BCCB specification

Revising the libraries against spec v2 surfaced these. None blocks the crates; each needs a decision in the spec.

1. **Reserved core classes.** `group :class align` (§8.1) and now `eqn :class defs` give core semantics to particular class values, while §4.1 says packages use classes to specialise. That is a sound pattern, but it should be named: §8 should list reserved core classes, and packages should not be able to redefine them.
2. **§12.4 and definitions.** The minimum obligation says an `eqn` displays its source as written on every target. An `eqn :class defs` block must display nothing on every target. Rule 16 holds either way, but §12.4 needs the carve-out stated, and §6.7 should state that a defs block is never counted, ident or not.
3. **No minimum obligation for `pic`.** §12.4 lists `ref`, `file`, `link` and `eqn`, but a source-form `pic` must also mean something on plain text and Markdown targets. Suggest: display its counter label and caption, so a text reader knows a figure exists and can cite it.
4. **`pic :lang svg` is the injection hole one level up.** grap-svg removes its `svg { … }` pass-through because raw markup from an untrusted document reaching HTML output is script injection (grap-svg §3.2). §8.3 still admits verbatim SVG as a `pic` language. The HTML renderer must sanitise it to an allow-list of shape elements and attributes, or the format has the same hole the library just closed.
5. **Inline `eqn` heads.** In an inline node "the body begins at the first token not in key or value position", and `|` is the explicit separator. An inline expression beginning with `|` (absolute value, `{:eqn |x| < 1:}`) or with `:` collides with head parsing. Confirm the Phase 1 lexer's behaviour; the notation documents the `|` separator as the escape (`{:eqn | |x| < 1:}`).
6. **Content validation.** Should eqn and grap syntax errors be format-validation diagnostics, reported by `bccb validate` and the editor's F7, or render-time only? Recommend validation, so broken maths surfaces while editing rather than at Phase 7 render. That makes the validator depend on both crates, through a hook so the Phase 1 core crate itself stays free of them.
7. **`:data` cardinality.** `:data` names one table. A plot comparing two tables cannot be written without a second reference form, and named `copy` inside the grap body must not become one, since references hidden in a verbatim body would escape the validator. Recommend leaving `:data` single-valued until a real document needs more, then making it a list with names bound by ident (grap-svg §5.3).
8. **Header names.** BCCB skips `:header` rows before passing data, so grap sees columns only by number. `bccb table plot` can still use header names when generating grap source, because it runs on the BCCB side (grap-svg §8.4).
9. **Inline maths density.** §8.2 admits only one shorthand, backtick code, a decision measured on SICP. Mathematics is light in SICP. eqn-svg's test document, SICM chapter 5, names variables several times a sentence, so `{:eqn q:}` at that density may fail CAT. Measured on 11 October 2026 (eqn-svg §2.2). The chapter averages 1.4 inline expressions per paragraph. Marker overhead is a median 3.6% of prose bytes, rising to 19% at the 90th percentile. Recommendation: keep §8.2 with no maths shorthand, and revisit only if the hand-encoded §5.1 reads badly.
10. **Display blocks inside paragraphs (§8.1).** SICM's displays sit inside sentences: 252 of the 275 paragraphs after a display are continuations, and after code blocks it is 19 against 10. Proposal: a display `eqn` or `code` block with no blank line on either side belongs to the surrounding paragraph, and a blank line ends the paragraph, as in LaTeX. Footnote binding then works for lead-ins such as "So, from equation (5.3)," without new rules. §8.1 does not currently say whether a block marker line breaks a run of non-blank lines (`sicm-5.1-notes.md` §3.1).
11. **Section numbering for excerpts and per-chapter documents.** Chapter 5 held in its own document numbers its equations (1.1) unless the level-1 counter can start at 5. Recommend a member number in the corpus manifest (Phase 4), with `:start` on `section` as the fallback for standalone excerpts (`sicm-5.1-notes.md` §3.3).
