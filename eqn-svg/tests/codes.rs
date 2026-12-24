//! The diagnostic catalogue: `eqn_svg::codes`.

mod common;

use common::scan::production_literals;
use eqn_svg::codes::ALL;
use eqn_svg::{
    Defs, Diagnostic, LayoutOptions, Limits, Origin, Style, SvgOptions, parse, render_svg_with,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn all_strings() -> Vec<&'static str> {
    ALL.iter().map(|c| c.0).collect()
}

#[test]
fn catalogue_is_sorted_and_unique() {
    let names = all_strings();
    assert!(
        names.windows(2).all(|w| w[0] < w[1]),
        "ALL must be sorted and without repeats: {names:?}"
    );
}

/// Every `.rs` file under `dir`, as (path, text).
fn rust_files(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            out.push((path, text));
        }
    }
}

/// A code-shaped fragment: `eqn.` or `limit.` and then a lowercase letter.
fn code_shaped(lit: &str) -> bool {
    ["eqn.", "limit."].iter().any(|p| {
        lit.match_indices(p)
            .any(|(at, _)| lit[at + p.len()..].starts_with(|c: char| c.is_ascii_lowercase()))
    })
}

/// The production lines of `text` that spell a code instead of using a constant.
fn stray_codes(text: &str) -> Vec<usize> {
    let (lits, concats) = production_literals(text);
    let mut lines: Vec<usize> = lits
        .into_iter()
        .filter(|(_, l)| code_shaped(l))
        .map(|(n, _)| n)
        .chain(concats)
        .collect();
    lines.dedup();
    lines
}

#[test]
fn the_scan_sees_through_evasions() {
    let seen = |t: &str| !stray_codes(t).is_empty();
    assert!(seen("fn f() { g(\"eqn.zzz\"); }"));
    assert!(seen("fn f() { g(r#\"limit.zzz\"#); }"));
    assert!(seen("fn f() { g(concat!(\"eqn\", \".zzz\")); }"));
    assert!(seen("fn f() { g(\"eqn.\\\n   zzz\"); }"));
    assert!(seen(
        "#[cfg(test)]\nmod t { fn a() { let _ = \"{\"; } }\nfn f() { g(\"eqn.zzz\"); }"
    ));
    assert!(seen(
        "#[cfg(test)]\nuse x::y;\nfn f() { g(\"limit.zzz\"); }"
    ));
    // What is allowed: comments, test modules, and text that is not a code.
    assert!(!seen(
        "// \"eqn.zzz\"\n/// \"limit.zzz\"\nfn f() { g(\"limits. x\"); }"
    ));
    assert!(!seen(
        "#[cfg(test)]\nmod t { fn a() { let _ = \"eqn.zzz\"; } }"
    ));
}

