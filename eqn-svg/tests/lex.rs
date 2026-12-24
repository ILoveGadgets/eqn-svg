use eqn_svg::lex::{TokKind, Token, lex};
use eqn_svg::symbols::{LargeOp, SymClass, is_upright_fn, symbol};
use eqn_svg::{Limits, Location, Origin, Span};

fn kinds(s: &str) -> Vec<TokKind> {
    lex(s, &Limits::default())
        .unwrap()
        .into_iter()
        .map(|t| t.kind)
        .collect()
}
fn toks(s: &str) -> Vec<Token> {
    lex(s, &Limits::default()).unwrap()
}
fn sp(start: u32, end: u32) -> Span {
    Span { start, end }
}

#[test]
fn unicode_and_ascii_forms_agree() {
    assert_eq!(kinds("del_1 F"), kinds("∂_1 F"));
    assert_eq!(kinds("q'"), kinds("q′"));
    assert_eq!(kinds("theta"), kinds("θ"));
    assert_eq!(kinds("H @ C"), kinds("H ∘ C"));
    assert_eq!(kinds("a * b"), kinds("a · b"));
    assert_eq!(kinds("a - b"), kinds("a − b"));
    assert_eq!(kinds("a xx b"), kinds("a × b"));
    assert_eq!(kinds("a ... b"), kinds("a … b"));
    assert_eq!(kinds("a cdots b"), kinds("a ⋯ b"));
    assert_eq!(kinds("a.").len(), 2);
    assert_eq!(kinds("a..").len(), 3);
    assert_eq!(kinds("a//b").len(), 3);
    assert_eq!(kinds("a/ /b").len(), 4);
    assert_eq!(kinds("a <= b >= c != d"), kinds("a ≤ b ≥ c ≠ d"));
    assert_eq!(kinds("a -> b"), kinds("a → b"));
    assert_eq!(kinds("a to b"), kinds("a -> b"));
    assert_eq!(kinds("F prop r"), kinds("F ∝ r"));
    assert_eq!(kinds("a in A"), kinds("a ∈ A"));
    assert_eq!(kinds("a mapsto b"), kinds("a ↦ b"));
    assert_eq!(kinds("a +- b"), kinds("a ± b"));
    assert_ne!(
        kinds("a + - b"),
        kinds("a +- b"),
        "`+-` is one token by adjacency"
    );
    assert_eq!(
        kinds("sum int oint prod oo nabla star"),
        kinds("∑ ∫ ∮ ∏ ∞ ∇ ⋆")
    );
    assert_eq!(kinds("sqrt x"), kinds("√ x"));
    assert_eq!(kinds("||x||"), kinds("‖x‖"));
}

#[test]
fn operators_are_syms_not_punct() {
    for s in ["+", "-", "=", "*", "@", "<", ">", "->", "<=", ">=", "!="] {
        let k = kinds(s);
        assert_eq!(k.len(), 1, "{s}");
        assert!(matches!(k[0], TokKind::Sym(_)), "{s}");
    }
}

#[test]
fn punct_set() {
    let k = kinds("( ) [ ] { } , ; . _ ^ / ' |");
    let want: Vec<TokKind> = "()[]{},;._^/'|".chars().map(TokKind::Punct).collect();
    assert_eq!(k, want);
}

