use eqn_svg::{Defs, Limits, Origin, Style, parse};

const FA: &str = "<mo>&#x2061;</mo>";
const IT: &str = "<mo>&#x2062;</mo>";
const NS: &str = "xmlns=\"http://www.w3.org/1998/Math/MathML\"";

fn defs() -> Defs {
    Defs::compile(
        &[],
        &[(Origin(1), "function F L H K V C\noperator D")],
        &Limits::default(),
    )
    .unwrap()
    .value
}
fn expr(src: &str, style: Style) -> eqn_svg::Expr {
    parse(&defs(), src, style, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
}
fn inline(src: &str) -> String {
    expr(src, Style::Inline).to_mathml(Style::Inline)
}
fn display(src: &str) -> String {
    expr(src, Style::Display).to_mathml(Style::Display)
}
/// The MathML between the root's tags.
fn body(src: &str) -> String {
    let m = inline(src);
    let start = m.find('>').unwrap() + 1;
    m[start..m.len() - "</math>".len()].to_string()
}
fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

#[test]
fn membership_is_a_relation() {
    assert!(body("a in A").contains("<mi>a</mi><mo>∈</mo><mi>A</mi>"));
    assert_eq!(body("x_in"), "<msub><mi>x</mi><mo>∈</mo></msub>");
}

#[test]
fn application_is_recorded() {
    let m = inline("F(t)");
    assert!(
        m.contains(&format!("<mi>F</mi>{FA}<mrow><mo>(</mo>")),
        "{m}"
    );
    assert!(inline("cos theta").contains(&format!("<mi>cos</mi>{FA}<mi>θ</mi>")));
    assert!(!m.contains('\u{2061}'), "written as a character reference");
}

#[test]
fn multiplication_is_recorded() {
    let m = inline("2 (a)");
    assert!(
        m.contains(&format!("<mn>2</mn>{IT}<mrow><mo>(</mo>")),
        "{m}"
    );
    assert!(!m.contains(FA));
    assert!(!m.contains('\u{2062}'), "written as a character reference");
}

#[test]
fn times_marks_only_ordinary_neighbours() {
    assert_eq!(count(&inline("a b c"), IT), 2);
    assert_eq!(count(&inline("alpha x"), IT), 1);
    assert_eq!(count(&inline("2 F(x) p"), IT), 2);
    for src in [
        "a sum_i b",
        "a int b",
        "a star b",
        "a del",
        "a \"and\" b",
        "a star^2",
        "a ... b",
        "a cdots b",
        "a del_1",
    ] {
        assert_eq!(count(&inline(src), IT), 0, "{src}");
    }
}

#[test]
fn marks_that_are_not_letters_are_operators() {
    assert_eq!(body("..."), "<mo>…</mo>");
    assert_eq!(body("cdots"), "<mo>⋯</mo>");
    assert_eq!(body("s^star"), "<msup><mi>s</mi><mo>⋆</mo></msup>");
    assert!(!inline("a star b").contains(">⋆</mi>"));
}

#[test]
fn text_is_upright_inside_a_subscript() {
    assert_eq!(body("C_\"H\""), "<msub><mi>C</mi><mtext>H</mtext></msub>");
}

#[test]
fn operators() {
    assert_eq!(body("del_1"), "<msub><mo>∂</mo><mn>1</mn></msub>");
    assert_eq!(
        body("del_1 F"),
        format!("<mrow><msub><mo>∂</mo><mn>1</mn></msub>{FA}<mi>F</mi></mrow>")
    );
    assert_eq!(
        body("del F"),
        format!("<mrow><mo>∂</mo>{FA}<mi>F</mi></mrow>")
    );
    assert_eq!(
        body("D F"),
        format!("<mrow><mi>D</mi>{FA}<mi>F</mi></mrow>")
    );
}

#[test]
fn a_prime_shares_the_superscript() {
    assert_eq!(
        body("q'^i"),
        "<msup><mi>q</mi><mrow><mo>′</mo><mi>i</mi></mrow></msup>"
    );
    assert_eq!(
        body("p'_r^2"),
        "<msubsup><mi>p</mi><mi>r</mi><mrow><mo>′</mo><mn>2</mn></mrow></msubsup>"
    );
}

#[test]
fn greek_capitals_are_upright() {
    assert_eq!(body("Omega"), "<mi mathvariant=\"normal\">Ω</mi>");
    assert_eq!(body("omega"), "<mi>ω</mi>");
}

#[test]
fn quoted_words_keep_a_word_space() {
    assert_eq!(
        body(r#"a "and" b"#),
        "<mrow><mi>a</mi><mtext>&#xA0;and&#xA0;</mtext><mi>b</mi></mrow>"
    );
    assert_eq!(
        body(r#""the" b"#),
        "<mrow><mtext>the&#xA0;</mtext><mi>b</mi></mrow>"
    );
    // A word that begins with a hyphen goes on from the term before it.
    assert_eq!(
        body(r#"a "-part""#),
        "<mrow><mi>a</mi><mtext>-part</mtext></mrow>"
    );
    assert_eq!(
        body(r#"a "-part" b"#),
        "<mrow><mi>a</mi><mtext>-part&#xA0;</mtext><mi>b</mi></mrow>"
    );
    assert_eq!(
        body(r#"sin x "-part""#),
        "<mrow><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mtext>-part</mtext></mrow>"
    );
    assert_eq!(
        body(r#""and" "-part""#),
        "<mrow><mtext>and</mtext><mtext>-part</mtext></mrow>"
    );
    assert_eq!(body(r#"C_"H""#), "<msub><mi>C</mi><mtext>H</mtext></msub>");
}

#[test]
fn fonts_are_letters() {
    assert_eq!(body("script D"), "<mi>𝒟</mi>");
    assert_eq!(body("bold J"), "<mi>𝐉</mi>");
    assert_eq!(body("bold 1"), "<mn>𝟏</mn>");
}

#[test]
fn solidus_and_vector() {
    assert_eq!(body("a//b"), "<mrow><mi>a</mi><mo>/</mo><mi>b</mi></mrow>");
    assert!(body("vec p").contains("<mo>→</mo>"));
}

#[test]
fn primes_are_superscripts() {
    assert_eq!(body("q'"), "<msup><mi>q</mi><mo>′</mo></msup>");
    assert_eq!(body("q''"), "<msup><mi>q</mi><mo>″</mo></msup>");
    assert_eq!(
        body("q'_i"),
        "<msubsup><mi>q</mi><mi>i</mi><mo>′</mo></msubsup>"
    );
}

#[test]
fn scripts_have_two_children() {
    assert_eq!(
        body("x^(2n)"),
        format!("<msup><mi>x</mi><mrow><mn>2</mn>{IT}<mi>n</mi></mrow></msup>")
    );
    assert_eq!(
        body("x_i^2"),
        "<msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup>"
    );
    assert_eq!(
        body("(x+1)^2"),
        "<msup><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mo>)</mo></mrow><mn>2</mn></msup>"
    );
    assert_eq!(
        body("x_(a, b)"),
        "<msub><mi>x</mi><mrow><mi>a</mi><mo>,</mo><mi>b</mi></mrow></msub>"
    );
}

#[test]
fn structure() {
    assert_eq!(
        body("(a+b)/(c+d)"),
        "<mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mi>c</mi><mo>+</mo><mi>d</mi></mrow></mfrac>"
    );
    assert_eq!(
        body("sqrt(x+1)"),
        "<msqrt><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></msqrt>"
    );
    assert_eq!(
        body("tilde J"),
        "<mover accent=\"true\"><mi>J</mi><mo>˜</mo></mover>"
    );
    assert_eq!(body("-a"), "<mrow><mo>−</mo><mi>a</mi></mrow>");
    assert_eq!(body("+- i"), "<mrow><mo>±</mo><mi>i</mi></mrow>");
    assert_eq!(
        body("a +- b - c"),
        "<mrow><mi>a</mi><mo>±</mo><mi>b</mi><mo>−</mo><mi>c</mi></mrow>"
    );
    assert_eq!(
        body("a + b - c"),
        "<mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>−</mo><mi>c</mi></mrow>"
    );
    assert_eq!(
        body("[a; b]"),
        "<mrow><mo>[</mo><mrow><mi>a</mi><mo>;</mo><mi>b</mi></mrow><mo>]</mo></mrow>"
    );
    assert_eq!(body("|x|"), "<mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow>");
}

#[test]
fn large_operators() {
    assert_eq!(
        body("sum_(i=0)^n"),
        "<munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow><mi>n</mi></munderover>"
    );
    assert_eq!(body("sum_i"), "<munder><mo>∑</mo><mi>i</mi></munder>");
    assert_eq!(body("sum^n"), "<mover><mo>∑</mo><mi>n</mi></mover>");
    assert_eq!(
        body("int_a^b"),
        "<msubsup><mo>∫</mo><mi>a</mi><mi>b</mi></msubsup>"
    );
    assert_eq!(body("oint_R"), "<msub><mo>∮</mo><mi>R</mi></msub>");
    assert_eq!(body("int^b"), "<msup><mo>∫</mo><mi>b</mi></msup>");
    assert_eq!(body("sum"), "<mo>∑</mo>");
}

#[test]
fn stacks() {
    let cell = |x: &str| format!("<mtd><mi>{x}</mi></mtd>");
    let col = format!("<mtr>{}</mtr><mtr>{}</mtr>", cell("a"), cell("b"));
    assert_eq!(body("pile(a, b)"), format!("<mtable>{col}</mtable>"));
    assert_eq!(
        body("col(a, b)"),
        format!("<mrow><mo>(</mo><mtable>{col}</mtable><mo>)</mo></mrow>")
    );
    assert_eq!(
        body("row(a, b)"),
        format!("<mtable><mtr>{}{}</mtr></mtable>", cell("a"), cell("b"))
    );
    assert_eq!(
        body("matrix((a),(b))"),
        format!("<mrow><mo>(</mo><mtable>{col}</mtable><mo>)</mo></mrow>")
    );
}

#[test]
fn roots_of_the_document() {
    assert_eq!(inline("x"), format!("<math {NS}><mi>x</mi></math>"));
    assert_eq!(
        display("x"),
        format!("<math {NS} display=\"block\"><mi>x</mi></math>")
    );
    assert_eq!(
        expr("x", Style::Display).to_mathml(Style::Inline),
        inline("x")
    );
}

#[test]
fn three_rows_are_a_table() {
    let m = display("p' = a\n= b\n= c,");
    assert_eq!(count(&m, "<mtable"), 1);
    assert_eq!(count(&m, "<mtr>"), 3);
    assert!(m.contains("display=\"block\""));
    assert!(
        m.contains("<mtr><mtd/><mtd><mrow><mo>=</mo><mi>b</mi></mrow></mtd></mtr>"),
        "{m}"
    );
    assert!(m.contains(
        "<mtr><mtd><msup><mi>p</mi><mo>′</mo></msup></mtd><mtd><mrow><mo>=</mo><mi>a</mi></mrow></mtd></mtr>"
    ), "{m}");
    assert!(
        m.contains("<mtd><mrow><mo>=</mo><mi>c</mi><mo>,</mo></mrow></mtd>"),
        "{m}"
    );
}

#[test]
fn inline_has_no_table_and_ignores_marks() {
    assert!(!inline("a mark = b").contains("mtable"));
    assert_eq!(
        body("a mark = b"),
        "<mrow><mi>a</mi><mo>=</mo><mi>b</mi></mrow>"
    );
    // A display expression written inline keeps its rows but drops the table.
    let m = expr("a = b\n= c", Style::Display).to_mathml(Style::Inline);
    assert!(!m.contains("mtable"), "{m}");
    assert!(!m.contains("<mtd"), "{m}");
    assert!(!m.contains("display="), "{m}");
    assert_eq!(count(&m, "<mi>c</mi>"), 1);
}

#[test]
fn one_display_row_has_no_table() {
    assert!(!display("a = b").contains("mtable"));
}

#[test]
fn rows_with_no_mark() {
    let m = display("a\n= b");
    assert!(
        m.contains("<mtr><mtd columnspan=\"2\"><mi>a</mi></mtd></mtr>"),
        "{m}"
    );
    assert!(
        m.contains("<mtr><mtd/><mtd><mrow><mo>=</mo><mi>b</mi></mrow></mtd></mtr>"),
        "{m}"
    );
    assert_eq!(
        display("a\nb"),
        format!(
            "<math {NS} display=\"block\"><mtable columnalign=\"left\"><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mi>b</mi></mtd></mtr></mtable></math>"
        )
    );
}

#[test]
fn a_continuation_is_binary_and_sits_in_the_right_column() {
    let m = display("a = b\n- y + d");
    assert!(m.contains(
        "<mtr><mtd/><mtd><mspace width=\"1em\"/><mrow><mrow><mo form=\"infix\">−</mo><mi>y</mi></mrow><mo>+</mo><mi>d</mi></mrow></mtd></mtr>"
    ), "{m}");
    // Only the first of two is binary.
    let m = display("a = b\n- - y");
    assert_eq!(count(&m, "form=\"infix\""), 1, "{m}");
    assert_eq!(count(&m, "<mo>−</mo>"), 1, "{m}");
    // No anchor, so it spans.
    let m = display("a = b.\n- y");
    assert!(
        m.contains("<mtd columnspan=\"2\"><mrow><mo form=\"infix\">−</mo>"),
        "{m}"
    );
    // With a relation of its own it aligns there, and the left cell holds the operator.
    let m = display("a = b\n- y = d");
    assert!(
        m.contains("<mtd><mrow><mo form=\"infix\">−</mo><mi>y</mi></mrow></mtd><mtd>"),
        "{m}"
    );
}

#[test]
fn text_is_escaped() {
    assert!(inline("\"a<b&c\"").contains("<mtext>a&lt;b&amp;c</mtext>"));
    assert_eq!(
        body("a < b"),
        "<mrow><mi>a</mi><mo>&lt;</mo><mi>b</mi></mrow>"
    );
    assert_eq!(
        body("a > b"),
        "<mrow><mi>a</mi><mo>&gt;</mo><mi>b</mi></mrow>"
    );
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
        assert!(!deepest.to_mathml(Style::Inline).is_empty());
    }
}

/// An `mtable` cell is compact, which would move `∑`'s limits beside it. §6 sets
/// them beneath in a display, as the book does with `mstyle` ((5.138)).
#[test]
fn a_sum_in_a_display_row_keeps_its_limits_beneath() {
    let m = display("a = sum_i x\n= b");
    assert!(
        m.contains("<mstyle displaystyle=\"true\"><munder><mo>∑</mo><mi>i</mi></munder></mstyle>"),
        "{m}"
    );
    let m = display("a = (sum_i x)/2\n= b^(sum_i x)");
    assert!(
        !m.contains("mstyle"),
        "in a fraction or a script they stay beside: {m}"
    );
    assert!(!inline("a = sum_i x").contains("mstyle"));
    assert!(
        !display("a = sum_i x").contains("mstyle"),
        "outside a table, display style holds"
    );
}

/// A big operator in a row of a display table keeps its display size, as the book's
/// `mstyle` does ((5.120), (5.122)). An integral's limits stay beside it (§6).
#[test]
fn a_big_operator_in_a_display_row_keeps_its_size() {
    let m = display("a = int_0^1 x\n= b");
    assert!(
        m.contains("<mstyle displaystyle=\"true\"><msubsup><mo>∫</mo>"),
        "{m}"
    );
    let m = display("a = oint_R x\n= b");
    assert!(
        m.contains("<mstyle displaystyle=\"true\"><msub><mo>∮</mo>"),
        "{m}"
    );
    let m = display("a = sum x\n= b");
    assert!(
        m.contains("<mstyle displaystyle=\"true\"><mo>∑</mo></mstyle>"),
        "{m}"
    );
    assert!(!inline("a = int_0^1 x").contains("mstyle"));
    assert!(
        !display("a = int_0^1 x").contains("mstyle"),
        "outside a table, display style holds"
    );
    assert!(
        !display("a = (int_0^1 x)/2\n= b").contains("mstyle"),
        "in a fraction it stays small"
    );
}

#[test]
fn no_times_between_an_undeclared_name_and_a_group() {
    const T: &str = "&#x2062;";
    assert!(!inline("p (a + b)").contains(T));
    assert!(!inline("p' (a + b)").contains(T));
    assert!(!inline("p_x (a + b)").contains(T));
    for src in [
        "omega (x)",
        "Omega (x)",
        "omega' (x)",
        "bold J (x)",
        "script L (x)",
    ] {
        assert!(!inline(src).contains(T), "{src}");
    }
    for src in ["oo (x)", "nabla (x)", "2 (x)"] {
        assert!(inline(src).contains(T), "{src} is no name");
    }
    assert!(inline("p q").contains(T), "two names are still a product");
    assert!(inline("2 (a + b)").contains(T), "a number is no name");
    assert!(inline("(a) (b)").contains(T), "a group is no name");
    assert!(
        inline("p [a]").contains(T),
        "only `(` is the ambiguous shape"
    );
    assert!(
        !inline("p^2 (a)").contains(T),
        "a script on the name changes nothing"
    );
    for src in ["p (a)^2", "p (a)_2", "p (a)'"] {
        assert!(
            inline(src).contains(T),
            "{src}: a group with a script of its own is no list"
        );
    }
}

/// XML's forbidden characters are dropped, as `to_mathml` says; tab and U+007F stay.
#[test]
fn forbidden_xml_characters_are_dropped() {
    let m = inline("x + \"a\u{1b}[2Jb\u{0}\tc\u{7f}\u{ffff}\"");
    assert!(m.contains("a[2Jb\tc\u{7f}</mtext>"), "{m}");
    assert!(!m.contains('\u{1b}') && !m.contains('\u{0}') && !m.contains('\u{ffff}'));
}

#[test]
fn one_sided_brackets_stretch() {
    let m = body("left { a");
    assert!(
        m.starts_with(r#"<mrow><mo fence="true" stretchy="true">{</mo>"#),
        "{m}"
    );
    assert!(!m.contains('}'));
    let m = body("left [ a right )");
    assert!(
        m.contains(r#"<mo fence="true" stretchy="true">[</mo>"#)
            && m.contains(r#"<mo fence="true" stretchy="true">)</mo></mrow>"#),
        "{m}"
    );
}

#[test]
fn cases_is_a_left_aligned_table() {
    let m = body("cases((a, b), (c))");
    assert!(m.contains(r#"<mtable columnalign="left"><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd></mtr></mtable>"#), "{m}");
    assert!(!m.contains("<mo>(</mo>"));
}

#[test]
fn lone_symbols_and_the_new_marks() {
    assert_eq!(body("mapsto"), "<mo>↦</mo>");
    assert!(body("a approx b").contains("<mo>≈</mo>"));
    assert!(body("a gets b").contains("<mo>←</mo>"));
    assert!(!body("a ddots b").contains('\u{2062}'));
    assert!(body("a ddots b").contains("<mo>⋱</mo>"));
}

#[test]
fn factorial_is_an_mo_after_its_base() {
    assert!(
        body("n!").contains("<mi>n</mi><mo>!</mo>"),
        "{}",
        body("n!")
    );
    assert!(
        body("(n - 1)!").contains("</mrow><mo>!</mo>"),
        "{}",
        body("(n - 1)!")
    );
}

#[test]
fn angle_brackets_stretch() {
    // As a pair, as `(a)` is: the operator dictionary makes `⟨ ⟩` stretchy fences.
    assert_eq!(
        body("langle a rangle"),
        body("(a)").replace('(', "⟨").replace(')', "⟩")
    );
    assert_eq!(
        body("langle a rangle"),
        "<mrow><mo>⟨</mo><mi>a</mi><mo>⟩</mo></mrow>"
    );
    let m = body("left langle a");
    assert!(
        m.starts_with(r#"<mrow><mo fence="true" stretchy="true">⟨</mo>"#),
        "{m}"
    );
}

#[test]
fn faces_on_quoted_text() {
    assert!(body(r#"mono "f(x)""#).contains(r#"<mtext mathvariant="monospace">f(x)</mtext>"#));
    assert!(body(r#"italic "ab""#).contains(r#"<mtext mathvariant="italic">ab</mtext>"#));
    assert!(body(r#"bold "T""#).contains(r#"<mtext mathvariant="bold">T</mtext>"#));
    // The text is escaped.
    assert!(body(r#"mono "a<b&c""#).contains("a&lt;b&amp;c"));
    // Among terms: mono takes no no-break space, the others do.
    let m = body(r#"a mono "b" c"#);
    assert!(
        m.contains(r#"<mtext mathvariant="monospace">b</mtext>"#),
        "{m}"
    );
    assert!(!m.contains("&#xA0;"), "{m}");
    let i = body(r#"a italic "b" c"#);
    assert!(
        i.contains(r#"<mtext mathvariant="italic">&#xA0;b&#xA0;</mtext>"#),
        "{i}"
    );
    // Decision 34 holds for italic and bold text as for plain quoted text.
    for (src, want) in [
        (
            r#"p italic "-part""#,
            r#"<mtext mathvariant="italic">-part</mtext>"#,
        ),
        (
            r#"p bold "-part""#,
            r#"<mtext mathvariant="bold">-part</mtext>"#,
        ),
        (
            r#"italic "a" "-part""#,
            r#"<mtext mathvariant="italic">a</mtext><mtext>-part</mtext>"#,
        ),
        (
            r#""a" bold "-part""#,
            r#"<mtext>a</mtext><mtext mathvariant="bold">-part</mtext>"#,
        ),
        (
            r#"p italic "-part" q"#,
            r#"<mtext mathvariant="italic">-part&#xA0;</mtext>"#,
        ),
    ] {
        let m = body(src);
        assert!(m.contains(want), "{src}: {m}");
    }
    for src in [
        r#"mono "x""#,
        r#"italic "x""#,
        r#"bold "x""#,
        r#"a mono "b" c"#,
        r#"mono "(make-rat " langle n rangle mono ")""#,
    ] {
        let m = inline(src);
        assert!(!m.contains("style=") && !m.contains("class="), "{m}");
    }
}

#[test]
fn frac_draws_no_parentheses() {
    let m = body("sin frac(x/3)");
    assert!(m.contains("<mfrac>"), "{m}");
    assert!(!m.contains("<mo>(</mo>"), "{m}");
}
