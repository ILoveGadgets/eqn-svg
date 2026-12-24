//! The symbol table (notation rules, section 1 and section 6), and the table of
//! structural words.

use crate::ast::StackKind;

/// How a symbol is spaced and used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymClass {
    /// A letter or constant that takes no space around it, such as `alpha`.
    Ordinary,
    /// A prefix operator, such as `del`.
    Operator,
    /// A binary operator, spaced as TeX spaces `+`.
    Binary,
    /// A relation, spaced as TeX spaces `=`, and the point a display aligns on.
    Relation,
    /// A large operator, with its limits.
    BigOp(LargeOp),
    /// A mark that sits over or under its base.
    Accent,
}

/// The large operators: every symbol of class `BigOp`, and so every `Node::BigOp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LargeOp {
    /// `sum`.
    Sum,
    /// `prod`.
    Prod,
    /// `int`.
    Int,
    /// `oint`.
    Oint,
}

impl LargeOp {
    /// The canonical ASCII spelling.
    pub const fn name(self) -> &'static str {
        match self {
            LargeOp::Sum => "sum",
            LargeOp::Prod => "prod",
            LargeOp::Int => "int",
            LargeOp::Oint => "oint",
        }
    }

    /// The Unicode character that draws it.
    pub const fn glyph(self) -> char {
        match self {
            LargeOp::Sum => '∑',
            LargeOp::Prod => '∏',
            LargeOp::Int => '∫',
            LargeOp::Oint => '∮',
        }
    }

    /// The LaTeX command. Its limits follow in `_{}` and `^{}`.
    pub(crate) const fn latex(self) -> &'static str {
        match self {
            LargeOp::Sum => r"\sum",
            LargeOp::Prod => r"\prod",
            LargeOp::Int => r"\int",
            LargeOp::Oint => r"\oint",
        }
    }

    /// Whether its limits stand beneath and above in display, as for `∑` and `∏`,
    /// rather than beside, as for `∫` and `∮`.
    pub const fn limits_beneath(self) -> bool {
        matches!(self, LargeOp::Sum | LargeOp::Prod)
    }
}

/// A symbol: an index into the table. Compact and `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sym(u8);

struct Entry {
    name: &'static str,
    glyph: char,
    class: SymClass,
    /// Whether the glyph is accepted as a source spelling.
    unicode: bool,
    /// The LaTeX it maps to: a fixed command or character, never user text (outline
    /// §5.7). An accent's takes its base in braces after it.
    latex: &'static str,
}

use SymClass::{Accent, BigOp, Binary, Operator, Ordinary, Relation};

const fn e(
    name: &'static str,
    glyph: char,
    class: SymClass,
    unicode: bool,
    latex: &'static str,
) -> Entry {
    Entry {
        name,
        glyph,
        class,
        unicode,
        latex,
    }
}

const fn big(op: LargeOp) -> Entry {
    e(op.name(), op.glyph(), BigOp(op), true, op.latex())
}

