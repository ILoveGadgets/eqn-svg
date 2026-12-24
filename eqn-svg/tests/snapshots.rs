//! Conformance snapshots: every case of the SICM corpus in every output, pinned byte
//! for byte by SHA-256 in the corpus's `snapshots.tsv`; and the diagnostics corpus,
//! `corpus/eqn/diagnostics.jsonl`, which pins the code and span of every refusal.
//! See `docs/notes/snapshots.md`.
//!
//! - `EQN_SNAPSHOT_UPDATE=1` rewrites the manifest from a fresh render, and passes.
//! - `EQN_SNAPSHOT_SAMPLE=N` checks every N-th corpus case only, and says how many.
//!
//! The SICM corpus and its manifest are in the `sicm-eqn-corpus` repository
//! (`tests/common/mod.rs` says where they are looked for); without them the corpus
//! tests are skipped. The diagnostics corpus is read relative to `CARGO_MANIFEST_DIR`.

mod common;

use common::json::{self, Value};
use eqn_svg::{
    Defs, Diagnostic, LatexOptions, LayoutOptions, Limits, Location, Origin, Style, SvgOptions,
    output_too_large, parse, render_svg, render_svg_with, terminal,
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The manifest's file name, in the SICM corpus's directory.
const MANIFEST: &str = "snapshots.tsv";
const DIAGNOSTICS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../corpus/eqn/diagnostics.jsonl"
);
const UPDATE_COMMAND: &str = "EQN_SNAPSHOT_UPDATE=1 cargo test -p eqn-svg --test snapshots";

/// The outputs of a case that renders, in the manifest's order.
const MODES: [&str; 4] = ["latex", "mathml", "svg", "text"];

/// A mismatch report lists at most this many rows.
const REPORT_LIMIT: usize = 20;

/// Codes that no case of the diagnostics corpus can raise, with the reason.
const UNREACHABLE: &[(&str, &str)] = &[
    (
        "eqn.source-too-large",
        "needs a source over 4 GiB, and limit.input refuses any text over max_input_bytes first",
    ),
    (
        "limit.steps",
        "reserved for grap; eqn-svg bounds expansion by limit.tokens and limit.depth",
    ),
];

/// Codes that `render_svg` cannot raise but `Expr::layout` can, with the reason. Their
/// cases carry a `font_size` and so are laid out directly.
const LAYOUT_ONLY: &[(&str, &str)] = &[(
    "eqn.bad-font-size",
    "render_svg always lays out at FONT_SIZE; a case reaches it through Expr::layout with its font_size",
)];

/// One output of one case, as rendered now.
struct Fresh {
    id: String,
    mode: &'static str,
    bytes: Vec<u8>,
}

