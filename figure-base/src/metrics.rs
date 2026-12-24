//! Text metrics (figure-base spec 7). The maths roles use the advances of the
//! fonts the SVG writer names first, DejaVu (`docs/notes/font-choice.md`). `Text` is
//! drawn in the page's own font, which is unknown, so it stays an approximation.

/// Version of the built-in table; changing the values changes output bytes.
pub const METRICS_VERSION: u32 = 7;

/// The kind of text a run is, which picks its font stack and its metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    /// Words in the page's own font, whose metrics are approximate.
    Text,
    /// Variables: the serif italic.
    MathItalic,
    /// Digits, function names and upright letters.
    MathUpright,
    /// Bold letters.
    MathBold,
    /// Operators and symbols, from the maths font where the viewer has it.
    MathSymbol,
    /// Fixed-width text.
    Mono,
}

/// Vertical metrics in em.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontMetrics {
    /// Height of the tallest ink above the baseline.
    pub ascent: f64,
    /// Depth of the lowest ink below the baseline.
    pub descent: f64,
    /// Height of a lower-case letter without ascender.
    pub x_height: f64,
    /// Height above the baseline of the middle of a minus sign, where fraction rules sit.
    pub axis_height: f64,
}

/// Ink outside the advance box, in em, each side `>= 0`. TeX's italic
/// correction, generalised to both sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overhang {
    /// Ink to the left of the advance box.
    pub left: f64,
    /// Ink to the right of the advance box.
    pub right: f64,
}

impl Overhang {
    /// No ink outside the box.
    pub const ZERO: Overhang = Overhang {
        left: 0.0,
        right: 0.0,
    };
}

/// A glyph's ink, in em: its top above the baseline and its bottom below it. Either
/// is negative for a glyph wholly below or above the baseline. TeX's glyph height and
/// depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    /// The top of the ink above the baseline.
    pub ascent: f64,
    /// The bottom of the ink below the baseline.
    pub descent: f64,
}

/// Layout constants in em: the OpenType MATH fields the layout uses, and a few
/// of ours (marked) that no font supplies. See the stage A4 layout parameters.
///
/// The struct is exhaustive, so that the generated modules of `tools/fontcmp` can
/// build one by struct literal from another crate. Fields may still be added before
/// 1.0; build one from `BUILTIN` with struct-update syntax to be unaffected.
#[derive(Clone, Debug, PartialEq)]
pub struct MathConstants {
    /// Size of a script relative to its base.
    pub script_scale: f64,
    /// Size of a script of a script.
    pub script_script_scale: f64,
    /// How far a superscript baseline is raised.
    pub sup_shift_up: f64,
    /// How far a superscript baseline is raised in a cramped style.
    pub sup_shift_up_cramped: f64,
    /// How far a subscript baseline is lowered.
    pub sub_shift_down: f64,
    /// The least height of a superscript's bottom above the baseline.
    pub sup_bottom_min: f64,
    /// The greatest height of a subscript's top above the baseline.
    pub sub_top_max: f64,
    /// The least gap between a subscript and a superscript.
    pub sub_sup_gap_min: f64,
    /// How high a superscript's bottom is raised, at most, to clear a subscript:
    /// TeX's four fifths of the x-height.
    pub sup_bottom_max_with_sub: f64,
    /// A superscript's baseline is at most this far below the top of a base that is
    /// not one character.
    pub sup_baseline_drop_max: f64,
    /// A subscript's baseline is at least this far below the bottom of such a base.
    pub sub_baseline_drop_min: f64,
    /// Space after a script.
    pub space_after_script: f64,
    /// Thickness of a fraction rule.
    pub frac_rule: f64,
    /// How far a numerator is raised, inline.
    pub frac_num_shift_up: f64,
    /// How far a numerator is raised, in display style.
    pub frac_num_display_shift_up: f64,
    /// How far a denominator is lowered, inline.
    pub frac_den_shift_down: f64,
    /// How far a denominator is lowered, in display style.
    pub frac_den_display_shift_down: f64,
    /// The least gap between a numerator and the rule, inline.
    pub frac_num_gap_min: f64,
    /// The least gap between a numerator and the rule, in display style.
    pub frac_num_display_gap_min: f64,
    /// The least gap between the rule and a denominator, inline.
    pub frac_den_gap_min: f64,
    /// The least gap between the rule and a denominator, in display style.
    pub frac_den_display_gap_min: f64,
    /// Thickness of a root's overbar.
    pub radical_rule: f64,
    /// The gap between a root's radicand and its bar, inline.
    pub radical_gap: f64,
    /// The gap between a root's radicand and its bar, in display style.
    pub radical_display_gap: f64,
    /// Extra height above a root's bar.
    pub radical_extra_ascender: f64,
    /// The least gap between an operator and the limit above it.
    pub upper_limit_gap_min: f64,
    /// The least rise of the baseline of the limit above an operator.
    pub upper_limit_baseline_rise_min: f64,
    /// The least gap between an operator and the limit below it.
    pub lower_limit_gap_min: f64,
    /// The least drop of the baseline of the limit below an operator.
    pub lower_limit_baseline_drop_min: f64,
    /// The least height of a large operator in display style.
    pub display_operator_min_height: f64,
    /// The height of a base below which an accent need not rise.
    pub accent_base_height: f64,
    /// Ours: where a prime sits relative to its base's baseline.
    pub prime_shift_up: f64,
    /// Ours: the size of a prime.
    pub prime_scale: f64,
    /// Ours: the gap before a prime on an italic base.
    pub prime_italic_gap: f64,
    /// Ours: path heights of sum and product inline, and of integral and contour integral in display and inline.
    pub text_operator_height: f64,
    /// Ours: the path height of an integral in display style.
    pub display_integral_height: f64,
    /// Ours: the path height of an integral inline.
    pub text_integral_height: f64,
    /// Ours: space each side inside a drawn delimiter.
    pub delimiter_pad: f64,
    /// Ours: display rows, baseline to baseline at least `row_baseline_min`,
    /// ink gap at least `row_gap_min`.
    pub row_gap_min: f64,
    /// Ours: the least baseline-to-baseline distance of display rows.
    pub row_baseline_min: f64,
    /// Ours: `col`, `pile` and `matrix`.
    pub stack_gap_min: f64,
    /// Ours: the least baseline-to-baseline distance in a stack.
    pub stack_baseline_min: f64,
    /// Ours: the gap between matrix columns.
    pub matrix_column_gap: f64,
    /// Ours, from the italic face: its slant, run over rise. An accent over an italic
    /// letter centres over the letter's top, this much right of its middle per unit of
    /// height.
    pub italic_slant: f64,
    /// Ours, from the font: room above a spacing accent whose ink reaches past the
    /// face's ascent.
    pub accent_headroom: f64,
}

impl MathConstants {
    // BEGIN GENERATED: math constants
    /// DejaVuMathTeXGyre.ttf's `MATH` constants, and our own (see the
    /// stage A4 layout parameters). Generated by tools/fonts/gen_tables.py.
    pub const BUILTIN: MathConstants = MathConstants {
        script_scale: 0.8,
        script_script_scale: 0.65,
        sup_shift_up: 0.381,
        sup_shift_up_cramped: 0.312,
        sub_shift_down: 0.277,
        sup_bottom_min: 0.22,
        sub_top_max: 0.33,
        sub_sup_gap_min: 0.12,
        sup_bottom_max_with_sub: 0.335,
        sup_baseline_drop_max: 0.277,
        sub_baseline_drop_min: 0.138,
        space_after_script: 0.04,
        frac_rule: 0.064,
        frac_num_shift_up: 0.403,
        frac_num_display_shift_up: 0.635,
        frac_den_shift_down: 0.268,
        frac_den_display_shift_down: 0.637,
        frac_num_gap_min: 0.096,
        frac_num_display_gap_min: 0.12,
        frac_den_gap_min: 0.096,
        frac_den_display_gap_min: 0.12,
        radical_rule: 0.052,
        radical_gap: 0.096,
        radical_display_gap: 0.096,
        radical_extra_ascender: 0.096,
        upper_limit_gap_min: 0.096,
        upper_limit_baseline_rise_min: 0.096,
        lower_limit_gap_min: 0.096,
        lower_limit_baseline_drop_min: 0.511,
        display_operator_min_height: 1.333,
        accent_base_height: 0.539,
        prime_shift_up: 0.0,
        prime_scale: 1.0,
        prime_italic_gap: 0.05,
        text_operator_height: 1.0,
        display_integral_height: 2.2,
        text_integral_height: 1.3,
        delimiter_pad: 0.08,
        row_gap_min: 0.3,
        row_baseline_min: 1.5,
        stack_gap_min: 0.25,
        stack_baseline_min: 1.2,
        matrix_column_gap: 1.0,
        italic_slant: 0.19,
        accent_headroom: 0.05,
    };
    // END GENERATED: math constants
}

