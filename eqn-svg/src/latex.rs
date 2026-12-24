//! LaTeX: maths-mode content for LaTeX 2e with `amsmath` and `mathtools`. The caller
//! wraps it, in `$…$` or a display.
//!
//! The floor is LaTeX release 2020-02-02 (TeX Live 2020): text writes `'` and `` ` `` as
//! `\textquotesingle{}` and `\textasciigrave{}`, which came into the kernel from
//! `textcomp` in that release. On an older kernel the document needs
//! `\usepackage{textcomp}`, or those two halt it as undefined.
//!
//! The output is safe to typeset from a document nobody has vetted (outline §5.7).
//! Every command it writes comes from this file or from the symbol table's fixed
//! `latex` column. User characters enter only through `text`, inside `\text{…}`, and
//! through names and numbers that are first checked to hold only letters or digits.
//!
//! Every join between two parts is a space or a character that is not a letter, so
//! that no command written before a letter can run into it: `\sin x`, `\lvert x\rvert`.
//!
//! A fence is sized with `\left…\right` when it holds, outside any script, a
//! fraction, stack, root or big operator. That is a structural rule, where the layout
//! measures ink, so the two can differ at the edges: an inline `(sum x)` is sized
//! here but keeps the font's parentheses in SVG. The sized pair is written
//! `\mathopen{}\left(…\right)\mathclose{}`, so that it is spaced as plain
//! parentheses are, not as an inner formula: `V(\sqrt{…})` has no gap after the `V`.
//! A fence that takes a script or prime keeps `\mathopen{}` but has no
//! `\mathclose{}`, which would take the script itself and set it low:
//! `\mathopen{}\left(\frac{a}{b}\right)^{2}`. So does the fence that ends an
//! application, `f(…)^2`, which takes the application's script. Every other base
//! that could end in a fence is braced first, and a script outside a group is not
//! taken by a `\mathclose{}` inside it.
//!
//! Several rows are an `aligned` block, placed as the layout places them (notation
//! §7). A row with an alignment point is `left &rel right`. A continuation that has a
//! right-hand side to continue is `&\phantom{{} R {}} rest`, `R` the relation at the
//! last point, so it starts where that right-hand side starts; one with nothing to
//! continue is `&\qquad rest`. A row that stands at the margin is `\MoveEqLeft rest`,
//! 2 em left of the column. A display with no point in any row is `gathered`, each row
//! centred (design §8). A continuation's sign is binary to the row before, and a
//! margin row's opening sign unary, whatever cell TeX sets them in.
//!
//! An accent is amsmath's, `\hat{x}`, but one whose argument holds two accents or
//! more, at any depth, is TeX's primitive `\mathaccent` with LaTeX's code for it,
//! `\mathaccent"705E{(\dot{x} \dot{y})}`: amsmath's nested-accent code halts the
//! document on such an argument, with `\macc@kerna` undefined. The primitive
//! does not adjust its kerning for a nested accent, a small cost in a rare shape.
//!
//! In text, `^`, `~` and `_` print as `\textasciicircum{}`, `\textasciitilde{}` and
//! `\textunderscore{}`. They look right on the page under the default OT1 font
//! encoding, but OT1's fonts have no ASCII glyphs for them, so a PDF's text reads
//! them back as `ˆ`, `˜` and a space. Glyphs that read back exactly would need T1,
//! which takes the `fontenc` package, which the target does not assume.

use crate::ast::{Expr, Node, Row, StackKind, TextFace};
use crate::font;
use crate::rows::{anchored, split};
use crate::symbols::{Sym, SymClass, symbol, symbol_char};
use crate::text::is_suffix;
use alloc::string::String;
use figure_base::FontRole;

/// How to write LaTeX with [`Expr::to_latex`]. `Default` is every option off.
///
/// The target is LaTeX 2e, release 2020-02-02 or later (TeX Live 2020 on), with
/// `amsmath` and `mathtools`, under the default OT1 font encoding. The module's
/// rulings on what it writes, and why, are in the source of `eqn-svg/src/latex.rs`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LatexOptions {
    /// Write `&` at the alignment point of an expression of one row that has a written
    /// `mark` or `lineup`, as `left &rel right`, for a document that aligns several
    /// equations in one `align` environment. It acts only on such a lone row: it has no
    /// effect on a row with no written mark (an automatic point at the first relation
    /// does not count), and none on a display of several rows, which writes its own `&`
    /// inside `aligned` whatever this says.
    pub align_mark: bool,
}

/// TeX's predefined operator names, each a command of its own name.
const TEX_OPERATORS: &[&str] = &[
    "arccos", "arcsin", "arctan", "arg", "cos", "cosh", "cot", "coth", "csc", "deg", "det", "dim",
    "exp", "gcd", "hom", "inf", "ker", "lg", "lim", "liminf", "limsup", "ln", "log", "max", "min",
    "Pr", "sec", "sin", "sinh", "sup", "tan", "tanh",
];

