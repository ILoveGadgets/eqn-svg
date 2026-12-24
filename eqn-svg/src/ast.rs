//! The expression tree. Every output walks it.
//!
//! The height of a tree is bounded by `Limits::max_depth`, so a walk may recurse.

use crate::symbols::{LargeOp, Sym};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The face of a quoted text written after `mono`, `italic` or `bold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFace {
    /// `mono`: typewriter, for code.
    Mono,
    /// `italic`: the italic of the mathematics.
    Italic,
    /// `bold`.
    Bold,
}

impl TextFace {
    /// The word that writes this face in the notation.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            TextFace::Mono => "mono",
            TextFace::Italic => "italic",
            TextFace::Bold => "bold",
        }
    }
}

/// One node of an expression tree.
///
/// The variants are the notation's constructs after parsing and expansion; the
/// notation rules (`docs/specs/eqn-notation.md`) say what each is written as. The tree
/// is built by [`parse`](crate::parse) and read by the writers, and a caller reads it
/// to walk an expression of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A name: a variable such as `x`, or a word such as `sin`.
    Ident(String),
    /// A number as written.
    Number(String),
    /// A quoted text, without its quotes.
    Text(String),
    /// A quoted text in a face, written `mono "…"`, `italic "…"` or `bold "…"`.
    StyledText {
        /// The face.
        face: TextFace,
        /// The text, without its quotes.
        text: String,
    },
    /// A symbol of the table, such as `alpha` or `<=`.
    Symbol(Sym),
    /// A base with a run of primes.
    Prime {
        /// The base.
        base: Box<Node>,
        /// How many primes, at most 255.
        count: u8,
    },
    /// `n!`: the factorial of the level-1 term before it.
    Factorial(Box<Node>),
    /// A base with a subscript, a superscript or both.
    Script {
        /// The base.
        base: Box<Node>,
        /// The subscript, if any.
        sub: Option<Box<Node>>,
        /// The superscript, if any.
        sup: Option<Box<Node>>,
    },
    /// U+2061. `args` is a `Fence` after `F(`, and any term after `cos`.
    Apply {
        /// The function.
        func: Box<Node>,
        /// The arguments.
        args: Box<Node>,
    },
    /// `del_1 F`. U+2061, as for `Apply`.
    OpApply {
        /// The operator.
        op: Box<Node>,
        /// The operand.
        arg: Box<Node>,
    },
    /// Juxtaposition. MathML puts U+2062 only between two ordinary terms, so not beside
    /// a `BigOp`, `xx`, `star`, an ellipsis, a free-standing `del` or `Text`.
    Times(Vec<Node>),
    /// `+ - * @`. Relations are not `Infix`: see `Seq`.
    Infix {
        /// The operator.
        op: Sym,
        /// The left operand.
        left: Box<Node>,
        /// The right operand.
        right: Box<Node>,
    },
    /// A prefix operator, such as the minus of `-x`.
    Unary {
        /// The operator.
        op: Sym,
        /// The operand.
        arg: Box<Node>,
    },
    /// A fraction, written `a / b`.
    Frac {
        /// The numerator.
        num: Box<Node>,
        /// The denominator.
        den: Box<Node>,
    },
    /// Visible brackets. There is at least one item, and `seps` holds the separator
    /// after each item but the last. `|` and `‖` open and close their own fences.
    Fence {
        /// The opening bracket.
        open: char,
        /// The closing bracket.
        close: char,
        /// The bracketed items.
        items: Vec<Node>,
        /// The separators between the items.
        seps: Vec<char>,
    },
    /// `left B … right B'`: a bracket on one side or both, sized to `inner`.
    Delimited {
        /// The bracket after `left`, if there is one.
        open: Option<char>,
        /// The bracket after `right`, if there is one.
        close: Option<char>,
        /// What the brackets enclose.
        inner: Box<Node>,
    },
    /// Parentheses dropped; text output may restore them.
    Group {
        /// The group's content.
        inner: Box<Node>,
    },
    /// A square root.
    Sqrt(Box<Node>),
    /// A mark over or under a base, such as `hat x`.
    Accent {
        /// The accent.
        accent: Sym,
        /// What it marks.
        base: Box<Node>,
    },
    /// A large operator: `sum`, `prod`, `int` or `oint`, with limits.
    BigOp {
        /// Which operator.
        op: LargeOp,
        /// The lower limit, if any.
        lower: Option<Box<Node>>,
        /// The upper limit, if any.
        upper: Option<Box<Node>>,
    },
    /// `col` and `pile` have one item per row, `row` one row, `matrix` and `cases` one
    /// row per group.
    Stack {
        /// Which construct it was written as.
        kind: StackKind,
        /// The rows, each a list of cells.
        rows: Vec<Vec<Node>>,
    },
    /// A flat run of terms, each relation as a `Symbol` between its neighbours and
    /// each separator or trailing mark as a `Punct`. `a = b = c.` is five terms and a
    /// mark, so the first relation is found by scanning, not by descending.
    Seq(Vec<Node>),
    /// A separator or trailing mark in a run, such as a comma or full stop.
    Punct(char),
}