static TABLE: &[Entry] = &[
    e("alpha", 'α', Ordinary, true, r"\alpha"),
    e("beta", 'β', Ordinary, true, r"\beta"),
    e("gamma", 'γ', Ordinary, true, r"\gamma"),
    e("delta", 'δ', Ordinary, true, r"\delta"),
    e("epsilon", 'ε', Ordinary, true, r"\varepsilon"),
    e("zeta", 'ζ', Ordinary, true, r"\zeta"),
    e("eta", 'η', Ordinary, true, r"\eta"),
    e("theta", 'θ', Ordinary, true, r"\theta"),
    e("iota", 'ι', Ordinary, true, r"\iota"),
    e("kappa", 'κ', Ordinary, true, r"\kappa"),
    e("lambda", 'λ', Ordinary, true, r"\lambda"),
    e("mu", 'μ', Ordinary, true, r"\mu"),
    e("nu", 'ν', Ordinary, true, r"\nu"),
    e("xi", 'ξ', Ordinary, true, r"\xi"),
    e("pi", 'π', Ordinary, true, r"\pi"),
    e("rho", 'ρ', Ordinary, true, r"\rho"),
    e("sigma", 'σ', Ordinary, true, r"\sigma"),
    e("tau", 'τ', Ordinary, true, r"\tau"),
    e("upsilon", 'υ', Ordinary, true, r"\upsilon"),
    e("phi", 'φ', Ordinary, true, r"\varphi"),
    e("chi", 'χ', Ordinary, true, r"\chi"),
    e("psi", 'ψ', Ordinary, true, r"\psi"),
    e("omega", 'ω', Ordinary, true, r"\omega"),
    e("Gamma", 'Γ', Ordinary, true, r"\Gamma"),
    e("Delta", 'Δ', Ordinary, true, r"\Delta"),
    e("Theta", 'Θ', Ordinary, true, r"\Theta"),
    e("Lambda", 'Λ', Ordinary, true, r"\Lambda"),
    e("Xi", 'Ξ', Ordinary, true, r"\Xi"),
    e("Pi", 'Π', Ordinary, true, r"\Pi"),
    e("Sigma", 'Σ', Ordinary, true, r"\Sigma"),
    e("Phi", 'Φ', Ordinary, true, r"\Phi"),
    e("Psi", 'Ψ', Ordinary, true, r"\Psi"),
    e("Omega", 'Ω', Ordinary, true, r"\Omega"),
    e("del", '∂', Operator, true, r"\partial"),
    e("nabla", '∇', Ordinary, true, r"\nabla"),
    e("oo", '∞', Ordinary, true, r"\infty"),
    e("...", '…', Ordinary, true, r"\ldots"),
    e("cdots", '⋯', Ordinary, true, r"\cdots"),
    e("ddots", '⋱', Ordinary, true, r"\ddots"),
    e("*", '·', Binary, true, r"\cdot"),
    e("@", '∘', Binary, true, r"\circ"),
    e("-", '−', Binary, true, r"-"),
    e("+", '+', Binary, true, r"+"),
    e("+-", '±', Binary, true, r"\pm"),
    e("xx", '×', Binary, true, r"\times"),
    e("star", '⋆', Ordinary, true, r"\star"),
    e("//", '/', Binary, false, r"/"),
    e("=", '=', Relation, true, r"="),
    e("<", '<', Relation, true, r"<"),
    e(">", '>', Relation, true, r">"),
    e("<=", '≤', Relation, true, r"\le"),
    e(">=", '≥', Relation, true, r"\ge"),
    e("!=", '≠', Relation, true, r"\ne"),
    e("->", '→', Relation, true, r"\to"),
    e("mapsto", '↦', Relation, true, r"\mapsto"),
    e("approx", '≈', Relation, true, r"\approx"),
    e("gets", '←', Relation, true, r"\gets"),
    e("prop", '∝', Relation, true, r"\propto"),
    e("in", '∈', Relation, true, r"\in"),
    e(":", ':', Relation, true, r":"),
    big(LargeOp::Sum),
    big(LargeOp::Prod),
    big(LargeOp::Int),
    big(LargeOp::Oint),
    e("sqrt", '√', Ordinary, true, r"\surd"),
    e("tilde", '\u{02dc}', Accent, false, r"\tilde"),
    e("dot", '\u{02d9}', Accent, false, r"\dot"),
    e("bar", '\u{00af}', Accent, false, r"\bar"),
    e("hat", '\u{02c6}', Accent, false, r"\hat"),
    e("vec", '→', Accent, false, r"\vec"),
];

/// Other spellings of table entries: words, and variant Unicode letters.
static ALIASES: &[(&str, &str)] = &[("to", "->")];
static CHAR_ALIASES: &[(char, &str)] = &[
    ('ϕ', "phi"),
    ('ϵ', "epsilon"),
    ('ϑ', "theta"),
    ('ϱ', "rho"),
    ('⋅', "*"),
];