/// Where text measures come from. [`BuiltinMetrics`] is the default; a caller may
/// supply its own for a different font.
pub trait Metrics {
    /// Advance width of `text` set in `role`, in em.
    fn advance(&self, role: FontRole, text: &str) -> f64;
    /// The vertical metrics of `role`'s font, in em.
    fn font(&self, role: FontRole) -> FontMetrics;
    /// Ink of `c` outside its advance box, in em. Unmeasured by default.
    fn overhang(&self, _role: FontRole, _c: char) -> Overhang {
        Overhang::ZERO
    }
    /// The top and bottom of `c`'s ink, in em. By default the face's ascent and
    /// descent, which hold every glyph.
    fn ink(&self, role: FontRole, _c: char) -> Ink {
        let f = self.font(role);
        Ink {
            ascent: f.ascent,
            descent: f.descent,
        }
    }
    /// Reserved: OpenType MATH constants, when a real maths font is available.
    fn math_constants(&self) -> Option<&MathConstants> {
        None
    }
}

/// The versioned built-in tables, for the fonts [`FontStacks::BUILTIN`](crate::FontStacks::BUILTIN)
/// names first (DejaVu). The default everywhere.
#[derive(Clone, Copy, Debug, Default)]
pub struct BuiltinMetrics;

/// Width of a character absent from the table, in thousandths of an em.
const UNKNOWN: u16 = 600;

/// Sorted by character; approximate widths in thousandths of an em for
/// `FontRole::Text`, and the last resort for the other roles.
static TABLE: &[(char, u16)] = &[
    (' ', 250),
    ('!', 300),
    ('"', 400),
    ('#', 560),
    ('$', 520),
    ('%', 800),
    ('&', 740),
    ('\'', 220),
    ('(', 330),
    (')', 330),
    ('*', 450),
    ('+', 580),
    (',', 250),
    ('-', 330),
    ('.', 250),
    ('/', 300),
    ('0', 520),
    ('1', 520),
    ('2', 520),
    ('3', 520),
    ('4', 520),
    ('5', 520),
    ('6', 520),
    ('7', 520),
    ('8', 520),
    ('9', 520),
    (':', 270),
    (';', 270),
    ('<', 580),
    ('=', 580),
    ('>', 580),
    ('?', 460),
    ('@', 900),
    ('A', 680),
    ('B', 650),
    ('C', 670),
    ('D', 740),
    ('E', 600),
    ('F', 570),
    ('G', 740),
    ('H', 750),
    ('I', 330),
    ('J', 400),
    ('K', 680),
    ('L', 570),
    ('M', 900),
    ('N', 750),
    ('O', 760),
    ('P', 600),
    ('Q', 760),
    ('R', 660),
    ('S', 530),
    ('T', 620),
    ('U', 740),
    ('V', 680),
    ('W', 960),
    ('X', 680),
    ('Y', 640),
    ('Z', 600),
    ('[', 330),
    ('\\', 300),
    (']', 330),
    ('^', 500),
    ('_', 500),
    ('`', 300),
    ('a', 480),
    ('b', 540),
    ('c', 450),
    ('d', 540),
    ('e', 480),
    ('f', 320),
    ('g', 500),
    ('h', 540),
    ('i', 270),
    ('j', 270),
    ('k', 510),
    ('l', 270),
    ('m', 800),
    ('n', 540),
    ('o', 520),
    ('p', 540),
    ('q', 540),
    ('r', 360),
    ('s', 410),
    ('t', 320),
    ('u', 540),
    ('v', 480),
    ('w', 740),
    ('x', 490),
    ('y', 480),
    ('z', 430),
    ('{', 340),
    ('|', 250),
    ('}', 340),
    ('~', 580),
    // U+00B1 ..
    ('\u{b1}', 580),
    ('\u{b7}', 250),
    ('\u{d7}', 580),
    // Greek capitals
    ('\u{391}', 680),
    ('\u{392}', 650),
    ('\u{393}', 570),
    ('\u{394}', 680),
    ('\u{395}', 600),
    ('\u{396}', 600),
    ('\u{397}', 750),
    ('\u{398}', 760),
    ('\u{399}', 330),
    ('\u{39a}', 680),
    ('\u{39b}', 680),
    ('\u{39c}', 900),
    ('\u{39d}', 750),
    ('\u{39e}', 640),
    ('\u{39f}', 760),
    ('\u{3a0}', 750),
    ('\u{3a1}', 600),
    ('\u{3a3}', 640),
    ('\u{3a4}', 620),
    ('\u{3a5}', 640),
    ('\u{3a6}', 740),
    ('\u{3a7}', 680),
    ('\u{3a8}', 760),
    ('\u{3a9}', 740),
    // Greek lowercase
    ('\u{3b1}', 580),
    ('\u{3b2}', 540),
    ('\u{3b3}', 500),
    ('\u{3b4}', 500),
    ('\u{3b5}', 450),
    ('\u{3b6}', 460),
    ('\u{3b7}', 540),
    ('\u{3b8}', 500),
    ('\u{3b9}', 340),
    ('\u{3ba}', 520),
    ('\u{3bb}', 520),
    ('\u{3bc}', 560),
    ('\u{3bd}', 500),
    ('\u{3be}', 470),
    ('\u{3bf}', 520),
    ('\u{3c0}', 580),
    ('\u{3c1}', 520),
    ('\u{3c2}', 450),
    ('\u{3c3}', 560),
    ('\u{3c4}', 440),
    ('\u{3c5}', 520),
    ('\u{3c6}', 600),
    ('\u{3c7}', 520),
    ('\u{3c8}', 640),
    ('\u{3c9}', 700),
    // Symbols
    ('\u{2022}', 400),
    ('\u{2032}', 300), // prime
    ('\u{2190}', 1000),
    ('\u{2192}', 1000),
    ('\u{2202}', 540), // partial
    ('\u{2207}', 680), // nabla
    ('\u{220f}', 900), // product
    ('\u{2211}', 900), // sum
    ('\u{2212}', 580), // minus
    ('\u{2218}', 400), // ring operator
    ('\u{221a}', 800), // radical
    ('\u{221d}', 700), // proportional
    ('\u{221e}', 900), // infinity
    ('\u{222b}', 520), // integral
    ('\u{222e}', 560), // contour integral
    ('\u{2260}', 580),
    ('\u{2264}', 580),
    ('\u{2265}', 580),
    ('\u{22c6}', 500), // star operator
];

// BEGIN GENERATED: tables
// Generated by tools/fonts/gen_tables.py from the `dejavu` measurements;
// do not edit. In thousandths of an em, sorted by character: `MATH_*` are
// advances, `OVERHANG_*` the ink left and right of the advance box where
// either side is at least 20, and `INK_*` the top and bottom of each
// character's ink above the baseline (negative below it). ITALIC from
// DejaVuSerif-Italic.ttf, UPRIGHT from DejaVuMathTeXGyre.ttf, BOLD from DejaVuSerif-Bold.ttf.

