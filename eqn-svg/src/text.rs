//! Unicode linear text (outline section 3): a prettified source, never less clear than
//! the source. Spacing comes from the tree. Where a reading is in doubt, the source's
//! grouping stays.
//!
//! Spaces go around relations and `+ - * @`, except inside anything printed as a group:
//! parentheses that were dropped, a root or a script. There the text stays tight, as in
//! `√(x+1)`, and `,` and `;` lose their space too. The exception is straight after a
//! script with nothing to close it: `√(x^q + 1)` is not x to the q+1.

use crate::ast::{Expr, Node, Row, StackKind, TextFace};
use crate::rows::{anchored, split};
use crate::symbols::{Sym, SymClass, is_upright_fn};
use alloc::string::String;
use alloc::vec::Vec;

/// The indent of a row with nothing to align to, in characters, and the least column
/// after a first row that stands alone. The layout keeps the same floor in em,
/// layout/rows.rs's `INDENT`, so the two writers align alike.
const INDENT: usize = 2;
/// A left side wider than this is not aligned to, so that padding, repeated on every
/// row, cannot grow as the square of the source.
const MAX_COLUMN: usize = 1024;

impl Expr {
    /// The expression as Unicode text: one line per row, padded with spaces so that
    /// marks align. It is also the accessible name [`render_svg`](crate::render_svg)
    /// gives a figure. Quoted text is carried as written, so a caller that shows the result
    /// on a terminal passes it through [`terminal::document`](crate::terminal::document).
    ///
    /// It cannot fail and applies no limit: the tree was bounded when it was parsed, and
    /// the result is at most about 8 bytes per charged token plus one per byte of names,
    /// numbers and text (`docs/notes/limits.md`). No code can fire.
    ///
    /// # Example
    ///
    /// ```
    /// use eqn_svg::{parse, Defs, Limits, Style};
    ///
    /// let expr = parse(&Defs::empty(), "alpha^2 <= beta", Style::Inline, &Limits::default())
    ///     .unwrap()
    ///     .value;
    /// assert_eq!(expr.to_text(), "α² ≤ β");
    /// ```
    pub fn to_text(&self) -> String {
        match self.rows.as_slice() {
            [row] => {
                let mut w = Writer {
                    lead: row.continuation,
                    ..Writer::default()
                };
                w.node(&row.node, false);
                w.out
            }
            rows => lines(rows),
        }
    }
}

fn render(node: &Node, tight: bool) -> String {
    let mut w = Writer::default();
    w.node(node, tight);
    w.out
}

/// A row's items, as far as they go.
fn cell(items: &[Node], lead: bool) -> String {
    let mut w = Writer {
        lead,
        ..Writer::default()
    };
    w.seq(items, false);
    w.out
}

fn lines(rows: &[Row]) -> String {
    let cells: Vec<_> = rows
        .iter()
        .map(|row| {
            let (left, right) = split(row)?;
            // With no left side, the row's opening sign is on the right.
            let right = cell(right, row.continuation && left.is_empty());
            let left = cell(left, row.continuation);
            Some((width(&left), left, right))
        })
        .collect();
    let widest = cells.iter().flatten().map(|c| c.0).max().unwrap_or(0);
    let mut column = if widest == 0 { 0 } else { widest + 1 };
    // A first row that stands alone: the rest sit under it, indented, as in (5.7).
    if rows.first().is_some_and(|r| r.mark.is_none()) {
        column = column.max(INDENT);
    }
    if column > MAX_COLUMN {
        column = INDENT;
    }

    let sits = anchored(rows);
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        match cells.get(i).and_then(Option::as_ref) {
            Some((wide, left, right)) => {
                let least = usize::from(*wide > 0);
                out.push_str(left);
                out.push_str(&" ".repeat(column.saturating_sub(*wide).max(least)));
                out.push_str(right);
            }
            None => {
                let at_anchor = sits.get(i).copied().unwrap_or(false);
                let indent = match i {
                    0 => 0,
                    // The relation and its space come before the right-hand side.
                    _ if at_anchor => column + 2,
                    _ if row.continuation => INDENT,
                    // A row with neither relation nor operator stands alone, as in (5.113).
                    _ => 0,
                };
                let mut w = Writer {
                    lead: row.continuation,
                    ..Writer::default()
                };
                w.node(&row.node, false);
                out.push_str(&" ".repeat(indent));
                out.push_str(&w.out);
            }
        }
    }
    out
}

