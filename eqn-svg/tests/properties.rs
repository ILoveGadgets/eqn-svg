//! Property tests of the pipeline's invariants (figure-base §10), through the checkers
//! in `common/invariants.rs`, which the fuzz targets share.
//!
//! The RNG seed is fixed, so a run is reproducible; `PROPTEST_CASES` sets the number
//! of cases (256 by default). A failure is saved to `eqn-svg/proptest-regressions/`
//! and replayed first on every later run.

mod common;

use common::r#gen::{
    any_text, corpus_defs_texts, defs_case, defs_text, defs_use, limits, limits_fitting_defs,
    mutated_corpus, valid_notation,
};
use common::invariants::{
    check_all, check_highlight, check_input_cut, check_latex_inert, check_outcome, check_spans,
    check_xml_balanced, scene_items,
};
use eqn_svg::{
    BuiltinMetrics, Defs, Diagnostic, FONT_SIZE, LatexOptions, LayoutOptions, Limits, Location,
    Origin, Outcome, Output, Severity, Span, Style, TokenClass, codes, highlight, parse,
};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, RngSeed};

fn config() -> ProptestConfig {
    ProptestConfig {
        rng_seed: RngSeed::Fixed(0xA6),
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/proptest-regressions/properties.txt"
        )))),
        ..ProptestConfig::default()
    }
}

fn style(display: bool) -> Style {
    if display {
        Style::Display
    } else {
        Style::Inline
    }
}

/// A source of several rows is a display; one row may be either.
fn style_for(source: &str, display: bool) -> Style {
    style(display || source.contains('\n'))
}

/// `check_all` over the corpus's definitions and the generator's own.
fn check_with_corpus(source: &str, style: Style, limits: &Limits) -> Result<(), String> {
    let texts = corpus_defs_texts();
    let texts: Vec<(Origin, &str)> = texts.iter().map(|(o, t)| (*o, t.as_str())).collect();
    check_all(&texts, source, style, limits)
}

fn corpus_defs() -> Defs {
    let texts = corpus_defs_texts();
    let texts: Vec<(Origin, &str)> = texts.iter().map(|(o, t)| (*o, t.as_str())).collect();
    Defs::compile(&[], &texts, &Limits::default())
        .unwrap()
        .value
}

