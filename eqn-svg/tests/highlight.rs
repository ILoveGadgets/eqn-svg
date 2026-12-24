//! `highlight`: syntax classes for an editor, with no failure.

mod common;

use common::invariants::check_highlight;
use common::scan::production_literals;
use eqn_svg::symbols::{SymClass, spellings, structural_words, symbol};
use eqn_svg::{Limits, Span, TokenClass, highlight};

use TokenClass::{
    Bracket, Error, Keyword, Name, Number, Punctuation, Script, Symbol, Text, Variable,
};

/// A span as (start, end, class).
type Classed = (u32, u32, TokenClass);

/// The spans of `source` as (start, end, class), for comparing with a written list.
fn classes(source: &str) -> Vec<Classed> {
    highlight(source)
        .into_iter()
        .map(|(s, c)| (s.start, s.end, c))
        .collect()
}

/// The tiling invariant, as the property tests and the fuzz targets check it
/// (`common/invariants.rs`).
fn assert_tiles(source: &str, spans: &[(Span, TokenClass)]) {
    if let Err(e) = check_highlight(source, spans) {
        panic!("{e}");
    }
}

#[test]
fn classes_of_a_line() {
    let source = r#"q' = F(t, x_i) + "and" sqrt(alpha)"#;
    assert_eq!(
        classes(source),
        [
            (0, 1, Variable),
            (1, 2, Script),
            (3, 4, Symbol),
            (5, 6, Variable),
            (6, 7, Bracket),
            (7, 8, Variable),
            (8, 9, Punctuation),
            (10, 11, Variable),
            (11, 12, Script),
            (12, 13, Variable),
            (13, 14, Bracket),
            (15, 16, Symbol),
            (17, 22, Text),
            (23, 27, Keyword),
            (27, 28, Bracket),
            (28, 33, Symbol),
            (33, 34, Bracket),
        ]
    );
}

#[test]
fn classes_of_the_lexer_quirks() {
    // `‖` is one span, though the lexer makes two tokens of it; `″` and `‴` are
    // primes; a dot is part of a number only when a digit follows it; and the
    // two- and three-character symbols are one span each.
    assert_eq!(
        classes("‖x‖ f″ g‴ h′"),
        [
            (0, 3, Bracket),
            (3, 4, Variable),
            (4, 7, Bracket),
            (8, 9, Variable),
            (9, 12, Script),
            (13, 14, Variable),
            (14, 17, Script),
            (18, 19, Variable),
            (19, 22, Script),
        ]
    );
    assert_eq!(
        classes("1.5 2. 3.x"),
        [
            (0, 3, Number),
            (4, 5, Number),
            (5, 6, Punctuation),
            (7, 8, Number),
            (8, 9, Punctuation),
            (9, 10, Variable),
        ]
    );
    let ops = "... // -> +- <= >= != ||";
    assert_eq!(
        classes(ops),
        [
            (0, 3, Symbol),
            (4, 6, Symbol),
            (7, 9, Symbol),
            (10, 12, Symbol),
            (13, 15, Symbol),
            (16, 18, Symbol),
            (19, 21, Symbol),
            (22, 23, Bracket),
            (23, 24, Bracket),
        ]
    );
    assert_eq!(
        classes("velocity in to del tilde x ; bold J script L bold 0 x/y ! :"),
        [
            (0, 8, Name),
            (9, 11, Symbol),
            (12, 14, Symbol),
            (15, 18, Symbol),
            (19, 24, Keyword),
            (25, 26, Variable),
            (27, 28, Punctuation),
            (29, 33, Keyword),
            (34, 35, Variable),
            (36, 42, Keyword),
            (43, 44, Variable),
            (45, 49, Keyword),
            (50, 51, Number),
            (52, 53, Variable),
            (53, 54, Symbol),
            (54, 55, Variable),
            (56, 57, Symbol),
            (58, 59, Symbol),
        ]
    );
}

#[test]
fn covers_every_character() {
    let Some((cases, defs)) = common::corpus() else {
        return;
    };
    assert_eq!(cases.len(), 1088);
    for (id, source) in cases
        .iter()
        .map(|c| (c.id.as_str(), c.source.as_str()))
        .chain([("mechanics.defs", defs.as_str())])
    {
        let spans = highlight(source);
        assert_tiles(source, &spans);
        let errors: Vec<_> = spans.iter().filter(|s| s.1 == Error).collect();
        assert!(errors.is_empty(), "{id}: {errors:?} in {source:?}");
    }
}

