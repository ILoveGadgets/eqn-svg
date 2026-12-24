"""Measure a candidate font family for eqn-svg.

    python3 -I tools/fonts/measure_fonts.py NAME -o FILE.json

Advances and ink boxes come from the system FreeType, loaded with
FT_LOAD_NO_SCALE so they are in font units. Vertical metrics and the MATH
constants are read from the font file's own tables. The fonts are data: they
are parsed, never executed. Every number is an integer in thousandths, rounded
half away from zero: of an em for lengths, of the base size for script scales.
"""

import argparse
import ctypes
import json
import pathlib
import re
import struct
import sys

FREETYPE = "/usr/lib/x86_64-linux-gnu/libfreetype.so.6"
DEJAVU = pathlib.Path("/usr/share/fonts/truetype/dejavu")
LOCAL = pathlib.Path.home() / ".local" / "share" / "fonts"

# Per role: the file, and its family name for the SVG font stack.
CANDIDATES = {
    "dejavu": {
        "italic": DEJAVU / "DejaVuSerif-Italic.ttf",
        "upright": DEJAVU / "DejaVuMathTeXGyre.ttf",
        "bold": DEJAVU / "DejaVuSerif-Bold.ttf",
        "families": ("DejaVu Serif", "DejaVu Math TeX Gyre"),
        "stacks": {
            # Noto Serif and Liberation Serif are narrower than DejaVu in every role,
            # so they may stand in, the nearer in width first (docs/notes/font-choice.md).
            # STIX Two Math and Noto Sans Math, narrower too, end the upright stack for
            # the symbols no serif face has: ∘, ∝, ⋯, ∈, ↦ and the script capitals.
            "math_italic": "'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif",
            "math_upright": "'DejaVu Math TeX Gyre', 'DejaVu Serif', 'Noto Serif', 'Liberation Serif', 'STIX Two Math', 'Noto Sans Math', serif",
            "math_bold": "'DejaVu Serif', 'Noto Serif', 'Liberation Serif', serif",
            "mono": "monospace",
        },
    },
    "stix2": {
        "italic": LOCAL / "stix-two" / "STIXTwoText-Italic.otf",
        "upright": LOCAL / "stix-two" / "STIXTwoMath-Regular.otf",
        "bold": LOCAL / "stix-two" / "STIXTwoText-Bold.otf",
        "families": ("STIX Two Text", "STIX Two Math"),
        "stacks": {
            # Liberation Serif is narrower than STIX Two in every role, so it may
            # stand in; a wider fallback would collide (docs/notes/font-choice.md).
            "math_italic": "'STIX Two Text', 'Liberation Serif', serif",
            "math_upright": "'STIX Two Math', 'STIX Two Text', 'Liberation Serif', serif",
            "math_bold": "'STIX Two Text', 'Liberation Serif', serif",
            "mono": "monospace",
        },
    },
    "latinmodern": {
        "italic": LOCAL / "latin-modern" / "lmroman10-italic.otf",
        "upright": LOCAL / "latin-modern" / "latinmodern-math.otf",
        "bold": LOCAL / "latin-modern" / "lmroman10-bold.otf",
        "families": ("Latin Modern Roman", "Latin Modern Math"),
        "stacks": {
            "math_italic": "'Latin Modern Roman', serif",
            "math_upright": "'Latin Modern Math', 'Latin Modern Roman', serif",
            "math_bold": "'Latin Modern Roman', serif",
            "mono": "monospace",
        },
    },
}

# The fallbacks a stack may name, per role, measured only for the stack rule: a
# fallback is listed only if its mean Latin advance is no greater than the font's
# own in every role (test_fonts.py). Their numbers are not stored.
LIBERATION = pathlib.Path("/usr/share/fonts/truetype/liberation")
NOTO = pathlib.Path("/usr/share/fonts/truetype/noto")
FALLBACKS = {
    "Liberation Serif": {
        "italic": LIBERATION / "LiberationSerif-Italic.ttf",
        "upright": LIBERATION / "LiberationSerif-Regular.ttf",
        "bold": LIBERATION / "LiberationSerif-Bold.ttf",
    },
    "Noto Serif": {
        "italic": NOTO / "NotoSerif-Italic.ttf",
        "upright": NOTO / "NotoSerif-Regular.ttf",
        "bold": NOTO / "NotoSerif-Bold.ttf",
    },
    # Maths faces, for the upright stack only: the symbols the serif faces lack.
    "STIX Two Math": {"upright": LOCAL / "stix-two" / "STIXTwoMath-Regular.otf"},
    "Noto Sans Math": {"upright": NOTO / "NotoSansMath-Regular.ttf"},
}

ROLES = ("italic", "upright", "bold")