/// Columns on the page: a combining mark takes none.
fn width(text: &str) -> usize {
    text.chars().filter(|c| !is_combining(*c)).count()
}

fn is_combining(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{20d0}'..='\u{20ff}')
}

fn is_phrase(node: &Node) -> bool {
    matches!(node, Node::Text(s) if s.contains(char::is_whitespace))
}

fn is_ordinary(s: Sym) -> bool {
    s.class() == SymClass::Ordinary
}

/// A span opened by `left` and closed by `right`: as self-delimiting as a fence.
fn is_closed_span(node: &Node) -> bool {
    matches!(
        node,
        Node::Delimited {
            open: Some(_),
            close: Some(_),
            ..
        }
    )
}

/// Whether `node` ends in a `left` span that reached over a whole row, because it holds a
/// `,`, `;` or `.` at its own level, which a span in a bracket cannot. Nothing followed
/// it, so written bare it reaches as far again; in parentheses it would reach one item.
/// A root or accent over such a span ends in it too.
fn ends_in_row_span(node: &Node) -> bool {
    match node {
        Node::Delimited {
            open: Some(_),
            close: None,
            inner,
        } => {
            let Node::Seq(items) = &**inner else {
                return false;
            };
            items.iter().any(|i| matches!(i, Node::Punct(_)))
        }
        Node::Sqrt(x) | Node::Accent { base: x, .. } => ends_in_row_span(x),
        _ => false,
    }
}

/// Whether `node` reads as a unit in `/` without parentheses.
fn is_atomic(node: &Node) -> bool {
    match node {
        Node::Ident(_) | Node::Number(_) | Node::Fence { .. } | Node::Stack { .. } => true,
        _ if is_closed_span(node) => true,
        Node::Text(_) => !is_phrase(node),
        Node::StyledText { .. } => true,
        Node::Symbol(s) => is_ordinary(*s),
        Node::Prime { base, .. } | Node::Script { base, .. } | Node::Accent { base, .. } => {
            is_atomic(base)
        }
        Node::Apply { func, args } => {
            matches!(**args, Node::Fence { .. }) && !matches!(**func, Node::OpApply { .. })
        }
        _ => false,
    }
}

/// Whether a root can do without parentheses. `√x²` could be read either way, so a
/// script keeps them.
///
/// An open span that reached over its row goes bare; one from inside a bracket keeps the
/// parentheses, which bound its reach as the bracket did.
fn is_radicand(node: &Node) -> bool {
    match node {
        Node::Ident(_) | Node::Number(_) | Node::Fence { .. } => true,
        _ if is_closed_span(node) || ends_in_row_span(node) => true,
        Node::Text(_) => !is_phrase(node),
        Node::StyledText { .. } => true,
        Node::Symbol(s) => is_ordinary(*s),
        Node::Prime { base, .. } | Node::Accent { base, .. } => is_radicand(base),
        _ => false,
    }
}

fn is_bare_apply(node: &Node) -> bool {
    matches!(node, Node::Apply { args, .. } if !matches!(**args, Node::Fence { .. }))
}

fn is_upright_apply(node: &Node) -> bool {
    fn upright(node: &Node) -> bool {
        match node {
            Node::Ident(name) => is_upright_fn(name),
            Node::Prime { base, .. } | Node::Script { base, .. } => upright(base),
            _ => false,
        }
    }
    matches!(node, Node::Apply { func, .. } if upright(func))
}

/// Terms that keep a space on both sides in a product.
fn stands_apart(node: &Node) -> bool {
    match node {
        Node::Text(_)
        | Node::StyledText { .. }
        | Node::BigOp { .. }
        | Node::Frac { .. }
        | Node::Stack { .. }
        | Node::Infix { .. } => true,
        _ if is_closed_span(node) => true,
        // `|a||b|` and `a|b|c` do not show which bar opens.
        Node::Fence { open, .. } => matches!(open, '|' | '‖'),
        Node::Symbol(s) => !is_ordinary(*s),
        Node::Prime { base, .. } | Node::Script { base, .. } => stands_apart(base),
        _ => false,
    }
}

