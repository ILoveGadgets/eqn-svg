//! Display rows (notation rules, section 7).
//!
//! A newline starts a row only outside every bracket and fence, judged after
//! expansion, because a body is read as if typed there and its brackets count.
//! Expansion keeps newlines but takes them out of arguments, whose brackets go with
//! the call, and a body has none, so a macro cannot add a row. `drop_inner_newlines`
//! then removes those that are whitespace, and what is left parts the rows.

use crate::ast::{Node, Row};
use crate::defs::Defs;
use crate::lex::{TokKind, Token};
use crate::parse::{is_close, is_open};
use crate::symbols::{SymClass, Word, structural};
use alloc::vec::Vec;

pub(crate) fn is_newline(tok: &Token) -> bool {
    tok.kind == TokKind::Newline
}

/// Whether `word` is the alignment marker, or its synonym.
pub(crate) fn is_mark_word(word: &str) -> bool {
    structural(word) == Some(Word::Mark)
}

/// Open or close a fence for the `|` before index `i`, pairing as the parser does: a
/// fence closes before a new one opens, and two `|` that touch are one `‖`. Gives the
/// index after the fence's mark. `marks` holds the open brackets and fences.
pub(crate) fn fence_bar(marks: &mut Vec<char>, toks: &[Token], i: usize) -> usize {
    let double = toks
        .get(i)
        .is_some_and(|t| t.kind == TokKind::Punct('|') && t.glued);
    let after = if double { i.saturating_add(1) } else { i };
    match marks.last() {
        Some('|') => {
            marks.pop();
            i
        }
        Some('‖') if double => {
            marks.pop();
            after
        }
        _ => {
            marks.push(if double { '‖' } else { '|' });
            after
        }
    }
}

/// A closing bracket ends any fence still open inside it.
pub(crate) fn pop_fences(marks: &mut Vec<char>) {
    while matches!(marks.last(), Some('|' | '‖')) {
        marks.pop();
    }
}

/// The index of the first token from `i` on that is not a newline.
fn skip_newlines(toks: &[Token], mut i: usize) -> usize {
    while toks.get(i).is_some_and(is_newline) {
        i = i.saturating_add(1);
    }
    i
}

/// Whether the name at `i` is a declared function, called: a `(` comes next, past any
/// newlines, which are whitespace inside brackets. The parser and the scanners share
/// this, so they cannot disagree on what a word means.
pub(crate) fn is_call(defs: &Defs, name: &str, toks: &[Token], i: usize) -> bool {
    defs.is_function(name)
        && toks
            .get(skip_newlines(toks, i.saturating_add(1)))
            .is_some_and(|t| t.kind == TokKind::Punct('('))
}

/// The index of the bracket that belongs to the `left` or `right` at `i`, if that is
/// what it is (a declared function called is not). The bracket neither opens nor
/// closes a group of its own: a lone `right }` has no `left` to pair with.
pub(crate) fn one_sided(defs: &Defs, toks: &[Token], i: usize) -> Option<usize> {
    let TokKind::Name(name) = &toks.get(i)?.kind else {
        return None;
    };
    let word = structural(name).filter(|w| matches!(w, Word::Left | Word::Right))?;
    if is_call(defs, name, toks, i) {
        return None;
    }
    let at = skip_newlines(toks, i.saturating_add(1));
    let ok = match (word, &toks.get(at)?.kind) {
        (Word::Left, &TokKind::Punct(c)) => is_open(c),
        (Word::Right, &TokKind::Punct(c)) => is_close(c),
        _ => false,
    };
    ok.then_some(at)
}

/// Note the token at `i` in `marks`, and give the index after it. A bracket that does
/// not pair is the parser's to report.
pub(crate) fn step(defs: &Defs, marks: &mut Vec<char>, toks: &[Token], i: usize) -> usize {
    let next = i.saturating_add(1);
    if let Some(bracket) = one_sided(defs, toks, i) {
        return bracket.saturating_add(1);
    }
    match toks.get(i).map(|t| &t.kind) {
        Some(TokKind::Punct('|')) => return fence_bar(marks, toks, next),
        Some(&TokKind::Punct(c)) if is_open(c) => marks.push(c),
        Some(&TokKind::Punct(c)) if is_close(c) => {
            pop_fences(marks);
            marks.pop();
        }
        _ => {}
    }
    next
}

/// `toks` without the newlines inside brackets and fences, where they are whitespace.
pub(crate) fn drop_inner_newlines(defs: &Defs, toks: Vec<Token>) -> Vec<Token> {
    let mut marks = Vec::new();
    let mut out = Vec::with_capacity(toks.len());
    let mut i = 0;
    while let Some(tok) = toks.get(i) {
        if is_newline(tok) && !marks.is_empty() {
            i = i.saturating_add(1);
            continue;
        }
        let inside = !marks.is_empty();
        let next = step(defs, &mut marks, &toks, i);
        // `left` may reach over newlines to its bracket; inside brackets they are whitespace.
        out.extend(
            toks.get(i..next)
                .unwrap_or(&[])
                .iter()
                .filter(|t| !(inside && is_newline(t)))
                .cloned(),
        );
        i = next;
    }
    out
}

/// The index of the first relation in a row's top-level `Seq`. A `Symbol` may also be
/// a term, such as `alpha`, so this goes by class.
pub(crate) fn first_relation(node: &Node) -> Option<usize> {
    let Node::Seq(items) = node else {
        return None;
    };
    items
        .iter()
        .position(|n| matches!(n, Node::Symbol(s) if s.class() == SymClass::Relation))
}

/// A row's `Seq` cut at its alignment point: what is left of the relation, which may
/// be nothing, and the rest from the relation on.
pub(crate) fn split(row: &Row) -> Option<(&[Node], &[Node])> {
    let Node::Seq(items) = &row.node else {
        return None;
    };
    items.split_at_checked(row.mark?)
}

fn ends_in_full_stop(row: &Row) -> bool {
    matches!(&row.node, Node::Seq(items) if matches!(items.last(), Some(Node::Punct('.'))))
}

/// For each row, whether it is a continuation with a right-hand side to continue: the
/// row before has one, or continues one, and does not end the sentence. A continuation
/// that has its own relation aligns there instead, like any row with one.
pub(crate) fn anchored(rows: &[Row]) -> Vec<bool> {
    let mut offered = false;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let sits = offered && row.continuation && row.mark.is_none();
        out.push(sits);
        offered = (sits || row.mark.is_some()) && !ends_in_full_stop(row);
    }
    out
}