#[rustfmt::skip]
static MATH_ITALIC: &[(char, u16)] = &[
    (' ', 318), ('!', 402), ('"', 460), ('#', 838), ('$', 636), ('%', 950),
    ('&', 890), ('\'', 275), ('(', 390), (')', 390), ('*', 500), ('+', 838),
    (',', 318), ('-', 338), ('.', 318), ('/', 337), ('0', 636), ('1', 636),
    ('2', 636), ('3', 636), ('4', 636), ('5', 636), ('6', 636), ('7', 636),
    ('8', 636), ('9', 636), (':', 337), (';', 337), ('<', 838), ('=', 838),
    ('>', 838), ('?', 536), ('@', 1000), ('A', 722), ('B', 735), ('C', 765),
    ('D', 802), ('E', 730), ('F', 694), ('G', 799), ('H', 872), ('I', 395),
    ('J', 401), ('K', 747), ('L', 664), ('M', 1024), ('N', 875), ('O', 820),
    ('P', 673), ('Q', 820), ('R', 753), ('S', 685), ('T', 667), ('U', 843),
    ('V', 722), ('W', 1028), ('X', 712), ('Y', 660), ('Z', 695), ('[', 390),
    ('\\', 337), (']', 390), ('^', 838), ('_', 500), ('`', 500), ('a', 596),
    ('b', 640), ('c', 560), ('d', 640), ('e', 592), ('f', 370), ('g', 640),
    ('h', 644), ('i', 320), ('j', 310), ('k', 606), ('l', 320), ('m', 948),
    ('n', 644), ('o', 602), ('p', 640), ('q', 640), ('r', 478), ('s', 513),
    ('t', 402), ('u', 644), ('v', 565), ('w', 856), ('x', 564), ('y', 565),
    ('z', 527), ('{', 636), ('|', 337), ('}', 636), ('~', 838), ('\u{af}', 500),
    ('\u{b1}', 838), ('\u{b7}', 318), ('\u{d7}', 838), ('\u{2c6}', 500), ('\u{2d9}', 500), ('\u{2dc}', 500),
    ('\u{391}', 722), ('\u{392}', 735), ('\u{393}', 694), ('\u{394}', 722), ('\u{395}', 730), ('\u{396}', 695),
    ('\u{397}', 872), ('\u{398}', 820), ('\u{399}', 395), ('\u{39a}', 747), ('\u{39b}', 722), ('\u{39c}', 1024),
    ('\u{39d}', 875), ('\u{39e}', 704), ('\u{39f}', 820), ('\u{3a0}', 872), ('\u{3a1}', 673), ('\u{3a3}', 707),
    ('\u{3a4}', 667), ('\u{3a5}', 660), ('\u{3a6}', 820), ('\u{3a7}', 712), ('\u{3a8}', 877), ('\u{3a9}', 829),
    ('\u{3b1}', 675), ('\u{3b2}', 578), ('\u{3b3}', 598), ('\u{3b4}', 602), ('\u{3b5}', 537), ('\u{3b6}', 542),
    ('\u{3b7}', 599), ('\u{3b8}', 602), ('\u{3b9}', 392), ('\u{3ba}', 656), ('\u{3bb}', 634), ('\u{3bc}', 650),
    ('\u{3bd}', 608), ('\u{3be}', 551), ('\u{3bf}', 602), ('\u{3c0}', 657), ('\u{3c1}', 588), ('\u{3c2}', 560),
    ('\u{3c3}', 683), ('\u{3c4}', 553), ('\u{3c5}', 608), ('\u{3c6}', 700), ('\u{3c7}', 606), ('\u{3c8}', 784),
    ('\u{3c9}', 815), ('\u{2016}', 500), ('\u{2022}', 590), ('\u{2026}', 1000), ('\u{2032}', 227), ('\u{2033}', 374),
    ('\u{2034}', 520), ('\u{2190}', 838), ('\u{2192}', 838), ('\u{21a6}', 838), ('\u{2202}', 517), ('\u{2207}', 698),
    ('\u{2208}', 740), ('\u{220f}', 796), ('\u{2211}', 714), ('\u{2212}', 838), ('\u{2218}', 490), ('\u{221a}', 637),
    ('\u{221d}', 677), ('\u{221e}', 833), ('\u{222b}', 521), ('\u{2248}', 838), ('\u{2260}', 838), ('\u{2264}', 838),
    ('\u{2265}', 838),
];

#[rustfmt::skip]
static MATH_UPRIGHT: &[(char, u16)] = &[
    (' ', 317), ('!', 401), ('"', 459), ('#', 837), ('$', 636), ('%', 950),
    ('&', 890), ('\'', 274), ('(', 424), (')', 424), ('*', 500), ('+', 788),
    (',', 317), ('-', 337), ('.', 317), ('/', 452), ('0', 636), ('1', 636),
    ('2', 636), ('3', 636), ('4', 636), ('5', 636), ('6', 636), ('7', 636),
    ('8', 636), ('9', 636), (':', 336), (';', 336), ('<', 795), ('=', 788),
    ('>', 795), ('?', 536), ('@', 1000), ('A', 722), ('B', 734), ('C', 765),
    ('D', 801), ('E', 729), ('F', 693), ('G', 798), ('H', 872), ('I', 395),
    ('J', 400), ('K', 747), ('L', 664), ('M', 1023), ('N', 875), ('O', 819),
    ('P', 672), ('Q', 819), ('R', 752), ('S', 685), ('T', 666), ('U', 842),
    ('V', 722), ('W', 1027), ('X', 711), ('Y', 660), ('Z', 694), ('[', 419),
    ('\\', 452), (']', 419), ('^', 837), ('_', 500), ('`', 500), ('a', 596),
    ('b', 640), ('c', 560), ('d', 640), ('e', 591), ('f', 370), ('g', 640),
    ('h', 644), ('i', 319), ('j', 310), ('k', 605), ('l', 319), ('m', 948),
    ('n', 644), ('o', 602), ('p', 640), ('q', 640), ('r', 478), ('s', 513),
    ('t', 401), ('u', 644), ('v', 564), ('w', 855), ('x', 563), ('y', 564),
    ('z', 526), ('{', 418), ('|', 224), ('}', 418), ('~', 837), ('\u{af}', 500),
    ('\u{b1}', 788), ('\u{b7}', 290), ('\u{d7}', 661), ('\u{2c6}', 500), ('\u{2d9}', 500), ('\u{2dc}', 500),
    ('\u{391}', 898), ('\u{392}', 779), ('\u{393}', 757), ('\u{394}', 802), ('\u{395}', 755), ('\u{396}', 771),
    ('\u{397}', 922), ('\u{398}', 868), ('\u{399}', 445), ('\u{39a}', 867), ('\u{39b}', 898), ('\u{39c}', 1083),
    ('\u{39d}', 942), ('\u{39e}', 747), ('\u{39f}', 868), ('\u{3a0}', 922), ('\u{3a1}', 742), ('\u{3a3}', 759),
    ('\u{3a4}', 807), ('\u{3a5}', 751), ('\u{3a6}', 869), ('\u{3a7}', 861), ('\u{3a8}', 951), ('\u{3a9}', 868),
    ('\u{3b1}', 758), ('\u{3b2}', 625), ('\u{3b3}', 673), ('\u{3b4}', 662), ('\u{3b5}', 583), ('\u{3b6}', 621),
    ('\u{3b7}', 660), ('\u{3b8}', 661), ('\u{3b9}', 460), ('\u{3ba}', 739), ('\u{3bb}', 725), ('\u{3bc}', 740),
    ('\u{3bd}', 679), ('\u{3be}', 621), ('\u{3bf}', 662), ('\u{3c0}', 745), ('\u{3c1}', 635), ('\u{3c2}', 612),
    ('\u{3c3}', 763), ('\u{3c4}', 634), ('\u{3c5}', 683), ('\u{3c6}', 772), ('\u{3c7}', 732), ('\u{3c8}', 818),
    ('\u{3c9}', 883), ('\u{2016}', 408), ('\u{2022}', 440), ('\u{2026}', 910), ('\u{2032}', 303), ('\u{2033}', 463),
    ('\u{2034}', 623), ('\u{210b}', 992), ('\u{2110}', 722), ('\u{2112}', 767), ('\u{211b}', 844), ('\u{212c}', 794),
    ('\u{2130}', 692), ('\u{2131}', 928), ('\u{2133}', 1271), ('\u{2190}', 992), ('\u{2192}', 992), ('\u{21a6}', 992),
    ('\u{2202}', 616), ('\u{2207}', 882), ('\u{2208}', 806), ('\u{220f}', 1046), ('\u{2211}', 973), ('\u{2212}', 788),
    ('\u{2218}', 500), ('\u{221a}', 679), ('\u{221d}', 621), ('\u{221e}', 778), ('\u{222b}', 595), ('\u{222e}', 664),
    ('\u{2248}', 788), ('\u{2260}', 788), ('\u{2264}', 794), ('\u{2265}', 794), ('\u{22c6}', 621), ('\u{22ef}', 910),
    ('\u{22f1}', 728), ('\u{1d49c}', 1071), ('\u{1d49e}', 728), ('\u{1d49f}', 923), ('\u{1d4a2}', 756), ('\u{1d4a5}', 802),
    ('\u{1d4a6}', 944), ('\u{1d4a9}', 1113), ('\u{1d4aa}', 788), ('\u{1d4ab}', 844), ('\u{1d4ac}', 837), ('\u{1d4ae}', 768),
    ('\u{1d4af}', 1031), ('\u{1d4b0}', 984), ('\u{1d4b1}', 965), ('\u{1d4b2}', 1250), ('\u{1d4b3}', 958), ('\u{1d4b4}', 984),
    ('\u{1d4b5}', 801),
];