impl Fresh {
    fn sha(&self) -> String {
        hex(&self.bytes)
    }
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// `code start end` per diagnostic, one per line: what an `error` row digests, and what
/// the diagnostics corpus compares.
fn diagnostic_lines(diags: &[Diagnostic]) -> String {
    let mut out = String::new();
    for d in diags {
        match &d.location {
            Location::Source { span, .. } => {
                let _ = writeln!(out, "{} {} {}", d.code.0, span.start, span.end);
            }
            Location::Data { .. } => {
                let _ = writeln!(out, "{} - -", d.code.0);
            }
        }
    }
    out
}

/// The package defs, compiled as `eqnsvg --defs mechanics.defs` compiles them.
fn package_defs(text: &str) -> Defs {
    Defs::compile(&[], &[(Origin(1), text)], &Limits::default())
        .unwrap()
        .value
}

/// The four outputs of one case, as `eqnsvg` writes each (without its final newline),
/// under the default options and limits. A case whose parse, or any one output, fails
/// gives a single `error` output instead: the diagnostics of the first failure in mode
/// order, as `code start end` lines.
fn render_case(defs: &Defs, id: &str, source: &str, style: Style) -> Vec<Fresh> {
    let limits = Limits::default();
    let error = |diags: &[Diagnostic]| {
        vec![Fresh {
            id: id.to_string(),
            mode: "error",
            bytes: diagnostic_lines(diags).into_bytes(),
        }]
    };
    let expr = match parse(defs, source, style, &limits) {
        Ok(o) => o.value,
        Err(e) => return error(&e),
    };
    let mut out = Vec::new();
    for mode in MODES {
        let text = match mode {
            "latex" => expr.to_latex(&LatexOptions::default()),
            "mathml" => expr.to_mathml(style),
            "text" => expr.to_text(),
            _ => match render_svg(defs, source, style, &SvgOptions::default()) {
                Ok(o) => o.value,
                Err(e) => return error(&e),
            },
        };
        // As eqnsvg bounds the outputs that render_svg does not.
        if text.len() as u64 > u64::from(limits.max_output_bytes) {
            return error(&[output_too_large(source)]);
        }
        out.push(Fresh {
            id: id.to_string(),
            mode,
            bytes: text.into_bytes(),
        });
    }
    out
}

/// The outputs of every `sample`-th corpus case from the first, the ids of those
/// cases, and the ids of the whole corpus. `None` without the corpus.
fn fresh_render(sample: usize) -> Option<(Vec<Fresh>, BTreeSet<String>, BTreeSet<String>)> {
    let (cases, ids, defs_text) = common::corpus_sampled(sample)?;
    let defs = package_defs(&defs_text);
    let all: BTreeSet<String> = ids.into_iter().collect();
    let mut checked = BTreeSet::new();
    let mut out = Vec::new();
    for c in &cases {
        checked.insert(c.id.clone());
        out.extend(render_case(&defs, &c.id, &c.source, c.style));
    }
    Some((out, checked, all))
}

/// The manifest text for `fresh`, which must be the whole corpus in order.
fn manifest_text(fresh: &[Fresh]) -> String {
    let mut out = format!(
        "# METRICS_VERSION {} -- written by: {UPDATE_COMMAND}\n",
        figure_base::METRICS_VERSION
    );
    out.push_str(
        "# SHA-256 of each corpus case's outputs, as render_corpus.py renders them; \
         see docs/notes/snapshots.md.\n\
         # Derived from the SICM corpus: CC BY-NC-SA 3.0.\n\
         # id\tmode\tbytes\tsha256\n",
    );
    for f in fresh {
        let _ = writeln!(out, "{}\t{}\t{}\t{}", f.id, f.mode, f.bytes.len(), f.sha());
    }
    out
}

/// One row of the manifest.
struct Row {
    bytes: usize,
    sha: String,
}

/// The rows of a manifest, by (id, mode).
type Rows = BTreeMap<(String, String), Row>;

/// The rows of a manifest whose id `wanted` accepts, and the `METRICS_VERSION` its first
/// line records. A row `wanted` rejects is not read at all: under Miri a sampled run
/// cannot afford to parse the whole manifest.
fn read_manifest(text: &str, wanted: &dyn Fn(&str) -> bool) -> Result<(Option<u32>, Rows), String> {
    let version = text
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("# METRICS_VERSION "))
        .and_then(|l| l.split_whitespace().next())
        .and_then(|v| v.parse().ok());
    let mut rows = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        if !wanted(line.split('\t').next().unwrap_or("")) {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let row = match fields[..] {
            [id, mode, bytes, sha] if sha.len() == 64 => bytes.parse().ok().map(|bytes| {
                (
                    (id.to_string(), mode.to_string()),
                    Row {
                        bytes,
                        sha: sha.to_string(),
                    },
                )
            }),
            _ => None,
        };
        let Some((key, row)) = row else {
            return Err(format!(
                "line {}: not `id<TAB>mode<TAB>bytes<TAB>sha256`",
                n + 1
            ));
        };
        if rows.insert(key, row).is_some() {
            return Err(format!("line {}: a repeated row", n + 1));
        }
    }
    Ok((version, rows))
}

/// Where earlier outputs are kept by digest, so that a mismatch can show the first line
/// that changed. Scratch under the target directory, never committed.
fn output_store() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snapshot-outputs")
}

