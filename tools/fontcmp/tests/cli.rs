use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::{Command, Output, Stdio};

fn run(args: &[&std::ffi::OsStr], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fontcmp"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn os(s: &str) -> &std::ffi::OsStr {
    std::ffi::OsStr::new(s)
}

#[test]
fn non_utf8_is_usage_error() {
    let o = run(
        &[
            os("--font"),
            os("stix2"),
            std::ffi::OsStr::from_bytes(b"x\xff"),
        ],
        "",
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("UTF-8"));
}

#[test]
fn dash_reads_stdin() {
    let piped = run(&[os("--font"), os("stix2"), os("-")], "x^2");
    let given = run(&[os("--font"), os("stix2"), os("x^2")], "");
    assert_eq!(piped.status.code(), Some(0));
    assert!(piped.stdout.starts_with(b"<svg"));
    assert_eq!(piped.stdout, given.stdout);
    // After `--`, `-` is the expression itself, the minus sign standing alone
    // (notation §6), not stdin; and a second operand is too many.
    let literal = run(&[os("--font"), os("stix2"), os("--"), os("-")], "x^2");
    assert_eq!(literal.status.code(), Some(0));
    assert!(literal.stdout.starts_with(b"<svg"));
    assert_ne!(literal.stdout, piped.stdout);
    let two = run(&[os("--font"), os("stix2"), os("-"), os("x")], "");
    assert_eq!(two.status.code(), Some(2));
}

/// No control character but the line feeds that end its lines.
fn clean(bytes: &[u8]) -> bool {
    !String::from_utf8_lossy(bytes)
        .chars()
        .any(|c| c.is_control() && c != '\n')
}

#[test]
fn messages_picture_control_characters() {
    // An option it echoes, a file's name, and a diagnostic quoting the source.
    let o = run(&[os("--font"), os("stix2"), os("--\u{1b}[2J")], "");
    assert_eq!(o.status.code(), Some(2));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(clean(&o.stderr) && err.contains("--\u{241b}[2J"), "{err:?}");
    let o = run(
        &[
            os("--font"),
            os("stix2"),
            os("--defs"),
            os("/nonexistent/\u{1b}x\n.defs"),
            os("x"),
        ],
        "",
    );
    assert_eq!(o.status.code(), Some(2));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        clean(&o.stderr) && err.contains("\u{241b}x\u{240a}.defs"),
        "{err:?}"
    );
    let o = run(&[os("--font"), os("stix2"), os("x\u{1b}y")], "");
    assert_eq!(o.status.code(), Some(1));
    assert!(clean(&o.stderr), "{:?}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn a_document_on_a_terminal_is_cleaned() {
    let script = std::path::Path::new("/usr/bin/script");
    if !script.exists() {
        eprintln!("skipped: /usr/bin/script is absent, so no pseudo-terminal");
        return;
    }
    let dir = std::env::temp_dir().join(format!("fontcmp-tty-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("in.eqn");
    std::fs::write(&input, "x + \"a\u{1b}[2Jb\"").unwrap();
    let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let cmd = format!(
        "{} --font dejavu - < {}",
        quote(env!("CARGO_BIN_EXE_fontcmp")),
        quote(input.to_str().unwrap())
    );
    let o = Command::new(script)
        .args(["-qec", &cmd, "/dev/null"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        o.stdout.starts_with(b"<svg"),
        "{:?}",
        String::from_utf8_lossy(&o.stdout)
    );
    assert!(!o.stdout.contains(&0x1b));
}
