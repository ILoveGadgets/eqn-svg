//! `terminal::field`, `excerpt` and `document` of any UTF-8 text, against D67 written
//! out here on its own: each character maps to one, a C0 control or DEL to its
//! picture (U+2400 to U+2421) and a C1 control to U+FFFD, except that an excerpt keeps
//! LF, TAB and the CR of each CRLF. So no output holds a control the rule pictures.
#![no_main]

use eqn_svg::terminal::{document, excerpt, field};
use libfuzzer_sys::fuzz_target;

/// D67's picture of `c`, or `None` if `c` is not a control character.
fn picture(c: char) -> Option<char> {
    match c as u32 {
        n @ 0..=0x1f => char::from_u32(0x2400 + n),
        0x7f => Some('\u{2421}'),
        0x80..=0x9f => Some('\u{fffd}'),
        _ => None,
    }
}

/// `s` as D67 shows it: everything pictured, or, for an excerpt, all but LF, TAB and
/// the CR of a CRLF.
fn expected(s: &str, excerpt: bool) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let kept = excerpt
            && match c {
                '\n' | '\t' => true,
                '\r' => chars.peek() == Some(&'\n'),
                _ => false,
            };
        out.push(if kept { c } else { picture(c).unwrap_or(c) });
    }
    out
}

/// No control character the rule pictures is left in `out`.
fn clean(out: &str, excerpt: bool) -> Result<(), String> {
    let mut chars = out.chars().peekable();
    while let Some(c) = chars.next() {
        let allowed = excerpt
            && match c {
                '\n' | '\t' => true,
                '\r' => chars.peek() == Some(&'\n'),
                _ => false,
            };
        if picture(c).is_some() && !allowed {
            return Err(format!("U+{:04X} left in {out:?}", c as u32));
        }
    }
    Ok(())
}

fuzz_target!(|data: &[u8]| {
    let Ok(s) = core::str::from_utf8(data) else {
        return;
    };
    let outputs = [
        ("field", field(s), false),
        ("excerpt", excerpt(s), true),
        ("document on a terminal", document(s, true), true),
    ];
    for (name, out, keeps_lines) in &outputs {
        if let Err(e) = clean(out, *keeps_lines) {
            panic!("{name}: {e}");
        }
        assert_eq!(
            **out,
            expected(s, *keeps_lines),
            "{name} of {s:?} breaks D67"
        );
        assert_eq!(
            out.chars().count(),
            s.chars().count(),
            "{name}: not one for one"
        );
    }
    assert_eq!(
        document(s, false),
        s,
        "a document off a terminal must be exact"
    );
});
