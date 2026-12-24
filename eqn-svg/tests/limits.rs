mod common;

use common::{LATEX, MATHML, SVG, TEXT, payload};

use eqn_svg::lex::lex;
use eqn_svg::{
    Defs, Expr, LatexOptions, LayoutOptions, Limits, Origin, Style, SvgOptions, parse,
    render_svg_with,
};

fn limits_with(f: impl FnOnce(&mut Limits)) -> Limits {
    let mut l = Limits::default();
    f(&mut l);
    l
}

#[test]
fn input_limit_is_cheap() {
    let limits = Limits::default();
    let big = "x".repeat(limits.max_input_bytes as usize + 1);
    let errs = parse(&Defs::empty(), &big, Style::Inline, &limits).unwrap_err();
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].code.0, "limit.input");

    let errs = Defs::compile(&[], &[(Origin(7), big.as_str())], &limits).unwrap_err();
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].code.0, "limit.input");
    match &errs[0].location {
        eqn_svg::Location::Source { origin, span } => {
            assert_eq!(*origin, Origin(7));
            assert_eq!((span.start, span.end), (1 << 20, (1 << 20) + 1));
        }
        other => panic!("{other:?}"),
    }

    // Exactly at the limit is accepted.
    let fits = "x".repeat(limits.max_input_bytes as usize);
    assert!(lex(&fits, &limits).is_ok());

    // 64 MiB of one identifier is refused at once, and the same through render_svg_with.
    let huge = "x".repeat(64 * 1024 * 1024);
    let start = std::time::Instant::now();
    let errs = lex(&huge, &limits).unwrap_err();
    assert_eq!(errs[0].code.0, "limit.input");
    let errs = render_svg_with(
        &Defs::empty(),
        &huge,
        Style::Inline,
        &SvgOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(errs[0].code.0, "limit.input");
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}

#[test]
fn input_limit_span_on_char_boundary() {
    let limits = limits_with(|l| l.max_input_bytes = 3);
    let errs = lex("αβγ", &limits).unwrap_err();
    match &errs[0].location {
        eqn_svg::Location::Source { span, .. } => assert_eq!((span.start, span.end), (2, 6)),
        other => panic!("{other:?}"),
    }
}

fn opts(style: Style, limits: &Limits) -> LayoutOptions<'static> {
    LayoutOptions {
        style,
        font_size: eqn_svg::FONT_SIZE,
        metrics: &eqn_svg::BuiltinMetrics,
        limits: limits.clone(),
    }
}

/// Parses and lays out `source` under `limits`, and says which limit it hit, if any.
fn hit(defs: &Defs, source: &str, style: Style, limits: &Limits) -> Option<&'static str> {
    let laid = parse(defs, source, style, limits)
        .map_err(|d| d[0].code.0)
        .and_then(|e| {
            e.value
                .layout(&opts(style, limits))
                .map_err(|d| d[0].code.0)
        });
    laid.err()
}

