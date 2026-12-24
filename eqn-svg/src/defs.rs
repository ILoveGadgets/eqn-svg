//! `function`, `operator` and `define` (notation rules, section 8).
//!
//! `compile` reads the statements, and `expand` replaces each use of a macro in a
//! token stream, before parsing. Expansion works on tokens, not trees: a body is
//! re-read in place at each use, and so are the arguments in it.
//!
//! Three things keep a hostile definition in bounds. Every token written counts
//! against `max_tokens`, as it is written, whatever later replaces it, and before
//! anything is allocated for it. Expansions nest no deeper than `max_depth`, which
//! also ends a call that feeds itself, as `define w(x) { x(x) }` does in `w(w)`:
//! that has no cycle of names. And the search for cycles keeps its own stack,
//! because a chain of definitions can be far longer than any recursion can be.

use crate::codes;
use crate::lex::{At, TokKind, Token, lex};
use crate::parse::{Fail, err, fail, is_close, is_open, mismatched, partner, unclosed};
use crate::rows::{fence_bar, is_mark_word, is_newline, one_sided, pop_fences, step};
use crate::symbols::{Word, is_font_word, is_upright_fn, structural};
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;
use figure_base::{Diagnostic, Limits, Location, Origin, Outcome, Output, Severity, Span};

