//! The invariants every output of the pipeline must keep, shared by the property tests
//! (`tests/properties.rs`) and the fuzz targets, which include this file by `#[path]`.
//! So it names only `eqn_svg`, `figure_base` and `std`, and nothing else in
//! `tests/common` but `xml.rs`, its sibling. Each checker returns `Err` with what broke,
//! and none panics on any input.
#![allow(dead_code)]

#[path = "xml.rs"]
mod xml;

pub use xml::check_xml_balanced;

use eqn_svg::{
    BuiltinMetrics, Code, Defs, Diagnostic, FONT_SIZE, Item, LatexOptions, LayoutOptions, Limits,
    Location, Origin, Outcome, Severity, Span, Style, SvgOptions, TokenClass, codes, highlight,
    parse, render_svg_with,
};
use figure_base::to_svg;
use std::string::{String, ToString};
use std::vec::Vec;

// ---------------------------------------------------------------------------------
// Spans and outcomes

/// Codes whose span may start or end inside a highlight token: the lexer's own for a
/// text, which point into it, where `highlight` ends a text at its line.
const OFF_TOKEN: &[Code] = &[codes::UNCLOSED_TEXT, codes::NEWLINE_IN_TEXT];

/// Codes located on the lexer's tokens, which need not stand on highlight's past a text
/// broken by a newline ([`text_broken_at`]): the limit on tokens, and the lexer's own
/// errors for a character or a reserved sequence, which before such a break come from
/// the same scan as highlight's tokens.
const LEXER_TOKENS: &[Code] = &[
    codes::LIMIT_TOKENS,
    codes::BAD_CHAR,
    codes::RESERVED_SEQUENCE,
];

/// Codes located over the end of their text: `eqn.empty` and `limit.output` cover the
/// whole of it, and `limit.input` runs from the cut to the end.
const TO_THE_END: &[Code] = &[codes::EMPTY, codes::LIMIT_OUTPUT, codes::LIMIT_INPUT];

/// Codes of layout, which works on the tree and so locates its errors by an empty span
/// at the start of the source, whatever is there (`figure_base::codes::LIMIT_ITEMS`).
/// `limit.depth` may come from layout too, but also from the parser and the expansion
/// of a definition, which locate it on a token.
const AT_THE_START: &[Code] = &[codes::LIMIT_ITEMS, codes::BAD_FONT_SIZE];