impl Expr {
    /// The expression as maths-mode LaTeX: one row as content alone, and several in
    /// `aligned`, or in `gathered` when no row has an alignment point. The caller wraps
    /// the result in `$…$` or a display. The target is LaTeX 2e, release 2020-02-02 or
    /// later (TeX Live 2020 on), with `amsmath` and `mathtools` under the default OT1
    /// encoding, the floor set by `\textquotesingle` and `\textasciigrave`; see the
    /// module docs in `eqn-svg/src/latex.rs` for the rulings.
    ///
    /// It cannot fail and applies no limit: the tree was bounded when it was parsed, and
    /// the size of the result is at most about 18 bytes per charged token plus 20 per
    /// byte of names, numbers and text (`docs/notes/limits.md`). No input can make it
    /// write a raw TeX command: symbol names map through a fixed table, and text is
    /// escaped. No code can fire.
    ///
    /// # Example
    ///
    /// ```
    /// use eqn_svg::{parse, Defs, LatexOptions, Limits, Style};
    ///
    /// let expr = parse(&Defs::empty(), "x^2 / y", Style::Inline, &Limits::default())
    ///     .unwrap()
    ///     .value;
    /// let tex = expr.to_latex(&LatexOptions::default());
    /// assert!(tex.contains("\\frac"));
    /// ```
    pub fn to_latex(&self, opts: &LatexOptions) -> String {
        let mut w = Writer::default();
        match self.rows.as_slice() {
            [] => {}
            [row] => w.lone_row(row, opts.align_mark),
            rows if rows.iter().all(|r| r.mark.is_none()) => w.gathered(rows),
            rows => w.aligned(rows),
        }
        w.out
    }
}

/// The Latin-1 Supplement letters and punctuation that LaTeX's default `utf8`
/// input encoding sets in the default OT1 font encoding: each was typeset with
/// TeX Live 2023's pdflatex. `«`, `»`, `Ð`, `Þ`, `ð` and `þ` are not among them: OT1
/// has no glyph for them.
fn is_latin1_text(c: char) -> bool {
    matches!(
        c,
        '\u{a0}'
            | '¡'
            | '§'
            | 'ª'
            | '¶'
            | '·'
            | 'º'
            | '¿'
            | 'À'..='Ï'
            | 'Ñ'..='Ö'
            | 'Ø'..='Ý'
            | 'ß'..='ï'
            | 'ñ'..='ö'
            | 'ø'..='ý'
            | 'ÿ'
    )
}

/// `s` set literally in text mode: the only path by which user characters reach the
/// output.
///
/// - TeX's specials become the commands that print them, and a control character
///   becomes a space, so nothing in `s` can start a command, open or close a group,
///   or make TeX read `^^` notation.
/// - The characters that OT1 sets as something else, `< > | ' \``, become the commands
///   that print them, and `--` is parted by `{}`, so no ligature forms.
/// - Outside ASCII, a symbol-table glyph prints as its maths command in
///   `\ensuremath`, a Latin-1 letter or mark that LaTeX sets by default prints as
///   itself, and any other character prints as `?`. One character can then never
///   halt the document with "not set up for use with LaTeX".
fn text(s: &str, out: &mut String) {
    let mut before = None;
    for c in s.chars() {
        if c == '-' && before == Some('-') {
            out.push_str("{}");
        }
        before = Some(c);
        match c {
            '\\' => out.push_str(r"\textbackslash{}"),
            '{' => out.push_str(r"\{"),
            '}' => out.push_str(r"\}"),
            '$' => out.push_str(r"\$"),
            '&' => out.push_str(r"\&"),
            '#' => out.push_str(r"\#"),
            '_' => out.push_str(r"\textunderscore{}"),
            '%' => out.push_str(r"\%"),
            '^' => out.push_str(r"\textasciicircum{}"),
            '~' => out.push_str(r"\textasciitilde{}"),
            '<' => out.push_str(r"\textless{}"),
            '>' => out.push_str(r"\textgreater{}"),
            '|' => out.push_str(r"\textbar{}"),
            '\'' => out.push_str(r"\textquotesingle{}"),
            '`' => out.push_str(r"\textasciigrave{}"),
            '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' => out.push(' '),
            c if c.is_ascii() => out.push(c),
            c => match symbol_char(c) {
                Some(sym) => {
                    out.push_str(r"\ensuremath{");
                    out.push_str(sym.latex());
                    out.push('}');
                }
                None if is_latin1_text(c) => out.push(c),
                None => out.push('?'),
            },
        }
    }
}