/// The word that stacks things: `col`, `row`, `pile`, `matrix` or `cases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackKind {
    /// `col`: rows centred in a column.
    Col,
    /// `row`: items side by side.
    Row,
    /// `pile`: rows aligned left.
    Pile,
    /// `matrix`: rows of columns in a grid.
    Matrix,
    /// `cases`: rows of columns, each column aligned left, with no brackets of its own.
    Cases,
}

impl StackKind {
    /// The word that writes it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            StackKind::Col => "col",
            StackKind::Row => "row",
            StackKind::Pile => "pile",
            StackKind::Matrix => "matrix",
            StackKind::Cases => "cases",
        }
    }
}

/// A parsed expression: one row inline, and one or more in display.
///
/// Made by [`parse`](crate::parse), which is the only way to get one. Its writers are
/// `to_text`, `to_mathml`, `to_latex` and `layout`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub(crate) rows: Vec<Row>,
}

/// One row of an [`Expr`], with its alignment point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The row's tree.
    pub node: Node,
    /// The alignment index into `node`, which is then always a `Seq`: where the relation
    /// it aligns at sits, or 0 for a row opened by `lineup +` or `lineup -`, whose point
    /// is its start. `Some` for those and every row with a top-level relation, inline
    /// too, and `None` for any other row.
    pub mark: Option<usize>,
    /// Whether that point was written, with `mark` or `lineup`, rather than found as
    /// the first relation.
    pub marked: bool,
    /// The row began with `+` or `-`, so `node` has that operator as a `Unary` at the
    /// bottom of its left spine, though it is binary to the row before.
    pub continuation: bool,
}

impl Row {
    /// A test-only view of the row's tree.
    #[doc(hidden)]
    pub fn to_sexp(&self) -> String {
        sexp(&self.node)
    }
}

impl Expr {
    /// One row inline, and one or more in display.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Whether any row has a written `mark` or `lineup`. Automatic alignment at a first
    /// relation does not count.
    pub fn has_mark(&self) -> bool {
        self.rows.iter().any(|r| r.marked)
    }

    /// A test-only view of the tree, one s-expression per row.
    #[doc(hidden)]
    pub fn to_sexp(&self) -> String {
        let rows: Vec<String> = self.rows.iter().map(|r| sexp(&r.node)).collect();
        rows.join("\n")
    }
}

fn opt(key: &str, node: &Option<Box<Node>>) -> String {
    node.as_ref()
        .map_or(String::new(), |n| format!(" :{key} {}", sexp(n)))
}

fn list(nodes: &[Node]) -> String {
    let parts: Vec<String> = nodes.iter().map(sexp).collect();
    parts.join(" ")
}

fn sexp(node: &Node) -> String {
    match node {
        Node::Ident(s) | Node::Number(s) => s.clone(),
        Node::Text(s) => format!("(text {s})"),
        Node::StyledText { face, text } => format!("(text-{} {text})", face.word()),
        Node::Symbol(s) => s.name().into(),
        Node::Prime { base, count } => format!("(prime {} {count})", sexp(base)),
        Node::Factorial(base) => format!("(factorial {})", sexp(base)),
        Node::Script { base, sub, sup } => {
            format!(
                "(script {}{}{})",
                sexp(base),
                opt("sub", sub),
                opt("sup", sup)
            )
        }
        Node::Apply { func, args } => format!("(apply {} {})", sexp(func), sexp(args)),
        Node::OpApply { op, arg } => format!("(opapply {} {})", sexp(op), sexp(arg)),
        Node::Times(items) => format!("(times {})", list(items)),
        Node::Infix { op, left, right } => {
            format!("({} {} {})", op.name(), sexp(left), sexp(right))
        }
        Node::Unary { op, arg } => format!("(unary {} {})", op.name(), sexp(arg)),
        Node::Frac { num, den } => format!("(frac {} {})", sexp(num), sexp(den)),
        Node::Fence {
            open,
            close,
            items,
            seps,
        } => {
            let mut s = format!("(fence \"{open}\"");
            let mut seps = seps.iter();
            for item in items {
                s.push(' ');
                s.push_str(&sexp(item));
                if let Some(sep) = seps.next() {
                    s.push_str(&format!(" \"{sep}\""));
                }
            }
            s.push_str(&format!(" \"{close}\")"));
            s
        }
        Node::Delimited { open, close, inner } => format!(
            "(delimited \"{}\" \"{}\" {})",
            open.unwrap_or('.'),
            close.unwrap_or('.'),
            sexp(inner)
        ),
        Node::Group { inner } => format!("(group {})", sexp(inner)),
        Node::Sqrt(inner) => format!("(sqrt {})", sexp(inner)),
        Node::Accent { accent, base } => format!("(accent {} {})", accent.name(), sexp(base)),
        Node::BigOp { op, lower, upper } => {
            format!(
                "(bigop {}{}{})",
                op.name(),
                opt("lower", lower),
                opt("upper", upper)
            )
        }
        Node::Stack { kind, rows } => {
            let rows: Vec<String> = rows.iter().map(|r| format!("(row {})", list(r))).collect();
            format!("(stack {} {})", kind.name(), rows.join(" "))
        }
        Node::Seq(items) => format!("(seq {})", list(items)),
        Node::Punct(c) => format!("(punct {c})"),
    }
}