fn index(name: &str) -> Option<Sym> {
    TABLE
        .iter()
        .position(|x| x.name == name)
        .map(|i| Sym(i as u8))
}

/// The symbol spelled `name` (a word or an operator), if there is one.
pub fn symbol(name: &str) -> Option<Sym> {
    let name = ALIASES.iter().find(|a| a.0 == name).map_or(name, |a| a.1);
    index(name)
}

/// The symbol written as the Unicode character `c`, if there is one.
pub fn symbol_char(c: char) -> Option<Sym> {
    if let Some(i) = TABLE.iter().position(|x| x.unicode && x.glyph == c) {
        return Some(Sym(i as u8));
    }
    CHAR_ALIASES
        .iter()
        .find(|a| a.0 == c)
        .and_then(|a| index(a.1))
}

/// Every spelling the lexer accepts for a table entry: each name, each Unicode form
/// and each alias. For tests that must cover the whole table.
#[doc(hidden)]
pub fn spellings() -> alloc::vec::Vec<alloc::string::String> {
    use alloc::string::ToString;
    let mut all = alloc::vec::Vec::new();
    for x in TABLE {
        all.push(x.name.to_string());
        if x.unicode {
            all.push(x.glyph.to_string());
        }
    }
    all.extend(ALIASES.iter().map(|a| a.0.to_string()));
    all.extend(CHAR_ALIASES.iter().map(|a| a.0.to_string()));
    all
}

/// What a structural word does: the words that the parser and the definitions
/// match by spelling. `highlight` reads the same table, so the two cannot drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Word {
    /// `col`, `row`, `pile`, `matrix` and `cases`, before `(`.
    Stack(StackKind),
    /// `abs` and `norm`, before `(`: a fence of this bar.
    Fence(char),
    /// `left`, which opens a span with the bracket after it.
    Left,
    /// `right`, which closes a span, or the item or row before it, with its bracket.
    Right,
    /// `frac`, before `(`: the one fraction inside, with no parentheses drawn.
    Frac,
    /// `sqrt`, which the lexer reads as a symbol.
    Root,
    /// `mark` and its synonym `lineup`.
    Mark,
    /// `bold` and `script`, which set the letter after them in a font, and `bold`,
    /// `italic` and `mono`, which set the quoted text after them in a face.
    Font,
    /// A name set upright, a function without being declared.
    Upright,
    /// `define`, `function` and `operator`, which open a statement of a defs text.
    Define,
    Function,
    Operator,
}

static WORDS: &[(&str, Word)] = &[
    ("col", Word::Stack(StackKind::Col)),
    ("row", Word::Stack(StackKind::Row)),
    ("pile", Word::Stack(StackKind::Pile)),
    ("matrix", Word::Stack(StackKind::Matrix)),
    ("cases", Word::Stack(StackKind::Cases)),
    ("left", Word::Left),
    ("right", Word::Right),
    ("abs", Word::Fence('|')),
    ("norm", Word::Fence('‖')),
    ("frac", Word::Frac),
    ("sqrt", Word::Root),
    ("mark", Word::Mark),
    ("lineup", Word::Mark),
    ("bold", Word::Font),
    ("italic", Word::Font),
    ("mono", Word::Font),
    ("script", Word::Font),
    ("sin", Word::Upright),
    ("cos", Word::Upright),
    ("tan", Word::Upright),
    ("cot", Word::Upright),
    ("sec", Word::Upright),
    ("csc", Word::Upright),
    ("log", Word::Upright),
    ("ln", Word::Upright),
    ("exp", Word::Upright),
    ("det", Word::Upright),
    ("define", Word::Define),
    ("function", Word::Function),
    ("operator", Word::Operator),
];

/// The structural word spelled `word`, if it is one.
pub(crate) fn structural(word: &str) -> Option<Word> {
    WORDS.iter().find(|w| w.0 == word).map(|w| w.1)
}

