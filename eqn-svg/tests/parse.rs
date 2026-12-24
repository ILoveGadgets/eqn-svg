use eqn_svg::symbols::SymClass;
use eqn_svg::{Defs, Limits, Location, Origin, Span, Style, parse};

fn declaring(names: &str) -> Defs {
    let source = format!("function {names}\noperator D");
    Defs::compile(&[], &[(Origin(1), &source)], &Limits::default())
        .unwrap()
        .value
}
fn defs() -> Defs {
    declaring("F L H K V C")
}
fn sx(src: &str) -> String {
    let out = parse(&defs(), src, Style::Inline, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"));
    out.value.to_sexp()
}
fn first_err(src: &str) -> eqn_svg::Diagnostic {
    match parse(&defs(), src, Style::Inline, &Limits::default()) {
        Ok(o) => panic!("{src}: parsed as {}", o.value.to_sexp()),
        Err(e) => e.into_iter().next().expect("at least one diagnostic"),
    }
}
fn code(src: &str) -> &'static str {
    first_err(src).code.0
}
fn span(src: &str) -> (u32, u32) {
    match first_err(src).location {
        Location::Source {
            span: Span { start, end },
            ..
        } => (start, end),
        other => panic!("{other:?}"),
    }
}

#[test]
fn spelling_of_the_tree() {
    assert_eq!(sx("x"), "x");
    assert_eq!(sx("12"), "12");
    assert_eq!(sx(r#""and x""#), "(text and x)");
    assert_eq!(sx("alpha"), "alpha");
    assert_eq!(sx("q''"), "(prime q 2)");
    assert_eq!(sx("x_i^2"), "(script x :sub i :sup 2)");
    assert_eq!(sx("x^2_i"), "(script x :sub i :sup 2)");
    assert_eq!(sx("a + b"), "(+ a b)");
    assert_eq!(sx("-a"), "(unary - a)");
    assert_eq!(sx("a/b"), "(frac a b)");
    assert_eq!(sx("a b"), "(times a b)");
    assert_eq!(sx("(a, b; c)"), r#"(fence "(" a "," b ";" c ")")"#);
    assert_eq!(sx("sqrt x"), "(sqrt x)");
    assert_eq!(sx("sum"), "(bigop sum)");
    assert_eq!(sx("sum_i^n"), "(bigop sum :lower i :upper n)");
    assert_eq!(sx("a = b"), "(seq a = b)");
}

#[test]
fn brief_groupings() {
    let cases: &[(&str, &str)] = &[
        (
            r#"del_1 F @ C_"H""#,
            "(@ (opapply (script del :sub 1) F) (script C :sub (text H)))",
        ),
        ("a * b c", "(times (* a b) c)"),
        ("a + b c", "(+ a (times b c))"),
        ("1/2 m v^2", "(times (frac 1 2) m (script v :sup 2))"),
        ("F(t, q')", r#"(apply F (fence "(" t "," (prime q 1) ")"))"#),
        ("p(a)", r#"(times p (fence "(" a ")"))"#),
        (
            "p'(del_1 F(t, q'))^(-1)",
            r#"(times (prime p 1) (script (fence "(" (apply (opapply (script del :sub 1) F) (fence "(" t "," (prime q 1) ")")) ")") :sup (group (unary - 1))))"#,
        ),
        (
            "L'(t, q')",
            r#"(apply (prime L 1) (fence "(" t "," (prime q 1) ")"))"#,
        ),
        (
            r#"C_"H"(t)"#,
            r#"(apply (script C :sub (text H)) (fence "(" t ")"))"#,
        ),
        (
            "K(w)(t; x', y')",
            r#"(apply (apply K (fence "(" w ")")) (fence "(" t ";" (prime x 1) "," (prime y 1) ")"))"#,
        ),
        ("(x+1)^2", r#"(script (fence "(" (+ x 1) ")") :sup 2)"#),
        ("x^(2n)", "(script x :sup (group (times 2 n)))"),
        ("(a+b)/(c+d)", "(frac (group (+ a b)) (group (+ c d)))"),
        (
            "(1/2 p_r^2)/m",
            "(frac (group (times (frac 1 2) (script p :sub r :sup 2))) m)",
        ),
        ("v = u.", "(seq v = u (punct .))"),
        (
            "{A^i, B_j}",
            r#"(fence "{" (script A :sup i) "," (script B :sub j) "}")"#,
        ),
        (
            "[p_x p_y] col(r cos theta; r sin theta)",
            r#"(times (fence "[" (times (script p :sub x) (script p :sub y)) "]") (stack col (row (times r (apply cos theta))) (row (times r (apply sin theta)))))"#,
        ),
        (
            "oint_(del R) sum_i p_i dq^i",
            "(times (bigop oint :lower (group (opapply del R))) (bigop sum :lower i) (script p :sub i) (script dq :sup i))",
        ),
        ("tilde J", "(accent tilde J)"),
        ("cos theta", "(apply cos theta)"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn brief_errors() {
    assert_eq!(code("(a"), "eqn.unclosed-group");
    assert_eq!(code("a)"), "eqn.unmatched-close");
    assert_eq!(code("(a]"), "eqn.mismatched-close");
    assert_eq!(code(&"(".repeat(100_000)), "limit.depth");
    assert_eq!(code(""), "eqn.empty");
    assert_eq!(code("  \n "), "eqn.empty");
    assert_eq!(code("x^"), "eqn.missing-operand");
}

#[test]
fn errors_point_at_the_bracket() {
    assert_eq!(span("x + (a"), (4, 5));
    assert_eq!(span("a)"), (1, 2));
    assert_eq!(span("(a]"), (2, 3));
    assert_eq!(span("("), (0, 1));
    assert_eq!(span("((a)"), (0, 1));
    assert_eq!(span("x + (a +"), (4, 5));
    assert_eq!(span("|x"), (0, 1));
    assert_eq!(span("a ||x"), (2, 4));
    assert_eq!(span("x^"), (2, 2));
}

#[test]
fn every_error_form() {
    assert_eq!(code(")"), "eqn.unmatched-close");
    assert_eq!(code("|a)|"), "eqn.unmatched-close");
    assert_eq!(code("(|a)"), "eqn.unclosed-group");
    assert_eq!(code("[a)"), "eqn.mismatched-close");
    assert_eq!(code("{a]"), "eqn.mismatched-close");
    assert_eq!(code("()"), "eqn.missing-operand");
    assert_eq!(code("a +"), "eqn.missing-operand");
    assert_eq!(code("* a"), "eqn.missing-operand");
    assert_eq!(code("a * -b"), "eqn.missing-operand");
    assert_eq!(code("a ="), "eqn.missing-operand");
    assert_eq!(code("= b"), "eqn.missing-operand");
    assert_eq!(code("a /"), "eqn.missing-operand");
    assert_eq!(code("x_)"), "eqn.unmatched-close");
    assert_eq!(code("(x_)"), "eqn.missing-operand");
    assert_eq!(code("(a,)"), "eqn.missing-operand");
    assert_eq!(code("(,a)"), "eqn.missing-operand");
    assert_eq!(code("hat"), "eqn.missing-operand");
    assert_eq!(code("sqrt"), "eqn.missing-operand");
    // A root takes an atom, and an operator is one only as a script.
    for src in [
        "sqrt +", "sqrt -", "sqrt - x", "sqrt *", "sqrt =", "sqrt xx", "sqrt //",
    ] {
        assert_eq!(code(src), "eqn.missing-operand", "{src}");
    }
    assert_eq!(sx("sqrt alpha"), "(sqrt alpha)");
    assert_eq!(sx("sqrt sqrt x"), "(sqrt (sqrt x))");
    assert_eq!(sx("sqrt star"), "(sqrt star)");
    assert_eq!(code("| |"), "eqn.missing-operand");
    assert_eq!(code("."), "eqn.missing-operand");
    assert_eq!(code("_x"), "eqn.missing-operand");
    assert_eq!(code("a . b"), "eqn.unexpected-token");
    assert_eq!(code("(a.)"), "eqn.unexpected-token");
    assert_eq!(code("matrix(a, b)"), "eqn.bad-matrix-row");
    assert_eq!(code("x^a^b"), "eqn.repeated-script");
    assert_eq!(code("sum_a_b"), "eqn.repeated-script");
    assert_eq!(
        code(&format!("x{}", "'".repeat(256))),
        "eqn.too-many-primes"
    );
    // Lexer errors come through unchanged.
    assert_eq!(code("a ~ b"), "eqn.bad-char");
}

#[test]
fn newlines_are_whitespace_inline() {
    assert_eq!(sx("a\n= b\r\n+ c\n\n"), sx("a = b + c"));
}

#[test]
fn empty_in_display_style_too() {
    let e = parse(&defs(), " \n", Style::Display, &Limits::default()).unwrap_err();
    assert_eq!(e[0].code.0, "eqn.empty");
}

#[test]
fn precedence_ladder() {
    let cases: &[(&str, &str)] = &[
        // Level 3 over 4 over 5 over 6 over 7 over 8 over 9.
        ("a @ b/c", "(@ a (frac b c))"),
        ("a * b @ c", "(* a (@ b c))"),
        ("a @ b * c", "(* (@ a b) c)"),
        ("a b @ c", "(times a (@ b c))"),
        ("a + b * c", "(+ a (* b c))"),
        ("a = b + c", "(seq a = (+ b c))"),
        // Left grouping.
        ("a/b/c", "(frac (frac a b) c)"),
        ("a @ b @ c", "(@ (@ a b) c)"),
        ("a * b * c", "(* (* a b) c)"),
        ("a - b + c", "(+ (- a b) c)"),
        // A flat chain of relations.
        ("a = b < c", "(seq a = b < c)"),
        ("a -> b to c", "(seq a -> b -> c)"),
        ("a != b prop c", "(seq a != b prop c)"),
        ("a in A = b", "(seq a in A = b)"),
        ("T : a mapsto b", "(seq T : a mapsto b)"),
        // `+-` is a sign, unary and binary, at the level of `+` and `-`.
        ("+-i", "(unary +- i)"),
        ("a +- b c", "(+- a (times b c))"),
        ("a + -b", "(+ a (unary - b))"),
        // Unary reaches over a whole juxtaposition, and only that.
        ("-a b + c", "(+ (unary - (times a b)) c)"),
        ("a - -b", "(- a (unary - b))"),
        ("+a", "(unary + a)"),
        ("a = -b", "(seq a = (unary - b))"),
        ("- - a", "(unary - (unary - a))"),
        // Commas are the loosest, and a sequence stays flat.
        ("a = b, c = d", "(seq a = b (punct ,) c = d)"),
        ("a, b; c", "(seq a (punct ,) b (punct ;) c)"),
        ("a,", "(seq a (punct ,))"),
        ("a;", "(seq a (punct ;))"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn operators() {
    let cases: &[(&str, &str)] = &[
        ("del_0 F = 0", "(seq (opapply (script del :sub 0) F) = 0)"),
        (
            "del_1 del_0 F_1",
            "(opapply (script del :sub 1) (opapply (script del :sub 0) (script F :sub 1)))",
        ),
        ("del F^2", "(opapply del (script F :sup 2))"),
        ("del_1 F/2", "(frac (opapply (script del :sub 1) F) 2)"),
        ("1/del x", "(frac 1 (opapply del x))"),
        ("del", "del"),
        ("del = 1", "(seq del = 1)"),
        ("nabla F", "(times nabla F)"),
        // `D`: operator status comes from the precedence example in section 2.
        ("D_s H", "(opapply (script D :sub s) H)"),
        (
            "D^2 V(R_0)",
            r#"(apply (opapply (script D :sup 2) V) (fence "(" (script R :sub 0) ")"))"#,
        ),
        (
            r#"D_s H @ C_"H" = D C_"H" * D_s H'"#,
            "(seq (@ (opapply (script D :sub s) H) (script C :sub (text H))) = (* (opapply D (script C :sub (text H))) (opapply (script D :sub s) (prime H 1))))",
        ),
        ("D", "D"),
        // An operator acts on the function, and the list applies what it gives.
        (
            "D(a)(b)",
            r#"(apply (opapply D (fence "(" a ")")) (fence "(" b ")"))"#,
        ),
        ("D a (b)", r#"(apply (opapply D a) (fence "(" b ")"))"#),
        (
            "del_1 F(x)",
            r#"(apply (opapply (script del :sub 1) F) (fence "(" x ")"))"#,
        ),
        (
            "del_1 del_0 F(x)",
            r#"(apply (opapply (script del :sub 1) (opapply (script del :sub 0) F)) (fence "(" x ")"))"#,
        ),
        // One list: the next `(` is a product, (5.265).
        (
            "D(a)(b)(c)",
            r#"(times (apply (opapply D (fence "(" a ")")) (fence "(" b ")")) (fence "(" c ")"))"#,
        ),
        (
            "D F(x)(y)",
            r#"(times (apply (opapply D F) (fence "(" x ")")) (fence "(" y ")"))"#,
        ),
        // A power on the term ends it, as for a name.
        (
            "D x^2 (y)",
            r#"(times (opapply D (script x :sup 2)) (fence "(" y ")"))"#,
        ),
        // A square bracket needs a declared name.
        ("D F[q]", r#"(apply (opapply D F) (fence "[" q "]"))"#),
        ("D x [q]", r#"(times (opapply D x) (fence "[" q "]"))"#),
        // Scripts after the list belong to the whole application.
        (
            "del_1 F(t)^2",
            r#"(script (apply (opapply (script del :sub 1) F) (fence "(" t ")")) :sup 2)"#,
        ),
        // An upright function under an operator.
        ("D cos x", "(opapply D (apply cos x))"),
        ("D sin(x)", r#"(apply (opapply D sin) (fence "(" x ")"))"#),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn application_heads() {
    let cases: &[(&str, &str)] = &[
        ("F (x)", r#"(apply F (fence "(" x ")"))"#),
        // A prime before a subscript goes on the base, and the head survives it.
        (
            "F'_1(x)",
            r#"(apply (script (prime F 1) :sub 1) (fence "(" x ")"))"#,
        ),
        ("F(x)^2", r#"(script (apply F (fence "(" x ")")) :sup 2)"#),
        ("F(x)'", r#"(prime (apply F (fence "(" x ")")) 1)"#),
        // A power ends the head.
        ("F^2(x)", r#"(times (script F :sup 2) (fence "(" x ")"))"#),
        (
            "F(x)^2(y)",
            r#"(times (script (apply F (fence "(" x ")")) :sup 2) (fence "(" y ")"))"#,
        ),
        // An undeclared name is not a head, whatever follows it.
        (
            "tilde J(x)",
            r#"(times (accent tilde J) (fence "(" x ")"))"#,
        ),
        ("Gamma[q]", r#"(times Gamma (fence "[" q "]"))"#),
        ("F[q]", r#"(apply F (fence "[" q "]"))"#),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn greek_may_be_declared() {
    let d = declaring("theta");
    let out = parse(&d, "theta(t)", Style::Inline, &Limits::default()).unwrap();
    assert_eq!(out.value.to_sexp(), r#"(apply theta (fence "(" t ")"))"#);
    assert_eq!(
        sx("theta(t)"),
        r#"(times theta (fence "(" t ")"))"#,
        "undeclared, it is multiplication"
    );
}

#[test]
fn upright_functions() {
    let cases: &[(&str, &str)] = &[
        ("cos(x)", r#"(apply cos (fence "(" x ")"))"#),
        ("cos^2 theta", "(apply (script cos :sup 2) theta)"),
        (
            "cos^2(x)",
            r#"(apply (script cos :sup 2) (fence "(" x ")"))"#,
        ),
        ("cos_a x", "(apply (script cos :sub a) x)"),
        ("sin cos x", "(apply sin (apply cos x))"),
        (
            "cos(x)^2",
            r#"(script (apply cos (fence "(" x ")")) :sup 2)"#,
        ),
        ("cos", "cos"),
        ("cos x y", "(times (apply cos x) y)"),
        ("cos x/2", "(frac (apply cos x) 2)"),
        (
            "2 cos^2 theta(t) - 1",
            r#"(- (times 2 (apply (script cos :sup 2) theta) (fence "(" t ")")) 1)"#,
        ),
        (
            "det(D hat C_t)",
            r#"(apply det (fence "(" (opapply D (script (accent hat C) :sub t)) ")"))"#,
        ),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn parentheses_dropped_only_as_a_whole_operand() {
    let cases: &[(&str, &str)] = &[
        // Only `(`.
        ("x^[a]", r#"(script x :sup (fence "[" a "]"))"#),
        ("[a]/2", r#"(frac (fence "[" a "]") 2)"#),
        ("{a}/2", r#"(frac (fence "{" a "}") 2)"#),
        // Only the outer pair.
        ("x^((a))", r#"(script x :sup (group (fence "(" a ")")))"#),
        // Only the whole operand.
        (
            "(x+1)^2/2",
            r#"(frac (script (fence "(" (+ x 1) ")") :sup 2) 2)"#,
        ),
        ("F(x)/2", r#"(frac (apply F (fence "(" x ")")) 2)"#),
        ("(a)'/2", r#"(frac (prime (fence "(" a ")") 1) 2)"#),
        // A list keeps its separators.
        (
            "R_(q^i, p_i)",
            "(script R :sub (group (seq (script q :sup i) (punct ,) (script p :sub i))))",
        ),
        ("(a = b)/2", "(frac (group (seq a = b)) 2)"),
        // Roots: the bar replaces the parentheses.
        ("sqrt(x+1)", "(sqrt (+ x 1))"),
        (
            "sqrt(2 I(t) alpha)",
            r#"(sqrt (times 2 I (fence "(" t ")") alpha))"#,
        ),
        ("sqrt[a]", r#"(sqrt (fence "[" a "]"))"#),
        ("sqrt x'", "(sqrt (prime x 1))"),
        ("sqrt(x)^2", "(script (sqrt x) :sup 2)"),
        // Roots are atoms, as operands.
        ("x^sqrt y", "(script x :sup (sqrt y))"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn scripts() {
    let cases: &[(&str, &str)] = &[
        ("q'^i", "(script (prime q 1) :sup i)"),
        ("p'_x", "(script (prime p 1) :sub x)"),
        ("x_(q')", "(script x :sub (group (prime q 1)))"),
        ("x_(q')^2", "(script x :sub (group (prime q 1)) :sup 2)"),
        ("s^star", "(script s :sup star)"),
        ("x^+", "(script x :sup +)"),
        ("x^=", "(script x :sup =)"),
        (r#"x_"a b""#, "(script x :sub (text a b))"),
        ("x_hat y", "(script x :sub (accent hat y))"),
        ("x^|y|", r#"(script x :sup (fence "|" y "|"))"#),
        (
            "(x_a)^2",
            r#"(script (fence "(" (script x :sub a) ")") :sup 2)"#,
        ),
        ("x_i^(2n)", "(script x :sub i :sup (group (times 2 n)))"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn accents_and_big_operators() {
    let cases: &[(&str, &str)] = &[
        ("hat C_t", "(script (accent hat C) :sub t)"),
        ("hat v'", "(prime (accent hat v) 1)"),
        ("a dot b", "(times a (accent dot b))"),
        ("hat bar x", "(accent hat (accent bar x))"),
        ("hat (a+b)", r#"(accent hat (fence "(" (+ a b) ")"))"#),
        (
            "sum_(i=0)^n x_i^2",
            "(times (bigop sum :lower (group (seq i = 0)) :upper n) (script x :sub i :sup 2))",
        ),
        ("int^b_a", "(bigop int :lower a :upper b)"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
}

#[test]
fn cross_is_a_product_and_star_an_atom() {
    assert_eq!(sx("a xx b"), "(xx a b)");
    assert_eq!(sx("a b xx c d"), "(times a (xx b c) d)");
    assert_eq!(sx("a star b"), "(times a star b)");
    assert_eq!(
        eqn_svg::symbols::symbol("star").unwrap().class(),
        SymClass::Ordinary
    );
    assert_eq!(sx("s^star"), "(script s :sup star)");
}

#[test]
fn a_prime_after_a_script_is_refused() {
    for src in ["x_q'", "x_(a)'", "x^2'", "F_1'(x)", "x_q'^2"] {
        assert_eq!(first_err(src).code.0, "eqn.prime-after-script", "{src}");
    }
    assert_eq!(sx("x'_q"), "(script (prime x 1) :sub q)");
    assert_eq!(sx("x_(q')"), "(script x :sub (group (prime q 1)))");
}

#[test]
fn a_sign_as_a_script_stops_there() {
    for src in [
        "x^-1", "x^+1", "x_-a", "x^- y", "x^-(1)", "x^= 2", "x^* y", "x_@ y", "x^-> y",
    ] {
        assert_eq!(first_err(src).code.0, "eqn.bad-script", "{src}");
    }
    assert_eq!(sx("x^= + 1"), "(+ (script x :sup =) 1)");
    assert_eq!(sx("x^star y"), "(times (script x :sup star) y)");
    assert_eq!(sx("x^-"), "(script x :sup -)");
    assert_eq!(sx("x^+ + 1"), "(+ (script x :sup +) 1)");
    assert_eq!(sx("x^(-1)"), "(script x :sup (group (unary - 1)))");
}

#[test]
fn a_bare_root_takes_no_script() {
    for src in ["sqrt x_1", "sqrt x^2", "sqrt x'_1", "sqrt 2^n"] {
        assert_eq!(first_err(src).code.0, "eqn.ambiguous-root", "{src}");
    }
    assert_eq!(sx("sqrt(x_1)"), "(sqrt (script x :sub 1))");
    assert_eq!(
        sx("(sqrt x)_1"),
        r#"(script (fence "(" (sqrt x) ")") :sub 1)"#
    );
    assert_eq!(sx("sqrt(x)'"), "(prime (sqrt x) 1)");
}

#[test]
fn a_solidus_keeps_its_parentheses() {
    assert_eq!(sx("a//b"), "(// a b)");
    assert_eq!(
        sx("(a+b)//(c)"),
        r#"(// (fence "(" (+ a b) ")") (fence "(" c ")"))"#
    );
    assert_eq!(sx("a b//c d"), "(times a (// b c) d)");
    assert_eq!(sx("a @ b//c"), "(@ a (// b c))");
    assert_eq!(sx("sqrt(k//m)"), "(sqrt (// k m))");
}

#[test]
fn fonts() {
    assert_eq!(sx("bold J"), "𝐉");
    assert_eq!(sx("bold z_1"), "(script 𝐳 :sub 1)");
    assert_eq!(sx("-bold 1"), "(unary - 𝟏)");
    assert_eq!(sx("script L_(j k)"), "(script ℒ :sub (group (times j k)))");
    assert_eq!(sx("x^(script T)"), "(script x :sup (group 𝒯))");
    // A letter keeps its role in any font.
    assert_eq!(sx("script D H"), "(opapply 𝒟 H)");
    assert_eq!(sx("bold D bold C"), "(opapply 𝐃 𝐂)");
    assert_eq!(
        sx(r#"script L(t, q)"#),
        r#"(apply ℒ (fence "(" t "," q ")"))"#
    );
    assert_eq!(sx("script Q(t)"), r#"(times 𝒬 (fence "(" t ")"))"#);
    for src in [
        "bold",
        "bold xy",
        "bold 12",
        "bold (x)",
        "bold alpha",
        "script a",
        "script 1",
    ] {
        assert_eq!(first_err(src).code.0, "eqn.bad-font", "{src}");
    }
    // A definition of the word comes first.
    let d = declaring("bold");
    let out = parse(&d, "bold(x)", Style::Inline, &Limits::default()).unwrap();
    assert_eq!(out.value.to_sexp(), r#"(apply bold (fence "(" x ")"))"#);
}

#[test]
fn what_may_head_an_application() {
    let d = declaring("F Q J G S");
    let sx = |src: &str| {
        parse(&d, src, Style::Inline, &Limits::default())
            .unwrap()
            .value
            .to_sexp()
    };
    // A label keeps the head, and a power ends it: (5.71), (5.315), (5.310).
    assert_eq!(
        sx("Q^i(z)"),
        r#"(apply (script Q :sup i) (fence "(" z ")"))"#
    );
    assert_eq!(
        sx("F_2^e(z)"),
        r#"(apply (script F :sub 2 :sup e) (fence "(" z ")"))"#
    );
    assert_eq!(
        sx("F^e_2(z)"),
        r#"(apply (script F :sub 2 :sup e) (fence "(" z ")"))"#
    );
    assert_eq!(
        sx("F^2 (z)"),
        r#"(times (script F :sup 2) (fence "(" z ")"))"#
    );
    assert_eq!(
        sx("F(x)^a (z)"),
        r#"(times (script (apply F (fence "(" x ")")) :sup a) (fence "(" z ")"))"#
    );
    // An accent keeps the head: (5.47), (5.123).
    assert_eq!(
        sx("tilde J(a)"),
        r#"(apply (accent tilde J) (fence "(" a ")"))"#
    );
    assert_eq!(
        sx("bar G_t(a)"),
        r#"(apply (script (accent bar G) :sub t) (fence "(" a ")"))"#
    );
    assert_eq!(
        sx("tilde x(a)"),
        r#"(times (accent tilde x) (fence "(" a ")"))"#
    );
    // A square bracket is an argument list after a function: (5.260).
    assert_eq!(sx("G[a, b]"), r#"(apply G (fence "[" a "," b "]"))"#);
    assert_eq!(
        sx("S_e[a](b)"),
        r#"(apply (apply (script S :sub e) (fence "[" a "]")) (fence "(" b ")"))"#
    );
    assert_eq!(sx("x[a]"), r#"(times x (fence "[" a "]"))"#);
    // A Poisson bracket is a function: (5.75). A plain group is not: (5.17).
    assert_eq!(
        sx("{f, g}(s)"),
        r#"(apply (fence "{" f "," g "}") (fence "(" s ")"))"#
    );
    assert_eq!(
        sx("(f)(s)"),
        r#"(times (fence "(" f ")") (fence "(" s ")"))"#
    );
}

#[test]
fn trailing_punctuation() {
    for (src, tail) in [
        ("a.", "(punct .)"),
        ("a,", "(punct ,)"),
        ("a;", "(punct ;)"),
    ] {
        assert_eq!(sx(src), format!("(seq a {tail})"));
    }
}

#[test]
fn dots_and_colon() {
    assert_eq!(sx("(a, ..., b)"), r#"(fence "(" a "," ... "," b ")")"#);
    assert_eq!(sx("a + cdots."), "(seq (+ a cdots) (punct .))");
    assert_eq!(sx("T : A -> B"), "(seq T : A -> B)");
}

#[test]
fn fences() {
    let cases: &[(&str, &str)] = &[
        ("|x| < 1", r#"(seq (fence "|" x "|") < 1)"#),
        ("||x||", r#"(fence "‖" x "‖")"#),
        ("‖x‖", r#"(fence "‖" x "‖")"#),
        ("V(||x||)", r#"(apply V (fence "(" (fence "‖" x "‖") ")"))"#),
        (
            "||x_1 - x_2||",
            r#"(fence "‖" (- (script x :sub 1) (script x :sub 2)) "‖")"#,
        ),
        ("|x||y|", r#"(times (fence "|" x "|") (fence "|" y "|"))"#),
        ("|x| |y|", r#"(times (fence "|" x "|") (fence "|" y "|"))"#),
        (
            "||x|| ||y||",
            r#"(times (fence "‖" x "‖") (fence "‖" y "‖"))"#,
        ),
        (
            "|(|x|)|",
            r#"(fence "|" (fence "(" (fence "|" x "|") ")") "|")"#,
        ),
        (
            "||a |b| c||",
            r#"(fence "‖" (times a (fence "|" b "|") c) "‖")"#,
        ),
        ("|x|^2", r#"(script (fence "|" x "|") :sup 2)"#),
        ("|a, b|", r#"(fence "|" a "," b "|")"#),
        ("|a + b|", r#"(fence "|" (+ a b) "|")"#),
        ("|-a|", r#"(fence "|" (unary - a) "|")"#),
        ("abs(x)", r#"(fence "|" x "|")"#),
        ("norm(x)", r#"(fence "‖" x "‖")"#),
        (
            "abs(a + abs(b))",
            r#"(fence "|" (+ a (fence "|" b "|")) "|")"#,
        ),
        ("abs", "abs"),
        ("norm x", "(times norm x)"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
    // Only bars that touch make a `‖`: a newline is whitespace.
    assert_eq!(code("|\n|a|\n|"), code("| |a| |"));
    assert_eq!(code("|\r\n|a|\r\n|"), code("| |a| |"));
    assert_eq!(code("| |a| |"), "eqn.missing-operand");
    assert_eq!(code("|x"), "eqn.unclosed-group");
    assert_eq!(code("||x|"), "eqn.unclosed-group");
    assert_eq!(code("||x"), "eqn.unclosed-group");
    // An unclosed `||` is located at both its bars, and `‖` at its one character.
    assert_eq!(span("||x"), (0, 2));
    assert_eq!(span("a + ||"), (4, 6));
    assert_eq!(span("‖x"), (0, 3));
    assert_eq!(span("|x"), (0, 1));
}

#[test]
fn stacks() {
    let cases: &[(&str, &str)] = &[
        ("col(t, q; p)", "(stack col (row t) (row q) (row p))"),
        ("pile(a, b)", "(stack pile (row a) (row b))"),
        (
            "row(p_x, p_y)",
            "(stack row (row (script p :sub x) (script p :sub y)))",
        ),
        ("matrix((a,b),(c,d))", "(stack matrix (row a b) (row c d))"),
        ("col(a)^2", "(script (stack col (row a)) :sup 2)"),
        ("col", "col"),
        ("col x", "(times col x)"),
        ("col (a)", "(stack col (row a))"),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src), *want, "{src}");
    }
    assert_eq!(code("col(a"), "eqn.unclosed-group");
    assert_eq!(span("col(a"), (3, 4));
    assert_eq!(code("col()"), "eqn.missing-operand");
}

#[test]
fn names_are_never_split() {
    assert_eq!(sx("dq"), "dq");
    assert_eq!(sx("sinx"), "sinx");
    assert_eq!(sx("2m"), "(times 2 m)");
    assert_eq!(sx("r^(-2.3)"), "(script r :sup (group (unary - 2.3)))");
    assert_eq!(sx("p v"), "(times p v)");
    assert_eq!(sx("pv"), "pv");
}

#[test]
fn unicode_means_the_same() {
    assert_eq!(sx("∂_1 F(t, q′)"), sx("del_1 F(t, q')"));
    assert_eq!(sx("H ∘ C_\"H\""), sx("H @ C_\"H\""));
    assert_eq!(sx("q″"), "(prime q 2)");
    assert_eq!(sx("√x"), "(sqrt x)");
}

/// Every source in the rules' tables and lists, up to section 6.
#[test]
fn every_rules_example_parses() {
    let sources = [
        "L",
        "phi",
        "q'",
        r#"C_"H""#,
        r#"H' = H @ C_"H" + K"#,
        "v = del_1 F(t, q') v'.",
        "F prop r^(1 - n),",
        "∂_1 F(t, q′)",
        r#"del_1 F @ C_"H""#,
        r#"D_s H @ C_"H" = D C_"H" * D_s H'"#,
        "a * b c",
        "a + b c",
        "1/2 m v^2",
        "alpha/2 x^2 cot theta",
        "-del_1 H(t, q, p)",
        "p v = p' (del_1 F(t, q'))^(-1) del_1 F(t, q') v' = p' v',",
        "(x+1)^2",
        "1/2 m (v')^2",
        "(del_1 F(t, q'))^(-1)",
        "x^(2n)",
        "R_(q^i, p_i)",
        "(a+b)/(c+d)",
        "(1/2 p_r^2)/m",
        "p^2/(2m)",
        "(-p + a P)^2/(2 m_1)",
        "x_i^2",
        "q'^i",
        "p'_x",
        "s^star",
        "F_1(t, x, y)",
        "f_(p')(t, q, q')",
        "F(t, q')",
        "L'(t, q', v')",
        r#"C_"H"(t, q', p')"#,
        "p' (del_1 F(t, q'))^(-1)",
        "K(Omega)(t; x', y', z'; p'_x, p'_y, p'_z)",
        "R(Omega)(t, q')",
        "del_0 F = 0",
        "del_2 L'(t, q', v')",
        "D_s H(t, q, p)",
        r#"D(C_"H" @ sigma')"#,
        "D^2 V(R_0)",
        "del_1 del_0 F_1",
        "(del_1 (del_2 F_1)_j)_i",
        "r cos theta",
        "x' cos(Omega t)",
        "2 cos^2 theta(t) - 1",
        "det(D hat C_t)",
        "sqrt(x+1)",
        "sqrt(2 I(t) alpha)",
        "sum_(i=0)^n x_i^2",
        "oint_(del R) sum_i p_i dq^i",
        "int_(x_0)^x",
        "hat v + vec u",
        "tilde J",
        "hat C_t",
        "p_r = hat r * vec p",
        r#"(t, q, p) = C_"H"(t, q', p')"#,
        "F_2(t; r, theta; p_x, p_y)",
        "[p_r, p_theta]",
        "{A^i, B_j}",
        "col(t, q, p)",
        "[row(p_x, p_y)] col(r cos theta; r sin theta)",
        "pile(a, b)",
        "matrix((a,b),(c,d))",
        "|x| < 1",
        "V(||x||)",
        "||x_1 - x_2||",
        "abs(x)",
        "norm(x)",
        "n(n+1)/2",
        "(n(n+1))/2",
        "f'_(q'_i)(t, q, p')",
        "p'_r^2/(2m)",
        "F_2^e(tau; q, t; p', p'_t)",
        "sqrt(k//m)",
        "L(t, q_e, v_e//v_t)",
        "(D q^i @ tau)//(D q^n @ tau)",
        "(D q^i @ tau)(D tau)",
        "m_1 a//(m_1 + m_2)",
        "del_(2,0) L'_e(tau; q_e, t; v_e, v_t)",
        "script D f(s)",
        r#"bold D bold C_"H"(s')"#,
        "sqrt((xi + R_0)^2 + eta^2)",
        "int^r L/r^2 dr",
        "sum_(i<j) f_(i j)(||x_i - x_j||)",
        "(sum_(j=0)^i m_j x_j)/(sum_(j=0)^i m_j)",
        "oint_(del R_(q^i, p_i)) p_i dq^i",
        "bar G_(t, q'_0, p'_0)(q', p')",
        "L(t, q, dot q)",
        "hat 1",
        "(q^0, ..., q^n)",
        "col(xi(t); eta(t)) = eta_0 col(0; 1)",
        "matrix((bold 0_(n xx n), bold 1_(n xx n)), (-bold 1_(n xx n), bold 0_(n xx n)))",
        r#"(t, q, p) = C_a(t, q', p') "and" (t, q', p') = C_b(t, q'', p'')"#,
        r#"-("the" p_x "such that" f(q_r, x; p^r, p_x) = E)."#,
        // Each declared name reads as application, the rest as multiplication.
        "Q^i(zeta_1)",
        "tilde J([a, b, c])",
        r#"({f, g} @ C_"H")(s')"#,
        r#"D(f @ C_"H")(s')"#,
        "Gamma[q_e, t]",
    ];
    for s in sources {
        sx(s);
    }
    // `n` is not a function, so the fraction takes only `(n+1)`.
    assert_eq!(sx("n(n+1)/2"), "(times n (frac (group (+ n 1)) 2))");
    assert_eq!(
        sx("(n(n+1))/2"),
        r#"(frac (group (times n (fence "(" (+ n 1) ")"))) 2)"#
    );
}

// Depth. Each case runs on the test's own thread, with its default stack.

#[test]
fn depth_every_recursive_path() {
    let n = 15_000; // At most five tokens each, inside `max_tokens`.
    for unit in [
        "(",
        "[",
        "{",
        "F(",
        "x^(",
        "x_(",
        "sum_(",
        "hat ",
        "- ",
        "+ ",
        "del ",
        "D ",
        "cos ",
        "sin(",
        "sqrt ",
        "sqrt(",
        "x^sqrt(",
        "x^hat(",
        "sqrt hat ",
        "a + (",
        "a * (",
        "a @ (",
        "a/(",
        "a b (",
        "a = (",
        "a, (",
        "(a, ",
        "col(",
        "matrix((",
        "abs(",
        "norm(",
        "|(",
        "(|",
        "- (",
        "del (",
        "hat (",
        "1/(1/",
        "del_(",
    ] {
        let src = unit.repeat(n);
        assert_eq!(code(&src), "limit.depth", "{unit}");
    }
}

#[test]
fn depth_every_chain_built_in_a_loop() {
    // Nothing recurses while these parse, but each builds a tree as deep as it is
    // long, which every later walk, and `Drop`, would have to descend.
    let n = 15_000; // At most six tokens each, inside `max_tokens`.
    for (head, link) in [
        ("a", " + a"),
        ("a", " - a"),
        ("a", " * a"),
        ("a", " @ a"),
        ("a", " / a"),
        ("F", "(a)"),
        ("F", "(a)'"),
        ("F", "(a)_b"),
    ] {
        let src = format!("{head}{}", link.repeat(n));
        assert_eq!(code(&src), "limit.depth", "{link}");
    }
}

#[test]
fn depth_chains_stacked_inside_brackets() {
    // Chains on chains: each is short, but the left spines add up.
    let chain = format!("{}a", "a + ".repeat(100));
    let mut src = chain.clone();
    for _ in 0..200 {
        src = format!("({src}) + {chain}");
    }
    assert_eq!(code(&src), "limit.depth");
}

#[test]
fn depth_a_wide_tree_is_not_deep() {
    let terms = vec!["a"; 40_000].join(" ");
    let out = parse(&defs(), &terms, Style::Inline, &Limits::default()).unwrap();
    assert!(out.value.to_sexp().starts_with("(times a a"));
    let items = vec!["a"; 40_000].join(", ");
    parse(
        &defs(),
        &format!("({items})"),
        Style::Inline,
        &Limits::default(),
    )
    .unwrap();
    let many = vec!["(a + b)"; 10_000].join(", ");
    parse(&defs(), &many, Style::Inline, &Limits::default()).unwrap();
}

#[test]
fn depth_up_to_the_limit_is_accepted() {
    let l = Limits::default();
    let n = l.max_depth as usize;
    let at = format!("{}a{}", "(".repeat(n), ")".repeat(n));
    parse(&defs(), &at, Style::Inline, &l)
        .unwrap()
        .value
        .to_sexp();
    let over = format!("{}a{}", "(".repeat(n + 1), ")".repeat(n + 1));
    assert_eq!(code(&over), "limit.depth");
    let small = Limits {
        max_depth: 2,
        ..Limits::default()
    };
    let e = parse(&defs(), "(((a)))", Style::Inline, &small).unwrap_err();
    assert_eq!(e[0].code.0, "limit.depth");
}

/// The ceiling holds whatever the caller asks for, on the stack a thread has by default.
#[test]
fn depth_has_a_ceiling_safe_on_a_small_stack() {
    let thread = std::thread::Builder::new().stack_size(2 * 1024 * 1024);
    let run = || {
        let huge = Limits {
            max_depth: u32::MAX,
            max_tokens: u32::MAX,
            ..Limits::default()
        };
        let d = defs();
        for (open, close) in [
            ("(", ")"),
            ("[", "]"),
            ("|(", ")|"),
            ("F(", ")"),
            ("x^(", ")"),
        ] {
            let src = format!("{}a{}", open.repeat(40_000), close.repeat(40_000));
            let e = parse(&d, &src, Style::Inline, &huge).unwrap_err();
            assert_eq!(e[0].code.0, "limit.depth", "{open}");
        }
        let chain = vec!["a"; 40_000].join(" + ");
        let e = parse(&d, &chain, Style::Inline, &huge).unwrap_err();
        assert_eq!(e[0].code.0, "limit.depth");
        // Up to the ceiling, every walk of the tree is safe too.
        let n = Limits::DEPTH_CEILING as usize;
        for (open, close, levels) in [("(", ")", n), ("|(", ")|", n / 2), ("F(", ")", n / 2)] {
            let src = format!("{}a{}", open.repeat(levels), close.repeat(levels));
            let e = parse(&d, &src, Style::Inline, &huge).unwrap().value;
            e.to_sexp();
            e.to_text();
            e.to_mathml(Style::Display);
        }
    };
    thread.spawn(run).unwrap().join().unwrap();
}

#[test]
fn a_lower_max_depth_than_the_ceiling_wins() {
    let l = Limits {
        max_depth: 3,
        ..Limits::default()
    };
    parse(&defs(), "(((a)))", Style::Inline, &l).unwrap();
    let e = parse(&defs(), "((((a))))", Style::Inline, &l).unwrap_err();
    assert_eq!(e[0].code.0, "limit.depth");
    assert!(e[0].message.contains("3 levels"), "{}", e[0].message);
}

#[test]
fn hostile_input_never_panics() {
    let alphabet: Vec<&str> = vec![
        "a", "F", "1", "\"t\"", "(", ")", "[", "]", "{", "}", "|", ",", ";", ".", "_", "^", "/",
        "'", "+", "-", "*", "@", "=", " ", "\n", "hat ", "sqrt ", "sum ", "del ", "cos ", "col",
        "matrix", "abs", "xx ", "D ", "‖", "″",
    ];
    let b = alphabet.len();
    let run = |s: &str| {
        if let Ok(o) = parse(&defs(), s, Style::Inline, &Limits::default()) {
            o.value.to_sexp();
        }
    };
    // Every short string, then a fixed sequence of longer ones.
    for len in 1..=3u32 {
        for mut i in 0..b.pow(len) {
            let mut s = String::new();
            for _ in 0..len {
                s.push_str(alphabet.get(i % b).copied().unwrap_or(""));
                i /= b;
            }
            run(&s);
        }
    }
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize
    };
    for _ in 0..100_000 {
        let mut s = String::new();
        for _ in 0..next() % 24 {
            s.push_str(alphabet.get(next() % b).copied().unwrap_or(""));
        }
        run(&s);
    }
}

/// `(delimited "<open>" "<close>" <inner>)`.
fn d(o: &str, c: &str, inner: &str) -> String {
    format!("(delimited \"{o}\" \"{c}\" {inner})")
}

#[test]
fn one_sided_brackets() {
    assert_eq!(sx("left { a"), d("{", ".", "a"));
    assert_eq!(sx("left [ a right )"), d("[", ")", "a"));
    assert_eq!(sx("a right }"), d(".", "}", "a"));
    // R2: at the top a span takes the rest of the row, separators and full stop too.
    assert_eq!(sx("left { a, b."), d("{", ".", &sx("a, b.")));
    // R3: a lone right at the top takes the row before it.
    assert_eq!(sx("a, b right }"), d(".", "}", &sx("a, b")));
    // R1: in a bracket, one item.
    assert_eq!(
        sx("(a, left [ b, c)"),
        format!("(fence \"(\" a \",\" {} \",\" c \")\")", d("[", ".", "b"))
    );
    assert_eq!(
        sx("pile(left { a, b)"),
        format!("(stack pile (row {}) (row b))", d("{", ".", "a"))
    );
    assert_eq!(
        sx("pile(a right ], b)"),
        format!("(stack pile (row {}) (row b))", d(".", "]", "a"))
    );
    // A closed span is an atom; the row goes on after it.
    assert_eq!(
        sx("left ( a right ) + b"),
        sx("q + b").replace("q", &d("(", ")", "a"))
    );
    // The |x| display.
    let s = sx(r#"|x| = left { cases((x, "if" x > 0), (0, "if" x = 0), (-x, "if" x < 0))"#);
    assert!(
        s.contains("(delimited \"{\" \".\" (stack cases (row x "),
        "{s}"
    );
    assert!(s.starts_with("(seq (fence \"|\" x \"|\")"), "{s}");
}

#[test]
fn cases_rows() {
    assert_eq!(sx("cases((a, b), (c))"), "(stack cases (row a b) (row c))");
    assert_eq!(code("cases(a, b)"), "eqn.bad-matrix-row");
    assert_eq!(code("cases()"), code("matrix()"));
    assert_eq!(code("cases(())"), code("matrix(())"));
}

#[test]
fn bad_delimiters() {
    for src in [
        "left a",
        "left |",
        "left",
        "left )",
        "right (",
        "a right",
        "a right |",
        "left { a right",
    ] {
        assert_eq!(code(src), "eqn.bad-delimiter", "{src}");
    }
    assert_eq!(span("x = left a"), (4, 8));
    assert_eq!(span("a right ‖"), (2, 7));
}

#[test]
fn spans_keep_existing_errors() {
    assert_eq!(code("a = left { b)"), "eqn.unmatched-close"); // Review Focus 1
    assert_eq!(code("a right } b"), "eqn.unexpected-token"); // R3
    assert_eq!(code("(a right } b)"), "eqn.unexpected-token");
    assert_eq!(code("left { a mark = b"), "eqn.bad-mark"); // R4
    assert_eq!(code("a mark = b right }"), "eqn.bad-mark");
    assert_eq!(code("left { right }"), "eqn.missing-operand");
}

#[test]
fn left_yields_to_a_declared_function() {
    // R5. `declaring` compiles `function <names>`; compare with a declared F.
    let defs = declaring("left F");
    let tree = |src: &str| {
        parse(&defs, src, Style::Inline, &Limits::default())
            .unwrap()
            .value
            .to_sexp()
    };
    assert_eq!(tree("left(x)"), tree("F(x)").replace("F", "left"));
}

#[test]
fn spans_in_a_bar_fence_reach_one_item() {
    // A `|` fence is a bracket for R1 and R3, as `(` is.
    assert_eq!(
        sx("|left [ a, b|"),
        format!("(fence \"|\" {} \",\" b \"|\")", d("[", ".", "a"))
    );
    assert_eq!(
        sx("|a right ], b|"),
        format!("(fence \"|\" {} \",\" b \"|\")", d(".", "]", "a"))
    );
    // A final `.` after a lone right at the top stays outside it.
    assert_eq!(
        sx("a right }."),
        format!("(seq {} (punct .))", d(".", "}", "a"))
    );
    assert_eq!(code("a right } . b"), "eqn.unexpected-token");
    // The bad mark is located at the mark.
    assert_eq!(span("a mark = b right }"), (2, 6));
}

#[test]
fn approx_gets_and_ddots() {
    assert_eq!(sx("x approx 1.6180"), "(seq x approx 1.6180)");
    assert_eq!(sx("a gets a + b"), "(seq a gets (+ a b))");
    assert_eq!(sx("x ≈ 1"), sx("x approx 1"));
    assert_eq!(sx("a ← b"), sx("a gets b"));
    assert_eq!(sx("⋱"), sx("ddots"));
    assert_eq!(sx("a + ddots + b"), "(+ (+ a ddots) b)");
}

#[test]
fn a_symbol_standing_alone() {
    assert_eq!(sx("mapsto"), "mapsto");
    assert_eq!(sx("@"), "@");
    for src in ["(mapsto)", "a, mapsto", "a = mapsto", "a = b\nmapsto"] {
        let style = if src.contains('\n') {
            Style::Display
        } else {
            Style::Inline
        };
        let err = parse(&defs(), src, style, &Limits::default()).unwrap_err();
        assert_eq!(err[0].code.0, "eqn.missing-operand", "{src}");
    }
    // It has no alignment point, inline or as the only row of a display.
    for style in [Style::Inline, Style::Display] {
        let out = parse(&defs(), "mapsto", style, &Limits::default()).unwrap();
        assert_eq!(out.value.rows()[0].mark, None);
    }
}

#[test]
fn a_lone_symbol_is_wide() {
    assert_eq!(sx("-"), "-");
    assert_eq!(sx("<"), "<");
    // Already a label before this change, and unchanged.
    assert_eq!(sx("x_mapsto"), "(script x :sub mapsto)");
}

#[test]
fn factorial_is_a_postfix_of_level_one() {
    assert_eq!(sx("n!"), "(factorial n)");
    assert_eq!(sx("(n - 1)!"), "(factorial (fence \"(\" (- n 1) \")\"))");
    assert_eq!(sx("n_k!"), "(factorial (script n :sub k))");
    assert!(
        sx("F(x)!").starts_with("(factorial (apply F "),
        "{}",
        sx("F(x)!")
    );
    assert_eq!(sx("n!!"), "(factorial (factorial n))");
    assert_eq!(sx("2 n!"), "(times 2 (factorial n))");
    assert_eq!(sx("n'!"), "(factorial (prime n 1))");
    sx("n! = n * (n - 1) * cdots * 3 * 2 * 1.");
    // A bare root takes its radicand as TeX's `\sqrt n!` does, so the `!` is the root's,
    // while a prime belongs to the radicand.
    assert_eq!(sx("sqrt n!"), "(factorial (sqrt n))");
    assert_eq!(sx("sqrt n'"), "(sqrt (prime n 1))");
    assert_eq!(sx("sqrt(n!)"), "(sqrt (factorial n))");
}

#[test]
fn a_script_after_a_factorial_is_an_error() {
    assert_eq!(code("n!^2"), "eqn.bad-script");
    assert_eq!(code("n!'"), "eqn.bad-script");
    assert_eq!(code("n!_k"), "eqn.bad-script");
    assert!(first_err("n!^2").message.contains("(n!)^2"));
}

#[test]
fn a_bang_with_no_term_before_it_is_missing_an_operand() {
    assert_eq!(code("!"), "eqn.missing-operand");
    assert_eq!(code("(!)"), "eqn.missing-operand");
    assert_eq!(code("a = !"), "eqn.missing-operand");
    assert_eq!(code("a + !"), "eqn.missing-operand");
}

#[test]
fn angle_brackets() {
    let e1 = "(fence \"⟨\" (script e :sub 1) \"⟩\")";
    assert_eq!(sx("langle e_1 rangle"), e1);
    assert_eq!(sx("⟨e_1⟩"), e1);
    assert_eq!(sx("langle a, b rangle"), "(fence \"⟨\" a \",\" b \"⟩\")");
    assert_eq!(code("langle a"), "eqn.unclosed-group");
    assert_eq!(code("langle a )"), "eqn.mismatched-close");
    assert_eq!(code("a rangle"), "eqn.unmatched-close");
    assert_eq!(code("langle rangle"), code("()"));
    assert_eq!(sx("left langle pile(a, b)"), d("⟨", ".", &sx("pile(a, b)")));
    assert_eq!(
        sx("pile(a, b) right rangle"),
        d(".", "⟩", &sx("pile(a, b)"))
    );
    assert_eq!(code("left rangle a"), "eqn.bad-delimiter");
    assert_eq!(code("right langle"), "eqn.bad-delimiter");
    // An angle bracket after a function is not its argument list.
    assert_eq!(sx("F langle x rangle"), "(times F (fence \"⟨\" x \"⟩\"))");
}

#[test]
fn faces_on_quoted_text() {
    assert_eq!(sx(r#"mono "(make-rat""#), "(text-mono (make-rat)");
    assert_eq!(
        sx(r#"italic "compilation of consequent""#),
        "(text-italic compilation of consequent)"
    );
    assert_eq!(sx(r#"bold "Theorem""#), "(text-bold Theorem)");
    assert_eq!(sx("bold J"), "𝐉");
    assert_eq!(
        sx(r#"langle italic "wire" rangle"#),
        r#"(fence "⟨" (text-italic wire) "⟩")"#
    );
    assert_eq!(sx(r#"mono "x"_1"#), "(script (text-mono x) :sub 1)");
    // Review Focus 4: a face word with the wrong operand.
    for src in [
        "mono x",
        "italic 1",
        r#"mono italic "x""#,
        "mono",
        "italic",
        r#"script "x""#,
        r#"mono bold "x""#,
    ] {
        assert_eq!(code(src), "eqn.bad-font", "{src}");
    }
    assert_eq!(span("mono x"), (0, 4));
    assert_eq!(span(r#"script "x""#), (0, 6));
}

#[test]
fn frac_is_a_fraction_with_no_parentheses() {
    assert_eq!(sx("sin frac(x/3)"), "(apply sin (frac x 3))");
    assert_eq!(sx("sin(x/3)"), "(apply sin (fence \"(\" (frac x 3) \")\"))");
    assert_eq!(sx("frac(a/b/c)"), "(frac (frac a b) c)");
    let sicp = sx("sin x = 3 sin frac(x/3) - 4 sin^3 frac(x/3)");
    assert_eq!(sicp.matches("(apply sin (frac x 3))").count(), 1, "{sicp}");
    assert!(
        sicp.contains("(apply (script sin :sup 3) (frac x 3))"),
        "{sicp}"
    );
    assert_eq!(sx("D frac(x/3)"), "(opapply D (frac x 3))");
}

#[test]
fn frac_wants_one_built_fraction() {
    for src in [
        "frac(a + b)",
        "frac(x//3)",
        "frac(a/b, c)",
        "frac(x/3)^2",
        "frac(x/3)_i",
        "frac(x/3)'",
    ] {
        assert_eq!(code(src), "eqn.bad-frac", "{src}");
    }
    assert_eq!(span("frac(a + b)"), (0, 4));
    assert_eq!(span("x + frac(x/3)^2"), (4, 8));
}

#[test]
fn frac_yields_to_a_declared_function() {
    let defs = declaring("frac");
    let out = parse(&defs, "frac(x)", Style::Inline, &Limits::default()).unwrap();
    assert_eq!(out.value.to_sexp(), "(apply frac (fence \"(\" x \")\"))");
}

#[test]
fn frac_refuses_a_factorial_after_it() {
    for src in ["frac(x/3)!", "sin frac(x/3)!"] {
        assert_eq!(code(src), "eqn.bad-frac", "{src}");
    }
    assert_eq!(span("frac(x/3)!"), (0, 4));
}
