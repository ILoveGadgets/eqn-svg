//! Shared by the integration tests: the SICM corpus, when it is at hand, and this
//! repository's own test data.
//!
//! The SICM corpus (chapter 5 of *Structure and Interpretation of Classical Mechanics*
//! as test cases, CC BY-NC-SA 3.0) is in the `sicm-eqn-corpus` repository, not here. It
//! is read from the directory `SICM_CORPUS` names, or else from
//! `../sicm-eqn-corpus/corpus/sicm` beside this repository. A test that needs it and
//! does not find it passes, and says on stderr that it was skipped; with
//! `SICM_CORPUS_REQUIRED=1` it fails instead.
#![allow(dead_code)]

use eqn_svg::{Limits, Style};

pub mod r#gen;
pub mod invariants;

/// One corpus case.
pub struct Case {
    pub id: String,
    pub source: String,
    pub style: Style,
}

/// This repository's copy of `mechanics.defs`, `corpus/eqn/mechanics.defs`: the
/// definitions the SICM corpus and the property grammar are written against. It is our
/// own work; `tests/snapshots.rs` holds it equal to the corpus's copy.
pub fn mechanics_defs() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../corpus/eqn/mechanics.defs");
    std::fs::read_to_string(path).unwrap()
}

/// The `source` of every case of `corpus/eqn/diagnostics.jsonl`: sources of our own, for
/// a test that wants some and has no SICM corpus.
pub fn own_sources() -> Vec<String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../corpus/eqn/diagnostics.jsonl"
    );
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v = json::parse(l).unwrap_or_else(|e| panic!("{l}: {e}"));
            let source = v.get("source").and_then(json::Value::as_str);
            source
                .unwrap_or_else(|| panic!("{l}: no source"))
                .to_string()
        })
        .collect()
}

/// The directory of the SICM corpus, ending in `/`, or `None` when it is not there: see
/// the module's notes. Says once per test binary, on the real stderr, that the tests
/// which need it are skipped.
pub fn sicm_dir() -> Option<String> {
    use std::io::Write as _;
    use std::sync::Once;
    static SAID: Once = Once::new();
    let dir = match std::env::var("SICM_CORPUS") {
        Ok(d) if !d.is_empty() => format!("{}/", d.trim_end_matches('/')),
        _ => concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../sicm-eqn-corpus/corpus/sicm/"
        )
        .to_string(),
    };
    if std::path::Path::new(&format!("{dir}sicm-ch5-cases.jsonl")).is_file() {
        return Some(dir);
    }
    let required = std::env::var("SICM_CORPUS_REQUIRED").is_ok_and(|v| v == "1");
    assert!(
        !required,
        "SICM_CORPUS_REQUIRED=1, and the SICM corpus is not at {dir}"
    );
    SAID.call_once(|| {
        // Not `eprintln!`, which the test harness captures for a passing test.
        let _ = writeln!(
            std::io::stderr(),
            "skipped: the tests that read the SICM corpus, which is not at {dir} \
             (clone sicm-eqn-corpus beside this repository, or set SICM_CORPUS)"
        );
    });
    None
}

/// The cases of the SICM corpus's `sicm-ch5-cases.jsonl`, and the text of its
/// `mechanics.defs`; `None` without the corpus.
pub fn corpus() -> Option<(Vec<Case>, String)> {
    let (cases, _, defs_text) = corpus_sampled(1)?;
    Some((cases, defs_text))
}

