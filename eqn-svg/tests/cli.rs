use std::io::Write;
use std::process::{Command, Stdio};

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn run(args: &[&str], stdin: &str) -> Run {
    run_within(args, Some(stdin.as_bytes()), 60)
}

/// Like `run` with no standard input, and a 10 s deadline, for the cases where a
/// regression would block (an open of a FIFO).
fn run_bounded(args: &[&str]) -> Run {
    run_within(args, None, 10)
}

/// Runs `eqnsvg` under a deadline that starts before anything is written to it: the
/// standard input is fed, and the output read, on threads, so neither a child that
/// stops reading nor one that writes a great deal can hold the test past it. A child
/// still running at the deadline is killed and the test fails.
fn run_within(args: &[&str], stdin: Option<&[u8]>, secs: u64) -> Run {
    use std::io::Read;
    use std::time::{Duration, Instant};
    let deadline = Instant::now() + Duration::from_secs(secs);
    let mut child = Command::new(env!("CARGO_BIN_EXE_eqnsvg"))
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let feed = stdin.map(|bytes| {
        let (mut pipe, bytes) = (child.stdin.take().unwrap(), bytes.to_vec());
        // A usage error exits before reading stdin, so the write may meet a closed
        // pipe; that is not the test's failure.
        std::thread::spawn(move || match pipe.write_all(&bytes) {
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e),
            _ => Ok(()),
        })
    });
    let drain = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut v = Vec::new();
            r.read_to_end(&mut v).map(|_| v)
        })
    };
    let out = drain(Box::new(child.stdout.take().unwrap()));
    let err = drain(Box::new(child.stderr.take().unwrap()));
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("eqnsvg {args:?} did not finish in {secs} s");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if let Some(f) = feed {
        f.join().unwrap().unwrap();
    }
    Run {
        code: status.code().unwrap(),
        out: String::from_utf8(out.join().unwrap().unwrap()).unwrap(),
        err: String::from_utf8(err.join().unwrap().unwrap()).unwrap(),
    }
}

#[test]
fn text_superscript() {
    let r = run(&["--text", "x^2"], "");
    assert_eq!((r.code, r.out.trim_end()), (0, "x²"), "{}", r.err);
}

#[test]
fn default_is_svg() {
    let r = run(&["x"], "");
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.starts_with("<svg"), "{}", r.out);
}

#[test]
fn double_dash_allows_leading_minus() {
    let r = run(&["--text", "--", "-x"], "");
    assert_eq!((r.code, r.out.trim_end()), (0, "\u{2212}x"), "{}", r.err);
}

#[test]
fn stdin_dash() {
    let r = run(&["--text", "-"], "x^2");
    assert_eq!((r.code, r.out.trim_end()), (0, "x²"), "{}", r.err);
}

#[test]
fn non_utf8_is_usage_error() {
    use std::os::unix::ffi::OsStrExt;
    let o = Command::new(env!("CARGO_BIN_EXE_eqnsvg"))
        .arg(std::ffi::OsStr::from_bytes(b"x\xff"))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    let err = String::from_utf8(o.stderr).unwrap();
    assert!(!err.contains("panicked"), "{err}");
    assert!(err.contains("UTF-8"), "{err}");
}

#[test]
fn json_diagnostics() {
    let r = run(&["--format", "json", "(x"], "");
    assert_eq!(r.code, 1);
    assert_eq!(r.err.lines().count(), 1, "{}", r.err);
    for key in [
        "origin", "code", "severity", "line", "column", "start", "end", "message",
    ] {
        assert!(r.err.contains(&format!("\"{key}\":")), "{key}: {}", r.err);
    }
    assert!(
        r.err.contains("\"code\":\"eqn.unclosed-group\""),
        "{}",
        r.err
    );
    assert!(r.err.contains("\"origin\":\"EXPR\""), "{}", r.err);
    assert!(r.err.contains("\"line\":1,\"column\":1,"), "{}", r.err);
}