/// Each span is located in a `Source` (a `Data` location cannot occur in eqn-svg), has
/// `start <= end`, lies on char boundaries and falls inside the text of its own origin,
/// looked up in `texts`. And it is where a token is: a non-empty span starts where a
/// [`highlight`] span of that text starts, and ends where one ends, and an empty span
/// sits where one starts or ends, where a newline starts, or at the end of the text, so
/// that a span shifted by a byte, or one in the wrong text, is caught. A newline is a
/// token too, which highlight leaves out as whitespace, and `limit.tokens` may stop at
/// one: that code alone may span just a newline token: a CRLF, or an LF or a CR alone,
/// which the lexer reads as a newline too, but never half of a CRLF
/// ([`is_newline_token`]). Past a text broken by a newline, the codes of
/// [`LEXER_TOKENS`] need not stand on highlight's tokens: a span that starts before the
/// break must still start on one ([`text_broken_at`]). The lexer's codes for a text
/// ([`OFF_TOKEN`]) are exempt; `eqn.empty` and `limit.output` must cover the whole text
/// and `limit.input` must run to its end (its start is checked against the limits by
/// [`check_input_cut`]). Layout's codes ([`AT_THE_START`]) must be the empty span at the
/// start of the source, and `limit.depth` may be that span too.
pub fn check_spans(diags: &[Diagnostic], texts: &[(Origin, &str)]) -> Result<(), String> {
    for d in diags {
        let Location::Source { origin, span } = &d.location else {
            return Err(format!("{}: a data location in eqn-svg: {d:?}", d.code.0));
        };
        let Some((_, text)) = texts.iter().find(|(o, _)| o == origin) else {
            return Err(format!(
                "{}: origin {} has no text: {d:?}",
                d.code.0, origin.0
            ));
        };
        let (start, end) = (span.start as usize, span.end as usize);
        if start > end || end > text.len() {
            return Err(format!(
                "{}: {start}..{end} is outside origin {}'s {} bytes: {d:?}",
                d.code.0,
                origin.0,
                text.len()
            ));
        }
        if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
            return Err(format!(
                "{}: {start}..{end} splits a char of origin {}: {d:?}",
                d.code.0, origin.0
            ));
        }
        let at_the_start = *origin == Origin(0) && start == 0 && end == 0;
        if AT_THE_START.contains(&d.code) {
            if !at_the_start {
                return Err(format!(
                    "{}: {start}..{end} of origin {} is not the start of the source: {d:?}",
                    d.code.0, origin.0
                ));
            }
        } else if d.code == codes::LIMIT_DEPTH && at_the_start {
            // From layout.
        } else if TO_THE_END.contains(&d.code) {
            let whole = d.code != codes::LIMIT_INPUT;
            if end != text.len() || (whole && start != 0) {
                return Err(format!(
                    "{}: {start}..{end} does not cover origin {}'s {} bytes as it should: {d:?}",
                    d.code.0,
                    origin.0,
                    text.len()
                ));
            }
        } else if !OFF_TOKEN.contains(&d.code)
            && !(d.code == codes::LIMIT_TOKENS && is_newline_token(text, start, end))
        {
            // After a broken text, these codes stand on the lexer's tokens alone.
            let broken = LEXER_TOKENS
                .contains(&d.code)
                .then(|| text_broken_at(diags, *origin))
                .flatten();
            let tokens = highlight(text);
            let on_token = if start == end {
                broken.is_some_and(|b| b <= start)
                    || start == text.len()
                    || newline_starts_at(text, start)
                    || tokens
                        .iter()
                        .any(|(s, _)| s.start as usize == start || s.end as usize == start)
            } else {
                let starts = broken.is_some_and(|b| b <= start)
                    || tokens.iter().any(|(s, _)| s.start as usize == start);
                let ends = broken.is_some_and(|b| b < end)
                    || tokens.iter().any(|(s, _)| s.end as usize == end);
                starts && ends
            };
            if !on_token {
                return Err(format!(
                    "{}: {start}..{end} ({:?}) is not on token boundaries of origin {}: {d:?}",
                    d.code.0,
                    &text[start..end],
                    origin.0
                ));
            }
        }
    }
    Ok(())
}

/// Whether `start..end` of `text` is a whole newline token, as the lexer reads one: a
/// CRLF, an LF not after a CR, or a CR not before an LF.
fn is_newline_token(text: &str, start: usize, end: usize) -> bool {
    match &text[start..end] {
        "\r\n" => true,
        "\n" => !text[..start].ends_with('\r'),
        "\r" => !text[end..].starts_with('\n'),
        _ => false,
    }
}

/// Whether a newline token starts at `at` of `text`: a CR, or an LF not after a CR.
fn newline_starts_at(text: &str, at: usize) -> bool {
    let rest = &text[at..];
    rest.starts_with('\r') || (rest.starts_with('\n') && !text[..at].ends_with('\r'))
}

/// Where the first `eqn.newline-in-text` of `origin` in `diags` starts, if there is
/// one. From such a text the lexer reads on to the next quote, on whatever line, while
/// `highlight` ends it at its line and reads the next line afresh, so from there on the
/// two part, and a token the lexer counts may end, or lie wholly, inside one of
/// highlight's. Before the break they agree.
fn text_broken_at(diags: &[Diagnostic], origin: Origin) -> Option<usize> {
    diags
        .iter()
        .filter(|d| d.code == codes::NEWLINE_IN_TEXT)
        .filter_map(|d| match &d.location {
            Location::Source { origin: o, span } if *o == origin => Some(span.start as usize),
            _ => None,
        })
        .min()
}

/// Each `limit.input` starts at the cut: `max_input_bytes`, rounded down to a char
/// boundary of its own origin's text (`lex.rs`). Run after [`check_spans`], which has
/// checked the origin and the end.
pub fn check_input_cut(
    diags: &[Diagnostic],
    texts: &[(Origin, &str)],
    limits: &Limits,
) -> Result<(), String> {
    for d in diags.iter().filter(|d| d.code == codes::LIMIT_INPUT) {
        let Location::Source { origin, span } = &d.location else {
            return Err(format!("limit.input: a data location: {d:?}"));
        };
        let Some((_, text)) = texts.iter().find(|(o, _)| o == origin) else {
            return Err(format!(
                "limit.input: origin {} has no text: {d:?}",
                origin.0
            ));
        };
        let mut cut = (limits.max_input_bytes as usize).min(text.len());
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        if span.start as usize != cut {
            return Err(format!(
                "limit.input: starts at {}, not at the cut {cut} of max_input_bytes {}: {d:?}",
                span.start, limits.max_input_bytes
            ));
        }
    }
    Ok(())
}