proptest! {
    #![proptest_config(config())]

    /// Every source the grammar writes parses, and the whole pipeline holds on it.
    #[test]
    fn pipeline_holds_on_valid_notation(source in valid_notation(4), display in any::<bool>()) {
        let style = style_for(&source, display);
        let parsed = parse(&corpus_defs(), &source, style, &Limits::default());
        prop_assert!(parsed.is_ok(), "{source:?} does not parse: {:?}", parsed.err());
        prop_assert_eq!(check_with_corpus(&source, style, &Limits::default()), Ok(()));
    }

    #[test]
    fn pipeline_holds_on_mutated_corpus(source in mutated_corpus(), display in any::<bool>()) {
        let style = style_for(&source, display);
        prop_assert_eq!(check_with_corpus(&source, style, &Limits::default()), Ok(()));
    }

    #[test]
    fn pipeline_holds_on_any_text(source in any_text(), display in any::<bool>()) {
        prop_assert_eq!(check_with_corpus(&source, style(display), &Limits::default()), Ok(()));
    }

    /// Review Focus 1: a diagnostic from a definition is located in that definition's
    /// own text, by its origin, whether it is found when the defs compile or when a
    /// source uses them. Half the cases are defs that compile and a use that fails in a
    /// known body: the error must name that body's origin and lie on the very token,
    /// so a span relabelled as the source's is caught even where it fits the source.
    #[test]
    fn defs_errors_point_into_defs(case in defs_case(), display in any::<bool>()) {
        let texts = [(Origin(1), case.package.as_str()), (Origin(2), case.document.as_str())];
        let style = style_for(&case.source, display);
        prop_assert_eq!(check_all(&texts, &case.source, style, &Limits::default()), Ok(()));
        if let Some((origin, body, token)) = &case.expect {
            let defs = Defs::compile(&[], &texts, &Limits::default());
            prop_assert!(defs.is_ok(), "{case:?}: {:?}", defs.err());
            let errs = match parse(&defs.unwrap().value, &case.source, style, &Limits::default()) {
                Ok(_) => return Err(TestCaseError::fail(format!("{case:?} parses"))),
                Err(errs) => errs,
            };
            let text = if *origin == Origin(1) { &case.package } else { &case.document };
            let in_body = |d: &Diagnostic| match &d.location {
                Location::Source { origin: o, span } => {
                    let (start, end) = (span.start as usize, span.end as usize);
                    o == origin
                        && body.start <= start
                        && end <= body.end
                        && text.get(start..end) == Some(*token)
                }
                Location::Data { .. } => false,
            };
            prop_assert!(errs.iter().any(in_body), "{case:?}: {errs:?}");
        }
    }

    /// Review Focus 2: every limit at 0, 1, 2, a small value, its default and its
    /// maximum gives output or `limit.*` diagnostics, never a panic or a hang.
    #[test]
    fn limits_at_extremes(
        source in valid_notation(3),
        limits in prop_oneof![limits(), limits_fitting_defs()],
        display in any::<bool>(),
    ) {
        let style = style_for(&source, display);
        prop_assert_eq!(check_with_corpus(&source, style, &limits), Ok(()));
    }

    /// figure-base §10: a source that parses under some limits lays out under any
    /// limits, drawn on their own, within `max_items`, or stops at `limit.items` or
    /// `limit.depth`; under the default limits it always lays out.
    #[test]
    fn every_successful_parse_lays_out_within_limits(
        source in prop_oneof![valid_notation(4), mutated_corpus()],
        parse_limits in prop_oneof![Just(Limits::default()), limits_fitting_defs(), limits()],
        limits in prop_oneof![Just(Limits::default()), limits()],
        display in any::<bool>(),
    ) {
        let style = style_for(&source, display);
        let Ok(parsed) = parse(&corpus_defs(), &source, style, &parse_limits) else {
            return Ok(());
        };
        let opts = LayoutOptions {
            style,
            font_size: FONT_SIZE,
            metrics: &BuiltinMetrics,
            limits: limits.clone(),
        };
        match parsed.value.layout(&opts) {
            Ok(figure) => {
                let n = scene_items(&figure.value.scene.items);
                prop_assert!(
                    n <= u64::from(limits.max_items),
                    "{source:?}: {n} items over {}",
                    limits.max_items
                );
            }
            Err(errs) => {
                prop_assert!(limits != Limits::default(), "{source:?}: {errs:?}");
                prop_assert!(
                    errs.iter()
                        .all(|d| d.code == codes::LIMIT_ITEMS || d.code == codes::LIMIT_DEPTH),
                    "{source:?}: {errs:?}"
                );
            }
        }
    }
}

fn error_at(origin: u32, start: u32, end: u32) -> Diagnostic {
    Diagnostic::error(
        codes::BAD_CHAR,
        Origin(origin),
        Span { start, end },
        "planted",
    )
}

