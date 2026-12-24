//! Proptest strategies for the property tests: sources the grammar writes, the corpus
//! mutated, arbitrary text, defs texts and caller limits. Test-only: the fuzz targets
//! do not include this file.

use eqn_svg::{Limits, Origin};
use proptest::prelude::*;
use proptest::sample::{Index, select};

/// The definitions `valid_notation` uses beyond the corpus's: a macro of each shape.
pub const DEFINES: &str = "define sq(x) { (x)^2 }
define half(x) { (x)/2 }
define avg(x) { bar x }
define twopi { 2 pi }
define pair(a, b) { (a, b) }
";

/// The defs texts `valid_notation` is written against: `mechanics.defs` as
/// `Origin(1)` and [`DEFINES`] as `Origin(2)`.
pub fn corpus_defs_texts() -> Vec<(Origin, String)> {
    let mechanics = super::mechanics_defs();
    vec![(Origin(1), mechanics), (Origin(2), DEFINES.to_string())]
}

fn pick(options: &'static [&'static str]) -> BoxedStrategy<String> {
    select(options).prop_map(str::to_string).boxed()
}

/// Single letters, some declared functions (`F`, `x`, `t`) and one the operator `D`.
const LETTERS: &[&str] = &[
    "a", "b", "c", "x", "y", "q", "p", "t", "i", "n", "m", "r", "v", "F", "L", "E", "G", "D",
];
const GREEK: &[&str] = &[
    "alpha", "beta", "epsilon", "theta", "phi", "omega", "pi", "tau", "mu", "Gamma", "Delta",
    "Omega", "Sigma", "α", "Ω",
];
const NUMBERS: &[&str] = &["0", "1", "2", "12", "3.5", "0.25"];
/// Atoms that are symbols: `oo`, the ellipses, `nabla`, `star` and `del` (an operator
/// with no term after it stands alone), and Unicode forms.
const SYMBOL_ATOMS: &[&str] = &[
    "oo", "nabla", "...", "cdots", "star", "del", "∞", "…", "⋯", "∇", "∂",
];
const TEXTS: &[&str] = &[r#""and""#, r#""H""#, r#""such that""#, r#""-part""#];
/// Upright names of more than one letter, with no meaning of their own.
const NAMES: &[&str] = &["Lagr", "mass", "xy"];
const FONTS: &[&str] = &[
    "bold J", "bold x", "bold 1", "script L", "script P", "bold C", "script D", "bold D",
];
/// Declared functions in `mechanics.defs`.
const FUNCTIONS: &[&str] = &["F", "L", "H", "f", "g", "x", "Gamma", "theta", "C"];
const ACCENTS: &[&str] = &["hat", "tilde", "dot", "bar", "vec"];
const UPRIGHT: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "log", "ln", "exp", "det",
];
const BINARY: &[&str] = &["+", "-", "+-", "*", "xx", "@", "−", "±", "·", "×", "∘"];
const SOLIDUS: &[&str] = &["/", "//"];
const RELATIONS: &[&str] = &[
    "=", "<", ">", "<=", ">=", "!=", "->", "to", "mapsto", "prop", "in", ":", "≤", "≠", "→",
    "approx", "gets",
];
const PRIMES: &[&str] = &["'", "''", "′", "″", "‴"];
const BIG: &[&str] = &["sum", "prod", "int", "oint", "∑"];
const SIGNS: &[&str] = &["-", "+", "+-", "−", "±"];

/// An atom with nothing inside it.
fn leaf() -> BoxedStrategy<String> {
    prop_oneof![
        4 => pick(LETTERS),
        2 => pick(GREEK),
        2 => pick(NUMBERS),
        1 => pick(SYMBOL_ATOMS),
        1 => pick(TEXTS),
        1 => pick(NAMES),
        1 => pick(FONTS),
        1 => Just("twopi".to_string()),
    ]
    .boxed()
}

/// A base for a script or prime: a letter or Greek letter.
fn base() -> BoxedStrategy<String> {
    prop_oneof![3 => pick(LETTERS), 1 => pick(GREEK)].boxed()
}