SCRIPT_CAPITALS = "𝒜ℬ𝒞𝒟ℰℱ𝒢ℋℐ𝒥𝒦ℒℳ𝒩𝒪𝒫𝒬ℛ𝒮𝒯𝒰𝒱𝒲𝒳𝒴𝒵"


def _chars():
    codes = set(range(0x20, 0x7F))
    codes |= {0xAF, 0xB1, 0xB7, 0xD7}
    codes |= {0x2C6, 0x2D9, 0x2DC}  # circumflex, dot and tilde accents
    codes |= set(range(0x391, 0x3AA)) - {0x3A2}  # Greek capitals
    codes |= set(range(0x3B1, 0x3CA))  # Greek lowercase
    codes |= {0x2016, 0x2022, 0x2026, 0x2032, 0x2033, 0x2034, 0x2190, 0x2192, 0x21A6}
    codes |= {0x2202, 0x2207, 0x2208, 0x220F, 0x2211, 0x2212, 0x2218, 0x221A, 0x221D}
    codes |= {0x221E, 0x222B, 0x222E, 0x2248, 0x2260, 0x2264, 0x2265, 0x22C6, 0x22EF, 0x22F1}
    codes |= {ord(c) for c in SCRIPT_CAPITALS}
    return [chr(c) for c in sorted(codes)]


# Today's tables, the script capitals, and every glyph the layout sets as text.
CHARS = _chars()

# The MATH table's MathConstants record (OpenType 1.9): the four leading
# fields, then 51 MathValueRecords of four bytes each.
MATH_VALUE_RECORDS = (
    "MathLeading", "AxisHeight", "AccentBaseHeight", "FlattenedAccentBaseHeight",
    "SubscriptShiftDown", "SubscriptTopMax", "SubscriptBaselineDropMin",
    "SuperscriptShiftUp", "SuperscriptShiftUpCramped", "SuperscriptBottomMin",
    "SuperscriptBaselineDropMax", "SubSuperscriptGapMin",
    "SuperscriptBottomMaxWithSubscript", "SpaceAfterScript", "UpperLimitGapMin",
    "UpperLimitBaselineRiseMin", "LowerLimitGapMin", "LowerLimitBaselineDropMin",
    "StackTopShiftUp", "StackTopDisplayStyleShiftUp", "StackBottomShiftDown",
    "StackBottomDisplayStyleShiftDown", "StackGapMin", "StackDisplayStyleGapMin",
    "StretchStackTopShiftUp", "StretchStackBottomShiftDown",
    "StretchStackGapAboveMin", "StretchStackGapBelowMin",
    "FractionNumeratorShiftUp", "FractionNumeratorDisplayStyleShiftUp",
    "FractionDenominatorShiftDown", "FractionDenominatorDisplayStyleShiftDown",
    "FractionNumeratorGapMin", "FractionNumDisplayStyleGapMin",
    "FractionRuleThickness", "FractionDenominatorGapMin",
    "FractionDenomDisplayStyleGapMin", "SkewedFractionHorizontalGap",
    "SkewedFractionVerticalGap", "OverbarVerticalGap", "OverbarRuleThickness",
    "OverbarExtraAscender", "UnderbarVerticalGap", "UnderbarRuleThickness",
    "UnderbarExtraDescender", "RadicalVerticalGap", "RadicalDisplayStyleVerticalGap",
    "RadicalRuleThickness", "RadicalExtraAscender", "RadicalKernBeforeDegree",
    "RadicalKernAfterDegree",
)

# MathConstants field (figure-base) -> OpenType MathConstants name. The script
# scales are percentages; the rest are lengths.
MATH_FIELDS = {
    "sup_shift_up": "SuperscriptShiftUp",
    "sup_shift_up_cramped": "SuperscriptShiftUpCramped",
    "sub_shift_down": "SubscriptShiftDown",
    "sup_bottom_min": "SuperscriptBottomMin",
    "sub_top_max": "SubscriptTopMax",
    "sub_sup_gap_min": "SubSuperscriptGapMin",
    "sup_bottom_max_with_sub": "SuperscriptBottomMaxWithSubscript",
    "sup_baseline_drop_max": "SuperscriptBaselineDropMax",
    "sub_baseline_drop_min": "SubscriptBaselineDropMin",
    "space_after_script": "SpaceAfterScript",
    "frac_rule": "FractionRuleThickness",
    "frac_num_shift_up": "FractionNumeratorShiftUp",
    "frac_num_display_shift_up": "FractionNumeratorDisplayStyleShiftUp",
    "frac_den_shift_down": "FractionDenominatorShiftDown",
    "frac_den_display_shift_down": "FractionDenominatorDisplayStyleShiftDown",
    "frac_num_gap_min": "FractionNumeratorGapMin",
    "frac_num_display_gap_min": "FractionNumDisplayStyleGapMin",
    "frac_den_gap_min": "FractionDenominatorGapMin",
    "frac_den_display_gap_min": "FractionDenomDisplayStyleGapMin",
    "radical_rule": "RadicalRuleThickness",
    "radical_gap": "RadicalVerticalGap",
    "radical_display_gap": "RadicalDisplayStyleVerticalGap",
    "radical_extra_ascender": "RadicalExtraAscender",
    "upper_limit_gap_min": "UpperLimitGapMin",
    "upper_limit_baseline_rise_min": "UpperLimitBaselineRiseMin",
    "lower_limit_gap_min": "LowerLimitGapMin",
    "lower_limit_baseline_drop_min": "LowerLimitBaselineDropMin",
    "display_operator_min_height": "DisplayOperatorMinHeight",
    "accent_base_height": "AccentBaseHeight",
}