/// `Err` holds at least one `Severity::Error`, and `Ok` warnings hold none.
pub fn check_outcome<T>(o: &Outcome<T>) -> Result<(), String> {
    match o {
        Err(diags) if !diags.iter().any(|d| d.severity == Severity::Error) => {
            Err(format!("an Err with no error: {diags:?}"))
        }
        Ok(out) if out.warnings.iter().any(|d| d.severity == Severity::Error) => {
            Err(format!("an Ok with an error: {:?}", out.warnings))
        }
        _ => Ok(()),
    }
}

/// The diagnostics of an outcome, whichever way it went.
fn diagnostics<T>(o: &Outcome<T>) -> &[Diagnostic] {
    match o {
        Ok(out) => &out.warnings,
        Err(diags) => diags,
    }
}

// ---------------------------------------------------------------------------------
// Highlight

/// The tiling invariant: spans ascend, never overlap, are non-empty, lie on char
/// boundaries, start on a non-whitespace character, and cover every non-whitespace
/// character exactly once.
pub fn check_highlight(source: &str, spans: &[(Span, TokenClass)]) -> Result<(), String> {
    let mut done = 0_usize;
    for &(span, class) in spans {
        let (start, end) = (span.start as usize, span.end as usize);
        if !(done <= start && start < end && end <= source.len()) {
            return Err(format!(
                "{source:?}: bad span {start}..{end} ({class:?}) after {done}"
            ));
        }
        if !source.is_char_boundary(start) || !source.is_char_boundary(end) {
            return Err(format!("{source:?}: {start}..{end} splits a char"));
        }
        if !source[done..start].chars().all(char::is_whitespace) {
            return Err(format!("{source:?}: {done}..{start} is not covered"));
        }
        if source[start..].starts_with(char::is_whitespace) {
            return Err(format!("{source:?}: {start}..{end} starts with whitespace"));
        }
        done = end;
    }
    if !source[done..].chars().all(char::is_whitespace) {
        return Err(format!("{source:?}: {done}.. is not covered"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------------
// LaTeX

/// The parts TeX reads: a control word or symbol, `{`, `}`, or another character.
#[derive(Debug, PartialEq)]
pub enum Tok {
    Command(String),
    Open,
    Close,
    Char(char),
}

/// `tex` as TeX's tokens. `\mathaccent"` takes the hex digits after it into its name,
/// so that the allowlist can name each code it allows.
pub fn tokens(tex: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut chars = tex.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => {
                let mut name = String::new();
                while let Some(&d) = chars.peek().filter(|d| d.is_ascii_alphabetic()) {
                    name.push(d);
                    chars.next();
                }
                if name.is_empty() {
                    name.extend(chars.next());
                } else if name == "mathaccent" && chars.peek() == Some(&'"') {
                    // The primitive accent's code is part of the command it allows.
                    name.extend(chars.next());
                    while let Some(&d) = chars.peek().filter(|d| matches!(d, '0'..='9' | 'A'..='F'))
                    {
                        name.push(d);
                        chars.next();
                    }
                }
                Tok::Command(name)
            }
            '{' => Tok::Open,
            '}' => Tok::Close,
            c => Tok::Char(c),
        });
    }
    out
}

/// The name in braces after the `\begin` or `\end` at `i`: the characters after its
/// `{`, up to the first token that is not one.
fn env_name(toks: &[Tok], i: usize) -> Option<String> {
    match (toks.get(i + 1), toks.get(i + 2)) {
        (Some(Tok::Open), Some(Tok::Char(_))) => Some(
            toks[i + 2..]
                .iter()
                .map_while(|t| match t {
                    Tok::Char(c) => Some(*c),
                    _ => None,
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Braces balance, `\left` pairs with `\right` and `\begin{X}` with `\end{X}`, each
/// nested in the others properly.
pub fn check_latex_well_formed(tex: &str) -> Result<(), String> {
    let toks = tokens(tex);
    let mut stack: Vec<String> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let env = || {
            env_name(&toks, i).ok_or_else(|| format!("\\begin or \\end without a name in {tex}"))
        };
        match t {
            Tok::Open => stack.push("{".into()),
            Tok::Close => {
                if stack.pop().as_deref() != Some("{") {
                    return Err(format!("a }} closes no {{ in {tex}"));
                }
            }
            Tok::Command(c) if c == "left" => stack.push("left".into()),
            Tok::Command(c) if c == "right" => {
                if stack.pop().as_deref() != Some("left") {
                    return Err(format!("a \\right closes no \\left in {tex}"));
                }
            }
            Tok::Command(c) if c == "begin" => stack.push(format!("env {}", env()?)),
            Tok::Command(c) if c == "end" => {
                // `\end{` has opened a brace the name's `}` closes.
                let name = env()?;
                let Some(open) = stack.iter().rposition(|s| s.starts_with("env ")) else {
                    return Err(format!("a lone \\end in {tex}"));
                };
                if stack[open] != format!("env {name}") {
                    return Err(format!("\\end{{{name}}} closes {} in {tex}", stack[open]));
                }
                if open + 1 != stack.len() {
                    return Err(format!("\\end inside a group in {tex}"));
                }
                stack.pop();
            }
            _ => {}
        }
    }
    if stack.is_empty() {
        Ok(())
    } else {
        Err(format!("unclosed {stack:?} in {tex}"))
    }
}

/// Every command the writer can emit: the symbol table's, TeX's operator names, the
/// writer's own, and the control symbols of its escapes, `\,` and `\\`. A primitive
/// accent is allowed only with one of its five codes, `\mathaccent"705E`.
/// `tools/sicm/check_latex.py` in the sicm-eqn-corpus repository keeps the same list,
/// and its `tools/sicm/test_tools.py` fails if they drift.
pub const ALLOWED: &[&str] = &[
    // Greek.
    "alpha",
    "beta",
    "gamma",
    "delta",
    "varepsilon",
    "zeta",
    "eta",
    "theta",
    "iota",
    "kappa",
    "lambda",
    "mu",
    "nu",
    "xi",
    "pi",
    "rho",
    "sigma",
    "tau",
    "upsilon",
    "varphi",
    "chi",
    "psi",
    "omega",
    "Gamma",
    "Delta",
    "Theta",
    "Lambda",
    "Xi",
    "Pi",
    "Sigma",
    "Phi",
    "Psi",
    "Omega",
    // The rest of the symbol table.
    "partial",
    "nabla",
    "infty",
    "ldots",
    "cdots",
    "ddots",
    "cdot",
    "circ",
    "pm",
    "times",
    "star",
    "le",
    "ge",
    "ne",
    "to",
    "mapsto",
    "propto",
    "approx",
    "gets",
    "in",
    "sum",
    "prod",
    "int",
    "oint",
    "surd",
    "tilde",
    "dot",
    "bar",
    "hat",
    "vec",
    // TeX's primitive accents, for an argument that holds two accents.
    "mathaccent\"705E",
    "mathaccent\"707E",
    "mathaccent\"705F",
    "mathaccent\"7016",
    "mathaccent\"017E",
    // TeX's operator names.
    "arccos",
    "arcsin",
    "arctan",
    "arg",
    "cos",
    "cosh",
    "cot",
    "coth",
    "csc",
    "deg",
    "det",
    "dim",
    "exp",
    "gcd",
    "hom",
    "inf",
    "ker",
    "lg",
    "lim",
    "liminf",
    "limsup",
    "ln",
    "log",
    "max",
    "min",
    "Pr",
    "sec",
    "sin",
    "sinh",
    "sup",
    "tan",
    "tanh",
    // The writer's structure and escapes.
    "text",
    "texttt",
    "textit",
    "textbf",
    "textbackslash",
    "textasciicircum",
    "textasciitilde",
    "textless",
    "textgreater",
    "textbar",
    "textunderscore",
    "textquotesingle",
    "textasciigrave",
    "ensuremath",
    "mathbf",
    "mathcal",
    "mathrm",
    "operatorname",
    "frac",
    "sqrt",
    "left",
    "right",
    "mathopen",
    "mathclose",
    "lvert",
    "rvert",
    "lVert",
    "rVert",
    "langle",
    "rangle",
    "begin",
    "end",
    "{",
    "}",
    "$",
    "&",
    "#",
    "%",
    "\\",
    ",",
    // Display rows.
    "phantom",
    "qquad",
    "MoveEqLeft",
];

/// Every environment the writer can open.
pub const ENVIRONMENTS: &[&str] = &["matrix", "array", "aligned", "gathered"];

/// Whether a command reads a `[` after it, spaces skipped, as its optional argument:
/// `\MoveEqLeft`, `\\`, `\begin{aligned}` or `\begin{gathered}`.
pub fn reads_a_bracket(toks: &[Tok]) -> bool {
    toks.iter().enumerate().any(|(i, t)| {
        let after = match t {
            Tok::Command(c) if c == "MoveEqLeft" || c == "\\" => i + 1,
            Tok::Command(c) if c == "begin" => {
                let name = env_name(toks, i).unwrap_or_default();
                if name != "aligned" && name != "gathered" {
                    return false;
                }
                i + 3 + name.chars().count()
            }
            _ => return false,
        };
        let next = toks[after.min(toks.len())..]
            .iter()
            .find(|t| **t != Tok::Char(' '));
        next == Some(&Tok::Char('['))
    })
}

/// What untrusted input must never produce: a command outside the writer's own, an
/// environment outside its own, `^^`, a `[` a command would read as its optional
/// argument, or ill-formed groups.
pub fn check_latex_inert(latex: &str) -> Result<(), String> {
    let toks = tokens(latex);
    for (i, t) in toks.iter().enumerate() {
        if let Tok::Command(c) = t {
            if !ALLOWED.contains(&c.as_str()) {
                return Err(format!("\\{c} in {latex}"));
            }
            if c == "begin" || c == "end" {
                let name = env_name(&toks, i).unwrap_or_default();
                if !ENVIRONMENTS.contains(&name.as_str()) {
                    return Err(format!("environment {name:?} in {latex}"));
                }
            }
        }
    }
    if latex.contains("^^") {
        return Err(format!("^^ in {latex}"));
    }
    if reads_a_bracket(&toks) {
        return Err(format!("optional [ in {latex}"));
    }
    check_latex_well_formed(latex)
}

// ---------------------------------------------------------------------------------
// The whole pipeline

/// Every item in `items`, groups and what they hold, as `max_items` counts them.
pub fn scene_items(items: &[Item]) -> u64 {
    items
        .iter()
        .map(|item| match item {
            Item::Group { items, .. } => 1 + scene_items(items),
            _ => 1,
        })
        .sum()
}

/// What one checked run of the pipeline wrote, step by step, for comparing two runs.
type Transcript = Vec<(&'static str, String)>;

/// Prefix `step` to a checker's complaint.
fn at<T>(step: &str, r: Result<T, String>) -> Result<T, String> {
    r.map_err(|e| format!("{step}: {e}"))
}

/// Runs the whole pipeline on `source` and `defs_texts` under `style` and `limits`:
/// [`Defs::compile`] (with every text as a document definition), [`parse`],
/// [`eqn_svg::Expr::layout`], the SVG both from the scene and through
/// [`render_svg_with`], `to_mathml`, `to_text`, `to_latex` with and without
/// `align_mark`, and [`highlight`] of the source and of each defs text. It checks:
///
/// 1. every outcome with [`check_outcome`], and every diagnostic with [`check_spans`],
///    the source being `Origin(0)` and each defs text its own origin;
/// 2. the SVG and MathML with [`check_xml_balanced`], the LaTeX with
///    [`check_latex_inert`], and each highlight with [`check_highlight`];
/// 3. that the whole run, done twice, writes the same bytes;
/// 4. the output cap: the SVG is within `max_output_bytes`, or `render_svg_with`
///    refuses it with `limit.output` exactly when the document is over the cap. The
///    library's MathML, text and LaTeX writers are infallible and apply no cap (the
///    CLI does), so their bound is the limits tests' A×tokens bound, not checked here.
///
/// A defs text that fails to compile leaves the source to be parsed against
/// [`Defs::empty`]. A defs text may not claim `Origin(0)`, which is the source's.
pub fn check_all(
    defs_texts: &[(Origin, &str)],
    source: &str,
    style: Style,
    limits: &Limits,
) -> Result<(), String> {
    let first = run(defs_texts, source, style, limits)?;
    let second = run(defs_texts, source, style, limits)?;
    if first.len() != second.len() {
        return Err(format!(
            "not deterministic: {} steps, then {}",
            first.len(),
            second.len()
        ));
    }
    for ((step, a), (_, b)) in first.iter().zip(&second) {
        if a != b {
            return Err(format!("not deterministic: {step} wrote {a:?}, then {b:?}"));
        }
    }
    Ok(())
}

fn run(
    defs_texts: &[(Origin, &str)],
    source: &str,
    style: Style,
    limits: &Limits,
) -> Result<Transcript, String> {
    if defs_texts.iter().any(|(o, _)| *o == Origin(0)) {
        return Err("a defs text claims Origin(0), the source's".to_string());
    }
    let mut out: Transcript = Vec::new();
    let mut texts: Vec<(Origin, &str)> = vec![(Origin(0), source)];
    texts.extend_from_slice(defs_texts);

    for (origin, text) in &texts {
        let spans = highlight(text);
        at(
            &format!("highlight of origin {}", origin.0),
            check_highlight(text, &spans),
        )?;
        out.push(("highlight", format!("{spans:?}")));
    }

    let compiled = Defs::compile(&[], defs_texts, limits);
    at("defs", check_outcome(&compiled))?;
    at("defs", check_spans(diagnostics(&compiled), defs_texts))?;
    at(
        "defs",
        check_input_cut(diagnostics(&compiled), defs_texts, limits),
    )?;
    out.push(("defs", format!("{compiled:?}")));
    let defs = compiled.map(|o| o.value).unwrap_or_default();

    let parsed = parse(&defs, source, style, limits);
    at("parse", check_outcome(&parsed))?;
    at("parse", check_spans(diagnostics(&parsed), &texts))?;
    at(
        "parse",
        check_input_cut(diagnostics(&parsed), &texts, limits),
    )?;
    out.push(("parse", format!("{parsed:?}")));

    let rendered = render_svg_with(&defs, source, style, &SvgOptions::default(), limits);
    at("render_svg_with", check_outcome(&rendered))?;
    at(
        "render_svg_with",
        check_spans(diagnostics(&rendered), &texts),
    )?;
    at(
        "render_svg_with",
        check_input_cut(diagnostics(&rendered), &texts, limits),
    )?;
    out.push(("render_svg_with", format!("{rendered:?}")));
    let cap = u64::from(limits.max_output_bytes);
    if let Ok(svg) = &rendered {
        at("render_svg_with", check_xml_balanced(&svg.value))?;
        if svg.value.len() as u64 > cap {
            return Err(format!(
                "render_svg_with: {} bytes over the cap of {cap}",
                svg.value.len()
            ));
        }
    }

    let Ok(expr) = parsed else {
        if rendered.is_ok() {
            return Err("render_svg_with succeeded where parse failed".to_string());
        }
        return Ok(out);
    };
    let expr = expr.value;

    let opts = LayoutOptions {
        style,
        font_size: FONT_SIZE,
        metrics: &BuiltinMetrics,
        limits: limits.clone(),
    };
    let laid = expr.layout(&opts);
    at("layout", check_outcome(&laid))?;
    at("layout", check_spans(diagnostics(&laid), &texts))?;
    out.push(("layout", format!("{laid:?}")));

    let text = expr.to_text();
    out.push(("to_text", text.clone()));
    match &laid {
        Ok(figure) => {
            let items = scene_items(&figure.value.scene.items);
            if items > u64::from(limits.max_items) {
                return Err(format!(
                    "layout: {items} items over max_items {}",
                    limits.max_items
                ));
            }
            let options = SvgOptions {
                label: Some(&text),
                ..SvgOptions::default()
            };
            let svg = to_svg(&figure.value.scene, &options);
            at("to_svg", check_xml_balanced(&svg))?;
            match &rendered {
                Ok(r) if r.value != svg => {
                    return Err("render_svg_with differs from to_svg of the layout".to_string());
                }
                Ok(_) => {}
                Err(diags) => {
                    let over = diags.iter().any(|d| d.code == codes::LIMIT_OUTPUT);
                    if !over || svg.len() as u64 <= cap {
                        return Err(format!(
                            "render_svg_with refused a {}-byte SVG under a cap of {cap}: {diags:?}",
                            svg.len()
                        ));
                    }
                }
            }
            out.push(("to_svg", svg));
        }
        Err(_) if rendered.is_ok() => {
            return Err("render_svg_with succeeded where layout failed".to_string());
        }
        Err(_) => {}
    }

    let mathml = expr.to_mathml(style);
    at("to_mathml", check_xml_balanced(&mathml))?;
    out.push(("to_mathml", mathml));

    for align_mark in [false, true] {
        let latex = expr.to_latex(&LatexOptions { align_mark });
        at(
            &format!("to_latex (align_mark {align_mark})"),
            check_latex_inert(&latex),
        )?;
        out.push(("to_latex", latex));
    }
    Ok(out)
}
