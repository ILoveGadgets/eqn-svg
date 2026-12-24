"""Write the test vectors for figure-base's sprintf: C99's results, through Python.

    format_vectors.py [--seed S] [--out FILE] [--check-printf]

Python's `%` operator is the oracle, fixed to C99 where the two disagree (see C99_FIXES
below). The cases, drawn from `random.Random(seed)`:

- grid: every combination of FLAGS, WIDTHS and PRECISIONS for `f`, `e` and `g`, over
  FLOAT_VALUES;
- nan: the same grid over NAN_BITS, NaNs with the sign bit and with payloads;
- random: RANDOM_PAIRS (format, value) pairs, the format drawn from the same grammar,
  the value from uniform bits (NaNs and infinities included);
- int: `d` and `i` over the same grid, over INT_VALUES and fractions below 2^53;
- str: `s` over the same grid, over STRINGS, ASCII and multibyte;
- mixed: MIXED formats, literal text and two or three conversions, with drawn values.

It writes FILE (default corpus/figure/format.tsv): tab-separated `id format expected
arg...`, with `n:` and the 16 hex digits of a number's bits, or `s:` and a string.
Text fields escape `\\`, tab, line feed, and every other control character as `\\xHH`.
`--check-printf` also runs /usr/bin/printf (glibc, with hex-float arguments) on every
row it can express, and fails on any difference but glibc's own departure from C99
(GLIBC_DEVIATIONS below). See corpus/figure/README.md.
"""
import math
import os
import platform
import random
import re
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import toollib  # noqa: E402
from toollib import say  # noqa: E402

TOOL = "format_vectors"
DEFAULT_SEED = 20261109
DEFAULT_OUT = os.path.join(ROOT, "corpus", "figure", "format.tsv")
PRINTF = "/usr/bin/printf"

FLAGS = ["", "-", "+", " ", "#", "0", "+0", "-#"]
WIDTHS = ["", "1", "8", "64"]
PRECISIONS = ["", ".", ".0", ".1", ".3", ".17", ".64"]
FLOAT_VALUES = [
    0.0, -0.0, 1.0, -1.0, 0.5, 0.125, 2.5, 1e-5, 1e-4, 9.9999995, 999999.5, 1e15, 1e16,
    1e21, 1e22, 1e100, 1e308,
    5e-324, 2.2250738585072014e-308, math.pi, -math.pi, math.inf, -math.inf, math.nan,
]
# NaNs with the sign bit set and with payloads, after the rest so that the earlier grid
# rows keep their order: none may print a `-`, and Python prints each as `nan`.
NAN_BITS = [0xfff8000000000000, 0x7ff0000000000001, 0xfff0000000000001]
RANDOM_PAIRS = 2000
# Integers and fractions below 2^53, then three beyond any integer type.
INT_VALUES = [
    0.0, -0.0, 1.0, -1.0, 7.0, -7.0, 42.0, 0.4, -0.5, 0.999, -0.999, 3.7, -3.7, 123456.789,
    -98765.4321, 2.0 ** 31, -(2.0 ** 31), 2.0 ** 53 - 1, -(2.0 ** 53 - 1), 2.0 ** 52 + 0.5,
    1e20, -1e20, 1e300,
]
INT_DRAWN = 8  # drawn twice: below 2^53, and below 10^6 with a fraction
STRINGS = ["", "a", "hello", "x y", "-+0#%", "héllo", "naïve façade", "日本語", "😀z",
           "tab\there", "a\x01b"]
MIXED = [
    "x = %d, y = %.2f",
    "%s: %g [%e]",
    "(%5.1f, %-+8.3e)",
    "%d%% of %s",
    "%-6s|%06.2f|%+g",
    "π ≈ %.5f\t%s",
    "%#.3g and %#.0f, %i",
    "[%8.3s] %+05d %-+9.2e",
]
MIXED_EACH = 24
CONVERSION = re.compile(r"%([-+ #0]*)(\d*)(\.\d*)?([diefgs%])")

