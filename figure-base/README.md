# figure-base

The foundation that the figure crates share: a scene display list (`Scene`, `Item`), an SVG writer (`to_svg`), text metrics (`Metrics`, `BuiltinMetrics`), the diagnostics model (`Diagnostic`, `Code`, `Outcome`), resource `Limits` with their `limit.*` codes, `math`, elementary functions that give equal bits on every platform, `rand`, a seeded generator (`SplitMix64`), and `format`, a deterministic `sprintf` subset.

It is `no_std` with `alloc`, does no I/O, holds no global state and has no unsafe code. Nothing panics on any input, and equal inputs give equal bytes. `math::MATH_VERSION` and `rand::PRNG_VERSION` change when the output of a function or the stream of the generator does. The port's provenance and measured accuracy are in `docs/notes/figure-maths.md`. The built-in metrics and font stacks are DejaVu, the owner's choice of 6 November 2026 (`docs/notes/font-choice.md`).

## Example

```rust
use figure_base::{Anchor, ColourRole, FontRole, Item, Paint, Point, Scene, SvgOptions, to_svg};

let scene = Scene {
    width: 40.0,
    height: 20.0,
    baseline: 15.0,
    items: vec![Item::Text {
        at: Point { x: 0.0, y: 15.0 },
        text: "x".into(),
        role: FontRole::MathItalic,
        size: 16.0,
        anchor: Anchor::Start,
        paint: Paint::Role(ColourRole::Foreground),
    }],
};
let svg = to_svg(&scene, &SvgOptions::default());
assert!(svg.starts_with("<svg"));
```

Run `cargo doc --open -p figure-base` for the API. The specification is `docs/specs/figure-base.md`.

## Licence

Apache-2.0: see `LICENSE` and `NOTICE` at the root of the repository. The crate is not published on crates.io yet.

The `math` module is ported from rust-lang/libm 0.2.16, which derives from musl and fdlibm. Its MIT licence, the musl copyright notice and the Sun Microsystems notice are in `LICENSE-libm`, and each ported file keeps its own origin line and notice.
