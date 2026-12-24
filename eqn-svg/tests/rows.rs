use eqn_svg::symbols::SymClass;
use eqn_svg::{Defs, Expr, Limits, Location, Node, Origin, Span, Style, parse};

// Hand-written sources, verbatim from the SICM corpus's sicm-ch5-cases.jsonl (the sicm-eqn-corpus repository).
const CASE_5_3: &str = "p' = del_2 L'(t, q', v')\n   = del_2 L(t, F(t, q'), del_0 F(t, q') + del_1 F(t, q') v') del_1 F(t, q')\n   = p del_1 F(t, q'),";
const CASE_5_7: &str = "H'(t, q', p')\n  = p' v' - L'(t, q', v')\n  = (p del_1 F(t, q')) ((del_1 F(t, q'))^(-1) (v - del_0 F(t, q'))) - L(t, q, v)\n  = p v - L(t, q, v) - p del_0 F(t, q')\n  = H(t, q, p) - p del_0 F(t, q'),";

fn compile(source: &str) -> Defs {
    Defs::compile(&[], &[(Origin(1), source)], &Limits::default())
        .unwrap()
        .value
}
fn functions() -> Defs {
    compile("function F L H K V C\noperator D")
}
fn expr(defs: &Defs, src: &str, style: Style) -> Expr {
    parse(defs, src, style, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
}
fn display(src: &str) -> Expr {
    expr(&functions(), src, Style::Display)
}
fn inline(src: &str) -> Expr {
    expr(&functions(), src, Style::Inline)
}
/// `(mark, continuation)` of each row.
fn shape(e: &Expr) -> Vec<(Option<usize>, bool)> {
    e.rows().iter().map(|r| (r.mark, r.continuation)).collect()
}
fn first_err(defs: &Defs, src: &str, style: Style) -> eqn_svg::Diagnostic {
    match parse(defs, src, style, &Limits::default()) {
        Ok(o) => panic!("{src}: parsed as {}", o.value.to_sexp()),
        Err(e) => e.into_iter().next().expect("at least one diagnostic"),
    }
}
fn code(src: &str, style: Style) -> &'static str {
    first_err(&functions(), src, style).code.0
}
fn place(defs: &Defs, src: &str, style: Style) -> (u32, u32, u32) {
    match first_err(defs, src, style).location {
        Location::Source {
            origin: Origin(o),
            span: Span { start, end },
        } => (o, start, end),
        other => panic!("{other:?}"),
    }
}

#[test]
fn case_5_3_aligns_each_row_at_its_first_relation() {
    let e = display(CASE_5_3);
    assert_eq!(
        shape(&e),
        [(Some(1), false), (Some(0), false), (Some(0), false)]
    );
    assert!(!e.has_mark());
}

#[test]
fn case_5_7_has_a_first_row_that_stands_alone() {
    let e = display(CASE_5_7);
    let rest = (Some(0), false);
    assert_eq!(shape(&e), [(None, false), rest, rest, rest, rest]);
    assert!(!e.has_mark());
    assert!(matches!(e.rows()[0].node, Node::Apply { .. }));
}

#[test]
fn a_row_beginning_with_plus_or_minus_continues() {
    let e = display("H' = a\n    - b");
    assert_eq!(shape(&e), [(Some(1), false), (None, true)]);
    assert_eq!(e.to_sexp(), "(seq (prime H 1) = a)\n(unary - b)");
    assert_eq!(
        shape(&display("a = b\n+ c")),
        [(Some(1), false), (None, true)]
    );
    // The spelling of the operator does not matter, and a blank line changes nothing.
    assert_eq!(
        shape(&display("a = b\n\n\n− c")),
        [(Some(1), false), (None, true)]
    );
    // On the first row, the operator is unary.
    let e = display("- a = b\n+ c");
    assert_eq!(shape(&e), [(Some(1), false), (None, true)]);
    assert_eq!(shape(&display("\n\n- a")), [(None, false)]);
    // A continuation with a relation aligns like any other row.
    assert_eq!(
        shape(&display("a = b\n- c = d")),
        [(Some(1), false), (Some(1), true)]
    );
    // No other operator can begin a row.
    assert_eq!(code("a = b\n* c", Style::Display), "eqn.missing-operand");
}