/// `pᵢ d qⁱ` is not `pᵢd qⁱ`: a differential opens a new factor.
fn is_differential(node: &Node) -> bool {
    matches!(node, Node::Ident(name) if name == "d")
}

/// An operator's term, with or without the argument list that applies it.
fn is_operated(node: &Node) -> bool {
    match node {
        Node::OpApply { .. } => true,
        Node::Apply { func, .. } => matches!(**func, Node::OpApply { .. }),
        _ => false,
    }
}

/// Quoted text that begins with a hyphen, as in `-part`, goes on from the term before it.
/// Italic and bold text keep the rule; `mono` text has no word space to drop.
pub(crate) fn is_suffix(node: &Node) -> bool {
    match node {
        Node::Text(s) => s.starts_with('-'),
        Node::StyledText { face, text } => *face != TextFace::Mono && text.starts_with('-'),
        _ => false,
    }
}

fn space_before(node: &Node) -> bool {
    stands_apart(node) || is_operated(node) || is_upright_apply(node) || is_differential(node)
}

/// `cos θ x` and `√x y` are not `cos θx` and `√xy`.
fn space_after(node: &Node) -> bool {
    stands_apart(node)
        || is_bare_apply(node)
        || matches!(node, Node::Sqrt(inner) if is_radicand(inner))
}

/// Whether two characters side by side would read as one name or number. A digit then
/// a letter would not: the source itself writes `2m`.
fn runs_together(before: Option<char>, after: Option<char>) -> bool {
    match (before, after) {
        (Some(a), Some(b)) => {
            a.is_ascii_alphanumeric()
                && b.is_ascii_alphanumeric()
                && !(a.is_ascii_digit() && b.is_ascii_alphabetic())
        }
        _ => false,
    }
}

/// `count` primes, in as few characters as there are for it.
pub(crate) fn primes(count: u8) -> String {
    match count {
        2 => "″".into(),
        3 => "‴".into(),
        _ => "′".repeat(count.into()),
    }
}

fn combining_mark(accent: Sym) -> Option<char> {
    match accent.name() {
        "tilde" => Some('\u{303}'),
        "dot" => Some('\u{307}'),
        "bar" => Some('\u{304}'),
        "hat" => Some('\u{302}'),
        "vec" => Some('\u{20d7}'),
        _ => None,
    }
}

fn raised(c: char) -> Option<char> {
    Some(match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        '+' => '⁺',
        '−' => '⁻',
        '=' => '⁼',
        '(' => '⁽',
        ')' => '⁾',
        'a' => 'ᵃ',
        'b' => 'ᵇ',
        'c' => 'ᶜ',
        'd' => 'ᵈ',
        'e' => 'ᵉ',
        'f' => 'ᶠ',
        'g' => 'ᵍ',
        'h' => 'ʰ',
        'i' => 'ⁱ',
        'j' => 'ʲ',
        'k' => 'ᵏ',
        'l' => 'ˡ',
        'm' => 'ᵐ',
        'n' => 'ⁿ',
        'o' => 'ᵒ',
        'p' => 'ᵖ',
        'r' => 'ʳ',
        's' => 'ˢ',
        't' => 'ᵗ',
        'u' => 'ᵘ',
        'v' => 'ᵛ',
        'w' => 'ʷ',
        'x' => 'ˣ',
        'y' => 'ʸ',
        'z' => 'ᶻ',
        'A' => 'ᴬ',
        'B' => 'ᴮ',
        'D' => 'ᴰ',
        'E' => 'ᴱ',
        'G' => 'ᴳ',
        'H' => 'ᴴ',
        'I' => 'ᴵ',
        'J' => 'ᴶ',
        'K' => 'ᴷ',
        'L' => 'ᴸ',
        'M' => 'ᴹ',
        'N' => 'ᴺ',
        'O' => 'ᴼ',
        'P' => 'ᴾ',
        'R' => 'ᴿ',
        'T' => 'ᵀ',
        'U' => 'ᵁ',
        'V' => 'ⱽ',
        'W' => 'ᵂ',
        'β' => 'ᵝ',
        'γ' => 'ᵞ',
        'δ' => 'ᵟ',
        'θ' => 'ᶿ',
        'φ' => 'ᵠ',
        'χ' => 'ᵡ',
        _ => return None,
    })
}

