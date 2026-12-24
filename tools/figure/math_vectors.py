"""Write the test vectors for figure-base's maths: glibc's results, through Python.

    math_vectors.py [--seed S] [--per-fn N] [--out DIR]

For each of floor, ceil, trunc, sqrt, exp, log, log10, pow, sin, cos and atan2 it draws inputs from
`random.Random(seed)` and writes two files to DIR (default corpus/figure):

- math-oracle.tsv: `fn x y glibc`, the bits of Python's result, for every input on which
  Python returns a finite value without raising;
- math-pinned.tsv: `fn x y ours` for every input, our own result. This tool writes the
  keys; `FIGURE_MATH_UPDATE=1 cargo test -p figure-base --test determinism` fills `ours`.
  A row whose key was already in the file keeps its `ours`; a new row is `pending`.

Bits are 16 lowercase hex digits; `y` is empty for a one-argument function. Rows are in
the order of FUNCTIONS, then of drawing; a repeated input is kept once. See
corpus/figure/README.md.
"""
import math
import os
import platform
import random
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import toollib  # noqa: E402
from toollib import say  # noqa: E402

TOOL = "math_vectors"
DEFAULT_SEED = 20261109
DEFAULT_PER_FN = 2000
DEFAULT_OUT = os.path.join(ROOT, "corpus", "figure")
ORACLE = "math-oracle.tsv"
PINNED = "math-pinned.tsv"
PENDING = "pending"
UPDATE_COMMAND = "FIGURE_MATH_UPDATE=1 cargo test -p figure-base --test determinism"
# The second line of the pinned file, as the Rust test writes it too.
PINNED_KEYS = ("# The keys are written by tools/figure/math_vectors.py; "
               "see corpus/figure/README.md.")


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def from_bits(b):
    return struct.unpack("<d", struct.pack("<Q", b))[0]


def hexbits(x):
    return "%016x" % bits(x)


def rounding(f):
    """A rounding function as C has it: a float, and a zero result keeps the sign of x,
    which Python's int result loses (C's ceil(-0.5) is -0)."""
    def g(x):
        r = float(f(x))
        return math.copysign(0.0, x) if r == 0.0 else r
    return g


ONE_ARG = [
    ("floor", rounding(math.floor)),
    ("ceil", rounding(math.ceil)),
    ("trunc", rounding(math.trunc)),
    ("sqrt", math.sqrt),
    ("exp", math.exp),
    ("log", math.log),
    ("log10", math.log10),
]
# pow(x, y) and atan2(y, x): the columns hold the arguments in call order.
TWO_ARG = [("pow", math.pow), ("atan2", math.atan2)]
# sin and cos come after the functions of the first release of the vectors, so that
# drawing them leaves every earlier row as it was.
TRIG = [("sin", math.sin), ("cos", math.cos)]
FUNCTIONS = ["floor", "ceil", "trunc", "sqrt", "exp", "log", "log10", "pow", "sin", "cos", "atan2"]
FUNC = dict(ONE_ARG + TWO_ARG + TRIG)


def finite_bits(r):
    """Uniform bits over the whole finite range, either sign."""
    while True:
        b = r.getrandbits(64)
        if (b >> 52) & 0x7ff != 0x7ff:
            return from_bits(b)


def neighbours(v, n=4):
    """v and the n floats either side of it."""
    b = bits(v)
    return [from_bits(b + d) for d in range(-n, n + 1)]


def subnormals(r, count=64):
    """The least and greatest subnormals, and `count` drawn between them."""
    return ([from_bits(1), from_bits((1 << 52) - 1)]
            + [from_bits(r.randrange(1, 1 << 52)) for _ in range(count)])


def edges(r):
    """The values every one-argument function sees: signed zeros and infinities, a NaN,
    the subnormals, and the neighbours of 1, 0.5 and 2, each with either sign."""
    fixed = [0.0, -0.0, math.inf, -math.inf, math.nan]
    near = subnormals(r) + neighbours(1.0) + neighbours(0.5) + neighbours(2.0)
    return fixed + [s * v for v in near for s in (1.0, -1.0)]


def band(name, r):
    """One value from the function's interesting band."""
    if name in ("floor", "ceil", "trunc"):
        return r.uniform(-1e6, 1e6)
    if name == "sqrt":
        return r.uniform(0.0, 1e6)
    if name == "exp":
        return r.uniform(-745.0, 710.0)
    return r.uniform(1e-3, 1e3)  # log, log10


