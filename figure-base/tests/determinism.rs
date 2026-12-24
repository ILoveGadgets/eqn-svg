//! Determinism: figure-base's results, checked against vectors in `corpus/figure/`.
//!
//! `math_vectors_match` reads two files that `tools/figure/math_vectors.py` writes (see
//! `corpus/figure/README.md`):
//!
//! - `math-oracle.tsv`, glibc's results through Python. `floor`, `ceil`, `trunc` and
//!   `sqrt` must equal them bit for bit; `exp`, `log`, `log10` and `pow` must be within
//!   1 ulp, counted along the ordered floats (so `-0` and `+0` are 0 ulp apart).
//! - `math-pinned.tsv`, our own results, which must not change: every row bit for bit,
//!   with any NaN as `nan`.
//!
//! - `FIGURE_MATH_UPDATE=1` rewrites `ours` in the pinned file from our results, and passes.
//! - `FIGURE_SAMPLE=N` checks every N-th row of each file only, and says how many.
//!
//! `format_vectors_match` reads `format.tsv`, which `tools/figure/format_vectors.py` writes:
//! C99's `sprintf` results, through Python's `%`, which `sprintf` must equal exactly.
//!
//! Every file is read relative to `CARGO_MANIFEST_DIR`.

use figure_base::format::{Arg, sprintf};
use figure_base::math;
use std::fmt::Write as _;

const ORACLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../corpus/figure/math-oracle.tsv"
);
const PINNED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../corpus/figure/math-pinned.tsv"
);
const FORMATS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../corpus/figure/format.tsv");
const FORMAT_COMMAND: &str = "python3 -I tools/figure/format_vectors.py";
const UPDATE_COMMAND: &str = "FIGURE_MATH_UPDATE=1 cargo test -p figure-base --test determinism";
const GENERATE_COMMAND: &str = "python3 -I tools/figure/math_vectors.py";
/// The second line of the pinned file, as `math_vectors.py` writes it too.
const PINNED_KEYS: &str =
    "# The keys are written by tools/figure/math_vectors.py; see corpus/figure/README.md.";

/// A mismatch report lists at most this many rows.
const REPORT_LIMIT: usize = 20;

/// A function the vectors name: how to call it, and whether it must equal glibc exactly.
struct Function {
    call: fn(f64, f64) -> f64,
    exact: bool,
}

fn function(name: &str) -> Option<Function> {
    let (call, exact): (fn(f64, f64) -> f64, bool) = match name {
        "floor" => (|x, _| math::floor(x), true),
        "ceil" => (|x, _| math::ceil(x), true),
        "trunc" => (|x, _| math::trunc(x), true),
        "sqrt" => (|x, _| math::sqrt(x), true),
        "exp" => (|x, _| math::exp(x), false),
        "log" => (|x, _| math::ln(x), false),
        "log10" => (|x, _| math::log10(x), false),
        "sin" => (|x, _| math::sin(x), false),
        "cos" => (|x, _| math::cos(x), false),
        "pow" => (math::pow, false),
        "atan2" => (math::atan2, false),
        _ => return None,
    };
    Some(Function { call, exact })
}

/// One row of either file: the function, its inputs as bits, and the last column.
struct Row {
    name: String,
    x: u64,
    y: Option<u64>,
    value: String,
}

impl Row {
    /// Our result for the row's inputs.
    fn ours(&self) -> Result<f64, String> {
        let f = function(&self.name).ok_or_else(|| format!("no function {:?}", self.name))?;
        let y = self.y.map_or(0.0, f64::from_bits);
        Ok((f.call)(f64::from_bits(self.x), y))
    }

    /// The call, as `fn(x)` or `fn(x, y)`, with each input as bits and as a number.
    fn call(&self) -> String {
        let arg = |b: u64| format!("{b:016x} ({:e})", f64::from_bits(b));
        match self.y {
            None => format!("{}({})", self.name, arg(self.x)),
            Some(y) => format!("{}({}, {})", self.name, arg(self.x), arg(y)),
        }
    }
}