/// Keeps each output in `store` under its digest, if it is not there already. Each is
/// written to a temporary name and renamed, so a file under a digest is never partial.
/// A file already there is kept if it has the output's length; it is not read and
/// hashed again, since [`stored`] checks the digest of what it reads. So a truncated
/// file is mended on the next run, and one of the right length but wrong bytes is
/// only ignored.
fn keep_outputs(store: &Path, fresh: &[Fresh]) {
    if cfg!(miri) || std::fs::create_dir_all(store).is_err() {
        return;
    }
    for f in fresh {
        let sha = f.sha();
        let path = store.join(&sha);
        let kept = std::fs::metadata(&path).is_ok_and(|m| m.len() == f.bytes.len() as u64);
        if !kept {
            let temp = store.join(format!(".{sha}.{}", std::process::id()));
            if std::fs::write(&temp, &f.bytes).is_err() || std::fs::rename(&temp, &path).is_err() {
                let _ = std::fs::remove_file(&temp);
            }
        }
    }
}

/// The output stored under `sha`, if there is one and its bytes have that digest.
fn stored(store: &Path, sha: &str) -> Option<Vec<u8>> {
    if cfg!(miri) {
        return None;
    }
    std::fs::read(store.join(sha))
        .ok()
        .filter(|bytes| hex(bytes) == sha)
}

/// Where a failing comparison lists the ids that changed, beside `store`.
fn changed_ids_file(store: &Path) -> PathBuf {
    store.with_file_name("snapshot-changed-ids.txt")
}

