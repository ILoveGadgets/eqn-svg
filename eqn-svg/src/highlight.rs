//! Syntax classes for an editor: `highlight` reads a source, or a defs text, a
//! character at a time through the lexer's own scanner, and never fails.

use crate::lex::{Lexeme, reserved_end, scan};
use crate::symbols::{Sym, SymClass, Word, structural, symbol};
use alloc::vec::Vec;
use figure_base::Span;

/// The class of one highlighted span of a source.
///
/// The classes are lexical, as [`highlight`] explains, and the enum is
/// `#[non_exhaustive]`: a `match` needs a wildcard arm, so that a class added later does
/// not break it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TokenClass {
    /// A single letter, as `x`, or the letter after `bold` or `script`.
    Variable,
    /// Any other word that is neither a symbol nor a structural word.
    Name,
    /// Digits, with a fraction when a digit follows the dot.
    Number,
    /// A quoted text, with its quotes.
    Text,
    /// A word or character of the symbol table, Greek included, and `/`.
    Symbol,
    /// A structural word: `sqrt`, `col`, `row`, `pile`, `matrix`, `cases`, `left`,
    /// `right`, `mark`, `lineup`, `bold`, `script`, `italic`, `mono`, `abs`, `norm`,
    /// `frac`, the upright function names such as `sin`, `define`, `function`,
    /// `operator`, and the accent words.
    Keyword,
    /// `( ) [ ] { } ⟨ ⟩ |` and `‖`, and the words `langle` and `rangle`. Each `|` of
    /// `||` is a span of its own.
    Bracket,
    /// `,`, `;` and `.`.
    Punctuation,
    /// `_`, `^`, `'` and the primes `′ ″ ‴`.
    Script,
    /// What the lexer would refuse as a lexical error: a character the notation has no
    /// use for, a text that is not closed on its line (from its quote to the end of
    /// the line), and the reserved sequences `{:` and `:}`, in a text or out of one.
    ///
    /// `highlight` applies no limits, so a refusal that comes from a limit (`limit.input`,
    /// `limit.tokens`, `limit.depth`) has no `Error` span, and nor has a parse error such
    /// as an unclosed bracket: only the lexical errors above are marked.
    Error,
}

/// The syntax classes of `source`, for an editor.
///
/// Classing is lexical. Each span is classed by its own characters and the symbol and
/// word tables, and ignores the context around it: `col` is a `Keyword` even without a
/// `(`, a word that a `define` has made into something else is still classed as it is
/// in the notation, and `x` is a `Variable` wherever it stands.
///
/// The spans ascend, never overlap, lie on char boundaries, and together cover every
/// non-whitespace character exactly once; whitespace is not reported, except inside
/// a text or an error. It never fails, applies no limit and does no expansion, and
/// its work and output are linear in `source.len()`. A defs text is highlighted
/// too: `define`, `function` and `operator` are keywords.
///
/// The one bound is that of a [`Span`]: a source longer than `u32::MAX` bytes gives
/// one `Error` span from 0 to `u32::MAX`, cut down to a char boundary.
///
/// # Example
///
/// ```
/// use eqn_svg::{highlight, TokenClass};
///
/// let spans = highlight("sqrt x_1");
/// let classes: Vec<TokenClass> = spans.iter().map(|s| s.1).collect();
/// assert_eq!(
///     classes,
///     [TokenClass::Keyword, TokenClass::Variable, TokenClass::Script, TokenClass::Number]
/// );
/// assert_eq!((spans[0].0.start, spans[0].0.end), (0, 4));
/// ```
pub fn highlight(source: &str) -> Vec<(Span, TokenClass)> {
    highlight_within(source, u32::MAX as usize)
}

/// `highlight`, with spans that may reach `max` bytes; `max` is at most `u32::MAX`.
fn highlight_within(source: &str, max: usize) -> Vec<(Span, TokenClass)> {
    let mut out = Vec::new();
    if source.len() > max {
        let end = (0..=max).rev().find(|&i| source.is_char_boundary(i));
        if let Some(end) = end.filter(|&e| e > 0) {
            out.push((span(0, end), TokenClass::Error));
        }
        return out;
    }
    let mut i = 0;
    while let Some((lexeme, end)) = scan(source, i) {
        let (end, class) = match lexeme {
            Lexeme::Newline | Lexeme::Space => (end, None),
            Lexeme::Word => (end, Some(word_class(&source[i..end]))),
            Lexeme::Number => (end, Some(TokenClass::Number)),
            Lexeme::Quote => text(source, end),
            Lexeme::Sym(s) => (end, Some(sym_class(s))),
            Lexeme::Punct('{') if source[end..].starts_with(':') => {
                (reserved_end(source, end + 1), Some(TokenClass::Error))
            }
            Lexeme::Punct(c) => (end, Some(punct_class(c))),
            Lexeme::Primes(_) => (end, Some(TokenClass::Script)),
            Lexeme::DoubleBar => (end, Some(TokenClass::Bracket)),
            Lexeme::ReservedColon => (reserved_end(source, end), Some(TokenClass::Error)),
            Lexeme::Bad(_) => (end, Some(TokenClass::Error)),
        };
        if let Some(class) = class {
            out.push((span(i, end), class));
        }
        i = end;
    }
    out
}

fn span(start: usize, end: usize) -> Span {
    Span {
        start: start as u32,
        end: end as u32,
    }
}

/// The text whose quote ends at `from`: up to its closing quote, or, unclosed, to
/// the end of its line. A text holding `{:` or `:}` is an error, as in the lexer.
fn text(source: &str, from: usize) -> (usize, Option<TokenClass>) {
    let rest = &source[from..];
    match rest.find(['"', '\n', '\r']) {
        Some(at) if rest[at..].starts_with('"') => {
            let inside = &rest[..at];
            let class = if inside.contains("{:") || inside.contains(":}") {
                TokenClass::Error
            } else {
                TokenClass::Text
            };
            (from + at + 1, Some(class))
        }
        Some(at) => (from + at, Some(TokenClass::Error)),
        None => (source.len(), Some(TokenClass::Error)),
    }
}

fn word_class(word: &str) -> TokenClass {
    if structural(word).is_some() {
        return TokenClass::Keyword;
    }
    match symbol(word) {
        Some(s) => sym_class(s),
        None if word.len() == 1 => TokenClass::Variable,
        None => TokenClass::Name,
    }
}

/// `sqrt` and the accents are keywords however they are spelled; every other entry
/// of the symbol table is a symbol.
fn sym_class(s: Sym) -> TokenClass {
    if s.class() == SymClass::Accent || structural(s.name()) == Some(Word::Root) {
        TokenClass::Keyword
    } else {
        TokenClass::Symbol
    }
}

fn punct_class(c: char) -> TokenClass {
    match c {
        '(' | ')' | '[' | ']' | '{' | '}' | '⟨' | '⟩' | '|' => TokenClass::Bracket,
        ',' | ';' | '.' => TokenClass::Punctuation,
        '_' | '^' | '\'' => TokenClass::Script,
        _ => TokenClass::Symbol,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_source_is_one_error() {
        // Four bytes allowed: the cut falls inside `é` and is rounded down to 3.
        let spans = highlight_within("abcé", 4);
        assert_eq!(spans, [(span(0, 3), TokenClass::Error)]);
        assert_eq!(highlight_within("ab c", 4).len(), 2);
        // A cut that rounds down to nothing gives no empty span.
        assert!(highlight_within("é", 1).is_empty());
    }
}