/// A script operand: a letter, a number, text, `star`, or `(e)`.
fn script_operand(e: BoxedStrategy<String>) -> BoxedStrategy<String> {
    prop_oneof![
        3 => pick(LETTERS),
        2 => pick(NUMBERS),
        1 => pick(TEXTS),
        1 => Just("star".to_string()),
        3 => e.prop_map(|e| format!("({e})")),
    ]
    .boxed()
}

/// `_a`, `^b` or both, in either order.
fn scripts(e: BoxedStrategy<String>) -> BoxedStrategy<String> {
    let op = script_operand(e);
    prop_oneof![
        op.clone().prop_map(|s| format!("_{s}")),
        op.clone().prop_map(|s| format!("^{s}")),
        (op.clone(), op.clone()).prop_map(|(a, b)| format!("_{a}^{b}")),
        (op.clone(), op).prop_map(|(a, b)| format!("^{a}_{b}")),
    ]
    .boxed()
}

/// An atom (notation §2, level 1) whose brackets hold `e`.
fn atom(e: BoxedStrategy<String>) -> BoxedStrategy<String> {
    let sc = scripts(e.clone());
    let opt_sc = prop_oneof![Just(String::new()), sc.clone()];
    prop_oneof![
        6 => leaf(),
        // Groups and tuples (§1, §6).
        2 => e.clone().prop_map(|e| format!("({e})")),
        1 => e.clone().prop_map(|e| format!("[{e}]")),
        1 => e.clone().prop_map(|e| format!("{{{e}}}")),
        1 => (e.clone(), e.clone(), select(&[", ", "; "][..]))
            .prop_map(|(a, b, s)| format!("({a}{s}{b})")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("[{a}, {b}]")),
        // A sign after a comma, bare.
        1 => (e.clone(), pick(SIGNS), e.clone()).prop_map(|(a, s, b)| format!("({a}, {s}{b})")),
        // Scripts and primes (§4): primes before scripts.
        3 => (base(), sc.clone()).prop_map(|(b, s)| format!("{b}{s}")),
        2 => (base(), pick(PRIMES), opt_sc.clone()).prop_map(|(b, p, s)| format!("{b}{p}{s}")),
        1 => (e.clone(), sc.clone()).prop_map(|(e, s)| format!("({e}){s}")),
        // Accents (§6), a script outside.
        2 => (pick(ACCENTS), base(), opt_sc.clone()).prop_map(|(a, b, s)| format!("{a} {b}{s}")),
        1 => (pick(ACCENTS), e.clone()).prop_map(|(a, e)| format!("{a} ({e})")),
        // Accents on accents: an argument with two accents or more is TeX's primitive
        // `\mathaccent`, the delicate path of the LaTeX writer.
        1 => (pick(ACCENTS), pick(ACCENTS), base(), opt_sc.clone())
            .prop_map(|(a, b, x, s)| format!("{a} {b} {x}{s}")),
        2 => (pick(ACCENTS), pick(ACCENTS), pick(ACCENTS), base())
            .prop_map(|(a, b, c, x)| format!("{a} {b} {c} {x}")),
        2 => (pick(ACCENTS), pick(ACCENTS), base(), pick(ACCENTS), base())
            .prop_map(|(a, b, x, c, y)| format!("{a} ({b} {x} {c} {y})")),
        1 => (pick(ACCENTS), pick(ACCENTS), e.clone()).prop_map(|(a, b, e)| format!("{a} {b} ({e})")),
        // Application (§5): plain, with two arguments, after a script, curried, a path.
        2 => (pick(FUNCTIONS), e.clone()).prop_map(|(f, a)| format!("{f}({a})")),
        1 => (pick(FUNCTIONS), e.clone(), e.clone())
            .prop_map(|(f, a, b)| format!("{f}({a}, {b})")),
        1 => (pick(FUNCTIONS), sc.clone(), e.clone()).prop_map(|(f, s, a)| format!("{f}{s}({a})")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("K({a})({b})")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("Gamma[{a}, {b}]")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("{{{a}, {b}}}(s)")),
        // Roots.
        2 => (e.clone(), opt_sc.clone()).prop_map(|(e, s)| format!("sqrt({e}){s}")),
        1 => base().prop_map(|b| format!("sqrt {b}")),
        // Fences.
        1 => e.clone().prop_map(|e| format!("abs({e})")),
        1 => e.clone().prop_map(|e| format!("norm({e})")),
        1 => base().prop_map(|b| format!("|{b}|")),
        1 => base().prop_map(|b| format!("||{b}||")),
        1 => base().prop_map(|b| format!("‖{b}‖")),
        // A fence round a whole expression, with no fence inside to pair with.
        1 => (
            e.clone().prop_filter("a fence inside", |e| !e.contains(['|', '‖'])),
            select(&[("|", "|"), ("||", "||"), ("‖", "‖")][..])
        )
            .prop_map(|(e, (l, r))| format!("{l}{e}{r}")),
        // Stacks.
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("col({a}, {b})")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("row({a}, {b})")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("pile({a}; {b})")),
        1 => (e.clone(), e.clone(), e.clone(), e.clone())
            .prop_map(|(a, b, c, d)| format!("matrix(({a}, {b}), ({c}, {d}))")),
        1 => e.clone().prop_map(|a| format!("matrix(({a}))")),
        1 => (e.clone(), e.clone(), e.clone())
            .prop_map(|(a, b, c)| format!("cases(({a}, {b}), ({c}))")),
        // One-sided brackets: an open span, a span closed by its right, and a lone
        // right, parenthesised so that nothing can follow it in its row.
        1 => e.clone().prop_map(|a| format!("left {{ {a}")),
        1 => e.clone().prop_map(|a| format!("left [ {a} right )")),
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("(pile({a}, {b}) right }})")),
        // The factorial (§1), parenthesised: a `!` the grammar writes is never followed
        // by `=` with no space, which would make it `!=`.
        1 => e.clone().prop_map(|a| format!("({a})!")),
        // Angle brackets (§6).
        1 => e.clone().prop_map(|a| format!("langle {a} rangle")),
        // Faces on quoted text (§1).
        1 => pick(TEXTS).prop_map(|t| format!("mono {t}")),
        1 => pick(TEXTS).prop_map(|t| format!("italic {t}")),
        // A fraction with no drawn parentheses (§5), of two groups so that it holds
        // exactly one fraction.
        1 => (e.clone(), e.clone()).prop_map(|(a, b)| format!("sin frac(({a})/({b}))")),
        1 => Just("ddots".to_string()),
        // Definitions in use (§8).
        1 => e.clone().prop_map(|a| format!("sq({a})")),
        1 => e.clone().prop_map(|a| format!("half({a})")),
        1 => base().prop_map(|a| format!("avg({a})")),
        1 => (e.clone(), e).prop_map(|(a, b)| format!("pair({a}, {b})")),
    ]
    .boxed()
}