fn is_letters(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic())
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// The LaTeX of a fence's delimiter: `left` for an opening one, and `sized` after
/// `\left` or `\right`.
fn delimiter(c: char, left: bool, sized: bool) -> &'static str {
    match (c, left) {
        ('(', _) => "(",
        (')', _) => ")",
        ('[', _) => "[",
        (']', _) => "]",
        ('{', _) => r"\{",
        ('}', _) => r"\}",
        ('⟨', _) => r"\langle",
        ('⟩', _) => r"\rangle",
        ('|', true) => r"\lvert",
        ('|', false) => r"\rvert",
        ('‖', true) => r"\lVert",
        ('‖', false) => r"\rVert",
        // The parser makes no other fence; this one shows nothing.
        _ if sized => ".",
        _ => "",
    }
}

/// Whether a fence round `node` needs `\left…\right`: whether it holds, outside any
/// script, a fraction, stack, root or big operator. This mirrors the layout's rule
/// that a delimiter grows only for contents taller than a line.
fn is_tall(node: &Node) -> bool {
    match node {
        Node::Frac { .. } | Node::Stack { .. } | Node::Sqrt(_) | Node::BigOp { .. } => true,
        Node::Ident(_)
        | Node::Number(_)
        | Node::Text(_)
        | Node::StyledText { .. }
        | Node::Symbol(_)
        | Node::Punct(_) => false,
        Node::Prime { base, .. }
        | Node::Script { base, .. }
        | Node::Accent { base, .. }
        | Node::Factorial(base) => is_tall(base),
        Node::Apply { func, args } => is_tall(func) || is_tall(args),
        Node::OpApply { op, arg } => is_tall(op) || is_tall(arg),
        Node::Infix { left, right, .. } => is_tall(left) || is_tall(right),
        Node::Unary { arg, .. } => is_tall(arg),
        Node::Group { inner } => is_tall(inner),
        Node::Delimited { inner, .. } => is_tall(inner),
        Node::Times(items) | Node::Seq(items) | Node::Fence { items, .. } => {
            items.iter().any(is_tall)
        }
    }
}

/// TeX's primitive form of an accent, for an accent whose argument holds two accents
/// or more: `\mathaccent` with the code LaTeX's own command has (`fontmath.ltx`), so
/// that it sets the same glyph. Four are class 7, from the `operators` font; `vec` is
/// class 0, from `letters`.
fn primitive_accent(accent: Sym) -> Option<&'static str> {
    Some(match accent.name() {
        "hat" => r#"\mathaccent"705E"#,
        "tilde" => r#"\mathaccent"707E"#,
        "dot" => r#"\mathaccent"705F"#,
        "bar" => r#"\mathaccent"7016"#,
        "vec" => r#"\mathaccent"017E"#,
        _ => return None,
    })
}

/// How many accents `node` holds at any depth, a lone accent symbol among them,
/// counted no further than two.
fn accents_in(node: &Node) -> usize {
    fn walk(node: &Node, n: &mut usize) {
        if *n >= 2 {
            return;
        }
        let all = |nodes: &[Node], n: &mut usize| nodes.iter().for_each(|x| walk(x, n));
        match node {
            Node::Symbol(s) => *n += usize::from(s.class() == SymClass::Accent),
            Node::Ident(_)
            | Node::Number(_)
            | Node::Text(_)
            | Node::StyledText { .. }
            | Node::Punct(_) => {}
            Node::Accent { base, .. } => {
                *n += 1;
                walk(base, n);
            }
            Node::Prime { base, .. } | Node::Factorial(base) => walk(base, n),
            Node::Script { base, sub, sup } => {
                walk(base, n);
                sub.iter().chain(sup).for_each(|x| walk(x, n));
            }
            Node::BigOp { lower, upper, .. } => lower.iter().chain(upper).for_each(|x| walk(x, n)),
            Node::Apply { func, args } => {
                walk(func, n);
                walk(args, n);
            }
            Node::OpApply { op, arg } => {
                walk(op, n);
                walk(arg, n);
            }
            Node::Infix { left, right, .. } => {
                walk(left, n);
                walk(right, n);
            }
            Node::Frac { num, den } => {
                walk(num, n);
                walk(den, n);
            }
            Node::Unary { arg: x, .. } | Node::Group { inner: x } | Node::Sqrt(x) => walk(x, n),
            Node::Delimited { inner, .. } => walk(inner, n),
            Node::Times(items) | Node::Seq(items) | Node::Fence { items, .. } => all(items, n),
            Node::Stack { rows, .. } => rows.iter().for_each(|r| all(r, n)),
        }
    }
    let mut n = 0;
    walk(node, &mut n);
    n
}

/// Whether `node` must be braced to take a prime or script: a run of several atoms,
/// or something that already carries a script of its own.
fn needs_braces(node: &Node) -> bool {
    match node {
        Node::Times(_)
        | Node::Seq(_)
        | Node::Infix { .. }
        | Node::Unary { .. }
        | Node::OpApply { .. }
        | Node::Script { .. }
        | Node::BigOp { .. } => true,
        Node::Apply { args, .. } => !matches!(**args, Node::Fence { .. }),
        _ => false,
    }
}