/// At most `n` bytes of `s` from `start`, cut at char boundaries, with `...` where
/// it was cut. The caller cleans it for a terminal.
fn excerpt_at(s: &str, start: usize, n: usize) -> String {
    let floor = |mut i: usize| {
        i = i.min(s.len());
        while !s.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let (a, b) = (floor(start), floor(start.saturating_add(n)));
    let before = if a == 0 { "" } else { "..." };
    let after = if b == s.len() { "" } else { "..." };
    format!("{before}{}{after}", &s[a..b])
}

/// The first 200 bytes of an output, for a row with no old output to compare.
fn opening(bytes: &[u8]) -> String {
    terminal::excerpt(&excerpt_at(&String::from_utf8_lossy(bytes), 0, 200)).into_owned()
}

/// How the new output differs from the old: the first line that differs, shown from a
/// little before the first differing byte.
fn first_difference(old: &[u8], new: &[u8]) -> String {
    let (old, new) = (String::from_utf8_lossy(old), String::from_utf8_lossy(new));
    let (mut at, mut line) = (0, 1);
    for (no, (a, b)) in old
        .split_inclusive('\n')
        .zip(new.split_inclusive('\n'))
        .enumerate()
    {
        line = no + 1;
        if a != b {
            let byte = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
            return format!(
                "line {line} differs at byte {byte}: {}",
                terminal::field(&excerpt_at(b, byte.saturating_sub(40), 160))
            );
        }
        at += b.len();
    }
    if new.len() > old.len() {
        format!(
            "the new output continues at line {}: {}",
            line + 1,
            terminal::field(&excerpt_at(&new, at, 160))
        )
    } else {
        format!("the new output stops after line {line}")
    }
}

/// The report of every way `fresh` disagrees with the manifest at `manifest`, empty when
/// they agree. `checked` holds the ids `fresh` covers, and `all` the ids of the corpus;
/// a row for a checked id must match, and a row for an id outside the corpus is stale.
fn compare(
    manifest: &Path,
    fresh: &[Fresh],
    checked: &BTreeSet<String>,
    all: &BTreeSet<String>,
    store: &Path,
) -> String {
    let text = match std::fs::read_to_string(manifest) {
        Ok(t) => t,
        Err(e) => {
            return format!(
                "{}: {e}\nwrite it with: {UPDATE_COMMAND}\n",
                terminal::field(&manifest.display().to_string())
            );
        }
    };
    let (version, mut rows) =
        match read_manifest(&text, &|id| checked.contains(id) || !all.contains(id)) {
            Ok(r) => r,
            Err(e) => {
                return format!(
                    "{}: {e}\n",
                    terminal::field(&manifest.display().to_string())
                );
            }
        };
    let mut entries = Vec::new();
    if version != Some(figure_base::METRICS_VERSION) {
        entries.push(format!(
            "the manifest records METRICS_VERSION {}, and the library is at {}",
            version.map_or("(none)".to_string(), |v| v.to_string()),
            figure_base::METRICS_VERSION
        ));
    }
    let mut changed = Vec::new();
    for f in fresh {
        let key = (f.id.clone(), f.mode.to_string());
        let id = terminal::field(&f.id);
        let what = match rows.remove(&key) {
            Some(row) if row.sha == f.sha() && row.bytes == f.bytes.len() => continue,
            Some(row) => {
                let detail = match stored(store, &row.sha) {
                    Some(old) => first_difference(&old, &f.bytes),
                    None => format!(
                        "old output not stored; the new one begins: {}",
                        opening(&f.bytes)
                    ),
                };
                format!(
                    "{id} {}: {} -> {} bytes; {detail}",
                    f.mode,
                    row.bytes,
                    f.bytes.len()
                )
            }
            None => format!(
                "{id} {}: not in the manifest; new, {} bytes: {}",
                f.mode,
                f.bytes.len(),
                opening(&f.bytes)
            ),
        };
        changed.push(f.id.clone());
        entries.push(what);
    }
    for ((id, mode), row) in rows {
        if checked.contains(&id) || !all.contains(&id) {
            entries.push(format!(
                "{} {}: in the manifest ({} bytes) but not rendered",
                terminal::field(&id),
                terminal::field(&mode),
                row.bytes
            ));
            changed.push(id);
        }
    }
    let ids = changed_ids_file(store);
    if entries.is_empty() {
        if !cfg!(miri) {
            let _ = std::fs::remove_file(&ids);
        }
        return String::new();
    }
    // Each changed id once: in corpus order, then any id the corpus does not have.
    let changed: BTreeSet<String> = changed.into_iter().collect();
    let mut seen = BTreeSet::new();
    let ordered: Vec<&str> = fresh
        .iter()
        .map(|f| f.id.as_str())
        .chain(changed.iter().map(String::as_str))
        .filter(|id| changed.contains(*id) && seen.insert(*id))
        .collect();
    let mut out = format!("{} snapshot entries differ:\n", entries.len());
    for e in entries.iter().take(REPORT_LIMIT) {
        let _ = writeln!(out, "  {e}");
    }
    if entries.len() > REPORT_LIMIT {
        let _ = writeln!(out, "  ... and {} more", entries.len() - REPORT_LIMIT);
    }
    if !cfg!(miri) && std::fs::write(&ids, ordered.join("\n") + "\n").is_ok() {
        let _ = writeln!(
            out,
            "the changed ids are in {}, for compare_page.py --ids",
            terminal::field(&ids.display().to_string())
        );
    }
    let _ = writeln!(
        out,
        "after an intentional change, review it and run: {UPDATE_COMMAND}"
    );
    out
}

fn env_flag(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

#[test]
fn corpus_snapshots_match() {
    let sample = match env_flag("EQN_SNAPSHOT_SAMPLE") {
        Some(n) => n
            .parse::<usize>()
            .ok()
            .filter(|&n| n > 0)
            .unwrap_or_else(|| panic!("EQN_SNAPSHOT_SAMPLE must be a positive count, not {n:?}")),
        None => 1,
    };
    let update = match env_flag("EQN_SNAPSHOT_UPDATE").as_deref() {
        None => false,
        Some("1") => true,
        Some(v) => panic!("EQN_SNAPSHOT_UPDATE must be 1 to rewrite the manifest, not {v:?}"),
    };
    assert!(
        !(update && sample > 1),
        "EQN_SNAPSHOT_UPDATE needs the whole corpus; unset EQN_SNAPSHOT_SAMPLE"
    );
    let Some((fresh, checked, all)) = fresh_render(sample) else {
        assert!(!update, "EQN_SNAPSHOT_UPDATE needs the SICM corpus");
        return;
    };
    let manifest = format!("{}{MANIFEST}", common::sicm_dir().unwrap());
    let store = output_store();
    if update {
        std::fs::write(&manifest, manifest_text(&fresh)).unwrap();
        keep_outputs(&store, &fresh);
        // The ids a failing check listed are reviewed and now in the manifest.
        let _ = std::fs::remove_file(changed_ids_file(&store));
        println!(
            "wrote {} rows for {} cases to {manifest}",
            fresh.len(),
            checked.len()
        );
        return;
    }
    // On stderr, which a passing test under `cargo test` still captures; see
    // docs/notes/snapshots.md for the flag that shows it.
    if sample > 1 {
        eprintln!(
            "EQN_SNAPSHOT_SAMPLE={sample}: checked {} of {} cases",
            checked.len(),
            all.len()
        );
    }
    let report = compare(Path::new(&manifest), &fresh, &checked, &all, &store);
    keep_outputs(&store, &fresh);
    assert!(report.is_empty(), "{report}");
}

/// The property grammar and the command-line tests read this repository's copy of
/// `mechanics.defs`; the snapshots are rendered with the corpus's. They are one text.
#[test]
fn mechanics_defs_match_the_corpus() {
    let Some((_, corpus_defs)) = common::corpus() else {
        return;
    };
    assert_eq!(common::mechanics_defs(), corpus_defs);
}

#[test]
fn stale_manifest_is_readable() {
    let Some((cases, defs_text)) = common::corpus() else {
        return;
    };
    let defs = package_defs(&defs_text);
    let fresh: Vec<Fresh> = cases[..3]
        .iter()
        .flat_map(|c| render_case(&defs, &c.id, &c.source, c.style))
        .collect();
    let checked: BTreeSet<String> = cases[..3].iter().map(|c| c.id.clone()).collect();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("stale-manifest-{}", std::process::id()));
    // Removes the directory however the test ends.
    struct Cleanup<'a>(&'a Path);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.0);
        }
    }
    let _cleanup = Cleanup(&dir);
    let store = dir.join("outputs");
    std::fs::create_dir_all(&store).unwrap();
    let manifest = dir.join("snapshots.tsv");

    // A good manifest of the same rows agrees.
    std::fs::write(&manifest, manifest_text(&fresh)).unwrap();
    assert_eq!(compare(&manifest, &fresh, &checked, &checked, &store), "");

    // One digest altered, with no old output kept: the report names the row, both
    // lengths, and the start of the new output.
    let victim = fresh.iter().find(|f| f.mode == "svg").unwrap();
    let n = victim.bytes.len();
    let good = manifest_text(&fresh);
    let row = format!("{}\t{}\t{n}\t{}", victim.id, victim.mode, victim.sha());
    assert_eq!(good.matches(&row).count(), 1);
    let altered = good.replace(
        &row,
        &format!("{}\t{}\t{n}\t{}", victim.id, victim.mode, "0".repeat(64)),
    );
    std::fs::write(&manifest, &altered).unwrap();
    let report = compare(&manifest, &fresh, &checked, &checked, &store);
    assert!(report.starts_with("1 snapshot entries differ"), "{report}");
    assert!(
        report.contains(&format!("{} {}: {n} -> {n} bytes", victim.id, victim.mode)),
        "{report}"
    );
    assert!(report.contains("old output not stored"), "{report}");
    assert!(report.contains(UPDATE_COMMAND), "{report}");

    // With the old output kept, the report shows the first line that differs.
    let mut old = victim.bytes.clone();
    old.splice(0..0, b"old\n".iter().copied());
    let old_sha = hex(&old);
    std::fs::write(store.join(&old_sha), &old).unwrap();
    let stale = good.replace(
        &row,
        &format!("{}\t{}\t{}\t{old_sha}", victim.id, victim.mode, old.len()),
    );
    std::fs::write(&manifest, &stale).unwrap();
    let report = compare(&manifest, &fresh, &checked, &checked, &store);
    assert!(
        report.contains(&format!(
            "{} {}: {} -> {n} bytes; line 1 differs at byte 0",
            victim.id,
            victim.mode,
            old.len()
        )),
        "{report}"
    );
    assert!(report.starts_with("1 snapshot entries differ"), "{report}");

    // A failing comparison lists the ids that changed.
    let ids = std::fs::read_to_string(changed_ids_file(&store)).unwrap();
    assert_eq!(ids, format!("{}\n", victim.id));

    // A stored file whose bytes do not have its digest is ignored.
    std::fs::write(store.join(&old_sha), b"truncated").unwrap();
    let report = compare(&manifest, &fresh, &checked, &checked, &store);
    assert!(report.contains("old output not stored"), "{report}");

    // A passing comparison removes the list of changed ids.
    std::fs::write(&manifest, &good).unwrap();
    assert_eq!(compare(&manifest, &fresh, &checked, &checked, &store), "");
    assert!(!changed_ids_file(&store).exists());

    // A missing manifest says how to write one.
    let report = compare(&dir.join("absent.tsv"), &fresh, &checked, &checked, &store);
    assert!(report.contains(UPDATE_COMMAND), "{report}");
}