/// A term of juxtaposition: an atom, an operator or upright function applied, a
/// fraction, or a large operator with its limits.
fn term(e: BoxedStrategy<String>) -> BoxedStrategy<String> {
    let a = atom(e.clone());
    let opt_sc = prop_oneof![Just(String::new()), scripts(e.clone())];
    prop_oneof![
        6 => a.clone(),
        1 => (opt_sc.clone(), a.clone()).prop_map(|(s, a)| format!("D{s} {a}")),
        1 => (script_operand(e.clone()), a.clone()).prop_map(|(s, a)| format!("del_{s} {a}")),
        1 => (select(&["del", "∂"][..]), a.clone()).prop_map(|(d, a)| format!("{d} {a}")),
        1 => (select(&["script D", "bold D"][..]), a.clone()).prop_map(|(d, a)| format!("{d} {a}")),
        1 => (pick(UPRIGHT), a.clone()).prop_map(|(f, a)| format!("{f} {a}")),
        1 => (pick(UPRIGHT), e.clone()).prop_map(|(f, e)| format!("{f}({e})")),
        1 => (pick(UPRIGHT), a.clone()).prop_map(|(f, a)| format!("{f}^2 {a}")),
        2 => (a.clone(), pick(SOLIDUS), a.clone()).prop_map(|(x, s, y)| format!("{x}{s}{y}")),
        1 => (e.clone(), e.clone()).prop_map(|(x, y)| format!("({x})/({y})")),
        1 => (pick(BIG), opt_sc, a).prop_map(|(b, s, a)| format!("{b}{s} {a}")),
    ]
    .boxed()
}

