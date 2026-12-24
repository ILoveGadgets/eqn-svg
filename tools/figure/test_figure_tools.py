"""Tests for the tools under tools/figure. Run: python3 -I tools/figure/test_figure_tools.py"""
import math, os, re, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
VECTORS = os.path.join(HERE, "math_vectors.py")
FORMATS = os.path.join(HERE, "format_vectors.py")
HEX = re.compile(r"[0-9a-f]{16}\Z")


def data_rows(path):
    with open(path, encoding="utf-8") as f:
        return [l.rstrip("\n").split("\t") for l in f if not l.startswith("#")]


class MathVectors(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)

    def run_tool(self, out, *args):
        p = subprocess.run([sys.executable, "-I", VECTORS, "--out", out, *args],
                           capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stderr)
        return p

    def generate(self, name, *args):
        out = os.path.join(self.tmp.name, name)
        self.run_tool(out, *args)
        files = {}
        for f in ("math-oracle.tsv", "math-pinned.tsv"):
            with open(os.path.join(out, f), encoding="utf-8") as fh:
                files[f] = fh.read()
        return out, files

    def test_same_seed_gives_identical_files(self):
        _, a = self.generate("a")
        _, b = self.generate("b")
        self.assertEqual(a, b)
        _, c = self.generate("c", "--seed", "1")
        self.assertNotEqual(a["math-oracle.tsv"], c["math-oracle.tsv"])

    def test_rows_are_well_formed(self):
        out, files = self.generate("a")
        oracle = data_rows(os.path.join(out, "math-oracle.tsv"))
        self.assertGreater(len(oracle), 11 * 1000)
        names = []
        for fields in oracle:
            self.assertEqual(len(fields), 4, fields)
            name, x, y, glibc = fields
            self.assertRegex(glibc, HEX)
            self.assertRegex(x, HEX)
            self.assertTrue(HEX.match(y) if name in ("pow", "atan2") else y == "", fields)
            if not names or names[-1] != name:
                names.append(name)
        # Sorted by function, each once, in the tool's order.
        self.assertEqual(names, ["floor", "ceil", "trunc", "sqrt", "exp", "log", "log10", "pow", "sin", "cos", "atan2"])
        # The header records the Python and the libc.
        self.assertRegex(files["math-oracle.tsv"].splitlines()[1], r"^# Python \d+\.\d+")
        self.assertIn("libc", files["math-oracle.tsv"].splitlines()[1])
        # Every oracle key is pinned; a new pinned file is all pending.
        pinned = data_rows(os.path.join(out, "math-pinned.tsv"))
        keys = {tuple(r[:3]) for r in pinned}
        self.assertTrue({tuple(r[:3]) for r in oracle} <= keys)
        self.assertGreater(len(pinned), len(oracle))
        self.assertEqual({r[3] for r in pinned}, {"pending"})

    def test_signed_zero_and_exclusions(self):
        out, _ = self.generate("a")
        oracle = {tuple(r[:3]): r[3] for r in data_rows(os.path.join(out, "math-oracle.tsv"))}
        neg_half = "bfe0000000000000"
        self.assertEqual(oracle[("ceil", neg_half, "")], "8000000000000000")  # -0, as C
        self.assertEqual(oracle[("trunc", neg_half, "")], "8000000000000000")
        self.assertEqual(oracle[("floor", neg_half, "")], "bff0000000000000")
        # Python raises on these, so only the pinned file has them.
        self.assertNotIn(("log", "0000000000000000", ""), oracle)
        self.assertNotIn(("sqrt", "bff0000000000000", ""), oracle)
        self.assertNotIn(("floor", "7ff0000000000000", ""), oracle)

    def test_rerun_keeps_pinned_results(self):
        out, files = self.generate("a")
        path = os.path.join(out, "math-pinned.tsv")
        text = files["math-pinned.tsv"].replace("# MATH_VERSION pending", "# MATH_VERSION 7", 1)
        first = next(l for l in text.splitlines() if not l.startswith("#"))
        text = text.replace(first, first.rsplit("\t", 1)[0] + "\t0123456789abcdef", 1)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        p = self.run_tool(out)
        with open(path, encoding="utf-8") as f:
            again = f.read()
        self.assertEqual(again, text)
        self.assertIn("pending", p.stdout)