/// Every structural word: those the parser and the definitions match by spelling.
/// For tests that must cover the whole table.
#[doc(hidden)]
pub fn structural_words() -> impl Iterator<Item = &'static str> {
    WORDS.iter().map(|w| w.0)
}

/// Names set upright, each a function without being declared.
pub fn is_upright_fn(name: &str) -> bool {
    structural(name) == Some(Word::Upright)
}

/// The script capitals, in order. Eight of them sit outside the mathematical block.
const SCRIPT: &str = "𝒜ℬ𝒞𝒟ℰℱ𝒢ℋℐ𝒥𝒦ℒℳ𝒩𝒪𝒫𝒬ℛ𝒮𝒯𝒰𝒱𝒲𝒳𝒴𝒵";
const BOLD_CAPITALS: u32 = 0x1D400;
const BOLD_SMALL: u32 = 0x1D41A;
const BOLD_DIGITS: u32 = 0x1D7CE;

/// Whether `word` sets the letter after it in a font.
pub fn is_font_word(word: &str) -> bool {
    structural(word) == Some(Word::Font)
}

/// `c` in the font `word` names, if that font has it: `bold` has letters and digits,
/// and `script` capitals.
pub fn in_font(word: &str, c: char) -> Option<char> {
    let bold = |base: u32, first: char| char::from_u32(base + c as u32 - first as u32);
    match (word, c) {
        ("bold", 'A'..='Z') => bold(BOLD_CAPITALS, 'A'),
        ("bold", 'a'..='z') => bold(BOLD_SMALL, 'a'),
        ("bold", '0'..='9') => bold(BOLD_DIGITS, '0'),
        ("script", 'A'..='Z') => SCRIPT.chars().nth(c as usize - 'A' as usize),
        _ => None,
    }
}

/// The ASCII letter of `name`, if it is one letter in a font.
fn plain_letter(name: &str) -> Option<char> {
    let mut chars = name.chars();
    let (c, None) = (chars.next()?, chars.next()) else {
        return None;
    };
    let from = |base: u32, first: char| char::from_u32(first as u32 + c as u32 - base);
    match c as u32 {
        code if (BOLD_CAPITALS..BOLD_CAPITALS + 26).contains(&code) => from(BOLD_CAPITALS, 'A'),
        code if (BOLD_SMALL..BOLD_SMALL + 26).contains(&code) => from(BOLD_SMALL, 'a'),
        _ => {
            let at = SCRIPT.chars().position(|s| s == c)?;
            char::from_u32('A' as u32 + at as u32)
        }
    }
}

/// Run `f` on `name`, and on its plain letter if it has one.
pub fn any_spelling(name: &str, f: impl Fn(&str) -> bool) -> bool {
    f(name) || plain_letter(name).is_some_and(|c| f(c.encode_utf8(&mut [0; 4])))
}