fn lowered(c: char) -> Option<char> {
    Some(match c {
        '0' => '₀',
        '1' => '₁',
        '2' => '₂',
        '3' => '₃',
        '4' => '₄',
        '5' => '₅',
        '6' => '₆',
        '7' => '₇',
        '8' => '₈',
        '9' => '₉',
        '+' => '₊',
        '−' => '₋',
        '=' => '₌',
        '(' => '₍',
        ')' => '₎',
        'a' => 'ₐ',
        'e' => 'ₑ',
        'h' => 'ₕ',
        'i' => 'ᵢ',
        'j' => 'ⱼ',
        'k' => 'ₖ',
        'l' => 'ₗ',
        'm' => 'ₘ',
        'n' => 'ₙ',
        'o' => 'ₒ',
        'p' => 'ₚ',
        'r' => 'ᵣ',
        's' => 'ₛ',
        't' => 'ₜ',
        'u' => 'ᵤ',
        'v' => 'ᵥ',
        'x' => 'ₓ',
        'β' => 'ᵦ',
        'γ' => 'ᵧ',
        'ρ' => 'ᵨ',
        'φ' => 'ᵩ',
        'χ' => 'ᵪ',
        _ => return None,
    })
}

/// `text` in script code points, if every character has one.
fn script_form(text: &str, mark: char) -> Option<String> {
    let map = if mark == '^' { raised } else { lowered };
    if text.is_empty() {
        return None;
    }
    text.chars().map(map).collect()
}

#[derive(Default)]
struct Writer {
    out: String,
    /// Where the last script with nothing to close it ended, as in `C_H`: what comes
    /// straight after one would read as part of it.
    open_end: Option<usize>,
    /// Where the last `!` of a factorial ended.
    bang: Option<usize>,
    /// The next `Unary` is a continuation's operator, and so binary to the row before.
    lead: bool,
}

impl Writer {
    fn at_open_script(&self) -> bool {
        self.open_end == Some(self.out.len())
    }

    /// A built fraction written as `frac(…)`, which no neighbour can take apart.
    fn frac_call(&mut self, node: &Node) {
        self.out.push_str("frac(");
        self.node(node, true);
        self.out.push(')');
    }

    /// Write `item` after what is there, parted by a space if `apart`, or if the two
    /// would otherwise run together. Where `argument` is set, `item` is what a function
    /// or an operator takes, and a built fraction is written `frac(…)`: `sin x/3` reads
    /// back as `(sin x)/3`.
    fn adjoin(&mut self, item: &Node, tight: bool, apart: bool, argument: bool) {
        let apart = apart || self.at_open_script();
        let before = self.out.chars().next_back();
        let start = self.out.len();
        if argument && matches!(item, Node::Frac { .. }) {
            self.frac_call(item);
        } else {
            self.node(item, tight);
        }
        let after = self.out.get(start..).and_then(|s| s.chars().next());
        if apart || runs_together(before, after) {
            self.out.insert(start, ' ');
            self.open_end = self.open_end.map(|end| end + 1);
            self.bang = self.bang.map(|end| end + 1);
        }
    }

    fn glyph(&mut self, s: Sym) {
        // `!` straight before `=` reads back as `!=`, which is `≠`.
        if self.bang == Some(self.out.len()) && s.glyph() == '=' {
            self.out.push(' ');
        }
        self.out.push(s.glyph());
    }

    fn spaced_glyph(&mut self, s: Sym, tight: bool) {
        let tight = tight || s.name() == "//";
        if tight && !self.at_open_script() {
            self.glyph(s);
        } else {
            self.out.push(' ');
            self.glyph(s);
            self.out.push(' ');
        }
    }

    fn separator(&mut self, c: char, tight: bool, more: bool) {
        let tight = tight && !self.at_open_script();
        self.out.push(c);
        if more && !tight {
            self.out.push(' ');
        }
    }

    fn parens(&mut self, inner: &Node) {
        self.out.push('(');
        self.node(inner, true);
        self.out.push(')');
    }