#[test]
fn case_5_8_from_the_rules() {
    let src = "H'(t, q', p') = H(t, F(t, q'), p' (del_1 F(t, q'))^(-1))\n                - (p' (del_1 F(t, q'))^(-1)) del_0 F(t, q').";
    assert_eq!(shape(&display(src)), [(Some(1), false), (None, true)]);
}

#[test]
fn mark_and_lineup_give_the_alignment_point() {
    let e = display("a mark = b\n lineup = c");
    assert_eq!(shape(&e), [(Some(1), false), (Some(0), false)]);
    assert!(e.has_mark());
    assert_eq!(e.to_sexp(), "(seq a = b)\n(seq = c)");
    // From the rules.
    let e = display("(x+1)^2 mark = (x+1)(x+1)\nlineup = x^2 + 2x + 1");
    assert_eq!(shape(&e), [(Some(1), false), (Some(0), false)]);
    assert!(e.has_mark());
}

#[test]
fn a_mark_overrides_the_first_relation() {
    let e = display("a = b mark = c");
    assert_eq!(shape(&e), [(Some(3), false)]);
    assert_eq!(e.to_sexp(), "(seq a = b = c)");
    // The index counts the whole run, across separators.
    let e = display("a = b, c mark < d");
    assert_eq!(shape(&e), [(Some(5), false)]);
    assert_eq!(e.to_sexp(), "(seq a = b (punct ,) c < d)");
    // A marked row beside rows that are not.
    let e = display("a = b mark = c\n= d");
    assert_eq!(shape(&e), [(Some(3), false), (Some(0), false)]);
    assert!(e.rows()[0].marked);
    assert!(!e.rows()[1].marked);
}

#[test]
fn the_first_relation_is_a_relation_not_any_symbol() {
    // `alpha` is a `Symbol` in the run too.
    assert_eq!(shape(&display("alpha, beta = c")), [(Some(3), false)]);
    assert_eq!(shape(&display("alpha")), [(None, false)]);
    // Nothing inside brackets counts.
    assert_eq!(shape(&display("(a = b) c")), [(None, false)]);
    assert_eq!(shape(&display("(a = b) = c")), [(Some(1), false)]);
}

#[test]
fn has_mark_is_true_only_for_a_written_mark() {
    assert!(!display("a = b\n= c").has_mark());
    assert!(!display("a").has_mark());
    assert!(!inline("a = b").has_mark());
    assert!(display("a mark = b").has_mark());
    assert!(display("a lineup = b").has_mark());
    assert!(display("a = b\nlineup = c").has_mark());
    assert!(inline("a mark = b").has_mark());
    assert!(inline("a lineup = b").has_mark());
}

#[test]
fn inline_is_one_row() {
    let flat = inline("a = b");
    let e = inline("a\n= b");
    assert_eq!(e, flat);
    assert_eq!(e.rows().len(), 1);
    assert_eq!(shape(&e), [(Some(1), false)]);
    assert_eq!(shape(&inline("a mark = b")), [(Some(1), false)]);
    assert_eq!(inline("a mark\n= b").to_sexp(), "(seq a = b)");
    assert_eq!(shape(&inline("a")), [(None, false)]);
    assert_eq!(shape(&inline("- a")), [(None, false)]);
}

#[test]
fn a_row_may_begin_at_its_relation_only_in_display() {
    assert_eq!(display("= b").to_sexp(), "(seq = b)");
    assert_eq!(display("lineup = b").to_sexp(), "(seq = b)");
    assert_eq!(display("mark <= b = c").to_sexp(), "(seq <= b = c)");
    for src in ["= b", "lineup = b", "mark = b", "a, = b", "= b, c"] {
        assert_eq!(code(src, Style::Inline), "eqn.missing-operand", "{src}");
    }
    // A relation alone is the whole of a one-row display, with no alignment point.
    assert_eq!(shape(&display("=")), [(None, false)]);
    // Only a row can begin that way, and only with something after it.
    for src in ["a, = b", "(= b)", "a + = b", "a\n=", "lineup ="] {
        assert_eq!(code(src, Style::Display), "eqn.missing-operand", "{src}");
    }
}