impl Sym {
    /// Greek capitals are upright in the book, where every other letter is italic.
    pub fn is_upright_letter(self) -> bool {
        self.class() == Ordinary && matches!(self.glyph(), 'Γ'..='Ω')
    }
    /// The Unicode character that stands for the symbol.
    pub fn glyph(self) -> char {
        TABLE[self.0 as usize].glyph
    }
    /// How the symbol is spaced and used.
    pub fn class(self) -> SymClass {
        TABLE[self.0 as usize].class
    }
    /// The canonical ASCII spelling.
    pub fn name(self) -> &'static str {
        TABLE[self.0 as usize].name
    }
    /// The LaTeX it maps to, from the table's fixed column.
    pub(crate) fn latex(self) -> &'static str {
        TABLE[self.0 as usize].latex
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greek_complete() {
        let lower = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi pi rho sigma tau upsilon phi chi psi omega";
        let upper = "Gamma Delta Theta Lambda Xi Pi Sigma Phi Psi Omega";
        let glyphs: alloc::vec::Vec<char> = "αβγδεζηθικλμνξπρστυφχψωΓΔΘΛΞΠΣΦΨΩ".chars().collect();
        let names: alloc::vec::Vec<&str> = lower.split(' ').chain(upper.split(' ')).collect();
        assert_eq!(names.len(), glyphs.len());
        for (n, g) in names.iter().zip(glyphs) {
            let s = symbol(n).unwrap_or_else(|| panic!("missing {n}"));
            assert_eq!(s.glyph(), g, "{n}");
            assert_eq!(s.class(), SymClass::Ordinary);
            assert_eq!(symbol_char(g), Some(s));
        }
    }

    #[test]
    fn large_operators_are_the_bigop_class() {
        let ops = [LargeOp::Sum, LargeOp::Prod, LargeOp::Int, LargeOp::Oint];
        for op in ops {
            let s = symbol(op.name()).unwrap();
            assert_eq!((s.class(), s.glyph()), (BigOp(op), op.glyph()));
            assert_eq!(symbol_char(op.glyph()), Some(s));
        }
        let bigops = TABLE.iter().filter(|x| matches!(x.class, BigOp(_))).count();
        assert_eq!(bigops, ops.len());
    }

    #[test]
    fn document_table_covered() {
        for n in [
            "del", "nabla", "oo", "...", "cdots", ":", "//", "*", "@", "-", "+", "+-", "xx",
            "star", "=", "<", ">", "<=", ">=", "!=", "->", "to", "mapsto", "approx", "gets",
            "ddots", "prop", "in", "sum", "prod", "int", "oint", "sqrt", "tilde", "dot", "bar",
            "hat", "vec",
        ] {
            assert!(symbol(n).is_some(), "missing {n}");
        }
        for c in "∂∇∞…⋯·∘−±×⋆≤≥≠→↦∝∈∑∏∫∮√".chars() {
            assert!(symbol_char(c).is_some(), "missing {c}");
        }
        assert!(TABLE.len() < 256);
    }

    #[test]
    fn fonts_round_trip() {
        for (word, plain, styled) in [
            ("bold", 'J', '𝐉'),
            ("bold", 'z', '𝐳'),
            ("script", 'D', '𝒟'),
            ("script", 'L', 'ℒ'),
            ("script", 'E', 'ℰ'),
            ("script", 'Z', '𝒵'),
        ] {
            assert_eq!(in_font(word, plain), Some(styled));
            let name = alloc::string::ToString::to_string(&styled);
            assert!(any_spelling(&name, |n| n.chars().eq([plain])));
        }
        assert_eq!(in_font("bold", '0'), Some('𝟎'));
        assert_eq!(in_font("script", 'a'), None);
        assert_eq!(in_font("script", '1'), None);
        assert!(any_spelling("D", |n| n == "D"));
        assert!(!any_spelling("𝐂", |n| n == "D"));
        assert!(any_spelling("𝒫", |n| n == "P"));
        assert!(!any_spelling("q", |n| n == "P"));
    }

    #[test]
    fn unique_structural_words() {
        for (i, a) in WORDS.iter().enumerate() {
            assert!(WORDS[i + 1..].iter().all(|b| b.0 != a.0));
        }
    }

    #[test]
    fn unique_names() {
        for (i, a) in TABLE.iter().enumerate() {
            assert!(TABLE[i + 1..].iter().all(|b| b.name != a.name));
        }
    }

    /// Every glyph in the table has DejaVu's own measures, not the 0.6 em guess and
    /// the face's extents: a new symbol must be added to `tools/fonts/measure_fonts.py`
    /// and the tables regenerated.
    #[test]
    fn every_glyph_is_measured() {
        use figure_base::FontRole;
        use figure_base::metrics::{BuiltinMetrics, Metrics};
        let face = BuiltinMetrics.font(FontRole::MathSymbol);
        for x in TABLE {
            let ink = BuiltinMetrics.ink(FontRole::MathSymbol, x.glyph);
            assert!(
                (ink.ascent, ink.descent) != (face.ascent, face.descent),
                "{} {:?} is not measured",
                x.name,
                x.glyph
            );
        }
    }
}
