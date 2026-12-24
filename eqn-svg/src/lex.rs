//! Hand-written lexer (notation rules, section 1).

use crate::codes;
use crate::symbols::{Sym, symbol, symbol_char};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use figure_base::{Code, Diagnostic, Limits, Origin, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokKind {
    Name(String),
    Number(String),
    /// Contents of a quoted string, without the quotes.
    Text(String),
    Sym(Sym),
    Newline,
    /// One of `( ) [ ] { } ⟨ ⟩ , ; . _ ^ / ' | !`.
    Punct(char),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokKind,
    pub span: Span,
    /// The text `span` is in.
    pub origin: Origin,
    /// How many expansions this token came through: 0 in the expression itself.
    pub level: u32,
    /// Whether it touches the token before it in the stream. This outlives
    /// expansion, where two spans that meet may come from different places.
    pub glued: bool,
}

impl Token {
    pub fn at(&self) -> At {
        At {
            origin: self.origin,
            span: self.span,
        }
    }
}

/// A place in one of the texts behind a token stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At {
    pub origin: Origin,
    pub span: Span,
}

fn sp(start: usize, end: usize) -> Span {
    Span {
        start: start as u32,
        end: end as u32,
    }
}

fn err(code: Code, span: Span, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::error(code, Origin(0), span, msg)
}

/// `limit.input`, at `max_input_bytes..len`: `len` is the length of `source` clamped to
/// `u32::MAX`, and each end is rounded down to a char boundary.
fn input_too_large(source: &str, limits: &Limits) -> Diagnostic {
    let down = |n: usize| {
        (0..=n.min(source.len()))
            .rev()
            .find(|&i| source.is_char_boundary(i))
    };
    let start = down(limits.max_input_bytes as usize).unwrap_or(0);
    let end = down(source.len().min(u32::MAX as usize)).unwrap_or(0);
    err(
        codes::LIMIT_INPUT,
        sp(start, end),
        format!("the text is larger than {} bytes", limits.max_input_bytes),
    )
}

/// What [`scan`] found: one lexeme, before any text is read or word looked up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lexeme {
    /// `\n`, `\r\n` or a lone `\r`.
    Newline,
    /// Any other whitespace character.
    Space,
    /// A run of ASCII letters: a name, or a symbol spelled in letters.
    Word,
    /// Digits, and a dot and more digits when a digit follows the dot.
    Number,
    /// `"`, which opens a text. The caller finds its end.
    Quote,
    /// A symbol written by characters other than letters: an operator or relation such as
    /// `+`, `<=` or `...`, or a Unicode symbol such as `≤`. A symbol spelled in
    /// letters is a `Word`: the caller looks it up.
    Sym(Sym),
    /// One of `( ) [ ] { } ⟨ ⟩ , ; . _ ^ / ' |`, with `′` as `'`, and the words
    /// `langle` and `rangle` as `⟨` and `⟩`.
    Punct(char),
    /// `″` or `‴`: two or three primes in one character.
    Primes(u8),
    /// `‖`: two bars in one character.
    DoubleBar,
    /// `:` touching a brace, which would make a marker of the format (outline 2.1).
    ReservedColon,
    /// A character the notation has no use for.
    Bad(char),
}