/// One case of the diagnostics corpus. See `docs/notes/snapshots.md` for the format.
struct DiagCase {
    id: String,
    source: String,
    defs: Vec<String>,
    style: Style,
    limits: Limits,
    font_size: Option<f64>,
    expect: Vec<(String, u32, u32, u32)>,
}

fn diag_case(line: &str) -> Result<DiagCase, String> {
    let v = json::parse(line)?;
    let known = [
        "id",
        "source",
        "defs",
        "style",
        "limits",
        "font_size",
        "expect",
    ];
    for (k, _) in v.as_object().ok_or("not an object")? {
        if !known.contains(&k.as_str()) {
            return Err(format!("unknown field {k:?}"));
        }
    }
    let text = |key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);
    let id = text("id").ok_or("no id")?;
    let source = text("source").ok_or("no source")?;
    let defs = match v.get("defs") {
        None => Vec::new(),
        Some(d) => d
            .as_array()
            .and_then(|d| d.iter().map(|t| t.as_str().map(str::to_string)).collect())
            .ok_or("defs must be an array of strings")?,
    };
    let style = match text("style").as_deref() {
        None | Some("inline") => Style::Inline,
        Some("display") => Style::Display,
        Some(s) => return Err(format!("style {s:?}: not inline or display")),
    };
    let mut limits = Limits::default();
    if let Some(l) = v.get("limits") {
        for (k, n) in l.as_object().ok_or("limits must be an object")? {
            let n = n.as_u64().ok_or("a limit must be a whole number")?;
            let small = || u32::try_from(n).map_err(|_| format!("{k} is over u32::MAX"));
            match k.as_str() {
                "max_tokens" => limits.max_tokens = small()?,
                "max_depth" => limits.max_depth = small()?,
                "max_steps" => limits.max_steps = n,
                "max_items" => limits.max_items = small()?,
                "max_output_bytes" => limits.max_output_bytes = small()?,
                "max_input_bytes" => limits.max_input_bytes = small()?,
                _ => return Err(format!("unknown limit {k:?}")),
            }
        }
    }
    let font_size = match v.get("font_size") {
        None => None,
        Some(n) => Some(n.as_f64().ok_or("font_size must be a number")?),
    };
    let mut expect = Vec::new();
    for e in v
        .get("expect")
        .and_then(Value::as_array)
        .ok_or("no expect array")?
    {
        let n = |key: &str| {
            e.get(key)
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(format!("expect: no {key}"))
        };
        let code = e
            .get("code")
            .and_then(Value::as_str)
            .ok_or("expect: no code")?;
        expect.push((code.to_string(), n("origin")?, n("start")?, n("end")?));
    }
    Ok(DiagCase {
        id,
        source,
        defs,
        style,
        limits,
        font_size,
        expect,
    })
}