/// An expression of nesting up to `depth`, with no top-level `,`, `;`, `mark` or
/// leading sign, so it may stand anywhere an operand may.
fn expr(depth: u32) -> BoxedStrategy<String> {
    if depth == 0 {
        return leaf();
    }
    let e = expr(depth - 1);
    let t = term(e.clone());
    prop_oneof![
        4 => t.clone(),
        2 => (t.clone(), t.clone()).prop_map(|(a, b)| format!("{a} {b}")),
        2 => (e.clone(), pick(BINARY), e.clone()).prop_map(|(a, o, b)| format!("{a} {o} {b}")),
        1 => (e.clone(), pick(RELATIONS), e.clone()).prop_map(|(a, r, b)| format!("{a} {r} {b}")),
        // A sign after a relation, bare.
        1 => (e.clone(), pick(RELATIONS), pick(SIGNS), e.clone())
            .prop_map(|(a, r, s, b)| format!("{a} {r} {s}{b}")),
        1 => (select(&["-", "+", "+-"][..]), e).prop_map(|(s, e)| format!("({s}{e})")),
        1 => (t.clone(), pick(TEXTS), t).prop_map(|(a, w, b)| format!("{a} {w} {b}")),
    ]
    .boxed()
}

/// One row: an expression, perhaps with a `mark` or `lineup` before a relation, items
/// parted by `,` or `;`, and trailing punctuation.
fn row(depth: u32) -> BoxedStrategy<String> {
    let e = expr(depth);
    let body = prop_oneof![
        4 => e.clone(),
        1 => (e.clone(), select(&["mark", "lineup"][..]), pick(RELATIONS), e.clone())
            .prop_map(|(a, m, r, b)| format!("{a} {m} {r} {b}")),
        1 => (e.clone(), select(&[", ", "; "][..]), e)
            .prop_map(|(a, s, b)| format!("{a}{s}{b}")),
    ];
    (body, select(&["", "", "", ".", ",", ";"][..]))
        .prop_map(|(b, p)| format!("{b}{p}"))
        .boxed()
}

/// A display of two to four rows (notation §7): rows that stand alone, rows that
/// begin at a relation, continuations, and `lineup`.
fn display(depth: u32) -> BoxedStrategy<String> {
    let e = expr(depth);
    let first = prop_oneof![
        4 => row(depth),
        1 => (select(&["+", "-", "+-"][..]), e.clone()).prop_map(|(s, e)| format!("lineup {s} {e}")),
        1 => (pick(RELATIONS), e.clone()).prop_map(|(r, e)| format!("{r} {e}")),
    ];
    let later = prop_oneof![
        2 => row(depth),
        2 => (pick(RELATIONS), e.clone()).prop_map(|(r, e)| format!("{r} {e}")),
        2 => (select(&["+", "-", "+-"][..]), e.clone()).prop_map(|(s, e)| format!("{s} {e}")),
        1 => (pick(RELATIONS), e).prop_map(|(r, e)| format!("lineup {r} {e}")),
    ];
    (
        first,
        prop::collection::vec((select(&["\n", "\n", "\r\n", "\n\n"][..]), later), 1..4),
    )
        .prop_map(|(first, rest)| {
            let mut s = first;
            for (nl, r) in rest {
                s.push_str(nl);
                s.push_str(&r);
            }
            s
        })
        .boxed()
}

/// A source the grammar of eqn-notation §1–§8 writes, nested up to `depth`: one row,
/// or a display of several. Every one parses against [`corpus_defs_texts`]; a source
/// with a newline is a display.
pub fn valid_notation(depth: u32) -> impl Strategy<Value = String> {
    prop_oneof![3 => row(depth), 1 => display(depth.saturating_sub(1))]
}