#[rustfmt::skip]
static MATH_BOLD: &[(char, u16)] = &[
    (' ', 348), ('!', 439), ('"', 521), ('#', 838), ('$', 696), ('%', 950),
    ('&', 903), ('\'', 306), ('(', 473), (')', 473), ('*', 523), ('+', 838),
    (',', 348), ('-', 415), ('.', 348), ('/', 365), ('0', 696), ('1', 696),
    ('2', 696), ('3', 696), ('4', 696), ('5', 696), ('6', 696), ('7', 696),
    ('8', 696), ('9', 696), (':', 369), (';', 369), ('<', 838), ('=', 838),
    ('>', 838), ('?', 586), ('@', 1000), ('A', 776), ('B', 845), ('C', 796),
    ('D', 867), ('E', 762), ('F', 710), ('G', 854), ('H', 945), ('I', 468),
    ('J', 473), ('K', 869), ('L', 703), ('M', 1107), ('N', 914), ('O', 871),
    ('P', 752), ('Q', 871), ('R', 831), ('S', 722), ('T', 744), ('U', 872),
    ('V', 776), ('W', 1123), ('X', 776), ('Y', 714), ('Z', 730), ('[', 473),
    ('\\', 365), (']', 473), ('^', 838), ('_', 500), ('`', 500), ('a', 648),
    ('b', 699), ('c', 609), ('d', 699), ('e', 636), ('f', 430), ('g', 699),
    ('h', 727), ('i', 380), ('j', 362), ('k', 693), ('l', 380), ('m', 1058),
    ('n', 727), ('o', 667), ('p', 699), ('q', 699), ('r', 527), ('s', 563),
    ('t', 462), ('u', 727), ('v', 581), ('w', 861), ('x', 596), ('y', 581),
    ('z', 568), ('{', 643), ('|', 364), ('}', 643), ('~', 838), ('\u{af}', 500),
    ('\u{b1}', 838), ('\u{b7}', 348), ('\u{d7}', 838), ('\u{2c6}', 500), ('\u{2d9}', 500), ('\u{2dc}', 500),
    ('\u{391}', 776), ('\u{392}', 845), ('\u{393}', 710), ('\u{394}', 776), ('\u{395}', 762), ('\u{396}', 730),
    ('\u{397}', 945), ('\u{398}', 871), ('\u{399}', 468), ('\u{39a}', 869), ('\u{39b}', 776), ('\u{39c}', 1107),
    ('\u{39d}', 914), ('\u{39e}', 704), ('\u{39f}', 871), ('\u{3a0}', 944), ('\u{3a1}', 752), ('\u{3a3}', 707),
    ('\u{3a4}', 744), ('\u{3a5}', 714), ('\u{3a6}', 871), ('\u{3a7}', 776), ('\u{3a8}', 913), ('\u{3a9}', 890),
    ('\u{3b1}', 770), ('\u{3b2}', 664), ('\u{3b3}', 660), ('\u{3b4}', 667), ('\u{3b5}', 608), ('\u{3b6}', 592),
    ('\u{3b7}', 727), ('\u{3b8}', 667), ('\u{3b9}', 484), ('\u{3ba}', 750), ('\u{3bb}', 701), ('\u{3bc}', 732),
    ('\u{3bd}', 694), ('\u{3be}', 592), ('\u{3bf}', 667), ('\u{3c0}', 732), ('\u{3c1}', 665), ('\u{3c2}', 609),
    ('\u{3c3}', 737), ('\u{3c4}', 673), ('\u{3c5}', 694), ('\u{3c6}', 905), ('\u{3c7}', 658), ('\u{3c8}', 941),
    ('\u{3c9}', 952), ('\u{2016}', 500), ('\u{2022}', 639), ('\u{2026}', 1000), ('\u{2032}', 264), ('\u{2033}', 447),
    ('\u{2034}', 630), ('\u{2190}', 838), ('\u{2192}', 838), ('\u{21a6}', 838), ('\u{2202}', 534), ('\u{2207}', 753),
    ('\u{2208}', 740), ('\u{220f}', 842), ('\u{2211}', 753), ('\u{2212}', 838), ('\u{2218}', 519), ('\u{221a}', 657),
    ('\u{221d}', 672), ('\u{221e}', 833), ('\u{222b}', 579), ('\u{2248}', 838), ('\u{2260}', 838), ('\u{2264}', 838),
    ('\u{2265}', 838),
];

#[rustfmt::skip]
static OVERHANG_ITALIC: &[(char, i16, i16)] = &[
    ('/', 80, 81), ('A', 76, 0), ('F', 15, 29), ('J', 168, 46), ('K', 15, 48), ('M', 15, 21),
    ('N', 20, 29), ('T', 0, 61), ('U', 0, 27), ('V', 0, 85), ('W', 0, 68), ('X', 64, 33),
    ('Y', 0, 80), ('Z', 26, 14), ('f', 62, 148), ('j', 183, 0), ('r', 0, 49), ('y', 37, 10),
    ('\u{2dc}', 0, 27), ('\u{391}', 76, 0), ('\u{393}', 16, 29), ('\u{394}', 32, 0), ('\u{396}', 26, 14), ('\u{39a}', 15, 48),
    ('\u{39b}', 76, 0), ('\u{39c}', 15, 21), ('\u{39d}', 20, 29), ('\u{3a3}', 30, 4), ('\u{3a4}', 0, 61), ('\u{3a5}', 0, 80),
    ('\u{3a7}', 64, 33), ('\u{3a8}', 0, 32), ('\u{3b2}', 31, 0), ('\u{3b6}', 0, 49), ('\u{3bb}', 33, 0), ('\u{3be}', 0, 41),
    ('\u{3c3}', 0, 22), ('\u{3c7}', 58, 49),
];

#[rustfmt::skip]
static OVERHANG_UPRIGHT: &[(char, i16, i16)] = &[
    ('J', 84, 0), ('R', 0, 25), ('f', 0, 60), ('j', 96, 0), ('\u{221a}', 0, 40),
];

#[rustfmt::skip]
static OVERHANG_BOLD: &[(char, i16, i16)] = &[
    ('J', 73, 0), ('K', 0, 31), ('f', 0, 54), ('j', 74, 0), ('v', 18, 25), ('w', 9, 20),
    ('y', 13, 24), ('\u{39a}', 0, 31),
];