/// Compiled definitions. They hold no state of a parse, so one set may serve many
/// parses at once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Defs {
    names: BTreeMap<String, Def>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Def {
    /// The name, in its statement.
    at: At,
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Function,
    /// A letter that acts on the term after it, as `D` does.
    Operator,
    /// Never with an empty body, and `params` is 0 when there are no parentheses.
    Macro {
        params: usize,
        body: Vec<Piece>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Tok(Token),
    Param(usize),
}

/// The word a token spells, if it can name a definition: a name, or a symbol
/// written in letters, whichever way the symbol was spelled in the source.
fn word(tok: &Token) -> Option<&str> {
    match &tok.kind {
        TokKind::Name(name) => Some(name),
        TokKind::Sym(s) if s.name().bytes().all(|b| b.is_ascii_alphabetic()) => Some(s.name()),
        _ => None,
    }
}

/// The statement a token opens, if it is `define`, `function` or `operator`.
fn keyword(tok: &Token) -> Option<Word> {
    match &tok.kind {
        TokKind::Name(name) => {
            structural(name).filter(|w| matches!(w, Word::Define | Word::Function | Word::Operator))
        }
        _ => None,
    }
}

fn is_keyword(tok: &Token) -> bool {
    keyword(tok).is_some()
}

#[cold]
fn bad(at: At, msg: &str) -> Fail {
    fail(codes::BAD_DEF, at, msg)
}

/// Report a lexer's diagnostics against the text it was given.
fn in_origin(mut diag: Diagnostic, origin: Origin) -> Diagnostic {
    if let Location::Source { origin: o, .. } = &mut diag.location {
        *o = origin;
    }
    diag
}

impl Defs {
    /// No definitions. It cannot fail, and a source parsed against it can use only the
    /// notation's own words.
    pub fn empty() -> Defs {
        Defs::default()
    }

    /// Compiles definitions: `package` sources first, then `document` sources, each
    /// tagged with the caller's origin. A document definition may override a package one;
    /// a duplicate within either layer is an error, and the note after it locates the
    /// first definition.
    ///
    /// The result holds no parse state, so one value serves many parses, on many threads.
    ///
    /// # Errors
    ///
    /// `Err` holds every error found, each located in the text it came from by its origin.
    /// These may fire:
    ///
    /// - `eqn.bad-def`, `eqn.duplicate-def` and `eqn.def-cycle`;
    /// - the lexical codes (`eqn.bad-char`, `eqn.unclosed-text`, `eqn.newline-in-text`,
    ///   `eqn.reserved-sequence`);
    /// - `eqn.unclosed-group`, for a body whose `{` is never closed;
    /// - `limit.input` for any one text over `max_input_bytes`, refused before it is
    ///   lexed; `limit.tokens` for a text that lexes to more than `max_tokens`.
    ///
    /// Brackets inside a body, calls and expansion are checked only when a source uses
    /// the definition, so `eqn.mismatched-close`, `eqn.unmatched-close`,
    /// `eqn.missing-operand`, `eqn.bad-args` and `limit.depth` come from [`parse`](crate::parse()),
    /// not from here. `eqn.source-too-large` and `limit.steps` cannot fire here either.
    ///
    /// # Example
    ///
    /// ```
    /// use eqn_svg::{parse, Defs, Limits, Origin, Style};
    ///
    /// let limits = Limits::default();
    /// let defs = Defs::compile(&[], &[(Origin(1), "define half(x) { (x)/2 }")], &limits)
    ///     .unwrap()
    ///     .value;
    /// let expr = parse(&defs, "half(a+b)", Style::Inline, &limits).unwrap().value;
    /// assert_eq!(expr.to_text(), "(a+b)/2");
    ///
    /// // A name defined twice in one layer is an error.
    /// let twice = [(Origin(2), "define h { 1 }\ndefine h { 2 }")];
    /// let errs = Defs::compile(&[], &twice, &limits).unwrap_err();
    /// assert!(errs.iter().any(|d| d.code == eqn_svg::codes::DUPLICATE_DEF));
    /// ```
    pub fn compile(
        package: &[(Origin, &str)],
        document: &[(Origin, &str)],
        limits: &Limits,
    ) -> Outcome<Defs> {
        let mut errs = Vec::new();
        let mut names = layer(package, limits, &mut errs);
        names.extend(layer(document, limits, &mut errs));
        if errs.is_empty()
            && let Some(cycle) = find_cycle(&names)
        {
            errs.push(cycle);
        }
        if errs.is_empty() {
            Ok(Output {
                value: Defs { names },
                warnings: Vec::new(),
            })
        } else {
            Err(errs)
        }
    }

    pub(crate) fn is_function(&self, name: &str) -> bool {
        matches!(
            self.names.get(name),
            Some(Def {
                kind: Kind::Function,
                ..
            })
        )
    }

    pub(crate) fn is_operator(&self, name: &str) -> bool {
        matches!(
            self.names.get(name),
            Some(Def {
                kind: Kind::Operator,
                ..
            })
        )
    }

    fn macro_for(&self, tok: &Token) -> Option<(usize, &[Piece])> {
        match self.names.get(word(tok)?) {
            Some(Def {
                kind: Kind::Macro { params, body },
                ..
            }) => Some((*params, body)),
            _ => None,
        }
    }

    /// Replace every use of a macro in `toks`.
    pub(crate) fn expand(&self, toks: Vec<Token>, limits: &Limits) -> Result<Vec<Token>, Fail> {
        // The source is charged as it is read, like everything an expansion writes.
        let mut sum = 0_u64;
        for tok in &toks {
            sum = sum.saturating_add(charge(tok));
            if sum > u64::from(limits.max_tokens) {
                let msg = format!("more than {} tokens", limits.max_tokens);
                return Err(fail(codes::LIMIT_TOKENS, tok.at(), &msg));
            }
        }
        let mut run = Expansion {
            defs: self,
            out: Vec::with_capacity(toks.len()),
            written: sum,
            limits,
            cut: false,
            marks: Vec::new(),
            seen: 0,
        };
        run.read(&toks, 0)?;
        Ok(run.out)
    }
}

// Compiling.

fn layer(
    sources: &[(Origin, &str)],
    limits: &Limits,
    errs: &mut Vec<Diagnostic>,
) -> BTreeMap<String, Def> {
    let mut names = BTreeMap::new();
    for &(origin, source) in sources {
        let mut toks = match lex(source, limits) {
            Ok(toks) => toks,
            Err(found) => {
                errs.extend(found.into_iter().map(|d| in_origin(d, origin)));
                continue;
            }
        };
        for tok in &mut toks {
            tok.origin = origin;
        }
        let len = source.len() as u32;
        let end = At {
            origin,
            span: Span {
                start: len,
                end: len,
            },
        };
        let mut reader = Reader {
            toks: &toks,
            pos: 0,
            end,
            names: &mut names,
            errs,
        };
        reader.statements();
    }
    names
}

struct Reader<'a, 'b> {
    toks: &'a [Token],
    pos: usize,
    end: At,
    names: &'b mut BTreeMap<String, Def>,
    errs: &'b mut Vec<Diagnostic>,
}

impl Reader<'_, '_> {
    fn peek(&self) -> Option<&Token> {
        self.toks.get(self.pos)
    }

    /// Where the next token is: at a newline, the end of the line, an empty span where
    /// the newline starts, as a row of a source that runs out is located.
    fn here(&self) -> At {
        match self.peek() {
            Some(t) if t.kind == TokKind::Newline => At {
                origin: t.origin,
                span: Span {
                    start: t.span.start,
                    end: t.span.start,
                },
            },
            t => t.map_or(self.end, Token::at),
        }
    }

    fn advance(&mut self) {
        self.pos = self.pos.saturating_add(1);
    }

    /// Step over `punct` if it is next.
    fn accept(&mut self, punct: char) -> bool {
        let found = self.peek().is_some_and(|t| t.kind == TokKind::Punct(punct));
        if found {
            self.advance();
        }
        found
    }

    fn statements(&mut self) {
        while let Some(tok) = self.peek() {
            if tok.kind == TokKind::Newline {
                self.advance();
            } else if let Err(diag) = self.statement() {
                self.errs.push(*diag);
                self.resume();
            }
        }
    }

    /// After a bad statement, go on from the next line that begins one, so that the
    /// rest of a bad body is not reported line by line.
    fn resume(&mut self) {
        while let Some(tok) = self.peek() {
            let newline = tok.kind == TokKind::Newline;
            self.advance();
            if newline && self.peek().is_some_and(is_keyword) {
                return;
            }
        }
    }

    fn statement(&mut self) -> Result<(), Fail> {
        let at = self.here();
        match self.peek() {
            Some(t) if keyword(t) == Some(Word::Function) => self.function(at),
            Some(t) if keyword(t) == Some(Word::Define) => self.define(),
            Some(t) if keyword(t) == Some(Word::Operator) => self.operator(at),
            _ => Err(bad(
                at,
                "a definition begins with `function`, `operator` or `define`",
            )),
        }
    }

    fn function(&mut self, keyword: At) -> Result<(), Fail> {
        self.advance();
        if self.at_line_end() {
            return Err(bad(keyword, "`function` needs at least one name"));
        }
        while !self.at_line_end() {
            let at = self.here();
            let name = self.name("`function` is followed only by names")?;
            self.add(
                name,
                Def {
                    at,
                    kind: Kind::Function,
                },
            );
        }
        Ok(())
    }

    fn operator(&mut self, keyword: At) -> Result<(), Fail> {
        self.advance();
        if self.at_line_end() {
            return Err(bad(keyword, "`operator` needs at least one name"));
        }
        while !self.at_line_end() {
            let at = self.here();
            let symbol = self
                .peek()
                .is_some_and(|t| matches!(t.kind, TokKind::Sym(_)));
            let name = self.name("`operator` is followed only by names")?;
            if symbol || is_font_word(&name) || is_upright_fn(&name) || is_mark_word(&name) {
                return Err(bad(
                    at,
                    &format!("`{name}` has a role of its own, which `operator` cannot change"),
                ));
            }
            self.add(
                name,
                Def {
                    at,
                    kind: Kind::Operator,
                },
            );
        }
        Ok(())
    }

    fn define(&mut self) -> Result<(), Fail> {
        self.advance();
        let at = self.here();
        let name = self.name("`define` is followed by a name, which is letters only")?;
        let params = self.params()?;
        let open = self.here();
        if !self.accept('{') {
            return Err(bad(
                open,
                "a name is letters only, and its body follows in braces",
            ));
        }
        let body = self.body(open, &params)?;
        if !self.at_line_end() {
            return Err(bad(
                self.here(),
                "nothing may follow a definition on its line",
            ));
        }
        self.add(
            name,
            Def {
                at,
                kind: Kind::Macro {
                    params: params.len(),
                    body,
                },
            },
        );
        Ok(())
    }

    fn at_line_end(&self) -> bool {
        self.peek().is_none_or(|t| t.kind == TokKind::Newline)
    }

    fn name(&mut self, msg: &str) -> Result<String, Fail> {
        let Some(name) = self.peek().and_then(word).map(String::from) else {
            return Err(bad(self.here(), msg));
        };
        let mut at = self.here();
        self.advance();
        // Digits or letters glued on, as in `a0`, were meant as part of the name: the
        // error covers all of what was written.
        let mut glued = false;
        while let Some(t) = self.peek().filter(|t| {
            t.glued
                && t.origin == at.origin
                && matches!(t.kind, TokKind::Name(_) | TokKind::Number(_))
        }) {
            at.span.end = t.span.end;
            glued = true;
            self.advance();
        }
        if glued {
            return Err(bad(at, "a name is letters only"));
        }
        Ok(name)
    }

    /// `(a, b)`, or nothing.
    fn params(&mut self) -> Result<Vec<String>, Fail> {
        let mut params = Vec::new();
        if !self.accept('(') {
            return Ok(params);
        }
        loop {
            let at = self.here();
            let param = self.name("each parameter is a name")?;
            if params.contains(&param) {
                return Err(bad(at, "this parameter is named twice"));
            }
            params.push(param);
            if self.accept(')') {
                return Ok(params);
            }
            if !self.accept(',') {
                return Err(bad(
                    self.here(),
                    "parameters are parted by `,` and closed by `)`",
                ));
            }
        }
    }

    /// Up to the `}` that matches `open`. Newlines in a body are whitespace.
    fn body(&mut self, open: At, params: &[String]) -> Result<Vec<Piece>, Fail> {
        let mut body = Vec::new();
        let mut depth = 0_u32;
        loop {
            let Some(tok) = self.peek() else {
                return Err(unclosed('{', open));
            };
            if let Some(bracket) = one_sided(&Defs::empty(), self.toks, self.pos) {
                // The bracket after `left` or `right` is the word's own: it neither
                // opens nor closes a group.
                while self.pos <= bracket {
                    if let Some(t) = self.peek().filter(|t| t.kind != TokKind::Newline) {
                        let param = word(t).and_then(|w| params.iter().position(|p| p == w));
                        body.push(param.map_or_else(|| Piece::Tok(t.clone()), Piece::Param));
                    }
                    self.advance();
                }
                continue;
            }
            match tok.kind {
                TokKind::Punct('}') if depth == 0 => break,
                TokKind::Punct('}') => depth -= 1,
                TokKind::Punct('{') => depth += 1,
                _ => {}
            }
            if tok.kind != TokKind::Newline {
                let param = word(tok).and_then(|w| params.iter().position(|p| p == w));
                body.push(param.map_or_else(|| Piece::Tok(tok.clone()), Piece::Param));
            }
            self.advance();
        }
        if body.is_empty() {
            return Err(bad(self.here(), "a definition needs a body"));
        }
        self.advance();
        Ok(body)
    }

    fn add(&mut self, name: String, def: Def) {
        let Some(first) = self.names.get(&name) else {
            self.names.insert(name, def);
            return;
        };
        let Origin(origin) = first.at.origin;
        let msg = format!("`{name}` is defined twice: first in origin {origin}");
        self.errs.push(err(codes::DUPLICATE_DEF, def.at, msg));
        let note = format!("the first definition of `{name}`");
        let first = err(codes::DUPLICATE_DEF, first.at, note);
        self.errs.push(Diagnostic {
            severity: Severity::Note,
            ..first
        });
    }
}

fn body_of(def: &Def) -> &[Piece] {
    match &def.kind {
        Kind::Macro { body, .. } => body,
        Kind::Function | Kind::Operator => &[],
    }
}

/// The first cycle in name order, as a diagnostic. A depth-first search, with the
/// path as an explicit stack. `on_path` holds each name reached: true while it is on
/// the path, and false once everything under it is known to be clear.
fn find_cycle(names: &BTreeMap<String, Def>) -> Option<Diagnostic> {
    let mut on_path: BTreeMap<&str, bool> = BTreeMap::new();
    for (start, def) in names {
        if on_path.contains_key(start.as_str()) {
            continue;
        }
        on_path.insert(start, true);
        let mut path = vec![(start.as_str(), body_of(def).iter())];
        while let Some((name, rest)) = path.last_mut() {
            let name: &str = name;
            let next = rest.find_map(|piece| match piece {
                Piece::Tok(tok) => names.get_key_value(word(tok)?),
                Piece::Param(_) => None,
            });
            let Some((used, def)) = next else {
                on_path.insert(name, false);
                path.pop();
                continue;
            };
            match on_path.get(used.as_str()) {
                Some(true) => return Some(cycle(used, def.at, &path)),
                Some(false) => {}
                None => {
                    on_path.insert(used, true);
                    path.push((used, body_of(def).iter()));
                }
            }
        }
    }
    None
}

fn cycle(used: &str, at: At, path: &[(&str, core::slice::Iter<'_, Piece>)]) -> Diagnostic {
    let names = path.iter().map(|p| p.0).skip_while(|n| *n != used);
    let mut chain = String::new();
    for name in names {
        chain.push_str(name);
        chain.push_str(" -> ");
    }
    chain.push_str(used);
    err(
        codes::DEF_CYCLE,
        at,
        format!("these definitions use each other: {chain}"),
    )
}

// Expanding.

/// The arguments of the call whose `(`, at `paren`, comes just before index `start`,
/// and the index after its `)`. A `,` parts them only outside every bracket and fence,
/// and fences pair as the parser pairs them.
fn scan_args(
    defs: &Defs,
    toks: &[Token],
    mut start: usize,
    paren: At,
) -> Result<(Vec<Range<usize>>, usize), Fail> {
    let mut args = Vec::new();
    let mut open_marks = vec!['('];
    let mut i = start;
    while let Some(tok) = toks.get(i) {
        let at = i;
        i += 1;
        if let Some(bracket) = one_sided(defs, toks, at) {
            // The bracket after `left` or `right` is the word's own.
            i = bracket + 1;
            continue;
        }
        let TokKind::Punct(c) = tok.kind else {
            continue;
        };
        match c {
            c if is_open(c) => open_marks.push(c),
            c if is_close(c) => {
                // A fence still open here is the parser's to report.
                pop_fences(&mut open_marks);
                match open_marks.pop() {
                    Some(mark) if partner(mark) == c => {}
                    Some(mark) => return Err(mismatched(mark, c, tok.at())),
                    None => {}
                }
                if open_marks.is_empty() {
                    args.push(start..at);
                    return Ok((args, i));
                }
            }
            '|' => i = fence_bar(&mut open_marks, toks, i),
            ',' if open_marks.len() == 1 => {
                args.push(start..at);
                start = i;
            }
            _ => {}
        }
    }
    Err(unclosed('(', paren))
}

/// What a token written by expansion counts against `max_tokens`: one, and one more
/// for each 64 bytes of its name, number or text. A long string repeated by a macro is
/// then charged for every copy, and the memory expanded stays within about
/// 64 bytes per counted token.
fn charge(tok: &Token) -> u64 {
    let payload = match &tok.kind {
        TokKind::Name(s) | TokKind::Number(s) | TokKind::Text(s) => s.len(),
        _ => 0,
    };
    1 + (payload / 64) as u64
}

struct Expansion<'a> {
    defs: &'a Defs,
    out: Vec<Token>,
    /// Every token written so far, in the source and by each expansion, including
    /// those that a later expansion replaced, each at its `charge`.
    written: u64,
    limits: &'a Limits,
    /// Whether a seam comes before the next token, so that it touches nothing.
    cut: bool,
    /// The brackets and fences open after the first `seen` tokens of `out`.
    marks: Vec<char>,
    seen: usize,
}

impl Expansion<'_> {
    /// Whether a bracket or fence is open at the end of `out`, as expanded so far.
    fn inside_brackets(&mut self) -> bool {
        while self.seen < self.out.len() {
            self.seen = step(self.defs, &mut self.marks, &self.out, self.seen);
        }
        !self.marks.is_empty()
    }

    /// The index of the `(` of a call whose name comes before `next`, if there is one.
    /// A newline inside brackets is whitespace; outside them it ends the row.
    fn call_paren(&mut self, toks: &[Token], next: usize) -> Option<usize> {
        let rest = toks.get(next..)?;
        let skip = match rest.first() {
            Some(t) if is_newline(t) && self.inside_brackets() => {
                rest.iter().position(|t| !is_newline(t))?
            }
            _ => 0,
        };
        let open = next.saturating_add(skip);
        toks.get(open)
            .filter(|t| t.kind == TokKind::Punct('('))
            .map(|_| open)
    }

    /// Copy `toks`, through `level` expansions so far, replacing each use of a macro.
    fn read(&mut self, toks: &[Token], level: u32) -> Result<(), Fail> {
        let mut i = 0;
        while let Some(tok) = toks.get(i) {
            let next = i.saturating_add(1);
            let found = self.defs.macro_for(tok);
            let paren = match found {
                Some((params, _)) if params > 0 => self.call_paren(toks, next),
                _ => None,
            };
            let paren = paren.and_then(|open| Some((open, toks.get(open)?)));
            i = match (found, paren) {
                (Some((0, body)), _) => {
                    self.splice_in(tok, body, toks, &[], level)?;
                    next
                }
                (Some((params, body)), Some((open, paren))) => {
                    let (args, after) =
                        scan_args(self.defs, toks, open.saturating_add(1), paren.at())?;
                    check_args(tok, params, &args, toks)?;
                    self.splice_in(tok, body, toks, &args, level)?;
                    after
                }
                _ => {
                    let mut tok = tok.clone();
                    tok.level = level;
                    tok.glued = tok.glued && !self.cut;
                    self.cut = false;
                    self.out.push(tok);
                    next
                }
            };
        }
        Ok(())
    }

    /// Write out the body for one call, and read it in turn. Only a token read here
    /// can be a macro's name, so a call and its arguments must be in one stream.
    fn splice_in(
        &mut self,
        call: &Token,
        body: &[Piece],
        toks: &[Token],
        args: &[Range<usize>],
        level: u32,
    ) -> Result<(), Fail> {
        if level >= self.limits.max_depth {
            let msg = format!(
                "definitions nested more than {} deep",
                self.limits.max_depth
            );
            return Err(fail(codes::LIMIT_DEPTH, call.at(), &msg));
        }
        // A newline in an argument is whitespace, and its brackets stay behind.
        let arg = |i: usize| {
            let toks = args.get(i).and_then(|r| toks.get(r.clone())).unwrap_or(&[]);
            toks.iter().filter(|t| !is_newline(t))
        };
        // Counted once per argument, so a body that repeats a long one stays cheap
        // to reject.
        let lens: Vec<u64> = (0..args.len()).map(|i| arg(i).map(charge).sum()).collect();
        let size = body.iter().fold(0_u64, |n, piece| {
            n.saturating_add(match piece {
                Piece::Tok(t) => charge(t),
                Piece::Param(i) => lens.get(*i).copied().unwrap_or(0),
            })
        });
        self.written = self.written.saturating_add(size);
        if self.written > u64::from(self.limits.max_tokens) {
            let msg = format!("more than {} tokens", self.limits.max_tokens);
            return Err(fail(codes::LIMIT_TOKENS, call.at(), &msg));
        }
        let mut spliced = Vec::new();
        let mut cut = false;
        for piece in body {
            match piece {
                Piece::Tok(tok) => {
                    spliced.push(tok.clone());
                    if cut && let Some(last) = spliced.last_mut() {
                        last.glued = false;
                    }
                    cut = false;
                }
                Piece::Param(i) => {
                    let first = spliced.len();
                    spliced.extend(arg(*i).cloned());
                    if let Some(tok) = spliced.get_mut(first) {
                        tok.glued = false;
                    }
                    cut = true;
                }
            }
        }
        self.cut = true;
        self.read(&spliced, level.saturating_add(1))?;
        self.cut = true;
        Ok(())
    }
}

fn check_args(
    call: &Token,
    params: usize,
    args: &[Range<usize>],
    toks: &[Token],
) -> Result<(), Fail> {
    if args.len() != params {
        let msg = format!("this takes {params} arguments, not {}", args.len());
        return Err(fail(codes::BAD_ARGS, call.at(), &msg));
    }
    let blank = |r: &&Range<usize>| {
        toks.get((*r).clone())
            .is_none_or(|a| a.iter().all(is_newline))
    };
    match args.iter().find(blank) {
        Some(empty) => {
            let at = toks.get(empty.end).map_or(call.at(), Token::at);
            Err(Box::new(err(
                codes::MISSING_OPERAND,
                at,
                "an argument is needed here",
            )))
        }
        None => Ok(()),
    }
}
