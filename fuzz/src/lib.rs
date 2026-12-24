//! What the fuzz targets share: the invariant checkers of eqn-svg's property tests,
//! included by `#[path]` so that a property test and a fuzz target cannot disagree
//! about what "correct" means, the decoding of each target's input, and the scenes
//! built by `arbitrary` ([`scene`]).
//!
//! `fuzz/README.md` gives each target's input format; `fuzz/seed.py` writes seeds in
//! the same formats.

#[path = "../../eqn-svg/tests/common/invariants.rs"]
pub mod invariants;

pub mod scene;

use eqn_svg::{Limits, Origin, Style, TokenClass, highlight};

/// A pipeline input: the first byte chooses the [`Style`] (even inline, odd display),
/// and the rest, which must be UTF-8, is a document defs text, a NUL, then the source.
/// With no NUL the rest is the source, with no defs text.
pub struct PipelineInput<'a> {
    /// Inline or display.
    pub style: Style,
    /// The document defs text, as `Origin(1)`, when there is one.
    pub defs: Option<&'a str>,
    /// The source, `Origin(0)`.
    pub source: &'a str,
}

impl<'a> PipelineInput<'a> {
    /// `data` decoded, or `None` for an empty input or one that is not UTF-8 after its
    /// first byte.
    pub fn decode(data: &'a [u8]) -> Option<PipelineInput<'a>> {
        let (&first, rest) = data.split_first()?;
        let rest = core::str::from_utf8(rest).ok()?;
        let style = if first & 1 == 0 {
            Style::Inline
        } else {
            Style::Display
        };
        let (defs, source) = match rest.split_once('\0') {
            Some((defs, source)) => (Some(defs), source),
            None => (None, rest),
        };
        Some(PipelineInput {
            style,
            defs,
            source,
        })
    }

    /// The defs texts as `check_all` takes them.
    pub fn defs_texts(&self) -> Vec<(Origin, &'a str)> {
        self.defs.map(|d| (Origin(1), d)).into_iter().collect()
    }
}

/// Counts the inputs a target runs and those that pass `ok`, and prints the share to
/// standard error at every power of two from 1,024 inputs, when `EQN_FUZZ_STATS` is
/// set. So a run can show how many of its inputs reach a successful parse (Review
/// Focus 5), at no cost when it is not asked for: `ok` is called only then.
pub fn tally(ok: impl FnOnce() -> bool) {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static ON: OnceLock<bool> = OnceLock::new();
    static RUN: AtomicU64 = AtomicU64::new(0);
    static OK: AtomicU64 = AtomicU64::new(0);
    if !*ON.get_or_init(|| std::env::var_os("EQN_FUZZ_STATS").is_some()) {
        return;
    }
    let ok = if ok() {
        OK.fetch_add(1, Relaxed) + 1
    } else {
        OK.load(Relaxed)
    };
    let run = RUN.fetch_add(1, Relaxed) + 1;
    if run >= 1024 && run.is_power_of_two() {
        eprintln!(
            "eqn-fuzz stats: {ok} of {run} inputs pass ({:.1}%)",
            100.0 * ok as f64 / run as f64
        );
    }
}

/// What stands in for each byte of an invalid UTF-8 sequence when [`repair_utf8`]
/// mends it: characters of the notation, so that a mended input still lexes, chosen by
/// the byte so that the mutator's choice still matters.
pub(crate) const MENDS: &[u8] = b"abxyz0123+-=*/^_()[]{},. ";

/// Mends `data[..size]` for a target that wants UTF-8 after a header of `header`
/// bytes, which it leaves alone: each byte of an invalid sequence is replaced by a
/// character of the notation, one byte for one, and the whole is cut to `max_size` on
/// a char boundary. Returns the new size. A custom mutator calls it after libFuzzer's
/// own mutation, so that no input is lost to a target's early return for bad UTF-8.
pub fn repair_utf8(data: &mut [u8], size: usize, max_size: usize, header: usize) -> usize {
    let size = size.min(data.len());
    let head = header.min(size);
    let mut out = Vec::with_capacity(size - head);
    let mut rest = &data[head..size];
    while !rest.is_empty() {
        match core::str::from_utf8(rest) {
            Ok(_) => {
                out.extend_from_slice(rest);
                break;
            }
            Err(e) => {
                let good = e.valid_up_to();
                let bad = e.error_len().unwrap_or(rest.len() - good);
                out.extend_from_slice(&rest[..good]);
                out.extend(
                    rest[good..good + bad]
                        .iter()
                        .map(|b| MENDS[*b as usize % MENDS.len()]),
                );
                rest = &rest[good + bad..];
            }
        }
    }
    let room = max_size.min(data.len()).saturating_sub(head);
    let mut cut = out.len().min(room);
    while cut > 0 && cut < out.len() && (out[cut] & 0xC0) == 0x80 {
        cut -= 1;
    }
    data[head..head + cut].copy_from_slice(&out[..cut]);
    head + cut
}

/// Whether `c` is a character the lexer refuses as `eqn.bad-char`, by `highlight`,
/// which marks the same characters as errors. NUL, the separator of a pipeline input,
/// is never one here.
fn is_bad_char(c: char) -> bool {
    let mut buf = [0; 4];
    c != '\0'
        && c != '"'
        && highlight(c.encode_utf8(&mut buf))
            .first()
            .is_some_and(|(_, class)| *class == TokenClass::Error)
}

/// Replaces each character after `header` that the lexer refuses with a character of
/// the notation, chosen by its first byte, and returns the new size, which is never
/// larger. A quoted text is left alone, since the lexer takes any character there: a
/// text runs, as the lexer reads it, from a quote to the next, on whatever line. NULs
/// stay, so a pipeline input keeps its split, and each part starts outside a text.
pub fn mend_bad_chars(data: &mut [u8], size: usize, header: usize) -> usize {
    let head = header.min(size);
    let Ok(text) = core::str::from_utf8(&data[head..size]) else {
        return size;
    };
    let mut out = Vec::with_capacity(text.len());
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\0' => quoted = false,
            _ => {}
        }
        if quoted || !is_bad_char(c) {
            let mut buf = [0; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        } else {
            out.push(MENDS[(c as usize) % MENDS.len()]);
        }
    }
    data[head..head + out.len()].copy_from_slice(&out);
    head + out.len()
}