/// Whether `node` is set as a name in `\mathrm`: a name of several letters that
/// is not one of TeX's operators, which TeX spaces itself, perhaps primed or scripted.
fn is_mathrm_name(node: &Node) -> bool {
    match node {
        Node::Ident(name) => {
            name.len() > 1
                && is_letters(name)
                && !TEX_OPERATORS.contains(&name.as_str())
                && symbol(name).is_none()
        }
        Node::Prime { base, .. } | Node::Script { base, .. } => is_mathrm_name(base),
        _ => false,
    }
}

/// Whether the first thing written for `node` is a `Unary`'s sign, outside any group.
fn opens_with_unary(node: &Node) -> bool {
    match node {
        Node::Unary { .. } => true,
        Node::Seq(items) | Node::Times(items) => items.first().is_some_and(opens_with_unary),
        Node::Infix { left, .. } => opens_with_unary(left),
        Node::Apply { func: first, .. } | Node::OpApply { op: first, .. } => {
            opens_with_unary(first)
        }
        Node::Prime { base, .. } | Node::Script { base, .. } => {
            !needs_braces(base) && opens_with_unary(base)
        }
        _ => false,
    }
}

#[derive(Default)]
struct Writer {
    out: String,
    /// The next name is the function of an `Apply`, and so an operator name.
    applying: bool,
    /// The next node is the base of a script or prime, so a sized fence must end on
    /// its delimiter, for the script to rise with it.
    scripted: bool,
    /// The next `Unary` opens a row in a cell that TeX starts with `{}`, so its sign is
    /// braced to stay unary.
    unary_first: bool,
}

impl Writer {
    fn push(&mut self, s: &str) {
        self.out.push_str(s);
    }

    /// A symbol's command, then a space if a letter after it would run into it.
    fn spaced_symbol(&mut self, s: Sym) {
        self.symbol(s);
        if self.out.ends_with(|c: char| c.is_ascii_alphabetic()) {
            self.out.push(' ');
        }
    }

    fn line_break(&mut self) {
        self.push(r" \\ ");
    }

    /// A line that opens with `[` starts with an empty group instead, in case what comes
    /// before it reads the `[` as an optional argument. With the space the writer puts
    /// after `\\` and after `\begin{aligned}`, those two do not read a `[`; only
    /// `\MoveEqLeft` does. The guard is kept for all three, so that no placement depends
    /// on how TeX treats that space. `start` is where the line began.
    fn guard_break(&mut self, start: usize) {
        if self
            .out
            .get(start..)
            .is_some_and(|line| line.starts_with('['))
        {
            self.out.insert_str(start, "{}");
        }
    }

    /// A row's items, or the whole row, guarded against a `[` at its start. `binary`:
    /// the row is a continuation, and nothing before it in its cell gives its sign an
    /// operand, so it takes an empty one.
    fn row_part(&mut self, items: Option<&[Node]>, row: &Row, binary: bool) {
        let start = self.out.len();
        if binary {
            self.push("{}");
        }
        match items {
            Some(items) => self.seq(items),
            None => self.node(&row.node),
        }
        self.guard_break(start);
    }

    /// One row as content alone, with `&` at a written mark when `align_mark` asks.
    fn lone_row(&mut self, row: &Row, align_mark: bool) {
        match split(row).filter(|_| align_mark && row.marked) {
            Some((left, right)) => self.marked_row(row, left, right),
            None => {
                if row.continuation {
                    self.push("{}");
                }
                self.node(&row.node);
            }
        }
    }

    /// `left &rel right`. A row with an empty left side opens at its relation, or with
    /// the sign of `lineup +`, which the cell's `{}` makes binary.
    fn marked_row(&mut self, row: &Row, left: &[Node], right: &[Node]) {
        if !left.is_empty() {
            self.row_part(Some(left), row, row.continuation);
            self.out.push(' ');
        }
        self.out.push('&');
        self.seq(right);
    }

    /// Rows with no alignment point, each centred.
    fn gathered(&mut self, rows: &[Row]) {
        self.push(r"\begin{gathered} ");
        for (i, row) in rows.iter().enumerate() {
            if i > 0 {
                self.line_break();
            }
            self.row_part(None, row, row.continuation);
        }
        self.push(r" \end{gathered}");
    }

