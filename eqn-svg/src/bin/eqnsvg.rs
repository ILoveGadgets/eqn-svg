//! `eqnsvg [--svg | --mathml | --text | --latex | --figure | --tree] [--display]
//! [--defs FILE]... [--format json] [--] EXPR`
//!
//! The result goes to standard output, diagnostics to standard error: text by
//! default, JSON Lines with `--format json`. Text for a person carries no control
//! character (BCCB D67): each in a diagnostic or a message is shown as its picture,
//! and the result is cleaned so when standard output is a terminal, and exact
//! otherwise (`eqn_svg::terminal`). Exit 0 on success (warnings included),
//! 1 on any error diagnostic, 2 on usage, an unreadable file or a failed write.
//! A closed pipe ends quietly with 2.

use eqn_svg::{
    BuiltinMetrics, Defs, Diagnostic, Expr, FONT_SIZE, LatexOptions, LayoutOptions, Limits,
    Location, Origin, Outcome, Output, Severity, Style, SvgOptions, output_too_large, parse,
    render_svg_with, terminal,
};
use figure_base::num::fmt_fixed;
use std::io::{ErrorKind, IsTerminal, Read, Write};
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Svg,
    MathMl,
    Text,
    Latex,
    Figure,
    Tree,
}

const USAGE: &str = "usage: eqnsvg [--svg | --mathml | --text | --latex | --figure | --tree] \
[--display] [--defs FILE]... [--format json] [--] EXPR";

fn usage(msg: &str) -> ExitCode {
    let mut err = std::io::stderr().lock();
    let _ = writeln!(err, "eqnsvg: {}", terminal::field(msg));
    let _ = writeln!(err, "{USAGE}");
    ExitCode::from(2)
}

/// A line of the tool's own to standard error; a failure to write it is ignored.
fn say(msg: &str) {
    let _ = writeln!(std::io::stderr().lock(), "eqnsvg: {}", terminal::field(msg));
}

/// A JSON string, quoted, with every control character escaped: `char::is_control`
/// is U+0000 to U+001F and U+007F to U+009F.
fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c.is_control() => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// The 1-based line and column (in characters) of a byte offset in `text`.
fn line_column(text: &str, offset: u32) -> (usize, usize) {
    let mut at = (offset as usize).min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    let before = &text[..at];
    let line = before.matches('\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    (line, before[start..].chars().count() + 1)
}

/// What the diagnostics need to name and locate a source: the expression, then the
/// definition files in order.
struct Sources<'a> {
    expr: &'a str,
    paths: &'a [String],
    texts: &'a [String],
}

impl Sources<'_> {
    fn name(&self, origin: Origin) -> &str {
        match origin.0 {
            0 => "EXPR",
            n => self
                .paths
                .get(n as usize - 1)
                .map_or("EXPR", String::as_str),
        }
    }

    fn text(&self, origin: Origin) -> &str {
        match origin.0 {
            0 => self.expr,
            n => self.texts.get(n as usize - 1).map_or("", String::as_str),
        }
    }
}

fn report(d: &Diagnostic, src: &Sources, json: bool) {
    let sev = match d.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Note => "note",
    };
    // origin, and (start, end, line, column) when the diagnostic is in a source
    let (origin, pos) = match &d.location {
        Location::Source { origin, span } => {
            let (line, column) = line_column(src.text(*origin), span.start);
            (
                src.name(*origin),
                Some((span.start, span.end, line, column)),
            )
        }
        Location::Data { .. } => ("EXPR", None),
    };
    let line = if json {
        let num = |v: Option<usize>| v.map_or("null".to_string(), |n| n.to_string());
        format!(
            "{{\"origin\":{},\"code\":{},\"severity\":\"{sev}\",\"line\":{},\"column\":{},\"start\":{},\"end\":{},\"message\":{}}}",
            json_str(origin),
            json_str(d.code.0),
            num(pos.map(|p| p.2)),
            num(pos.map(|p| p.3)),
            num(pos.map(|p| p.0 as usize)),
            num(pos.map(|p| p.1 as usize)),
            json_str(&d.message)
        )
    } else {
        let at = pos.map_or(String::new(), |p| format!(":{}:{}", p.2, p.3));
        terminal::field(&format!("{origin}{at}: {sev}[{}]: {}", d.code.0, d.message)).into_owned()
    };
    let _ = writeln!(std::io::stderr().lock(), "{line}");
}

/// Reads the next argument as UTF-8.
fn text_arg(a: std::ffi::OsString) -> Result<String, ExitCode> {
    a.into_string()
        .map_err(|_| usage("an argument is not valid UTF-8"))
}