/// The lexeme that starts at byte `i` of `source`, and the byte just past it, or
/// `None` at the end. `i` must be a char boundary; the end is one too. The lexer and
/// `highlight` both read characters through this.
pub(crate) fn scan(source: &str, i: usize) -> Option<(Lexeme, usize)> {
    let rest = source.get(i..)?;
    let c = rest.chars().next()?;
    let mut end = i + c.len_utf8();
    let after = &source[end..];
    let run = |from: usize, f: fn(&u8) -> bool| {
        from + source.as_bytes()[from..]
            .iter()
            .take_while(|b| f(b))
            .count()
    };
    let lexeme = match c {
        '\n' => Lexeme::Newline,
        '\r' => {
            if after.starts_with('\n') {
                end += 1;
            }
            Lexeme::Newline
        }
        c if c.is_whitespace() => Lexeme::Space,
        'a'..='z' | 'A'..='Z' => {
            end = run(end, u8::is_ascii_alphabetic);
            match &source[i..end] {
                "langle" => Lexeme::Punct('⟨'),
                "rangle" => Lexeme::Punct('⟩'),
                _ => Lexeme::Word,
            }
        }
        '0'..='9' => {
            end = run(end, u8::is_ascii_digit);
            // A dot is part of the number only when a digit follows it.
            if source[end..].starts_with('.')
                && source[end + 1..].starts_with(|d: char| d.is_ascii_digit())
            {
                end = run(end + 1, u8::is_ascii_digit);
            }
            Lexeme::Number
        }
        '"' => Lexeme::Quote,
        '.' if after.starts_with("..") => {
            end += 2;
            sym_or_bad("...", c)
        }
        '/' if after.starts_with('/') => {
            end += 1;
            sym_or_bad("//", c)
        }
        ':' if source[..i].ends_with('{') || after.starts_with('}') => Lexeme::ReservedColon,
        '(' | ')' | '[' | ']' | '{' | '}' | '⟨' | '⟩' | ',' | ';' | '.' | '_' | '^' | '/'
        | '\'' | '|' => Lexeme::Punct(c),
        '′' => Lexeme::Punct('\''),
        '″' => Lexeme::Primes(2),
        '‴' => Lexeme::Primes(3),
        '‖' => Lexeme::DoubleBar,
        '+' | '*' | '@' | '=' | '<' | '>' | '-' | '!' => {
            let two = match (c, after.chars().next()) {
                ('-', Some('>')) => Some("->"),
                ('+', Some('-')) => Some("+-"),
                ('<', Some('=')) => Some("<="),
                ('>', Some('=')) => Some(">="),
                ('!', Some('=')) => Some("!="),
                _ => None,
            };
            match two {
                Some(s) => {
                    end += 1;
                    sym_or_bad(s, c)
                }
                None if c == '!' => Lexeme::Punct('!'),
                None => sym_or_bad(c.encode_utf8(&mut [0; 4]), c),
            }
        }
        c => symbol_char(c).map_or(Lexeme::Bad(c), Lexeme::Sym),
    };
    Some((lexeme, end))
}

/// The symbol spelled `name`, which the table always has; `c` is its first character.
fn sym_or_bad(name: &str, c: char) -> Lexeme {
    symbol(name).map_or(Lexeme::Bad(c), Lexeme::Sym)
}

/// The end of a reserved sequence whose `:` ends at `end`: past a `}` after it too.
/// `highlight` marks the sequence by the same rule, so the two cannot part.
pub(crate) fn reserved_end(source: &str, end: usize) -> usize {
    if source[end..].starts_with('}') {
        end + 1
    } else {
        end
    }
}

#[cold]
fn reserved_colon(span: Span) -> Diagnostic {
    err(
        codes::RESERVED_SEQUENCE,
        span,
        "`:` must not touch a brace, which would make `{:` or `:}`",
    )
}