def one_arg_inputs(name, r, per_fn):
    xs = edges(r)
    if name == "log10":
        xs += [float("1e%d" % n) for n in range(-22, 23)]
    if name in ("floor", "ceil", "trunc"):
        # Integers up to 2^53, and the halves between them while a half is representable.
        xs += [float(1 << 52), float(1 << 53), float((1 << 53) - 1), 2.0 ** 52 - 0.5]
        xs += [-x for x in xs[-4:]]
        for _ in range(per_fn // 4):
            n = r.randrange(-(1 << 53), (1 << 53) + 1)
            xs.append(float(n))
            if abs(n) < 1 << 52:
                xs.append(n + 0.5)
        uniform, banded = per_fn // 2, per_fn // 4
    else:
        uniform, banded = per_fn // 2, per_fn - per_fn // 2
    xs += [finite_bits(r) for _ in range(uniform)]
    xs += [band(name, r) for _ in range(banded)]
    return [(x, None) for x in xs]


def pow_inputs(r, per_fn):
    pairs = [(10.0, float(n)) for n in range(-22, 23)]
    pairs += [(2.0, float(n)) for n in range(-1080, 1030, 9)]
    for x in neighbours(1.0) + neighbours(0.5) + neighbours(2.0) + subnormals(r, 16):
        pairs += [(x, 0.5), (x, 3.0), (x, -2.5), (x, r.uniform(-50.0, 50.0))]
    special = [0.0, -0.0, 1.0, -1.0, math.inf, -math.inf, math.nan]
    pairs += [(x, y) for x in special for y in special + [2.0, 3.0, -2.0, -3.0, 0.5]]
    quarter = per_fn // 4
    pairs += [(finite_bits(r), finite_bits(r)) for _ in range(quarter)]
    # Negative x with integer y, where the sign of the result is the parity of y.
    pairs += [(-r.uniform(1e-1, 1e1), float(r.randrange(-40, 41))) for _ in range(quarter)]
    pairs += [(r.uniform(1e-3, 1e3), r.uniform(-50.0, 50.0))
              for _ in range(per_fn - 2 * quarter)]
    return pairs


def trig_inputs(r, per_fn, log_r):
    """For sin and cos: the edges, uniform values in [-10, 10] and [-1e6, 1e6], the
    neighbours (4 ulp either side) of k*pi/2 for k in -64..=64, and huge arguments of
    either sign: 1e22, 1e100, 1e300, f64::MAX, 200 uniform in [1e15, 1e308] and 200
    log-uniform over [1e7, 1e308]."""
    xs = edges(r)
    xs += [r.uniform(-10.0, 10.0) for _ in range(per_fn // 2)]
    xs += [r.uniform(-1e6, 1e6) for _ in range(per_fn // 2)]
    for k in range(1, 65):  # k = 0 is the edges; the sign gives k < 0
        xs += [s * v for v in neighbours(k * (math.pi / 2)) for s in (1.0, -1.0)]
    huge = [1e22, 1e100, 1e300, sys.float_info.max]
    huge += [r.uniform(1e15, 1e308) for _ in range(200)]
    xs += [s * v for v in huge for s in (1.0, -1.0)]
    # 200 more with the exponent uniform over 1e7..1e308, so that every depth of
    # rem_pio2_large's table is walked. Drawn from `log_r`, a stream of its own, last.
    xs += [s * 10.0 ** log_r.uniform(7.0, 308.0) for _ in range(200) for s in (1.0, -1.0)]
    return [(x, None) for x in xs]


def atan2_inputs(r, per_fn):
    """For atan2(y, x): every pair of signed zeros, +-1, +-inf and NaN, and of those with
    a few finite values; then uniform pairs in [-10, 10] and of uniform bits."""
    special = [0.0, -0.0, 1.0, -1.0, math.inf, -math.inf, math.nan]
    finite = [2.0, -2.0, 0.5, -0.5, 1e300, -1e300, 1e-300, -1e-300]
    pairs = [(a, b) for a in special for b in special + finite]
    pairs += [(a, b) for a in finite for b in special]
    pairs += [(r.uniform(-10.0, 10.0), r.uniform(-10.0, 10.0)) for _ in range(per_fn // 2)]
    pairs += [(finite_bits(r), finite_bits(r)) for _ in range(per_fn // 4)]
    return pairs


def evaluate(name, f, x, y):
    """Python's result as bits in hex, or None if it raises or is not finite."""
    try:
        v = f(x) if y is None else f(x, y)
    except (ValueError, OverflowError):
        return None
    return hexbits(v) if math.isfinite(v) else None


def key(name, x, y):
    return (name, hexbits(x), "" if y is None else hexbits(y))


def generate(seed, per_fn):
    """The rows of both files: [(key, glibc or None)], in file order."""
    r = random.Random(seed)
    rows = []
    for name in FUNCTIONS:
        f = FUNC[name]
        if name == "pow":
            inputs = pow_inputs(r, per_fn)
        elif name == "atan2":
            inputs = atan2_inputs(r, per_fn)
        elif name in ("sin", "cos"):
            inputs = trig_inputs(r, per_fn, random.Random(f"{seed}-trig-log"))
        else:
            inputs = one_arg_inputs(name, r, per_fn)
        seen = set()
        for x, y in inputs:
            # One NaN: Python's NaN bits are the platform's, so the file names 0x7ff8....
            x = from_bits(0x7ff8000000000000) if math.isnan(x) else x
            y = from_bits(0x7ff8000000000000) if y is not None and math.isnan(y) else y
            k = key(name, x, y)
            if k in seen:
                continue
            seen.add(k)
            rows.append((k, evaluate(name, f, x, y)))
    return rows


def read_pinned(path):
    """The MATH_VERSION an existing pinned file records, and the `ours` of each of its
    keys: (PENDING, {}) if there is no file."""
    try:
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
    except FileNotFoundError:
        return PENDING, {}
    version = PENDING
    if lines and lines[0].startswith("# MATH_VERSION "):
        version = (lines[0][len("# MATH_VERSION "):].split() or [PENDING])[0]
    ours = {}
    for line in lines:
        fields = line.split("\t")
        if line.startswith("#") or len(fields) != 4:
            continue
        ours[tuple(fields[:3])] = fields[3]
    return version, ours


def write(path, text):
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    os.replace(tmp, path)


def main(argv):
    ap = toollib.ArgumentParser(prog="math_vectors.py", description=__doc__.split("\n\n")[0])
    ap.add_argument("--seed", type=int, default=DEFAULT_SEED,
                    help="the seed of random.Random (default %(default)s)")
    ap.add_argument("--per-fn", type=int, default=DEFAULT_PER_FN,
                    help="random inputs drawn for each function (default %(default)s)")
    ap.add_argument("--out", default=DEFAULT_OUT, help="the directory to write to")
    a = ap.parse_args(argv)
    if a.per_fn < 0:
        ap.error("--per-fn must not be negative")
    rows = generate(a.seed, a.per_fn)
    libc = " ".join(v for v in platform.libc_ver() if v) or "unknown"
    command = f"python3 -I tools/figure/math_vectors.py --seed {a.seed} --per-fn {a.per_fn}"
    oracle = (f"# figure-base maths oracle -- written by: {command}\n"
              f"# Python {platform.python_version()}, libc {libc}; see corpus/figure/README.md\n"
              "# fn\tx\ty\tglibc\n")
    oracle += "".join("\t".join(k + (g,)) + "\n" for k, g in rows if g is not None)
    pinned_path = os.path.join(a.out, PINNED)
    version, kept = read_pinned(pinned_path)
    pinned = (f"# MATH_VERSION {version} -- ours written by: {UPDATE_COMMAND}\n"
              f"{PINNED_KEYS}\n"
              "# fn\tx\ty\tours\n")
    pinned += "".join("\t".join(k + (kept.get(k, PENDING),)) + "\n" for k, _ in rows)
    os.makedirs(a.out, exist_ok=True)
    write(os.path.join(a.out, ORACLE), oracle)
    write(pinned_path, pinned)
    finite = sum(g is not None for _, g in rows)
    pending = sum(k not in kept for k, _ in rows)
    say(f"{TOOL}: {finite} oracle rows, {len(rows)} pinned rows ({pending} pending) in {a.out}")
    if pending:
        say(f"{TOOL}: fill the pending rows with: {UPDATE_COMMAND}")


if __name__ == "__main__":
    toollib.run(TOOL, main, sys.argv[1:])