# C99_FIXES: where Python's `%` and C99 disagree, the row follows C99 (and glibc, which
# --check-printf confirms):
#
# 1. `%d` with a precision ignores the `0` flag in C99: '%08.3d' % 7 is '00000007' in
#    Python and '     007' in C.
# 2. `%d` with precision 0 of a zero writes no digit in C99: '%.0d' % 0 is '0' in Python
#    and '' in C, and '%+.0d' % 0 is '+0' in Python and '+' in C.
# 3. An infinity or a NaN ignores the `0` flag in C99: '%05f' % inf is '00inf' in Python
#    and '  inf' in C.
#
# These agree and need no fix: Python never prints '-nan', which is our rule too, and its
# `%d` of a float truncates, as C's cast does. Our width and precision of `%s` count
# chars, as Python's do; C counts bytes, so --check-printf leaves out a non-ASCII `%s`.


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def from_bits(b):
    return struct.unpack("<d", struct.pack("<Q", b))[0]


def one(flags, width, precision, conv, arg):
    """One conversion as C99 writes it, and whether a C99_FIXES rule changed Python's."""
    python = ("%" + flags + width + (precision or "") + conv) % arg
    if conv in "di" and precision is not None:
        flags = flags.replace("0", "")  # fix 1
        if int(precision[1:] or 0) == 0 and int(arg) == 0:  # fix 2
            sign = "+" if "+" in flags else " " if " " in flags else ""
            w = int(width or 0)
            c = sign.ljust(w) if "-" in flags else sign.rjust(w)
            return c, c != python
    if conv in "efg" and not math.isfinite(arg):
        flags = flags.replace("0", "")  # fix 3
    c = ("%" + flags + width + (precision or "") + conv) % arg
    return c, c != python


def c99(fmt, args):
    """`fmt` % `args` as C99 writes it, and whether a C99_FIXES rule applied."""
    out, fixed, pos, used = [], False, 0, 0
    for m in CONVERSION.finditer(fmt):
        out.append(fmt[pos:m.start()])
        pos = m.end()
        flags, width, precision, conv = m.groups()
        if conv == "%":
            out.append("%")
            continue
        text, f = one(flags, width, precision, conv, args[used])
        used += 1
        out.append(text)
        fixed |= f
    out.append(fmt[pos:])
    return "".join(out), fixed


def escape(s):
    """A text field: `\\`, tab and line feed escaped, every other control as `\\xHH`."""
    out = []
    for c in s:
        if c == "\\":
            out.append("\\\\")
        elif c == "\t":
            out.append("\\t")
        elif c == "\n":
            out.append("\\n")
        elif ord(c) < 0x20 or 0x7f <= ord(c) <= 0x9f:
            out.append("\\x%02x" % ord(c))
        else:
            out.append(c)
    return "".join(out)


UNESCAPE = re.compile(r"\\(?:x([0-9a-f]{2})|(.))", re.S)


def unescape(s):
    """The inverse of `escape`."""
    def back(m):
        if m.group(1):
            return chr(int(m.group(1), 16))
        return {"\\": "\\", "t": "\t", "n": "\n"}[m.group(2)]
    return UNESCAPE.sub(back, s)


def arg_field(a):
    return "s:" + escape(a) if isinstance(a, str) else "n:%016x" % bits(a)


def parse_arg(field):
    """A row's argument: a float, or a str."""
    if field.startswith("s:"):
        return unescape(field[2:])
    return from_bits(int(field[2:], 16))


def read_rows(path):
    """The rows of a format file: [(id, format, expected, [arg])]."""
    rows = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#"):
                continue
            fields = line.rstrip("\n").split("\t")
            rows.append((fields[0], unescape(fields[1]), unescape(fields[2]),
                         [parse_arg(a) for a in fields[3:]]))
    return rows


def grid_specs(convs):
    return [(f, w, p, c) for c in convs for f in FLAGS for w in WIDTHS for p in PRECISIONS]


def spec_text(f, w, p, c):
    return "%" + f + w + p + c


def uniform(r):
    return from_bits(r.getrandbits(64))