#[test]
fn every_code_in_source_is_catalogued() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let catalogues = [
        root.join("src/codes.rs"),
        root.join("../figure-base/src/codes.rs"),
    ];
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("../figure-base/src"), &mut files);

    let mut defined = BTreeSet::new();
    let mut bad = Vec::new();
    for (path, text) in &files {
        if catalogues.contains(path) {
            for (_, lit) in production_literals(text).0 {
                if code_shaped(&lit) {
                    defined.insert(lit);
                }
            }
        } else {
            for n in stray_codes(text) {
                bad.push(format!("{}:{n}", path.display()));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "use the constants in codes:\n{}",
        bad.join("\n")
    );
    let listed: BTreeSet<String> = all_strings().iter().map(|s| s.to_string()).collect();
    assert_eq!(defined, listed, "ALL and the constants differ");
}

fn run(defs: &str, source: &str, style: Style, limits: &Limits) -> Vec<Diagnostic> {
    let compiled = match Defs::compile(&[], &[(Origin(1), defs)], limits) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let mut out = compiled.warnings;
    match render_svg_with(
        &compiled.value,
        source,
        style,
        &SvgOptions::default(),
        limits,
    ) {
        Ok(o) => out.extend(o.warnings),
        Err(e) => out.extend(e),
    }
    out
}

fn src(source: &str) -> Vec<Diagnostic> {
    run("", source, Style::Inline, &Limits::default())
}

fn with_defs(defs: &str, source: &str) -> Vec<Diagnostic> {
    run(defs, source, Style::Inline, &Limits::default())
}

fn limited(source: &str, f: impl FnOnce(&mut Limits)) -> Vec<Diagnostic> {
    let mut l = Limits::default();
    f(&mut l);
    run("", source, Style::Inline, &l)
}

fn bad_font_size() -> Vec<Diagnostic> {
    let limits = Limits::default();
    let e = parse(&Defs::empty(), "x", Style::Inline, &limits)
        .unwrap()
        .value;
    let opts = LayoutOptions {
        style: Style::Inline,
        font_size: 0.0,
        metrics: &eqn_svg::BuiltinMetrics,
        limits,
    };
    e.layout(&opts).unwrap_err()
}

type Fire = fn() -> Vec<Diagnostic>;

/// One row per code that public input can raise.
const FIRES: &[(&str, Fire)] = &[
    ("eqn.ambiguous-root", || src("sqrt x_1")),
    ("eqn.bad-args", || {
        with_defs("define f(x, y) { x y }", "f(a)")
    }),
    ("eqn.bad-char", || src("a ~ b")),
    ("eqn.bad-def", || with_defs("define a0 { x }", "x")),
    ("eqn.bad-delimiter", || src("left a")),
    ("eqn.bad-font", || src("bold xy")),
    ("eqn.bad-font-size", bad_font_size),
    ("eqn.bad-frac", || src("frac(a + b)")),
    ("eqn.bad-mark", || src("lineup + x")),
    ("eqn.bad-matrix-row", || src("matrix(a, b)")),
    ("eqn.bad-script", || src("x^-1")),
    ("eqn.def-cycle", || with_defs("define a { a }", "x")),
    ("eqn.duplicate-def", || {
        with_defs("define a { x }\ndefine a { y }", "x")
    }),
    ("eqn.empty", || src("")),
    ("eqn.mismatched-close", || src("(a]")),
    ("eqn.missing-operand", || src("a +")),
    ("eqn.newline-in-text", || src("\"a\nb\"")),
    ("eqn.prime-after-script", || src("x_q'")),
    ("eqn.repeated-script", || src("x^a^b")),
    ("eqn.reserved-sequence", || src("{: a")),
    ("eqn.too-many-primes", || {
        src(&format!("x{}", "'".repeat(256)))
    }),
    ("eqn.unclosed-group", || src("(a")),
    ("eqn.unclosed-text", || src("\"abc")),
    ("eqn.unexpected-token", || src("a . b")),
    ("eqn.unmatched-close", || src("a)")),
    ("limit.depth", || src(&"(".repeat(100_000))),
    ("limit.input", || {
        src(&"x".repeat(Limits::default().max_input_bytes as usize + 1))
    }),
    ("limit.items", || limited("a + b", |l| l.max_items = 1)),
    ("limit.output", || {
        limited("x^2", |l| l.max_output_bytes = 1)
    }),
    ("limit.tokens", || limited("a b c d", |l| l.max_tokens = 2)),
];

/// Codes no public input raises, with the reason.
const UNREACHABLE: &[(&str, &str)] = &[
    (
        "eqn.source-too-large",
        "needs a source over 4 GiB, and limit.input refuses any text over max_input_bytes first",
    ),
    (
        "limit.steps",
        "reserved for grap; eqn-svg bounds expansion by limit.tokens and limit.depth",
    ),
];

#[test]
fn every_code_fires() {
    for (code, fire) in FIRES {
        let got = fire();
        assert!(
            got.iter().any(|d| d.code.0 == *code),
            "{code} did not fire; got {:?}",
            got.iter().map(|d| d.code.0).collect::<Vec<_>>()
        );
    }
    let mut covered: Vec<&str> = FIRES.iter().map(|r| r.0).collect();
    covered.extend(UNREACHABLE.iter().map(|r| r.0));
    covered.sort_unstable();
    assert_eq!(
        covered,
        all_strings(),
        "FIRES and UNREACHABLE must cover ALL"
    );
}