    /// The base of a prime or script. `√x²` would take the script under the root.
    fn base(&mut self, node: &Node, tight: bool) {
        if is_phrase(node) || matches!(node, Node::Sqrt(_)) {
            self.parens(node);
        } else {
            self.node(node, tight);
        }
    }

    fn fraction_part(&mut self, node: &Node, tight: bool) {
        match node {
            // `x^q/2` would take the 2 into the script, which `(x^q)/2` does not.
            Node::Group { inner } if is_atomic(inner) => {
                let start = self.out.len();
                self.node(inner, tight);
                if self.at_open_script() {
                    self.out.insert(start, '(');
                    self.out.push(')');
                }
            }
            Node::Group { inner } => self.parens(inner),
            _ if is_phrase(node) => self.parens(node),
            _ => self.node(node, tight),
        }
    }

    /// A script of `mark`, or `plain` to keep the mark whatever the characters.
    fn script(&mut self, mark: char, node: &Node, plain: bool) {
        let (inner, grouped) = match node {
            Node::Group { inner } => (&**inner, true),
            other => (other, false),
        };
        let frac = matches!(inner, Node::Frac { .. }) && !grouped;
        // Faced text is one operand, as `frac(…)` is, whatever spaces it is written with.
        let faced = matches!(inner, Node::StyledText { .. }) && !grouped;
        let body = if frac {
            ["frac(", &render(inner, true), ")"].concat()
        } else {
            render(inner, true)
        };
        if !plain
            && !frac
            && !faced
            && let Some(form) = script_form(&body, mark)
        {
            self.out.push_str(&form);
            return;
        }
        self.out.push(mark);
        // A span written as the operand reaches as it did: a closed one to its `right`,
        // an open one to the end of the script's context, where it was read.
        let span =
            matches!(inner, Node::Delimited { open: Some(_), .. }) || ends_in_row_span(inner);
        let one = span || frac || faced;
        if grouped || body.is_empty() || (body.contains(char::is_whitespace) && !one) {
            self.out.push('(');
            self.out.push_str(&body);
            self.out.push(')');
        } else {
            self.out.push_str(&body);
            self.open_end = Some(self.out.len());
        }
    }

    /// `x_q²` would read as a script within a script, so an open subscript keeps `^`.
    fn scripts(&mut self, sub: Option<&Node>, sup: Option<&Node>) {
        if let Some(sub) = sub {
            self.script('_', sub, false);
        }
        if let Some(sup) = sup {
            self.script('^', sup, self.at_open_script());
        }
    }

    fn accent(&mut self, accent: Sym, base: &Node, tight: bool) {
        let text = match base {
            Node::Frac { .. } => ["frac(", &render(base, true), ")"].concat(),
            _ => render(base, tight),
        };
        let one_glyph = width(&text) == 1;
        match combining_mark(accent).filter(|_| one_glyph) {
            Some(mark) => {
                self.out.push_str(&text);
                self.out.push(mark);
            }
            None => {
                self.out.push_str(accent.name());
                if !matches!(base, Node::Fence { .. }) {
                    self.out.push(' ');
                }
                self.out.push_str(&text);
            }
        }
    }

    fn stack(&mut self, kind: StackKind, rows: &[Vec<Node>], tight: bool) {
        self.out.push_str(kind.name());
        self.out.push('(');
        let bracketed = matches!(kind, StackKind::Matrix | StackKind::Cases);
        for (r, row) in rows.iter().enumerate() {
            if r > 0 {
                self.separator(',', tight, true);
            }
            if bracketed {
                self.out.push('(');
            }
            for (i, item) in row.iter().enumerate() {
                if i > 0 {
                    self.separator(',', tight, true);
                }
                self.node(item, tight);
            }
            if bracketed {
                self.out.push(')');
            }
        }
        self.out.push(')');
    }

    /// `left B … right B'` as written, without the word of a missing side.
    fn delimited(&mut self, open: Option<char>, close: Option<char>, inner: &Node, tight: bool) {
        if let Some(open) = open {
            self.out.push_str("left ");
            self.out.push(open);
            self.out.push(' ');
        }
        self.node(inner, tight);
        if let Some(close) = close {
            self.out.push_str(" right ");
            self.out.push(close);
        }
    }

