"""Write the fuzz seeds and the dictionary.

Each target's seeds go to fuzz/corpus/<target>/: one file per case of the SICM corpus
(sicm-ch5-cases.jsonl, with mechanics.defs) and one per case of the diagnostics corpus
(corpus/eqn/diagnostics.jsonl), in that target's input format (fuzz/README.md). The SICM
corpus is in the sicm-eqn-corpus repository: it is read from the directory SICM_CORPUS
names, or from ../sicm-eqn-corpus/corpus/sicm beside this repository, and without it the
seeds come from the diagnostics corpus alone. Seeds derived from the SICM corpus are
CC BY-NC-SA 3.0, as it is, and stay untracked. figure_format's seeds are instead one per format of the format vectors,
corpus/figure/format.tsv, with that format's first row's arguments.

fuzz/eqn.dict is written from eqn-svg's own tables, symbols::spellings() and
structural_words(), which the fuzz crate's ignored test print_dictionary_words prints;
it is not derived from the corpus, and is tracked.

Run from anywhere, with `python3 -I fuzz/seed.py`. `--no-dict` skips the dictionary,
and the cargo build it needs. That build runs in a `systemd-run --user --scope` with
MemoryMax=6G and no swap, under `timeout -k 10 1800`, as the snapshot job's suites do.
"""
import os
import re
import struct
import subprocess
import sys

FUZZ = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(FUZZ)
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, os.path.join(ROOT, "tools", "figure"))

import toollib  # noqa: E402
import format_vectors  # noqa: E402

TOOL = "seed.py"
# The SICM corpus, from the sicm-eqn-corpus repository: where SICM_CORPUS says, or beside
# this repository.
SICM = os.environ.get("SICM_CORPUS") or os.path.join(
    os.path.dirname(ROOT), "sicm-eqn-corpus", "corpus", "sicm")
CASES = os.path.join(SICM, "sicm-ch5-cases.jsonl")
DEFS = os.path.join(SICM, "mechanics.defs")
DIAGNOSTICS = os.path.join(ROOT, "corpus", "eqn", "diagnostics.jsonl")
CORPUS = os.path.join(FUZZ, "corpus")
DICT = os.path.join(FUZZ, "eqn.dict")
FORMATS = os.path.join(ROOT, "corpus", "figure", "format.tsv")

# Limits, in the order and defaults of eqn_fuzz::limits_from (max_steps as a u32).
LIMIT_FIELDS = [
    ("max_tokens", 100_000),
    ("max_depth", 256),
    ("max_steps", 1_000_000),
    ("max_items", 100_000),
    ("max_output_bytes", 16 * 1024 * 1024),
    ("max_input_bytes", 1024 * 1024),
]

# The fields limits_from holds to their defaults.
CAPPED = {"max_tokens", "max_items", "max_output_bytes"}

# Characters the lexer reads on their own, and sequences it treats specially, besides
# the table's words.
EXTRA_TOKENS = list("()[]{},;._^/'|\"!") + ["‖", "′", "″", "‴", "⟨", "⟩", "langle", "rangle",
                                          "{:", ":}", "\n", "\r\n", "\t", "\0"]


class Case:
    """One case, in the terms every target's input is made of."""

    def __init__(self, name, source, display, defs, limits):
        self.name = name
        self.source = source
        self.display = display
        self.defs = defs  # the document defs texts, perhaps none
        self.limits = limits  # a dict of the limits the case sets


def safe(name):
    return re.sub(r"[^A-Za-z0-9.-]", "_", name)


def cases():
    out = []
    if os.path.isfile(CASES) and os.path.isfile(DEFS):
        package = open(DEFS, encoding="utf-8").read()
        for c in toollib.load_cases(CASES, TOOL):
            out.append(Case("sicm-" + safe(c["id"]), c["source"], c["kind"] == "display", [package], {}))
    else:
        toollib.say(f"{TOOL}: no SICM corpus at {SICM}: seeding from the diagnostics corpus alone")
    for c in toollib.load_cases(DIAGNOSTICS, TOOL):
        display = c.get("style") == "display"
        out.append(Case("diag-" + safe(c["id"]), c["source"], display, c.get("defs") or [], c.get("limits") or {}))
    return out


def utf8(s):
    return s.encode("utf-8")


def pipeline(case):
    """eqn_pipeline: a style byte, then the defs text, a NUL and the source."""
    data = bytes([1 if case.display else 0])
    if case.defs:
        data += utf8("\n".join(case.defs)) + b"\0"
    return data + utf8(case.source)


def limits(case):
    """eqn_limits: six little-endian u32s of limits, then a pipeline input. The fields
    limits_from takes modulo one more than their default are held to that default, so
    that a case at the maximum lands on the cap, not on what the modulo makes of it."""
    values = [
        min(case.limits.get(name, default), default if name in CAPPED else 0xFFFF_FFFF)
        for name, default in LIMIT_FIELDS
    ]
    return struct.pack("<6I", *values) + pipeline(case)


def defs(case):
    """eqn_defs: the package text, a NUL, then the document text. A diagnostics case
    with defs gives its first text as the package and the rest as the document; any
    other case puts its source in the body of a definition, after its own defs."""
    if case.name.startswith("diag-") and case.defs:
        package, document = case.defs[0], "\n".join(case.defs[1:])
    else:
        package = "\n".join(case.defs)
        document = "define q { " + case.source + " }"
    return utf8(package) + b"\0" + utf8(document)