    /// Rows on one column, each placed as the layout places it.
    fn aligned(&mut self, rows: &[Row]) {
        let sits = anchored(rows);
        // The relation at the last alignment point, if it is at one.
        let mut relation = None;
        self.push(r"\begin{aligned} ");
        for (i, row) in rows.iter().enumerate() {
            if i > 0 {
                self.line_break();
            }
            if let Some((left, right)) = split(row) {
                relation = match right.first() {
                    Some(Node::Symbol(s)) if s.class() == SymClass::Relation => Some(*s),
                    _ => None,
                };
                self.marked_row(row, left, right);
            } else if sits.get(i).copied().unwrap_or(false) {
                self.out.push('&');
                if let Some(r) = relation {
                    self.push(r"\phantom{{} ");
                    self.symbol(r);
                    self.push(" {}} ");
                }
                self.node(&row.node);
            } else if row.continuation {
                self.push(r"&\qquad ");
                self.node(&row.node);
            } else {
                self.push(r"\MoveEqLeft ");
                self.unary_first = opens_with_unary(&row.node);
                self.row_part(None, row, false);
                self.unary_first = false;
            }
        }
        self.push(r" \end{aligned}");
    }

    /// `\text{…}`, with `s` escaped and a space inside on each side asked for.
    fn text(&mut self, s: &str, before: bool, after: bool) {
        self.face_text(r"\text{", s, before, after);
    }

    /// A quoted text in a face: `\texttt`, `\textit` or `\textbf`, escaped as `\text` is.
    /// `mono` text asks for no inner spaces.
    fn styled(&mut self, face: TextFace, s: &str, before: bool, after: bool) {
        match face {
            TextFace::Mono => self.face_text(r"\texttt{", s, false, false),
            TextFace::Italic => self.face_text(r"\textit{", s, before, after),
            TextFace::Bold => self.face_text(r"\textbf{", s, before, after),
        }
    }

    fn face_text(&mut self, command: &str, s: &str, before: bool, after: bool) {
        self.push(command);
        if before {
            self.out.push(' ');
        }
        text(s, &mut self.out);
        if after {
            self.out.push(' ');
        }
        self.out.push('}');
    }

    fn symbol(&mut self, s: Sym) {
        self.push(s.latex());
        // A lone accent has nothing to take; it takes an empty base.
        if s.class() == SymClass::Accent {
            self.push("{}");
        }
    }

    /// A name: a letter as itself, a `bold` or `script` letter in its alphabet, and a
    /// longer name upright, as TeX's own operator if it is one.
    fn ident(&mut self, name: &str, applied: bool) {
        let one = font::only_char(name);
        match font::ident_role(name) {
            FontRole::MathBold => {
                if let Some(p) = one.and_then(font::bold_plain) {
                    return self.font_letter(r"\mathbf{", p);
                }
            }
            FontRole::MathItalic if is_letters(name) => return self.push(name),
            FontRole::MathUpright => {
                if let Some(p) = one.and_then(font::script_plain) {
                    return self.font_letter(r"\mathcal{", p);
                }
                // A Greek letter declared as a function is still that letter.
                if let Some(s) = symbol(name).filter(|s| s.class() == SymClass::Ordinary) {
                    return self.symbol(s);
                }
                if is_letters(name) {
                    if TEX_OPERATORS.contains(&name) {
                        self.out.push('\\');
                        return self.push(name);
                    }
                    self.push(if applied {
                        r"\operatorname{"
                    } else {
                        r"\mathrm{"
                    });
                    self.push(name);
                    return self.out.push('}');
                }
            }
            _ => {}
        }
        // The parser makes no other name; one that is not checked is set as text.
        self.text(name, false, false);
    }

    fn font_letter(&mut self, command: &str, plain: char) {
        self.push(command);
        self.out.push(plain);
        self.out.push('}');
    }

    fn number(&mut self, s: &str) {
        if is_digits(s) {
            return self.push(s);
        }
        match font::only_char(s).and_then(font::bold_plain) {
            Some(p) if p.is_ascii_digit() => self.font_letter(r"\mathbf{", p),
            _ => self.text(s, false, false),
        }
    }

    /// `{node}`, without a second pair for a group the source wrote.
    fn braced(&mut self, node: &Node) {
        self.out.push('{');
        match node {
            Node::Group { inner } => self.node(inner),
            other => self.node(other),
        }
        self.out.push('}');
    }

    /// The base of a prime or script.
    fn base(&mut self, node: &Node, applying: bool) {
        self.applying = applying;
        self.scripted = true;
        if needs_braces(node) {
            self.out.push('{');
            self.node(node);
            self.out.push('}');
        } else {
            self.node(node);
        }
    }

    fn scripts(&mut self, sub: Option<&Node>, sup: Option<&Node>) {
        self.subscript(sub);
        self.superscript(sup);
    }

    fn subscript(&mut self, sub: Option<&Node>) {
        if let Some(sub) = sub {
            self.out.push('_');
            self.braced(sub);
        }
    }

    fn superscript(&mut self, sup: Option<&Node>) {
        if let Some(sup) = sup {
            self.out.push('^');
            self.braced(sup);
        }
    }