/// Every `step`-th case from the first, the ids of all of them, and the text of
/// `mechanics.defs`. The other cases are not parsed, only their ids are read, which is
/// what keeps a sampled run under Miri short. `None` without the corpus.
pub fn corpus_sampled(step: usize) -> Option<(Vec<Case>, Vec<String>, String)> {
    let root = sicm_dir()?;
    let text = std::fs::read_to_string(format!("{root}sicm-ch5-cases.jsonl")).unwrap();
    let defs_text = std::fs::read_to_string(format!("{root}mechanics.defs")).unwrap();
    let mut cases = Vec::new();
    let mut ids = Vec::new();
    for (n, line) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let sampled = n % step == 0;
        // Every line begins `{"id": "ID"`; any other shape is parsed in full.
        let quick = line
            .strip_prefix("{\"id\": \"")
            .and_then(|r| r.split_once('"'))
            .map(|(id, _)| id)
            .filter(|id| !id.contains('\\'));
        if let (Some(id), false) = (quick, sampled) {
            ids.push(id.to_string());
            continue;
        }
        let v = json::parse(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        let text = |key: &str| v.get(key).and_then(json::Value::as_str).map(str::to_string);
        let id = text("id").unwrap();
        ids.push(id.clone());
        if sampled {
            let source = text("source").unwrap_or_else(|| panic!("{id}: no source"));
            let style = match text("kind").as_deref() {
                Some("display") => Style::Display,
                _ => Style::Inline,
            };
            cases.push(Case { id, source, style });
        }
    }
    Some((cases, ids, defs_text))
}

/// What one writer can emit, from `tokens` as charged against `max_tokens` and
/// `payload` bytes of names, numbers and text: `per_token * tokens + per_byte *
/// payload + fixed`. See docs/notes/limits.md.
pub struct Bound {
    pub per_token: usize,
    pub per_byte: usize,
    pub fixed: usize,
}

impl Bound {
    pub fn of(&self, tokens: u64, payload: usize) -> usize {
        self.per_token * tokens as usize + self.per_byte * payload + self.fixed
    }
}

pub const SVG: Bound = Bound {
    per_token: 1024,
    per_byte: 19,
    fixed: 2048,
};
pub const MATHML: Bound = Bound {
    per_token: 64,
    per_byte: 7,
    fixed: 256,
};
pub const TEXT: Bound = Bound {
    per_token: 8,
    per_byte: 1,
    fixed: 64,
};

pub const LATEX: Bound = Bound {
    per_token: 18,
    per_byte: 20,
    fixed: 64,
};

/// Bytes of the names, numbers and text in `source` (before expansion).
pub fn payload(source: &str) -> usize {
    use eqn_svg::lex::{TokKind, lex};
    lex(source, &Limits::default())
        .unwrap()
        .into_iter()
        .map(|t| match t.kind {
            TokKind::Name(s) | TokKind::Number(s) | TokKind::Text(s) => s.len(),
            _ => 0,
        })
        .sum()
}

/// Scanning Rust source for string literals, for the tests that check what the
/// production code spells out.
pub mod scan {
    /// The index just past the string literal that opens at `i` (a `"`), and its text with
    /// `\`-newline continuations joined.
    fn string_at(b: &[u8], i: usize) -> (usize, String) {
        // A raw string is `r`, some `#`s, then the quote.
        let mut hashes = 0;
        while i > hashes && b[i - 1 - hashes] == b'#' {
            hashes += 1;
        }
        let raw = i > hashes && b[i - 1 - hashes] == b'r';
        let mut j = i + 1;
        let mut text = Vec::new();
        while j < b.len() {
            if raw {
                if b[j] == b'"' && b[j + 1..].iter().take(hashes).all(|&c| c == b'#') {
                    return (j + 1 + hashes, String::from_utf8_lossy(&text).into());
                }
            } else if b[j] == b'\\' && b.get(j + 1) == Some(&b'\n') {
                j += 2;
                while b.get(j).is_some_and(|c| c.is_ascii_whitespace()) {
                    j += 1;
                }
                continue;
            } else if b[j] == b'\\' {
                text.push(b[j]);
                j += 1;
            } else if b[j] == b'"' {
                return (j + 1, String::from_utf8_lossy(&text).into());
            }
            text.push(b[j]);
            j += 1;
        }
        (b.len(), String::from_utf8_lossy(&text).into())
    }

    /// The index just past the item that follows a `#[cfg(test)]` at `i`: a braced body
    /// matched by brace, or up to a `;`.
    fn skip_test_item(b: &[u8], mut i: usize) -> usize {
        let mut depth = 0_usize;
        while i < b.len() {
            match b[i] {
                b'"' => i = string_at(b, i).0,
                b'/' if b.get(i + 1) == Some(&b'/') => {
                    while i < b.len() && b[i] != b'\n' {
                        i += 1;
                    }
                }
                b'\'' => i += char_literal_len(b, i),
                b'{' => {
                    depth += 1;
                    i += 1;
                }
                b'}' => {
                    depth = depth.saturating_sub(1);
                    i += 1;
                    if depth == 0 {
                        return i;
                    }
                }
                b';' if depth == 0 => return i + 1,
                _ => i += 1,
            }
        }
        i
    }

