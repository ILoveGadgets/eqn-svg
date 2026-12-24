//! Text for a terminal, after BCCB's D67: what a person reads carries no control
//! character. A source, a definitions file and a file's name are untrusted, and a
//! terminal obeys what it is sent.
//!
//! A control character, U+0000 to U+001F or U+007F, is shown as its picture, U+2400
//! to U+2421, and one from U+0080 to U+009F as U+FFFD: one character for one, so
//! that columns stay where they were. [`field`] pictures every one of them, line
//! feeds, carriage returns and tabs included, for text that must stay on its line:
//! a message, a file's name, an argument. [`excerpt`] keeps the line feeds, the tabs
//! and the carriage return of each CRLF, for a document shown on a terminal, so that
//! its lines are its own. A carriage return alone is pictured.
//!
//! The binaries decide when to clean. A report is always cleaned; a document on
//! standard output is exact, byte for byte, unless standard output is a terminal
//! ([`document`]).

use alloc::borrow::Cow;
use alloc::string::String;

/// The picture of control character `c`, or `None` if `c` is not one.
fn picture(c: char) -> Option<char> {
    match c {
        '\u{0}'..='\u{1f}' => char::from_u32(0x2400 + c as u32),
        '\u{7f}' => Some('\u{2421}'),
        '\u{80}'..='\u{9f}' => Some('\u{fffd}'),
        _ => None,
    }
}

/// `s` with every control character replaced by `keep`'s choice: `keep(s, i, c)` is
/// true to keep control character `c` at byte `i` as it is. Borrowed when nothing
/// changes.
fn cleaned(s: &str, keep: impl Fn(&str, usize, char) -> bool) -> Cow<'_, str> {
    let changes = |(i, c): (usize, char)| picture(c).is_some() && !keep(s, i, c);
    if !s.char_indices().any(changes) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 8);
    for (i, c) in s.char_indices() {
        match picture(c) {
            Some(p) if !keep(s, i, c) => out.push(p),
            _ => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// Text that must stay on its line: a message, a file's name, an argument. Every
/// control character is pictured, line feeds, carriage returns and tabs too.
pub fn field(s: &str) -> Cow<'_, str> {
    cleaned(s, |_, _, _| false)
}

/// A document shown on a terminal. Line feeds, tabs and the carriage return of
/// each CRLF stay as they are; every other control character is pictured, a
/// carriage return alone included.
pub fn excerpt(s: &str) -> Cow<'_, str> {
    cleaned(s, |s, i, c| match c {
        '\n' | '\t' => true,
        '\r' => s.as_bytes().get(i + 1) == Some(&b'\n'),
        _ => false,
    })
}

/// A document for standard output: exact when it goes to a pipe or a file, and
/// cleaned as an excerpt when `on_terminal`.
pub fn document(s: &str, on_terminal: bool) -> Cow<'_, str> {
    if on_terminal {
        excerpt(s)
    } else {
        Cow::Borrowed(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_range_boundary() {
        for (c, want) in [
            ('\u{0}', '\u{2400}'),
            ('\u{1b}', '\u{241b}'),
            ('\u{1f}', '\u{241f}'),
            ('\u{20}', '\u{20}'),
            ('\u{7e}', '\u{7e}'),
            ('\u{7f}', '\u{2421}'),
            ('\u{80}', '\u{fffd}'),
            ('\u{9f}', '\u{fffd}'),
            ('\u{a0}', '\u{a0}'),
        ] {
            let s = alloc::format!("a{c}b");
            let w = alloc::format!("a{want}b");
            assert_eq!(field(&s), w, "U+{:04X}", c as u32);
            assert_eq!(excerpt(&s), w, "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn one_character_for_one() {
        let s: String = (0u32..=0xa0).filter_map(char::from_u32).collect();
        assert_eq!(field(&s).chars().count(), s.chars().count());
        assert_eq!(excerpt(&s).chars().count(), s.chars().count());
        assert!(!field(&s).chars().any(char::is_control));
        let kept: String = excerpt(&s).chars().filter(|c| c.is_control()).collect();
        assert_eq!(kept, "\t\n");
    }

    #[test]
    fn a_field_stays_on_its_line() {
        assert_eq!(
            field("a\nb\rc\td\r\ne"),
            "a\u{240a}b\u{240d}c\u{2409}d\u{240d}\u{240a}e"
        );
    }

    #[test]
    fn an_excerpt_keeps_its_lines() {
        assert_eq!(excerpt("a\nb\tc"), "a\nb\tc");
        // The CR of a CRLF stays; a CR alone, or before another CR, is pictured.
        assert_eq!(excerpt("a\r\nb"), "a\r\nb");
        assert_eq!(excerpt("a\rb"), "a\u{240d}b");
        assert_eq!(excerpt("a\r"), "a\u{240d}");
        assert_eq!(excerpt("a\r\r\nb"), "a\u{240d}\r\nb");
        assert_eq!(excerpt("\u{1b}[2J\n"), "\u{241b}[2J\n");
    }

    #[test]
    fn clean_text_is_borrowed() {
        assert!(matches!(field("x\u{a0}y \u{2400}"), Cow::Borrowed(_)));
        assert!(matches!(excerpt("x\ny\r\n"), Cow::Borrowed(_)));
        assert!(matches!(excerpt("x\u{7}"), Cow::Owned(_)));
    }

    #[test]
    fn a_document_is_exact_off_a_terminal() {
        let s = "a\u{1b}[2J\rb\n";
        assert_eq!(document(s, false), s);
        assert_eq!(document(s, true), "a\u{241b}[2J\u{240d}b\n");
    }
}
