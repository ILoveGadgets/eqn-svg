//! Presentation MathML.
//!
//! Every arm of `Writer::node` writes exactly one element, so that a parent which
//! counts its children, as `msub` and `mfrac` do, can trust what it gets.

use crate::ast::{Expr, Node, Row, StackKind, TextFace};
use crate::font;
use crate::parse::Style;
use crate::rows::{anchored, split};
use crate::symbols::{LargeOp, Sym, SymClass};
use crate::text::{is_suffix, primes};
use alloc::string::String;
use alloc::vec::Vec;
use figure_base::xml::escape_xml;

const NAMESPACE: &str = "http://www.w3.org/1998/Math/MathML";
const APPLICATION: &str = "<mo>&#x2061;</mo>";
const TIMES: &str = "<mo>&#x2062;</mo>";

impl Expr {
    /// The expression as Presentation MathML, in an `<math>` element in the MathML
    /// namespace. Rows make an `mtable` only in display. Inline they run on, and marks
    /// mean nothing. Text and names are XML-escaped.
    ///
    /// The characters XML 1.0 forbids are dropped, so that the result is well-formed:
    /// the C0 controls but tab, line feed and carriage return, and U+FFFE and U+FFFF.
    /// `x + "a\u{1b}[2Jb"` is `<mtext>a[2Jb</mtext>`. The other writers keep them:
    /// `to_text` writes them as they are, and `to_latex` as spaces.
    ///
    /// It cannot fail and applies no limit: the tree was bounded when it was parsed, and
    /// the result is at most about 64 bytes per charged token plus 7 per byte of names,
    /// numbers and text (`docs/notes/limits.md`). No code can fire.
    ///
    /// # Example
    ///
    /// ```
    /// use eqn_svg::{parse, Defs, Limits, Style};
    ///
    /// let expr = parse(&Defs::empty(), "x^2", Style::Inline, &Limits::default())
    ///     .unwrap()
    ///     .value;
    /// let mathml = expr.to_mathml(Style::Inline);
    /// assert!(mathml.starts_with("<math xmlns="));
    /// assert!(mathml.contains("<msup>"));
    /// ```
    pub fn to_mathml(&self, style: Style) -> String {
        let mut w = Writer::default();
        w.out.push_str("<math xmlns=\"");
        w.out.push_str(NAMESPACE);
        w.out.push('"');
        if style == Style::Display {
            w.out.push_str(" display=\"block\"");
        }
        w.out.push('>');
        match self.rows.as_slice() {
            [row] => w.row(row),
            rows if style == Style::Display => w.table(rows),
            rows => {
                w.open("mrow");
                for row in rows {
                    w.row(row);
                }
                w.close("mrow");
            }
        }
        w.out.push_str("</math>");
        w.out
    }
}

/// Whether `s` is set as an identifier. The ellipses and `star` are ordinary to the
/// parser, but they are marks, not letters, and the book sets them as `mo`.
fn is_letter(s: Sym) -> bool {
    s.class() == SymClass::Ordinary && !matches!(s.name(), "..." | "cdots" | "ddots" | "star")
}

/// Whether a term takes U+2062. What is visibly not a term does not.
fn is_ordinary(node: &Node) -> bool {
    match node {
        Node::BigOp { .. } | Node::Text(_) | Node::StyledText { .. } => false,
        Node::Symbol(s) => is_letter(*s),
        Node::Prime { base, .. } | Node::Script { base, .. } => is_ordinary(base),
        _ => true,
    }
}

/// Whether `left` is a name and `right` a parenthesised group. The tree cannot know
/// whether that is application or a product, so it writes neither mark (§5).
fn names_before_group(left: &Node, right: &Node) -> bool {
    let mut head = left;
    loop {
        match head {
            Node::Prime { base, .. } | Node::Script { base, .. } => head = base,
            Node::Accent { base, .. } => head = base,
            _ => break,
        }
    }
    let name = match head {
        Node::Ident(_) => true,
        // Greek and the bold and script letters; not `oo`, `nabla` or an operator.
        Node::Symbol(s) => is_letter(*s) && s.glyph().is_alphabetic(),
        _ => false,
    };
    name && matches!(right, Node::Fence { open: '(', .. })
}