#[rustfmt::skip]
static INK_ITALIC: &[(char, i16, i16)] = &[
    (' ', 0, 0), ('!', 729, -14), ('"', 729, 458), ('#', 718, 0), ('$', 760, -147), ('%', 742, -14),
    ('&', 742, -14), ('\'', 729, 458), ('(', 760, -156), (')', 760, -156), ('*', 742, 287), ('+', 627, 0),
    (',', 111, -136), ('-', 306, 230), ('.', 116, -14), ('/', 729, -93), ('0', 742, -14), ('1', 742, 0),
    ('2', 742, 0), ('3', 742, -14), ('4', 742, 0), ('5', 729, -14), ('6', 742, -14), ('7', 729, 0),
    ('8', 742, -14), ('9', 742, -14), (':', 434, -14), (';', 434, -136), ('<', 581, 46), ('=', 452, 175),
    ('>', 581, 46), ('?', 742, -14), ('@', 704, -174), ('A', 729, 0), ('B', 729, 0), ('C', 742, -14),
    ('D', 729, 0), ('E', 729, 0), ('F', 729, 0), ('G', 742, -14), ('H', 729, 0), ('I', 729, 0),
    ('J', 729, -208), ('K', 729, 0), ('L', 729, 0), ('M', 729, 0), ('N', 729, -14), ('O', 742, -14),
    ('P', 729, 0), ('Q', 742, -160), ('R', 729, 0), ('S', 742, -14), ('T', 729, 0), ('U', 729, -14),
    ('V', 729, 0), ('W', 729, 0), ('X', 729, 0), ('Y', 729, 0), ('Z', 729, 0), ('[', 760, -132),
    ('\\', 729, -93), (']', 760, -132), ('^', 729, 457), ('_', -197, -236), ('`', 799, 615), ('a', 533, -14),
    ('b', 760, -14), ('c', 533, -14), ('d', 760, -14), ('e', 533, -14), ('f', 760, -208), ('g', 534, -222),
    ('h', 760, 0), ('i', 736, 0), ('j', 736, -222), ('k', 760, 0), ('l', 760, 0), ('m', 533, 0),
    ('n', 533, 0), ('o', 533, -14), ('p', 533, -208), ('q', 534, -208), ('r', 533, 0), ('s', 533, -14),
    ('t', 680, -14), ('u', 519, -14), ('v', 519, 0), ('w', 519, 0), ('x', 519, 0), ('y', 519, -222),
    ('z', 544, -25), ('{', 760, -163), ('|', 764, -236), ('}', 760, -163), ('~', 394, 233), ('\u{af}', 745, 673),
    ('\u{b1}', 627, 0), ('\u{b7}', 412, 282), ('\u{d7}', 594, 33), ('\u{2c6}', 800, 616), ('\u{2d9}', 766, 652), ('\u{2dc}', 777, 639),
    ('\u{391}', 729, 0), ('\u{392}', 729, 0), ('\u{393}', 729, 0), ('\u{394}', 729, 0), ('\u{395}', 729, 0), ('\u{396}', 729, 0),
    ('\u{397}', 729, 0), ('\u{398}', 742, -14), ('\u{399}', 729, 0), ('\u{39a}', 729, 0), ('\u{39b}', 729, 0), ('\u{39c}', 729, 0),
    ('\u{39d}', 729, -14), ('\u{39e}', 729, 0), ('\u{39f}', 742, -14), ('\u{3a0}', 729, 0), ('\u{3a1}', 729, 0), ('\u{3a3}', 729, 0),
    ('\u{3a4}', 729, 0), ('\u{3a5}', 729, 0), ('\u{3a6}', 729, 0), ('\u{3a7}', 729, 0), ('\u{3a8}', 729, 0), ('\u{3a9}', 742, 0),
    ('\u{3b1}', 533, -12), ('\u{3b2}', 765, -208), ('\u{3b3}', 519, -210), ('\u{3b4}', 765, -14), ('\u{3b5}', 524, -19), ('\u{3b6}', 760, -208),
    ('\u{3b7}', 533, -208), ('\u{3b8}', 771, -11), ('\u{3b9}', 519, -35), ('\u{3ba}', 519, 0), ('\u{3bb}', 765, 0), ('\u{3bc}', 519, -208),
    ('\u{3bd}', 519, 0), ('\u{3be}', 760, -208), ('\u{3bf}', 533, -14), ('\u{3c0}', 519, 0), ('\u{3c1}', 533, -208), ('\u{3c2}', 533, -208),
    ('\u{3c3}', 519, -14), ('\u{3c4}', 519, -35), ('\u{3c5}', 519, -3), ('\u{3c6}', 523, -208), ('\u{3c7}', 533, -222), ('\u{3c8}', 519, -208),
    ('\u{3c9}', 519, -3), ('\u{2016}', 764, -236), ('\u{2022}', 516, 227), ('\u{2026}', 116, -14), ('\u{2032}', 729, 547), ('\u{2033}', 729, 547),
    ('\u{2034}', 729, 547), ('\u{2190}', 527, 119), ('\u{2192}', 527, 119), ('\u{21a6}', 527, 119), ('\u{2202}', 647, -12), ('\u{2207}', 729, 0),
    ('\u{2208}', 627, 0), ('\u{220f}', 719, -192), ('\u{2211}', 719, -192), ('\u{2212}', 353, 274), ('\u{2218}', 454, 175), ('\u{221a}', 811, -20),
    ('\u{221d}', 491, 108), ('\u{221e}', 491, 108), ('\u{222b}', 757, -181), ('\u{2248}', 489, 138), ('\u{2260}', 608, 19), ('\u{2264}', 582, 0),
    ('\u{2265}', 582, 0),
];

#[rustfmt::skip]
static INK_UPRIGHT: &[(char, i16, i16)] = &[
    (' ', 0, 0), ('!', 729, -14), ('"', 729, 458), ('#', 718, 0), ('$', 760, -147), ('%', 742, -14),
    ('&', 742, -14), ('\'', 729, 458), ('(', 726, -176), (')', 726, -176), ('*', 735, 295), ('+', 589, -39),
    (',', 111, -136), ('-', 306, 230), ('.', 116, -14), ('/', 697, -147), ('0', 742, -14), ('1', 742, 0),
    ('2', 742, 0), ('3', 742, -14), ('4', 742, 0), ('5', 729, -14), ('6', 742, -14), ('7', 729, 0),
    ('8', 742, -14), ('9', 742, -14), (':', 434, -14), (';', 434, -136), ('<', 539, 11), ('=', 415, 135),
    ('>', 539, 11), ('?', 742, -14), ('@', 704, -174), ('A', 729, 0), ('B', 729, 0), ('C', 742, -14),
    ('D', 729, 0), ('E', 729, 0), ('F', 729, 0), ('G', 742, -14), ('H', 729, 0), ('I', 729, 0),
    ('J', 729, -208), ('K', 729, 0), ('L', 729, 0), ('M', 729, 0), ('N', 729, -14), ('O', 742, -14),
    ('P', 729, 0), ('Q', 742, -160), ('R', 729, 0), ('S', 742, -14), ('T', 729, 0), ('U', 729, -14),
    ('V', 729, 0), ('W', 729, 0), ('X', 729, 0), ('Y', 729, 0), ('Z', 729, 0), ('[', 723, -173),
    ('\\', 697, -147), (']', 723, -173), ('^', 729, 457), ('_', -134, -186), ('`', 799, 615), ('a', 533, -14),
    ('b', 760, -14), ('c', 533, -14), ('d', 760, -14), ('e', 533, -14), ('f', 760, 0), ('g', 533, -222),
    ('h', 760, 0), ('i', 736, 0), ('j', 736, -222), ('k', 760, 0), ('l', 760, 0), ('m', 533, 0),
    ('n', 533, 0), ('o', 533, -14), ('p', 533, -208), ('q', 533, -208), ('r', 533, 0), ('s', 533, -14),
    ('t', 680, -14), ('u', 519, -14), ('v', 519, 0), ('w', 519, 0), ('x', 519, 0), ('y', 519, -222),
    ('z', 519, 0), ('{', 723, -173), ('|', 697, -147), ('}', 723, -173), ('~', 394, 233), ('\u{af}', 745, 673),
    ('\u{b1}', 589, -39), ('\u{b7}', 340, 210), ('\u{d7}', 525, 25), ('\u{2c6}', 800, 616), ('\u{2d9}', 766, 652), ('\u{2dc}', 777, 639),
    ('\u{391}', 729, 0), ('\u{392}', 729, 0), ('\u{393}', 729, 0), ('\u{394}', 729, 0), ('\u{395}', 729, 0), ('\u{396}', 729, 0),
    ('\u{397}', 729, 0), ('\u{398}', 742, -14), ('\u{399}', 729, 0), ('\u{39a}', 729, 0), ('\u{39b}', 729, 0), ('\u{39c}', 729, 0),
    ('\u{39d}', 729, -14), ('\u{39e}', 729, 0), ('\u{39f}', 742, -14), ('\u{3a0}', 729, 0), ('\u{3a1}', 729, 0), ('\u{3a3}', 729, 0),
    ('\u{3a4}', 729, 0), ('\u{3a5}', 729, 0), ('\u{3a6}', 729, 0), ('\u{3a7}', 729, 0), ('\u{3a8}', 729, 0), ('\u{3a9}', 742, 0),
    ('\u{3b1}', 533, -33), ('\u{3b2}', 765, -208), ('\u{3b3}', 519, -210), ('\u{3b4}', 765, -14), ('\u{3b5}', 525, -19), ('\u{3b6}', 760, -208),
    ('\u{3b7}', 533, -208), ('\u{3b8}', 771, -11), ('\u{3b9}', 519, -35), ('\u{3ba}', 519, 0), ('\u{3bb}', 765, 0), ('\u{3bc}', 519, -208),
    ('\u{3bd}', 519, 0), ('\u{3be}', 760, -208), ('\u{3bf}', 533, -14), ('\u{3c0}', 519, 0), ('\u{3c1}', 533, -208), ('\u{3c2}', 533, -208),
    ('\u{3c3}', 519, -14), ('\u{3c4}', 519, -35), ('\u{3c5}', 519, -4), ('\u{3c6}', 523, -208), ('\u{3c7}', 533, -222), ('\u{3c8}', 519, -208),
    ('\u{3c9}', 519, -4), ('\u{2016}', 697, -147), ('\u{2022}', 415, 135), ('\u{2026}', 130, 0), ('\u{2032}', 749, 519), ('\u{2033}', 749, 519),
    ('\u{2034}', 749, 519), ('\u{210b}', 767, -1), ('\u{2110}', 765, -33), ('\u{2112}', 762, -66), ('\u{211b}', 767, -20), ('\u{212c}', 767, -34),
    ('\u{2130}', 765, -33), ('\u{2131}', 762, -20), ('\u{2133}', 767, -33), ('\u{2190}', 479, 71), ('\u{2192}', 479, 71), ('\u{21a6}', 479, 71),
    ('\u{2202}', 738, -14), ('\u{2207}', 717, -12), ('\u{2208}', 589, -39), ('\u{220f}', 799, -249), ('\u{2211}', 800, -250), ('\u{2212}', 315, 235),
    ('\u{2218}', 445, 105), ('\u{221a}', 785, -89), ('\u{221d}', 491, 108), ('\u{221e}', 491, 108), ('\u{222b}', 825, -275), ('\u{222e}', 825, -275),
    ('\u{2248}', 458, 92), ('\u{2260}', 697, -147), ('\u{2264}', 595, -33), ('\u{2265}', 595, -33), ('\u{22c6}', 509, 70), ('\u{22ef}', 340, 210),
    ('\u{22f1}', 559, -9), ('\u{1d49c}', 779, -33), ('\u{1d49e}', 763, -33), ('\u{1d49f}', 767, -33), ('\u{1d4a2}', 761, -266), ('\u{1d4a5}', 767, -266),
    ('\u{1d4a6}', 767, -2), ('\u{1d4a9}', 767, -33), ('\u{1d4aa}', 764, -33), ('\u{1d4ab}', 767, -20), ('\u{1d4ac}', 764, -82), ('\u{1d4ae}', 764, -33),
    ('\u{1d4af}', 767, -20), ('\u{1d4b0}', 767, -33), ('\u{1d4b1}', 767, -47), ('\u{1d4b2}', 767, -46), ('\u{1d4b3}', 767, -33), ('\u{1d4b4}', 767, -266),
    ('\u{1d4b5}', 761, -71),
];