/// Lex `source`. Spans are byte offsets on char boundaries.
///
/// `||` is two adjacent `Punct('|')` tokens. The single character `‖` gives the
/// same two tokens, the first spanning the character and the second empty at its
/// end, so adjacency (`a.end == b.start`) holds. The primes `″` and `‴` give two
/// and three `Punct('\'')` tokens, each spanning the whole character.
pub fn lex(source: &str, limits: &Limits) -> Result<Vec<Token>, Vec<Diagnostic>> {
    if source.len() > limits.max_input_bytes as usize {
        return Err(alloc::vec![input_too_large(source, limits)]);
    }
    // Never reached: `max_input_bytes` is a `u32`, so the check above refuses first.
    // Kept only to hold the code `eqn.source-too-large` in the catalogue.
    if source.len() > u32::MAX as usize {
        return Err(alloc::vec![err(
            codes::SOURCE_TOO_LARGE,
            sp(0, 0),
            "source is larger than 4 GiB"
        )]);
    }
    let max = limits.max_tokens as usize;
    let mut toks: Vec<Token> = Vec::new();
    let mut errs: Vec<Diagnostic> = Vec::new();
    let mut i = 0;

    while let Some((lexeme, mut end)) = scan(source, i) {
        let mut push: [Option<(TokKind, Span)>; 3] = [None, None, None];
        let mut kind: Option<TokKind> = None;
        match lexeme {
            Lexeme::Newline => kind = Some(TokKind::Newline),
            Lexeme::Space => {}
            Lexeme::Word => {
                let word = &source[i..end];
                kind = Some(match symbol(word) {
                    Some(s) => TokKind::Sym(s),
                    None => TokKind::Name(word.into()),
                });
            }
            Lexeme::Number => kind = Some(TokKind::Number(source[i..end].into())),
            Lexeme::Quote => match source[end..].find('"') {
                Some(at) => {
                    let j = end + at;
                    end = j + 1;
                    let text = &source[i + 1..j];
                    if let Some(at) = text.find(['\n', '\r']) {
                        let at = i + 1 + at;
                        let wide = if source[at..].starts_with("\r\n") {
                            2
                        } else {
                            1
                        };
                        errs.push(err(
                            codes::NEWLINE_IN_TEXT,
                            sp(at, at + wide),
                            "quoted text must stay on one line",
                        ));
                    }
                    if text.contains("{:") || text.contains(":}") {
                        errs.push(err(
                            codes::RESERVED_SEQUENCE,
                            sp(i, end),
                            "quoted text must not contain `{:` or `:}`",
                        ));
                    }
                    kind = Some(TokKind::Text(text.into()));
                }
                None => {
                    errs.push(err(
                        codes::UNCLOSED_TEXT,
                        sp(i, source.len()),
                        "quoted text is not closed",
                    ));
                    break;
                }
            },
            Lexeme::Sym(s) => kind = Some(TokKind::Sym(s)),
            // `{:` or `{:}`, read from its brace: the whole sequence is one lexeme, as
            // `highlight` marks it, and holds no token.
            Lexeme::Punct('{') if source[end..].starts_with(':') => {
                let stop = reserved_end(source, end + 1);
                errs.push(reserved_colon(sp(i, stop)));
                end = stop;
            }
            Lexeme::Punct(c) => kind = Some(TokKind::Punct(c)),
            Lexeme::Primes(n) => {
                for slot in push.iter_mut().take(n as usize) {
                    *slot = Some((TokKind::Punct('\''), sp(i, end)));
                }
            }
            Lexeme::DoubleBar => {
                push[0] = Some((TokKind::Punct('|'), sp(i, end)));
                push[1] = Some((TokKind::Punct('|'), sp(end, end)));
            }
            Lexeme::ReservedColon => {
                // `:}`, its brace included; a `{:` was read from its brace, above.
                let stop = reserved_end(source, end);
                errs.push(reserved_colon(sp(i, stop)));
                end = stop;
            }
            Lexeme::Bad(c) => errs.push(err(
                codes::BAD_CHAR,
                sp(i, end),
                format!("unexpected character `{c}`"),
            )),
        }
        let items = push
            .into_iter()
            .flatten()
            .chain(kind.map(|k| (k, sp(i, end))));
        for (k, span) in items {
            if toks.len() >= max {
                errs.push(err(
                    codes::LIMIT_TOKENS,
                    span,
                    format!("more than {} tokens", limits.max_tokens),
                ));
                return Err(errs);
            }
            let glued = toks
                .last()
                .is_some_and(|t| t.kind != TokKind::Newline && t.span.end == span.start);
            toks.push(Token {
                kind: k,
                span,
                origin: Origin(0),
                level: 0,
                glued,
            });
        }
        i = end;
    }
    if errs.is_empty() { Ok(toks) } else { Err(errs) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_input_returns_before_lexing() {
        // Lexed, each `$` would be an error of its own.
        let source = "$".repeat(2 * 1024 * 1024);
        let errs = lex(&source, &Limits::default()).unwrap_err();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].code.0, "limit.input");
    }
}