/// Whether `outer` continues the chain of `inner`, so one `mrow` holds both.
fn same_level(inner: Sym, outer: Sym) -> bool {
    let additive = |s: Sym| matches!(s.name(), "+" | "-" | "+-");
    inner == outer || (additive(inner) && additive(outer))
}

#[derive(Default)]
struct Writer {
    out: String,
    /// The next `Unary` is a continuation's operator, and so binary to the row before.
    lead: bool,
    /// In a row of a display table, whose cells are compact: a big operator needs display
    /// style for its size, and `∑` and `∏` to keep their limits beneath (§6). Off inside a
    /// fraction or a script.
    spread: bool,
}

impl Writer {
    fn open(&mut self, name: &str) {
        self.out.push('<');
        self.out.push_str(name);
        self.out.push('>');
    }

    fn close(&mut self, name: &str) {
        self.out.push_str("</");
        self.out.push_str(name);
        self.out.push('>');
    }

    fn leaf(&mut self, name: &str, text: &str) {
        self.open(name);
        self.out.push_str(&escape_xml(text));
        self.close(name);
    }

    /// Quoted text among terms, with a word space on each side that has a neighbour.
    fn word(&mut self, text: &str, before: bool, after: bool) {
        self.open("mtext");
        if before {
            self.out.push_str("&#xA0;");
        }
        self.out.push_str(&escape_xml(text));
        if after {
            self.out.push_str("&#xA0;");
        }
        self.close("mtext");
    }

    /// A quoted text in a face. The face goes in `mathvariant`, the only styling the
    /// consumer's MathML filter lets through. `mono` text takes no word space; the others
    /// take one on each side that has a neighbour, as plain quoted text does.
    fn styled(&mut self, face: TextFace, text: &str, before: bool, after: bool) {
        let (variant, spaced) = match face {
            TextFace::Mono => ("monospace", false),
            TextFace::Italic => ("italic", true),
            TextFace::Bold => ("bold", true),
        };
        self.out.push_str("<mtext mathvariant=\"");
        self.out.push_str(variant);
        self.out.push_str("\">");
        if spaced && before {
            self.out.push_str("&#xA0;");
        }
        self.out.push_str(&escape_xml(text));
        if spaced && after {
            self.out.push_str("&#xA0;");
        }
        self.close("mtext");
    }

    /// An identifier, in the face `font` gives it.
    fn mi(&mut self, text: &str, variant: Option<&str>) {
        match variant {
            Some(v) => {
                self.out.push_str("<mi mathvariant=\"");
                self.out.push_str(v);
                self.out.push_str("\">");
                self.out.push_str(&escape_xml(text));
                self.close("mi");
            }
            None => self.leaf("mi", text),
        }
    }

    fn mo(&mut self, c: char) {
        self.leaf("mo", c.encode_utf8(&mut [0; 4]));
    }

    fn stretchy_mo(&mut self, c: char) {
        self.out.push_str("<mo fence=\"true\" stretchy=\"true\">");
        self.out.push_str(&escape_xml(c.encode_utf8(&mut [0; 4])));
        self.close("mo");
    }

    fn symbol(&mut self, s: Sym) {
        if is_letter(s) {
            self.mi(
                s.glyph().encode_utf8(&mut [0; 4]),
                font::symbol_mathvariant(s),
            );
        } else {
            self.mo(s.glyph());
        }
    }

    fn row(&mut self, row: &Row) {
        self.lead = row.continuation;
        self.node(&row.node);
    }

    fn table(&mut self, rows: &[Row]) {
        let columns = rows.iter().any(|r| split(r).is_some());
        let sits = anchored(rows);
        self.spread = true;
        self.out.push_str("<mtable columnalign=\"left\">");
        for (i, row) in rows.iter().enumerate() {
            self.open("mtr");
            if let Some((left, right)) = split(row) {
                self.lead = row.continuation;
                self.cell(left);
                self.cell(right);
            } else if sits.get(i).copied().unwrap_or(false) {
                self.out.push_str("<mtd/>");
                // The column starts at the relation, and a continuation sits past it.
                self.whole_cell(row, "<mtd><mspace width=\"1em\"/>");
            } else if columns {
                self.whole_cell(row, "<mtd columnspan=\"2\">");
            } else {
                self.whole_cell(row, "<mtd>");
            }
            self.close("mtr");
        }
        self.close("mtable");
        self.spread = false;
    }