def thousandths(units, upem):
    """`units / upem` in thousandths of an em, rounded half away from zero."""
    q, r = divmod(abs(units) * 1000, upem)
    if 2 * r >= upem:
        q += 1
    return q if units >= 0 else -q


# --- sfnt tables, read from the file -----------------------------------------


class Sfnt:
    def __init__(self, path):
        self.data = pathlib.Path(path).read_bytes()
        tag = self.data[:4]
        if tag not in (b"\x00\x01\x00\x00", b"OTTO", b"true"):
            raise ValueError(f"{path}: not a single sfnt font")
        (count,) = struct.unpack_from(">H", self.data, 4)
        self.tables = {}
        for i in range(count):
            name, _, offset, length = struct.unpack_from(">4sIII", self.data, 12 + 16 * i)
            if offset + length > len(self.data):
                raise ValueError(f"{path}: table {name!r} runs past the end")
            self.tables[name.decode("latin-1")] = (offset, length)

    def table(self, tag):
        if tag not in self.tables:
            raise ValueError(f"no {tag} table")
        offset, length = self.tables[tag]
        return self.data[offset:offset + length]

    def upem(self):
        return struct.unpack_from(">H", self.table("head"), 18)[0]

    def vertical(self):
        upem = self.upem()
        ascent, descent = struct.unpack_from(">hh", self.table("hhea"), 4)
        os2 = self.table("OS/2")
        (version,) = struct.unpack_from(">H", os2, 0)
        if version < 2:
            raise ValueError("OS/2 before version 2 has no sxHeight")
        (x_height,) = struct.unpack_from(">h", os2, 86)
        return {
            "ascent": thousandths(ascent, upem),
            "descent": thousandths(-descent, upem),
            "x_height": thousandths(x_height, upem),
            "axis_height": thousandths(self.math_raw()["AxisHeight"], upem),
        }

    def math_raw(self):
        """The MathConstants record, in font units and percent."""
        math = self.table("MATH")
        (offset,) = struct.unpack_from(">H", math, 4)
        if offset == 0 or offset + 8 + 4 * len(MATH_VALUE_RECORDS) + 2 > len(math):
            raise ValueError("MATH table has no complete MathConstants")
        raw = dict(zip(
            ("ScriptPercentScaleDown", "ScriptScriptPercentScaleDown",
             "DelimitedSubFormulaMinHeight", "DisplayOperatorMinHeight"),
            struct.unpack_from(">hhHH", math, offset),
        ))
        for i, name in enumerate(MATH_VALUE_RECORDS):
            (raw[name],) = struct.unpack_from(">h", math, offset + 8 + 4 * i)
        return raw

    def math(self):
        """The fields of figure-base's MathConstants that the font supplies."""
        upem = self.upem()
        raw = self.math_raw()
        out = {
            "script_scale": raw["ScriptPercentScaleDown"] * 10,
            "script_script_scale": raw["ScriptScriptPercentScaleDown"] * 10,
        }
        for field, name in MATH_FIELDS.items():
            out[field] = thousandths(raw[name], upem)
        return out


# --- FreeType ------------------------------------------------------------------

FT_LOAD_NO_SCALE = 1


class FT_Generic(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("finalizer", ctypes.c_void_p)]


class FT_BBox(ctypes.Structure):
    _fields_ = [(n, ctypes.c_long) for n in ("xMin", "yMin", "xMax", "yMax")]


class FT_Glyph_Metrics(ctypes.Structure):
    _fields_ = [(n, ctypes.c_long) for n in (
        "width", "height", "horiBearingX", "horiBearingY", "horiAdvance",
        "vertBearingX", "vertBearingY", "vertAdvance")]


class FT_GlyphSlotRec(ctypes.Structure):
    # Only the leading fields, up to the metrics, are declared.
    _fields_ = [
        ("library", ctypes.c_void_p),
        ("face", ctypes.c_void_p),
        ("next", ctypes.c_void_p),
        ("glyph_index", ctypes.c_uint),
        ("generic", FT_Generic),
        ("metrics", FT_Glyph_Metrics),
    ]