    /// The length of the char literal or lifetime that starts with the `'` at `i`.
    fn char_literal_len(b: &[u8], i: usize) -> usize {
        if b.get(i + 1) == Some(&b'\\') {
            let close = b[i + 2..].iter().position(|&c| c == b'\'').unwrap_or(0);
            close + 3
        } else if b.get(i + 2) == Some(&b'\'') {
            3
        } else {
            1
        }
    }

    /// The string-literal fragments of production code (outside comments and
    /// `#[cfg(test)]` items), each with its line, and the lines that use `concat!`.
    pub fn production_literals(text: &str) -> (Vec<(usize, String)>, Vec<usize>) {
        let b = text.as_bytes();
        let line = |i: usize| 1 + b[..i].iter().filter(|&&c| c == b'\n').count();
        let (mut lits, mut concats) = (Vec::new(), Vec::new());
        let mut i = 0;
        while i < b.len() {
            if b[i..].starts_with(b"//") {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            } else if b[i..].starts_with(b"/*") {
                i += 2 + text[i + 2..].find("*/").map_or(b.len(), |e| e + 2);
            } else if b[i..].starts_with(b"#[cfg(test)]") {
                i = skip_test_item(b, i + 12);
            } else if b[i..].starts_with(b"concat!") {
                concats.push(line(i));
                i += 7;
            } else if b[i] == b'"' {
                let (end, lit) = string_at(b, i);
                lits.push((line(i), lit));
                i = end;
            } else if b[i] == b'\'' {
                i += char_literal_len(b, i);
            } else {
                i += 1;
            }
        }
        (lits, concats)
    }
}

/// A small JSON reader, for the corpus files whose lines hold arrays and objects.
pub mod json {
    /// A JSON value. An object keeps its keys in the order written.
    #[derive(Debug, Clone, PartialEq)]
    pub enum Value {
        Null,
        Bool(bool),
        Num(f64),
        Str(String),
        Arr(Vec<Value>),
        Obj(Vec<(String, Value)>),
    }

    impl Value {
        /// The member `key` of an object.
        pub fn get(&self, key: &str) -> Option<&Value> {
            match self {
                Value::Obj(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
                _ => None,
            }
        }

        pub fn as_str(&self) -> Option<&str> {
            match self {
                Value::Str(s) => Some(s),
                _ => None,
            }
        }

        pub fn as_f64(&self) -> Option<f64> {
            match self {
                Value::Num(n) => Some(*n),
                _ => None,
            }
        }

        /// A number that is a whole number in `0..=u64::MAX`.
        pub fn as_u64(&self) -> Option<u64> {
            let n = self.as_f64()?;
            (n >= 0.0 && n.fract() == 0.0 && n <= u64::MAX as f64).then_some(n as u64)
        }

        pub fn as_array(&self) -> Option<&[Value]> {
            match self {
                Value::Arr(items) => Some(items),
                _ => None,
            }
        }

        pub fn as_object(&self) -> Option<&[(String, Value)]> {
            match self {
                Value::Obj(members) => Some(members),
                _ => None,
            }
        }
    }

    /// Parses one JSON text, which must hold exactly one value.
    pub fn parse(text: &str) -> Result<Value, String> {
        let mut p = Parser {
            text,
            s: text.as_bytes(),
            i: 0,
        };
        let v = p.value(0)?;
        p.ws();
        if p.i != p.s.len() {
            return Err(format!("trailing text at byte {}", p.i));
        }
        Ok(v)
    }

    struct Parser<'a> {
        text: &'a str,
        s: &'a [u8],
        i: usize,
    }

    impl Parser<'_> {
        fn ws(&mut self) {
            while self.s.get(self.i).is_some_and(|c| b" \t\r\n".contains(c)) {
                self.i += 1;
            }
        }

        fn err<T>(&self, what: &str) -> Result<T, String> {
            Err(format!("{what} at byte {}", self.i))
        }