/// The custom mutator of a target whose input is UTF-8 after `header` bytes:
/// libFuzzer's own mutation, then [`repair_utf8`], and on three mutations in four (by
/// `seed`) [`mend_bad_chars`] too, so that most inputs get past the lexer while some
/// still bring it a bad character.
///
/// A custom mutator turns off libFuzzer's `-len_control`, which lets inputs grow only
/// slowly, and then inputs soon reach `-max_len` (4096 by default), far past the
/// corpus's (375 bytes at most), and a long mutated input is seldom notation that
/// parses. So most mutations may grow an input by at most a quarter, and to 256 bytes
/// at least. One in sixteen (by other bits of `seed`) may grow it to `max_size`, so
/// that long inputs are still tried.
pub fn mutate_utf8(
    data: &mut [u8],
    size: usize,
    max_size: usize,
    seed: u32,
    header: usize,
) -> usize {
    mutate_with(data, size, max_size, seed, header, mend_bad_chars)
}

/// [`mutate_utf8`], with `mend` in place of [`mend_bad_chars`]: it is given the data,
/// the size and the header, and returns the new size, never larger.
pub fn mutate_with(
    data: &mut [u8],
    size: usize,
    max_size: usize,
    seed: u32,
    header: usize,
    mend: fn(&mut [u8], usize, usize) -> usize,
) -> usize {
    let grown = if (seed >> 2).is_multiple_of(16) {
        max_size
    } else {
        size.max(256).saturating_add(size / 4).min(max_size)
    };
    let size = libfuzzer_sys::fuzzer_mutate(data, size, grown);
    let size = repair_utf8(data, size, max_size, header);
    if seed.is_multiple_of(4) {
        size
    } else {
        mend(data, size, header)
    }
}

/// How many bytes [`limits_from`] reads.
pub const LIMITS_BYTES: usize = 24;