/// The least value of a limit, in `1..=hi`, under which `source` is not refused for it.
fn least(
    defs: &Defs,
    source: &str,
    style: Style,
    code: &str,
    hi: u64,
    set: impl Fn(&mut Limits, u64),
) -> u64 {
    let (mut lo, mut hi) = (1, hi);
    while lo < hi {
        let mid = (lo + hi) / 2;
        let limits = limits_with(|l| set(l, mid));
        if hit(defs, source, style, &limits) == Some(code) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

struct Measure {
    source: usize,
    tokens: u64,
    depth: u64,
    items: u64,
    svg: usize,
    mathml: usize,
    text: usize,
    latex: usize,
}

fn measure(defs: &Defs, source: &str, style: Style) -> Measure {
    let limits = Limits::default();
    let expr: Expr = parse(defs, source, style, &limits).unwrap().value;
    Measure {
        source: source.len(),
        // `Expansion::written`: every token written, which is what `max_tokens` bounds.
        tokens: least(defs, source, style, "limit.tokens", 100_000, |l, n| {
            l.max_tokens = n as u32
        }),
        depth: least(defs, source, style, "limit.depth", 256, |l, n| {
            l.max_depth = n as u32
        }),
        items: least(defs, source, style, "limit.items", 100_000, |l, n| {
            l.max_items = n as u32
        }),
        svg: render_svg_with(defs, source, style, &SvgOptions::default(), &limits)
            .unwrap()
            .value
            .len(),
        mathml: expr.to_mathml(style).len(),
        text: expr.to_text().len(),
        latex: expr.to_latex(&LatexOptions::default()).len(),
    }
}

fn corpus_defs() -> Option<(Vec<common::Case>, Defs)> {
    let (cases, defs_text) = common::corpus()?;
    let defs = Defs::compile(&[], &[(Origin(1), defs_text.as_str())], &Limits::default())
        .unwrap()
        .value;
    Some((cases, defs))
}

#[test]
fn corpus_measurements() {
    let Some((cases, defs)) = corpus_defs() else {
        return;
    };
    let mut best: [(&str, u64, String); 8] = [
        ("source bytes", 0, String::new()),
        ("tokens after expansion", 0, String::new()),
        ("tree height", 0, String::new()),
        ("scene items", 0, String::new()),
        ("svg bytes", 0, String::new()),
        ("mathml bytes", 0, String::new()),
        ("text bytes", 0, String::new()),
        ("latex bytes", 0, String::new()),
    ];
    for case in &cases {
        let m = measure(&defs, &case.source, case.style);
        let vals = [
            m.source as u64,
            m.tokens,
            m.depth,
            m.items,
            m.svg as u64,
            m.mathml as u64,
            m.text as u64,
            m.latex as u64,
        ];
        for (b, v) in best.iter_mut().zip(vals) {
            if v > b.1 {
                (b.1, b.2) = (v, case.id.clone());
            }
        }
    }
    let l = Limits::default();
    let caps = [
        u64::from(l.max_input_bytes),
        u64::from(l.max_tokens),
        u64::from(l.max_depth),
        u64::from(l.max_items),
        u64::from(l.max_output_bytes),
        u64::from(l.max_output_bytes),
        u64::from(l.max_output_bytes),
        u64::from(l.max_output_bytes),
    ];
    for ((name, v, id), cap) in best.iter().zip(caps) {
        println!("max {name}: {v} ({id}); default {cap}");
        // `max_depth` is the stack's ceiling, not a margin; it stays 256.
        let margin = if *name == "tree height" { 1 } else { 100 };
        assert!(v * margin <= cap, "{name}: {v} is over 1/{margin} of {cap}");
    }
}

/// Charged tokens and the four outputs of `source`, or `None` if it is not an
/// expression (a bare `)` or an accent with nothing under it).
fn measure_light(defs: &Defs, source: &str) -> Option<(u64, [usize; 4])> {
    let limits = Limits::default();
    let expr = parse(defs, source, Style::Inline, &limits).ok()?.value;
    if hit(defs, source, Style::Inline, &limits).is_some() {
        return None;
    }
    let tokens = least(
        defs,
        source,
        Style::Inline,
        "limit.tokens",
        100_000,
        |l, n| l.max_tokens = n as u32,
    );
    let svg = render_svg_with(defs, source, Style::Inline, &SvgOptions::default(), &limits)
        .ok()?
        .value
        .len();
    Some((
        tokens,
        [
            svg,
            expr.to_mathml(Style::Inline).len(),
            expr.to_text().len(),
            expr.to_latex(&LatexOptions::default()).len(),
        ],
    ))
}

/// Every spelling in the symbol table, and each kind of atom and of structure, as a
/// flat run, in a script and in a fraction: no writer may pass its bound.
#[test]
fn every_symbol_run_is_linear_in_tokens() {
    let defs = Defs::empty();
    let mut units: Vec<String> = Vec::new();
    for w in eqn_svg::symbols::spellings() {
        units.push(w.clone());
        units.push(format!("{w} x"));
    }
    for u in [
        "x",
        "bold x",
        "script P",
        "12",
        "\"ab\"",
        "sqrt(x)",
        "col(x, x)",
        "row(x, x)",
        "pile(x, x)",
        "matrix((x, x), (x, x))",
        "x'",
        "x_i^2",
    ] {
        units.push(u.to_string());
    }
    let mut worst: [(f64, String); 4] = Default::default();
    let mut measured = 0;
    for u in &units {
        for n in [1, 64, 200] {
            let shapes = [
                format!("{u} ").repeat(n),
                format!("x^({u}) ").repeat(n),
                format!("({u})/({u}) ").repeat(n),
            ];
            for source in shapes {
                let Some((tokens, outs)) = measure_light(&defs, &source) else {
                    continue;
                };
                measured += 1;
                let pay = payload(&source);
                for (k, (bytes, b)) in outs
                    .into_iter()
                    .zip([&SVG, &MATHML, &TEXT, &LATEX])
                    .enumerate()
                {
                    let rest = bytes.saturating_sub(b.per_byte * pay + b.fixed);
                    let ratio = rest as f64 / tokens as f64;
                    if ratio > worst[k].0 {
                        worst[k] = (ratio, source.chars().take(40).collect());
                    }
                    assert!(
                        bytes <= b.of(tokens, pay),
                        "writer {k}: {bytes} > {} for {:?}",
                        b.of(tokens, pay),
                        source.chars().take(60).collect::<String>()
                    );
                }
            }
        }
    }
    println!("{measured} runs; worst structural per token (svg, mathml, text, latex): {worst:?}");
    assert!(measured > 1000, "{measured}");
}

#[test]
fn output_is_linear_in_tokens() {
    let Some((cases, defs)) = corpus_defs() else {
        return;
    };
    let mut sources: Vec<(String, String, Style)> = cases
        .into_iter()
        .map(|c| (c.id, c.source, c.style))
        .collect();
    // Nests of the shapes that draw the most: fences, roots, scripts, fractions, sums.
    let nests: [(&str, &str, &str); 8] = [
        ("group", "(", ")"),
        ("brace", "{", "}"),
        ("bracket", "[", "]"),
        ("bars", "|", "|"),
        ("root", "sqrt(", ")"),
        ("script", "x^(", ")"),
        ("fraction", "((", ")/x)"),
        ("sum", "sum_(", ")"),
    ];
    for n in [1, 8, 64, 255] {
        for (name, open, close) in nests {
            sources.push((
                format!("{name} nest {n}"),
                format!("{}x{}", open.repeat(n), close.repeat(n)),
                Style::Inline,
            ));
        }
    }
    for n in [1, 8, 64, 255] {
        sources.push((
            format!("flat {n}"),
            "sum int oint prod ".repeat(n),
            Style::Inline,
        ));
        sources.push((
            format!("scripts {n}"),
            "oint_x^y sum_(i)^(n) ".repeat(n),
            Style::Inline,
        ));
        sources.push((format!("rows {n}"), "a = b\n".repeat(n), Style::Display));
    }
    let mut worst: [(f64, String); 4] = Default::default();
    for (id, source, style) in &sources {
        // A nest too deep for `max_depth` is refused, and writes nothing.
        if hit(&defs, source, *style, &Limits::default()).is_some() {
            continue;
        }
        let m = measure(&defs, source, *style);
        let writers = [
            (m.svg, &SVG),
            (m.mathml, &MATHML),
            (m.text, &TEXT),
            (m.latex, &LATEX),
        ];
        for (k, (bytes, b)) in writers.into_iter().enumerate() {
            let rest = bytes.saturating_sub(b.per_byte * payload(source) + b.fixed);
            let ratio = rest as f64 / m.tokens as f64;
            if ratio > worst[k].0 {
                worst[k] = (ratio, id.clone());
            }
            let bound = b.of(m.tokens, payload(source));
            assert!(
                bytes <= bound,
                "{id}: writer {k}: {bytes} > {bound} from {} tokens",
                m.tokens
            );
        }
    }
    println!("worst structural bytes per charged token (svg, mathml, text, latex): {worst:?}");
}

/// Every printable ASCII character (but the quote), and some others, as the whole of a
/// text, in the lengths that matter: one, and several charged tokens.
#[test]
fn payload_is_linear_in_charged_tokens() {
    let defs = Defs::empty();
    let mut chars: Vec<char> = (' '..='~').filter(|&c| c != '"').collect();
    chars.extend(['\u{e9}', '\u{1f600}', '\u{2016}', '\u{1}', '\t']);
    let mut worst: [(f64, char); 4] = Default::default();
    for ch in chars {
        for n in [1, 1000, 6400] {
            let text = format!("\"{}\"", ch.to_string().repeat(n));
            let len = text.len() - 2;
            let m = measure(&defs, &text, Style::Inline);
            assert_eq!(m.tokens, 1 + len as u64 / 64);
            for (k, (name, bytes, b)) in [
                ("svg", m.svg, &SVG),
                ("mathml", m.mathml, &MATHML),
                ("text", m.text, &TEXT),
                ("latex", m.latex, &LATEX),
            ]
            .into_iter()
            .enumerate()
            {
                let rest = bytes.saturating_sub(b.per_token * m.tokens as usize + b.fixed);
                let ratio = rest as f64 / len as f64;
                if ratio > worst[k].0 {
                    worst[k] = (ratio, ch);
                }
                let bound = b.of(m.tokens, len);
                assert!(bytes <= bound, "{name}: {ch:?} x {n}: {bytes} > {bound}");
            }
        }
    }
    println!("worst bytes per payload byte (svg, mathml, text, latex): {worst:?}");
}

#[test]
fn long_argument_repeated_is_bounded() {
    let defs_text =
        "define a(x) { x x x x x x x x x x }\ndefine b(x) { a(a(x)) }\ndefine c(x) { b(a(x)) }";
    let defs = Defs::compile(&[], &[(Origin(1), defs_text)], &Limits::default())
        .unwrap()
        .value;
    let source = format!("c(\"{}\")", "x".repeat(100_000));
    let start = std::time::Instant::now();
    let errs = parse(&defs, &source, Style::Inline, &Limits::default()).unwrap_err();
    assert_eq!(errs[0].code.0, "limit.tokens");
    // Rejected before the copies are made; generous for a debug build.
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}

/// Short payloads add nothing to the charge: no name, number or text in the corpus or
/// its definitions reaches 64 bytes, so each token counts one and the corpus maximum
/// is what it was before charging, 156.
#[test]
fn short_payloads_are_charged_one_each() {
    use eqn_svg::lex::TokKind;
    let Some((cases, defs_text)) = common::corpus() else {
        return;
    };
    let limits = Limits::default();
    let defs = Defs::compile(&[], &[(Origin(1), defs_text.as_str())], &limits)
        .unwrap()
        .value;
    let mut texts: Vec<&str> = cases.iter().map(|c| c.source.as_str()).collect();
    texts.push(&defs_text);
    for text in texts {
        for t in lex(text, &limits).unwrap() {
            if let TokKind::Name(s) | TokKind::Number(s) | TokKind::Text(s) = t.kind {
                assert!(s.len() < 64, "{s}");
            }
        }
    }
    let longest = cases
        .iter()
        .map(|c| measure(&defs, &c.source, c.style).tokens)
        .max();
    assert_eq!(longest, Some(156));
}

/// `None` if `source` parses under `limits`, and otherwise its first code.
fn outcome_code(source: &str, limits: &Limits) -> Option<&'static str> {
    parse(&Defs::empty(), source, Style::Inline, limits)
        .err()
        .map(|e| e[0].code.0)
}

#[test]
fn spans_count_towards_depth_as_groups_do() {
    for depth in 1..=6u32 {
        let l = limits_with(|l| l.max_depth = 3);
        let spans = format!("{}a", "left ( ".repeat(depth as usize));
        let parens = format!(
            "{}a{}",
            "(".repeat(depth as usize),
            ")".repeat(depth as usize)
        );
        assert_eq!(
            outcome_code(&spans, &l),
            outcome_code(&parens, &l),
            "{depth}"
        );
    }
    // Far past the limit: refused, without overflowing the stack. Two tokens a span,
    // so 50,000 of them is `max_tokens`, as 100,000 `(` are.
    assert_eq!(
        outcome_code(&"left ( ".repeat(50_000), &Limits::default()),
        Some("limit.depth")
    );
}