    fn seq(&mut self, items: &[Node], tight: bool) {
        for (i, item) in items.iter().enumerate() {
            let more = i + 1 < items.len();
            match item {
                Node::Symbol(s) if s.class() == SymClass::Relation => {
                    let spaced = !tight || self.at_open_script();
                    if spaced && i > 0 {
                        self.out.push(' ');
                    }
                    self.glyph(*s);
                    if spaced && more {
                        self.out.push(' ');
                    }
                }
                Node::Punct(c) => self.separator(*c, tight, more),
                _ => self.node(item, tight),
            }
        }
    }

    fn node(&mut self, node: &Node, tight: bool) {
        let lead = core::mem::take(&mut self.lead);
        match node {
            Node::Ident(s) | Node::Number(s) | Node::Text(s) => self.out.push_str(s),
            Node::StyledText { face, text } => {
                self.out.push_str(face.word());
                self.out.push_str(" \"");
                self.out.push_str(text);
                self.out.push('"');
            }
            Node::Symbol(s) => self.glyph(*s),
            Node::Factorial(base) => {
                self.base(base, tight);
                self.out.push('!');
                self.bang = Some(self.out.len());
            }
            Node::Prime { base, count } => {
                self.base(base, tight);
                self.out.push_str(&primes(*count));
            }
            Node::Script { base, sub, sup } => {
                self.base(base, tight);
                self.scripts(sub.as_deref(), sup.as_deref());
            }
            Node::Apply { func, args } => {
                self.node(func, tight);
                if matches!(**args, Node::Fence { .. }) {
                    self.node(args, tight);
                } else {
                    self.adjoin(args, tight, true, true);
                }
            }
            Node::OpApply { op, arg } => {
                self.node(op, tight);
                self.adjoin(arg, tight, false, true);
            }
            Node::Times(items) => {
                let mut before: Option<&Node> = None;
                for item in items {
                    match before {
                        Some(prev) => {
                            let space =
                                !is_suffix(item) && (space_after(prev) || space_before(item));
                            self.adjoin(item, tight, space, false);
                        }
                        None => self.node(item, tight),
                    }
                    before = Some(item);
                }
            }
            Node::Infix { op, left, right } => {
                self.lead = lead;
                self.node(left, tight);
                self.spaced_glyph(*op, tight);
                // `//` is written `/`, so `c//frac(a/b)` would read back as
                // `(c/a)/b`: a fraction after it is written `frac(…)`.
                if op.name() == "//" && matches!(**right, Node::Frac { .. }) {
                    self.frac_call(right);
                } else {
                    self.node(right, tight);
                }
            }
            Node::Unary { op, arg } => {
                self.glyph(*op);
                if lead {
                    self.out.push(' ');
                }
                self.node(arg, tight);
            }
            Node::Frac { num, den } => {
                self.fraction_part(num, tight);
                self.out.push('/');
                // `a/x/3` is `(a/x)/3`: a fraction below is written `frac(…)`.
                if matches!(**den, Node::Frac { .. }) {
                    self.frac_call(den);
                } else {
                    self.fraction_part(den, tight);
                }
            }
            Node::Fence {
                open,
                close,
                items,
                seps,
            } => {
                self.out.push(*open);
                for (i, item) in items.iter().enumerate() {
                    self.node(item, tight);
                    if let Some(sep) = seps.get(i) {
                        self.separator(*sep, tight, true);
                    }
                }
                self.out.push(*close);
            }
            Node::Delimited { open, close, inner } => self.delimited(*open, *close, inner, tight),
            Node::Group { inner } => self.parens(inner),
            Node::Sqrt(inner) => {
                self.out.push('√');
                if is_radicand(inner) {
                    self.node(inner, true);
                } else {
                    self.parens(inner);
                }
            }
            Node::Accent { accent, base } => self.accent(*accent, base, tight),
            Node::BigOp { op, lower, upper } => {
                self.out.push(op.glyph());
                self.scripts(lower.as_deref(), upper.as_deref());
            }
            Node::Stack { kind, rows } => self.stack(*kind, rows, tight),
            Node::Seq(items) => {
                self.lead = lead;
                self.seq(items, tight);
            }
            Node::Punct(c) => self.out.push(*c),
        }
    }
}