/// A `Limits` from the first [`LIMITS_BYTES`] of `data`, six little-endian `u32`s
/// drawn by `arbitrary`: `max_tokens`, `max_depth`, `max_steps`, `max_items`,
/// `max_output_bytes`, `max_input_bytes`, in that order. `max_depth` and
/// `max_input_bytes` take any `u32`, `u32::MAX` included. `max_tokens`, `max_items` and
/// `max_output_bytes` are taken modulo one more than their default, so that they never
/// exceed it: a caller who allows four billion tokens may be given four billion, and a
/// definition that doubles at each level would fill any memory. `max_steps`, which
/// eqn-svg never reads, is the `u32` widened. `None` if `data` is shorter.
pub fn limits_from(data: &[u8]) -> Option<(Limits, &[u8])> {
    if data.len() < LIMITS_BYTES {
        return None;
    }
    let (head, rest) = data.split_at(LIMITS_BYTES);
    let mut u = arbitrary::Unstructured::new(head);
    let mut next = || u.arbitrary::<u32>().unwrap_or(0);
    let d = Limits::default();
    let at_most = |v: u32, max: u32| v % (max + 1);
    let limits = Limits {
        max_tokens: at_most(next(), d.max_tokens),
        max_depth: next(),
        max_steps: u64::from(next()),
        max_items: at_most(next(), d.max_items),
        max_output_bytes: at_most(next(), d.max_output_bytes),
        max_input_bytes: next(),
    };
    Some((limits, rest))
}