/// Review Focus 5: each checker rejects one planted bad input, and accepts its good
/// twin, so none of them passes everything.
#[test]
fn checkers_are_not_vacuous() {
    // Spans: off a char boundary, past the end, reversed, in the wrong origin's text,
    // in an origin that has no text, and a data location.
    let texts = [(Origin(0), "αβ"), (Origin(1), "define a { b }")];
    assert_eq!(
        check_spans(&[error_at(0, 0, 2), error_at(1, 0, 14)], &texts),
        Ok(())
    );
    for bad in [
        error_at(0, 0, 1),
        error_at(0, 0, 5),
        error_at(1, 3, 2),
        error_at(0, 0, 14),
        error_at(7, 0, 0),
    ] {
        assert!(
            check_spans(std::slice::from_ref(&bad), &texts).is_err(),
            "{bad:?}"
        );
    }
    // A span shifted off its token, by a byte or at its start only, one shifted past
    // the end of a defs text that ends at its last statement, and a defs span
    // relabelled as the source's. (A relabelled span that happens to sit on the
    // source's tokens is for `defs_errors_point_into_defs` to catch, by content.)
    let defs = "define abc { b }\ndefine c(x) { x)";
    let def_error = |origin, start, end| Diagnostic {
        code: codes::BAD_DEF,
        ..error_at(origin, start, end)
    };
    let texts = [(Origin(0), "wq(c) = dd"), (Origin(1), defs)];
    for good in [
        def_error(1, 7, 10),
        def_error(1, 32, 33),
        def_error(1, 0, 16),
    ] {
        assert_eq!(
            check_spans(std::slice::from_ref(&good), &texts),
            Ok(()),
            "{good:?}"
        );
    }
    for bad in [
        def_error(1, 8, 11),
        def_error(1, 8, 10),
        def_error(1, 33, 34),
        def_error(1, 1, 17),
        def_error(0, 7, 10),
    ] {
        assert!(
            check_spans(std::slice::from_ref(&bad), &texts).is_err(),
            "{bad:?}"
        );
    }
    // Only `limit.tokens` may span just a newline.
    let on_newline = |code| Diagnostic {
        code,
        ..error_at(1, 16, 17)
    };
    let texts_nl = [(Origin(0), "x"), (Origin(1), "define c(x) { x)\n")];
    assert_eq!(
        check_spans(&[on_newline(codes::LIMIT_TOKENS)], &texts_nl),
        Ok(())
    );
    for code in [codes::UNMATCHED_CLOSE, codes::BAD_DEF] {
        assert!(
            check_spans(&[on_newline(code)], &texts_nl).is_err(),
            "{code:?}"
        );
    }
    // A CR alone is a newline too, as the lexer reads it, and `limit.tokens` may stop
    // at one (fuzz finding, `eqn_lex`, minimised): the 2nd token of `a\rb`.
    let one = Limits {
        max_tokens: 1,
        ..Limits::default()
    };
    let cr = eqn_svg::lex::lex("a\rb", &one).unwrap_err();
    assert_eq!(cr[0].code, codes::LIMIT_TOKENS);
    assert_eq!(cr[0].location, error_at(0, 1, 2).location);
    assert_eq!(check_spans(&cr, &[(Origin(0), "a\rb")]), Ok(()));
    let on_cr = |code| Diagnostic {
        code,
        ..error_at(0, 1, 2)
    };
    assert!(check_spans(&[on_cr(codes::BAD_DEF)], &[(Origin(0), "a\rb")]).is_err());
    // After a text broken by a newline, the lexer reads on to the next quote, where
    // `highlight` ends the text at its line and reads the next line afresh, so their
    // tokens part (fuzz finding, `eqn_limits`, minimised): `limit.tokens` there stands on
    // the lexer's tokens only. Not before the break, and not for another code.
    let two = Limits {
        max_tokens: 2,
        ..Limits::default()
    };
    let broken = "\"a\nb\" c.";
    let found = eqn_svg::lex::lex(broken, &two).unwrap_err();
    let codes_found: Vec<_> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes_found, [codes::NEWLINE_IN_TEXT, codes::LIMIT_TOKENS]);
    assert_eq!(found[1].location, error_at(0, 7, 8).location);
    assert_eq!(check_spans(&found, &[(Origin(0), broken)]), Ok(()));
    let mut moved = found.clone();
    moved[1].code = codes::BAD_DEF;
    assert!(check_spans(&moved, &[(Origin(0), broken)]).is_err());
    assert!(check_spans(&found[1..], &[(Origin(0), broken)]).is_err());
    // Nor where the lexer stops at the broken text itself (fuzz finding, `eqn_lex`).
    let at_text = "x \"a\nb\"";
    let found = eqn_svg::lex::lex(at_text, &one).unwrap_err();
    assert_eq!(found[1].location, error_at(0, 2, 7).location);
    assert_eq!(check_spans(&found, &[(Origin(0), at_text)]), Ok(()));
    // A span that starts before the break still starts on a token: mid-word is refused.
    let xy = "xy \"a\nb\"";
    let mid_word = Diagnostic {
        code: codes::LIMIT_TOKENS,
        ..error_at(0, 1, 4)
    };
    let xy_found = eqn_svg::lex::lex(xy, &one).unwrap_err();
    assert_eq!(xy_found[0].code, codes::NEWLINE_IN_TEXT);
    let planted = [xy_found[0].clone(), mid_word];
    assert!(check_spans(&planted, &[(Origin(0), xy)]).is_err());
    // Neither half of a CRLF is a newline token of its own.
    for (start, end) in [(1, 2), (2, 3)] {
        let half = Diagnostic {
            code: codes::LIMIT_TOKENS,
            ..error_at(0, start, end)
        };
        assert!(
            check_spans(&[half], &[(Origin(0), "a\r\nb")]).is_err(),
            "{start}..{end}"
        );
    }
    let whole = Diagnostic {
        code: codes::LIMIT_TOKENS,
        ..error_at(0, 1, 3)
    };
    assert_eq!(check_spans(&[whole], &[(Origin(0), "a\r\nb")]), Ok(()));
    // But a limit before the break must still stand on highlight's tokens.
    let before = Diagnostic {
        code: codes::LIMIT_TOKENS,
        ..error_at(0, 0, 3)
    };
    let early = [found[0].clone(), before];
    assert!(check_spans(&early, &[(Origin(0), at_text)]).is_err());
    // The lexer's errors for a character and for a reserved sequence stand on
    // highlight's tokens too: each, shifted by a byte either way, is refused.
    for (source, code, start, end) in [
        ("ab#cd", codes::BAD_CHAR, 2, 3),
        ("ab{:cd", codes::RESERVED_SEQUENCE, 2, 4),
    ] {
        let found = eqn_svg::lex::lex(source, &Limits::default()).unwrap_err();
        assert_eq!(found.len(), 1, "{source:?}: {found:?}");
        assert_eq!(found[0].code, code);
        assert_eq!(found[0].location, error_at(0, start, end).location);
        assert_eq!(check_spans(&found, &[(Origin(0), source)]), Ok(()));
        for (start, end) in [(start - 1, end - 1), (start + 1, end + 1)] {
            let shifted = Diagnostic {
                code,
                ..error_at(0, start, end)
            };
            assert!(
                check_spans(&[shifted], &[(Origin(0), source)]).is_err(),
                "{source:?} {start}..{end}"
            );
        }
    }
    // Past a broken text they stand on the lexer's tokens, as `limit.tokens` does: the
    // `#` is inside highlight's second, unclosed text.
    let broken_bad = "\"a\nb\" #x";
    let found = eqn_svg::lex::lex(broken_bad, &Limits::default()).unwrap_err();
    let codes_found: Vec<_> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes_found, [codes::NEWLINE_IN_TEXT, codes::BAD_CHAR]);
    assert_eq!(check_spans(&found, &[(Origin(0), broken_bad)]), Ok(()));
    assert!(check_spans(&found[1..], &[(Origin(0), broken_bad)]).is_err());
    // An empty span sits where a token starts or ends, where a newline starts, or at
    // the end of its text; shifted into a word or onto a space, it is refused.
    let spaced = "define c { x }  \n";
    let texts_sp = [(Origin(0), "x"), (Origin(1), spaced)];
    for at in [0, 6, 7, 14, 16, 17] {
        assert_eq!(
            check_spans(&[def_error(1, at, at)], &texts_sp),
            Ok(()),
            "{at}"
        );
    }
    for at in [1, 3, 15] {
        assert!(
            check_spans(&[def_error(1, at, at)], &texts_sp).is_err(),
            "{at}"
        );
    }
    // Except layout's: it locates `limit.items` at the start of the source, even on a
    // space (fuzz finding, `eqn_limits`, after the empty-span rule), and nowhere else.
    let spaced = " + b";
    let tiny_items = Limits {
        max_items: 1,
        ..Limits::default()
    };
    let compiled = Defs::compile(&[], &[], &tiny_items).unwrap().value;
    let found = eqn_svg::render_svg_with(
        &compiled,
        spaced,
        Style::Display,
        &eqn_svg::SvgOptions::default(),
        &tiny_items,
    )
    .unwrap_err();
    assert_eq!(found[0].code, codes::LIMIT_ITEMS);
    assert_eq!(found[0].location, error_at(0, 0, 0).location);
    let texts_items = [(Origin(0), spaced)];
    assert_eq!(check_spans(&found, &texts_items), Ok(()));
    let at = |code, origin, start, end| Diagnostic {
        code,
        ..error_at(origin, start, end)
    };
    assert_eq!(
        check_spans(&[at(codes::LIMIT_DEPTH, 0, 0, 0)], &texts_items),
        Ok(())
    );
    for bad in [
        at(codes::LIMIT_ITEMS, 0, 1, 1),
        at(codes::LIMIT_ITEMS, 0, 3, 4),
        at(codes::BAD_FONT_SIZE, 0, 1, 2),
        at(codes::LIMIT_ITEMS, 1, 0, 0),
        at(codes::BAD_DEF, 0, 0, 0),
    ] {
        let texts = [(Origin(0), spaced), (Origin(1), "define a { b }")];
        assert!(
            check_spans(std::slice::from_ref(&bad), &texts).is_err(),
            "{bad:?}"
        );
    }
    // `limit.input` starts at the cut, rounded down to a char boundary.
    let input = |start, end| Diagnostic {
        code: codes::LIMIT_INPUT,
        ..error_at(0, start, end)
    };
    let tiny = Limits {
        max_input_bytes: 2,
        ..Limits::default()
    };
    let texts_in = [(Origin(0), "aβc")];
    assert_eq!(check_input_cut(&[input(1, 4)], &texts_in, &tiny), Ok(()));
    for bad in [input(2, 4), input(3, 4), input(0, 4)] {
        assert!(
            check_input_cut(std::slice::from_ref(&bad), &texts_in, &tiny).is_err(),
            "{bad:?}"
        );
    }
    // The whole-text codes must cover their text.
    let empty = Diagnostic {
        code: codes::EMPTY,
        ..error_at(0, 0, 3)
    };
    assert!(check_spans(&[empty], &texts).is_err());
    let data = Diagnostic {
        location: Location::Data {
            name: None,
            row: 0,
            field: 0,
        },
        ..error_at(0, 0, 0)
    };
    assert!(check_spans(&[data], &texts).is_err());

    // LaTeX: a command outside the allowlist, a foreign environment, `^^`, an
    // optional `[`, an unbalanced group, and `\mathaccent` with no code or another.
    assert_eq!(
        check_latex_inert(r#"\frac{a}{\mathaccent"705E{b}}"#),
        Ok(())
    );
    for bad in [
        r"\input{x}",
        r"\begin{verbatim}\end{verbatim}",
        "^^5c",
        r"\begin{aligned} \MoveEqLeft [a] \end{aligned}",
        r"\frac{a}{b",
        r"\left( a",
        r"\begin{matrix} a",
        r"\mathaccent",
        r#"\mathaccent"705E0{x}"#,
        r#"\mathaccent"7000{x}"#,
    ] {
        assert!(check_latex_inert(bad).is_err(), "{bad}");
    }

    // XML: misnesting, an unknown entity, a bare `&`, a forbidden character, text
    // outside the root, two roots, an unclosed tag, a `<` in an attribute and a
    // repeated attribute.
    assert_eq!(
        check_xml_balanced(r#"<a x="1 &amp; 2"><b/>&lt;&#955;&#x3bb;</a>"#),
        Ok(())
    );
    for bad in [
        "<a><b></a>",
        "<a>&nbsp;</a>",
        "<a>& b</a>",
        "<a>\u{1}</a>",
        "<a>\u{fffe}</a>",
        "x<a/>",
        "<a/><b/>",
        "<a>",
        "",
        r#"<a x="<"/>"#,
        r#"<a x="1" x="2"/>"#,
        "<a>&#0;</a>",
        "<a/>&amp;",
        "&lt;<a/>",
    ] {
        assert!(check_xml_balanced(bad).is_err(), "{bad:?}");
    }

    // Highlight: a gap, an overlap, an empty span, a split char and a span from
    // whitespace.
    let span = |start, end| (Span { start, end }, TokenClass::Variable);
    assert_eq!(check_highlight("a  βc", &highlight("a  βc")), Ok(()));
    for (source, spans) in [
        ("ab", vec![span(0, 1)]),
        ("ab", vec![span(0, 2), span(1, 2)]),
        ("ab", vec![span(0, 0), span(0, 2)]),
        ("β", vec![span(0, 1), span(1, 2)]),
        (" a", vec![span(0, 2)]),
        ("a", vec![span(0, 3)]),
    ] {
        assert!(
            check_highlight(source, &spans).is_err(),
            "{source:?} {spans:?}"
        );
    }

    // Outcomes: an `Err` with no error, and an `Ok` that carries one.
    let warning = Diagnostic {
        severity: Severity::Warning,
        ..error_at(0, 0, 0)
    };
    let ok: Outcome<()> = Ok(Output {
        value: (),
        warnings: vec![warning.clone()],
    });
    assert_eq!(check_outcome(&ok), Ok(()));
    let err: Outcome<()> = Err(vec![error_at(0, 0, 0)]);
    assert_eq!(check_outcome(&err), Ok(()));
    let no_error: Outcome<()> = Err(vec![warning]);
    let empty: Outcome<()> = Err(Vec::new());
    let ok_with_error: Outcome<()> = Ok(Output {
        value: (),
        warnings: vec![error_at(0, 0, 0)],
    });
    for bad in [no_error, empty, ok_with_error] {
        assert!(check_outcome(&bad).is_err(), "{bad:?}");
    }

    // The whole pipeline: a defs text in the source's origin is refused.
    assert!(
        check_all(
            &[(Origin(0), "function f")],
            "x",
            Style::Inline,
            &Limits::default()
        )
        .is_err()
    );
    assert_eq!(
        check_all(
            &[(Origin(1), "function f")],
            "f(x)",
            Style::Inline,
            &Limits::default()
        ),
        Ok(())
    );
}

/// `n` values of `strategy`, from a fixed seed.
fn sample<S: Strategy>(strategy: S, n: usize) -> Vec<S::Value> {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    (0..n)
        .map(|_| strategy.new_tree(&mut runner).unwrap().current())
        .collect()
}

/// Review Focus 5, for the inputs: the generators reach the parser and each outcome.
/// The grammar writes every construct; a mutated corpus source sometimes parses and
/// sometimes does not; and a defs text sometimes compiles, sometimes fails, and
/// sometimes fails only when a source uses it, located in the defs text.
#[test]
fn generators_are_not_vacuous() {
    let valid = sample(valid_notation(4), 500);
    for construct in [
        "(", "[", "{", "_", "^", "'", "/", "//", "sqrt", "hat", "abs(", "||", "‖", "col(", "row(",
        "pile(", "matrix(", "cases(", "left ", "right ", "sum", "D ", "del_", "sin", "\"", "mark",
        "lineup", "\n", "sq(", "pair(", "twopi", "bold", "script", "=", ",", ".", "del ", "∂",
        "script D", "bold D", "cot", "sec", "csc", "= -", ", -", "hat hat", "hat (", ")!",
        "langle ", "mono ", "frac(", "approx",
    ] {
        assert!(
            valid.iter().any(|s| s.contains(construct)),
            "no {construct:?}"
        );
    }
    // At least one source in ten reaches the LaTeX writer's primitive accents.
    let defs = corpus_defs();
    let primitive = valid
        .iter()
        .filter(|s| {
            parse(&defs, s, style_for(s, false), &Limits::default()).is_ok_and(|e| {
                e.value
                    .to_latex(&LatexOptions::default())
                    .contains("mathaccent")
            })
        })
        .count();
    assert!(primitive >= 50, "{primitive} of 500 reach \\mathaccent");

    let parses = |sources: &[String]| {
        sources
            .iter()
            .filter(|s| parse(&defs, s, Style::Display, &Limits::default()).is_ok())
            .count()
    };
    // The bounds are the SICM corpus's; without it the sources mutated are others.
    if common::sicm_dir().is_some() {
        let mutated = parses(&sample(mutated_corpus(), 500));
        assert!(
            (50..450).contains(&mutated),
            "{mutated} of 500 mutated sources parse"
        );
    }
    let text = parses(&sample(any_text(), 500));
    assert!((1..450).contains(&text), "{text} of 500 texts parse");

    let (mut compiled, mut refused, mut in_defs) = (0, 0, 0);
    for (text, source) in sample((defs_text(), defs_use()), 500) {
        let texts = [(Origin(1), text.as_str())];
        let Ok(defs) = Defs::compile(&[], &texts, &Limits::default()) else {
            refused += 1;
            continue;
        };
        compiled += 1;
        if let Err(errs) = parse(&defs.value, &source, Style::Inline, &Limits::default()) {
            let located = |d: &Diagnostic| {
                matches!(
                    d.location,
                    Location::Source {
                        origin: Origin(1),
                        ..
                    }
                )
            };
            in_defs += usize::from(errs.iter().any(located));
        }
    }
    assert!(
        compiled >= 100 && refused >= 100,
        "{compiled} compile, {refused} do not"
    );
    assert!(in_defs >= 10, "{in_defs} uses fail inside the defs");
}

/// Fuzz finding, `eqn_pipeline`, at the A6 gate: this input timed out (12 s) and its
/// 352-byte parent was an 11 s slow unit. A definition that uses its parameter many
/// times, nested three deep, expands this 355-byte input to 9.4 MB of SVG. That is
/// allowed: the library renders it in about 0.1 s in release, and `limit.tokens` bounds
/// the expansion. The time was the instrumented fuzz build running every entry point
/// twice, and checking 27 MB of output (`docs/notes/hardening.md`). So the checkers
/// must pass it, and a longer argument must meet `limit.output` and then
/// `limit.tokens`, not go on growing.
#[test]
fn a_nested_definition_expands_within_the_limits() {
    let defs = "define f(\tx) { x /1x xyT/au o1x x  \u{2032}x /1x x T/au o1x x T/au \
                omesta+1+0++++++000000T/au omega p\u{2211}h000+0+0++++++0000000000chi:00 x  \
                x /1x x T/au o1x x T/au omesta+0+0++++++000000T/au omega pb000000000/00csc000\
                *00:00000000000/000000x000000i thet-he00i thet-heta}";
    let texts = [(Origin(1), defs)];
    let source = |zeros: usize| format!("f(f(f(a{}-0000000)))", "0".repeat(zeros));
    let limits = Limits::default();
    let found = source(73);
    assert_eq!(check_all(&texts, &found, Style::Inline, &limits), Ok(()));

    let compiled = Defs::compile(&[], &texts, &limits).unwrap().value;
    let svg = |zeros| {
        eqn_svg::render_svg_with(
            &compiled,
            &source(zeros),
            Style::Inline,
            &eqn_svg::SvgOptions::default(),
            &limits,
        )
    };
    let big = svg(73).unwrap().value;
    assert!(big.len() > 9_000_000, "{}", big.len());
    let first_code = |zeros| svg(zeros).unwrap_err()[0].code;
    assert_eq!(first_code(831), codes::LIMIT_OUTPUT);
    assert_eq!(first_code(1000), codes::LIMIT_TOKENS);
}