#[test]
fn a_mark_stands_directly_before_a_top_level_relation() {
    let bad = [
        "mark",
        "lineup",
        "a mark",
        "a mark b = c",
        "a mark + b = c",
        "a + b mark",
        "mark a = b",
        "mark mark = b",
        "a mark mark = b",
        "a = mark b",
        "a + mark = b",
        "a = mark = b",
        "a, mark",
        "a, mark = b",
        "a = b, lineup = c",
        "(a mark = b)",
        "[lineup = b]",
        "{a mark = b}",
        "F(a mark = b)",
        "|a mark = b|",
        "||a mark = b||",
        "abs(a mark = b)",
        "x_mark = b",
        "x^mark = b",
        "hat mark = b",
        "sqrt mark = b",
        "mark(a) = b",
    ];
    for src in bad {
        for style in [Style::Inline, Style::Display] {
            assert_eq!(code(src, style), "eqn.bad-mark", "{src} {style:?}");
        }
    }
    assert_eq!(
        place(&functions(), "a mark b = c", Style::Display),
        (0, 2, 6)
    );
    assert_eq!(
        place(&functions(), "(lineup = c)", Style::Inline),
        (0, 1, 7)
    );
    // Quoted, the word is only text.
    assert_eq!(shape(&display(r#""mark" = b"#)), [(Some(1), false)]);
    // On a row of its own, it marks nothing: a newline is not a relation.
    assert_eq!(code("a mark\n= b", Style::Display), "eqn.bad-mark");
}

#[test]
fn a_row_has_one_mark() {
    let src = "a mark = b lineup = c";
    for style in [Style::Inline, Style::Display] {
        assert_eq!(code(src, style), "eqn.bad-mark");
        assert_eq!(place(&functions(), src, style), (0, 11, 17));
        assert_eq!(code("a mark = b, c mark = d", style), "eqn.bad-mark");
    }
    // Inline, these are one row.
    assert_eq!(
        code("a mark = b\nlineup = c", Style::Inline),
        "eqn.bad-mark"
    );
}

#[test]
fn definitions_come_before_the_word() {
    let d = compile("define mark { x }");
    let e = expr(&d, "a mark = b", Style::Display);
    assert!(!e.has_mark());
    assert_eq!(e.to_sexp(), "(seq (times a x) = b)");
    // A definition may also write one.
    let d = compile("define at { mark }\ndefine arrow { mark -> }");
    let e = expr(&d, "a at = b", Style::Display);
    assert_eq!(shape(&e), [(Some(1), false)]);
    assert!(e.has_mark());
    assert_eq!(
        shape(&expr(&d, "arrow b", Style::Display)),
        [(Some(0), false)]
    );
    assert_eq!(place(&d, "(a at = b)", Style::Inline), (1, 12, 16));
    // `function` decides only what the word means before `(`.
    let d = compile("function mark");
    let e = expr(&d, "mark(a) = b", Style::Inline);
    assert_eq!(e.to_sexp(), r#"(seq (apply mark (fence "(" a ")")) = b)"#);
    assert!(!e.has_mark());
    assert!(expr(&d, "a mark = b", Style::Inline).has_mark());
    // `define` with parameters leaves the plain word alone.
    let d = compile("define mark(x) { x }");
    assert!(expr(&d, "a mark = b", Style::Inline).has_mark());
    assert_eq!(
        expr(&d, "mark(a) = b", Style::Inline).to_sexp(),
        "(seq a = b)"
    );
}

#[test]
fn line_endings_and_blank_lines() {
    assert_eq!(display("a = b\r\nc = d"), display("a = b\nc = d"));
    assert_eq!(display("a = b\r\nc = d").rows().len(), 2);
    assert_eq!(display("a = b\rc = d").rows().len(), 2);
    assert_eq!(display("a\n\nb").rows().len(), 2);
    assert_eq!(display("a\n\n\n  \r\n\tb").rows().len(), 2);
    assert_eq!(display("\n\na\n\n"), display("a"));
    let e = parse(&functions(), " \n\r\n", Style::Display, &Limits::default()).unwrap_err();
    assert_eq!(e[0].code.0, "eqn.empty");
    let out = parse(&functions(), "a\n= b", Style::Display, &Limits::default()).unwrap();
    assert!(out.warnings.is_empty());
}

#[test]
fn a_newline_inside_brackets_or_fences_is_whitespace() {
    let one = [
        ("(a\n+ b) = c", "(a + b) = c"),
        ("(a\n\n+ b) = c", "(a + b) = c"),
        ("[a\n, b]", "[a, b]"),
        ("{a,\n b}", "{a, b}"),
        ("F(t,\r\n  q)", "F(t, q)"),
        ("|a\n+ b|", "|a + b|"),
        ("||a\n+ b||", "||a + b||"),
        ("‖a\n+ b‖", "‖a + b‖"),
        ("|(a\n)|\n", "|(a)|"),
        ("(|a\n|\n)", "(|a|)"),
        ("abs(a\n)", "abs(a)"),
    ];
    for (src, flat) in one {
        assert_eq!(display(src), display(flat), "{src}");
    }
    // After a closed fence, the next newline counts.
    assert_eq!(display("|a|\n|b|").rows().len(), 2);
    assert_eq!(display("||a||\n||b||").rows().len(), 2);
    assert_eq!(display("(|a|)\n|b|").rows().len(), 2);
    // Fences pair within a bracket, so a bar in brackets leaves the outer one open.
    assert_eq!(display("|(|a|)\n|").rows().len(), 1);
    // Bars on either side of a newline do not touch.
    assert_eq!(code("|\n|a|\n|", Style::Display), "eqn.missing-operand");
}

#[test]
fn an_unclosed_bracket_is_reported_as_one() {
    assert_eq!(
        place(&functions(), "a = b\n(c\nd", Style::Display),
        (0, 6, 7)
    );
    assert_eq!(place(&functions(), "|a\nb", Style::Display), (0, 0, 1));
    assert_eq!(code("a)\nb", Style::Display), "eqn.unmatched-close");
    assert_eq!(code("(a]\nb", Style::Display), "eqn.mismatched-close");
}

#[test]
fn a_macro_cannot_add_a_row() {
    // A body's newlines are whitespace.
    let d = compile("define e { a\n  = b }");
    assert_eq!(expr(&d, "e", Style::Display).rows().len(), 1);
    assert_eq!(expr(&d, "e\nc", Style::Display).rows().len(), 2);
    // The brackets of a call go with it, and its newlines stay whitespace.
    let d = compile("define g(x) { x }\ndefine h(x, y) { x = y }");
    let flat = expr(&d, "a b = c", Style::Display);
    assert_eq!(expr(&d, "g(a\nb) = c", Style::Display), flat);
    assert_eq!(expr(&d, "g(a\r\n\r\nb) = c", Style::Display), flat);
    assert_eq!(expr(&d, "h(\na b\n,\nc\n)", Style::Display), flat);
    assert_eq!(expr(&d, "g(g(a\nb)) = c", Style::Display), flat);
    // Nothing but a newline is still no argument.
    let e = first_err(&d, "g(\n)", Style::Display);
    assert_eq!(e.code.0, "eqn.missing-operand");
    // Inside brackets, a newline before a call's `(` is whitespace too.
    let inner = expr(&d, "(g\n(a))", Style::Display);
    assert_eq!(inner, expr(&d, "(g(a))", Style::Display));
    assert_eq!(inner, expr(&d, "(g\n(a))", Style::Inline));
    assert_eq!(expr(&d, "(g\n\r\n(a))", Style::Display), inner);
    assert_eq!(
        expr(&d, "|g\n(a)|", Style::Display),
        expr(&d, "|g(a)|", Style::Display)
    );
    // What matters is whether a bracket is open once expanded.
    let open = compile("define o { ( }\ndefine g(x) { x }");
    let e = expr(&open, "o g\n(a) )", Style::Display);
    assert_eq!(e, expr(&open, "( a )", Style::Display));
    let fenced = compile("define shut { ) }\ndefine g(x) { x }");
    let e = expr(&fenced, "(a shut g\n(b)", Style::Display);
    assert_eq!(
        e.to_sexp(),
        "(times (fence \"(\" a \")\") g)\n(fence \"(\" b \")\")"
    );
    // Outside them it ends the row, so `g` is the plain name.
    assert_eq!(
        expr(&d, "g\n(a)", Style::Display).to_sexp(),
        "g\n(fence \"(\" a \")\")"
    );
}

#[test]
fn rows_are_split_after_expansion() {
    // A body is read as if typed there, so its brackets count.
    let d = compile("define o { ( }\ndefine c { ) }\ndefine neg { - b }\ndefine eq { = b }");
    let e = expr(&d, "o a\nb )", Style::Display);
    assert_eq!(e, expr(&d, "( a b )", Style::Display));
    // That cuts both ways: a bracket a body closes is closed at the newline.
    let d2 = compile("define shut { ) }\ndefine bar { | }");
    for (src, typed) in [("( a shut\nb", "( a )\nb"), ("|a bar\nb", "|a|\nb")] {
        let e = expr(&d2, src, Style::Display);
        assert_eq!(e, expr(&d2, typed, Style::Display), "{src}");
        assert_eq!(e.rows().len(), 2, "{src}");
    }
    // So does what a body begins with.
    assert_eq!(
        shape(&expr(&d, "a = b\nneg", Style::Display)),
        [(Some(1), false), (None, true)]
    );
    assert_eq!(
        shape(&expr(&d, "a\neq", Style::Display)),
        [(None, false), (Some(0), false)]
    );
}

#[test]
fn each_row_ends_at_its_own_line() {
    let d = functions();
    // The empty span at the end of the row's line.
    assert_eq!(place(&d, "x^\ny", Style::Display), (0, 2, 2));
    assert_eq!(place(&d, "x^  \r\ny", Style::Display), (0, 4, 4));
    assert_eq!(place(&d, "a = b\nc +\nd", Style::Display), (0, 9, 9));
    assert_eq!(place(&d, "a\nb +  ", Style::Display), (0, 7, 7));
    // And a row that ends inside a body ends there.
    let d = compile("define e { a + }");
    assert_eq!(place(&d, "e\nb", Style::Display), (1, 14, 14));
    // A row may end in a `.` or a `,`, though the expression does not.
    assert_eq!(
        display("a = b.\n= c.").to_sexp(),
        "(seq a = b (punct .))\n(seq = c (punct .))"
    );
    assert_eq!(
        display("a = b,\n= c").to_sexp(),
        "(seq a = b (punct ,))\n(seq = c)"
    );
    assert_eq!(code("a = b.\n= c", Style::Inline), "eqn.unexpected-token");
}

#[test]
fn a_first_row_may_go_on_from_an_earlier_equation() {
    let e = parse(
        &Defs::empty(),
        "lineup + x",
        Style::Display,
        &Limits::default(),
    )
    .unwrap()
    .value;
    let row = &e.rows()[0];
    assert!(row.continuation && row.marked);
    assert_eq!(row.mark, Some(0));
    assert_eq!(e.to_text(), "+ x");
    assert!(
        e.to_mathml(Style::Display)
            .contains("<mo form=\"infix\">+</mo>")
    );
    assert_eq!(
        parse(
            &Defs::empty(),
            "lineup + x = y.\n- z",
            Style::Display,
            &Limits::default()
        )
        .unwrap()
        .value
        .rows()
        .len(),
        2
    );
    // The mark names the row's start, in the row's `Seq`, so the writers see it.
    assert_eq!(e.to_sexp(), "(seq (unary + x))");
    let e = parse(
        &Defs::empty(),
        "lineup +- x",
        Style::Display,
        &Limits::default(),
    )
    .unwrap()
    .value;
    assert!(
        e.to_mathml(Style::Display)
            .contains("<mo form=\"infix\">±</mo>")
    );
    assert_eq!(display("a = b\n+- c").to_text(), "a = b\n    ± c");
    let two = display("lineup + x\na = b");
    assert_eq!(two.to_text(), "  + x\na = b");
    assert!(
        two.to_mathml(Style::Display)
            .contains("<mtd/><mtd><mrow><mo form=\"infix\">+</mo>")
    );
    // The sign stays binary whatever comes after it.
    assert_eq!(display("lineup + x = y").to_text(), "+ x = y");
    assert_eq!(display("lineup + x = y\n= z").to_text(), "+ x = y\n= z");
    assert_eq!(display("lineup + x = y\n- z").to_text(), "+ x = y\n  − z");
    assert_eq!(display("lineup + x\n+ y").to_text(), "+ x\n  + y");
    // A later row needs no mark, and takes none. Inline there are no rows.
    assert_eq!(code("a\nlineup + x", Style::Display), "eqn.bad-mark");
    assert_eq!(code("lineup + x", Style::Inline), "eqn.bad-mark");
    // Without the mark, a first-row sign is unary.
    let e = parse(&Defs::empty(), "+ x", Style::Display, &Limits::default())
        .unwrap()
        .value;
    assert!(!e.rows()[0].continuation);
    assert_eq!(e.to_text(), "+x");
}

#[test]
fn hostile_rows_never_panic() {
    let alphabet: Vec<&str> = vec![
        "a", "F", "(", ")", "[", "}", "|", "‖", ",", ".", "^", "+", "-", "*", "=", "<", " ", "\n",
        "\n", "\r\n", "mark ", "lineup ", "mark", "hat ", "abs", "o ", "c ", "g(", "m ",
    ];
    let d = compile(
        "function F\ndefine o { ( }\ndefine c { | }\ndefine g(x, y) { x | y }\ndefine m { mark = }",
    );
    let b = alphabet.len();
    let run = |s: &str, style| {
        if let Ok(o) = parse(&d, s, style, &Limits::default()) {
            let rows = o.value.rows();
            assert!(!rows.is_empty(), "{s:?}");
            for row in rows {
                if let Some(i) = row.mark {
                    let Node::Seq(items) = &row.node else {
                        panic!("a mark outside a `Seq`: {s:?}");
                    };
                    let relation =
                        |n: &Node| matches!(n, Node::Symbol(s) if s.class() == SymClass::Relation);
                    // The one exception: `lineup + x`, whose point is the row's start.
                    let opening = i == 0 && row.continuation && row.marked;
                    assert!(relation(&items[i]) || opening, "{s:?}");
                }
            }
            o.value.to_sexp();
        }
    };
    for len in 1..=3u32 {
        for mut i in 0..b.pow(len) {
            let mut s = String::new();
            for _ in 0..len {
                s.push_str(alphabet.get(i % b).copied().unwrap_or(""));
                i /= b;
            }
            run(&s, Style::Display);
        }
    }
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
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
        run(&s, Style::Display);
        run(&s, Style::Inline);
    }
}

#[test]
fn a_newline_inside_angle_brackets_is_whitespace() {
    // Review Focus 2: the row scanner pairs `⟨ ⟩` as it pairs `( )`.
    let paren = display("a = (b\n)");
    assert_eq!(paren.rows().len(), 1);
    assert_eq!(shape(&display("a = langle b\nrangle")), shape(&paren));
    assert_eq!(
        display("a = langle b\nrangle"),
        display("a = langle b rangle")
    );
    assert_eq!(display("a = ⟨b\n, c⟩"), display("a = ⟨b, c⟩"));
    // A span is not a bracket, as for `left (`: the newline still ends the row.
    assert_eq!(display("a = left langle b\n= c").rows().len(), 2);
    assert_eq!(display("langle a rangle\n= b").rows().len(), 2);
}
