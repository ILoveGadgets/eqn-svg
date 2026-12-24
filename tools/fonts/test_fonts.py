"""Tests for the font tools. Run with `python3 -I tools/fonts/test_fonts.py`."""

import json
import pathlib
import re
import struct
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import gen_tables  # noqa: E402
import measure_fonts  # noqa: E402

METRICS_RS = HERE.parent.parent / "figure-base" / "src" / "metrics.rs"
ENTRY = re.compile(r"\('((?:\\u\{[0-9a-f]+\})|(?:\\.)|[^'\\])', (-?\d+)\)")
PAIR = re.compile(r"\('((?:\\u\{[0-9a-f]+\})|(?:\\.)|[^'\\])', (-?\d+), (-?\d+)\)")


def parse_char(token):
    if token.startswith("\\u{"):
        return chr(int(token[3:-1], 16))
    if token.startswith("\\"):
        return token[1]
    return token


def parse_table(source, name):
    """The `(char, u16)` entries of the static `name` in Rust `source`."""
    match = re.search(r"static " + name + r": &\[\(char, u16\)\] = &\[(.*?)\n\];", source, re.S)
    if match is None:
        raise AssertionError(f"no table {name}")
    return [(parse_char(c), int(v)) for c, v in ENTRY.findall(match.group(1))]


def parse_pairs(source, name):
    """The `(char, i16, i16)` entries of the static `name` in Rust `source`."""
    match = re.search(r"static " + name + r": &\[\(char, i16, i16\)\] = &\[(.*?)\n\];", source, re.S)
    if match is None:
        raise AssertionError(f"no table {name}")
    return [(parse_char(c), int(a), int(b)) for c, a, b in PAIR.findall(match.group(1))]


ADVANCE_TABLES = ("MATH_ITALIC", "MATH_UPRIGHT", "MATH_BOLD")
PAIR_TABLES = tuple(f"{p}_{r}" for p in ("OVERHANG", "INK") for r in ("ITALIC", "UPRIGHT", "BOLD"))


# The candidate BuiltinMetrics and FontStacks::BUILTIN are generated from
# (docs/notes/font-choice.md).
BUILTIN = "dejavu"
SVG_RS = HERE.parent.parent / "figure-base" / "src" / "svg.rs"
SYMBOLS_RS = HERE.parent.parent / "eqn-svg" / "src" / "symbols.rs"
CANDIDATES_DIR = HERE / "candidates"


