//! Recursive descent with precedence climbing, over the table in the notation
//! rules, section 2.
//!
//! Two bounds keep hostile input off the stack, and both give `limit.depth`:
//! `enter` guards each recursive path before it descends, and `built` measures the
//! tree as it grows, because a chain such as `a + b + c` nests one level per term
//! with no recursion at all, and later walks and `Drop` must descend what it built.
//! `parse` holds `max_depth`, for itself and for expansion, to `Limits::DEPTH_CEILING`,
//! because a larger value would give hostile input the stack instead.
//!
//! Definitions are expanded before any of this, so the parser sees one flat stream.
//! Each token keeps the text it came from and the number of expansions it came
//! through, and `enter` counts those too: `max_depth` is one budget for both.
//!
//! A display is split into rows after expansion (see `rows`), and a `Parser` reads one
//! row: its stream, and `end`, stop where the row does.

use crate::ast::{Expr, Node, Row, StackKind, TextFace};
use crate::codes;
use crate::defs::Defs;
use crate::lex::{At, TokKind, Token, lex};
use crate::rows::{drop_inner_newlines, first_relation, is_call, is_mark_word, is_newline};
use crate::symbols::{
    Sym, SymClass, Word, any_spelling, in_font, is_font_word, is_upright_fn, structural,
};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use figure_base::{Code, Diagnostic, Limits, Origin, Outcome, Output, Span};

/// Inline or display. A body must be known as one or the other before it is parsed,
/// because the same text is one row inline and several in display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// One row, set to run on in a line of text.
    Inline,
    /// One or more rows, set on lines of their own and aligned (notation section 7).
    Display,
}

/// Reads `source` against `defs` into an [`Expr`].
///
/// Definitions are expanded first, so the tree has no calls in it. `style` fixes the rows:
/// inline reads newlines as spaces, display splits at them. The source is `Origin(0)`; a
/// diagnostic inside a definition carries that definition's own origin.
///
/// # Errors
///
/// `Err` holds at least one error, and every error is a [`Diagnostic`] with a stable code
/// (see [`codes`](crate::codes)); the function never panics. These may fire:
///
/// - lexing: `eqn.bad-char`, `eqn.unclosed-text`, `eqn.newline-in-text`,
///   `eqn.reserved-sequence`, and `limit.input` for a source over `max_input_bytes`
///   (refused before it is lexed), with `limit.tokens` for one that expands past
///   `max_tokens`;
/// - structure: `eqn.empty`, `eqn.unclosed-group`, `eqn.mismatched-close`,
///   `eqn.unmatched-close`, `eqn.missing-operand`, `eqn.unexpected-token`,
///   `eqn.ambiguous-root`, `eqn.bad-delimiter`, `eqn.bad-font`, `eqn.bad-mark`,
///   `eqn.bad-matrix-row`, `eqn.bad-script`, `eqn.prime-after-script`,
///   `eqn.repeated-script`, `eqn.too-many-primes`;
/// - definitions in use: `eqn.bad-args`, and `limit.depth` for nesting or expansion
///   deeper than `max_depth` (held to [`Limits::DEPTH_CEILING`]).
///
/// `eqn.source-too-large` cannot fire: `limit.input` is raised first. `limit.steps` cannot
/// fire: eqn-svg never reads `max_steps`. `eqn.bad-font-size` and the rest of the layout's
/// codes come from [`Expr::layout`], not from here.
///
/// # Example
///
/// ```
/// use eqn_svg::{parse, Defs, Limits, Style};
///
/// let expr = parse(&Defs::empty(), "x^2 + y^2 = r^2", Style::Inline, &Limits::default())
///     .unwrap()
///     .value;
/// assert_eq!(expr.rows().len(), 1);
///
/// let errs = parse(&Defs::empty(), "(a", Style::Inline, &Limits::default()).unwrap_err();
/// assert_eq!(errs[0].code, eqn_svg::codes::UNCLOSED_GROUP);
/// ```
pub fn parse(defs: &Defs, source: &str, style: Style, limits: &Limits) -> Outcome<Expr> {
    let max_depth = limits.max_depth.min(Limits::DEPTH_CEILING);
    let limits = &Limits {
        max_depth,
        ..limits.clone()
    };
    let mut toks = lex(source, limits)?;
    let len = source.len() as u32;
    if toks.iter().all(is_newline) {
        let at = At {
            origin: Origin(0),
            span: Span { start: 0, end: len },
        };
        return Err(vec![err(codes::EMPTY, at, "the expression is empty")]);
    }
    let display = style == Style::Display;
    if !display {
        toks.retain(|t| !is_newline(t));
    }
    let mut toks = defs.expand(toks, limits).map_err(|d| vec![*d])?;
    if display {
        toks = drop_inner_newlines(defs, toks);
    }
    let mut rows = Vec::new();
    let one_row = toks.split(is_newline).filter(|l| !l.is_empty()).count() < 2;
    for line in toks.split_inclusive(is_newline) {
        let (row, stop) = match line.split_last() {
            Some((last, row)) if is_newline(last) => (row, last.span.start),
            _ => (line, len),
        };
        let Some(last) = row.last() else {
            continue;
        };
        // A row that runs out inside a body runs out in the text of that body.
        let end = if last.level > 0 {
            At {
                origin: last.origin,
                span: Span {
                    start: last.span.end,
                    end: last.span.end,
                },
            }
        } else {
            At {
                origin: Origin(0),
                span: Span {
                    start: stop,
                    end: stop,
                },
            }
        };
        // A symbol standing alone is the whole of an inline expression, or of a
        // display of one row. It has no alignment point (P5).
        if let [
            Token {
                kind: TokKind::Sym(s),
                ..
            },
        ] = row
            && has_level(*s)
            && one_row
        {
            rows.push(Row {
                node: Node::Symbol(*s),
                mark: None,
                marked: false,
                continuation: false,
            });
            continue;
        }
        let mut p = Parser {
            toks: row,
            pos: 0,
            end,
            defs,
            max_depth: limits.max_depth,
            depth: 0,
            fence: None,
            opens: Vec::new(),
            display,
            mark: None,
            mark_at: None,
            run: 0,
            spans: 0,
        };
        let goes_on = rows.is_empty() && p.take_opening_mark();
        let continuation = goes_on || (!rows.is_empty() && p.peek_additive().is_some());
        let top = p.top().map_err(|d| vec![*d])?;
        let node = *top.node;
        let mark = p.mark.or_else(|| first_relation(&node));
        rows.push(Row {
            node,
            mark,
            marked: p.mark.is_some(),
            continuation,
        });
    }
    Ok(Output {
        value: Expr { rows },
        warnings: Vec::new(),
    })
}