        fn eat(&mut self, lit: &str) -> bool {
            let hit = self.s[self.i..].starts_with(lit.as_bytes());
            if hit {
                self.i += lit.len();
            }
            hit
        }

        fn value(&mut self, depth: usize) -> Result<Value, String> {
            if depth > 64 {
                return self.err("nested too deeply");
            }
            self.ws();
            match self.s.get(self.i) {
                Some(b'{') => {
                    self.i += 1;
                    let mut members = Vec::new();
                    self.ws();
                    if self.eat("}") {
                        return Ok(Value::Obj(members));
                    }
                    loop {
                        self.ws();
                        let key = self.string()?;
                        self.ws();
                        if !self.eat(":") {
                            return self.err("expected `:`");
                        }
                        members.push((key, self.value(depth + 1)?));
                        self.ws();
                        if self.eat("}") {
                            return Ok(Value::Obj(members));
                        }
                        if !self.eat(",") {
                            return self.err("expected `,` or `}`");
                        }
                    }
                }
                Some(b'[') => {
                    self.i += 1;
                    let mut items = Vec::new();
                    self.ws();
                    if self.eat("]") {
                        return Ok(Value::Arr(items));
                    }
                    loop {
                        items.push(self.value(depth + 1)?);
                        self.ws();
                        if self.eat("]") {
                            return Ok(Value::Arr(items));
                        }
                        if !self.eat(",") {
                            return self.err("expected `,` or `]`");
                        }
                    }
                }
                Some(b'"') => Ok(Value::Str(self.string()?)),
                _ if self.eat("null") => Ok(Value::Null),
                _ if self.eat("true") => Ok(Value::Bool(true)),
                _ if self.eat("false") => Ok(Value::Bool(false)),
                _ => {
                    let start = self.i;
                    while self
                        .s
                        .get(self.i)
                        .is_some_and(|c| c.is_ascii_digit() || b"+-.eE".contains(c))
                    {
                        self.i += 1;
                    }
                    let text = &self.text[start..self.i];
                    match text.parse::<f64>() {
                        Ok(n) if !text.is_empty() => Ok(Value::Num(n)),
                        _ => {
                            self.i = start;
                            self.err("expected a value")
                        }
                    }
                }
            }
        }

        fn hex4(&mut self) -> Result<u32, String> {
            let digits = self.s.get(self.i..self.i + 4).unwrap_or(&[]);
            let n = std::str::from_utf8(digits)
                .ok()
                .and_then(|h| u32::from_str_radix(h, 16).ok());
            match n {
                Some(n) if digits.len() == 4 => {
                    self.i += 4;
                    Ok(n)
                }
                _ => self.err("bad \\u escape"),
            }
        }

        fn string(&mut self) -> Result<String, String> {
            if !self.eat("\"") {
                return self.err("expected a string");
            }
            let mut out = String::new();
            loop {
                let Some(c) = self.text[self.i..].chars().next() else {
                    return self.err("unclosed string");
                };
                self.i += c.len_utf8();
                match c {
                    '"' => return Ok(out),
                    '\\' => {
                        let Some(&e) = self.s.get(self.i) else {
                            return self.err("unclosed string");
                        };
                        self.i += 1;
                        match e {
                            b'"' => out.push('"'),
                            b'\\' => out.push('\\'),
                            b'/' => out.push('/'),
                            b'b' => out.push('\u{8}'),
                            b'f' => out.push('\u{c}'),
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'u' => {
                                let mut n = self.hex4()?;
                                if (0xD800..0xDC00).contains(&n) {
                                    if !self.eat("\\u") {
                                        return self.err("a high surrogate alone");
                                    }
                                    let low = self.hex4()?;
                                    if !(0xDC00..0xE000).contains(&low) {
                                        return self.err("a high surrogate without its low one");
                                    }
                                    n = 0x10000 + ((n - 0xD800) << 10) + (low - 0xDC00);
                                }
                                match char::from_u32(n) {
                                    Some(c) => out.push(c),
                                    None => return self.err("bad \\u escape"),
                                }
                            }
                            _ => return self.err("bad escape"),
                        }
                    }
                    c if (c as u32) < 0x20 => return self.err("control character in a string"),
                    c => out.push(c),
                }
            }
        }
    }
}