#[test]
fn highlights_defs_texts() {
    assert_eq!(
        classes("operator D\nfunction f g\ndefine half(x) { x/2 }"),
        [
            (0, 8, Keyword),
            (9, 10, Variable),
            (11, 19, Keyword),
            (20, 21, Variable),
            (22, 23, Variable),
            (24, 30, Keyword),
            (31, 35, Name),
            (35, 36, Bracket),
            (36, 37, Variable),
            (37, 38, Bracket),
            (39, 40, Bracket),
            (41, 42, Variable),
            (42, 43, Symbol),
            (43, 44, Number),
            (45, 46, Bracket),
        ]
    );
}

#[test]
fn highlight_survives_partial_input() {
    let cases: [(&str, &[Classed]); 7] = [
        ("\"abc", &[(0, 4, Error)]),
        ("(", &[(0, 1, Bracket)]),
        ("x_", &[(0, 1, Variable), (1, 2, Script)]),
        ("||x", &[(0, 1, Bracket), (1, 2, Bracket), (2, 3, Variable)]),
        (
            "a {: b",
            &[(0, 1, Variable), (2, 4, Error), (5, 6, Variable)],
        ),
        ("x \u{7}", &[(0, 1, Variable), (2, 3, Error)]),
        ("", &[]),
    ];
    for (source, want) in cases {
        assert_tiles(source, &highlight(source));
        assert_eq!(classes(source), want, "{source:?}");
    }
    // An unclosed text runs to the end of its line, and the next line is read
    // afresh.
    assert_eq!(
        classes("x \"ab c\ny\r\n\"z\" :}"),
        [
            (0, 1, Variable),
            (2, 7, Error),
            (8, 9, Variable),
            (11, 14, Text),
            (15, 17, Error),
        ]
    );
    // A text holding a reserved sequence is an error from quote to quote.
    assert_eq!(
        classes("\"a{:b\" {:} x:}"),
        [
            (0, 6, Error),
            (7, 10, Error),
            (11, 12, Variable),
            (12, 14, Error)
        ]
    );
}

/// A fixed-seed linear congruential generator (Knuth's MMIX constants).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

#[test]
fn random_input_never_panics() {
    let pieces: &[&str] = &[
        "a",
        "Z",
        "x",
        "0",
        "7",
        ".",
        ",",
        ";",
        ":",
        "_",
        "^",
        "'",
        "/",
        "|",
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        "\"",
        "!",
        "=",
        "<",
        ">",
        "-",
        "+",
        "*",
        "@",
        "$",
        "\\",
        "#",
        "~",
        " ",
        "\t",
        "\n",
        "\r",
        "\r\n",
        "α",
        "Ω",
        "ϕ",
        "√",
        "∑",
        "…",
        "‖",
        "′",
        "″",
        "‴",
        "→",
        "\u{301}",
        "\u{20d7}",
        "\u{0}",
        "\u{7}",
        "\u{1b}",
        "\u{7f}",
        "\u{85}",
        "\u{2028}",
        "\u{feff}",
        "𝐉",
        "𝒟",
        "😀",
        "\u{10ffff}",
        "sqrt",
        "col",
        "mark",
        "bold",
        "define",
        "alpha",
        "{:",
        ":}",
        "...",
        "->",
        "<=",
        "!=",
    ];
    let mut rng = Lcg(0x5eed_2026_1106);
    for _ in 0..10_000 {
        let len = rng.next() % 24;
        let source: String = (0..len)
            .map(|_| pieces[rng.next() as usize % pieces.len()])
            .collect();
        let spans = highlight(&source);
        assert_tiles(&source, &spans);
        // The lexer refuses exactly the sources that have an `Error` span.
        let refused = eqn_svg::lex::lex(&source, &Limits::default()).is_err();
        let marked = spans.iter().any(|s| s.1 == Error);
        assert_eq!(refused, marked, "{source:?}: {spans:?}");
    }
}