pub(crate) fn err(code: Code, at: At, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::error(code, at.origin, at.span, msg)
}

// Errors are built out of line, so that the recursive frames do not hold them.

#[cold]
pub(crate) fn fail(code: Code, at: At, msg: &str) -> Fail {
    Box::new(err(code, at, msg))
}

#[cold]
pub(crate) fn unclosed(open: char, at: At) -> Fail {
    Box::new(err(
        codes::UNCLOSED_GROUP,
        at,
        format!("`{open}` is not closed"),
    ))
}

#[cold]
fn bad_left(at: At) -> Fail {
    fail(
        codes::BAD_DELIMITER,
        at,
        "`left` takes `(`, `[`, `{` or `langle`",
    )
}

#[cold]
fn bad_right(at: At) -> Fail {
    fail(
        codes::BAD_DELIMITER,
        at,
        "`right` takes `)`, `]`, `}` or `rangle`",
    )
}

#[cold]
pub(crate) fn mismatched(open: char, close: char, at: At) -> Fail {
    let msg = format!("`{open}` cannot be closed by `{close}`");
    Box::new(err(codes::MISMATCHED_CLOSE, at, msg))
}

/// A node, with the height of its tree: a leaf is 0. The node is boxed, and so is the
/// error, because these pass through ten frames at each level of nesting: by value,
/// `max_depth` brackets need more than the 2 MiB of a thread's default stack.
struct Built {
    node: Box<Node>,
    height: u32,
}

impl Built {
    fn new(node: Node, height: u32) -> Built {
        Built {
            node: Box::new(node),
            height,
        }
    }

    fn leaf(node: Node) -> Built {
        Built::new(node, 0)
    }
}

pub(crate) type Fail = Box<Diagnostic>;
type Res<T = Built> = Result<T, Fail>;

/// What applies to the next term by juxtaposition.
enum NextTerm {
    Operator,
    Function,
}

/// The contents of a bracket.
struct Items {
    items: Vec<Node>,
    seps: Vec<char>,
    /// Of the tallest item.
    height: u32,
}

struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    /// Where the stream ends.
    end: At,
    defs: &'a Defs,
    max_depth: u32,
    depth: u32,
    /// The innermost `|` or `‖` fence open in the current bracket, and where.
    fence: Option<(char, At)>,
    /// Each open bracket: `(`, `[`, `{` or `⟨`.
    opens: Vec<At>,
    /// Whether a row may begin at its relation.
    display: bool,
    /// The index in the top-level `Seq` of the relation after a written `mark`.
    mark: Option<usize>,
    /// Where that written `mark` or opening `lineup` is.
    mark_at: Option<At>,
    /// How many items of the top-level `Seq` come before the current relation chain.
    run: usize,
    /// How many `left` spans are open.
    spans: u32,
}

/// Whether `c` opens a bracket. This and `is_close` are the one place that says what
/// a bracket is: the parser, the row scanner and the `define` scanners all ask here.
pub(crate) fn is_open(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '⟨')
}

pub(crate) fn is_close(c: char) -> bool {
    matches!(c, ')' | ']' | '}' | '⟩')
}

pub(crate) fn partner(open: char) -> char {
    match open {
        '(' => ')',
        '[' => ']',
        '⟨' => '⟩',
        _ => '}',
    }
}

/// Whether the rules give `s` a level, rather than making it an atom.
fn has_level(s: Sym) -> bool {
    matches!(s.class(), SymClass::Relation | SymClass::Binary)
}

/// Whether `s` is a sign of level 7, which may be unary or binary.
fn is_sign(s: Sym) -> bool {
    matches!(s.name(), "+" | "-" | "+-")
}

/// Weave the items of a bracket into one node, for a bracket that no longer shows.
fn weave(mut items: Vec<Node>, seps: Vec<char>) -> Node {
    if items.len() == 1
        && let Some(only) = items.pop()
    {
        return only;
    }
    let mut parts = Vec::with_capacity(items.len() * 2);
    let mut seps = seps.into_iter();
    for item in items {
        splice(&mut parts, item);
        if let Some(sep) = seps.next() {
            parts.push(Node::Punct(sep));
        }
    }
    Node::Seq(parts)
}

/// Put a script in its slot, which must be empty.
fn fill(slot: &mut Option<Box<Node>>, value: Box<Node>, at: At) -> Res<()> {
    if slot.is_some() {
        let msg = "a second script here needs a group";
        return Err(fail(codes::REPEATED_SCRIPT, at, msg));
    }
    *slot = Some(value);
    Ok(())
}

/// Keep a `Seq` flat when a relation chain joins it.
fn splice(parts: &mut Vec<Node>, node: Node) {
    match node {
        Node::Seq(inner) => parts.extend(inner),
        other => parts.push(other),
    }
}