/// 16 lowercase hex digits, as bits.
fn hex_bits(s: &str) -> Option<u64> {
    let ok = s.len() == 16 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    ok.then(|| u64::from_str_radix(s, 16).ok()).flatten()
}

/// A result as a pinned file writes it: its bits, or `nan` for any NaN.
fn pinned_text(v: f64) -> String {
    if v.is_nan() {
        "nan".to_string()
    } else {
        format!("{:016x}", v.to_bits())
    }
}

/// The rows of a vector file, every `sample`-th from the first, and how many rows it has.
fn read_rows(path: &str, sample: usize) -> Result<(Vec<Row>, usize), String> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        format!("{path}: {e}\nwrite it with: {GENERATE_COMMAND}, then: {UPDATE_COMMAND}")
    })?;
    parse_rows(path, &text, sample)
}

/// The rows of `text`, the file at `path`, every `sample`-th from the first, and how many
/// rows it has. A row not sampled is not parsed: under Miri a sampled run cannot afford it.
fn parse_rows(path: &str, text: &str, sample: usize) -> Result<(Vec<Row>, usize), String> {
    let mut rows = Vec::new();
    let mut total = 0;
    for (n, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        total += 1;
        if (total - 1) % sample != 0 {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let row = match fields[..] {
            [name, x, y, value] if function(name).is_some() => {
                // pow and atan2 have a y; every other function has none.
                let y = match (name == "pow" || name == "atan2", y.is_empty()) {
                    (false, true) => Some(None),
                    (true, false) => hex_bits(y).map(Some),
                    _ => None,
                };
                hex_bits(x).zip(y).map(|(x, y)| Row {
                    name: name.to_string(),
                    x,
                    y,
                    value: value.to_string(),
                })
            }
            _ => None,
        };
        rows.push(row.ok_or_else(|| {
            format!(
                "{path}: line {}: not `fn<TAB>x<TAB>y<TAB>bits`: {line:?}",
                n + 1
            )
        })?);
    }
    Ok((rows, total))
}

/// The distance from `a` to `b` in ulps: the number of steps along the ordered floats
/// from `a` to `b`, 0 when they are equal. `-0` and `+0` are the same point.
fn ulps(a: f64, b: f64) -> u64 {
    let ordered = |v: f64| {
        let bits = v.to_bits();
        if bits >> 63 == 1 {
            -((bits & !(1 << 63)) as i64)
        } else {
            bits as i64
        }
    };
    ordered(a).abs_diff(ordered(b))
}

/// Whether our result `ours` is close enough to glibc's: the same bits if `exact`, and
/// otherwise within 1 ulp and of glibc's sign, never NaN, an infinity only where glibc has
/// the same infinity, and every zero glibc gives with its sign.
fn matches_glibc(exact: bool, ours: f64, glibc: f64) -> bool {
    if exact || glibc == 0.0 || glibc.is_infinite() {
        return ours.to_bits() == glibc.to_bits();
    }
    !ours.is_nan()
        && !ours.is_infinite()
        && ours.is_sign_negative() == glibc.is_sign_negative()
        && ulps(ours, glibc) <= 1
}

/// Every way the oracle rows disagree with our results.
fn check_oracle(rows: &[Row]) -> Vec<String> {
    let mut out = Vec::new();
    for row in rows {
        let entry = match (row.ours(), hex_bits(&row.value)) {
            (Err(e), _) => e,
            (Ok(_), None) => format!(
                "{}: glibc is {:?}, not 16 hex digits",
                row.call(),
                row.value
            ),
            (Ok(ours), Some(glibc)) => {
                let glibc = f64::from_bits(glibc);
                let distance = ulps(ours, glibc);
                let exact = function(&row.name).is_some_and(|f| f.exact);
                if matches_glibc(exact, ours, glibc) {
                    continue;
                }
                format!(
                    "{}: ours {:016x} ({ours:e}), glibc {:016x} ({glibc:e}), {distance} ulp{}",
                    row.call(),
                    ours.to_bits(),
                    glibc.to_bits(),
                    if exact { ", must be exact" } else { "" }
                )
            }
        };
        out.push(entry);
    }
    out
}

/// Every way the pinned rows disagree with our results.
fn check_pinned(rows: &[Row]) -> Vec<String> {
    let mut out = Vec::new();
    for row in rows {
        match row.ours() {
            Ok(v) if pinned_text(v) == row.value => {}
            Ok(v) => out.push(format!(
                "{}: ours {}, pinned {:?}",
                row.call(),
                pinned_text(v),
                row.value
            )),
            Err(e) => out.push(e),
        }
    }
    out
}

/// The MATH_VERSION the pinned file's first line records.
fn pinned_version(path: &str) -> Option<u32> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .next()?
        .strip_prefix("# MATH_VERSION ")?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// The pinned file for `rows`, which must be all of its rows, with `ours` as now.
fn pinned_file(rows: &[Row]) -> Result<String, String> {
    let mut out = format!(
        "# MATH_VERSION {} -- ours written by: {UPDATE_COMMAND}\n{PINNED_KEYS}\n# fn\tx\ty\tours\n",
        math::MATH_VERSION
    );
    for row in rows {
        let y = row.y.map_or(String::new(), |y| format!("{y:016x}"));
        let ours = pinned_text(row.ours()?);
        let _ = writeln!(out, "{}\t{:016x}\t{y}\t{ours}", row.name, row.x);
    }
    Ok(out)
}

fn env_flag(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// The value of `FIGURE_SAMPLE`: 1 if it is unset.
fn sample() -> usize {
    match env_flag("FIGURE_SAMPLE") {
        Some(n) => n
            .parse::<usize>()
            .ok()
            .filter(|&n| n > 0)
            .unwrap_or_else(|| panic!("FIGURE_SAMPLE must be a positive count, not {n:?}")),
        None => 1,
    }
}

#[test]
fn math_vectors_match() {
    let sample = sample();
    let update = match env_flag("FIGURE_MATH_UPDATE").as_deref() {
        None => false,
        Some("1") => true,
        Some(v) => panic!("FIGURE_MATH_UPDATE must be 1 to rewrite the pinned file, not {v:?}"),
    };
    assert!(
        !(update && sample > 1),
        "FIGURE_MATH_UPDATE needs every row; unset FIGURE_SAMPLE"
    );
    let (oracle, oracle_total) = read_rows(ORACLE, sample).unwrap_or_else(|e| panic!("{e}"));
    let (pinned, pinned_total) = read_rows(PINNED, sample).unwrap_or_else(|e| panic!("{e}"));
    let mut failures: Vec<String> = check_oracle(&oracle)
        .into_iter()
        .map(|e| format!("oracle: {e}"))
        .collect();
    if update {
        let text = pinned_file(&pinned).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(PINNED, text).unwrap();
        println!("wrote {} rows to {PINNED}", pinned.len());
    } else {
        let version = pinned_version(PINNED);
        if version != Some(math::MATH_VERSION) {
            failures.push(format!(
                "pinned: the file records MATH_VERSION {}, and the library is at {}",
                version.map_or("(none)".to_string(), |v| v.to_string()),
                math::MATH_VERSION
            ));
        }
        failures.extend(
            check_pinned(&pinned)
                .into_iter()
                .map(|e| format!("pinned: {e}")),
        );
    }
    // On stderr, which a passing test under `cargo test` still captures.
    eprintln!(
        "FIGURE_SAMPLE={sample}: checked {} of {} math rows",
        oracle.len() + pinned.len(),
        oracle_total + pinned_total
    );
    if failures.is_empty() {
        return;
    }
    let mut report = format!("{} math rows differ:\n", failures.len());
    for f in failures.iter().take(REPORT_LIMIT) {
        let _ = writeln!(report, "  {f}");
    }
    if failures.len() > REPORT_LIMIT {
        let _ = writeln!(report, "  ... and {} more", failures.len() - REPORT_LIMIT);
    }
    let _ = writeln!(
        report,
        "after an intentional change, bump math::MATH_VERSION, review it and run: {UPDATE_COMMAND}"
    );
    panic!("{report}");
}

#[test]
fn ulps_count_along_the_ordered_floats() {
    assert_eq!(ulps(1.0, 1.0), 0);
    assert_eq!(ulps(0.0, -0.0), 0);
    assert_eq!(ulps(1.0, f64::from_bits(1.0f64.to_bits() + 1)), 1);
    assert_eq!(ulps(f64::from_bits(1), -f64::from_bits(1)), 2);
    assert_eq!(ulps(f64::MAX, f64::INFINITY), 1);
    assert_eq!(pinned_text(f64::NAN), "nan");
    assert_eq!(pinned_text(-f64::NAN), "nan");
    assert_eq!(hex_bits("3ff0000000000000"), Some(1.0f64.to_bits()));
    assert_eq!(hex_bits("3FF0000000000000"), None);
    assert_eq!(hex_bits("+ff0000000000000"), None);
}

#[test]
fn oracle_comparison_rejects_planted_errors() {
    let next = |v: f64| f64::from_bits(v.to_bits() + 1);
    // Within 1 ulp passes; 2 ulp, NaN, and anything but equal bits when exact do not.
    assert!(matches_glibc(false, next(1.5), 1.5));
    assert!(!matches_glibc(false, next(next(1.5)), 1.5));
    assert!(!matches_glibc(false, f64::NAN, 1.5));
    assert!(!matches_glibc(true, next(1.5), 1.5));
    assert!(!matches_glibc(true, 0.0, -0.0));
    // The sign of a zero must match glibc's.
    assert!(matches_glibc(false, -0.0, -0.0));
    assert!(!matches_glibc(false, 0.0, -0.0));
    assert!(!matches_glibc(false, -0.0, 0.0));
    // A zero 1 ulp from glibc's least subnormal passes only with glibc's sign.
    let tiny = f64::from_bits(1);
    assert!(matches_glibc(false, 0.0, tiny));
    assert!(!matches_glibc(false, -0.0, tiny));
    assert!(!matches_glibc(false, 0.0, -tiny));
    assert!(matches_glibc(false, tiny, f64::from_bits(2)));
    // An infinity matches only the same infinity.
    assert!(!matches_glibc(false, f64::INFINITY, f64::MAX));
    assert!(!matches_glibc(false, f64::NEG_INFINITY, f64::MIN));
    assert!(!matches_glibc(false, f64::MAX, f64::INFINITY));
    assert!(matches_glibc(false, f64::INFINITY, f64::INFINITY));
}

#[test]
fn rows_with_a_wrong_y_are_refused() {
    let header = "# fn\tx\ty\tglibc\n";
    let one = "exp\t3ff0000000000000\t\t4005bf0a8b145769\n";
    let two = "pow\t4000000000000000\t4008000000000000\t4020000000000000\n";
    let (rows, total) = parse_rows("t", &format!("{header}{one}{two}"), 1).unwrap();
    assert_eq!((rows.len(), total), (2, 2));
    assert_eq!((rows[0].y, rows[1].y), (None, Some(3.0f64.to_bits())));
    for bad in [
        "exp\t3ff0000000000000\t4008000000000000\t4005bf0a8b145769\n",
        "pow\t4000000000000000\t\t4020000000000000\n",
        "pow\t4000000000000000\t4008\t4020000000000000\n",
        "cbrt\t3ff0000000000000\t\t3ff0000000000000\n",
    ] {
        let err = parse_rows("t", &format!("{header}{bad}"), 1).err();
        assert!(
            err.as_deref().is_some_and(|e| e.contains("line 2")),
            "{bad:?}: {err:?}"
        );
    }
}

/// A row's argument as the format file writes it.
enum FormatArg {
    Num(f64),
    Str(String),
}

/// One row of the format file.
struct FormatRow {
    id: String,
    format: String,
    expected: String,
    args: Vec<FormatArg>,
}

/// A text field of the format file, with `\\`, `\t`, `\n` and `\xHH` read back.
fn unescape(s: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next()? {
            '\\' => '\\',
            't' => '\t',
            'n' => '\n',
            'x' => {
                let hex: String = chars.by_ref().take(2).collect();
                let ok =
                    hex.len() == 2 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
                char::from_u32(u32::from_str_radix(&hex, 16).ok().filter(|_| ok)?)?
            }
            _ => return None,
        });
    }
    Some(out)
}