/// The notation's special characters and sequences, and a few of its words.
const SPECIALS: &[&str] = &[
    "(", ")", "[", "]", "{", "}", ",", ";", ".", "_", "^", "/", "'", "|", "||", "\"", ":", "\n",
    "\r\n", "\r", "=", "+", "-", "*", "@", "‖", "″", "‴", "′", " ", "{:", ":}", "//", "...", "<=",
    "->", "+-", "\\", "\t", "\u{0}", "mark ", "lineup ", "sqrt ", "hat ", "bold ", "script ",
    "matrix", "col", "define ", "D ", "del ", "sum_", "abs(", "norm(",
];

/// One edit: insert a special at a place, delete a character, or swap two.
#[derive(Debug, Clone)]
enum Edit {
    Insert(Index, &'static str),
    Delete(Index),
    Swap(Index, Index),
}

fn apply(source: &str, edits: &[Edit]) -> String {
    let mut units: Vec<String> = source.chars().map(String::from).collect();
    for edit in edits {
        match edit {
            Edit::Insert(at, s) => units.insert(at.index(units.len() + 1), s.to_string()),
            Edit::Delete(at) if !units.is_empty() => {
                units.remove(at.index(units.len()));
            }
            Edit::Swap(a, b) if !units.is_empty() => {
                let (a, b) = (a.index(units.len()), b.index(units.len()));
                units.swap(a, b);
            }
            _ => {}
        }
    }
    units.concat()
}

/// A source from the SICM corpus, with one to four insertions, deletions and swaps
/// drawn from the notation's special characters. Without the SICM corpus the sources
/// are the diagnostics corpus's, which are our own.
pub fn mutated_corpus() -> impl Strategy<Value = String> {
    let sources: Vec<String> = match super::corpus() {
        Some((cases, _)) => cases.into_iter().map(|c| c.source).collect(),
        None => super::own_sources(),
    };
    let edit = prop_oneof![
        2 => (any::<Index>(), select(SPECIALS)).prop_map(|(i, s)| Edit::Insert(i, s)),
        1 => any::<Index>().prop_map(Edit::Delete),
        1 => (any::<Index>(), any::<Index>()).prop_map(|(a, b)| Edit::Swap(a, b)),
    ];
    (select(sources), prop::collection::vec(edit, 1..5)).prop_map(|(s, e)| apply(&s, &e))
}

/// Text of any kind: ASCII, Greek, combining marks, controls, astral characters,
/// `‖ ″ ‴`, CR and LF.
pub fn any_text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        6 => proptest::char::range(' ', '~').prop_map(String::from),
        2 => proptest::char::range('\u{391}', '\u{3c9}').prop_map(String::from),
        1 => proptest::char::range('\u{300}', '\u{36f}').prop_map(String::from),
        1 => proptest::char::range('\u{0}', '\u{1f}').prop_map(String::from),
        1 => proptest::char::range('\u{7f}', '\u{9f}').prop_map(String::from),
        1 => proptest::char::range('\u{1d400}', '\u{1d7ff}').prop_map(String::from),
        1 => proptest::char::range('\u{1f600}', '\u{1f64f}').prop_map(String::from),
        2 => pick(&[
            "‖", "″", "‴", "′", "\r\n", "\r", "\n", "∂", "…", "·", "−", "→", "≤", "\u{feff}",
            "\u{200b}", "\u{fffe}", "\u{ffff}",
        ]),
        1 => any::<char>().prop_map(String::from),
    ];
    prop::collection::vec(piece, 0..48).prop_map(|p| p.concat())
}

/// Names a defs text defines, which [`defs_use`] calls.
const DEF_NAMES: &[&str] = &["foo", "blob", "baz", "qux", "quux", "zed"];
/// Names a defs text may not define, or not as an operator: a function of §5, a
/// structural word, another spelling of `->`, two tokens, a Greek letter and the
/// operator of `mechanics.defs`.
const REFUSED_NAMES: &[&str] = &["sin", "mark", "to", "a0", "theta", "D"];
/// Body pieces: most lex, and some only fail when a source uses them: a stray
/// bracket, a missing operand, a call with the wrong number of arguments, and the
/// structural errors of §1–§7, which are located in the body. Two do not lex.
const BODY: &[&str] = &[
    "x",
    "y",
    "x^2",
    "(x)/2",
    "foo",
    "blob(x)",
    "baz(x, y)",
    "||x||",
    "| x",
    "(x",
    "x)",
    "[x)",
    "\"t\"",
    "{x}",
    "x, y",
    "qux(x)(x)",
    "x x x",
    "foo(foo)",
    "y_",
    "zed(x, y, x)",
    "+",
    "é",
    "\"{:\"",
    "x * -y",
    "x_a'",
    "sqrt x_1",
    "bold xy",
    "x_a_b",
    "y mark",
    "a.b",
    "x^-1",
];