impl Parser<'_> {
    // Tokens.

    fn peek_at(&self, n: usize) -> Option<&Token> {
        self.toks.get(self.pos.saturating_add(n))
    }

    fn peek_punct(&self) -> Option<char> {
        match self.peek_at(0)?.kind {
            TokKind::Punct(c) => Some(c),
            _ => None,
        }
    }

    fn peek_sym(&self) -> Option<Sym> {
        match self.peek_at(0)?.kind {
            TokKind::Sym(s) => Some(s),
            _ => None,
        }
    }

    /// Where the next token is, or the empty span at the end.
    fn here(&self) -> At {
        self.peek_at(0).map_or(self.end, Token::at)
    }

    fn advance(&mut self) {
        self.pos = self.pos.saturating_add(1);
    }

    // Bounds.

    fn enter(&mut self, at: At) -> Res<()> {
        let level = self.peek_at(0).map_or(0, |t| t.level);
        if self.depth.saturating_add(level) >= self.max_depth {
            return Err(self.too_deep(at));
        }
        self.depth += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    #[cold]
    fn too_deep(&self, at: At) -> Fail {
        let msg = format!("nested more than {} levels deep", self.max_depth);
        Box::new(err(codes::LIMIT_DEPTH, at, msg))
    }

    /// `node`, over children no taller than `below`.
    fn built(&self, at: At, below: u32, node: Node) -> Res {
        if below >= self.max_depth {
            return Err(self.too_deep(at));
        }
        Ok(Built::new(node, below + 1))
    }

    #[cold]
    fn missing(&self) -> Fail {
        let at = self.here();
        if self.peek_at(0).is_none() {
            let innermost = self.fence.map(|f| f.1).or(self.opens.last().copied());
            if let Some(open) = innermost {
                return fail(codes::UNCLOSED_GROUP, open, "this bracket is not closed");
            }
        }
        let msg = match self.peek_at(0) {
            None => "the expression ends where an operand is needed",
            Some(_) => "an operand is needed here",
        };
        fail(codes::MISSING_OPERAND, at, msg)
    }

    #[cold]
    fn unexpected(&self) -> Fail {
        let at = self.here();
        match self.peek_punct() {
            Some(c) if is_close(c) && self.opens.is_empty() => {
                let msg = format!("`{c}` closes nothing");
                Box::new(err(codes::UNMATCHED_CLOSE, at, msg))
            }
            _ => fail(codes::UNEXPECTED_TOKEN, at, "this does not belong here"),
        }
    }

    // Level 9: separators. At the top, a `.` may end the expression.

    fn top(&mut self) -> Res {
        let at = self.here();
        let mut parts = Vec::new();
        let mut height = 0;
        loop {
            self.run = parts.len();
            let term = self.relation()?;
            height = height.max(term.height);
            splice(&mut parts, *term.node);
            match self.peek_punct() {
                Some(c @ (',' | ';')) => {
                    self.advance();
                    parts.push(Node::Punct(c));
                    if self.peek_at(0).is_none() {
                        break;
                    }
                }
                Some('.') if self.peek_at(1).is_none() => {
                    self.advance();
                    parts.push(Node::Punct('.'));
                    break;
                }
                _ => break,
            }
        }
        if self.at_right() {
            // A lone `right` takes the row before it, and with it any alignment point.
            if let Some(mark) = self.mark_at {
                let msg = "a row closed by a lone `right` cannot align";
                return Err(fail(codes::BAD_MARK, mark, msg));
            }
            let before = self.row_node(at, parts, height)?;
            let closed = self.lone_right(before)?;
            height = closed.height;
            parts = vec![*closed.node];
            if self.peek_punct() == Some('.') {
                self.advance();
                parts.push(Node::Punct('.'));
            }
        }
        if self.peek_at(0).is_some() {
            return Err(self.unexpected());
        }
        self.row_node(at, parts, height)
    }

    /// The parts of a row, as one node.
    fn row_node(&self, at: At, mut parts: Vec<Node>, height: u32) -> Res {
        // A written mark names an item of the `Seq`, even when `lineup + x` is all there is.
        if parts.len() == 1
            && self.mark.is_none()
            && let Some(node) = parts.pop()
        {
            return Ok(Built::new(node, height));
        }
        self.built(at, height, Node::Seq(parts))
    }

    /// One or more items, with `,` or `;` between them.
    fn items(&mut self) -> Res<Items> {
        let mut out = Items {
            items: Vec::new(),
            seps: Vec::new(),
            height: 0,
        };
        loop {
            let mut item = self.relation()?;
            if self.at_right() {
                item = self.lone_right(item)?;
            }
            out.height = out.height.max(item.height);
            out.items.push(*item.node);
            match self.peek_punct() {
                Some(c @ (',' | ';')) => {
                    self.advance();
                    out.seps.push(c);
                }
                _ => return Ok(out),
            }
        }
    }

    // Level 8: a relation chain is flat.

    fn peek_relation(&self) -> Option<Sym> {
        self.peek_sym().filter(|s| s.class() == SymClass::Relation)
    }

    /// Whether a `mark` or `lineup` stands here and may: directly before a relation,
    /// outside all brackets, fences and spans.
    fn at_mark(&self) -> bool {
        let word = self
            .peek_at(0)
            .is_some_and(|t| matches!(&t.kind, TokKind::Name(name) if is_mark_word(name)));
        let before_relation = self
            .peek_at(1)
            .is_some_and(|t| matches!(t.kind, TokKind::Sym(s) if s.class() == SymClass::Relation));
        word && before_relation && !self.in_bracket() && self.spans == 0
    }

    /// Whether the parser is inside a bracket or a fence, where a span or a lone `right`
    /// reaches over one item (R1, R3), rather than at the top of the row.
    fn in_bracket(&self) -> bool {
        !self.opens.is_empty() || self.fence.is_some()
    }

    /// `lineup + x` on a first display row: the sum goes on from an equation before it.
    fn take_opening_mark(&mut self) -> bool {
        let word = self
            .peek_at(0)
            .is_some_and(|t| matches!(&t.kind, TokKind::Name(name) if is_mark_word(name)));
        let sign = self
            .peek_at(1)
            .is_some_and(|t| matches!(t.kind, TokKind::Sym(s) if is_sign(s)));
        let opens = self.display && word && sign;
        if opens {
            self.mark_at = Some(self.here());
            self.advance();
            self.mark = Some(0);
        }
        opens
    }

    fn at_relation(&self) -> bool {
        self.peek_relation().is_some() || self.at_mark()
    }

    /// Step over the `mark` before the relation at `index` in the current chain.
    fn take_mark(&mut self, index: usize) -> Res<()> {
        if self.mark.is_some() {
            return Err(fail(
                codes::BAD_MARK,
                self.here(),
                "a row has one alignment point",
            ));
        }
        self.mark = Some(self.run + index);
        self.mark_at = Some(self.here());
        self.advance();
        Ok(())
    }

    fn relation(&mut self) -> Res {
        let at = self.here();
        let mut height = 0;
        let mut parts = Vec::new();
        // Only a display row may begin at its relation.
        if !(self.display && self.pos == 0 && self.at_relation()) {
            // Inline, `lineup = b` lacks a left side as `= b` does.
            if self.pos == 0 && self.at_mark() {
                self.advance();
                return Err(self.missing());
            }
            let first = self.additive()?;
            if !self.at_relation() {
                return Ok(first);
            }
            height = first.height;
            parts.push(*first.node);
        }
        while self.at_relation() {
            if self.at_mark() {
                self.take_mark(parts.len())?;
            }
            let Some(op) = self.peek_relation() else {
                break;
            };
            self.advance();
            let right = self.additive()?;
            height = height.max(right.height);
            parts.push(Node::Symbol(op));
            parts.push(*right.node);
        }
        self.built(at, height, Node::Seq(parts))
    }

    // Level 7: `+`, `-` and `+-`, unary and binary.

    fn peek_additive(&self) -> Option<Sym> {
        self.peek_sym().filter(|s| is_sign(*s))
    }

    fn additive(&mut self) -> Res {
        let mut left = self.signed()?;
        while let Some(op) = self.peek_additive() {
            let at = self.here();
            self.advance();
            let right = self.signed()?;
            let height = left.height.max(right.height);
            let node = Node::Infix {
                op,
                left: left.node,
                right: right.node,
            };
            left = self.built(at, height, node)?;
        }
        Ok(left)
    }

    fn signed(&mut self) -> Res {
        let Some(op) = self.peek_additive() else {
            return self.juxtaposed();
        };
        let at = self.here();
        self.enter(at)?;
        self.advance();
        let arg = self.signed()?;
        self.leave();
        self.built(at, arg.height, Node::Unary { op, arg: arg.node })
    }

    // Level 6: juxtaposition.

    /// Whether the next token begins an atom, and so a new term.
    fn at_atom(&self) -> bool {
        let Some(tok) = self.peek_at(0) else {
            return false;
        };
        match tok.kind {
            TokKind::Name(_) => !self.at_mark() && !self.at_right(),
            TokKind::Number(_) | TokKind::Text(_) => true,
            TokKind::Sym(s) => !has_level(s),
            TokKind::Punct('|') => !self.closes_fence(),
            TokKind::Punct(c) => is_open(c),
            TokKind::Newline => false,
        }
    }

    fn juxtaposed(&mut self) -> Res {
        let at = self.here();
        let first = self.binary(1)?;
        if !self.at_atom() {
            return Ok(first);
        }
        let mut height = first.height;
        let mut terms = vec![*first.node];
        while self.at_atom() {
            let term = self.binary(1)?;
            height = height.max(term.height);
            terms.push(*term.node);
        }
        self.built(at, height, Node::Times(terms))
    }

    // Levels 5, 4 and 3: `*`, `@` and `/`, all grouping left.

    fn peek_binary(&self) -> Option<(u8, Option<Sym>)> {
        if self.peek_punct() == Some('/') {
            return Some((3, None));
        }
        let s = self.peek_sym()?;
        match s.name() {
            "*" | "xx" => Some((1, Some(s))),
            "@" => Some((2, Some(s))),
            "//" => Some((3, Some(s))),
            _ => None,
        }
    }

    fn binary(&mut self, min: u8) -> Res {
        let mut left = self.applied()?;
        while let Some((level, op)) = self.peek_binary() {
            if level < min {
                break;
            }
            let at = self.here();
            self.advance();
            self.enter(at)?;
            let right = self.binary(level + 1)?;
            self.leave();
            left = match op {
                Some(op) => {
                    let height = left.height.max(right.height);
                    let (left, right) = (left.node, right.node);
                    self.built(at, height, Node::Infix { op, left, right })?
                }
                None => {
                    let (num, den) = (self.ungroup(at, left)?, self.ungroup(at, right)?);
                    let height = num.height.max(den.height);
                    let (num, den) = (num.node, den.node);
                    self.built(at, height, Node::Frac { num, den })?
                }
            };
        }
        Ok(left)
    }

    /// Drop the parentheses of a whole operand. Only `(`, only the outer pair.
    fn ungroup(&self, at: At, operand: Built) -> Res {
        match *operand.node {
            Node::Fence {
                open: '(',
                items,
                seps,
                ..
            } => {
                let inner = Box::new(weave(items, seps));
                self.built(at, operand.height, Node::Group { inner })
            }
            node => Ok(Built::new(node, operand.height)),
        }
    }

    // Level 2: operators, and upright functions by juxtaposition.

    /// How `node`, with any scripts, applies to the term after it, if it does.
    fn next_term_kind(&self, node: &Node) -> Option<NextTerm> {
        match node {
            Node::Symbol(s) if s.class() == SymClass::Operator => Some(NextTerm::Operator),
            Node::Ident(name) if any_spelling(name, |n| self.defs.is_operator(n)) => {
                Some(NextTerm::Operator)
            }
            Node::Ident(name) if is_upright_fn(name) => Some(NextTerm::Function),
            Node::Script { base, .. } => self.next_term_kind(base),
            _ => None,
        }
    }

    fn applied(&mut self) -> Res {
        let at = self.here();
        let head = self.postfix(true)?;
        let kind = match self.next_term_kind(&head.node) {
            Some(kind) if self.at_atom() => kind,
            _ => return Ok(head),
        };
        self.enter(at)?;
        let out = match kind {
            NextTerm::Operator => self.operated(at, head).and_then(|op| self.called(at, op)),
            NextTerm::Function => self.upright(at, head),
        };
        self.leave();
        out
    }

    /// `cos theta`: the function, and the term after it.
    fn upright(&mut self, at: At, head: Built) -> Res {
        let term = self.applied()?;
        let height = head.height.max(term.height);
        let (func, args) = (head.node, term.node);
        self.built(at, height, Node::Apply { func, args })
    }

    /// `head` over the next term, up to but not including any argument list, because
    /// an operator acts on the function and the list applies what it gives: `del_1 F(x)`
    /// is (∂₁F)(x). Operators nest to the right.
    fn operated(&mut self, at: At, head: Built) -> Res {
        let term = self.postfix(false)?;
        let term = match self.next_term_kind(&term.node) {
            Some(NextTerm::Operator) if self.at_atom() => {
                self.enter(at)?;
                let inner = self.operated(at, term)?;
                self.leave();
                inner
            }
            Some(NextTerm::Function) if self.at_atom() && self.peek_punct() != Some('(') => {
                self.enter(at)?;
                let inner = self.upright(at, term)?;
                self.leave();
                inner
            }
            _ => term,
        };
        let height = head.height.max(term.height);
        let (op, arg) = (head.node, term.node);
        self.built(at, height, Node::OpApply { op, arg })
    }

    /// What an operator gives, with the one argument list that may follow it, and any
    /// scripts after that. A second `(` is a product: `del_2 L(x)(y)` (5.265).
    fn called(&mut self, at: At, op: Built) -> Res {
        let takes = !Self::has_power(Self::operand_of(&op.node))
            && match self.peek_punct() {
                Some('(') => true,
                Some('[') => self.names_function(&op.node),
                _ => false,
            };
        if !takes {
            return Ok(op);
        }
        let args = self.bracket()?;
        let height = op.height.max(args.height);
        let (func, args) = (op.node, args.node);
        let applied = self.built(at, height, Node::Apply { func, args })?;
        self.scripted(at, applied, false)
    }

    /// The innermost term under any operators.
    fn operand_of(node: &Node) -> &Node {
        match node {
            Node::OpApply { arg, .. } => Self::operand_of(arg),
            other => other,
        }
    }

    fn names_function(&self, node: &Node) -> bool {
        match Self::operand_of(node) {
            Node::Script { base, .. } | Node::Prime { base, .. } => self.names_function(base),
            other => self.is_function_head(other),
        }
    }

    // Level 1: primes, scripts and application, read left to right.

    /// Whether the name at the next token is a declared function, called.
    fn calls(&self, name: &str) -> bool {
        is_call(self.defs, name, self.toks, self.pos)
    }

    fn is_function_head(&self, node: &Node) -> bool {
        match node {
            Node::Ident(name) => {
                is_upright_fn(name) || any_spelling(name, |n| self.defs.is_function(n))
            }
            Node::Symbol(s) => self.defs.is_function(s.name()),
            Node::Accent { base, .. } => self.is_function_head(base),
            // A Poisson bracket is a function of the state.
            Node::Fence { open: '{', .. } => true,
            _ => false,
        }
    }

    /// One term of level 1. With `call` false it stops before an argument list.
    fn postfix(&mut self, call: bool) -> Res {
        let at = self.here();
        let base = self.atom()?;
        let head = call && self.is_function_head(&base.node);
        self.scripted(at, base, head)
    }

    /// Primes, scripts and, for a head, argument lists after `base`.
    fn scripted(&mut self, at: At, mut base: Built, mut head: bool) -> Res {
        // Application survives a prime, a subscript and a label, but not a power.
        let mut called = false;
        loop {
            match self.peek_punct() {
                Some('\'') => base = self.primed(base)?,
                Some('!') => {
                    base = self.factorial(base)?;
                    head = false;
                }
                Some(c @ ('_' | '^')) => {
                    base = self.script(base, c)?;
                    head = head && (c == '_' || !(called || Self::has_power(&base.node)));
                }
                Some('(' | '[') if head => {
                    called = true;
                    let args = self.bracket()?;
                    let height = base.height.max(args.height);
                    let (func, args) = (base.node, args.node);
                    base = self.built(at, height, Node::Apply { func, args })?;
                }
                _ => return Ok(base),
            }
        }
    }

    /// One `!` after `base`: its factorial. A prime or script straight after is an error.
    fn factorial(&mut self, base: Built) -> Res {
        let at = self.here();
        self.advance();
        if let Some('\'' | '_' | '^') = self.peek_punct() {
            let msg = "put the factorial in a group: `(n!)^2`";
            return Err(fail(codes::BAD_SCRIPT, self.here(), msg));
        }
        self.built(at, base.height, Node::Factorial(base.node))
    }

    /// Whether the superscript just written on `node` is a number, and so a power.
    fn has_power(node: &Node) -> bool {
        match node {
            Node::Script { sup: Some(sup), .. } => matches!(**sup, Node::Number(_)),
            _ => false,
        }
    }

    /// Any primes that follow, counted onto `base`.
    fn primed(&mut self, base: Built) -> Res {
        let at = self.here();
        let mut count: u8 = 0;
        while self.peek_punct() == Some('\'') {
            count = count
                .checked_add(1)
                .ok_or_else(|| fail(codes::TOO_MANY_PRIMES, self.here(), "more than 255 primes"))?;
            self.advance();
        }
        if count == 0 {
            return Ok(base);
        }
        self.built(
            at,
            base.height,
            Node::Prime {
                base: base.node,
                count,
            },
        )
    }

    fn script(&mut self, base: Built, mark: char) -> Res {
        let at = self.here();
        self.advance();
        let operand = self.operand()?;
        match self.peek_at(0).map(|t| &t.kind) {
            Some(TokKind::Punct('\'')) => {
                let msg = "whose prime? Write `p'_x` for the base, or `p_(x')` for the script";
                return Err(fail(codes::PRIME_AFTER_SCRIPT, self.here(), msg));
            }
            _ if Self::is_operator_symbol(&operand.node) && self.at_atom() => {
                let msg = "a script of an operator stops here. Write `x^(-1)` to go on";
                return Err(fail(codes::BAD_SCRIPT, at, msg));
            }
            _ => {}
        }
        let height = base.height.max(operand.height);
        let node = match *base.node {
            Node::Script {
                base,
                mut sub,
                mut sup,
            } => {
                fill(
                    if mark == '_' { &mut sub } else { &mut sup },
                    operand.node,
                    at,
                )?;
                Node::Script { base, sub, sup }
            }
            Node::BigOp {
                op,
                mut lower,
                mut upper,
            } => {
                fill(
                    if mark == '_' { &mut lower } else { &mut upper },
                    operand.node,
                    at,
                )?;
                Node::BigOp { op, lower, upper }
            }
            other => {
                let value = Some(operand.node);
                let (sub, sup) = if mark == '_' {
                    (value, None)
                } else {
                    (None, value)
                };
                Node::Script {
                    base: Box::new(other),
                    sub,
                    sup,
                }
            }
        };
        self.built(at, height, node)
    }

    fn is_operator_symbol(node: &Node) -> bool {
        matches!(node, Node::Symbol(s) if has_level(*s))
    }

    /// One atom or a group: a symbol of any class counts as an atom.
    fn operand(&mut self) -> Res {
        let at = self.here();
        self.enter(at)?;
        let atom = match self.peek_sym().filter(|s| has_level(*s)) {
            Some(s) => {
                self.advance();
                Built::leaf(Node::Symbol(s))
            }
            None => self.atom()?,
        };
        let out = self.ungroup(at, atom)?;
        self.leave();
        Ok(out)
    }

    fn atom(&mut self) -> Res {
        let Some(tok) = self.peek_at(0) else {
            return Err(self.missing());
        };
        let at = tok.at();
        match tok.kind.clone() {
            // `function` decides what the word means before `(`, and nowhere else.
            TokKind::Name(name) if is_mark_word(&name) && !self.calls(&name) => Err(fail(
                codes::BAD_MARK,
                at,
                "`mark` goes just before a top-level relation",
            )),
            TokKind::Name(name) if is_font_word(&name) && !self.calls(&name) => {
                self.font(&name, at)
            }
            TokKind::Name(name) if structural(&name) == Some(Word::Left) && !self.calls(&name) => {
                self.span(at)
            }
            // A `right` with nothing before it to bracket.
            TokKind::Name(name) if structural(&name) == Some(Word::Right) && !self.calls(&name) => {
                Err(self.bare_right(at))
            }
            TokKind::Name(name) => {
                self.advance();
                if self.peek_punct() == Some('(') {
                    self.call_form(&name, at)
                } else {
                    Ok(Built::leaf(Node::Ident(name)))
                }
            }
            TokKind::Number(n) => {
                self.advance();
                Ok(Built::leaf(Node::Number(n)))
            }
            TokKind::Text(s) => {
                self.advance();
                Ok(Built::leaf(Node::Text(s)))
            }
            TokKind::Sym(s) => self.symbol_atom(s, at),
            TokKind::Punct(c) if is_open(c) => self.bracket(),
            TokKind::Punct('|') if !self.closes_fence() => self.bar_fence(),
            TokKind::Punct(c) if is_close(c) && self.opens.is_empty() => Err(self.unexpected()),
            _ => Err(self.missing()),
        }
    }

    /// Whether the next token is a `right` that closes something: not a declared
    /// function, called.
    fn at_right(&self) -> bool {
        match self.peek_at(0).map(|t| &t.kind) {
            Some(TokKind::Name(name)) => structural(name) == Some(Word::Right) && !self.calls(name),
            _ => false,
        }
    }

    /// A `right` where an operand is needed: a bad bracket after it is reported first.
    #[cold]
    fn bare_right(&self, at: At) -> Fail {
        match self.peek_at(1).map(|t| &t.kind) {
            Some(TokKind::Punct(c)) if is_close(*c) => self.missing(),
            _ => bad_right(at),
        }
    }

    /// Step over `right` and the bracket after it.
    fn right_bracket(&mut self) -> Res<char> {
        let at = self.here();
        self.advance();
        match self.peek_punct() {
            Some(c) if is_close(c) => {
                self.advance();
                Ok(c)
            }
            _ => Err(bad_right(at)),
        }
    }

    /// `left B` and what it brackets: up to its `right`, or with none, to the end of its
    /// item in a bracket (R1) or of its row at the top (R2). It is not an open bracket,
    /// so a `)` that closes nothing still says so.
    fn span(&mut self, at: At) -> Res {
        self.enter(at)?;
        self.advance();
        let Some(open) = self.peek_punct().filter(|c| is_open(*c)) else {
            return Err(bad_left(at));
        };
        self.advance();
        self.spans += 1;
        let body = if self.in_bracket() {
            self.relation()?
        } else {
            self.span_row()?
        };
        let close = if self.at_right() {
            Some(self.right_bracket()?)
        } else {
            None
        };
        self.spans = self.spans.saturating_sub(1);
        self.leave();
        let node = Node::Delimited {
            open: Some(open),
            close,
            inner: body.node,
        };
        self.built(at, body.height, node)
    }

    /// A span's body at the top of a row: relations with `,` or `;` between them and a
    /// final `.`, as `top` reads them, up to a `right`. No mark may stand in it (R4),
    /// so it leaves `run` and `mark` alone.
    fn span_row(&mut self) -> Res {
        let at = self.here();
        let mut parts = Vec::new();
        let mut height = 0;
        loop {
            let term = self.relation()?;
            height = height.max(term.height);
            splice(&mut parts, *term.node);
            match self.peek_punct() {
                Some(c @ (',' | ';')) => {
                    self.advance();
                    parts.push(Node::Punct(c));
                    if self.peek_at(0).is_none() {
                        break;
                    }
                }
                Some('.') if self.peek_at(1).is_none() => {
                    self.advance();
                    parts.push(Node::Punct('.'));
                    break;
                }
                _ => break,
            }
        }
        if parts.len() == 1
            && let Some(node) = parts.pop()
        {
            return Ok(Built::new(node, height));
        }
        self.built(at, height, Node::Seq(parts))
    }

    /// A lone `right B`, which brackets `before`: its item in a bracket, or the row so
    /// far at the top. Only what may end that item or row may follow it (R3).
    fn lone_right(&mut self, before: Built) -> Res {
        let at = self.here();
        let close = self.right_bracket()?;
        let ends = match self.peek_punct() {
            _ if self.peek_at(0).is_none() => true,
            _ if self.in_bracket() && self.closes_fence() => true,
            Some(c) if self.in_bracket() => matches!(c, ',' | ';') || is_close(c),
            Some('.') => self.peek_at(1).is_none(),
            _ => false,
        };
        if !ends {
            return Err(self.unexpected());
        }
        let node = Node::Delimited {
            open: None,
            close: Some(close),
            inner: before.node,
        };
        self.built(at, before.height, node)
    }

    /// `bold J` and `script L`: one letter, or a digit, in a font. `mono`, `italic` and
    /// `bold` before quoted text set it in a face: `mono "(make-rat"`.
    fn font(&mut self, word: &str, at: At) -> Res {
        self.advance();
        if let Some(TokKind::Text(s)) = self.peek_at(0).map(|t| &t.kind) {
            let face = match word {
                "mono" => Some(TextFace::Mono),
                "italic" => Some(TextFace::Italic),
                "bold" => Some(TextFace::Bold),
                _ => None,
            };
            if let Some(face) = face {
                let text = s.clone();
                self.advance();
                return Ok(Built::leaf(Node::StyledText { face, text }));
            }
        }
        let letter = match self.peek_at(0).map(|t| &t.kind) {
            Some(TokKind::Name(s) | TokKind::Number(s)) => {
                let mut chars = s.chars();
                chars.next().filter(|_| chars.next().is_none())
            }
            _ => None,
        };
        let Some(styled) = letter.and_then(|c| in_font(word, c)) else {
            let msg = "`bold` takes one letter, digit or quoted text, `script` one capital, and `italic` and `mono` one quoted text";
            return Err(fail(codes::BAD_FONT, at, msg));
        };
        let number = letter.is_some_and(|c| c.is_ascii_digit());
        self.advance();
        let text = styled.encode_utf8(&mut [0; 4]).into();
        Ok(Built::leaf(if number {
            Node::Number(text)
        } else {
            Node::Ident(text)
        }))
    }

    fn symbol_atom(&mut self, s: Sym, at: At) -> Res {
        match s.class() {
            _ if has_level(s) => Err(self.missing()),
            // A declared function, called: `postfix` makes the application.
            _ if self.calls(s.name()) => {
                self.advance();
                Ok(Built::leaf(Node::Symbol(s)))
            }
            SymClass::BigOp(op) => {
                self.advance();
                Ok(Built::leaf(Node::BigOp {
                    op,
                    lower: None,
                    upper: None,
                }))
            }
            SymClass::Accent => {
                self.enter(at)?;
                self.advance();
                let base = self.atom()?;
                self.leave();
                let node = Node::Accent {
                    accent: s,
                    base: base.node,
                };
                self.built(at, base.height, node)
            }
            _ if structural(s.name()) == Some(Word::Root) => {
                self.advance();
                self.root(at)
            }
            _ => {
                self.advance();
                Ok(Built::leaf(Node::Symbol(s)))
            }
        }
    }

    fn root(&mut self, at: At) -> Res {
        self.enter(at)?;
        let radicand = if self.peek_punct() == Some('(') {
            let group = self.bracket()?;
            match *group.node {
                // The bar replaces the parentheses.
                Node::Fence { items, seps, .. } => Built::new(weave(items, seps), group.height),
                node => Built::new(node, group.height),
            }
        } else {
            let atom = self.atom()?;
            let atom = self.primed(atom)?;
            if matches!(self.peek_punct(), Some('_' | '^')) {
                let msg = "does the script go under the root? Write `sqrt(x_1)` or `(sqrt x)_1`";
                return Err(fail(codes::AMBIGUOUS_ROOT, self.here(), msg));
            }
            atom
        };
        self.leave();
        self.built(at, radicand.height, Node::Sqrt(radicand.node))
    }

    /// `(`, `[` or `{` through its partner.
    fn bracket(&mut self) -> Res {
        let at = self.here();
        let Some(open) = self.peek_punct() else {
            return Err(self.missing());
        };
        self.enter(at)?;
        self.advance();
        self.opens.push(at);
        // Fences pair within the current bracket.
        let outer = self.fence.take();
        let body = self.items()?;
        self.fence = outer;
        let close = partner(open);
        match self.peek_punct() {
            None if self.peek_at(0).is_none() => return Err(unclosed(open, at)),
            Some(c) if c == close => self.advance(),
            Some(c) if is_close(c) => return Err(mismatched(open, c, self.here())),
            _ => return Err(self.unexpected()),
        }
        self.opens.pop();
        self.leave();
        let Items {
            items,
            seps,
            height,
        } = body;
        self.built(
            at,
            height,
            Node::Fence {
                open,
                close,
                items,
                seps,
            },
        )
    }

    /// Whether the next two tokens are `|`s that touch: together, one `‖`.
    fn at_double_bar(&self) -> bool {
        match (self.peek_at(0), self.peek_at(1)) {
            (Some(a), Some(b)) => {
                a.kind == TokKind::Punct('|') && b.kind == TokKind::Punct('|') && b.glued
            }
            _ => false,
        }
    }

    fn closes_fence(&self) -> bool {
        match self.fence {
            Some(('|', _)) => self.peek_punct() == Some('|'),
            Some(_) => self.at_double_bar(),
            None => false,
        }
    }

    fn bar_fence(&mut self) -> Res {
        let mut at = self.here();
        let bar = if self.at_double_bar() { '‖' } else { '|' };
        // A `||` opens as one bracket, so it is located as one: both bars.
        if bar == '‖'
            && let Some(second) = self.peek_at(1)
            && second.origin == at.origin
        {
            at.span.end = second.span.end;
        }
        self.enter(at)?;
        self.advance();
        if bar == '‖' {
            self.advance();
        }
        let outer = self.fence.replace((bar, at));
        let body = self.items()?;
        if !self.closes_fence() {
            return Err(match self.peek_punct() {
                Some(c) if is_close(c) && self.opens.is_empty() => self.unexpected(),
                Some('.') => self.unexpected(),
                _ => unclosed(bar, at),
            });
        }
        self.fence = outer;
        self.advance();
        if bar == '‖' {
            self.advance();
        }
        self.leave();
        let Items {
            items,
            seps,
            height,
        } = body;
        self.built(
            at,
            height,
            Node::Fence {
                open: bar,
                close: bar,
                items,
                seps,
            },
        )
    }

    /// `name(`: a structural form if `name` is one, and otherwise a plain name that
    /// leaves the `(` for the level above.
    fn call_form(&mut self, name: &str, at: At) -> Res {
        if self.defs.is_function(name) {
            return Ok(Built::leaf(Node::Ident(name.into())));
        }
        let kind = match structural(name) {
            Some(Word::Stack(kind)) => kind,
            Some(Word::Fence(bar)) => return self.call_fence(bar, at),
            Some(Word::Frac) => return self.call_frac(at),
            _ => return Ok(Built::leaf(Node::Ident(name.into()))),
        };
        self.enter(at)?;
        let Built { node, height } = self.bracket()?;
        self.leave();
        let Node::Fence { items, .. } = *node else {
            return Ok(Built { node, height });
        };
        let rows = match kind {
            StackKind::Row => vec![items],
            StackKind::Matrix | StackKind::Cases => {
                let mut rows = Vec::with_capacity(items.len());
                for item in items {
                    match item {
                        Node::Fence {
                            open: '(', items, ..
                        } => rows.push(items),
                        _ => {
                            let msg = match kind {
                                StackKind::Cases => "each row of `cases` is a parenthesised group",
                                _ => "each row of a matrix is a parenthesised group",
                            };
                            return Err(fail(codes::BAD_MATRIX_ROW, at, msg));
                        }
                    }
                }
                rows
            }
            StackKind::Col | StackKind::Pile => items.into_iter().map(|i| vec![i]).collect(),
        };
        Ok(Built::new(Node::Stack { kind, rows }, height))
    }

    /// `frac(…)`: the one fraction inside, as an atom with no parentheses.
    fn call_frac(&mut self, at: At) -> Res {
        let msg = "`frac(…)` holds one fraction built with `/`, like `frac(x/3)`";
        self.enter(at)?;
        let Built { node, height } = self.bracket()?;
        self.leave();
        let node = match *node {
            Node::Fence {
                mut items, seps, ..
            } if items.len() == 1 && seps.is_empty() => items.pop(),
            _ => None,
        };
        match node {
            Some(frac @ Node::Frac { .. })
                if !matches!(self.peek_punct(), Some('\'' | '_' | '^' | '!')) =>
            {
                Ok(Built::new(frac, height))
            }
            _ => Err(fail(codes::BAD_FRAC, at, msg)),
        }
    }

    /// `abs(…)` and `norm(…)`: fences that may nest.
    fn call_fence(&mut self, bar: char, at: At) -> Res {
        self.enter(at)?;
        let Built { node, height } = self.bracket()?;
        self.leave();
        let node = match *node {
            Node::Fence { items, seps, .. } => Node::Fence {
                open: bar,
                close: bar,
                items,
                seps,
            },
            other => other,
        };
        Ok(Built::new(node, height))
    }
}