#[rustfmt::skip]
static INK_BOLD: &[(char, i16, i16)] = &[
    (' ', 0, 0), ('!', 729, -14), ('"', 729, 458), ('#', 718, 0), ('$', 761, -146), ('%', 742, -14),
    ('&', 742, -14), ('\'', 729, 458), ('(', 760, -156), (')', 760, -156), ('*', 742, 278), ('+', 627, 1),
    (',', 156, -165), ('-', 334, 202), ('.', 172, -14), ('/', 729, -93), ('0', 742, -14), ('1', 742, 0),
    ('2', 742, 0), ('3', 742, -14), ('4', 742, 0), ('5', 729, -14), ('6', 742, -14), ('7', 729, 0),
    ('8', 742, -14), ('9', 742, -14), (':', 490, -14), (';', 490, -161), ('<', 595, 32), ('=', 480, 147),
    ('>', 595, 32), ('?', 742, -14), ('@', 703, -174), ('A', 729, 0), ('B', 729, 0), ('C', 742, -14),
    ('D', 729, 0), ('E', 729, 0), ('F', 729, 0), ('G', 742, -14), ('H', 729, 0), ('I', 729, 0),
    ('J', 729, -208), ('K', 729, 0), ('L', 729, 0), ('M', 729, 0), ('N', 729, 0), ('O', 742, -14),
    ('P', 729, 0), ('Q', 742, -180), ('R', 729, 0), ('S', 742, -14), ('T', 729, 0), ('U', 729, -14),
    ('V', 729, 0), ('W', 729, 0), ('X', 729, 0), ('Y', 729, 0), ('Z', 729, 0), ('[', 760, -132),
    ('\\', 729, -93), (']', 760, -132), ('^', 729, 457), ('_', -143, -236), ('`', 800, 616), ('a', 533, -14),
    ('b', 760, -14), ('c', 533, -14), ('d', 760, -14), ('e', 533, -14), ('f', 760, 0), ('g', 533, -222),
    ('h', 760, 0), ('i', 760, 0), ('j', 760, -222), ('k', 760, 0), ('l', 760, 0), ('m', 533, 0),
    ('n', 533, 0), ('o', 533, -14), ('p', 533, -208), ('q', 533, -208), ('r', 533, 0), ('s', 533, -14),
    ('t', 680, -14), ('u', 519, -14), ('v', 519, 0), ('w', 519, 0), ('x', 519, 0), ('y', 519, -222),
    ('z', 519, 0), ('{', 760, -163), ('|', 764, -236), ('}', 760, -163), ('~', 406, 221), ('\u{af}', 756, 664),
    ('\u{b1}', 627, 0), ('\u{b7}', 440, 255), ('\u{d7}', 604, 23), ('\u{2c6}', 800, 616), ('\u{2d9}', 788, 645), ('\u{2dc}', 792, 638),
    ('\u{391}', 729, 0), ('\u{392}', 729, 0), ('\u{393}', 729, 0), ('\u{394}', 729, 0), ('\u{395}', 729, 0), ('\u{396}', 729, 0),
    ('\u{397}', 729, 0), ('\u{398}', 742, -14), ('\u{399}', 729, 0), ('\u{39a}', 729, 0), ('\u{39b}', 729, 0), ('\u{39c}', 729, 0),
    ('\u{39d}', 729, 0), ('\u{39e}', 729, 0), ('\u{39f}', 742, -14), ('\u{3a0}', 729, 0), ('\u{3a1}', 729, 0), ('\u{3a3}', 729, 0),
    ('\u{3a4}', 729, 0), ('\u{3a5}', 729, 0), ('\u{3a6}', 729, 0), ('\u{3a7}', 729, 0), ('\u{3a8}', 729, 0), ('\u{3a9}', 742, 0),
    ('\u{3b1}', 533, -37), ('\u{3b2}', 770, -208), ('\u{3b3}', 519, -210), ('\u{3b4}', 765, -14), ('\u{3b5}', 534, -12), ('\u{3b6}', 760, -208),
    ('\u{3b7}', 533, -208), ('\u{3b8}', 771, -17), ('\u{3b9}', 519, -39), ('\u{3ba}', 519, 0), ('\u{3bb}', 739, 0), ('\u{3bc}', 519, -208),
    ('\u{3bd}', 519, 0), ('\u{3be}', 760, -208), ('\u{3bf}', 533, -14), ('\u{3c0}', 519, 0), ('\u{3c1}', 534, -208), ('\u{3c2}', 533, -208),
    ('\u{3c3}', 519, -14), ('\u{3c4}', 519, -39), ('\u{3c5}', 519, -1), ('\u{3c6}', 547, -208), ('\u{3c7}', 533, -222), ('\u{3c8}', 519, -208),
    ('\u{3c9}', 519, -3), ('\u{2016}', 764, -236), ('\u{2022}', 547, 196), ('\u{2026}', 172, -14), ('\u{2032}', 729, 547), ('\u{2033}', 729, 547),
    ('\u{2034}', 729, 547), ('\u{2190}', 527, 119), ('\u{2192}', 527, 119), ('\u{21a6}', 527, 119), ('\u{2202}', 659, -12), ('\u{2207}', 729, 0),
    ('\u{2208}', 627, 0), ('\u{220f}', 719, -192), ('\u{2211}', 719, -192), ('\u{2212}', 369, 257), ('\u{2218}', 468, 161), ('\u{221a}', 827, -20),
    ('\u{221d}', 499, 97), ('\u{221e}', 499, 97), ('\u{222b}', 759, -182), ('\u{2248}', 508, 119), ('\u{2260}', 631, -5), ('\u{2264}', 580, 0),
    ('\u{2265}', 580, 0),
];