fn figure_json(expr: &Expr, style: Style, limits: &Limits) -> Outcome<String> {
    let opts = LayoutOptions {
        style,
        font_size: FONT_SIZE,
        metrics: &BuiltinMetrics,
        limits: limits.clone(),
    };
    let laid = expr.layout(&opts)?;
    let f = laid.value;
    let n = |v: f64| fmt_fixed(v, 4);
    let mark = f.mark_x.map_or("null".to_string(), n);
    Ok(Output {
        value: format!(
            "{{\"width\":{},\"ascent\":{},\"descent\":{},\"mark_x\":{mark}}}",
            n(f.width),
            n(f.ascent),
            n(f.descent)
        ),
        warnings: laid.warnings,
    })
}

/// `text` itself, or `limit.output` over the whole source when it is longer than
/// `max_output_bytes`.
fn bounded(text: String, source: &str, limits: &Limits) -> Result<String, Vec<Diagnostic>> {
    if text.len() as u64 <= u64::from(limits.max_output_bytes) {
        return Ok(text);
    }
    Err(vec![output_too_large(source)])
}

fn tree(expr: &Expr) -> String {
    let rows: Vec<String> = expr
        .rows()
        .iter()
        .map(|r| {
            let mut tags = Vec::new();
            if let Some(m) = r.mark {
                tags.push(format!("mark={m}"));
            }
            if r.marked {
                tags.push("marked".to_string());
            }
            if r.continuation {
                tags.push("cont".to_string());
            }
            let head = if tags.is_empty() {
                String::new()
            } else {
                format!("[{}] ", tags.join(" "))
            };
            format!("{head}{}", r.to_sexp())
        })
        .collect();
    rows.join("\n")
}