/// A source that uses every name `texts` define, found from their highlight: each
/// `define`d name, called with as many arguments as its parameter list has, each
/// `function` applied to `(x)` and each `operator` before `x`, joined by ` + `. `x`
/// when nothing is defined. The names are not checked against the grammar: a wrong
/// guess is one more hostile source.
pub fn source_using_defs(texts: &[&str]) -> String {
    let mut uses: Vec<String> = Vec::new();
    for text in texts {
        let spans = highlight(text);
        let word = |i: usize| -> Option<&str> {
            let (s, _) = spans.get(i)?;
            text.get(s.start as usize..s.end as usize)
        };
        let is_name = |i: usize| {
            matches!(
                spans.get(i).map(|s| s.1),
                Some(
                    TokenClass::Variable
                        | TokenClass::Name
                        | TokenClass::Symbol
                        | TokenClass::Keyword
                )
            ) && !matches!(word(i), Some("define" | "function" | "operator"))
        };
        // Whether a line break lies between span `i` and the one after it.
        let breaks_after = |i: usize| match (spans.get(i), spans.get(i + 1)) {
            (Some(a), Some(b)) => text
                .get(a.0.end as usize..b.0.start as usize)
                .is_some_and(|gap| gap.contains('\n')),
            _ => true,
        };
        let mut i = 0;
        while i < spans.len() {
            match word(i) {
                Some("define") if is_name(i + 1) => {
                    let name = word(i + 1).unwrap_or_default();
                    let mut params = 0;
                    if word(i + 2) == Some("(") {
                        params = 1;
                        let mut j = i + 3;
                        while j < spans.len() && word(j) != Some(")") {
                            if word(j) == Some(",") {
                                params += 1;
                            }
                            j += 1;
                        }
                        if word(i + 3) == Some(")") {
                            params = 0;
                        }
                    }
                    uses.push(if params == 0 {
                        name.to_string()
                    } else {
                        format!("{name}({})", vec!["a"; params].join(", "))
                    });
                    i += 2;
                }
                Some(kind @ ("function" | "operator")) => {
                    let mut j = i;
                    while !breaks_after(j) && is_name(j + 1) {
                        j += 1;
                        let name = word(j).unwrap_or_default();
                        uses.push(if kind == "function" {
                            format!("{name}(x)")
                        } else {
                            format!("{name} x")
                        });
                    }
                    i = j + 1;
                }
                _ => i += 1,
            }
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    uses.retain(|u| seen.insert(u.clone()));
    if uses.is_empty() {
        "x".to_string()
    } else {
        uses.join(" + ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dictionary's words, one per line after `word: `, for `seed.py`: every spelling of the symbol
    /// table and every structural word.
    #[test]
    #[ignore = "run by seed.py to write eqn.dict"]
    fn print_dictionary_words() {
        let mut words = eqn_svg::symbols::spellings();
        words.extend(eqn_svg::symbols::structural_words().map(str::to_string));
        for w in words {
            println!("word: {}", w.escape_default());
        }
    }

    #[test]
    fn a_pipeline_input_splits_at_the_first_nul() {
        let p = PipelineInput::decode(b"\x01define a { b }\0a\0c").unwrap();
        assert_eq!(p.style, Style::Display);
        assert_eq!(p.defs, Some("define a { b }"));
        assert_eq!(p.source, "a\0c");
        let p = PipelineInput::decode(b"\x02x + y").unwrap();
        assert_eq!((p.style, p.defs, p.source), (Style::Inline, None, "x + y"));
        assert!(PipelineInput::decode(b"").is_none());
        assert!(PipelineInput::decode(b"\x00\xff").is_none());
    }

    #[test]
    fn limits_are_little_endian_and_bounded() {
        let mut data = Vec::new();
        for v in [7u32, u32::MAX, 5, u32::MAX, 100, u32::MAX] {
            data.extend(v.to_le_bytes());
        }
        data.extend(b"rest");
        let (l, rest) = limits_from(&data).unwrap();
        assert_eq!(rest, b"rest");
        let d = Limits::default();
        assert_eq!((l.max_tokens, l.max_depth, l.max_steps), (7, u32::MAX, 5));
        assert_eq!(l.max_items, u32::MAX % (d.max_items + 1));
        assert_eq!((l.max_output_bytes, l.max_input_bytes), (100, u32::MAX));
        assert!(limits_from(&data[..23]).is_none());
    }

    #[test]
    fn repair_keeps_the_header_and_mends_the_rest() {
        let mut data = *b"\xff\xffa\xce\xb1\xffb\xce";
        let n = repair_utf8(&mut data, 8, 8, 1);
        let body = core::str::from_utf8(&data[1..n]).unwrap();
        assert_eq!(data[0], 0xff);
        assert_eq!(body.chars().count(), 6, "{body:?}");
        assert!(body.starts_with(|c: char| MENDS.contains(&(c as u8))));
        assert!(body.contains("a\u{3b1}"));
        // Cut on a char boundary: `α` does not fit in 3 bytes after the header.
        let mut data = *b"\x00a\xce\xb1";
        assert_eq!(repair_utf8(&mut data, 4, 3, 1), 2);
        let mut data = *b"\x00a\xce\xb1";
        assert_eq!(repair_utf8(&mut data, 4, 4, 1), 4);
        // A header longer than the input is kept as it is.
        let mut data = [0xffu8; 3];
        assert_eq!(repair_utf8(&mut data, 3, 3, 24), 3);
    }

    #[test]
    fn mending_replaces_only_bad_characters() {
        let mut data = *b"\x01a ~ \xe2\x98\x83 + \"q~\" \"r\x00\x07b ~ \"s~\"";
        let len = data.len();
        let n = mend_bad_chars(&mut data, len, 1);
        let body = core::str::from_utf8(&data[1..n]).unwrap();
        assert_eq!(data[0], 1);
        let (defs, source) = body.split_once('\0').unwrap();
        let outside = |t: &str| t[..t.find('"').unwrap()].to_string();
        assert!(defs.starts_with("a "), "{body:?}");
        assert!(!outside(defs).contains(['~', '\u{2603}']), "{body:?}");
        // Inside a quoted text a character is left as it is, and a text left open
        // runs to the NUL.
        assert!(defs.ends_with(" + \"q~\" \"r"), "{body:?}");
        // A NUL ends a text: what follows it is mended again.
        assert!(!outside(source).contains(['~', '\u{7}']), "{body:?}");
        assert!(source.ends_with(" \"s~\""), "{body:?}");
        assert!(
            eqn_svg::lex::lex(source, &Limits::default()).is_ok(),
            "{source:?}"
        );
    }

    #[test]
    fn every_defined_name_is_used() {
        let s = source_using_defs(&[
            "function f g\noperator D\ndefine half(x) { x/2 }",
            "define two(a, b) { a b } define k { 1 }",
        ]);
        assert_eq!(s, "f(x) + g(x) + D x + half(a) + two(a, a) + k");
        assert_eq!(source_using_defs(&[""]), "x");
    }
}
