//! Which font each token is set in: the one rule that layout and MathML share.
//!
//! A single letter is italic and any other name upright (notation rules §1). A
//! `bold` letter or digit is set in the bold face, drawn as its plain ASCII form,
//! since that is what the bold face has. A `script` capital keeps its own character
//! and is set upright, from the maths font, which has the script alphabet. Small
//! Greek is italic like any letter, and capital Greek upright, as in the book.

use crate::symbols::{Sym, SymClass, in_font};
use figure_base::FontRole;

/// The plain letter or digit of a `bold` character, if `c` is one.
pub(crate) fn bold_plain(c: char) -> Option<char> {
    ('A'..='Z')
        .chain('a'..='z')
        .chain('0'..='9')
        .find(|&p| in_font("bold", p) == Some(c))
}

/// The plain capital of a `script` character, if `c` is one.
pub(crate) fn script_plain(c: char) -> Option<char> {
    ('A'..='Z').find(|&p| in_font("script", p) == Some(c))
}

fn is_script(c: char) -> bool {
    script_plain(c).is_some()
}

/// The one character of `name`, if it has exactly one.
pub(crate) fn only_char(name: &str) -> Option<char> {
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

/// The face a name is set in.
pub(crate) fn ident_role(name: &str) -> FontRole {
    match only_char(name) {
        Some(c) if bold_plain(c).is_some() => FontRole::MathBold,
        Some(c) if is_script(c) => FontRole::MathUpright,
        Some(_) => FontRole::MathItalic,
        None => FontRole::MathUpright,
    }
}

/// The face a number is set in: upright, or bold for `bold 1`.
pub(crate) fn number_role(text: &str) -> FontRole {
    match only_char(text) {
        Some(c) if bold_plain(c).is_some() => FontRole::MathBold,
        _ => FontRole::MathUpright,
    }
}

/// The face a symbol is set in. Letters are italic or upright as above, and every
/// other symbol comes from the maths font.
pub(crate) fn symbol_role(s: Sym) -> FontRole {
    if s.is_upright_letter() {
        FontRole::MathUpright
    } else if s.class() == SymClass::Ordinary && s.glyph().is_alphabetic() {
        FontRole::MathItalic
    } else {
        FontRole::MathSymbol
    }
}

/// What is drawn for a name or number set in its face: a bold character becomes its
/// plain form, and anything else is drawn as written.
pub(crate) fn drawn(text: &str) -> &str {
    const PLAIN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let plain = only_char(text).and_then(bold_plain);
    match plain.and_then(|p| PLAIN.find(p)) {
        Some(at) => PLAIN.get(at..at + 1).unwrap_or(text),
        None => text,
    }
}

/// The `mathvariant` an `mi` holding `name` must state, beyond MathML's default of
/// italic for one character and upright for more. A bold or script character carries
/// its own style, so it states none.
pub(crate) fn mathvariant(name: &str) -> Option<&'static str> {
    if only_char(name).is_some_and(|c| bold_plain(c).is_some() || is_script(c)) {
        return None;
    }
    let default = match only_char(name) {
        Some(_) => FontRole::MathItalic,
        None => FontRole::MathUpright,
    };
    variant(ident_role(name), default)
}

/// The `mathvariant` an `mi` holding a symbol's one character must state.
pub(crate) fn symbol_mathvariant(s: Sym) -> Option<&'static str> {
    match symbol_role(s) {
        // A symbol that is not a letter is drawn as it is.
        FontRole::MathSymbol => None,
        role => variant(role, FontRole::MathItalic),
    }
}

fn variant(role: FontRole, default: FontRole) -> Option<&'static str> {
    if role == default {
        return None;
    }
    match role {
        FontRole::MathItalic => Some("italic"),
        FontRole::MathUpright => Some("normal"),
        FontRole::MathBold => Some("bold"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbols::symbol;

    #[test]
    fn names_take_their_faces() {
        assert_eq!(ident_role("x"), FontRole::MathItalic);
        assert_eq!(ident_role("D"), FontRole::MathItalic);
        assert_eq!(ident_role("sin"), FontRole::MathUpright);
        assert_eq!(ident_role("foo"), FontRole::MathUpright);
        assert_eq!(ident_role("𝐉"), FontRole::MathBold);
        assert_eq!(ident_role("𝐳"), FontRole::MathBold);
        assert_eq!(ident_role("𝒫"), FontRole::MathUpright);
        assert_eq!(ident_role("ℒ"), FontRole::MathUpright);
        assert_eq!(number_role("12"), FontRole::MathUpright);
        assert_eq!(number_role("𝟏"), FontRole::MathBold);
    }

    #[test]
    fn symbols_take_their_faces() {
        let role = |n: &str| symbol_role(symbol(n).unwrap());
        assert_eq!(role("alpha"), FontRole::MathItalic);
        assert_eq!(role("Omega"), FontRole::MathUpright);
        for n in ["oo", "nabla", "del", "+", "=", "...", "star", "sum"] {
            assert_eq!(role(n), FontRole::MathSymbol, "{n}");
        }
    }

    #[test]
    fn bold_is_drawn_plain() {
        assert_eq!(drawn("𝐉"), "J");
        assert_eq!(drawn("𝐳"), "z");
        assert_eq!(drawn("𝟏"), "1");
        assert_eq!(drawn("𝒫"), "𝒫");
        assert_eq!(drawn("sin"), "sin");
        assert_eq!(drawn("x"), "x");
    }

    #[test]
    fn variants_are_only_the_departures() {
        for name in ["x", "D", "sin", "foo", "𝐉", "𝒫", "ℒ"] {
            assert_eq!(mathvariant(name), None, "{name}");
        }
        assert_eq!(symbol_mathvariant(symbol("Omega").unwrap()), Some("normal"));
        assert_eq!(symbol_mathvariant(symbol("alpha").unwrap()), None);
        assert_eq!(symbol_mathvariant(symbol("oo").unwrap()), None);
    }
}