/// A text read to its end, or to one byte past `max_input_bytes`, whichever is first:
/// enough for the library to refuse an oversized one as `limit.input`, without reading
/// the rest of an endless one such as `/dev/zero`. Over the limit, a character cut in
/// two at the end is replaced, which keeps the text over the limit.
fn read_bounded(r: impl Read, limits: &Limits) -> std::io::Result<String> {
    let mut bytes = Vec::new();
    r.take(u64::from(limits.max_input_bytes) + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > u64::from(limits.max_input_bytes) {
        return Ok(String::from_utf8_lossy(&bytes).into_owned());
    }
    String::from_utf8(bytes).map_err(|_| {
        std::io::Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8")
    })
}

/// A file the user named on the command line (`--defs`), opened. The path may be
/// absolute and may pass through links, since the user named it; it must resolve to a
/// regular file, which is looked at (`metadata`, following links) before anything
/// opens it, so a FIFO or a device is refused without being opened. The file opened
/// is checked to be the one looked at, by device and inode. (The same as in
/// `grapsvg`; the two are separate crates.)
fn open_regular(path: &std::path::Path) -> Result<std::fs::File, String> {
    let seen = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !seen.is_file() {
        return Err("refused: not a regular file".to_string());
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let opened = file.metadata().map_err(|e| e.to_string())?;
    if !opened.is_file() || !same_file(&seen, &opened) {
        return Err("refused: the file changed while it was opened".to_string());
    }
    Ok(file)
}

#[cfg(unix)]
fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    (a.dev(), a.ino()) == (b.dev(), b.ino())
}

#[cfg(not(unix))]
fn same_file(_: &std::fs::Metadata, _: &std::fs::Metadata) -> bool {
    true
}

fn main() -> ExitCode {
    let mut output = Mode::Svg;
    let mut style = Style::Inline;
    let mut json = false;
    let mut latex = LatexOptions::default();
    let mut limits = Limits::default();
    let mut def_paths: Vec<String> = Vec::new();
    let mut expr: Option<String> = None;
    let mut args = std::env::args_os().skip(1);
    let mut options_done = false;
    // `-` names standard input; it is read only once every argument has passed.
    let mut stdin_operand = false;
    while let Some(a) = args.next() {
        let a = match text_arg(a) {
            Ok(a) => a,
            Err(code) => return code,
        };
        if options_done || a == "-" || !a.starts_with('-') {
            if expr.is_some() || stdin_operand {
                return usage("more than one expression");
            }
            if a == "-" && !options_done {
                stdin_operand = true;
            } else {
                expr = Some(a);
            }
            continue;
        }
        match a.as_str() {
            "--" => options_done = true,
            "--svg" => output = Mode::Svg,
            "--mathml" => output = Mode::MathMl,
            "--text" => output = Mode::Text,
            "--figure" => output = Mode::Figure,
            "--tree" => output = Mode::Tree,
            "--latex" => output = Mode::Latex,
            // `&` at a lone row's mark, for a document's `align`: not in the usage line.
            "--align-mark" => latex.align_mark = true,
            // For tests: not in the usage line.
            "--max-output-bytes" => match args.next().map(text_arg) {
                Some(Ok(n)) => match n.parse() {
                    Ok(n) => limits.max_output_bytes = n,
                    Err(_) => return usage(&format!("not a byte count: {n}")),
                },
                Some(Err(code)) => return code,
                None => return usage("--max-output-bytes needs a count"),
            },
            "--display" => style = Style::Display,
            "--defs" => match args.next().map(text_arg) {
                Some(Ok(p)) => def_paths.push(p),
                Some(Err(code)) => return code,
                None => return usage("--defs needs a file"),
            },
            "--format" => match args.next().map(text_arg) {
                Some(Ok(f)) if f == "json" => json = true,
                Some(Ok(f)) => return usage(&format!("unknown format {f}")),
                Some(Err(code)) => return code,
                None => return usage("--format needs json"),
            },
            s => return usage(&format!("unknown option {s}")),
        }
    }
    if stdin_operand {
        match read_bounded(std::io::stdin(), &limits) {
            Ok(s) => expr = Some(s),
            Err(e) => {
                say(&format!("standard input: {e}"));
                return ExitCode::from(2);
            }
        }
    }
    let Some(expr) = expr else {
        return usage("no expression");
    };

    let mut texts = Vec::new();
    for p in &def_paths {
        let read = open_regular(std::path::Path::new(p))
            .and_then(|f| read_bounded(f, &limits).map_err(|e| e.to_string()));
        match read {
            Ok(s) => texts.push(s),
            Err(e) => {
                say(&format!("{p}: {e}"));
                return ExitCode::from(2);
            }
        }
    }
    let src = Sources {
        expr: &expr,
        paths: &def_paths,
        texts: &texts,
    };
    let document: Vec<(Origin, &str)> = texts
        .iter()
        .enumerate()
        .map(|(i, s)| (Origin(i as u32 + 1), s.as_str()))
        .collect();
    let all = |ds: &[Diagnostic]| ds.iter().for_each(|d| report(d, &src, json));

    let defs = match Defs::compile(&[], &document, &limits) {
        Ok(o) => {
            all(&o.warnings);
            o.value
        }
        Err(errs) => {
            all(&errs);
            return ExitCode::from(1);
        }
    };

    let result: Result<String, Vec<Diagnostic>> = if output == Mode::Svg {
        render_svg_with(&defs, &expr, style, &SvgOptions::default(), &limits).map(|o| {
            all(&o.warnings);
            o.value
        })
    } else {
        parse(&defs, &expr, style, &limits).and_then(|o| {
            all(&o.warnings);
            let e = o.value;
            let text = match output {
                Mode::Text => e.to_text(),
                Mode::MathMl => e.to_mathml(style),
                Mode::Latex => e.to_latex(&latex),
                Mode::Tree => tree(&e),
                Mode::Figure => figure_json(&e, style, &limits).map(|o| {
                    all(&o.warnings);
                    o.value
                })?,
                Mode::Svg => unreachable!("handled above"),
            };
            bounded(text, &expr, &limits)
        })
    };
    match result {
        Ok(text) => {
            let mut out = std::io::stdout().lock();
            let text = terminal::document(&text, out.is_terminal());
            match writeln!(out, "{text}").and_then(|_| out.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    if e.kind() != ErrorKind::BrokenPipe {
                        say(&format!("standard output: {e}"));
                    }
                    ExitCode::from(2)
                }
            }
        }
        Err(errs) => {
            all(&errs);
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file opened must be the one that was checked: a swap between the two is
    /// refused, by device and inode, with no timing race needed to test it.
    #[cfg(unix)]
    #[test]
    fn same_file_check_refuses_a_swap() {
        let dir = std::env::temp_dir().join(format!("eqnsvg-same-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::write(&a, "A").unwrap();
        std::fs::write(&b, "B").unwrap();
        let file_a = std::fs::File::open(&a).unwrap();
        let seen_b = std::fs::metadata(&b).unwrap();
        // A opened, B checked: a mismatch.
        assert!(!same_file(&seen_b, &file_a.metadata().unwrap()));
        // The same file by two routes is the same.
        let seen_a = std::fs::metadata(&a).unwrap();
        assert!(same_file(&seen_a, &file_a.metadata().unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn open_regular_refuses_a_directory_and_a_device() {
        for p in ["/dev/null", "/dev/zero", "."] {
            let e = open_regular(std::path::Path::new(p)).unwrap_err();
            assert!(e.contains("not a regular file"), "{p}: {e}");
        }
    }
}