    fn whole_cell(&mut self, row: &Row, tag: &str) {
        self.out.push_str(tag);
        self.row(row);
        self.close("mtd");
    }

    fn cell(&mut self, items: &[Node]) {
        if items.is_empty() {
            self.out.push_str("<mtd/>");
        } else {
            self.open("mtd");
            self.seq(items);
            self.close("mtd");
        }
    }

    fn seq(&mut self, items: &[Node]) {
        match items {
            [only] => self.node(only),
            _ => {
                self.open("mrow");
                for item in items {
                    self.node(item);
                }
                self.close("mrow");
            }
        }
    }

    /// The children of a chain of one level, without its `mrow`.
    fn chain(&mut self, op: Sym, left: &Node, right: &Node) {
        match left {
            Node::Infix {
                op: inner,
                left: l,
                right: r,
            } if same_level(*inner, op) => {
                self.chain(*inner, l, r);
            }
            _ => self.node(left),
        }
        self.mo(op.glyph());
        self.node(right);
    }

    /// `base` with up to two scripts, in the forms that take them: `sub`, `sup`, `both`.
    fn scripted(
        &mut self,
        names: [&str; 3],
        base: impl FnOnce(&mut Self),
        lower: Option<&Node>,
        upper: Option<&Node>,
    ) {
        let [sub, sup, both] = names;
        let name = match (lower, upper) {
            (Some(_), Some(_)) => both,
            (Some(_), None) => sub,
            (None, Some(_)) => sup,
            (None, None) => return base(self),
        };
        self.open(name);
        base(self);
        let spread = core::mem::take(&mut self.spread);
        for script in [lower, upper].into_iter().flatten() {
            self.node(script);
        }
        self.spread = spread;
        self.close(name);
    }

    /// Primes rise with the superscript and stack over the subscript, not before it.
    fn primed_script(&mut self, base: &Node, count: u8, sub: Option<&Node>, sup: Option<&Node>) {
        let name = if sub.is_some() { "msubsup" } else { "msup" };
        self.open(name);
        self.node(base);
        let spread = core::mem::take(&mut self.spread);
        if let Some(sub) = sub {
            self.node(sub);
        }
        match sup {
            Some(sup) => {
                self.open("mrow");
                self.leaf("mo", &primes(count));
                self.node(sup);
                self.close("mrow");
            }
            None => self.leaf("mo", &primes(count)),
        }
        self.spread = spread;
        self.close(name);
    }

    fn big_op(&mut self, op: LargeOp, lower: Option<&Node>, upper: Option<&Node>) {
        let names = match op.limits_beneath() {
            true => ["munder", "mover", "munderover"],
            false => ["msub", "msup", "msubsup"],
        };
        let styled = self.spread;
        if styled {
            self.out.push_str("<mstyle displaystyle=\"true\">");
        }
        self.scripted(names, |w| w.mo(op.glyph()), lower, upper);
        if styled {
            self.close("mstyle");
        }
    }

    fn stack(&mut self, kind: StackKind, rows: &[Vec<Node>]) {
        let fenced = matches!(kind, StackKind::Col | StackKind::Matrix);
        if fenced {
            self.open("mrow");
            self.mo('(');
        }
        if kind == StackKind::Cases {
            self.out.push_str("<mtable columnalign=\"left\">");
        } else {
            self.open("mtable");
        }
        for row in rows {
            self.open("mtr");
            for item in row {
                self.open("mtd");
                self.node(item);
                self.close("mtd");
            }
            self.close("mtr");
        }
        self.close("mtable");
        if fenced {
            self.mo(')');
            self.close("mrow");
        }
    }

    fn fence(&mut self, open: char, close: char, items: &[Node], seps: &[char]) {
        self.open("mrow");
        self.mo(open);
        let several = items.len() > 1;
        if several {
            self.open("mrow");
        }
        for (i, item) in items.iter().enumerate() {
            self.node(item);
            if let Some(sep) = seps.get(i) {
                self.mo(*sep);
            }
        }
        if several {
            self.close("mrow");
        }
        self.mo(close);
        self.close("mrow");
    }