#[test]
fn structural_words_are_shared() {
    let keyword = |w: &str| classes(w) == [(0, w.len() as u32, Keyword)];
    // The words the brief names, and every word of the shared table.
    let named = "sqrt col row pile matrix mark lineup bold italic mono script abs norm define function \
                 operator left right cases frac";
    for w in named.split_whitespace().chain(structural_words()) {
        assert!(keyword(w), "`{w}` is not a keyword");
    }
    for w in spellings() {
        if symbol(&w).is_some_and(|s| s.class() == SymClass::Accent) {
            assert!(keyword(&w), "the accent `{w}` is not a keyword");
        }
    }
    // Every word the reading side spells out in its production code is a keyword. A
    // word the parser matches but the shared table lacks would be highlighted as a
    // plain name or a symbol, and fails here. `src/` is walked recursively and every
    // module is scanned but the writers and the modules that read no source (paths
    // relative to `src/`), so a new parser module is scanned too, in a subdirectory
    // as well. The symbol table spells its own entries, which are symbols.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/");
    // (`bin/eqnsvg.rs` is the CLI binary: it reads files and options, no notation source.)
    let not_reading = [
        "bin/eqnsvg.rs",
        "ast.rs",
        "codes.rs",
        "font.rs",
        "highlight.rs",
        "latex.rs",
        "lib.rs",
        "mathml.rs",
        "render.rs",
        "terminal.rs",
        "text.rs",
    ];
    // Symbols the parser matches by name as operators, which highlight as symbols.
    let symbol_words = ["xx"];
    // Brackets the lexer reads by name, which highlight as brackets.
    let bracket_words = ["langle", "rangle"];
    // Words in modules that read only the tree: names they write into the output, not
    // words they match in source text. (file, word)
    let written_words = [("layout/mod.rs", "eqn")];
    fn walk(dir: &std::path::Path, rel: &str, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            let name = format!("{rel}{}", e.file_name().into_string().unwrap());
            if e.file_type().unwrap().is_dir() {
                walk(&e.path(), &format!("{name}/"), out);
            } else if name.ends_with(".rs") {
                out.push(name);
            }
        }
    }
    let mut files = Vec::new();
    walk(std::path::Path::new(root), "", &mut files);
    files.retain(|f| !not_reading.contains(&f.as_str()));
    files.sort();
    for f in ["lex.rs", "parse.rs", "defs.rs", "rows.rs", "symbols.rs"] {
        assert!(files.iter().any(|g| g == f), "{f} is not scanned");
    }
    let mut stray = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(format!("{root}{file}")).unwrap();
        for (line, lit) in production_literals(&text).0 {
            if lit.is_empty() || !lit.bytes().all(|b| b.is_ascii_alphabetic()) {
                continue;
            }
            if written_words.contains(&(file.as_str(), lit.as_str())) {
                continue;
            }
            let class = classes(&lit);
            let one = |c| class == [(0, lit.len() as u32, c)];
            let symbol_ok = file == "symbols.rs" || symbol_words.contains(&lit.as_str());
            let bracket_ok = file == "lex.rs" && bracket_words.contains(&lit.as_str());
            if !one(Keyword) && !(symbol_ok && one(Symbol)) && !(bracket_ok && one(Bracket)) {
                stray.push(format!("{file}:{line}: {lit:?} is {class:?}"));
            }
        }
    }
    assert!(
        stray.is_empty(),
        "not in the shared table:\n{}",
        stray.join("\n")
    );
}

#[test]
fn the_word_scan_sees_a_stray_word() {
    // What `structural_words_are_shared` relies on: a word in a match arm is found.
    let text = "fn f(n: &str) -> bool { matches!(n, \"col\" | \"frobnicate\") }";
    let words: Vec<String> = production_literals(text)
        .0
        .into_iter()
        .map(|l| l.1)
        .collect();
    assert_eq!(words, ["col", "frobnicate"]);
    assert_eq!(classes("frobnicate"), [(0, 10, Name)]);
}

#[test]
fn the_bracket_after_left_or_right_is_a_bracket() {
    // R6.
    assert_eq!(classes("left {"), [(0, 4, Keyword), (5, 6, Bracket)]);
    assert_eq!(classes("a right }").last(), Some(&(8, 9, Bracket)));
}

#[test]
fn a_factorial_bang_is_classed_as_a_plus_is() {
    assert_eq!(classes("n!"), [(0, 1, Variable), (1, 2, Symbol)]);
    assert_eq!(classes("n+"), [(0, 1, Variable), (1, 2, Symbol)]);
}

#[test]
fn angle_brackets_are_brackets() {
    assert_eq!(
        classes("langle a rangle"),
        [(0, 6, Bracket), (7, 8, Variable), (9, 15, Bracket)]
    );
    assert_eq!(
        classes("⟨a⟩"),
        [(0, 3, Bracket), (3, 4, Variable), (4, 7, Bracket)]
    );
}

#[test]
fn face_words_are_keywords() {
    assert_eq!(classes(r#"mono "x""#), [(0, 4, Keyword), (5, 8, Text)]);
    assert_eq!(classes(r#"bold "x""#)[0], (0, 4, Keyword));
    assert_eq!(classes(r#"italic "x""#)[0], (0, 6, Keyword));
}