def text(case):
    return utf8(case.source)


def figure_text(case):
    """figure_text: a byte of places, a little-endian f64, then text."""
    value = len(case.source) / 7 - 3
    return bytes([len(case.source) % 8]) + struct.pack("<d", value) + utf8(case.source)


TARGETS = {
    "eqn_pipeline": pipeline,
    "eqn_limits": limits,
    "eqn_defs": defs,
    "eqn_highlight": text,
    "eqn_lex": text,
    "eqn_terminal": text,
    # Any bytes are a scene; the corpus's give it variety.
    "figure_svg": text,
    "figure_text": figure_text,
}


def write_seeds():
    all_cases = cases()
    for target, encode in TARGETS.items():
        folder = os.path.join(CORPUS, target)
        os.makedirs(folder, exist_ok=True)
        for case in all_cases:
            with open(os.path.join(folder, case.name), "wb") as f:
                f.write(encode(case))
        toollib.say(f"{TOOL}: {len(all_cases)} seeds in {os.path.relpath(folder, ROOT)}")


def figure_format(fmt, args):
    """figure_format: the argument count, a tag byte per argument (1 a string, 0 a
    number, then its bits as a little-endian u64), then the format and each string
    argument, joined by NULs."""
    data = bytes([len(args)])
    for a in args:
        data += b"\x01" if isinstance(a, str) else b"\x00" + struct.pack("<d", a)
    return data + b"\0".join(utf8(t) for t in [fmt] + [a for a in args if isinstance(a, str)])


def write_format_seeds():
    folder = os.path.join(CORPUS, "figure_format")
    os.makedirs(folder, exist_ok=True)
    seen = set()
    for row_id, fmt, _, args in format_vectors.read_rows(FORMATS):
        if fmt in seen:
            continue
        seen.add(fmt)
        with open(os.path.join(folder, row_id), "wb") as f:
            f.write(figure_format(fmt, args))
    toollib.say(f"{TOOL}: {len(seen)} seeds in {os.path.relpath(folder, ROOT)}")


UNESCAPE = re.compile(r"\\(u\{([0-9a-f]+)\}|.)")


def unescape(s):
    """The inverse of Rust's str::escape_default."""

    def one(m):
        if m.group(2):
            return chr(int(m.group(2), 16))
        return {"n": "\n", "r": "\r", "t": "\t", "0": "\0"}.get(m.group(1), m.group(1))

    return UNESCAPE.sub(one, s)


def dict_entry(word):
    out = []
    for b in utf8(word):
        c = chr(b)
        out.append(c if 0x20 <= b < 0x7F and c not in '\\"' else "\\x%02X" % b)
    return '"' + "".join(out) + '"'


# The bounds on the cargo build behind the dictionary: no swap here, so a runaway build
# must meet a memory cap, not the machine's.
CARGO_MEMORY_MAX = "6G"
CARGO_SECONDS = 1800


def limited(argv, seconds=CARGO_SECONDS):
    """`argv` in a memory-capped scope with no swap, killed after `seconds`."""
    return ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={CARGO_MEMORY_MAX}",
            "-p", "MemorySwapMax=0", "timeout", "-k", "10", str(seconds), *argv]


def write_dict():
    manifest = os.path.join(FUZZ, "Cargo.toml")
    argv = ["cargo", "test", "--quiet", "--manifest-path", manifest, "--lib", "--",
            "--ignored", "--exact", "tests::print_dictionary_words", "--nocapture"]
    try:
        run = subprocess.run(limited(argv), capture_output=True, text=True, encoding="utf-8",
                             errors="replace", timeout=CARGO_SECONDS + 60)
    except subprocess.TimeoutExpired:
        toollib.die(TOOL, f"cargo test timed out after {CARGO_SECONDS} seconds")
    except OSError as e:
        toollib.die(TOOL, f"cannot run systemd-run: {toollib.oserror(e)}")
    if run.returncode == 124:
        toollib.die(TOOL, f"cargo test timed out after {CARGO_SECONDS} seconds")
    if run.returncode == 137:
        toollib.die(TOOL, "cargo test timed out or was killed (exit 137, e.g. MemoryMax)")
    if run.returncode != 0:
        toollib.die(TOOL, "cargo test failed:\n" + run.stderr[-2000:])
    words = [unescape(l[len("word: "):]) for l in run.stdout.splitlines() if l.startswith("word: ")]
    if not words:
        toollib.die(TOOL, "print_dictionary_words printed no words")
    seen, lines = set(), []
    for w in words + EXTRA_TOKENS:
        if w not in seen:
            seen.add(w)
            lines.append(dict_entry(w))
    with open(DICT, "w", encoding="ascii", newline="\n") as f:
        f.write("# Written by fuzz/seed.py from eqn_svg::symbols::spellings() and\n")
        f.write("# structural_words(), and the lexer's punctuation. Do not edit.\n")
        f.write("\n".join(lines) + "\n")
    toollib.say(f"{TOOL}: {len(lines)} words in {os.path.relpath(DICT, ROOT)}")


def main(argv):
    parser = toollib.ArgumentParser(prog=TOOL, description=__doc__.split("\n\n")[0])
    parser.add_argument("--no-dict", action="store_true", help="write the seeds only, not the dictionary")
    args = parser.parse_args(argv)
    write_seeds()
    write_format_seeds()
    if not args.no_dict:
        write_dict()


if __name__ == "__main__":
    toollib.run(TOOL, main, sys.argv[1:])