def generate(seed):
    """Every row: [(id, format, [arg])], in file order."""
    r = random.Random(seed)
    rows, counts = [], {}

    def add(group, fmt, args):
        counts[group] = counts.get(group, 0) + 1
        rows.append((f"{group}.{counts[group]}", fmt, args))

    for spec in grid_specs("feg"):
        for v in FLOAT_VALUES:
            add("grid", spec_text(*spec), [v])
    for spec in grid_specs("feg"):
        for b in NAN_BITS:
            add("nan", spec_text(*spec), [from_bits(b)])
    for _ in range(RANDOM_PAIRS):
        fmt = "%" + r.choice(FLAGS) + r.choice(["", str(r.randint(1, 64))])
        fmt += r.choice(["", ".", ".%d" % r.randint(0, 64)]) + r.choice("feg")
        add("random", fmt, [uniform(r)])
    ints = INT_VALUES + [r.uniform(-(2.0 ** 53), 2.0 ** 53) for _ in range(INT_DRAWN)]
    ints += [r.randrange(-10 ** 6, 10 ** 6) + r.random() for _ in range(INT_DRAWN)]
    for spec in grid_specs("di"):
        for v in ints:
            add("int", spec_text(*spec), [v])
    for spec in grid_specs("s"):
        for s in STRINGS:
            add("str", spec_text(*spec), [s])
    pool = FLOAT_VALUES + INT_VALUES
    for fmt in MIXED:
        for _ in range(MIXED_EACH):
            args = []
            for m in CONVERSION.finditer(fmt):
                conv = m.group(4)
                if conv == "s":
                    args.append(r.choice(STRINGS))
                elif conv in "di":
                    args.append(r.choice(INT_VALUES))
                elif conv != "%":
                    args.append(r.choice([r.choice(pool), uniform(r), r.uniform(-1e3, 1e3)]))
            add("mixed", fmt, args)
    return rows


# GLIBC_DEVIATIONS: where glibc departs from C99, the row stays C99 and --check-printf
# counts glibc's output apart:
#
# - `%#g` (precision 6) of 999999.5, an exact tie that carries into 1e+06, keeps too few
#   zeros: glibc writes '1.e+06', where C99 7.19.6.1 (P - 1 = 5 digits after the point,
#   and `#` keeps trailing zeros) gives '1.00000e+06', as Python does. Only that value
#   and precision are allowed, and glibc's text must then be exactly '1.e+06' in the
#   row's field (GLIBC_SHORT_CARRY).
#
# /usr/bin/printf refuses `#` with `d`, `i` and `s`, and `0` with `s`, which C leaves
# undefined and we ignore, so the check drops them there.
GLIBC_SHORT_CARRY = (0x412e847f00000000, "1.e+06")


def glibc_expected(fmt, args):
    """glibc's output for a row of a known deviation, or None if the row is not one."""
    bits_, text = GLIBC_SHORT_CARRY
    m = CONVERSION.fullmatch(fmt)
    if not m or len(args) != 1 or isinstance(args[0], str) or bits(args[0]) != bits_:
        return None
    flags, width, precision, conv = m.groups()
    if conv != "g" or "#" not in flags or precision not in (None, ".6"):
        return None
    sign = "+" if "+" in flags else " " if " " in flags else ""
    w = int(width or 0)
    if "-" in flags:
        return (sign + text).ljust(w)
    if "0" in flags:
        return sign + text.rjust(w - len(sign), "0")
    return (sign + text).rjust(w)


def printf_format(fmt):
    """`fmt` without the flags /usr/bin/printf refuses: `#` of `d`, `i` or `s`, `0` of `s`."""
    def drop(m):
        flags, conv = m.group(1), m.group(4)
        if conv in "dis":
            flags = flags.replace("#", "")
        if conv == "s":
            flags = flags.replace("0", "")
        return "%" + flags + m.group(2) + (m.group(3) or "") + conv
    return CONVERSION.sub(drop, fmt)


def printf_arg(a, conv):
    if conv in "di":
        return str(int(a))
    if conv == "s":
        return a
    return "nan" if math.isnan(a) else a.hex()


def expressible(fmt, args):
    """The arguments /usr/bin/printf takes for this row, or None if it cannot express it:
    a `%d` beyond 64 bits, a non-ASCII `%s` (C counts bytes, we count chars), or a
    format with a backslash (printf would read it as an escape)."""
    if "\\" in fmt:
        return None
    convs = [m.group(4) for m in CONVERSION.finditer(fmt) if m.group(4) != "%"]
    for conv, a in zip(convs, args):
        if conv == "s" and not a.isascii():
            return None
        if conv in "di" and abs(int(a)) >= 2 ** 63:
            return None
    return [printf_arg(a, c) for c, a in zip(convs, args)]