    /// A product. Quoted text among terms keeps a word space on each side that has a
    /// neighbour, as in MathML, since TeX drops the spaces between terms.
    fn times(&mut self, items: &[Node]) {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                let names = i
                    .checked_sub(1)
                    .and_then(|j| items.get(j))
                    .is_some_and(is_mathrm_name);
                // Two upright names are two Ord atoms, which TeX sets with no space.
                self.push(if names && is_mathrm_name(item) {
                    r"\,"
                } else {
                    " "
                });
            }
            match item {
                Node::Text(s) => {
                    let after = items.get(i + 1).is_some_and(|next| !is_suffix(next));
                    self.text(s, i > 0 && !is_suffix(item), after);
                }
                Node::StyledText { face, text } => {
                    let after = items.get(i + 1).is_some_and(|next| !is_suffix(next));
                    self.styled(*face, text, i > 0 && !is_suffix(item), after);
                }
                _ => self.node(item),
            }
        }
    }

    /// A run of terms: relations spaced, and punctuation against what it follows.
    fn seq(&mut self, items: &[Node]) {
        for (i, item) in items.iter().enumerate() {
            if i > 0 && !matches!(item, Node::Punct(_)) {
                self.out.push(' ');
            }
            self.node(item);
        }
    }

    fn punct(&mut self, c: char) {
        match c {
            ',' | ';' | '.' => self.out.push(c),
            // The parser makes no other mark.
            other => self.text(other.encode_utf8(&mut [0; 4]), false, false),
        }
    }

    fn fence(&mut self, open: char, close: char, items: &[Node], seps: &[char], scripted: bool) {
        let sized = items.iter().any(is_tall);
        if sized {
            self.push(r"\mathopen{}\left");
        }
        let left = delimiter(open, true, sized);
        self.push(left);
        if left.ends_with(|c: char| c.is_ascii_alphabetic()) {
            self.out.push(' ');
        }
        for (i, item) in items.iter().enumerate() {
            self.node(item);
            match seps.get(i) {
                Some(sep) => {
                    self.punct(*sep);
                    self.out.push(' ');
                }
                // The parser gives every item but the last a separator. Should it ever
                // not, a space still keeps two items from joining into one command.
                None if i + 1 < items.len() => self.out.push(' '),
                None => {}
            }
        }
        if sized {
            self.push(r"\right");
        }
        self.push(delimiter(close, false, sized));
        if sized && !scripted {
            self.push(r"\mathclose{}");
        }
    }

    /// A span with a bracket on one side or both: always sized, a missing side the null
    /// delimiter.
    fn delimited(&mut self, open: Option<char>, close: Option<char>, inner: &Node, scripted: bool) {
        self.push(r"\mathopen{}\left");
        let left = open.map_or(".", |c| delimiter(c, true, true));
        self.push(left);
        if left.ends_with(|c: char| c.is_ascii_alphabetic()) {
            self.out.push(' ');
        }
        self.node(inner);
        self.push(r"\right");
        self.push(close.map_or(".", |c| delimiter(c, false, true)));
        if !scripted {
            self.push(r"\mathclose{}");
        }
    }

    /// The cells of a grid, `&` between and a line break between rows.
    fn rows(&mut self, rows: &[alloc::vec::Vec<Node>]) {
        for (r, row) in rows.iter().enumerate() {
            if r > 0 {
                self.line_break();
            }
            for (i, cell) in row.iter().enumerate() {
                if i > 0 {
                    self.push(" & ");
                }
                let start = self.out.len();
                self.node(cell);
                if i == 0 && r > 0 {
                    self.guard_break(start);
                }
            }
        }
    }

    /// `cases`: an `array` of left-aligned columns, one per cell of the longest row.
    fn cases(&mut self, rows: &[alloc::vec::Vec<Node>]) {
        self.push(r"\begin{array}{@{}");
        for _ in 0..rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1) {
            self.out.push('l');
        }
        self.push(r"@{}} ");
        self.rows(rows);
        self.push(r" \end{array}");
    }

    /// A grid. `col` and `matrix` sit in parentheses, sized as a fence's, as in the
    /// layout; `row` and `pile` have none, and a fence round them gives theirs.
    fn stack(&mut self, kind: StackKind, rows: &[alloc::vec::Vec<Node>], scripted: bool) {
        if kind == StackKind::Cases {
            return self.cases(rows);
        }
        let parens = matches!(kind, StackKind::Col | StackKind::Matrix);
        if parens {
            self.push(r"\mathopen{}\left(");
        }
        self.push(r"\begin{matrix} ");
        self.rows(rows);
        self.push(r" \end{matrix}");
        if parens {
            self.push(r"\right)");
            if !scripted {
                self.push(r"\mathclose{}");
            }
        }
    }

    fn node(&mut self, node: &Node) {
        let applying = core::mem::take(&mut self.applying);
        let scripted = core::mem::take(&mut self.scripted);
        match node {
            Node::Ident(s) => self.ident(s, applying),
            Node::Number(s) => self.number(s),
            Node::Text(s) => self.text(s, false, false),
            Node::StyledText { face, text } => self.styled(*face, text, false, false),
            Node::Symbol(s) => self.symbol(*s),
            Node::Factorial(base) => {
                self.base(base, applying);
                self.out.push('!');
            }
            Node::Prime { base, count } => {
                self.base(base, applying);
                for _ in 0..*count {
                    self.out.push('\'');
                }
            }
            Node::Script { base, sub, sup } => {
                self.base(base, applying);
                if matches!(**base, Node::Prime { .. }) {
                    // TeX's `'` takes a `^` straight after it into its own superscript,
                    // but not one after a subscript: `p'^{2}_{x}`, not `p'_{x}^{2}`.
                    self.superscript(sup.as_deref());
                    self.subscript(sub.as_deref());
                } else {
                    self.scripts(sub.as_deref(), sup.as_deref());
                }
            }
            Node::Apply { func, args } => {
                self.applying = true;
                self.node(func);
                if !matches!(**args, Node::Fence { .. }) {
                    self.out.push(' ');
                }
                // `f(…)^2` scripts the application, which ends on its argument's fence.
                self.scripted = scripted;
                self.node(args);
            }
            Node::OpApply { op, arg } => {
                self.node(op);
                if !matches!(**arg, Node::Fence { .. }) {
                    self.out.push(' ');
                }
                self.node(arg);
            }
            Node::Times(items) => self.times(items),
            Node::Delimited { open, close, inner } => {
                self.delimited(*open, *close, inner, scripted);
            }
            Node::Infix { op, left, right } => {
                self.node(left);
                self.out.push(' ');
                self.symbol(*op);
                self.out.push(' ');
                self.node(right);
            }
            Node::Unary { op, arg } => {
                if core::mem::take(&mut self.unary_first) {
                    self.out.push('{');
                    self.symbol(*op);
                    self.out.push('}');
                } else {
                    self.spaced_symbol(*op);
                }
                self.node(arg);
            }
            Node::Frac { num, den } => {
                self.push(r"\frac");
                self.braced(num);
                self.braced(den);
            }
            Node::Fence {
                open,
                close,
                items,
                seps,
            } => self.fence(*open, *close, items, seps, scripted),
            Node::Group { inner } => {
                self.out.push('{');
                self.node(inner);
                self.out.push('}');
            }
            Node::Sqrt(inner) => {
                self.push(r"\sqrt");
                self.braced(inner);
            }
            Node::Accent { accent, base } => {
                // amsmath's accents halt with `\macc@kerna` undefined when one's
                // argument holds two accents or more, at any depth; TeX's primitive
                // accent is not wrapped, so it takes them.
                let primitive = accents_in(base) >= 2;
                self.push(match primitive_accent(*accent) {
                    Some(tex) if primitive => tex,
                    _ => accent.latex(),
                });
                self.braced(base);
            }
            Node::BigOp { op, lower, upper } => {
                self.push(op.latex());
                self.scripts(lower.as_deref(), upper.as_deref());
            }
            Node::Stack { kind, rows } => self.stack(*kind, rows, scripted),
            Node::Seq(items) => self.seq(items),
            Node::Punct(c) => self.punct(*c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_control_character_is_a_space() {
        let controls: String = ('\u{0}'..='\u{1f}').chain('\u{7f}'..='\u{9f}').collect();
        let mut out = String::new();
        text(&controls, &mut out);
        assert_eq!(out, " ".repeat(controls.chars().count()));
    }

    #[test]
    fn specials_print_themselves() {
        let mut out = String::new();
        text(r"\{}$&#_%^~a é", &mut out);
        assert_eq!(
            out,
            r"\textbackslash{}\{\}\$\&\#\textunderscore{}\%\textasciicircum{}\textasciitilde{}a é"
        );
        out.clear();
        text("<>|'`---", &mut out);
        assert_eq!(
            out,
            r"\textless{}\textgreater{}\textbar{}\textquotesingle{}\textasciigrave{}-{}-{}-"
        );
    }

    #[test]
    fn outside_ascii_is_maths_latin1_or_a_question_mark() {
        let mut out = String::new();
        text("∈ϕ⋅ ÿ × ÷ 😀\u{2028}", &mut out);
        assert_eq!(
            out,
            r"\ensuremath{\in}\ensuremath{\varphi}\ensuremath{\cdot} ÿ \ensuremath{\times} ? ??"
        );
        for c in ['«', '»', 'Ð', 'Þ', 'ð', 'þ', '\u{ad}', '©'] {
            assert!(!is_latin1_text(c), "{c}");
        }
    }

    fn latex_of(src: &str) -> String {
        let defs = crate::Defs::compile(
            &[],
            &[(figure_base::Origin(1), "function f V")],
            &figure_base::Limits::default(),
        )
        .unwrap()
        .value;
        crate::parse(
            &defs,
            src,
            crate::Style::Inline,
            &figure_base::Limits::default(),
        )
        .unwrap()
        .value
        .to_latex(&LatexOptions::default())
    }

    /// A script on an application rises with the fence that ends it.
    #[test]
    fn scripts_rise_with_an_applied_fence() {
        for (src, want) in [
            ("f((a)/(b))^2", r"f\mathopen{}\left(\frac{a}{b}\right)^{2}"),
            ("f((a)/(b))'", r"f\mathopen{}\left(\frac{a}{b}\right)'"),
            ("V((a)/(b))_j", r"V\mathopen{}\left(\frac{a}{b}\right)_{j}"),
            (
                "sin((a)/(b))^2",
                r"\sin\mathopen{}\left(\frac{a}{b}\right)^{2}",
            ),
            (
                "f(col(a, b))^2",
                r"f\mathopen{}\left(\mathopen{}\left(\begin{matrix} a \\ b \end{matrix}\right)\mathclose{}\right)^{2}",
            ),
            (
                "f((a)/(b))'^2_i",
                r"f\mathopen{}\left(\frac{a}{b}\right)'^{2}_{i}",
            ),
            (
                "del_1 F((a)/(b))^2",
                r"\partial_{1} F\mathopen{}\left(\frac{a}{b}\right)^{2}",
            ),
            // A braced base keeps its `\mathclose{}` inside the group, which the
            // script, outside it, does not see.
            (
                "tilde((a)/(b))^2",
                r"\tilde{\mathopen{}\left(\frac{a}{b}\right)\mathclose{}}^{2}",
            ),
            // Not scripted: the fence keeps its `\mathclose{}`.
            (
                "f((a)/(b)) x",
                r"f\mathopen{}\left(\frac{a}{b}\right)\mathclose{} x",
            ),
        ] {
            assert_eq!(latex_of(src), want, "{src}");
        }
    }

    /// Every accent in the symbol table has a primitive form.
    #[test]
    fn every_accent_has_a_primitive_form() {
        let accents = crate::symbols::spellings()
            .into_iter()
            .filter_map(|n| symbol(&n))
            .filter(|s| s.class() == SymClass::Accent)
            .collect::<alloc::vec::Vec<_>>();
        assert_eq!(accents.len(), 5);
        for a in accents {
            assert!(primitive_accent(a).is_some(), "{}", a.name());
        }
    }

    /// Two accents in an argument, at any depth and a lone one among them, make the
    /// outer accent primitive; one does not.
    #[test]
    fn accents_over_two_accents_are_primitive() {
        for (src, want) in [
            ("hat (dot x)", r"\hat{(\dot{x})}"),
            (
                "hat (dot x dot y)",
                r#"\mathaccent"705E{(\dot{x} \dot{y})}"#,
            ),
            ("hat hat hat x", r#"\mathaccent"705E{\hat{\hat{x}}}"#),
            ("vec (tilde x)^(dot y)", r"\vec{(\tilde{x})}^{\dot{y}}"),
            (
                "vec ((tilde x)^(dot y))",
                r#"\mathaccent"017E{((\tilde{x})^{\dot{y}})}"#,
            ),
        ] {
            assert_eq!(latex_of(src), want, "{src}");
        }
        // The parser makes no lone accent, but the writer would count one.
        let (tilde, dot) = (symbol("tilde").unwrap(), symbol("dot").unwrap());
        let mut w = Writer::default();
        w.node(&Node::Accent {
            accent: symbol("bar").unwrap(),
            base: alloc::boxed::Box::new(Node::Times(alloc::vec![
                Node::Symbol(tilde),
                Node::Symbol(dot),
            ])),
        });
        assert!(w.out.starts_with(r#"\mathaccent"7016{"#), "{}", w.out);
    }

    /// Should a fence ever have fewer separators than gaps, its items still part.
    #[test]
    fn fence_items_without_separators_stay_apart() {
        let in_ = symbol("in").unwrap();
        let mut w = Writer::default();
        w.node(&Node::Fence {
            open: '(',
            close: ')',
            items: alloc::vec![Node::Symbol(in_), Node::Ident("put".into())],
            seps: alloc::vec![],
        });
        assert_eq!(w.out, r"(\in \mathrm{put})");
        let mut w = Writer::default();
        w.node(&Node::Fence {
            open: '|',
            close: '|',
            items: alloc::vec![Node::Symbol(in_), Node::Ident("x".into())],
            seps: alloc::vec![],
        });
        assert_eq!(w.out, r"\lvert \in x\rvert");
    }

    #[test]
    fn unchecked_names_and_numbers_are_text() {
        let mut w = Writer::default();
        w.node(&Node::Ident(r"\input".into()));
        w.node(&Node::Number("1}".into()));
        w.node(&Node::Punct('#'));
        assert_eq!(w.out, r"\text{\textbackslash{}input}\text{1\}}\text{\#}");
    }
}
