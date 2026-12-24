# eqn-svg

One notation for mathematics, written as SVG, MathML, LaTeX or Unicode text, with a syntax highlighter for editors. LaTeX output is maths-mode content for LaTeX 2e with `amsmath` and `mathtools`, under the default OT1 encoding. It needs a LaTeX release of 2020-02-02 or later (TeX Live 2020 on), whose kernel defines `\textquotesingle` and `\textasciigrave`, which quoted text uses for `'` and `` ` ``; an older one needs `\usepackage{textcomp}`.

The source, any definitions and the options are treated as untrusted: every resource is bounded by `Limits`, nothing panics, LaTeX is escaped so that no raw TeX passes through, and equal inputs give equal bytes. The crate is `no_std` with `alloc`. The built-in font is DejaVu, the owner's choice of 6 November 2026 (`docs/notes/font-choice.md`). The `eqnsvg` binary follows D67: a document on standard output is exact through a pipe and cleaned on a terminal.

## Example

```rust
use eqn_svg::{Defs, LatexOptions, Limits, Style, SvgOptions, parse, render_svg};

let defs = Defs::empty();
let expr = parse(&defs, "x^2 + y^2 = r^2", Style::Inline, &Limits::default())
    .unwrap()
    .value;
assert_eq!(expr.to_text(), "x² + y² = r²");
let tex = expr.to_latex(&LatexOptions::default());
assert!(tex.contains("x^{2}") && tex.contains("="));
let svg = render_svg(&defs, "x^2 + y^2 = r^2", Style::Inline, &SvgOptions::default())
    .unwrap()
    .value;
assert!(svg.starts_with("<svg") && svg.contains("aria-label=\"x² + y² = r²\""));
```

Run `cargo doc --open -p eqn-svg` for the API. The notation is in `docs/specs/eqn-notation.md` and the API outline in `docs/specs/eqn-svg-project-outline.md`; where the crate differs from the outline, section 8 of the design `docs/superpowers/specs/2026-11-01-eqn-grap-svg-design.md` in the `eqn-grap-dev` repository says how.

## Licence

Apache-2.0: see `LICENSE` and `NOTICE` at the root of the repository. The crate is not published on crates.io yet.