fn diagnostics_corpus() -> Vec<DiagCase> {
    let text = std::fs::read_to_string(DIAGNOSTICS).unwrap();
    let cases: Vec<DiagCase> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| diag_case(l).unwrap_or_else(|e| panic!("diagnostics.jsonl:{}: {e}", n + 1)))
        .collect();
    let mut ids = BTreeSet::new();
    for c in &cases {
        assert!(
            ids.insert(c.id.clone()),
            "diagnostics.jsonl: id {} repeated",
            c.id
        );
    }
    cases
}

/// Every diagnostic a case gives, warnings and notes included, in order: from compiling
/// its defs, then from `render_svg_with`, or with a `font_size` from `parse` and
/// `Expr::layout`.
fn diagnose(c: &DiagCase) -> Vec<Diagnostic> {
    let layers: Vec<(Origin, &str)> = c
        .defs
        .iter()
        .enumerate()
        .map(|(i, t)| (Origin(i as u32 + 1), t.as_str()))
        .collect();
    let compiled = match Defs::compile(&[], &layers, &c.limits) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let mut out = compiled.warnings;
    let defs = compiled.value;
    let result = match c.font_size {
        None => render_svg_with(&defs, &c.source, c.style, &SvgOptions::default(), &c.limits)
            .map(|o| o.warnings),
        Some(font_size) => parse(&defs, &c.source, c.style, &c.limits).and_then(|p| {
            let opts = LayoutOptions {
                style: c.style,
                font_size,
                metrics: &eqn_svg::BuiltinMetrics,
                limits: c.limits.clone(),
            };
            let mut warnings = p.warnings;
            p.value
                .layout(&opts)
                .map(|o| {
                    warnings.extend(o.warnings);
                    warnings.clone()
                })
                .map_err(|mut e| {
                    warnings.append(&mut e);
                    warnings
                })
        }),
    };
    match result {
        Ok(w) => out.extend(w),
        Err(e) => out.extend(e),
    }
    out
}