/// The rows of the format file `text`, every `sample`-th from the first, and how many
/// rows it has. A row not sampled is not parsed.
fn parse_format_rows(text: &str, sample: usize) -> Result<(Vec<FormatRow>, usize), String> {
    let mut rows = Vec::new();
    let mut total = 0;
    for (n, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        total += 1;
        if (total - 1) % sample != 0 {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let row = match fields[..] {
            [id, format, expected, ref args @ ..] => (|| {
                let args = args
                    .iter()
                    .map(|a| match a.split_at_checked(2)? {
                        ("n:", b) => hex_bits(b).map(|b| FormatArg::Num(f64::from_bits(b))),
                        ("s:", s) => unescape(s).map(FormatArg::Str),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(FormatRow {
                    id: id.to_string(),
                    format: unescape(format)?,
                    expected: unescape(expected)?,
                    args,
                })
            })(),
            _ => None,
        };
        rows.push(row.ok_or_else(|| {
            format!(
                "{FORMATS}: line {}: not `id<TAB>format<TAB>expected<TAB>arg...`: {line:?}",
                n + 1
            )
        })?);
    }
    Ok((rows, total))
}

/// Every way `sprintf` disagrees with the format rows.
fn check_formats(rows: &[FormatRow]) -> Vec<String> {
    let mut out = Vec::new();
    for row in rows {
        let args: Vec<Arg<'_>> = row
            .args
            .iter()
            .map(|a| match a {
                FormatArg::Num(x) => Arg::Num(*x),
                FormatArg::Str(s) => Arg::Str(s),
            })
            .collect();
        let call = || {
            let shown: Vec<String> = row
                .args
                .iter()
                .map(|a| match a {
                    FormatArg::Num(x) => format!("{:016x} ({x:e})", x.to_bits()),
                    FormatArg::Str(s) => format!("{s:?}"),
                })
                .collect();
            format!(
                "{}: sprintf({:?}, [{}])",
                row.id,
                row.format,
                shown.join(", ")
            )
        };
        match sprintf(&row.format, &args) {
            Ok(s) if s == row.expected => {}
            Ok(s) => out.push(format!("{}: ours {s:?}, C99 {:?}", call(), row.expected)),
            Err(e) => out.push(format!("{}: ours {e:?}, C99 {:?}", call(), row.expected)),
        }
    }
    out
}

#[test]
fn format_vectors_match() {
    let sample = sample();
    let text = std::fs::read_to_string(FORMATS)
        .unwrap_or_else(|e| panic!("{FORMATS}: {e}\nwrite it with: {FORMAT_COMMAND}"));
    let (rows, total) = parse_format_rows(&text, sample).unwrap_or_else(|e| panic!("{e}"));
    let failures = check_formats(&rows);
    // On stderr, which a passing test under `cargo test` still captures.
    eprintln!(
        "FIGURE_SAMPLE={sample}: checked {} of {total} format rows",
        rows.len()
    );
    if failures.is_empty() {
        return;
    }
    let mut report = format!("{} format rows differ:\n", failures.len());
    for f in failures.iter().take(REPORT_LIMIT) {
        let _ = writeln!(report, "  {f}");
    }
    if failures.len() > REPORT_LIMIT {
        let _ = writeln!(report, "  ... and {} more", failures.len() - REPORT_LIMIT);
    }
    let _ = writeln!(
        report,
        "if core::fmt's digits differ from C99's, the fix is an exact decimal conversion \
         in figure_base::format, never a change to the vectors"
    );
    panic!("{report}");
}

#[test]
fn format_rows_are_read_back() {
    let text = "# id\tformat\texpected\targ...\n\
                a.1\t%s|%d\\t\tx\\x01\\\\|1\\t\ts:x\\x01\\\\\tn:3ff0000000000000\n";
    let (rows, total) = parse_format_rows(text, 1).unwrap();
    assert_eq!((rows.len(), total), (1, 1));
    assert_eq!(rows[0].format, "%s|%d\t");
    assert_eq!(rows[0].expected, "x\u{1}\\|1\t");
    assert!(
        matches!(&rows[0].args[..], [FormatArg::Str(s), FormatArg::Num(x)] if s == "x\u{1}\\" && *x == 1.0)
    );
    assert!(check_formats(&rows).is_empty());
    for bad in [
        "a.1\t%d\t1\tn:3ff0\n",
        "a.1\t%d\t1\tq:1\n",
        "a.1\t%d\\q\t1\tn:3ff0000000000000\n",
        "a.1\t%d\t1\\x4\tn:3ff0000000000000\n",
        "a.1\t%d\n",
    ] {
        let err = parse_format_rows(&format!("# h\n{bad}"), 1).err();
        assert!(
            err.as_deref().is_some_and(|e| e.contains("line 2")),
            "{bad:?}: {err:?}"
        );
    }
}

/// SplitMix64 known answers.
///
/// The reference is Sebastiano Vigna's `splitmix64.c` (public domain, CC0):
///
/// ```c
/// uint64_t next(void) {
///     uint64_t z = (x += 0x9e3779b97f4a7c15);
///     z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9;
///     z = (z ^ (z >> 27)) * 0x94d049bb133111eb;
///     return z ^ (z >> 31);
/// }
/// ```
///
/// The expected values were computed from that algorithm in a few lines of Python
/// (independently of the Rust code): seed 0 gives the first four outputs below, the
/// 10,000th output is `0x488601e3f80e210a`, and seed `u64::MAX` starts `0xe4d971771b652c20`.
#[test]
fn prng_known_answers() {
    use figure_base::rand::{PRNG_VERSION, SplitMix64};
    assert_eq!(PRNG_VERSION, 1);

    let mut g = SplitMix64::new(0);
    assert_eq!(g.next_u64(), 0xe220a8397b1dcdaf);
    assert_eq!(g.next_u64(), 0x6e789e6aa1b965f4);
    assert_eq!(g.next_u64(), 0x06c45d188009454f);
    assert_eq!(g.next_u64(), 0xf88bb8a8724c81ec);

    // (0xe220a8397b1dcdaf >> 11) / 2^53, exactly representable.
    let mut g = SplitMix64::new(0);
    let f = g.next_f64();
    assert_eq!(f.to_bits(), 0x3fec4415072f63b9);
    assert_eq!(
        f,
        (0xe220a8397b1dcdaf_u64 >> 11) as f64 / 9007199254740992.0
    );

    assert_eq!(SplitMix64::new(u64::MAX).next_u64(), 0xe4d971771b652c20);

    // Ten thousand steps: every float is in [0, 1), and the stream lands on a pinned value.
    let mut g = SplitMix64::new(0);
    for _ in 0..9_999 {
        let f = g.next_f64();
        assert!((0.0..1.0).contains(&f), "{f}");
    }
    assert_eq!(g.next_u64(), 0x488601e3f80e210a);
    // The generator is a plain value: a clone continues identically.
    let mut h = g.clone();
    assert_eq!(g.next_u64(), h.next_u64());
    assert_eq!(g, h);
}