#[test]
fn text_diagnostics_locate_the_error() {
    let r = run(&["--text", "a\n(b"], "");
    assert_eq!(r.code, 1);
    assert!(
        r.err.starts_with("EXPR:2:1: error[eqn.unclosed-group]"),
        "{}",
        r.err
    );
}

#[test]
fn control_chars_are_pictured() {
    let r = run(&["--defs", "/nonexistent/\u{1b}x.defs", "x"], "");
    assert_eq!(r.code, 2);
    assert!(r.err.contains("\u{241b}x.defs"), "{}", r.err);
    assert!(!r.err.contains('\u{1b}'), "{:?}", r.err);

    let dir = std::env::temp_dir().join(format!("eqnsvg-ctl-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("\u{1b}bad.defs");
    std::fs::write(&f, "function (\n").unwrap();
    let r = run(&["--defs", f.to_str().unwrap(), "x"], "");
    assert_eq!(r.code, 1, "{}", r.err);
    assert!(r.err.contains("\u{241b}bad.defs:1:"), "{}", r.err);
    assert!(
        !r.err.chars().any(|c| c.is_control() && c != '\n'),
        "{:?}",
        r.err
    );
    let j = run(
        &["--format", "json", "--defs", f.to_str().unwrap(), "x"],
        "",
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(j.err.contains("\\u001bbad.defs\""), "{}", j.err);
}

#[test]
fn figure_json() {
    let r = run(&["--figure", "x"], "");
    assert_eq!(r.code, 0, "{}", r.err);
    let line = r.out.trim_end();
    assert!(
        line.starts_with("{\"width\":") && line.ends_with('}'),
        "{line}"
    );
    for key in ["width", "ascent", "descent", "mark_x"] {
        assert!(line.contains(&format!("\"{key}\":")), "{key}: {line}");
    }
    assert!(line.contains("\"mark_x\":null"), "{line}");
    // Fixed places, as the SVG writes its numbers.
    let width = line
        .split("\"width\":")
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    assert_eq!(width.split('.').nth(1).map(str::len), Some(4), "{line}");
}

#[test]
fn tree_shows_rows() {
    let r = run(&["--tree", "--display", "a = b\n  = c"], "");
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out.lines().count(), 2, "{}", r.out);
    assert!(r.out.lines().all(|l| l.starts_with("[mark=")), "{}", r.out);
}

#[test]
fn a_closed_pipe_ends_quietly() {
    // The child writes only after it has read standard input, by which time the
    // read end of its output is gone.
    let mut child = Command::new(env!("CARGO_BIN_EXE_eqnsvg"))
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    child.stdin.take().unwrap().write_all(b"x").unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(
        o.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
}

#[test]
fn single_dash_words_are_options() {
    for a in ["-x", "-h", "-V"] {
        let r = run(&[a], "");
        assert_eq!(r.code, 2, "{a}");
        assert!(r.err.contains("unknown option"), "{}", r.err);
    }
}

#[test]
fn arguments_are_checked_before_stdin_is_read() {
    // Standard input stays open and empty until the child has exited: if the child
    // read it first, `wait` would never return.
    let mut child = Command::new(env!("CARGO_BIN_EXE_eqnsvg"))
        .args(["-", "--bogus"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(2));
}

#[test]
fn display_mathml_from_stdin() {
    let r = run(&["--mathml", "--display", "-"], "a = b\n  = c");
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.contains("<mtable"), "{}", r.out);
}

#[test]
fn unclosed_group_is_json_on_stderr() {
    let r = run(&["--text", "--format", "json", "(a"], "");
    assert_eq!(r.code, 1);
    assert!(
        r.err.contains("\"code\":\"eqn.unclosed-group\""),
        "{}",
        r.err
    );
    assert!(r.err.contains("\"severity\":\"error\""), "{}", r.err);
    assert!(
        r.err.contains("\"start\":") && r.err.contains("\"end\":"),
        "{}",
        r.err
    );
    assert_eq!(r.err.lines().count(), 1, "{}", r.err);
    assert!(r.out.is_empty());
}

#[test]
fn empty_expression() {
    let r = run(&["--text", "--format", "json", ""], "");
    assert_eq!(r.code, 1);
    assert!(r.err.contains("\"code\":\"eqn.empty\""), "{}", r.err);
}

#[test]
fn missing_defs_file_is_usage_error() {
    let r = run(&["--defs", "/nonexistent/none.defs", "x"], "");
    assert_eq!(r.code, 2);
}

#[test]
fn latex_mode() {
    let r = run(&["--latex", "x^2"], "");
    assert_eq!((r.code, r.out.as_str()), (0, "x^{2}\n"), "{}", r.err);
    let r = run(&["--latex", "--display", "a = b\n= c"], "");
    assert_eq!(
        (r.code, r.out.as_str()),
        (0, "\\begin{aligned} a &= b \\\\ &= c \\end{aligned}\n"),
        "{}",
        r.err
    );
    // `&` at a lone row's mark only when asked.
    let r = run(&["--latex", "a mark = b"], "");
    assert_eq!(r.out, "a = b\n", "{}", r.err);
    let r = run(&["--latex", "--align-mark", "a mark = b"], "");
    assert_eq!((r.code, r.out.as_str()), (0, "a &= b\n"), "{}", r.err);
    let r = run(&["--latex", "(a"], "");
    assert_eq!((r.code, r.out.as_str()), (1, ""), "{}", r.err);
}

#[test]
fn bad_usage() {
    assert_eq!(run(&["--bogus", "x"], "").code, 2);
    assert_eq!(run(&[], "").code, 2);
    assert_eq!(run(&["a", "b"], "").code, 2);
}

#[test]
fn control_characters_are_escaped_in_json() {
    let r = run(&["--text", "--format", "json", "(a\u{1}\u{7f}b"], "");
    assert_eq!(r.code, 1);
    assert!(
        r.err.chars().all(|c| !c.is_control() || c == '\n'),
        "{:?}",
        r.err
    );
    assert!(
        r.err
            .lines()
            .all(|l| l.starts_with("{\"origin\":") && l.ends_with('}')),
        "{:?}",
        r.err
    );
}

#[test]
fn json_position_counts_lines_and_characters() {
    let r = run(&["--format", "json", "a\n\u{e9}\u{1d465}(x"], "");
    assert_eq!(r.code, 1);
    assert!(
        r.err
            .contains("\"line\":2,\"column\":2,\"start\":4,\"end\":8,"),
        "{}",
        r.err
    );
}

#[test]
fn every_control_range_is_pictured() {
    let dir = std::env::temp_dir().join(format!("eqnsvg-pic-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("a\u{7f}b\u{80}c\u{9f}d.defs");
    std::fs::write(&f, "function (\n").unwrap();
    let r = run(&["--defs", f.to_str().unwrap(), "x"], "");
    let j = run(
        &["--format", "json", "--defs", f.to_str().unwrap(), "x"],
        "",
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(r.code, 1, "{}", r.err);
    assert!(
        r.err.contains("a\u{2421}b\u{fffd}c\u{fffd}d.defs:1:"),
        "{}",
        r.err
    );
    assert!(
        j.err.contains("a\\u007fb\\u0080c\\u009fd.defs\""),
        "{}",
        j.err
    );
}

#[test]
fn defs_file_is_used() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../corpus/eqn/mechanics.defs");
    let r = run(&["--defs", path, "--text", "L(q)"], "");
    assert_eq!(r.code, 0, "{}", r.err);
}

#[test]
fn bad_defs_content_reports_the_file_as_origin() {
    let dir = std::env::temp_dir().join(format!("eqnsvg-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("bad.defs");
    std::fs::write(&f, "function (\n").unwrap();
    let r = run(
        &["--format", "json", "--defs", f.to_str().unwrap(), "x"],
        "",
    );
    assert_eq!(r.code, 1, "{}", r.err);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(r.err.contains("bad.defs\",\"code\""), "{}", r.err);
}

/// What `eqnsvg ARGS < STDIN` writes to a terminal: run under a pseudo-terminal with
/// util-linux `script`. `None`, with a message, where `script` is absent.
fn on_terminal(args: &[&str], stdin: &str) -> Option<Vec<u8>> {
    let script = std::path::Path::new("/usr/bin/script");
    if !script.exists() {
        eprintln!("skipped: /usr/bin/script is absent, so no pseudo-terminal");
        return None;
    }
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("eqnsvg-tty-{}-{call}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("in");
    std::fs::write(&input, stdin).unwrap();
    let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let mut cmd = quote(env!("CARGO_BIN_EXE_eqnsvg"));
    for a in args {
        cmd.push(' ');
        cmd.push_str(&quote(a));
    }
    cmd.push_str(" < ");
    cmd.push_str(&quote(input.to_str().unwrap()));
    let o = Command::new(script)
        .args(["-qec", &cmd, "/dev/null"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    Some(o.stdout)
}

/// A source whose quoted text holds an escape sequence that clears the screen.
const CLEAR: &str = "x + \"a\u{1b}[2Jb\"";

#[test]
fn a_document_on_a_terminal_is_cleaned() {
    for mode in [
        "--text", "--tree", "--mathml", "--svg", "--figure", "--latex",
    ] {
        let Some(out) = on_terminal(&[mode, "-"], CLEAR) else {
            return;
        };
        assert!(
            !out.contains(&0x1b),
            "{mode}: {:?}",
            String::from_utf8_lossy(&out)
        );
        let out = String::from_utf8(out).unwrap();
        assert!(!out.contains("error"), "{mode}: {out}");
        if mode == "--text" || mode == "--tree" {
            assert!(out.contains("a\u{241b}[2Jb"), "{mode}: {out:?}");
        }
    }
    // Diagnostics on the terminal are pictured too, the argument a usage error echoes
    // among them.
    let Some(out) = on_terminal(&["--format", "\u{1b}[2J"], "") else {
        return;
    };
    let out = String::from_utf8(out).unwrap();
    assert!(!out.contains('\u{1b}'), "{out:?}");
    assert!(out.contains("\u{241b}[2J"), "{out:?}");
}

#[test]
fn a_document_through_a_pipe_is_exact() {
    let r = run(&["--text", "-"], CLEAR);
    assert_eq!(
        (r.code, r.out.as_str()),
        (0, "x + a\u{1b}[2Jb\n"),
        "{}",
        r.err
    );
    let r = run(&["--tree", "-"], CLEAR);
    assert!(r.out.contains("a\u{1b}[2Jb"), "{:?}", r.out);
    // LaTeX sets a control character in text as a space, before any cleaning.
    let r = run(&["--latex", "-"], CLEAR);
    assert_eq!(r.out, "x + \\text{a [2Jb}\n", "{}", r.err);
}

#[test]
fn usage_errors_picture_what_they_echo() {
    for args in [
        &["--format", "x\u{1b}[2J\ny"][..],
        &["--\u{1b}[2J"][..],
        &["--defs"][..],
    ] {
        let r = run(args, "");
        assert_eq!(r.code, 2, "{args:?}");
        assert!(
            !r.err.chars().any(|c| c.is_control() && c != '\n'),
            "{args:?}: {:?}",
            r.err
        );
        // One line of message, and the usage line.
        assert_eq!(r.err.lines().count(), 2, "{args:?}: {:?}", r.err);
    }
    let r = run(&["--format", "x\u{1b}[2J\ny"], "");
    assert!(r.err.contains("x\u{241b}[2J\u{240a}y"), "{:?}", r.err);
}

#[test]
fn every_mode_applies_output_limit() {
    for mode in [
        "--svg", "--mathml", "--text", "--figure", "--latex", "--tree",
    ] {
        let r = run(&[mode, "--max-output-bytes", "8", "x^2 + y + z"], "");
        assert_eq!(r.code, 1, "{mode}: {}", r.err);
        assert!(r.err.contains("limit.output"), "{mode}: {}", r.err);
        assert_eq!(r.out, "", "{mode}");
    }
}

#[test]
fn oversized_defs_file_is_limit_input() {
    let path = std::env::temp_dir().join(format!("eqnsvg-big-{}.defs", std::process::id()));
    std::fs::write(&path, "#".repeat(1024 * 1024 + 1)).unwrap();
    let r = run(&["--defs", path.to_str().unwrap(), "x"], "");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(r.code, 1, "{}", r.err);
    assert!(r.err.contains("limit.input"), "{}", r.err);
    assert!(r.err.contains(".defs"), "{}", r.err);
}

/// An endless standard input is refused at `max_input_bytes` + 1, not read to its end
/// (final review minor 3). An endless `--defs` is a device, refused before it is read
/// (`defs_directory_or_device_refused`).
#[test]
fn endless_stdin_is_limit_input() {
    let start = std::time::Instant::now();
    let o = Command::new(env!("CARGO_BIN_EXE_eqnsvg"))
        .args(["--text", "-"])
        .stdin(std::fs::File::open("/dev/zero").unwrap())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(err.contains("limit.input"), "{err}");
    assert!(o.stdout.is_empty());
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

/// A character cut in two at `max_input_bytes` + 1 is still `limit.input`, and a text
/// within the limit that is not UTF-8 is still refused as such.
#[test]
fn input_cut_inside_a_character_is_limit_input() {
    let path = std::env::temp_dir().join(format!("eqnsvg-cut-{}.defs", std::process::id()));
    let mut text = "#".repeat(1024 * 1024 - 1).into_bytes();
    text.extend("é".repeat(4).as_bytes());
    std::fs::write(&path, &text).unwrap();
    let r = run(&["--defs", path.to_str().unwrap(), "x"], "");
    std::fs::write(&path, b"function f\n\xff\n").unwrap();
    let bad = run(&["--defs", path.to_str().unwrap(), "x"], "");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(r.code, 1, "{}", r.err);
    assert!(r.err.contains("limit.input"), "{}", r.err);
    assert_eq!(bad.code, 2, "{}", bad.err);
    assert!(bad.err.contains("UTF-8"), "{}", bad.err);
}

#[test]
fn oversized_expression_is_limit_input() {
    let r = run(&["--text", "-"], &"x".repeat(1024 * 1024 + 1));
    assert_eq!(r.code, 1, "{}", r.err);
    assert!(r.err.contains("limit.input"), "{}", r.err);
}

/// A directory under the crate's `target/tmp`, removed on drop.
struct TmpDir(std::path::PathBuf);

impl TmpDir {
    fn new(test: &str) -> TmpDir {
        let p = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("eqnsvg-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        TmpDir(p)
    }
}

impl Drop for TmpDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
#[test]
fn defs_fifo_refused() {
    let d = TmpDir::new("defs_fifo");
    let fifo = d.0.join("f.defs");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let r = run_bounded(&["--defs", fifo.to_str().unwrap(), "x"]);
    assert_eq!(r.code, 2, "{}", r.err);
    assert!(r.err.contains("f.defs"), "{}", r.err);
    assert!(r.err.contains("not a regular file"), "{}", r.err);
    assert_eq!(r.out, "");
}

#[cfg(unix)]
#[test]
fn defs_directory_or_device_refused() {
    let d = TmpDir::new("defs_directory");
    for path in [d.0.to_str().unwrap(), "/dev/null", "/dev/zero"] {
        let r = run_bounded(&["--defs", path, "x"]);
        assert_eq!(r.code, 2, "{path}: {}", r.err);
        assert!(r.err.contains("not a regular file"), "{path}: {}", r.err);
        assert_eq!(r.out, "", "{path}");
    }
}

#[cfg(unix)]
#[test]
fn defs_path_may_pass_through_a_link() {
    let d = TmpDir::new("defs_link");
    std::fs::write(d.0.join("m.defs"), "function f g\n").unwrap();
    std::os::unix::fs::symlink(d.0.join("m.defs"), d.0.join("link.defs")).unwrap();
    let r = run_bounded(&[
        "--text",
        "--defs",
        d.0.join("link.defs").to_str().unwrap(),
        "x",
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
}