#[test]
fn diagnostics_match() {
    let mut bad = Vec::new();
    for c in diagnostics_corpus() {
        let got: Vec<(String, u32, u32, u32)> = diagnose(&c)
            .iter()
            .map(|d| match &d.location {
                Location::Source { origin, span } => {
                    (d.code.0.to_string(), origin.0, span.start, span.end)
                }
                other => panic!("{}: a diagnostic outside the source: {other:?}", c.id),
            })
            .collect();
        if got != c.expect {
            bad.push(format!(
                "{}: expected {:?}\n    got {:?}",
                terminal::field(&c.id),
                c.expect,
                got
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} cases differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn every_reachable_code_has_a_case() {
    let cases = diagnostics_corpus();
    let mut all: BTreeSet<&str> = eqn_svg::codes::ALL.iter().map(|c| c.0).collect();
    all.extend(figure_base::codes::ALL.iter().map(|c| c.0));
    let unreachable: BTreeSet<&str> = UNREACHABLE.iter().map(|r| r.0).collect();
    let layout_only: BTreeSet<&str> = LAYOUT_ONLY.iter().map(|r| r.0).collect();
    for code in unreachable.iter().chain(&layout_only) {
        assert!(all.contains(code), "{code} is not in the catalogue");
    }
    // Which codes are expected, and whether through render_svg or through layout.
    let mut through_render = BTreeSet::new();
    let mut through_layout = BTreeSet::new();
    for c in &cases {
        for (code, ..) in &c.expect {
            assert!(
                all.contains(code.as_str()),
                "{}: {code} is not in the catalogue",
                c.id
            );
            if c.font_size.is_some() {
                through_layout.insert(code.as_str());
            } else {
                through_render.insert(code.as_str());
            }
        }
    }
    for code in &all {
        if unreachable.contains(code) {
            assert!(
                !through_render.contains(code) && !through_layout.contains(code),
                "{code} is listed as unreachable but a case raises it"
            );
        } else if layout_only.contains(code) {
            assert!(
                through_layout.contains(code),
                "{code} has no case with a font_size"
            );
            assert!(
                !through_render.contains(code),
                "{code} is listed as layout-only but render_svg raised it"
            );
        } else {
            assert!(
                through_render.contains(code),
                "{code} has no case in diagnostics.jsonl"
            );
        }
    }
}