class FormatVectors(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)

    def generate(self, name, *args):
        out = os.path.join(self.tmp.name, name)
        p = subprocess.run([sys.executable, "-I", FORMATS, "--out", out, *args],
                           capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
        with open(out, encoding="utf-8") as f:
            return f.read(), p.stdout

    def test_same_seed_gives_identical_files(self):
        a, _ = self.generate("a")
        b, _ = self.generate("b")
        self.assertEqual(a, b)
        c, _ = self.generate("c", "--seed", "1")
        self.assertNotEqual(a, c)

    def test_rows_are_well_formed(self):
        text, _ = self.generate("a")
        rows = data_rows(os.path.join(self.tmp.name, "a"))
        self.assertGreater(len(rows), 30000)
        ids = set()
        for fields in rows:
            self.assertGreaterEqual(len(fields), 4, fields)
            self.assertNotIn(fields[0], ids)
            ids.add(fields[0])
            for a in fields[3:]:
                self.assertTrue(HEX.match(a[2:]) if a.startswith("n:") else a.startswith("s:"), a)
        self.assertEqual({i.split(".")[0] for i in ids}, {"grid", "nan", "random", "int", "str", "mixed"})
        self.assertRegex(text.splitlines()[1], r"^# Python \d+\.\d+")
        # NaNs with the sign bit and with payloads, each printed without a `-`.
        nans = [f for f in rows if f[0].startswith("nan.")]
        self.assertEqual({f[3] for f in nans},
                         {"n:fff8000000000000", "n:7ff0000000000001", "n:fff0000000000001"})
        self.assertTrue(all("nan" in f[2] and "-" not in f[2] for f in nans))

    def test_c99_fixes(self):
        sys.path.insert(0, HERE)
        try:
            import format_vectors as fv
        finally:
            sys.path.remove(HERE)
        self.assertEqual(fv.c99("%08.3d", [7.0]), ("     007", True))
        self.assertEqual(fv.c99("%.0d|%+.0d|%-+3.d|", [0.0, -0.5, 0.0]), ("|+|+  |", True))
        self.assertEqual(fv.c99("%05f", [math.inf]), ("  inf", True))
        self.assertEqual(fv.c99("%+f", [math.nan]), ("+nan", False))
        self.assertEqual(fv.c99("%d%%", [3.7]), ("3%", False))
        # The one glibc deviation is pinned to its value, precision and text.
        carry = fv.from_bits(0x412e847f00000000)
        self.assertEqual(fv.glibc_expected("%#g", [carry]), "1.e+06")
        self.assertEqual(fv.glibc_expected("%-#8g", [carry]), "1.e+06  ")
        self.assertEqual(fv.glibc_expected("%+#09.6g", [carry]), "+001.e+06")
        self.assertIsNone(fv.glibc_expected("%#.5g", [carry]))
        self.assertIsNone(fv.glibc_expected("%g", [carry]))
        self.assertIsNone(fv.glibc_expected("%#g", [999999.0]))
        for s in ("", "a\\b\t\n\x01\x7f\x9f é"):
            self.assertEqual(fv.unescape(fv.escape(s)), s)
        self.assertEqual(fv.escape("\\\t\n\x01"), "\\\\\\t\\n\\x01")

    @unittest.skipUnless(os.access("/usr/bin/printf", os.X_OK), "no /usr/bin/printf")
    def test_glibc_agrees(self):
        _, out = self.generate("a", "--check-printf")
        self.assertIn("; 0 differ", out)


if __name__ == "__main__":
    unittest.main()
