use eqn_svg::{Defs, Limits, Origin, Style, parse};

fn defs() -> Defs {
    Defs::compile(
        &[],
        &[(Origin(1), "function F L H K V C\noperator D")],
        &Limits::default(),
    )
    .unwrap()
    .value
}
fn in_style(src: &str, style: Style) -> String {
    parse(&defs(), src, style, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
        .to_text()
}
fn text(src: &str) -> String {
    in_style(src, Style::Inline)
}
fn display(src: &str) -> String {
    in_style(src, Style::Display)
}

#[test]
fn outline_values() {
    assert_eq!(text("x^2 + y^2"), "x² + y²");
    assert_eq!(text("sqrt(x+1)"), "√(x+1)");
    assert_eq!(text("alpha -> oo"), "α → ∞");
    assert_eq!(text("x^(2n)"), "x²ⁿ");
    assert_eq!(text("x^(q+1)"), "x^(q+1)");
    assert_eq!(text("(a+b)/(c+d)"), "(a+b)/(c+d)");
    assert_eq!(text("del_1 F(t, q')"), "∂₁F(t, q′)");
    assert_eq!(text("C_\"H\""), "C_H");
}

#[test]
fn spacing_comes_from_the_tree() {
    assert_eq!(text("a+b=c"), "a + b = c");
    assert_eq!(text("a<b"), "a < b");
    assert_eq!(text("a-b"), "a − b");
    assert_eq!(text("-a"), "−a");
    assert_eq!(text("F (x)"), "F(x)");
    assert_eq!(text("a @ b * c"), "a ∘ b · c");
    assert_eq!(text("[p_r, q; t]"), "[pᵣ, q; t]");
    assert_eq!(text("|x| < 1"), "|x| < 1");
    assert_eq!(text("||x_1 - x_2||"), "‖x₁ − x₂‖");
    assert_eq!(text("(x+1)^2"), "(x + 1)²");
    assert_eq!(text("a = b, c = d."), "a = b, c = d.");
}

#[test]
fn juxtaposition_stays_readable() {
    // `pv` is one name in the source, so two names keep their space.
    assert_eq!(text("p v"), "p v");
    assert_eq!(text("2m"), "2m");
    assert_eq!(text("2 3"), "2 3");
    assert_eq!(text("a 2"), "a 2");
    assert_eq!(text("p' v'"), "p′v′");
    assert_eq!(text("alpha x"), "αx");
    assert_eq!(text("p (a)"), "p(a)");
    assert_eq!(text("x^2 y"), "x²y");
    assert_eq!(text("1/2 m v^2"), "1/2 m v²");
    assert_eq!(text("alpha/2 x^2 cot theta"), "α/2 x² cot θ");
    assert_eq!(text("p del_1 F(t, q')"), "p ∂₁F(t, q′)");
    assert_eq!(text("del_1 F(t, q') v'"), "∂₁F(t, q′)v′");
    assert_eq!(text("del_1 F del_2 G"), "∂₁F ∂₂G");
    assert_eq!(text("a \"and\" b"), "a and b");
    assert_eq!(text("(a) \"and\" (b)"), "(a) and (b)");
    assert_eq!(text("a xx b"), "a × b");
    assert_eq!(text("a star b"), "a⋆b");
    assert_eq!(text("sum_i p_i"), "∑ᵢ pᵢ");
    assert_eq!(text("a sum_i b"), "a ∑ᵢ b");
    assert_eq!(text("a * b c"), "a · b c");
}

#[test]
fn functions_and_operators() {
    assert_eq!(text("r cos theta"), "r cos θ");
    assert_eq!(text("x' cos(Omega t)"), "x′ cos(Ωt)");
    assert_eq!(text("cos theta x"), "cos θ x");
    assert_eq!(text("sin x cos x"), "sin x cos x");
    assert_eq!(text("cos^2 theta"), "cos² θ");
    assert_eq!(text("K(Omega)(t; x')"), "K(Ω)(t; x′)");
    assert_eq!(text("D_s H(t, q, p)"), "DₛH(t, q, p)");
    assert_eq!(text("D C_\"H\""), "D C_H");
    assert_eq!(text("del_1 del_0 F_1"), "∂₁∂₀F₁");
    assert_eq!(text("D_q H"), "D_q H");
}

#[test]
fn scripts() {
    assert_eq!(text("x_i^2"), "xᵢ²");
    assert_eq!(text("x^2_i"), "xᵢ²");
    assert_eq!(text("q'^i"), "q′ⁱ");
    assert_eq!(text("p'_x"), "p′ₓ");
    assert_eq!(text("p_y"), "p_y");
    assert_eq!(text("x_q^2"), "x_q^2");
    assert_eq!(text("x_(a b)^2"), "x_(a b)²");
    assert_eq!(text("x_1^q"), "x₁^q");
    assert_eq!(text("F prop r^(1 - n),"), "F ∝ r¹⁻ⁿ,");
    assert_eq!(text("a in A"), "a ∈ A");
    assert_eq!(text("T : a mapsto b"), "T : a ↦ b");
    assert_eq!(text(r#"p dot q "-part""#), "p q̇-part");
    assert_eq!(text(r#"a "and" b"#), "a and b");
    assert_eq!(text(r#"sin x "-part""#), "sin x-part");
    assert_eq!(text(r#""and" "-part""#), "and-part");
    assert_eq!(text("+- i"), "±i");
    assert_eq!(text("a +- b"), "a ± b");
    assert_eq!(text("r^(-2.3)"), "r^(−2.3)");
    assert_eq!(text("(v')^2"), "(v′)²");
    assert_eq!(text("x^T"), "xᵀ");
    assert_eq!(text("x^(q)"), "x^(q)");
    assert_eq!(text("x^(y^2)"), "x^(y²)");
    assert_eq!(text("x_(i j)"), "x_(i j)");
    assert_eq!(text("R_(q^i, p_i)"), "R_(qⁱ,pᵢ)");
    assert_eq!(text("s^star"), "s^⋆");
    assert_eq!(text("x_(q')"), "x_(q′)");
    assert_eq!(text("f_(p')(t, q)"), "f_(p′)(t, q)");
    assert_eq!(text("x_\"H H\""), "x_(H H)");
    assert_eq!(text("x_\"\""), "x_()");
}

#[test]
fn a_bare_script_is_not_run_on() {
    assert_eq!(text("C_\"H\" x"), "C_H x");
    assert_eq!(text("x^q (a)"), "x^q (a)");
    assert_eq!(text("z_\"H\" (a)"), "z_H (a)");
    // Application is another matter: `C` is declared.
    assert_eq!(text("C_\"H\"(t, q')"), "C_H(t, q′)");
    assert_eq!(text("x^(q+1) y"), "x^(q+1)y");
}

#[test]
fn tight_text_does_not_run_on_from_an_open_script() {
    assert_eq!(text("sqrt(x^q + 1)"), "√(x^q + 1)");
    assert_eq!(text("(x_q + 1)/2"), "(x_q + 1)/2");
    assert_eq!(text("(C_\"H\" + 1)/2"), "(C_H + 1)/2");
    assert_eq!(text("(x^q * 2)/3"), "(x^q · 2)/3");
    assert_eq!(text("(x^q = 1)/2"), "(x^q = 1)/2");
    assert_eq!(text("(x^q, y)/2"), "(x^q, y)/2");
    // Only where the script is open.
    assert_eq!(text("sqrt(x^2 + 1)"), "√(x²+1)");
    assert_eq!(text("sqrt(x^(q+1) + 1)"), "√(x^(q+1)+1)");
    // A dropped group goes back on, for the same reason.
    assert_eq!(text("(x^q)/2"), "(x^q)/2");
    assert_eq!(text("2/(C_\"H\")"), "2/(C_H)");
    assert_eq!(text("(x^(q+1))/2"), "x^(q+1)/2");
}

#[test]
fn bar_fences_stay_apart_in_a_product() {
    assert_eq!(text("|a| |b|"), "|a| |b|");
    assert_eq!(text("a |b|"), "a |b|");
    assert_eq!(text("|a| b"), "|a| b");
    assert_eq!(text("a |b| c"), "a |b| c");
    assert_eq!(text("||a|| ||b||"), "‖a‖ ‖b‖");
    assert_eq!(text("|a|^2 b"), "|a|² b");
    assert_eq!(text("(a)(b)"), "(a)(b)");
}

#[test]
fn limits() {
    assert_eq!(text("sum_(i=0)^n x_i^2"), "∑ᵢ₌₀ⁿ xᵢ²");
    assert_eq!(text("oint_(del R) sum_i p_i"), "∮_(∂R) ∑ᵢ pᵢ");
    assert_eq!(text("int_(x_0)^x"), "∫_(x₀)ˣ");
}

#[test]
fn fractions_keep_what_the_line_needs() {
    assert_eq!(text("p^2/(2m)"), "p²/(2m)");
    assert_eq!(text("(1/2 p_r^2)/m"), "(1/2 p_r²)/m".replace("p_r", "pᵣ"));
    assert_eq!(text("(a)/(b)"), "a/b");
    assert_eq!(text("(x^2)/(F(y))"), "x²/F(y)");
    assert_eq!(text("a/(b/c)"), "a/(b/c)");
    assert_eq!(text("(a/b)/c"), "(a/b)/c");
    assert_eq!(text("a/b/c"), "a/b/c");
    assert_eq!(text("(del_1 F)/2"), "(∂₁F)/2");
    assert_eq!(text("(-a)/b"), "(−a)/b");
    assert_eq!(text("(n(n+1))/2"), "(n(n+1))/2");
    assert_eq!(text("F(x)/2"), "F(x)/2");
    assert_eq!(text("(a, b)/c"), "(a,b)/c");
    assert_eq!(text("1/\"a b\""), "1/(a b)");
}

#[test]
fn roots() {
    assert_eq!(text("sqrt x"), "√x");
    assert_eq!(text("sqrt(x)"), "√x");
    assert_eq!(text("sqrt 2"), "√2");
    assert_eq!(text("sqrt x'"), "√x′");
    assert_eq!(text("sqrt(2 I(t) alpha)"), "√(2I(t)α)");
    assert_eq!(text("sqrt(x^2)"), "√(x²)");
    assert_eq!(text("(sqrt x)^2"), "(√x)²");
    assert_eq!(text("sqrt(x)'"), "(√x)′");
    assert_eq!(text("sqrt(a, b)"), "√(a,b)");
    assert_eq!(text("sqrt x y"), "√x y");
    assert_eq!(text("2 sqrt x"), "2√x");
    assert_eq!(text("sqrt [a]"), "√[a]");
    assert_eq!(text("sqrt(x+1) y"), "√(x+1)y");
}

#[test]
fn accents() {
    assert_eq!(text("hat v + vec u"), "v\u{302} + u\u{20d7}");
    assert_eq!(text("tilde J"), "J\u{303}");
    assert_eq!(text("dot x"), "x\u{307}");
    assert_eq!(text("bar x"), "x\u{304}");
    assert_eq!(text("hat dot x"), "x\u{307}\u{302}");
    assert_eq!(text("hat C_t"), "C\u{302}ₜ");
    assert_eq!(text("hat(a+b)"), "hat(a + b)");
    assert_eq!(text("hat sin"), "hat sin");
}

#[test]
fn stacks_keep_their_source_form() {
    assert_eq!(text("col(t, q, p)"), "col(t, q, p)");
    assert_eq!(text("pile(a, b)"), "pile(a, b)");
    assert_eq!(text("matrix((a,b),(c,d))"), "matrix((a, b), (c, d))");
    assert_eq!(
        text("[row(p_x, p_y)] col(a; b)"),
        "[row(pₓ, p_y)] col(a, b)"
    );
}

#[test]
fn primes() {
    assert_eq!(text("q''"), "q″");
    assert_eq!(text("q'''"), "q‴");
    assert_eq!(text("q''''"), "q′′′′");
    assert_eq!(text("\"a b\"'"), "(a b)′");
}

#[test]
fn inline_rows_ignore_marks() {
    assert_eq!(text("a mark = b"), "a = b");
    assert_eq!(text("a\n= b"), "a = b");
}

#[test]
fn one_row_is_not_indented() {
    assert_eq!(display("a + b"), "a + b");
    assert_eq!(display("a = b"), "a = b");
    assert_eq!(display("a mark = b"), "a = b");
    assert_eq!(display("= b"), "= b");
}

#[test]
fn rows_align_at_the_mark() {
    let src = "p' = del_2 L'(t, q', v')\n   = del_2 L(t, F(t, q'), del_0 F(t, q') + del_1 F(t, q') v') del_1 F(t, q')\n   = p del_1 F(t, q'),";
    assert_eq!(
        display(src),
        "p′ = ∂₂L′(t, q′, v′)\n   = ∂₂L(t, F(t, q′), ∂₀F(t, q′) + ∂₁F(t, q′)v′) ∂₁F(t, q′)\n   = p ∂₁F(t, q′),"
    );
    assert_eq!(display("a = b\nabc = d"), "a   = b\nabc = d");
    assert_eq!(
        display("(x+1)^2 mark = (x+1)(x+1)\nlineup = x^2 + 2x + 1"),
        "(x + 1)² = (x + 1)(x + 1)\n         = x² + 2x + 1"
    );
    assert_eq!(display("a = b mark = c\n= d"), "a = b = c\n      = d");
    assert_eq!(display("a mark < b\nabc mark > c"), "a   < b\nabc > c");
}

#[test]
fn padding_counts_what_shows() {
    // A combining mark takes no column.
    assert_eq!(display("hat v = b\nab = c"), "v\u{302}  = b\nab = c");
}

#[test]
fn a_first_row_stands_alone() {
    assert_eq!(
        display("H'(t, q', p')\n  = p' v' - L'(t, q', v')\n  = p v"),
        "H′(t, q′, p′)\n  = p′v′ − L′(t, q′, v′)\n  = p v"
    );
    assert_eq!(display("a\nbcd = e\n= f"), "a\nbcd = e\n    = f");
}

#[test]
fn a_row_with_neither_relation_nor_operator_stands_alone() {
    assert_eq!(display("a\nb\nc"), "a\nb\nc");
    assert_eq!(display("abcd = b\nc"), "abcd = b\nc");
    // (5.113): each new left side starts at the margin, and its `=` sits under it.
    assert_eq!(display("a\n= b\nc\n= d"), "a\n  = b\nc\n  = d");
}

#[test]
fn a_solidus_is_tight() {
    assert_eq!(text("a//b"), "a/b");
    assert_eq!(text("(a + b)//(c + d)"), "(a + b)/(c + d)");
    assert_eq!(text("x_q//y"), "x_q / y");
}

#[test]
fn a_differential_opens_a_factor() {
    assert_eq!(text("p_i d q^i"), "pᵢ d qⁱ");
    assert_eq!(text("d t d E"), "d t d E");
}

#[test]
fn fonts_and_dots() {
    assert_eq!(text("bold J_n"), "𝐉ₙ");
    assert_eq!(text("bold D bold C"), "𝐃𝐂");
    assert_eq!(text("script L_(1, 2)"), "ℒ_(1,2)");
    assert_eq!(text("(a, ..., b)"), "(a, …, b)");
    assert_eq!(text("a + cdots."), "a + ⋯.");
    assert_eq!(text("T : A -> B"), "T : A → B");
    assert_eq!(text("a xx b"), "a × b");
}

#[test]
fn continuations_sit_at_the_right_hand_side() {
    let src = "H'(t, q', p') = H(t, F(t, q'), p' (del_1 F(t, q'))^(-1))\n                - (p' (del_1 F(t, q'))^(-1)) del_0 F(t, q').";
    assert_eq!(
        display(src),
        "H′(t, q′, p′) = H(t, F(t, q′), p′(∂₁F(t, q′))⁻¹)\n                − (p′(∂₁F(t, q′))⁻¹) ∂₀F(t, q′)."
    );
    assert_eq!(display("a = b\n+ c\n- d"), "a = b\n    + c\n    − d");
}

#[test]
fn every_shape_of_leading_operator_is_binary() {
    assert_eq!(display("a = b\n- y"), "a = b\n    − y");
    assert_eq!(display("a = b\n- y + d"), "a = b\n    − y + d");
    assert_eq!(display("a = b\n- y d"), "a = b\n    − y d");
    assert_eq!(display("a = b\n- y, d"), "a = b\n    − y, d");
    assert_eq!(display("a = b\n- - y"), "a = b\n    − −y");
    assert_eq!(display("a = b\n+ y + d - e"), "a = b\n    + y + d − e");
}

#[test]
fn a_continuation_with_its_own_relation_aligns_there() {
    assert_eq!(display("a = b\n- y = d"), "a   = b\n− y = d");
}

#[test]
fn a_continuation_with_no_anchor_takes_the_fixed_indent() {
    assert_eq!(display("a\n- y"), "a\n  − y");
    assert_eq!(display("a = b.\n- y"), "a = b.\n  − y");
    assert_eq!(display("a = b.\n- y\n- z"), "a = b.\n  − y\n  − z");
    assert_eq!(display("a = b\n+ c.\n- d"), "a = b\n    + c.\n  − d");
    assert_eq!(display("a = b\nc\n- d"), "a = b\nc\n  − d");
}

#[test]
fn a_comma_keeps_the_anchor() {
    assert_eq!(display("a = b,\n- y"), "a = b,\n    − y");
}

#[test]
fn the_deepest_trees_do_not_overflow() {
    for (open, close) in [
        ("(", ")"),
        ("sqrt(", ")"),
        ("x^(", ")"),
        ("(", ")/2"),
        ("-", ""),
    ] {
        let parses = |n: usize| {
            let src = format!("{}a{}", open.repeat(n), close.repeat(n));
            let e = parse(&defs(), &src, Style::Inline, &Limits::default());
            e.ok().map(|o| o.value)
        };
        let deepest = (1..=256).rev().find_map(parses).unwrap();
        assert!(!deepest.to_text().is_empty());
    }
}

#[test]
fn padding_does_not_grow_as_the_square() {
    let left = "a".repeat(100_000);
    let src = format!("\"{left}\" = b{}", "\n= c".repeat(10_000));
    let out = display(&src);
    assert!(out.len() < 200_000, "{}", out.len());
    assert!(out.ends_with("\n  = c"));
    assert!(out.contains(" = b\n"));
}

#[test]
fn a_first_row_may_go_on_from_an_earlier_equation() {
    assert_eq!(display("lineup + x"), "+ x");
    assert_eq!(display("+ x"), "+x");
}

#[test]
fn one_sided_brackets_and_cases_in_source_form() {
    assert_eq!(
        text("left [ pile(a, b) right )"),
        "left [ pile(a, b) right )"
    );
    assert_eq!(text("left { a"), "left { a");
    assert_eq!(text("a right }"), "a right }");
    assert_eq!(text("cases((a, b), (c))"), "cases((a, b), (c))");
}

#[test]
fn one_sided_brackets_read_back_as_written() {
    for src in [
        r#"|x| = left { cases((x, "if" x > 0), (0, "if" x = 0), (-x, "if" x < 0))"#,
        "left ( a right ) b + c",
        "sqrt left ( a",
        "x^left [ a",
        "(a, left [ b, c)",
        "a, b right }.",
    ] {
        let once = text(src);
        assert_eq!(text(&once), once, "{src}");
    }
}

/// The tree of `src`, read with the same definitions as `text`.
fn tree(src: &str) -> String {
    parse(&defs(), src, Style::Inline, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
        .to_sexp()
}

#[test]
fn spans_keep_their_reach_through_text() {
    for src in [
        "x^left [ a + b, c",
        "sqrt left ( a, b",
        "(x^left [ b + c, d)",
        "left ( a right ) b",
        "left { a right ] c, d right )",
        "x^(a right })",
        "left [ pile(a, b) right )",
        "cases((a, b), (c))",
        // A span from inside a bracket keeps its parentheses, which bound its reach.
        "sqrt(left ( a) b",
        "sqrt left ( a",
        "(left ( a)/c",
        "x^sqrt left ( a, b",
        "x^left ( a right ) b",
    ] {
        let written = text(src);
        assert_eq!(tree(&written), tree(src), "{src} -> {written}");
    }
    assert_eq!(text("left ( a right ) b"), "left ( a right ) b");
}

#[test]
fn approx_gets_and_a_lone_symbol() {
    assert_eq!(text("a approx b"), "a ≈ b");
    assert_eq!(text("a gets b"), "a ← b");
    assert_eq!(text("mapsto"), "↦");
}

#[test]
fn ddots_reads_back_to_the_same_tree() {
    let src = "a + ddots + b";
    let written = text(src);
    let tree = |s: &str| {
        parse(&defs(), s, Style::Inline, &Limits::default())
            .unwrap_or_else(|e| panic!("{s}: {e:?}"))
            .value
            .to_sexp()
    };
    assert_eq!(tree(&written), tree(src), "{written}");
}

#[test]
fn factorial_never_writes_bang_equals() {
    assert_eq!(text("n! = 1"), "n! = 1");
    assert_eq!(text("(n - 1)!"), "(n − 1)!");
    for src in [
        "n! = 1",
        "x_(n! = 1)",
        "(n!)/(k! (n - k)!)",
        "x_(n!)",
        "2 n!",
        "n!!",
    ] {
        let once = text(src);
        assert!(!once.contains("!="), "{src}: {once}");
        let tree = |s: &str| {
            parse(&defs(), s, Style::Inline, &Limits::default())
                .unwrap_or_else(|e| panic!("{s}: {e:?}"))
                .value
                .to_sexp()
        };
        assert_eq!(tree(&once), tree(src), "{src} wrote {once}");
    }
}

#[test]
fn angle_brackets_are_written_as_glyphs() {
    // P4.
    assert_eq!(text("langle e_1 rangle"), "⟨e₁⟩");
    // `e₁` does not read back (the lexer takes no subscript digits), so the round
    // trip is on sources whose text has no Unicode script.
    for src in [
        "langle e rangle",
        "langle a, b rangle",
        "langle a/b rangle",
        "F langle x rangle",
        "left langle pile(a, b)",
        "pile(a, b) right rangle",
        "x_(langle a rangle)",
    ] {
        let once = text(src);
        let tree = |s: &str| {
            parse(&defs(), s, Style::Inline, &Limits::default())
                .unwrap_or_else(|e| panic!("{s}: {e:?}"))
                .value
                .to_sexp()
        };
        assert_eq!(tree(&once), tree(src), "{src} wrote {once}");
    }
}

#[test]
fn faces_keep_their_source_form() {
    for src in [
        r#"mono "(make-rat""#,
        r#"italic "compilation of consequent""#,
        r#"bold "Theorem""#,
        r#"a mono "b" c"#,
        r#"mono "(make-rat " langle n rangle mono ")""#,
    ] {
        let once = text(src);
        assert_eq!(text(&once), once, "{src}");
        assert_eq!(tree(&once), tree(src), "{src}");
    }
    assert_eq!(text(r#"mono "(make-rat""#), r#"mono "(make-rat""#);
    // A script sits outside the face, in the text form as for any base.
    assert_eq!(text(r#"mono "x"_1"#), "mono \"x\"₁");
    // A face in a script is one operand, and gains no group in the text form.
    for (src, want) in [
        (r#"x_mono "a""#, r#"x_mono "a""#),
        (r#"x_bold "T""#, r#"x_bold "T""#),
        (r#"x^italic "a b""#, r#"x^italic "a b""#),
        (r#"x_bold "T" y"#, r#"x_bold "T" y"#),
    ] {
        let once = text(src);
        assert_eq!(once, want, "{src}");
        assert_eq!(tree(&once), tree(src), "{src}");
    }
}

#[test]
fn frac_reads_back() {
    let tree = |s: &str| {
        parse(&defs(), s, Style::Inline, &Limits::default())
            .unwrap_or_else(|e| panic!("{s}: {e:?}"))
            .value
            .to_sexp()
    };
    for src in ["sin frac(x/3)", "D frac(x/3)", "sin^3 frac(x/3)"] {
        let written = text(src);
        assert!(written.contains("frac("), "{src} -> {written}");
        // The writer sets `sin^3` as `sin³`, and the lexer does not read the glyph
        // back: that holds for every power and is not the fraction's to mend.
        if src.contains('^') {
            assert_eq!(written, "sin³ frac(x/3)");
            continue;
        }
        assert_eq!(tree(&written), tree(src), "{src} -> {written}");
    }
    for src in ["frac(x/3)!", "sin frac(x/3)!"] {
        assert!(parse(&defs(), src, Style::Inline, &Limits::default()).is_err());
    }
    assert_eq!(text("sin(x/3)"), "sin(x/3)");
}

#[test]
fn frac_call_reads_back_wherever_it_stands() {
    let tree = |s: &str| {
        parse(&defs(), s, Style::Inline, &Limits::default())
            .unwrap_or_else(|e| panic!("{s}: {e:?}"))
            .value
            .to_sexp()
    };
    for src in [
        "x_frac(x/3)",
        "x^frac(x/3)",
        "a/frac(x/3)",
        "frac(x/3)/a",
        "a * frac(x/3)",
        "frac(x/3) * a",
        "a @ frac(x/3)",
        "-frac(x/3)",
        "sqrt frac(x/3)",
        "sqrt(frac(x/3))",
        "hat frac(x/3)",
        "(frac(x/3))",
        "(frac(x/3), a)",
        "a = frac(x/3)",
        "frac(x/3) = a",
        "[frac(x/3)]",
        "D frac(x/3)",
        "D D frac(x/3)",
        "left ( frac(x/3) right )",
        "pile(frac(x/3), a)",
        "col(frac(x/3))",
        "abs(frac(x/3))",
        "x_(frac(x/3))",
        "frac(frac(x/3)/a)",
        "frac(a/frac(x/3))",
        // A bare fraction as a factor reads back as it was: `/` binds tighter than
        // juxtaposition.
        "2 frac(x/3)",
        "frac(x/3) y",
        "x frac(a/b)/c",
        "(2 frac(x/3))/y",
    ] {
        let out = parse(&defs(), src, Style::Inline, &Limits::default())
            .unwrap_or_else(|e| panic!("{src}: {e:?}"));
        let written = out.value.to_text();
        assert_eq!(tree(&written), out.value.to_sexp(), "{src} -> {written}");
    }
    // A script straight after `frac(…)` is refused, so these have no text to read back.
    for src in [
        "x_frac(x/3)^frac(x/3)",
        "sum_frac(x/3)^frac(x/3) a",
        "sin frac(x/3)^2",
    ] {
        let Err(e) = parse(&defs(), src, Style::Inline, &Limits::default()) else {
            panic!("{src} parsed");
        };
        let code = e.into_iter().next().map(|d| d.code.0);
        assert_eq!(code, Some("eqn.bad-frac"), "{src}");
    }
}

/// The text form writes `//` as `/`, so a solidus reads back as a built fraction. A
/// fraction after it must still read back as one operand, not split the line: `c/a/b`
/// would be (c/a)/b.
#[test]
fn frac_after_a_solidus_reads_back() {
    let tree = |s: &str| {
        parse(&defs(), s, Style::Inline, &Limits::default())
            .unwrap_or_else(|e| panic!("{s}: {e:?}"))
            .value
            .to_sexp()
    };
    for (src, built) in [
        ("c//frac(a/b)", "c/frac(a/b)"),
        ("frac(a/b)//frac(c/d)", "frac(a/b)/frac(c/d)"),
        ("frac(a/b)//c", "frac(a/b)/c"),
    ] {
        let written = text(src);
        assert_eq!(tree(&written), tree(built), "{src} -> {written}");
    }
    assert_eq!(text("c//frac(a/b)"), "c/frac(a/b)");
    assert_eq!(text("frac(a/b)//c"), "a/b/c");
}
