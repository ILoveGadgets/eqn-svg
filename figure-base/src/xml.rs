//! XML text escaping.

use alloc::string::String;

/// Escapes text for XML content or attributes. A carriage return is written `&#13;`, so
/// that a parser's line-end normalisation cannot turn it into a line feed. Characters
/// XML 1.0 cannot carry are dropped.
pub fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\r' => out.push_str("&#13;"),
            '\t' | '\n' => out.push(c),
            '\u{0}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {}
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        assert_eq!(escape_xml("a<b&\"c'"), "a&lt;b&amp;&quot;c&apos;");
        assert_eq!(escape_xml("x\u{0}y\u{1b}z"), "xyz");
        assert_eq!(escape_xml("a\tb\nc\rd>"), "a\tb\nc&#13;d&gt;");
    }
}
