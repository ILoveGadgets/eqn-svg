mod common;

use common::invariants::{
    ALLOWED, Tok, check_latex_inert, check_latex_well_formed, reads_a_bracket, tokens,
};
use eqn_svg::{Defs, LatexOptions, Limits, Origin, Style, parse};

/// The corpus's definitions, and `Lagr`, a function whose name TeX does not know.
fn defs() -> Defs {
    let text = common::mechanics_defs();
    let extra = "function Lagr";
    Defs::compile(
        &[],
        &[(Origin(1), text.as_str()), (Origin(2), extra)],
        &Limits::default(),
    )
    .unwrap()
    .value
}

fn latex_with(defs: &Defs, src: &str, style: Style) -> String {
    parse(defs, src, style, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value
        .to_latex(&LatexOptions::default())
}

fn latex(src: &str) -> String {
    latex_with(&defs(), src, Style::Inline)
}

fn check(cases: &[(&str, &str)]) {
    let defs = defs();
    for (src, want) in cases {
        assert_eq!(latex_with(&defs, src, Style::Inline), *want, "{src}");
    }
}

/// Braces balance, `\left` pairs with `\right` and `\begin{X}` with `\end{X}`.
fn assert_well_formed(tex: &str, what: &str) {
    if let Err(e) = check_latex_well_formed(tex) {
        panic!("{what}: {e}");
    }
}

/// What untrusted input must never produce: the checker the property tests and the
/// fuzz targets share (`common/invariants.rs`), which holds the allowlist.
fn assert_inert(tex: &str, what: &str) {
    if let Err(e) = check_latex_inert(tex) {
        panic!("{what}: {e}");
    }
}

/// T4 M-3: no row of a display, in the corpus (`every_corpus_case_writes_latex`) or
/// in every display of up to three rows built from the shapes that open with `[`,
/// puts a `[` where a command would take it for an optional argument.
#[test]
fn no_command_reads_a_rows_bracket() {
    for tex in [
        r"\begin{aligned} \MoveEqLeft [a] \\ &= b \end{aligned}",
        r"\begin{aligned} a &= b \\ [c] &= d \end{aligned}",
        r"\begin{gathered}[a] \end{gathered}",
    ] {
        assert!(reads_a_bracket(&tokens(tex)), "{tex}");
    }
    assert!(!reads_a_bracket(&tokens(
        r"\begin{aligned} \MoveEqLeft {}[a] \\ {}[b] &= c \end{aligned}"
    )));
    let shapes = [
        "[a]",
        "[a] = b",
        "[a] mark = b",
        "= [b]",
        "+ [c]",
        "lineup = [d]",
        "lineup [e] = f",
        "[g].",
        "x = y",
        "col([h], [i])",
        "matrix(([j], k), ([l], m))",
    ];
    let defs = defs();
    let mut n = 0;
    for a in shapes {
        for b in shapes {
            for c in ["", "\n[z]", "\n= [z]", "\n+ [z]"] {
                let src = format!("{a}\n{b}{c}");
                let Ok(e) = parse(&defs, &src, Style::Display, &Limits::default()) else {
                    continue;
                };
                let tex = e.value.to_latex(&LatexOptions::default());
                assert!(!reads_a_bracket(&tokens(&tex)), "{src}: {tex}");
                assert_inert(&tex, &src);
                n += 1;
            }
        }
    }
    assert!(n > 300, "{n}");
}

#[test]
fn atoms_and_symbols() {
    check(&[
        ("alpha", r"\alpha"),
        ("Gamma", r"\Gamma"),
        ("del", r"\partial"),
        ("oo", r"\infty"),
        ("x_in", r"x_{\in}"),
        ("a +- b", r"a \pm b"),
        ("a xx b", r"a \times b"),
        ("f @ g", r"f \circ g"),
        ("q*p", r"q \cdot p"),
        ("a <= b != c -> d", r"a \le b \ne c \to d"),
        ("x mapsto y prop z", r"x \mapsto y \propto z"),
        ("nabla ... cdots star", r"\nabla \ldots \cdots \star"),
        // 5.29/x1
        ("C_alpha", r"C_{\alpha}"),
        // 5.T1/r3c7: a sign's command stays apart from the letter after it.
        ("+- i", r"\pm i"),
        ("-x", r"-x"),
        // 5.12/i7
        ("L' = L @ C", r"L' = L \circ C"),
        // 5.59/i3
        ("2n xx 2n", r"2 n \times 2 n"),
        // 5.174/i1
        ("p_r = hat r * vec p", r"p_{r} = \hat{r} \cdot \vec{p}"),
    ]);
}

#[test]
fn names_and_functions() {
    check(&[
        ("sin x", r"\sin x"),
        ("\"H\"", r"\text{H}"),
        ("Lagr(q)", r"\operatorname{Lagr}(q)"),
        ("Lagr", r"\mathrm{Lagr}"),
        // Two upright names are parted by a thin space; TeX spaces its operators itself.
        ("Lagr Lagr", r"\mathrm{Lagr}\,\mathrm{Lagr}"),
        ("foo^2 baz'", r"\mathrm{foo}^{2}\,\mathrm{baz}'"),
        ("foo sin x", r"\mathrm{foo} \sin x"),
        ("bold J", r"\mathbf{J}"),
        ("script L", r"\mathcal{L}"),
        ("bold 0", r"\mathbf{0}"),
        ("arctan x + Pr", r"\arctan x + \Pr"),
        // 5.52/i3
        ("x = p sin theta", r"x = p \sin \theta"),
        // 5.5/i1
        ("C_\"H\"", r"C_{\text{H}}"),
        // 5.81/x1
        ("bold z_1", r"\mathbf{z}_{1}"),
        // 5.47/i3
        (
            "script D H = tilde J @ D H",
            r"\mathcal{D} H = \tilde{J} \circ D H",
        ),
        // 5.68
        (
            "V(R) = int_R hat 1 = int_(R') det(D hat C_t),",
            r"V(R) = \int_{R} \hat{1} = \int_{R'} \det(D \hat{C}_{t}),",
        ),
        // 5.314: text among terms keeps its word spaces.
        (
            "E = -mu/(2 a) \"and\" L = sqrt(m mu a (1 - e^2)).",
            r"E = -\frac{\mu}{2 a} \text{ and } L = \sqrt{m \mu a (1 - e^{2})}.",
        ),
    ]);
}

#[test]
fn scripts_and_primes() {
    check(&[
        ("q'^i", r"q'^{i}"),
        ("x_i^2", r"x_{i}^{2}"),
        ("p''''", r"p''''"),
        ("x^(y^z)", r"x^{y^{z}}"),
        // 5.62/x2
        ("bold A^(-1)", r"\mathbf{A}^{-1}"),
        // 5.12
        ("H' = H @ C_\"H\" + K", r"H' = H \circ C_{\text{H}} + K"),
        // 5.89
        (
            "sum_i A_i = sum_i A'_i.",
            r"\sum_{i} A_{i} = \sum_{i} A'_{i}.",
        ),
        // 5.62/x3
        ("beta I^alpha", r"\beta I^{\alpha}"),
        // 5.212: TeX's prime takes a superscript only straight after it.
        (
            "H''(t; r', phi'; p'_r, p'_phi) = p'_r^2/(2m) + p'_phi^2/(2 m r'^2) + V(r') - p'_phi Omega.",
            r"H''(t; r', \varphi'; p'_{r}, p'_{\varphi}) = \frac{p'^{2}_{r}}{2 m} + \frac{p'^{2}_{\varphi}}{2 m r'^{2}} + V(r') - p'_{\varphi} \Omega.",
        ),
    ]);
}

#[test]
fn fractions_roots_accents() {
    check(&[
        ("(a)/(b)", r"\frac{a}{b}"),
        ("a // b", r"a / b"),
        ("sqrt(x+1)", r"\sqrt{x + 1}"),
        ("tilde J", r"\tilde{J}"),
        ("dot q", r"\dot{q}"),
        ("bar x + hat y", r"\bar{x} + \hat{y}"),
        // 5.184
        (
            "P = (p_1 + p_2)/(a + b)",
            r"P = \frac{p_{1} + p_{2}}{a + b}",
        ),
        // 5.26
        ("omega = sqrt(k//m)", r"\omega = \sqrt{k / m}"),
        // 5.12/i18
        ("p^2//(2m)", r"p^{2} / (2 m)"),
        // 5.47/i1
        ("tilde J", r"\tilde{J}"),
    ]);
}

/// amsmath halts on an accent whose argument holds two accents, at any depth: that
/// accent is TeX's primitive one.
#[test]
fn accents_over_two_accents() {
    let cases = [
        (
            "hat (dot x dot y)",
            r#"\mathaccent"705E{(\dot{x} \dot{y})}"#,
        ),
        (
            "tilde (hat q + hat p)",
            r#"\mathaccent"707E{(\hat{q} + \hat{p})}"#,
        ),
        (
            "bar (dot x_(dot y))",
            r#"\mathaccent"7016{(\dot{x}_{\dot{y}})}"#,
        ),
        (
            "dot (vec a vec b)",
            r#"\mathaccent"705F{(\vec{a} \vec{b})}"#,
        ),
        (
            "vec (bar a bar b)",
            r#"\mathaccent"017E{(\bar{a} \bar{b})}"#,
        ),
        // One inner accent is amsmath's own.
        ("hat (dot x y)", r"\hat{(\dot{x} y)}"),
        (
            "hat (dot x_(dot y))",
            r#"\mathaccent"705E{(\dot{x}_{\dot{y}})}"#,
        ),
        ("hat (x_(dot y))", r"\hat{(x_{\dot{y}})}"),
        // The walk reaches into fractions, stacks and big operators.
        (
            "hat ((dot a)/(dot b))",
            r#"\mathaccent"705E{\mathopen{}\left(\frac{\dot{a}}{\dot{b}}\right)\mathclose{}}"#,
        ),
        (
            "hat col(dot a, dot b)",
            r#"\mathaccent"705E{\mathopen{}\left(\begin{matrix} \dot{a} \\ \dot{b} \end{matrix}\right)\mathclose{}}"#,
        ),
        (
            "hat (sum_(dot i) dot x)",
            r#"\mathaccent"705E{\mathopen{}\left(\sum_{\dot{i}} \dot{x}\right)\mathclose{}}"#,
        ),
    ];
    check(&cases);
    for (src, _) in cases {
        assert_inert(&latex(src), src);
    }
    // Only the code that the writer writes is allowed.
    assert!(!ALLOWED.contains(&"mathaccent"));
    assert_eq!(
        tokens(r#"\mathaccent"705E{x}"#)[0],
        Tok::Command("mathaccent\"705E".into())
    );
}

#[test]
fn fences() {
    check(&[
        ("F(t, q_i)", r"F(t, q_{i})"),
        (
            "((a)/(b))",
            r"\mathopen{}\left(\frac{a}{b}\right)\mathclose{}",
        ),
        ("abs(x)", r"\lvert x\rvert"),
        ("norm(x)", r"\lVert x\rVert"),
        ("{a, b}", r"\{a, b\}"),
        ("[a; b]", r"[a; b]"),
        (
            "abs((a)/(b))",
            r"\mathopen{}\left\lvert \frac{a}{b}\right\rvert\mathclose{}",
        ),
        (
            "{sqrt(x)}",
            r"\mathopen{}\left\{\sqrt{x}\right\}\mathclose{}",
        ),
        // A script stays inside the line; only what is outside one sizes the fence.
        ("(x^((a)/(b)))", r"(x^{\frac{a}{b}})"),
        // 5.0/i2
        ("q = F(t, q')", r"q = F(t, q')"),
        // 5.25
        (
            "x(t) = A sin(omega t + phi),",
            r"x(t) = A \sin(\omega t + \varphi),",
        ),
        // 5.174/i2
        (
            "p_theta = ||vec r xx vec p||",
            r"p_{\theta} = \lVert \vec{r} \times \vec{p}\rVert",
        ),
        // 5.62/i15
        ("q = log((sin p')//q')", r"q = \log((\sin p') / q')"),
        // A script or prime rises with a sized fence: no `\mathclose{}` to take it.
        ("((a)/(b))^2", r"\mathopen{}\left(\frac{a}{b}\right)^{2}"),
        (
            "col(a,b)'",
            r"\mathopen{}\left(\begin{matrix} a \\ b \end{matrix}\right)'",
        ),
        ("((a)/(b))'_i", r"\mathopen{}\left(\frac{a}{b}\right)'_{i}"),
        // 5.217: a sized fence is spaced as plain parentheses.
        (
            "V(sqrt(x'^2 + y'^2))",
            r"V\mathopen{}\left(\sqrt{x'^{2} + y'^{2}}\right)\mathclose{}",
        ),
        // 5.11/u1
        (
            "V(r) + (1/2 p_r^2)/m + (1/2 p_phi^2)/(m r^2)",
            r"V(r) + \frac{\frac{1}{2} p_{r}^{2}}{m} + \frac{\frac{1}{2} p_{\varphi}^{2}}{m r^{2}}",
        ),
    ]);
}

#[test]
fn stacks_and_bigops() {
    check(&[
        (
            "col(t, q, p)",
            r"\mathopen{}\left(\begin{matrix} t \\ q \\ p \end{matrix}\right)\mathclose{}",
        ),
        (
            "row(p_x, p_y)",
            r"\begin{matrix} p_{x} & p_{y} \end{matrix}",
        ),
        ("pile(a, b)", r"\begin{matrix} a \\ b \end{matrix}"),
        // `\\` would read `[` as the start of a length.
        (
            "col(a, [b, c])",
            r"\mathopen{}\left(\begin{matrix} a \\ {}[b, c] \end{matrix}\right)\mathclose{}",
        ),
        (
            "[pile(a, b)]",
            r"\mathopen{}\left[\begin{matrix} a \\ b \end{matrix}\right]\mathclose{}",
        ),
        ("sum_(i=0)^n x_i", r"\sum_{i = 0}^{n} x_{i}"),
        ("oint_(del R)", r"\oint_{\partial R}"),
        ("prod_i int", r"\prod_{i} \int"),
        // 5.172
        (
            "F_2(t; r, theta; p_x, p_y) = [row(p_x, p_y)] col(r cos theta, r sin theta).",
            r"F_{2}(t; r, \theta; p_{x}, p_{y}) = \mathopen{}\left[\begin{matrix} p_{x} & p_{y} \end{matrix}\right]\mathclose{} \mathopen{}\left(\begin{matrix} r \cos \theta \\ r \sin \theta \end{matrix}\right)\mathclose{}.",
        ),
        // 5.60
        (
            "bold J_n = matrix((bold 0_(n xx n), bold 1_(n xx n)), (-bold 1_(n xx n), bold 0_(n xx n))).",
            r"\mathbf{J}_{n} = \mathopen{}\left(\begin{matrix} \mathbf{0}_{n \times n} & \mathbf{1}_{n \times n} \\ -\mathbf{1}_{n \times n} & \mathbf{0}_{n \times n} \end{matrix}\right)\mathclose{}.",
        ),
        // 5.323
        (
            "X_i = (sum_(j=0)^i m_j x_j)/(sum_(j=0)^i m_j).",
            r"X_{i} = \frac{\sum_{j = 0}^{i} m_{j} x_{j}}{\sum_{j = 0}^{i} m_{j}}.",
        ),
        // 5.236: `xi` is not a function here, so `xi(t)` is a product.
        (
            "col(xi(t), eta(t)) = eta_0 col(0, 1)",
            r"\mathopen{}\left(\begin{matrix} \xi (t) \\ \eta (t) \end{matrix}\right)\mathclose{} = \eta_{0} \mathopen{}\left(\begin{matrix} 0 \\ 1 \end{matrix}\right)\mathclose{}",
        ),
    ]);
}

#[test]
fn faces_on_quoted_text() {
    assert!(latex(r#"mono "f(x)""#).contains(r"\texttt{f(x)}"));
    assert!(latex(r#"italic "a b""#).contains(r"\textit{a b}"));
    assert!(latex(r#"bold "T""#).contains(r"\textbf{T}"));
    // Escaped as `\text` is.
    assert_eq!(
        latex(r##"mono "#$%&_{}~^\""##),
        r"\texttt{\#\$\%\&\textunderscore{}\{\}\textasciitilde{}\textasciicircum{}\textbackslash{}}"
    );
    // Among terms: mono asks for no inner space, italic does.
    assert!(latex(r#"a mono "b" c"#).contains(r"\texttt{b}"));
    assert!(latex(r#"a italic "b" c"#).contains(r"\textit{ b }"));
}

/// Decision 34 holds for italic and bold text as for plain quoted text.
#[test]
fn faced_text_keeps_the_hyphen_rule() {
    assert!(latex(r#"p italic "-part""#).contains(r"\textit{-part}"));
    assert!(latex(r#"p bold "-part""#).contains(r"\textbf{-part}"));
    assert!(latex(r#"italic "a" "-part""#).contains(r"\textit{a} \text{-part}"));
    assert!(latex(r#""a" bold "-part""#).contains(r"\text{a} \textbf{-part}"));
    assert!(latex(r#"bold "a" italic "-part""#).contains(r"\textbf{a} \textit{-part}"));
    assert!(latex(r#"p italic "-part" q"#).contains(r"\textit{-part }"));
}

/// Review Focus 1: TeX's specials and control characters in text are set literally.
#[test]
fn text_is_inert() {
    let cases = [
        (r#""\input{x}""#, r"\text{\textbackslash{}input\{x\}}"),
        (r#""\write18{rm}""#, r"\text{\textbackslash{}write18\{rm\}}"),
        (
            r#""\def\x{}""#,
            r"\text{\textbackslash{}def\textbackslash{}x\{\}}",
        ),
        (
            r#""\catcode`\^=7""#,
            r"\text{\textbackslash{}catcode\textasciigrave{}\textbackslash{}\textasciicircum{}=7}",
        ),
        (r#""\newcommand""#, r"\text{\textbackslash{}newcommand}"),
        (r#""50% & #1""#, r"\text{50\% \& \#1}"),
        (
            r#""^^5c""#,
            r"\text{\textasciicircum{}\textasciicircum{}5c}",
        ),
        (r#""{""#, r"\text{\{}"),
        (r#""}""#, r"\text{\}}"),
        (r#""~""#, r"\text{\textasciitilde{}}"),
        (r#""$x$_1""#, r"\text{\$x\$\textunderscore{}1}"),
        ("\"a\tb\"", r"\text{a b}"),
        ("\"a\u{1}\u{7f}\u{9f}b\"", r"\text{a   b}"),
        ("\"a\u{9b}b\"", r"\text{a b}"),
        // OT1 sets these as other glyphs or ligatures, so each is a command or parted.
        (
            r#""a < b > c | d""#,
            r"\text{a \textless{} b \textgreater{} c \textbar{} d}",
        ),
        (r#""-- --- -""#, r"\text{-{}- -{}-{}- -}"),
        (
            r#""``q'' ?`h !`i""#,
            r"\text{\textasciigrave{}\textasciigrave{}q\textquotesingle{}\textquotesingle{} ?\textasciigrave{}h !\textasciigrave{}i}",
        ),
        // Outside ASCII: a maths glyph in maths, a Latin-1 letter as itself, else `?`.
        (
            "\"α ∈ ≤ ∞ φ\"",
            r"\text{\ensuremath{\alpha} \ensuremath{\in} \ensuremath{\le} \ensuremath{\infty} \ensuremath{\varphi}}",
        ),
        ("\"é ‖ ß ¿\"", "\\text{é ? ß ¿}"),
        ("\"😀\u{2028}\u{ff3c}∖«þ\"", r"\text{??????}"),
        // A text as a script, and among terms.
        (r#"x_"\end{x}""#, r"x_{\text{\textbackslash{}end\{x\}}}"),
        (r#"a "}{" b"#, r"a \text{ \}\{ } b"),
        // 5.296
        (
            r#"H_r(x, q_r, p^r) = -("the" p_x "such that" f(q_r, x; p^r, p_x) = E)."#,
            r"H_{r}(x, q_{r}, p^{r}) = -(\text{the } p_{x} \text{ such that } f(q_{r}, x; p^{r}, p_{x}) = E).",
        ),
        // 5.259/u1
        (
            r#"(t, q, p) = C_a(t, q', p') "and" (t, q', p') = C_b(t, q'', p'')"#,
            r"(t, q, p) = C_{a}(t, q', p') \text{ and } (t, q', p') = C_{b}(t, q'', p'')",
        ),
        // 5.42/i1
        (r#"T @ C_"H""#, r"T \circ C_{\text{H}}"),
    ];
    let defs = defs();
    for (src, want) in cases {
        let got = latex_with(&defs, src, Style::Inline);
        assert_eq!(got, want, "{src}");
        assert_inert(&got, src);
    }
}

/// The deepest nest of `open`…`close` round `x` that parses, and its LaTeX.
fn deepest(open: &str, close: &str) -> (String, String) {
    let limits = Limits::default();
    let defs = Defs::empty();
    for n in (1..=limits.max_depth as usize).rev() {
        let source = format!("{}x{}", open.repeat(n), close.repeat(n));
        if let Ok(e) = parse(&defs, &source, Style::Inline, &limits) {
            assert!(n >= 64, "{open}: only {n} deep");
            return (source, e.value.to_latex(&LatexOptions::default()));
        }
    }
    panic!("{open}: no nest parses");
}

/// Tokens charged for `source` with no definitions: one each, and one more per 64
/// bytes of payload.
fn charged(source: &str) -> u64 {
    use eqn_svg::lex::{TokKind, lex};
    lex(source, &Limits::default())
        .unwrap()
        .into_iter()
        .map(|t| match t.kind {
            TokKind::Name(s) | TokKind::Number(s) | TokKind::Text(s) => 1 + s.len() as u64 / 64,
            _ => 1,
        })
        .sum()
}

fn assert_within_bound(source: &str, tex: &str, what: &str) {
    let bound = common::LATEX.of(charged(source), common::payload(source));
    assert!(tex.len() <= bound, "{what}: {} > {bound}", tex.len());
}

/// Review Focus 4: trees at the depth limit, and a source at the token limit.
#[test]
fn latex_at_the_limits() {
    let run = || {
        let nests = [
            ("(", ")"),
            ("{", "}"),
            ("[", "]"),
            // Bars nest only as `abs`: `||` is a norm.
            ("abs(", ")"),
            ("norm(", ")"),
            ("sqrt(", ")"),
            ("x^(", ")"),
            ("((", ")/x)"),
            ("sum_(", ")"),
            ("tilde (", ")"),
            // Every accent but the last two is primitive, the longest form per token.
            ("hat ", ""),
            ("col(", ")"),
            // A sized fence round a big operator: the most structure per token.
            ("(sum ", ")"),
        ];
        for (open, close) in nests {
            let (source, tex) = deepest(open, close);
            assert_well_formed(&tex, open);
            assert_within_bound(&source, &tex, open);
        }
        // A flat source as long as `max_tokens` allows.
        let limits = Limits::default();
        let source = "x ".repeat(limits.max_tokens as usize);
        let e = parse(&Defs::empty(), &source, Style::Inline, &limits).unwrap();
        let tex = e.value.to_latex(&LatexOptions::default());
        assert_within_bound(&source, &tex, "flat");
    };
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn every_corpus_case_writes_latex() {
    let Some((cases, _)) = common::corpus() else {
        return;
    };
    assert_eq!(cases.len(), 1088);
    let defs = defs();
    for case in &cases {
        let tex = latex_with(&defs, &case.source, case.style);
        assert!(!tex.is_empty(), "{}", case.id);
        assert_inert(&tex, &case.id);
    }
}

/// A script or prime after `\mathclose{}` would hang on that empty atom, low beside
/// the fence, not on the fence's delimiter (5.304, 5.305, 5.307).
#[test]
fn scripts_rise_with_sized_fences() {
    let Some((cases, _)) = common::corpus() else {
        return;
    };
    let defs = defs();
    let mut scripted = 0;
    for case in &cases {
        let tex = latex_with(&defs, &case.source, case.style);
        for (at, _) in tex.match_indices(r"\mathclose{}") {
            let next = tex[at + r"\mathclose{}".len()..].chars().next();
            assert!(
                !matches!(next, Some('^' | '_' | '\'')),
                "{}: script on \\mathclose{{}} in {tex}",
                case.id
            );
        }
        scripted += tex.matches(r"\right)^").count();
    }
    // 5.304, 5.305 and 5.307 each script a sized fence.
    assert!(scripted >= 3, "{scripted}");
}

#[test]
fn latex_is_deterministic() {
    let Some((cases, _)) = common::corpus() else {
        return;
    };
    let all = |defs: &Defs| -> Vec<String> {
        cases
            .iter()
            .map(|c| latex_with(defs, &c.source, c.style))
            .collect()
    };
    let first = all(&defs());
    assert_eq!(first, all(&defs()));
    let opts = LatexOptions::default();
    let e = parse(
        &defs(),
        "sum_(i=0)^n x_i",
        Style::Inline,
        &Limits::default(),
    )
    .unwrap()
    .value;
    assert_eq!(e.to_latex(&opts), e.to_latex(&opts));
    assert_eq!(latex("x"), latex("x"));
}

fn display_latex(defs: &Defs, src: &str, opts: &LatexOptions) -> (eqn_svg::Expr, String) {
    let e = parse(defs, src, Style::Display, &Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .value;
    let tex = e.to_latex(opts);
    (e, tex)
}

/// Review Focus 5: each row of a display puts `&` where the layout puts the column,
/// sits past the column when it continues a right-hand side, or stands at the margin.
#[test]
fn latex_rows_follow_the_layout() {
    let cases = [
        // 5.3: every row aligns at its first relation.
        (
            "p' = del_2 L'(t, q', v')\n= del_2 L(t, F(t, q'), del_0 F(t, q') + del_1 F(t, q') v') del_1 F(t, q')\n= p del_1 F(t, q'),",
            r"\begin{aligned} p' &= \partial_{2} L'(t, q', v') \\ &= \partial_{2} L(t, F(t, q'), \partial_{0} F(t, q') + \partial_{1} F(t, q') v') \partial_{1} F(t, q') \\ &= p \partial_{1} F(t, q'), \end{aligned}",
        ),
        // 5.7, first and last rows: a first row that stands alone, left of the column.
        (
            "H'(t, q', p')\n= p' v' - L'(t, q', v')\n= H(t, q, p) - p del_0 F(t, q'),",
            r"\begin{aligned} \MoveEqLeft H'(t, q', p') \\ &= p' v' - L'(t, q', v') \\ &= H(t, q, p) - p \partial_{0} F(t, q'), \end{aligned}",
        ),
        // 5.8: a continuation starts where the right-hand side above it starts.
        (
            "H'(t, q', p') = H(t, F(t, q'), p' (del_1 F(t, q'))^(-1))\n- (p' (del_1 F(t, q'))^(-1)) del_0 F(t, q').",
            r"\begin{aligned} H'(t, q', p') &= H(t, F(t, q'), p' (\partial_{1} F(t, q'))^{-1}) \\ &\phantom{{} = {}} -(p' (\partial_{1} F(t, q'))^{-1}) \partial_{0} F(t, q'). \end{aligned}",
        ),
        // 5.113: two left sides at the margin; the first one's sign stays unary.
        (
            "-(del_2 H')^j (del_1 (del_2 F_1)_j)_i\n= (del_1 H)_i + (del_2 H)^j (del_1 (del_1 F_1)_j)_i + (del_1 del_0 F_1)_i\n(del_1 H')_i - (del_2 H')^j (del_2 (del_2 F_1)_j)_i\n= (del_2 H)^j (del_2 (del_1 F_1)_j)_i + (del_2 del_0 F_1)_i",
            r"\begin{aligned} \MoveEqLeft {-}(\partial_{2} H')^{j} (\partial_{1} (\partial_{2} F_{1})_{j})_{i} \\ &= (\partial_{1} H)_{i} + (\partial_{2} H)^{j} (\partial_{1} (\partial_{1} F_{1})_{j})_{i} + (\partial_{1} \partial_{0} F_{1})_{i} \\ \MoveEqLeft (\partial_{1} H')_{i} - (\partial_{2} H')^{j} (\partial_{2} (\partial_{2} F_{1})_{j})_{i} \\ &= (\partial_{2} H)^{j} (\partial_{2} (\partial_{1} F_{1})_{j})_{i} + (\partial_{2} \partial_{0} F_{1})_{i} \end{aligned}",
        ),
        // 5.173: two left sides on one column; `\\` must not read the `[` as a length.
        (
            "(x, y) = del_2 F_2(t; r, theta; p_x, p_y)\n= (r cos theta, r sin theta)\n[p_r, p_theta] = del_1 F_2(t; r, theta; p_x, p_y)\n= [p_x cos theta + p_y sin theta, -p_x r sin theta + p_y r cos theta].",
            r"\begin{aligned} (x, y) &= \partial_{2} F_{2}(t; r, \theta; p_{x}, p_{y}) \\ &= (r \cos \theta, r \sin \theta) \\ {}[p_{r}, p_{\theta}] &= \partial_{1} F_{2}(t; r, \theta; p_{x}, p_{y}) \\ &= [p_{x} \cos \theta + p_{y} \sin \theta, -p_{x} r \sin \theta + p_{y} r \cos \theta]. \end{aligned}",
        ),
        // A mark at the second relation, and `lineup` at the start of a row.
        (
            "a = b mark = c\nlineup = d",
            r"\begin{aligned} a = b &= c \\ &= d \end{aligned}",
        ),
        (
            "a = b\n+ c",
            r"\begin{aligned} a &= b \\ &\phantom{{} = {}} +c \end{aligned}",
        ),
        // The phantom is the relation at the point, not the first one.
        (
            "a = b mark <= c\n+ d",
            r"\begin{aligned} a = b &\le c \\ &\phantom{{} \le {}} +d \end{aligned}",
        ),
        // No alignment point anywhere: every row is centred, the sign kept binary.
        ("x\n+ y", r"\begin{gathered} x \\ {}+y \end{gathered}"),
        // A continuation with nothing to continue is indented from the column.
        (
            "x\n+ y\nz = w",
            r"\begin{aligned} \MoveEqLeft x \\ &\qquad +y \\ z &= w \end{aligned}",
        ),
        (
            "a = b.\n+ c",
            r"\begin{aligned} a &= b. \\ &\qquad +c \end{aligned}",
        ),
        // A continuation with its own relation aligns there; its sign stays binary.
        (
            "a = b\n+ c = d",
            r"\begin{aligned} a &= b \\ {}+c &= d \end{aligned}",
        ),
        // `lineup +`: the point is the row's start, and a continuation sits there.
        (
            "lineup + x\n+ y\n= z",
            r"\begin{aligned} &+x \\ &+y \\ &= z \end{aligned}",
        ),
        // `\MoveEqLeft` and `\begin` would each read a `[` as an optional argument.
        (
            "[a, b]\n= c",
            r"\begin{aligned} \MoveEqLeft {}[a, b] \\ &= c \end{aligned}",
        ),
        (
            "[a]\n[b]",
            r"\begin{gathered} {}[a] \\ {}[b] \end{gathered}",
        ),
        // T4 M-4: a marked first row, then a margin row; the margin row's `[` guarded.
        (
            "lineup = b\n+ c\nd\n= e",
            r"\begin{aligned} &= b \\ &\phantom{{} = {}} +c \\ \MoveEqLeft d \\ &= e \end{aligned}",
        ),
        (
            "a mark = b\nc\n= d",
            r"\begin{aligned} a &= b \\ \MoveEqLeft c \\ &= d \end{aligned}",
        ),
        (
            "[a] mark = b\n[c]\n= d",
            r"\begin{aligned} {}[a] &= b \\ \MoveEqLeft {}[c] \\ &= d \end{aligned}",
        ),
    ];
    let defs = defs();
    for (src, want) in cases {
        let (e, got) = display_latex(&defs, src, &LatexOptions::default());
        assert_eq!(got, want, "{src}");
        assert_inert(&got, src);
        // Each row's `&` is where the layout's column is: before the point of a row
        // that has one, before a continuation's offset, and in no other row.
        let rows = got
            .trim_start_matches(r"\begin{aligned} ")
            .trim_start_matches(r"\begin{gathered} ")
            .trim_end_matches(r" \end{aligned}")
            .trim_end_matches(r" \end{gathered}");
        let rows: Vec<&str> = rows.split(r" \\ ").collect();
        assert_eq!(rows.len(), e.rows().len(), "{src}");
        let aligned = got.starts_with(r"\begin{aligned}");
        for (row, tex) in e.rows().iter().zip(&rows) {
            let column = aligned && (row.mark.is_some() || row.continuation);
            assert_eq!(
                tex.matches('&').count(),
                usize::from(column),
                "{src}: {tex}"
            );
            if aligned && row.mark.is_none() {
                assert_eq!(tex.starts_with('&'), row.continuation, "{src}: {tex}");
                assert_eq!(
                    tex.starts_with(r"\MoveEqLeft "),
                    !row.continuation,
                    "{src}: {tex}"
                );
            }
        }
    }
}

#[test]
fn align_mark_inline() {
    let defs = defs();
    let mark = LatexOptions { align_mark: true };
    let inline = |src: &str, opts: &LatexOptions| {
        parse(&defs, src, Style::Inline, &Limits::default())
            .unwrap()
            .value
            .to_latex(opts)
    };
    assert_eq!(inline("a mark = b", &mark), "a &= b");
    assert_eq!(inline("a mark = b", &LatexOptions::default()), "a = b");
    // Only a written mark: the first relation is not one.
    assert_eq!(inline("a = b", &mark), "a = b");
    assert_eq!(inline("a = b mark = c", &mark), "a = b &= c");
    // One display row is content only, its `lineup +` sign binary either way.
    assert_eq!(display_latex(&defs, "lineup = b", &mark).1, "&= b");
    assert_eq!(display_latex(&defs, "lineup + x", &mark).1, "&+x");
    assert_eq!(
        display_latex(&defs, "lineup + x", &LatexOptions::default()).1,
        "{}+x"
    );
    // A display of several rows is the same with the flag or without it.
    let src = "a mark = b\n= c";
    assert_eq!(
        display_latex(&defs, src, &mark).1,
        display_latex(&defs, src, &LatexOptions::default()).1
    );
}

/// Many short rows add per row a `\\` and the most that places a row: the bound
/// still holds.
#[test]
fn latex_rows_within_the_bound() {
    let defs = Defs::empty();
    let mut worst = (0.0, String::new());
    for n in [1, 64, 1000] {
        for (head, row) in [
            ("x", "\nx"),
            ("x", "\n-epsilon"),
            ("x", "\n[x]"),
            ("a prop b", "\n+ epsilon"),
            ("a prop b", "\n+ [x]"),
            ("a = b.", "\n+ epsilon"),
            ("x", "\n+ epsilon"),
            ("x", "\n= x"),
            ("lineup + x", "\n+ epsilon"),
        ] {
            let source = format!("{head}{}", row.repeat(n));
            let (_, tex) = display_latex(&defs, &source, &LatexOptions::default());
            assert_inert(&tex, &source);
            assert_within_bound(&source, &tex, &source[..source.len().min(40)]);
            let rest = tex.len().saturating_sub(
                common::LATEX.per_byte * common::payload(&source) + common::LATEX.fixed,
            );
            let ratio = rest as f64 / charged(&source) as f64;
            if ratio > worst.0 {
                worst = (ratio, format!("{head}{row} x {n}"));
            }
        }
    }
    println!("worst structural bytes per charged token: {worst:?}");
}

#[test]
fn one_sided_brackets_use_a_null_delimiter() {
    assert_eq!(latex("left { a"), r"\mathopen{}\left\{a\right.\mathclose{}");
    assert_eq!(
        latex("a right }"),
        r"\mathopen{}\left.a\right\}\mathclose{}"
    );
    assert_eq!(
        latex("left [ a right )"),
        r"\mathopen{}\left[a\right)\mathclose{}"
    );
}

#[test]
fn a_scripted_span_drops_its_mathclose() {
    let s = latex("left ( a right )^2");
    assert!(s.starts_with(r"\mathopen{}\left(a\right)^"), "{s}");
    assert!(!s.contains(r"\mathclose{}"), "{s}");
}

#[test]
fn cases_is_an_array_of_left_columns() {
    assert_eq!(
        latex("cases((a, b), (c))"),
        r"\begin{array}{@{}ll@{}} a & b \\ c \end{array}"
    );
    let s = latex(r#"|x| = left { cases((x, "if" x > 0), (0, "if" x = 0), (-x, "if" x < 0))"#);
    assert!(
        s.contains(r"\left\{\begin{array}{@{}ll@{}} x & \text{if } x > 0 \\ 0 & "),
        "{s}"
    );
}

#[test]
fn cases_takes_its_columns_from_the_longest_row() {
    let out = latex("cases((a), (b, c))");
    assert!(out.contains("{@{}ll@{}}"), "{out}");
}

#[test]
fn approx_gets_and_a_lone_symbol() {
    assert!(latex("a approx b").contains(r"\approx"));
    assert!(latex("a gets b").contains(r"\gets"));
    assert!(latex("mapsto").contains(r"\mapsto"));
    assert!(latex("a ddots b").contains(r"\ddots"));
}

#[test]
fn factorial_is_a_bang_after_its_base() {
    assert_eq!(latex("n!"), "n!");
    assert!(latex("(n - 1)!").ends_with('!'), "{}", latex("(n - 1)!"));
}

#[test]
fn angle_brackets() {
    check(&[
        ("langle a rangle", r"\langle a\rangle"),
        ("langle a, b rangle", r"\langle a, b\rangle"),
        (
            "langle (a)/(b) rangle",
            r"\mathopen{}\left\langle \frac{a}{b}\right\rangle\mathclose{}",
        ),
        (
            "left langle a",
            r"\mathopen{}\left\langle a\right.\mathclose{}",
        ),
        (
            "a right rangle",
            r"\mathopen{}\left.a\right\rangle\mathclose{}",
        ),
    ]);
    for src in [
        "langle a rangle b",
        "langle a rangle x_1",
        "langle (a)/(b) rangle c",
    ] {
        let tex = latex(src);
        assert_well_formed(&tex, src);
        // A letter after `\rangle` must not run into the command.
        assert!(
            !tex.contains(r"\ranglea") && !tex.contains(r"\ranglex"),
            "{tex}"
        );
    }
}

#[test]
fn frac_draws_no_parentheses() {
    let l = latex("sin frac(x/3)");
    assert!(l.contains("\\frac{x}{3}"), "{l}");
    assert!(!l.contains("\\left("), "{l}");
}