fn body() -> impl Strategy<Value = String> {
    prop::collection::vec(select(BODY), 1..4).prop_map(|p| p.join(" "))
}

/// A defs text of up to six statements: functions, operators and macros of none, one
/// and two parameters, mostly well-formed, mixed with refused names, ill-formed
/// statements and lines of any text.
pub fn defs_text() -> impl Strategy<Value = String> {
    let name = || prop_oneof![6 => select(DEF_NAMES), 1 => select(REFUSED_NAMES)];
    let statement = prop_oneof![
        2 => prop::collection::vec(name(), 1..3).prop_map(|n| format!("function {}", n.join(" "))),
        1 => name().prop_map(|n| format!("operator {n}")),
        3 => (name(), body()).prop_map(|(n, b)| format!("define {n} {{ {b} }}")),
        4 => (name(), body()).prop_map(|(n, b)| format!("define {n}(x) {{ {b} }}")),
        3 => (name(), body()).prop_map(|(n, b)| format!("define {n}(x, y) {{\n  {b}\n}}")),
        1 => (name(), body()).prop_map(|(n, b)| format!("define {n} {{ {b}")),
        1 => (name(), body()).prop_map(|(n, b)| format!("define {n}() {{ {b} }} x")),
        1 => any_text(),
    ];
    // The last statement may end the text, so that a span shifted past it falls out.
    (
        prop::collection::vec((statement, select(&["\n", "\n\n", "\r\n"][..])), 0..6),
        select(&["", "", "\n", " "][..]),
    )
        .prop_map(|(s, end)| {
            let n = s.len();
            let mut out = String::new();
            for (i, (st, nl)) in s.into_iter().enumerate() {
                out.push_str(&st);
                out.push_str(if i + 1 == n { end } else { nl });
            }
            out
        })
}

/// A source that calls the names [`defs_text`] defines, with none, one or two
/// arguments, so that an error inside a body is found by the parse.
pub fn defs_use() -> impl Strategy<Value = String> {
    let call = (
        select(DEF_NAMES),
        select(&["", "(a)", "(a, b)", "(foo(a))", "(a)(b)"][..]),
    )
        .prop_map(|(n, args)| format!("{n}{args}"));
    prop::collection::vec(call, 1..6).prop_map(|c| c.join(" + "))
}

/// Bodies that compile but fail where a source uses them, each with the text of the
/// token in the body that the error is located at, whatever the call's context. They
/// do not use the parameter `x`, so that no argument can mend them.
const USE_ERRORS: &[(&str, &str)] = &[
    ("u * -y", "-"),
    ("u_a'", "'"),
    ("sqrt u_1", "_"),
    ("bold uy", "bold"),
    ("script q", "script"),
    ("u_a_b", "_"),
    ("a.b", "."),
    ("u^-1", "^"),
    ("(u", "("),
    ("u)", ")"),
    ("[u)", ")"),
    ("(u]", "]"),
    ("| u", "|"),
    ("()", ")"),
    ("zz()", ")"),
    ("zz(u, u)", "zz"),
    ("lineup u", "lineup"),
];

/// Statements that fill a defs text ahead of the ones that matter, so that a body sits
/// at different offsets: one list for each text, since a name may not be defined twice.
const FILLER: [&[&str]; 2] = [
    &[
        "function Ff",
        "operator Dd",
        "define kk { 2 }",
        "function Hh Kk",
    ],
    &[
        "function Gg",
        "operator Ee",
        "define jj { 3 }",
        "function Mm",
    ],
];