    fn node(&mut self, node: &Node) {
        let lead = core::mem::take(&mut self.lead);
        match node {
            Node::Ident(s) => self.mi(s, font::mathvariant(s)),
            Node::Number(s) => self.leaf("mn", s),
            Node::Text(s) => self.leaf("mtext", s),
            Node::StyledText { face, text } => self.styled(*face, text, false, false),
            Node::Symbol(s) => self.symbol(*s),
            Node::Factorial(base) => {
                self.open("mrow");
                self.node(base);
                self.leaf("mo", "!");
                self.close("mrow");
            }
            Node::Prime { base, count } => {
                self.open("msup");
                self.node(base);
                self.leaf("mo", &primes(*count));
                self.close("msup");
            }
            Node::Script { base, sub, sup } => match &**base {
                Node::Prime { base, count } => {
                    self.primed_script(base, *count, sub.as_deref(), sup.as_deref());
                }
                _ => {
                    let names = ["msub", "msup", "msubsup"];
                    self.scripted(names, |w| w.node(base), sub.as_deref(), sup.as_deref());
                }
            },
            Node::Apply { func, args } => {
                self.open("mrow");
                self.node(func);
                self.out.push_str(APPLICATION);
                self.node(args);
                self.close("mrow");
            }
            Node::OpApply { op, arg } => {
                self.open("mrow");
                self.node(op);
                self.out.push_str(APPLICATION);
                self.node(arg);
                self.close("mrow");
            }
            Node::Delimited { open, close, inner } => {
                self.open("mrow");
                if let Some(c) = open {
                    self.stretchy_mo(*c);
                }
                self.node(inner);
                if let Some(c) = close {
                    self.stretchy_mo(*c);
                }
                self.close("mrow");
            }
            Node::Times(items) => {
                self.open("mrow");
                let mut before: Option<&Node> = None;
                for (i, item) in items.iter().enumerate() {
                    if before.is_some_and(|b| is_ordinary(b) && !names_before_group(b, item))
                        && is_ordinary(item)
                    {
                        self.out.push_str(TIMES);
                    }
                    match item {
                        Node::Text(s) => {
                            let after = items.get(i + 1).is_some_and(|next| !is_suffix(next));
                            self.word(s, i > 0 && !is_suffix(item), after);
                        }
                        Node::StyledText { face, text } => {
                            let after = items.get(i + 1).is_some_and(|next| !is_suffix(next));
                            self.styled(*face, text, i > 0 && !is_suffix(item), after);
                        }
                        _ => self.node(item),
                    }
                    before = Some(item);
                }
                self.close("mrow");
            }
            Node::Infix { op, left, right } => {
                self.lead = lead;
                self.open("mrow");
                self.chain(*op, left, right);
                self.close("mrow");
            }
            Node::Unary { op, arg } => {
                self.open("mrow");
                if lead {
                    self.out.push_str("<mo form=\"infix\">");
                    self.out
                        .push_str(&escape_xml(op.glyph().encode_utf8(&mut [0; 4])));
                    self.close("mo");
                } else {
                    self.mo(op.glyph());
                }
                self.node(arg);
                self.close("mrow");
            }
            Node::Frac { num, den } => {
                let spread = core::mem::take(&mut self.spread);
                self.open("mfrac");
                self.node(num);
                self.node(den);
                self.close("mfrac");
                self.spread = spread;
            }
            Node::Fence {
                open,
                close,
                items,
                seps,
            } => self.fence(*open, *close, items, seps),
            // The structure around a dropped group shows its extent.
            Node::Group { inner } => self.node(inner),
            Node::Sqrt(inner) => {
                self.open("msqrt");
                self.node(inner);
                self.close("msqrt");
            }
            Node::Accent { accent, base } => {
                self.out.push_str("<mover accent=\"true\">");
                self.node(base);
                self.mo(accent.glyph());
                self.close("mover");
            }
            Node::BigOp { op, lower, upper } => {
                self.big_op(*op, lower.as_deref(), upper.as_deref());
            }
            Node::Stack { kind, rows } => self.stack(*kind, rows),
            Node::Seq(items) => {
                self.lead = lead;
                self.seq(items);
            }
            Node::Punct(c) => self.mo(*c),
        }
    }
}