#[test]
fn names_numbers_text() {
    assert_eq!(kinds("xy"), vec![TokKind::Name("xy".into())]);
    assert_eq!(
        kinds("2m"),
        vec![TokKind::Number("2".into()), TokKind::Name("m".into())]
    );
    assert_eq!(kinds("r^(-2.3)")[4], TokKind::Number("2.3".into()));
    assert_eq!(
        kinds("1."),
        vec![TokKind::Number("1".into()), TokKind::Punct('.')]
    );
    assert_eq!(
        kinds("1.5."),
        vec![TokKind::Number("1.5".into()), TokKind::Punct('.')]
    );
    assert_eq!(kinds(r#""and x""#), vec![TokKind::Text("and x".into())]);
    assert_eq!(toks(r#"C_"H""#)[2].span, sp(2, 5));
    assert_eq!(
        kinds("v'."),
        vec![
            TokKind::Name("v".into()),
            TokKind::Punct('\''),
            TokKind::Punct('.')
        ]
    );
}

#[test]
fn primes() {
    let p = TokKind::Punct('\'');
    assert_eq!(kinds("q″")[1..], [p.clone(), p.clone()]);
    assert_eq!(kinds("q‴")[1..], [p.clone(), p.clone(), p.clone()]);
    assert_eq!(kinds("q'''"), kinds("q‴"));
}

#[test]
fn double_bar_is_adjacent_pipes() {
    let t = toks("||x| |");
    assert_eq!(t[0].kind, TokKind::Punct('|'));
    assert_eq!(t[0].span.end, t[1].span.start);
    let t = toks("| |");
    assert_ne!(t[0].span.end, t[1].span.start);
    let t = toks("‖");
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].span.end, t[1].span.start);
}

#[test]
fn newlines() {
    let n = TokKind::Newline;
    assert_eq!(
        kinds("a\r\nb"),
        vec![
            TokKind::Name("a".into()),
            n.clone(),
            TokKind::Name("b".into())
        ]
    );
    assert_eq!(kinds("a\nb"), kinds("a\r\nb"));
    assert_eq!(kinds("a\rb"), kinds("a\r\nb"));
    assert_eq!(kinds("\r\n\r\n"), vec![n.clone(), n.clone()]);
    assert_eq!(toks("a\r\nb")[1].span, sp(1, 3));
    assert_eq!(kinds("a \t b").len(), 2);
}

#[test]
fn spans_are_byte_offsets() {
    assert_eq!(lex("θ x", &Limits::default()).unwrap()[1].span, sp(3, 4));
    assert_eq!(toks("θ")[0].span, sp(0, 2));
    assert_eq!(toks("a<=b")[1].span, sp(1, 3));
    assert_eq!(toks("a->b")[1].span, sp(1, 3));
}

#[test]
fn errors() {
    let e = lex(r#"C_"H"#, &Limits::default()).unwrap_err();
    assert_eq!(e[0].code.0, "eqn.unclosed-text");
    let e = lex("a é b # ∯", &Limits::default()).unwrap_err();
    assert_eq!(e.len(), 3);
    assert!(e.iter().all(|d| d.code.0 == "eqn.bad-char"));
    let lim = Limits {
        max_tokens: 3,
        ..Limits::default()
    };
    assert!(lex("a b c", &lim).is_ok());
    let e = lex("a b c d", &lim).unwrap_err();
    assert_eq!(e[0].code.0, "limit.tokens");
}

#[test]
fn symbol_api() {
    assert_eq!(symbol("theta").unwrap().glyph(), 'θ');
    assert_eq!(symbol("to"), symbol("->"));
    assert_eq!(
        symbol("sum").unwrap().class(),
        SymClass::BigOp(LargeOp::Sum)
    );
    assert_eq!(symbol("hat").unwrap().class(), SymClass::Accent);
    assert!(symbol("xy").is_none());
    assert!(is_upright_fn("sin") && is_upright_fn("det") && !is_upright_fn("F"));
}

#[test]
fn a_colon_may_not_touch_a_brace() {
    // Located over the whole sequence, brace included, as `highlight` marks it.
    for (src, span) in [
        ("{:a}", sp(0, 2)),
        ("{a:}", sp(2, 4)),
        ("{ a :}", sp(4, 6)),
        ("{: a}", sp(0, 2)),
        ("a {: b", sp(2, 4)),
        ("{:}", sp(0, 3)),
    ] {
        let e = lex(src, &Limits::default()).unwrap_err();
        assert_eq!(e[0].code.0, "eqn.reserved-sequence", "{src}");
        assert!(
            matches!(e[0].location, eqn_svg::Location::Source { span: s, .. } if s == span),
            "{src}: {:?}",
            e[0].location
        );
    }
    assert!(lex("{ a : b }", &Limits::default()).is_ok());
}

/// Fuzz finding (`eqn_lex`, minimised): a reserved sequence is one lexeme, as
/// `highlight` marks it, so neither of its braces is a token that `limit.tokens` can
/// stop at. The lexer used to push the `}` of `:}` as a token of its own, and `{` before
/// it saw the `:`, so a limit there pointed at half of `highlight`'s error token.
#[test]
fn a_reserved_sequence_holds_no_token() {
    let one = Limits {
        max_tokens: 1,
        ..Limits::default()
    };
    for (src, span) in [
        ("a :}", sp(2, 4)),
        ("a {:", sp(2, 4)),
        ("a {:}", sp(2, 5)),
        ("a {::}", sp(2, 4)),
    ] {
        let e = lex(src, &one).unwrap_err();
        let codes: Vec<&str> = e.iter().map(|d| d.code.0).collect();
        assert!(!codes.contains(&"limit.tokens"), "{src}: {e:?}");
        assert!(
            matches!(e[0].location, Location::Source { span: s, .. } if s == span),
            "{src}: {e:?}"
        );
    }
    // The minimised input, under the fuzz target's tiny limits: every span lies on a
    // token `highlight` gives.
    let tiny = Limits {
        max_tokens: 8,
        max_input_bytes: 64,
        ..Limits::default()
    };
    let src = "=p::p::::}";
    let e = lex(src, &tiny).unwrap_err();
    let tokens = eqn_svg::highlight(src);
    for d in &e {
        let Location::Source { span, .. } = d.location else {
            panic!("{d:?}");
        };
        assert!(tokens.iter().any(|(t, _)| t.start == span.start), "{d:?}");
        assert!(tokens.iter().any(|(t, _)| t.end == span.end), "{d:?}");
    }
}

#[test]
fn quoted_text_may_not_hold_a_reserved_sequence() {
    for (src, span) in [
        (r#"a "x{:y" b"#, sp(2, 8)),
        (r#""x:}y""#, sp(0, 6)),
        (r#""{:""#, sp(0, 4)),
        (r#"":}""#, sp(0, 4)),
    ] {
        let e = lex(src, &Limits::default()).unwrap_err();
        assert_eq!(e[0].code.0, "eqn.reserved-sequence", "{src}");
        assert!(matches!(
            e[0].location,
            eqn_svg::Location::Source { span: s, .. } if s == span
        ));
    }
    // The two characters must be adjacent, and only in this order.
    assert_eq!(kinds(r#""{ : }""#), vec![TokKind::Text("{ : }".into())]);
    assert_eq!(kinds(r#""}:""#), vec![TokKind::Text("}:".into())]);
}

#[test]
fn a_newline_in_text_is_an_error_at_the_newline() {
    for (src, start, end) in [
        ("\"a\nb\"", 2, 3),
        ("\"a\rb\"", 2, 3),
        ("\"a\r\nb\"", 2, 4),
        ("x \"\n\"", 3, 4),
    ] {
        let e = lex(src, &Limits::default()).unwrap_err();
        assert_eq!(e.len(), 1, "{src:?}");
        assert_eq!(e[0].code.0, "eqn.newline-in-text", "{src:?}");
        assert_eq!(
            e[0].location,
            Location::Source {
                origin: Origin(0),
                span: sp(start, end)
            }
        );
    }
}

#[test]
fn text_with_no_close_stays_unclosed_across_a_newline() {
    let e = lex("\"a\nb", &Limits::default()).unwrap_err();
    assert_eq!(e[0].code.0, "eqn.unclosed-text");
}

#[test]
fn a_bang_is_punctuation_and_bang_equals_is_one_token() {
    use TokKind::{Name, Punct, Sym};
    assert_eq!(kinds("n!"), [Name("n".into()), Punct('!')]);
    assert_eq!(kinds("n!=1").len(), 3);
    assert_eq!(kinds("n!=1")[1], Sym(symbol("!=").unwrap()));
    assert_eq!(
        kinds("n! = 1"),
        [
            Name("n".into()),
            Punct('!'),
            Sym(symbol("=").unwrap()),
            TokKind::Number("1".into())
        ]
    );
}

#[test]
fn angle_brackets() {
    assert_eq!(
        toks("langle e rangle")
            .iter()
            .map(|t| (t.kind.clone(), t.span))
            .collect::<Vec<_>>(),
        [
            (TokKind::Punct('⟨'), sp(0, 6)),
            (TokKind::Name("e".into()), sp(7, 8)),
            (TokKind::Punct('⟩'), sp(9, 15)),
        ]
    );
    assert_eq!(kinds("langle e rangle"), kinds("⟨e⟩"));
    assert_eq!(toks("⟨e⟩")[2].span, sp(4, 7));
    // Only the whole word: these are names.
    assert_eq!(kinds("langlex"), [TokKind::Name("langlex".into())]);
    assert_eq!(kinds("xrangle"), [TokKind::Name("xrangle".into())]);
}