def check_printf(rows):
    """Run /usr/bin/printf on every row it can express. Returns how many it checked,
    the rows of a known glibc deviation, and the other rows that differ, each as
    (id, ours, glibc). A printf that fails, or prints other than one line per row of a
    batch, is an error."""
    checked, known, bad = 0, [], []

    def compare(row_id, fmt, args, expected, got):
        nonlocal checked
        checked += 1
        if got == expected:
            return
        (known if got == glibc_expected(fmt, args) else bad).append((row_id, expected, got))

    def printf(argv):
        p = subprocess.run([PRINTF, *argv], capture_output=True)
        if p.returncode != 0:
            raise RuntimeError(f"{PRINTF} exit {p.returncode} on {argv[0]!r}: "
                               + p.stderr.decode("utf-8", "replace")[:200])
        return p.stdout.decode("utf-8", "replace")

    # Rows of one argument share a call per format: printf reuses the format for each.
    by_format = {}
    for row_id, fmt, args, expected in rows:
        pa = expressible(fmt, args)
        if pa is None:
            continue
        if len(args) == 1 and "\n" not in expected:
            by_format.setdefault(fmt, []).append((row_id, args, pa[0], expected))
        else:
            compare(row_id, fmt, args, expected, printf([printf_format(fmt), *pa]))
    for fmt, items in by_format.items():
        lines = printf([printf_format(fmt) + "\n", *[a for _, _, a, _ in items]]).split("\n")
        if len(lines) != len(items) + 1 or lines[-1] != "":
            raise RuntimeError(f"{PRINTF} wrote {len(lines) - 1} lines for {len(items)} "
                               f"rows of {fmt!r}")
        for (row_id, args, _, expected), got in zip(items, lines):
            compare(row_id, fmt, args, expected, got)
    return checked, known, bad


def main(argv):
    ap = toollib.ArgumentParser(prog="format_vectors.py", description=__doc__.split("\n\n")[0])
    ap.add_argument("--seed", type=int, default=DEFAULT_SEED,
                    help="the seed of random.Random (default %(default)s)")
    ap.add_argument("--out", default=DEFAULT_OUT, help="the file to write")
    ap.add_argument("--check-printf", action="store_true",
                    help=f"compare every row {PRINTF} can express with it")
    a = ap.parse_args(argv)
    rows, fixed = [], 0
    for row_id, fmt, args in generate(a.seed):
        expected, f = c99(fmt, args)
        fixed += f
        rows.append((row_id, fmt, args, expected))
    command = f"python3 -I tools/figure/format_vectors.py --seed {a.seed}"
    text = (f"# figure-base format vectors -- written by: {command}\n"
            f"# Python {platform.python_version()}'s %, fixed to C99 in {fixed} rows; "
            "see corpus/figure/README.md\n"
            "# id\tformat\texpected\targ...\n")
    text += "".join("\t".join([i, escape(f), escape(e)] + [arg_field(x) for x in args]) + "\n"
                    for i, f, args, e in rows)
    out_dir = os.path.dirname(os.path.abspath(a.out))
    os.makedirs(out_dir, exist_ok=True)
    tmp = a.out + ".tmp"
    with open(tmp, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    os.replace(tmp, a.out)
    say(f"{TOOL}: {len(rows)} rows ({fixed} fixed to C99) in {a.out}")
    if a.check_printf:
        checked, known, bad = check_printf(rows)
        for row_id, expected, got in bad[:20]:
            say(f"{TOOL}: {row_id}: ours {expected!r}, {PRINTF} {got!r}")
        say(f"{TOOL}: {PRINTF} agrees on {checked - len(known) - len(bad)} of {checked} rows "
            f"it can express; {len(known)} are glibc's short %#g carry; {len(bad)} differ")
        if bad:
            sys.exit(1)


if __name__ == "__main__":
    toollib.run(TOOL, main, sys.argv[1:])