class Builtin(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = measure_fonts.measure(BUILTIN)

    def test_builtin_reproduces_committed_tables(self):
        committed = METRICS_RS.read_text(encoding="utf-8")
        generated = gen_tables.render_tables(self.data)
        for name in ADVANCE_TABLES:
            with self.subTest(table=name):
                self.assertEqual(parse_table(generated, name), parse_table(committed, name))
        for name in PAIR_TABLES:
            with self.subTest(table=name):
                pairs = parse_pairs(committed, name)
                self.assertTrue(pairs)
                self.assertEqual(parse_pairs(generated, name), pairs)
        # Every generated region, the constants included, is as gen_tables writes it.
        self.assertEqual(gen_tables.splice(committed, self.data), committed)

    def test_committed_measurements_are_fresh(self):
        for name in measure_fonts.CANDIDATES:
            with self.subTest(candidate=name):
                committed = json.loads((CANDIDATES_DIR / f"{name}.json").read_text(encoding="utf-8"))
                fresh = self.data if name == BUILTIN else measure_fonts.measure(name)
                self.assertEqual(committed, fresh)

    def test_builtin_stacks_name_the_measured_fonts(self):
        builtin = re.search(r"pub const BUILTIN: FontStacks.*?\{(.*?)\};", SVG_RS.read_text(encoding="utf-8"), re.S)
        stacks = dict(re.findall(r'(\w+): "([^"]*)"', builtin.group(1)))
        self.assertEqual(stacks, self.data["stacks"])

    def test_character_set_covers_todays_tables(self):
        committed = METRICS_RS.read_text(encoding="utf-8")
        present = set()
        for name in ADVANCE_TABLES + ("TABLE",):
            present.update(c for c, _ in parse_table(committed, name))
        self.assertLessEqual(present, set(measure_fonts.CHARS))

    def test_every_symbol_glyph_is_measured(self):
        # A glyph the tables lack is laid out with the face's box for ink, which is
        # taller than most symbols: DejaVu's unmeasured `…` drew the parens of
        # `(x, ..., y)`. Every glyph of the symbol table is measured, and the built-in
        # upright face, which sets MathSymbol, has each of them.
        symbols = SYMBOLS_RS.read_text(encoding="utf-8")
        glyphs = {parse_char(c) for c in re.findall(r"e\(\"[^\"]+\", '((?:\\u\{[0-9a-f]+\})|[^'\\])'", symbols)}
        self.assertGreater(len(glyphs), 50)
        self.assertEqual(sorted(glyphs - set(measure_fonts.CHARS)), [])
        self.assertEqual(sorted(glyphs - set(self.data["upright"])), [])

    def test_math_constants_are_named_as_in_rust(self):
        committed = METRICS_RS.read_text(encoding="utf-8")
        struct = re.search(r"pub struct MathConstants \{(.*?)\n\}", committed, re.S).group(1)
        fields = set(re.findall(r"pub (\w+): f64", struct))
        self.assertLessEqual(set(self.data["math"]), fields)
        self.assertEqual(set(self.data["math"]) | set(gen_tables.ours(BUILTIN)), fields)
        for name in measure_fonts.CANDIDATES:
            with self.subTest(candidate=name):
                self.assertEqual(set(gen_tables.ours(name)), set(gen_tables.ours(BUILTIN)))


class DejaVu(unittest.TestCase):
    """The spike's measurements, and FreeType's ink, checked on the font they came from."""

    @classmethod
    def setUpClass(cls):
        cls.data = measure_fonts.measure("dejavu")

    def test_overhangs_match_spike(self):
        italic = self.data["italic"]
        for char, side, expected in (("f", 2, 147), ("J", 1, 169), ("j", 1, 183)):
            with self.subTest(char=char):
                self.assertLessEqual(abs(italic[char][side] - expected), 2)

    def test_ink_matches_freetype(self):
        x_height = self.data["vertical"]["x_height"]
        for role in ("italic", "upright"):
            with self.subTest(role=role):
                self.assertLessEqual(abs(self.data[role]["x"][3] - x_height), 10)
                self.assertEqual(self.data[role]["x"][4], 0)
                self.assertLess(self.data[role]["("][4], 0)
                self.assertGreater(self.data[role]["("][3], x_height)


class Candidates(unittest.TestCase):
    def test_fontcmp_modules_are_generated_from_the_measurements(self):
        for name in measure_fonts.CANDIDATES:
            with self.subTest(candidate=name):
                data = json.loads((CANDIDATES_DIR / f"{name}.json").read_text(encoding="utf-8"))
                module = HERE.parent / "fontcmp" / "src" / f"{name}.rs"
                self.assertEqual(module.read_text(encoding="utf-8"), gen_tables.rust_module(data))

    def test_italic_slant_is_the_caret_slope(self):
        for name, files in measure_fonts.CANDIDATES.items():
            with self.subTest(candidate=name):
                hhea = measure_fonts.Sfnt(files["italic"]).table("hhea")
                rise, run = struct.unpack_from(">hh", hhea, 18)
                self.assertEqual(gen_tables.ours(name)["italic_slant"], round(run / rise, 3))

    def test_fallbacks_are_no_wider_than_the_font(self):
        # The stack rule (docs/notes/font-choice.md): a fallback is listed only if its
        # mean advance over the Latin letters is no greater than the candidate's own, in
        # the role it stands in for, since a wider fallback collides.
        latin = [chr(c) for c in range(ord("A"), ord("Z") + 1)] + [chr(c) for c in range(ord("a"), ord("z") + 1)]

        def mean(path):
            advances = measure_fonts.measure_role(path, measure_fonts.Sfnt(path).upem())
            return sum(advances[c][0] for c in latin) / len(latin)

        roles = {"math_italic": "italic", "math_upright": "upright", "math_bold": "bold"}
        for name, files in measure_fonts.CANDIDATES.items():
            for stack, role in roles.items():
                named = re.findall(r"'([^']+)'", files["stacks"][stack])
                for family in named:
                    if family not in measure_fonts.FALLBACKS and family not in files["families"]:
                        self.fail(f"{name} {stack}: {family} is neither the font nor a measured fallback")
                    if family not in measure_fonts.FALLBACKS:
                        continue
                    with self.subTest(candidate=name, stack=stack, fallback=family):
                        self.assertLessEqual(mean(measure_fonts.FALLBACKS[family][role]), mean(files[role]))

    def test_accent_headroom_covers_each_spacing_accent(self):
        # The spacing accents are the symbol table's Accent entries, less the two that
        # are drawn (eqn-svg/src/layout/scripts.rs). They are set in MathSymbol, which
        # is measured from the upright face.
        symbols = SYMBOLS_RS.read_text(encoding="utf-8")
        accents = {
            name: parse_char(c)
            for name, c in re.findall(r"e\(\"(\w+)\", '((?:\\u\{[0-9a-f]+\})|[^'\\])', Accent", symbols)
            if name not in ("bar", "vec")
        }
        self.assertEqual(set(accents), {"tilde", "dot", "hat"})
        for name in measure_fonts.CANDIDATES:
            data = json.loads((CANDIDATES_DIR / f"{name}.json").read_text(encoding="utf-8"))
            ascent = data["vertical"]["ascent"]
            headroom = round(gen_tables.ours(name)["accent_headroom"] * 1000)
            for accent, c in accents.items():
                with self.subTest(candidate=name, accent=accent):
                    self.assertGreaterEqual(headroom, data["upright"][c][3] - ascent)


if __name__ == "__main__":
    unittest.main()