/// Two defs texts and a source that uses them.
#[derive(Debug, Clone)]
pub struct DefsCase {
    /// `Origin(1)`.
    pub package: String,
    /// `Origin(2)`.
    pub document: String,
    pub source: String,
    /// When the source's use fails inside a body: the origin of that body's text, the
    /// byte range of the body in it, and the text of the token the error is located at.
    pub expect: Option<(Origin, core::ops::Range<usize>, &'static str)>,
}

/// Defs that always compile, holding `wq`, whose body fails when used, in one text,
/// and `zz` and `vv` (which calls `wq`) in the other; and a source that calls `wq` or
/// `vv` in some context, so that the parse fails at a known token of `wq`'s body.
pub fn defs_use_error() -> impl Strategy<Value = DefsCase> {
    (
        select(USE_ERRORS),
        any::<bool>(),
        (0..=4usize, 0..=4usize),
        select(&[("{ ", " }"), ("{\n  ", "\n}"), ("{", "}")][..]),
        select(&["", "\n", "\n\n"][..]),
        select(&["wq", "vv"][..]),
        select(&["c", "a + b", "F(t)"][..]),
        select(&[("", ""), ("b + ", " = d"), ("a, ", ""), ("x^2 ", " + 1")][..]),
    )
        .prop_map(
            |((body, token), in_package, (fa, fb), (open, close), end, call, arg, (pre, post))| {
                let fill = |list: &[&str], n: usize| {
                    list[..n]
                        .iter()
                        .map(|f| format!("{f}\n"))
                        .collect::<String>()
                };
                let head = format!("{}define wq(x) {open}", fill(FILLER[0], fa));
                let wq = format!("{head}{body}{close}{end}");
                let start = head.len();
                let helpers = format!(
                    "{}define zz(a) {{ a }}\ndefine vv(x) {{ wq(x) }}{end}",
                    fill(FILLER[1], fb)
                );
                let (package, document, origin) = if in_package {
                    (wq, helpers, Origin(1))
                } else {
                    (helpers, wq, Origin(2))
                };
                DefsCase {
                    package,
                    document,
                    source: format!("{pre}{call}({arg}){post}"),
                    expect: Some((origin, start..start + body.len(), token)),
                }
            },
        )
}

/// Half [`defs_use_error`], half two arbitrary [`defs_text`]s with a source that is
/// mostly [`defs_use`], else notation or any text.
pub fn defs_case() -> impl Strategy<Value = DefsCase> {
    let any_case = (
        defs_text(),
        defs_text(),
        prop_oneof![3 => defs_use().boxed(), 1 => valid_notation(2).boxed(), 1 => any_text().boxed()],
    )
        .prop_map(|(package, document, source)| DefsCase {
            package,
            document,
            source,
            expect: None,
        });
    prop_oneof![any_case, defs_use_error()]
}

/// A value at an extreme: 0, 1, 2, small, the default or the maximum.
fn level(default: u32) -> impl Strategy<Value = u32> {
    prop_oneof![
        Just(0),
        Just(1),
        Just(2),
        3u32..64,
        Just(default),
        Just(u32::MAX),
    ]
}

/// Limits with each field from {0, 1, 2, small, default, maximum}.
pub fn limits() -> impl Strategy<Value = Limits> {
    let d = Limits::default();
    let steps = prop_oneof![
        Just(0),
        Just(1),
        Just(2),
        3u64..64,
        Just(d.max_steps),
        Just(u64::MAX),
    ];
    (
        level(d.max_tokens),
        level(d.max_depth),
        steps,
        level(d.max_items),
        level(d.max_output_bytes),
        level(d.max_input_bytes),
    )
        .prop_map(
            |(max_tokens, max_depth, max_steps, max_items, max_output_bytes, max_input_bytes)| {
                Limits {
                    max_tokens,
                    max_depth,
                    max_steps,
                    max_items,
                    max_output_bytes,
                    max_input_bytes,
                }
            },
        )
}

/// [`limits`], with `max_input_bytes` and `max_tokens` raised as far as the corpus defs
/// need to compile, so that a source meets its limits with the definitions loaded.
pub fn limits_fitting_defs() -> impl Strategy<Value = Limits> {
    limits().prop_map(|l| Limits {
        max_input_bytes: l.max_input_bytes.max(1024),
        max_tokens: l.max_tokens.max(1024),
        ..l
    })
}
