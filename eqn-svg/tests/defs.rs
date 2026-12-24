use eqn_svg::{Defs, Diagnostic, Limits, Location, Origin, Severity, Span, Style, parse};

fn compile(src: &str) -> Defs {
    Defs::compile(&[], &[(Origin(1), src)], &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
}
fn compile_errs(src: &str) -> Vec<Diagnostic> {
    match Defs::compile(&[], &[(Origin(1), src)], &Limits::default()) {
        Ok(_) => panic!("{src}: compiled"),
        Err(e) => e,
    }
}
fn sx(defs: &Defs, src: &str) -> String {
    parse(defs, src, Style::Inline, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
        .to_sexp()
}
fn use_err(defs: &Defs, src: &str, limits: &Limits) -> Diagnostic {
    match parse(defs, src, Style::Inline, limits) {
        Ok(o) => panic!("{src}: parsed as {}", o.value.to_sexp()),
        Err(e) => e.into_iter().next().expect("at least one diagnostic"),
    }
}
fn code(defs: &Defs, src: &str) -> &'static str {
    use_err(defs, src, &Limits::default()).code.0
}
fn at(d: &Diagnostic) -> (u32, u32, u32) {
    match d.location {
        Location::Source {
            origin: Origin(o),
            span: Span { start, end },
        } => (o, start, end),
        ref other => panic!("{other:?}"),
    }
}
/// Both parse to one tree, or both fail with one code.
fn reads_as(defs: &Defs, used: &str, plain: &str) {
    let l = Limits::default();
    let run = |d: &Defs, s: &str| match parse(d, s, Style::Inline, &l) {
        Ok(o) => o.value.to_sexp(),
        Err(e) => e[0].code.0.to_string(),
    };
    assert_eq!(run(defs, used), run(&Defs::empty(), plain), "{used}");
}
/// A name of letters for each number.
fn word(i: usize) -> String {
    let letter = |n: usize| char::from(b'a' + (n % 26) as u8);
    format!("zz{}{}{}", letter(i / 676), letter(i / 26), letter(i))
}

// Task brief, step 1.

#[test]
fn function_makes_an_application() {
    let d = compile("function F L");
    assert_eq!(sx(&d, "F(x)"), r#"(apply F (fence "(" x ")"))"#);
    assert_eq!(sx(&d, "L(x)"), r#"(apply L (fence "(" x ")"))"#);
    assert_eq!(sx(&d, "G(x)"), r#"(times G (fence "(" x ")"))"#);
    assert_eq!(sx(&Defs::empty(), "F(x)"), r#"(times F (fence "(" x ")"))"#);
}

#[test]
fn define_expands_at_use() {
    let d = compile("define norm(x) { ||x|| }");
    assert_eq!(sx(&d, "norm(a)"), sx(&Defs::empty(), "||a||"));
    let d = compile("define avg(x) { bar x }");
    assert_eq!(sx(&d, "avg(x)"), "(accent bar x)");
}

#[test]
fn a_document_definition_overrides_a_package_one() {
    let l = Limits::default();
    let package = [(Origin(1), "define e { x }\nfunction F\ndefine G { y }")];
    let document = [(Origin(2), "define e { z }\ndefine F { w }\nfunction G")];
    let d = Defs::compile(&package, &document, &l).unwrap().value;
    assert_eq!(sx(&d, "e"), "z");
    assert_eq!(sx(&d, "F(x)"), r#"(times w (fence "(" x ")"))"#);
    assert_eq!(sx(&d, "G(x)"), r#"(apply G (fence "(" x ")"))"#);
}

#[test]
fn a_duplicate_names_both_origins() {
    let l = Limits::default();
    let first = "define e { x }";
    let second = "\n  define e { y }";
    for (package, document) in [
        (vec![(Origin(3), first), (Origin(4), second)], vec![]),
        (vec![], vec![(Origin(3), first), (Origin(4), second)]),
    ] {
        let e = Defs::compile(&package, &document, &l).unwrap_err();
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].code.0, "eqn.duplicate-def");
        assert_eq!(e[0].severity, Severity::Error);
        assert_eq!(at(&e[0]), (4, 10, 11));
        assert_eq!(e[1].severity, Severity::Note);
        assert_eq!(at(&e[1]), (3, 7, 8));
    }
}

#[test]
fn a_function_and_a_define_share_their_names() {
    let e = compile_errs("function F\ndefine F { x }");
    assert_eq!(e[0].code.0, "eqn.duplicate-def");
    let e = compile_errs("function F F");
    assert_eq!(e[0].code.0, "eqn.duplicate-def");
    assert_eq!(at(&e[0]), (1, 11, 12));
    assert_eq!(at(&e[1]), (1, 9, 10));
}

#[test]
fn a_cycle_fails_at_compile_time() {
    let e = compile_errs("define a { b }\ndefine b { a }");
    assert_eq!(e[0].code.0, "eqn.def-cycle");
    assert_eq!(at(&e[0]).0, 1);
    assert_eq!(compile_errs("define a { a }")[0].code.0, "eqn.def-cycle");
    let e = compile_errs("define a(x) { b(x) }\ndefine b(y) { c y }\ndefine c { a(1) }");
    assert_eq!(e[0].code.0, "eqn.def-cycle");
    // Across the layers, once the override is in.
    let l = Limits::default();
    let e = Defs::compile(
        &[(Origin(1), "define a { b }\ndefine b { x }")],
        &[(Origin(2), "define b { a }")],
        &l,
    )
    .unwrap_err();
    assert_eq!(e[0].code.0, "eqn.def-cycle");
    // A parameter is not the definition of its name.
    let d = compile("define a(b) { b }\ndefine b { a(x) }");
    assert_eq!(sx(&d, "b"), "x");
    // An override can remove a package's cycle.
    assert!(
        Defs::compile(
            &[(Origin(1), "define a { b }\ndefine b { a }")],
            &[(Origin(2), "define a { x }")],
            &l,
        )
        .is_ok()
    );
}

#[test]
fn a_definition_may_use_a_later_one() {
    let d = compile("define a(x) { b(x) c }\ndefine b(y) { y^2 }\ndefine c { z }");
    assert_eq!(sx(&d, "a(q)"), sx(&Defs::empty(), "q^2 z"));
    let l = Limits::default();
    let d = Defs::compile(
        &[(Origin(1), "define a { b }")],
        &[(Origin(2), "define b { y }")],
        &l,
    )
    .unwrap()
    .value;
    assert_eq!(sx(&d, "a"), "y");
}

/// The brief's names, `a0` to `a39`, are not names: §1 takes `a0` for `a` then `0`.
#[test]
fn a_doubling_chain_stops_at_the_counter() {
    let mut src = String::new();
    for i in 0..39 {
        let (name, next) = (word(i), word(i + 1));
        src.push_str(&format!("define {name} {{ {next} {next} }}\n"));
    }
    src.push_str(&format!("define {} {{ x x }}\n", word(39)));
    let d = compile(&src);
    assert_eq!(code(&d, &word(0)), "limit.tokens");
    assert_eq!(sx(&d, &word(39)), "(times x x)");
    let e = compile_errs("define a0 { x }");
    assert_eq!(e[0].code.0, "eqn.bad-def");
}

#[test]
fn a_bad_name_is_located_over_all_of_it() {
    for (src, span) in [
        ("define a0 { x }", (7, 9)),
        ("define ab12c { x }", (7, 12)),
        ("define f(x1) { x }", (9, 11)),
        ("function f g2", (11, 13)),
        ("operator D2", (9, 11)),
        // Apart, the second token is the offending one.
        ("define a 0 { x }", (9, 10)),
    ] {
        let e = compile_errs(src);
        assert_eq!(e[0].code.0, "eqn.bad-def", "{src}");
        match e[0].location {
            Location::Source { span: s, .. } => assert_eq!((s.start, s.end), span, "{src}"),
            ref other => panic!("{src}: {other:?}"),
        }
    }
}

#[test]
fn an_error_in_a_definition_is_located_in_its_source() {
    let body = "define oops { x + ) }";
    let d = Defs::compile(&[], &[(Origin(7), body)], &Limits::default())
        .unwrap()
        .value;
    let e = use_err(&d, "a + oops", &Limits::default());
    assert_eq!(e.code.0, "eqn.unmatched-close");
    assert_eq!(at(&e), (7, 18, 19));

    // Where the expression runs out inside a body.
    let body = "define h { x^ }";
    let d = Defs::compile(&[], &[(Origin(3), body)], &Limits::default())
        .unwrap()
        .value;
    let e = use_err(&d, "  h", &Limits::default());
    assert_eq!(e.code.0, "eqn.missing-operand");
    assert_eq!(at(&e), (3, 13, 13));

    // A newline in quoted text, in a body.
    let body = "define w { \"a\nb\" }";
    let e = Defs::compile(&[], &[(Origin(5), body)], &Limits::default()).unwrap_err();
    assert_eq!(e[0].code.0, "eqn.newline-in-text");
    assert_eq!(at(&e[0]), (5, 13, 14));

    // A lexer error, in a package.
    let e = Defs::compile(&[(Origin(5), "define a { # }")], &[], &Limits::default()).unwrap_err();
    assert_eq!(e[0].code.0, "eqn.bad-char");
    assert_eq!(at(&e[0]), (5, 11, 12));

    // An error in an argument belongs to the text that holds the argument.
    let d = compile("define f(x) { [x] }");
    let e = use_err(&d, "f(a . b)", &Limits::default());
    assert_eq!(e.code.0, "eqn.unexpected-token");
    assert_eq!(at(&e), (0, 4, 5));
}

// The statements.

#[test]
fn statements_and_blank_lines() {
    let d = compile("\n\nfunction F\n   \r\n\ndefine e { x }\n\n");
    assert_eq!(sx(&d, "e"), "x");
    let d = compile("define e {\n  x +\n  y\n}\nfunction F");
    assert_eq!(sx(&d, "e"), "(+ x y)");
    assert_eq!(sx(&d, "F(e)"), r#"(apply F (fence "(" (+ x y) ")"))"#);
    assert_eq!(
        sx(
            &Defs::compile(&[], &[], &Limits::default()).unwrap().value,
            "e"
        ),
        "e"
    );
    // Braces inside a body balance.
    let d = compile("define s { {a, {b}} }");
    assert_eq!(sx(&d, "s"), sx(&Defs::empty(), "{a, {b}}"));
    // A symbol's word may be declared or defined.
    let d = compile("function theta\ndefine rot(alpha) { alpha^2 }\ndefine pi { 3 }");
    assert_eq!(sx(&d, "theta(t)"), r#"(apply theta (fence "(" t ")"))"#);
    assert_eq!(sx(&d, "rot(x)"), "(script x :sup 2)");
    assert_eq!(sx(&d, "π"), "3");
}

#[test]
fn malformed_statements() {
    for src in [
        "x",
        "function",
        "function F, L",
        "function 2",
        "function +",
        "define",
        "define { x }",
        "define e",
        "define e x",
        "define e { }",
        "define 2 { x }",
        "define + { x }",
        "define to { x }",
        "define e() { x }",
        "define e(x { x }",
        "define e(x,) { x }",
        "define e(,x) { x }",
        "define e(x y) { x }",
        "define e(2) { x }",
        "define e(x, x) { x }",
        "define e { x } y",
        "define e { x } define f { y }",
        "define e\n{ x }",
    ] {
        assert_eq!(compile_errs(src)[0].code.0, "eqn.bad-def", "{src}");
    }
    assert_eq!(compile_errs("define e { x")[0].code.0, "eqn.unclosed-group");
    assert_eq!(at(&compile_errs("define e { x")[0]), (1, 9, 10));
    assert_eq!(
        compile_errs("define e { {x }")[0].code.0,
        "eqn.unclosed-group"
    );
}

#[test]
fn every_bad_statement_is_reported() {
    let e = compile_errs("x\ndefine e { x }\ny\nfunction\n");
    let codes: Vec<_> = e.iter().map(at).collect();
    assert_eq!(codes, [(1, 0, 1), (1, 17, 18), (1, 19, 27)]);
    // A multi-line body does not cascade.
    let e = compile_errs("define e() {\n x\n y\n}\ndefine f { z }");
    assert_eq!(e.len(), 1);
    // Errors in several sources.
    let l = Limits::default();
    let e = Defs::compile(&[(Origin(1), "#")], &[(Origin(2), "%")], &l).unwrap_err();
    assert_eq!((at(&e[0]).0, at(&e[1]).0), (1, 2));
}

// Expansion.

#[test]
fn expansion_replaces_tokens_not_trees() {
    let d = compile("define sq(x) { x^2 }\ndefine s { a + b }");
    assert_eq!(sx(&d, "sq(a+b)"), sx(&Defs::empty(), "a+b^2"));
    assert_eq!(sx(&d, "2 s"), sx(&Defs::empty(), "2 a + b"));
    assert_eq!(sx(&d, "s^2"), sx(&Defs::empty(), "a + b^2"));
    // What a body shows, it keeps.
    let d = compile("define sq(x) { (x)^2 }");
    assert_eq!(sx(&d, "sq(a+b)"), sx(&Defs::empty(), "(a+b)^2"));
}

#[test]
fn a_definition_comes_before_a_built_in() {
    let d = compile("define norm(x) { [x] }\ndefine col(x) { <x }\ndefine hat(x) { x }");
    reads_as(&d, "norm(a)", "[a]");
    assert_eq!(code(&d, "col(a)"), "eqn.missing-operand");
    assert_eq!(sx(&d, "hat(a)"), "a");
    let d = compile("define abs { y }");
    reads_as(&d, "abs", "y");
    reads_as(&d, "abs(x)", "y(x)");
}

#[test]
fn a_function_comes_before_a_built_in_call_form() {
    let apply = |name: &str| format!(r#"(apply {name} (fence "(" x ")"))"#);
    for name in ["abs", "norm", "col", "row", "pile", "matrix"] {
        let d = compile(&format!("function {name}"));
        assert_eq!(sx(&d, &format!("{name}(x)")), apply(name), "{name}");
        assert_eq!(sx(&d, &format!("{name} (x)")), apply(name), "{name}");
    }
    // Words of the symbol table too, but only before `(`.
    for name in ["hat", "bar", "sqrt", "sum", "int", "del", "nabla"] {
        let d = compile(&format!("function {name}"));
        assert_eq!(sx(&d, &format!("{name}(x)")), apply(name), "{name}");
    }
    let d = compile("function hat sqrt sum");
    assert_eq!(sx(&d, "√(x)"), apply("sqrt"));
    assert_eq!(sx(&d, "∑(x)"), apply("sum"));
    assert_eq!(sx(&d, "hat x"), "(accent hat x)");
    assert_eq!(sx(&d, "sqrt x"), "(sqrt x)");
    assert_eq!(sx(&d, "sum_i x"), "(times (bigop sum :lower i) x)");
    assert_eq!(sx(&d, "hat [x]"), sx(&Defs::empty(), "hat [x]"));
    // A word with a level stays where its level puts it.
    let d = compile("function prop");
    assert_eq!(sx(&d, "a prop (x)"), sx(&Defs::empty(), "a prop (x)"));
    // Over a package's macro, the built-in does not come back.
    let l = Limits::default();
    let d = Defs::compile(
        &[(Origin(1), "define norm(x) { [x] }")],
        &[(Origin(2), "function norm")],
        &l,
    )
    .unwrap()
    .value;
    assert_eq!(sx(&d, "norm(x)"), apply("norm"));
}

#[test]
fn calls() {
    let d = compile(
        "define f(x, y) { x / y }\ndefine g(x) { [x] }\ndefine e { y }\nfunction F\n\
         define p(h) { h(a) }",
    );
    reads_as(&d, "f(a, b)", "a / b");
    reads_as(&d, "f (a, b)", "a / b");
    reads_as(&d, "f((a, b), c)", "(a, b) / c");
    reads_as(&d, "f([a, b], {c, d})", "[a, b] / {c, d}");
    reads_as(&d, "f(|a, b|, c)", "|a, b| / c");
    reads_as(&d, "f(||a, b||, c)", "||a, b|| / c");
    reads_as(&d, "f(||a, |b, c| , d||, e)", "||a, |b, c| , d|| / y");
    // `;` belongs to a tuple, and does not part arguments.
    reads_as(&d, "g(t; q)", "[t; q]");
    reads_as(&d, "g(g(a))", "[[a]]");
    reads_as(&d, "e(x)", "y(x)");
    reads_as(&d, "e e", "y y");
    reads_as(&d, r#""e""#, r#""e""#);
    // A call without its parentheses is the plain name.
    reads_as(&d, "g", "g");
    reads_as(&d, "g + 1", "g + 1");
    // A parameter may stand at the head of a call.
    assert_eq!(sx(&d, "p(F)"), r#"(apply F (fence "(" a ")"))"#);
    reads_as(&d, "p(g)", "[a]");
    // In a script, or a bracket, a call is the same.
    reads_as(&d, "z_g(a)", "z_[a]");
    reads_as(&d, "(g(a))", "([a])");
}

#[test]
fn call_errors() {
    let d = compile("define f(x, y) { x y }\ndefine g(x) { x }\ndefine e { x }");
    assert_eq!(code(&d, "f(a)"), "eqn.bad-args");
    assert_eq!(code(&d, "f(a, b, c)"), "eqn.bad-args");
    assert_eq!(at(&use_err(&d, "1 + f(a)", &Limits::default())), (0, 4, 5));
    assert_eq!(code(&d, "g()"), "eqn.missing-operand");
    assert_eq!(code(&d, "f(a,)"), "eqn.missing-operand");
    assert_eq!(code(&d, "f(,b)"), "eqn.missing-operand");
    assert_eq!(code(&d, "g(a"), "eqn.unclosed-group");
    assert_eq!(at(&use_err(&d, "x g(a", &Limits::default())), (0, 3, 4));
    assert_eq!(code(&d, "g((a)"), "eqn.unclosed-group");
    assert_eq!(code(&d, "g(a]"), "eqn.mismatched-close");
    assert_eq!(code(&d, "g([a)"), "eqn.mismatched-close");
    assert_eq!(code(&d, "g(|a)"), "eqn.unclosed-group");
}

#[test]
fn spliced_bars_do_not_touch_by_accident() {
    // Real adjacency survives.
    let d = compile("define d { ||a|| }\ndefine g(x) { x }");
    reads_as(&d, "d", "||a||");
    reads_as(&d, "g(||a||)", "||a||");
    // The bar in the body and the one after the call touch only on paper.
    let d = compile("define m { | }");
    reads_as(&d, "||x m|", "||x | |");
    // The bar after a parameter touched the parameter.
    let d = compile("define f(x) { ||a x| }");
    reads_as(&d, "f(|)", "||a | |");
    // The bar in an argument touched the `(` of the call.
    let d = compile("define g(x) { ||a|x }");
    reads_as(&d, "g(|)", "||a| |");
    // A newline between two bars is whitespace, and leaves no trace.
    let d = compile("define d { |\n| a |\n| }\ndefine c { |\r\n| a |\r\n| }");
    reads_as(&d, "d", "| |a| |");
    reads_as(&d, "c", "| |a| |");
    let d = compile("define g(x) { x }");
    reads_as(&d, "g(|\n|a|\n|)", "| |a| |");
    // Two spans that happen to meet: the body's ends where the argument's starts.
    let d = compile("define n(x) { y |x }");
    let padded = format!("n({}|a|)", " ".repeat(15));
    assert_eq!(code(&d, &padded), code(&Defs::empty(), "y | |a|"));
}

// Bounds.

#[test]
fn expansion_shares_its_depth_with_parsing() {
    let d = compile("define a { (b) }\ndefine b { (c) }\ndefine c { (x) }");
    let at_limit = Limits {
        max_depth: 6,
        ..Limits::default()
    };
    parse(&d, "a", Style::Inline, &at_limit).unwrap();
    let under = Limits {
        max_depth: 5,
        ..Limits::default()
    };
    assert_eq!(use_err(&d, "a", &under).code.0, "limit.depth");

    let d = compile("define a { b }\ndefine b { c }\ndefine c { x }");
    let l = Limits {
        max_depth: 3,
        ..Limits::default()
    };
    parse(&d, "a", Style::Inline, &l).unwrap();
    let l = Limits {
        max_depth: 2,
        ..Limits::default()
    };
    assert_eq!(use_err(&d, "a", &l).code.0, "limit.depth");
}

#[test]
fn expansion_honours_the_depth_ceiling() {
    let thread = std::thread::Builder::new().stack_size(2 * 1024 * 1024);
    let run = || {
        let huge = Limits {
            max_depth: u32::MAX,
            max_tokens: u32::MAX,
            ..Limits::default()
        };
        let d = compile("define w(x) { x(x) }");
        assert_eq!(use_err(&d, "w(w)", &huge).code.0, "limit.depth");
        // One more definition in the chain than the ceiling lets through.
        let n = Limits::DEPTH_CEILING as usize;
        let name = |i: usize| format!("m{}", "a".repeat(i));
        let chain: Vec<String> = (0..=n)
            .map(|i| format!("define {} {{ {} }}", name(i), name(i + 1)))
            .collect();
        let d = compile(&chain.join("\n"));
        assert_eq!(use_err(&d, &name(0), &huge).code.0, "limit.depth");
        parse(&d, &name(1), Style::Inline, &huge).unwrap();
    };
    thread.spawn(run).unwrap().join().unwrap();
}

#[test]
fn a_call_that_feeds_itself_stops() {
    let d = compile("define w(x) { x(x) }");
    assert_eq!(code(&d, "w(w)"), "limit.depth");
    let d = compile("define w(x) { x(x) x(x) }");
    assert_eq!(code(&d, "w(w)"), "limit.depth");
}

#[test]
fn arguments_that_double_stop_at_the_counter() {
    let d = compile("define d(x) { x x }");
    let src = format!("{}a{}", "d(".repeat(40), ")".repeat(40));
    assert_eq!(code(&d, &src), "limit.tokens");
    // Under the limit, counted the same way.
    let src = format!("{}a{}", "d(".repeat(4), ")".repeat(4));
    let want = vec!["a"; 16].join(" ");
    assert_eq!(sx(&d, &src), sx(&Defs::empty(), &want));
}

#[test]
fn the_counter_also_sees_expansions_that_leave_little() {
    // Each level drops most of what it makes: only counting what is written stops it.
    let mut src = String::from("define drop(x) { y }\n");
    for i in 0..39 {
        let (name, next) = (word(i), word(i + 1));
        src.push_str(&format!("define {name} {{ drop({next}) {next} {next} }}\n"));
    }
    src.push_str(&format!("define {} {{ drop(q) }}\n", word(39)));
    assert_eq!(code(&compile(&src), &word(0)), "limit.tokens");
}

#[test]
fn every_token_written_counts() {
    let d = compile("define a { x x x }");
    // One token of source and three of body.
    let l = Limits {
        max_tokens: 4,
        ..Limits::default()
    };
    parse(&d, "a", Style::Inline, &l).unwrap();
    let l = Limits {
        max_tokens: 3,
        ..Limits::default()
    };
    assert_eq!(use_err(&d, "a", &l).code.0, "limit.tokens");
}

#[test]
fn a_long_chain_of_definitions_compiles() {
    // The search for cycles must not recurse: this is far beyond `max_depth`.
    let n = 15_000;
    let mut src = String::new();
    for i in 0..n {
        src.push_str(&format!("define {} {{ {} }}\n", word(i), word(i + 1)));
    }
    let d = compile(&src);
    assert_eq!(code(&d, &word(0)), "limit.depth");
    assert_eq!(sx(&d, &word(n - 1)), word(n));
    src.push_str(&format!("define {} {{ {} }}\n", word(n), word(0)));
    assert_eq!(compile_errs(&src)[0].code.0, "eqn.def-cycle");
}

#[test]
fn defs_may_be_shared_between_threads() {
    fn shared<T: Send + Sync + Clone + std::fmt::Debug + PartialEq>() {}
    shared::<Defs>();
}

#[test]
fn hostile_definitions_never_panic() {
    let alphabet = [
        "define ",
        "function ",
        "a",
        "b",
        "f",
        "g",
        "x",
        "(",
        ")",
        "{",
        "}",
        "[",
        "]",
        "|",
        ",",
        ";",
        "\n",
        " ",
        "+",
        "^",
        "1",
        "\"t\"",
        "‖",
        "hat ",
        "f(",
        "g(a,",
        "{ ",
        " }",
    ];
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize
    };
    let l = Limits::default();
    let bodies = [
        "define f(x) { x x }\n",
        "define g(x, y) { |x y }\n",
        "define a { (b }\n",
        "",
    ];
    let mut compiled = 0;
    for _ in 0..50_000 {
        let mut defs = String::from(bodies[next() % bodies.len()]);
        let mut used = String::new();
        for _ in 0..next() % 16 {
            defs.push_str(alphabet[next() % alphabet.len()]);
        }
        for _ in 0..next() % 16 {
            used.push_str(alphabet[next() % alphabet.len()]);
        }
        if let Ok(d) = Defs::compile(&[], &[(Origin(1), &defs)], &l) {
            compiled += 1;
            if let Ok(o) = parse(&d.value, &used, Style::Inline, &l) {
                o.value.to_sexp();
            }
        }
    }
    assert!(compiled > 1_000, "{compiled}");
}

#[test]
fn a_newline_in_an_argument_is_whitespace() {
    let d = compile("define f(x, y) { x / y }");
    let display = |src| parse(&d, src, Style::Display, &Limits::default());
    let flat = display("f(a, b)").unwrap().value;
    assert_eq!(display("f(a\n,\r\n\nb\n)").unwrap().value, flat);
    // An argument of newlines alone is empty, and so is reported where it ends.
    for (src, at) in [("f(\n, b)", 3), ("f(a,\n\n)", 6)] {
        let e = display(src).unwrap_err();
        assert_eq!(e[0].code.0, "eqn.missing-operand", "{src}");
        match e[0].location {
            Location::Source { span, .. } => assert_eq!(span.start, at, "{src}"),
            ref other => panic!("{other:?}"),
        }
    }
    // A newline neither counts as an argument nor parts two.
    assert_eq!(display("f(a\nb)").unwrap_err()[0].code.0, "eqn.bad-args");
}

fn sx_with(defs: &str, src: &str) -> String {
    sx(&compile(defs), src)
}

#[test]
fn d_is_an_operator_only_when_declared() {
    // (Dq)(t): the operator acts on q, and the list applies what it gives.
    assert_eq!(
        sx_with("operator D", "D q(t)"),
        r#"(apply (opapply D q) (fence "(" t ")"))"#
    );
    assert_ne!(sx_with("", "D q"), sx_with("operator D", "D q"));
    assert!(sx_with("operator D", "script D f").contains("op"));
    assert!(sx_with("operator D", "bold D f").contains("op"));
    assert!(!sx_with("", "script D f").contains("op"));
}

#[test]
fn operator_shares_names_with_function_and_define() {
    let e = compile_errs("operator D\nfunction D");
    assert_eq!(e[0].code.0, "eqn.duplicate-def");
    let e = compile_errs("operator D\ndefine D { x }");
    assert_eq!(e[0].code.0, "eqn.duplicate-def");
    compile("operator D E");
    assert_eq!(compile_errs("operator")[0].code.0, "eqn.bad-def");
    assert_eq!(compile_errs("operator D\n+")[0].code.0, "eqn.bad-def");
}

#[test]
fn operator_refuses_a_name_with_a_role_of_its_own() {
    // Decision 35: Greek letters and other symbols, fonts, upright functions and `mark`.
    for name in [
        "Omega", "omega", "Ω", "del", "∂", "in", "mapsto", "sum", "sqrt", "tilde", "oo", "nabla",
    ] {
        let e = compile_errs(&format!("operator {name}"));
        assert_eq!(e[0].code.0, "eqn.bad-def", "{name}");
        assert_eq!(e.len(), 1, "{name}");
    }
    for name in ["bold", "script", "sin", "det", "mark", "lineup"] {
        assert_eq!(
            compile_errs(&format!("operator {name}"))[0].code.0,
            "eqn.bad-def",
            "{name}"
        );
    }
    assert_eq!(compile_errs("operator D Omega E")[0].code.0, "eqn.bad-def");
    assert_eq!(
        compile_errs("operator Omega\noperator sin")[1].code.0,
        "eqn.bad-def"
    );
    assert!(
        compile_errs("operator Omega")[0]
            .message
            .contains("`Omega`")
    );
}

#[test]
fn only_operator_refuses_those_names() {
    compile("function Omega sin");
    compile("define sin(x) { x }");
    assert_eq!(
        sx_with("operator D", "D q(t)"),
        r#"(apply (opapply D q) (fence "(" t ")"))"#
    );
    assert_eq!(
        sx_with("operator D\nfunction Omega", "Omega(x)"),
        sx_with("function Omega", "Omega(x)")
    );
}

#[test]
fn any_declared_letter_is_an_operator() {
    assert_eq!(
        sx_with("operator E", "E q(t)"),
        r#"(apply (opapply E q) (fence "(" t ")"))"#
    );
    assert!(sx_with("operator E", "script E f").contains("op"));
}

/// Fuzz finding (`eqn_defs` and `eqn_limits`, minimised): a statement that runs out at
/// the end of its line is refused at the end of the line, an empty span where the
/// newline starts, as a row of a source that runs out is, and not at the newline
/// itself, which is no token a reader sees. The reader used to locate it over the `\n`.
#[test]
fn a_statement_cut_short_by_its_line_is_refused_at_the_line_end() {
    for (src, span) in [
        // `define`, then a newline where the name should be.
        ("define a { x }\ndefine \na { y }", (22, 22)),
        // A name, then a newline where the body's `{` should be.
        ("define aU\nfunction f", (9, 9)),
        ("define f(x)\n{ x }", (11, 11)),
        // Parameters cut off by the line.
        ("define f(x\n) { x }", (10, 10)),
        ("define f(\nx) { x }", (9, 9)),
        // CRLF: the line ends where its CR starts.
        ("define\r\na { x }", (6, 6)),
    ] {
        let e = compile_errs(src);
        assert_eq!(e[0].code.0, "eqn.bad-def", "{src:?}: {e:?}");
        assert_eq!(at(&e[0]), (1, span.0, span.1), "{src:?}: {e:?}");
    }
}

#[test]
fn a_bracket_after_left_or_right_is_the_words_own_in_an_argument() {
    let defs = compile("define half(x) { (x)/2 }");
    for (wrapped, body) in [
        ("half((pile(a, b) right }))", "((pile(a, b) right }))/2"),
        ("half(left [ a right ) b)", "(left [ a right ) b)/2"),
    ] {
        assert_eq!(sx(&defs, wrapped), sx(&defs, body), "{wrapped}");
    }
}

#[test]
fn declared_left_and_right_are_still_one_sided_before_a_bracket() {
    let defs = Defs::compile(
        &[],
        &[(
            Origin(1),
            "function left\nfunction right\ndefine half(x) { (x)/2 }",
        )],
        &Limits::default(),
    )
    .unwrap()
    .value;
    for (wrapped, body) in [
        ("half(left [ a right ) b)", "left [ a right ) b"),
        ("half((pile(a, b) right }))", "(pile(a, b) right })"),
        ("half(left\n[ a right\n) b)", "left [ a right ) b"),
        ("half((pile(a, b) right\n}))", "(pile(a, b) right })"),
    ] {
        assert_eq!(
            sx(&defs, wrapped),
            sx(&defs, &format!("({body})/2")),
            "{wrapped}"
        );
    }
}

#[test]
fn a_newline_between_left_and_its_bracket_is_whitespace_in_a_group() {
    let defs = Defs::empty();
    let rows = |src: &str| {
        parse(&defs, src, Style::Display, &Limits::default())
            .unwrap_or_else(|e| panic!("{src}: {e:?}"))
            .value
            .to_sexp()
    };
    assert_eq!(rows("(left\n{ a)\nb"), rows("(left { a)\nb"));
    assert_ne!(rows("(left\n{ a)\nb"), rows("(left { a)b"));
}

#[test]
fn a_one_sided_brace_in_a_body_is_not_a_group() {
    let sgn = compile("define sgn { left { cases((1, x > 0), (0)) }");
    reads_as(&sgn, "sgn", "left { cases((1, x > 0), (0))");
    let g = compile("define g { pile(a, b) right } }");
    reads_as(&g, "g", "pile(a, b) right }");
    let f = compile("define f { left { a }");
    reads_as(&f, "f", "left { a");
}

#[test]
fn angle_brackets_in_the_scanners() {
    // Review Focus 2: the argument scanner pairs `⟨ ⟩`, so the `,` is inside it.
    let d = compile("define half(x) { x/2 }");
    let s = sx(&d, "half(langle a, b rangle)");
    assert_eq!(s, sx(&Defs::empty(), "langle a, b rangle/2"));
    assert!(s.contains("(fence \"⟨\" a \",\" b \"⟩\")"), "{s}");
    reads_as(&d, "half(⟨a, b⟩)", "⟨a, b⟩/2");
    reads_as(&d, "half(⟨a, b)", "⟨a, b)/2");
    // The `define` body scanner pairs them too.
    let d = compile("define slot { langle e rangle }");
    assert_eq!(sx(&d, "slot"), "(fence \"⟨\" e \"⟩\")");
    let d = compile("define slot { left langle e }");
    assert_eq!(sx(&d, "slot"), "(delimited \"⟨\" \".\" e)");
}