class FT_FaceRec(ctypes.Structure):
    # Only the leading fields, up to the glyph slot, are declared.
    _fields_ = [
        ("num_faces", ctypes.c_long),
        ("face_index", ctypes.c_long),
        ("face_flags", ctypes.c_long),
        ("style_flags", ctypes.c_long),
        ("num_glyphs", ctypes.c_long),
        ("family_name", ctypes.c_char_p),
        ("style_name", ctypes.c_char_p),
        ("num_fixed_sizes", ctypes.c_int),
        ("available_sizes", ctypes.c_void_p),
        ("num_charmaps", ctypes.c_int),
        ("charmaps", ctypes.c_void_p),
        ("generic", FT_Generic),
        ("bbox", FT_BBox),
        ("units_per_EM", ctypes.c_ushort),
        ("ascender", ctypes.c_short),
        ("descender", ctypes.c_short),
        ("height", ctypes.c_short),
        ("max_advance_width", ctypes.c_short),
        ("max_advance_height", ctypes.c_short),
        ("underline_position", ctypes.c_short),
        ("underline_thickness", ctypes.c_short),
        ("glyph", ctypes.POINTER(FT_GlyphSlotRec)),
    ]


def _freetype():
    ft = ctypes.CDLL(FREETYPE)
    ft.FT_Init_FreeType.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
    ft.FT_New_Face.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_long,
                               ctypes.POINTER(ctypes.POINTER(FT_FaceRec))]
    ft.FT_Get_Char_Index.argtypes = [ctypes.POINTER(FT_FaceRec), ctypes.c_ulong]
    ft.FT_Get_Char_Index.restype = ctypes.c_uint
    ft.FT_Load_Glyph.argtypes = [ctypes.POINTER(FT_FaceRec), ctypes.c_uint, ctypes.c_int32]
    ft.FT_Done_Face.argtypes = [ctypes.POINTER(FT_FaceRec)]
    ft.FT_Done_FreeType.argtypes = [ctypes.c_void_p]
    return ft


def measure_role(path, upem):
    """`{char: [advance, left, right, top, bottom]}` for the characters the font
    has: the advance, the ink outside it left and right, and the ink's top and
    bottom above the baseline (`yMax` and `yMin`, negative below it)."""
    ft = _freetype()
    library = ctypes.c_void_p()
    if ft.FT_Init_FreeType(ctypes.byref(library)):
        raise RuntimeError("FT_Init_FreeType failed")
    face = ctypes.POINTER(FT_FaceRec)()
    try:
        if ft.FT_New_Face(library, str(path).encode(), 0, ctypes.byref(face)):
            raise RuntimeError(f"FreeType cannot open {path}")
        try:
            if face.contents.units_per_EM != upem:
                raise RuntimeError(f"{path}: FreeType and head disagree on units per em")
            out = {}
            for c in CHARS:
                gid = ft.FT_Get_Char_Index(face, ord(c))
                if gid == 0:
                    continue
                if ft.FT_Load_Glyph(face, gid, FT_LOAD_NO_SCALE):
                    raise RuntimeError(f"{path}: cannot load U+{ord(c):04X}")
                m = face.contents.glyph.contents.metrics
                advance = m.horiAdvance
                if m.width == 0:  # no ink, so no overhang
                    left = right = 0
                else:
                    left = max(0, -m.horiBearingX)
                    right = max(0, m.horiBearingX + m.width - advance)
                top, bottom = m.horiBearingY, m.horiBearingY - m.height
                out[c] = [thousandths(v, upem) for v in (advance, left, right, top, bottom)]
            return out
        finally:
            ft.FT_Done_Face(face)
    finally:
        ft.FT_Done_FreeType(library)


def measure(name):
    """The measurements of candidate `name`, as written to JSON."""
    candidate = CANDIDATES[name]
    data = {"name": name, "files": {}}
    for role in ROLES:
        path = candidate[role]
        data["files"][role] = path.name
        data[role] = measure_role(path, Sfnt(path).upem())
    maths = Sfnt(candidate["upright"])
    data["vertical"] = maths.vertical()
    data["math"] = maths.math()
    data["stacks"] = dict(candidate["stacks"])
    return data


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("name", choices=sorted(CANDIDATES))
    parser.add_argument("-o", "--output", required=True, type=pathlib.Path)
    args = parser.parse_args(argv)
    data = measure(args.name)
    text = json.dumps(data, ensure_ascii=False, indent=1, sort_keys=True)
    # One line per character: `[advance, left, right, top, bottom]`.
    number = r"\s+(-?\d+)"
    text = re.sub(r"\[" + ",".join([number] * 5) + r"\s+\]", r"[\1, \2, \3, \4, \5]", text)
    args.output.write_text(text + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1:])