/// Vertical metrics of DejaVuMathTeXGyre.ttf: `hhea` ascent and descent,
/// `OS/2` x-height, `MATH` AxisHeight.
const MATH_FONT: FontMetrics = FontMetrics {
    ascent: 0.792,
    descent: 0.208,
    x_height: 0.519,
    axis_height: 0.275,
};
// END GENERATED: tables

fn lookup(table: &[(char, u16)], c: char) -> Option<u16> {
    table
        .binary_search_by_key(&c, |&(ch, _)| ch)
        .ok()
        .map(|i| table[i].1)
}

/// Pairs in thousandths of an em, sorted by character: left and right overhangs,
/// or the top and bottom of the ink.
type PairTable = &'static [(char, i16, i16)];

/// One font's tables: advances, overhangs and ink.
type Tables = (&'static [(char, u16)], PairTable, PairTable);

const UPRIGHT: Tables = (MATH_UPRIGHT, OVERHANG_UPRIGHT, INK_UPRIGHT);

/// The measured advance of `c` in `role`, and the overhang and ink tables of the
/// font it came from: italic and bold fall back to upright.
fn measured(role: FontRole, c: char) -> Option<(u16, PairTable, PairTable)> {
    let own = match role {
        FontRole::Text | FontRole::Mono => return None,
        FontRole::MathItalic => (MATH_ITALIC, OVERHANG_ITALIC, INK_ITALIC),
        FontRole::MathBold => (MATH_BOLD, OVERHANG_BOLD, INK_BOLD),
        FontRole::MathUpright | FontRole::MathSymbol => UPRIGHT,
    };
    [own, UPRIGHT]
        .into_iter()
        .find_map(|(advances, overhangs, inks)| Some((lookup(advances, c)?, overhangs, inks)))
}

/// The entry for `c` in `table`, in em.
fn pair(table: PairTable, c: char) -> Option<(f64, f64)> {
    let i = table.binary_search_by_key(&c, |&(ch, _, _)| ch).ok()?;
    Some((
        f64::from(table[i].1) / 1000.0,
        f64::from(table[i].2) / 1000.0,
    ))
}

/// Width in thousandths of an em of `c` in `role`.
fn role_width(role: FontRole, c: char) -> u32 {
    if role == FontRole::Mono {
        return 600;
    }
    let measured = measured(role, c).map(|(advance, _, _)| advance);
    u32::from(measured.or_else(|| lookup(TABLE, c)).unwrap_or(UNKNOWN))
}

impl Metrics for BuiltinMetrics {
    fn advance(&self, role: FontRole, text: &str) -> f64 {
        let total: u64 = text.chars().map(|c| u64::from(role_width(role, c))).sum();
        total as f64 / 1000.0
    }

    fn font(&self, role: FontRole) -> FontMetrics {
        match role {
            FontRole::Mono => FontMetrics {
                ascent: 0.80,
                descent: 0.20,
                x_height: 0.52,
                axis_height: 0.27,
            },
            FontRole::Text => FontMetrics {
                ascent: 0.75,
                descent: 0.22,
                x_height: 0.50,
                axis_height: 0.25,
            },
            _ => MATH_FONT,
        }
    }

    fn overhang(&self, role: FontRole, c: char) -> Overhang {
        match measured(role, c).and_then(|(_, table, _)| pair(table, c)) {
            Some((left, right)) => Overhang { left, right },
            None => Overhang::ZERO,
        }
    }

    /// Measured for the maths roles; the face's extents for the others, and for a
    /// character no maths font has.
    fn ink(&self, role: FontRole, c: char) -> Ink {
        match measured(role, c).and_then(|(_, _, table)| pair(table, c)) {
            Some((top, bottom)) => Ink {
                ascent: top,
                descent: -bottom,
            },
            None => {
                let f = self.font(role);
                Ink {
                    ascent: f.ascent,
                    descent: f.descent,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string_has_no_advance() {
        assert_eq!(BuiltinMetrics.advance(FontRole::Text, ""), 0.0);
    }

    #[test]
    fn a_long_string_does_not_overflow() {
        // 600 thousandths each, so the total passes `u32::MAX`.
        let long = "a".repeat(8_000_000);
        assert_eq!(BuiltinMetrics.advance(FontRole::Mono, &long), 4_800_000.0);
    }

    #[test]
    fn narrow_before_wide() {
        let m = BuiltinMetrics;
        assert!(m.advance(FontRole::Text, "ii") < m.advance(FontRole::Text, "mm"));
    }

    #[test]
    fn unknown_glyph_is_point_six_em() {
        assert_eq!(BuiltinMetrics.advance(FontRole::Text, "\u{4e2d}"), 0.6);
    }

    #[test]
    fn tables_are_strictly_sorted() {
        for table in [TABLE, MATH_ITALIC, MATH_UPRIGHT, MATH_BOLD] {
            for w in table.windows(2) {
                assert!(w[0].0 < w[1].0, "{:?} !< {:?}", w[0].0, w[1].0);
            }
        }
    }

    #[test]
    fn maths_roles_use_the_fonts_own_advances() {
        let m = BuiltinMetrics;
        assert_eq!(m.advance(FontRole::MathItalic, "q"), 0.64);
        assert_eq!(m.advance(FontRole::MathItalic, "f"), 0.37);
        assert_eq!(m.advance(FontRole::MathUpright, "q"), 0.64);
        assert_eq!(m.advance(FontRole::MathSymbol, "\u{2202}"), 0.616);
        assert_eq!(m.advance(FontRole::MathSymbol, "\u{2032}"), 0.303);
        assert_eq!(m.advance(FontRole::MathSymbol, "\u{02dc}"), 0.5);
        assert_eq!(m.font(FontRole::MathItalic), m.font(FontRole::MathSymbol));
        assert_eq!(m.font(FontRole::MathItalic).axis_height, 0.275);
    }

    #[test]
    fn a_role_falls_back_for_a_character_its_font_lacks() {
        let m = BuiltinMetrics;
        // Unmeasured everywhere: the unknown width.
        assert_eq!(m.advance(FontRole::MathItalic, "\u{4e2d}"), 0.6);
        // The italic face has no contour integral; the upright table does.
        assert_eq!(lookup(MATH_ITALIC, '\u{222e}'), None);
        assert_eq!(
            m.advance(FontRole::MathItalic, "\u{222e}"),
            m.advance(FontRole::MathSymbol, "\u{222e}")
        );
    }

    #[test]
    fn vocabulary_is_covered() {
        for c in "\u{2202}\u{2207}\u{221e}\u{221d}\u{2192}\u{2264}\u{2265}\u{2260}\u{d7}\u{22c6}\u{2218}\u{b7}\u{2032}\u{2211}\u{222b}\u{222e}\u{220f}\u{221a}\u{2212}\u{b1}\u{3b1}\u{3c9}\u{391}\u{3a9}~ "
            .chars()
        {
            assert!(lookup(TABLE, c).is_some(), "{c:?}");
            assert!(lookup(MATH_UPRIGHT, c).is_some(), "{c:?}");
        }
        for c in ' '..='~' {
            for table in [TABLE, MATH_ITALIC, MATH_UPRIGHT, MATH_BOLD] {
                assert!(lookup(table, c).is_some(), "{c:?}");
            }
        }
    }

    struct Bare;
    impl Metrics for Bare {
        fn advance(&self, _: FontRole, _: &str) -> f64 {
            0.5
        }
        fn font(&self, role: FontRole) -> FontMetrics {
            BuiltinMetrics.font(role)
        }
    }

    #[test]
    fn overhang_defaults_to_zero() {
        assert_eq!(Bare.overhang(FontRole::MathItalic, 'f'), Overhang::ZERO);
        assert!(Bare.math_constants().is_none());
    }

    #[test]
    fn ink_default_is_face() {
        let face = Bare.font(FontRole::MathItalic);
        assert_eq!(
            Bare.ink(FontRole::MathItalic, 'x'),
            Ink {
                ascent: face.ascent,
                descent: face.descent
            }
        );
    }

    #[test]
    fn ink_tables_sorted_and_cover_advances() {
        for (advances, inks) in [
            (MATH_ITALIC, INK_ITALIC),
            (MATH_UPRIGHT, INK_UPRIGHT),
            (MATH_BOLD, INK_BOLD),
        ] {
            for w in inks.windows(2) {
                assert!(w[0].0 < w[1].0, "{:?} !< {:?}", w[0].0, w[1].0);
            }
            let chars: alloc::vec::Vec<char> = advances.iter().map(|&(c, _)| c).collect();
            let inked: alloc::vec::Vec<char> = inks.iter().map(|&(c, _, _)| c).collect();
            assert_eq!(chars, inked);
            for &(c, top, bottom) in inks {
                assert!(top >= bottom, "{c:?}");
            }
        }
    }

    #[test]
    fn ink_is_dejavus() {
        let m = BuiltinMetrics;
        assert_eq!(
            m.ink(FontRole::MathItalic, 'x'),
            Ink {
                ascent: 0.519,
                descent: 0.0
            }
        );
        assert_eq!(
            m.ink(FontRole::MathItalic, 'q'),
            Ink {
                ascent: 0.534,
                descent: 0.208
            }
        );
        assert_eq!(
            m.ink(FontRole::MathUpright, '('),
            Ink {
                ascent: 0.726,
                descent: 0.176
            }
        );
        // The minus is wholly above the baseline.
        assert!(m.ink(FontRole::MathSymbol, '\u{2212}').descent < 0.0);
        // Unmeasured: the face.
        let face = m.font(FontRole::Text);
        assert_eq!(
            m.ink(FontRole::Text, 'x'),
            Ink {
                ascent: face.ascent,
                descent: face.descent
            }
        );
        assert_eq!(m.ink(FontRole::MathItalic, '\u{4e2d}').ascent, 0.792);
    }

    #[test]
    fn overhangs_are_dejavus() {
        let m = BuiltinMetrics;
        assert_eq!(
            m.overhang(FontRole::MathItalic, 'f'),
            Overhang {
                left: 0.062,
                right: 0.148
            }
        );
        assert_eq!(
            m.overhang(FontRole::MathItalic, 'J'),
            Overhang {
                left: 0.168,
                right: 0.046
            }
        );
        assert_eq!(m.overhang(FontRole::MathItalic, 'j').left, 0.183);
        assert_eq!(
            m.overhang(FontRole::MathUpright, 'f'),
            Overhang {
                left: 0.0,
                right: 0.06
            }
        );
        // Under 20 thousandths each side: not in the table.
        assert_eq!(m.overhang(FontRole::MathItalic, 'a'), Overhang::ZERO);
        // The roles without measured fonts, and a character no font has.
        assert_eq!(m.overhang(FontRole::Text, 'f'), Overhang::ZERO);
        assert_eq!(m.overhang(FontRole::Mono, 'f'), Overhang::ZERO);
        assert_eq!(m.overhang(FontRole::MathItalic, '\u{4e2d}'), Overhang::ZERO);
        // Italic has its own square root, so upright's overhang does not apply to it.
        assert_eq!(m.overhang(FontRole::MathItalic, '\u{221a}'), Overhang::ZERO);
        assert_eq!(
            m.overhang(FontRole::MathUpright, '\u{221a}'),
            Overhang {
                left: 0.0,
                right: 0.04
            }
        );
    }

    #[test]
    fn overhang_tables_are_strictly_sorted_and_at_least_twenty() {
        for table in [OVERHANG_ITALIC, OVERHANG_UPRIGHT, OVERHANG_BOLD] {
            for w in table.windows(2) {
                assert!(w[0].0 < w[1].0, "{:?} !< {:?}", w[0].0, w[1].0);
            }
            for &(c, left, right) in table {
                assert!(left >= 0 && right >= 0 && left.max(right) >= 20, "{c:?}");
            }
        }
    }

    #[test]
    fn builtin_constants_are_dejavus() {
        let c = MathConstants::BUILTIN;
        assert_eq!(c.script_scale, 0.8);
        assert_eq!(c.script_script_scale, 0.65);
        assert_eq!(c.sup_shift_up, 0.381);
        assert_eq!(c.frac_rule, 0.064);
        assert_eq!(c.display_operator_min_height, 1.333);
        assert_eq!(c.accent_base_height, 0.539);
        assert_eq!(c.prime_italic_gap, 0.05);
        assert_eq!(c.sup_bottom_max_with_sub, 0.335);
        assert_eq!(c.sup_baseline_drop_max, 0.277);
        assert_eq!(c.sub_baseline_drop_min, 0.138);
        // Ours, from the font: DejaVu Serif Italic's caret slope, 0.19, and headroom
        // for its `ˆ`, whose ink reaches 0.800 against the ascent's 0.792.
        assert_eq!(c.italic_slant, 0.19);
        assert_eq!(c.accent_headroom, 0.05);
    }

    #[test]
    fn builtin_constants_are_sane() {
        let c = MathConstants::BUILTIN;
        assert!(c.script_script_scale < c.script_scale && c.script_scale < 1.0);
        let c2 = c.clone();
        let MathConstants {
            script_scale,
            script_script_scale,
            sup_shift_up,
            sup_shift_up_cramped,
            sub_shift_down,
            sup_bottom_min,
            sub_top_max,
            sub_sup_gap_min,
            sup_bottom_max_with_sub,
            sup_baseline_drop_max,
            sub_baseline_drop_min,
            space_after_script,
            frac_rule,
            frac_num_shift_up,
            frac_num_display_shift_up,
            frac_den_shift_down,
            frac_den_display_shift_down,
            frac_num_gap_min,
            frac_num_display_gap_min,
            frac_den_gap_min,
            frac_den_display_gap_min,
            radical_rule,
            radical_gap,
            radical_display_gap,
            radical_extra_ascender,
            upper_limit_gap_min,
            upper_limit_baseline_rise_min,
            lower_limit_gap_min,
            lower_limit_baseline_drop_min,
            display_operator_min_height,
            accent_base_height,
            prime_shift_up,
            prime_scale,
            prime_italic_gap,
            text_operator_height,
            display_integral_height,
            text_integral_height,
            delimiter_pad,
            row_gap_min,
            row_baseline_min,
            stack_gap_min,
            stack_baseline_min,
            matrix_column_gap,
            italic_slant,
            accent_headroom,
        } = c2;
        // Exhaustive destructuring: a new field must be added here.
        for v in [
            script_scale,
            script_script_scale,
            sup_shift_up,
            sup_shift_up_cramped,
            sub_shift_down,
            sup_bottom_min,
            sub_top_max,
            sub_sup_gap_min,
            sup_bottom_max_with_sub,
            sup_baseline_drop_max,
            sub_baseline_drop_min,
            space_after_script,
            frac_rule,
            frac_num_shift_up,
            frac_num_display_shift_up,
            frac_den_shift_down,
            frac_den_display_shift_down,
            frac_num_gap_min,
            frac_num_display_gap_min,
            frac_den_gap_min,
            frac_den_display_gap_min,
            radical_rule,
            radical_gap,
            radical_display_gap,
            radical_extra_ascender,
            upper_limit_gap_min,
            upper_limit_baseline_rise_min,
            lower_limit_gap_min,
            lower_limit_baseline_drop_min,
            display_operator_min_height,
            accent_base_height,
            prime_shift_up,
            prime_scale,
            prime_italic_gap,
            text_operator_height,
            display_integral_height,
            text_integral_height,
            delimiter_pad,
            row_gap_min,
            row_baseline_min,
            stack_gap_min,
            stack_baseline_min,
            matrix_column_gap,
            italic_slant,
            accent_headroom,
        ] {
            assert!(v.is_finite() && v >= 0.0, "{v}");
        }
    }

    #[test]
    fn mono_is_fixed_pitch_and_bold_is_wider() {
        let m = BuiltinMetrics;
        assert_eq!(m.advance(FontRole::Mono, "iW"), 1.2);
        assert!(m.advance(FontRole::MathBold, "a") > m.advance(FontRole::MathUpright, "a"));
        assert!(m.math_constants().is_none());
    }
}
