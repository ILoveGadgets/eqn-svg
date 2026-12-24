//! Spacing between the atoms of a row: TeX's inter-atom table (The TeXbook, chapter
//! 18, the table at rule 20), and the word space around quoted text (notation rules
//! §6, Decision 34).

use super::boxes::HBox;
use super::{Ctx, MathStyle};
use alloc::vec::Vec;
use figure_base::FontRole;

/// TeX's atom classes, by which a row is spaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AtomClass {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    /// Fractions. A drawn fence is not Inner: its sides are Open and Close.
    Inner,
}

/// One entry of the table.
#[derive(Clone, Copy)]
enum Gap {
    None,
    /// Thin, in every style.
    Thin,
    /// Thin, medium and thick, outside script styles only.
    ThinText,
    Medium,
    Thick,
}

const THIN: f64 = 3.0 / 18.0;
const MEDIUM: f64 = 4.0 / 18.0;
const THICK: f64 = 5.0 / 18.0;

/// Rows are the left atom and columns the right, in the order of `AtomClass`. The
/// impossible pairs, such as Bin then Rel, are `None`.
const TABLE: [[Gap; 8]; 8] = {
    use Gap::{Medium as M, None as N, Thick as K, Thin as T, ThinText as t};
    [
        // Ord Op Bin Rel Open Close Punct Inner
        [N, T, M, K, N, N, N, t], // Ord
        [T, T, N, K, N, N, N, t], // Op
        [M, M, N, N, M, N, N, M], // Bin
        [K, K, N, N, K, N, N, K], // Rel
        [N, N, N, N, N, N, N, N], // Open
        [N, T, M, K, N, N, N, t], // Close
        [t, t, N, t, t, t, t, t], // Punct
        [t, T, M, K, t, N, t, t], // Inner
    ]
};

fn index(class: AtomClass) -> usize {
    match class {
        AtomClass::Ord => 0,
        AtomClass::Op => 1,
        AtomClass::Bin => 2,
        AtomClass::Rel => 3,
        AtomClass::Open => 4,
        AtomClass::Close => 5,
        AtomClass::Punct => 6,
        AtomClass::Inner => 7,
    }
}

/// The space between atoms of class `left` and `right`, in em of the style's size.
pub(crate) fn space(left: AtomClass, right: AtomClass, style: MathStyle) -> f64 {
    let gap = TABLE
        .get(index(left))
        .and_then(|row| row.get(index(right)))
        .copied()
        .unwrap_or(Gap::None);
    match gap {
        Gap::None => 0.0,
        Gap::Thin => THIN,
        _ if style.is_script() => 0.0,
        Gap::ThinText => THIN,
        Gap::Medium => MEDIUM,
        Gap::Thick => THICK,
    }
}

/// A box in a row, with what quoted text in a product asks of its neighbours.
#[derive(Debug, Clone)]
pub(crate) struct Atom {
    pub hbox: HBox,
    /// A word space before this atom, in place of the table's.
    pub word_before: bool,
    /// A word space after it.
    pub word_after: bool,
    /// Quoted text that begins with a hyphen: nothing before it, whatever stands there.
    pub suffix: bool,
}

impl Atom {
    pub fn plain(hbox: HBox) -> Atom {
        Atom {
            hbox,
            word_before: false,
            word_after: false,
            suffix: false,
        }
    }
}

/// The space between two neighbouring atoms, in user units.
fn between(ctx: &Ctx, left: &Atom, right: &Atom, style: MathStyle) -> f64 {
    if right.suffix {
        0.0
    } else if left.word_after || right.word_before {
        ctx.advance(FontRole::MathUpright, " ") * ctx.size(style)
    } else {
        space(left.hbox.class, right.hbox.class, style) * ctx.size(style)
    }
}

/// TeX's rules 5 and 6: a Bin with no left operand is Ord, so a Bin first in its row,
/// or after a Bin, Op, Rel, Open or Punct, and a Bin before a Rel, Close or Punct.
fn unbin(atoms: &mut [Atom]) {
    use AtomClass::{Bin, Close, Op, Open, Ord, Punct, Rel};
    let mut prev: Option<AtomClass> = None;
    for i in 0..atoms.len() {
        let Some(atom) = atoms.get_mut(i) else { break };
        let class = atom.hbox.class;
        if class == Bin && matches!(prev, None | Some(Bin | Op | Rel | Open | Punct)) {
            atom.hbox.class = Ord;
        } else if matches!(class, Rel | Close | Punct)
            && prev == Some(Bin)
            && let Some(before) = i.checked_sub(1).and_then(|j| atoms.get_mut(j))
        {
            before.hbox.class = Ord;
        }
        prev = atoms.get(i).map(|a| a.hbox.class);
    }
}

/// Set `atoms` side by side, spaced, and give the x of each in the row. One atom is
/// its own box, class and italic correction included. A longer row is Ord.
pub(crate) fn set_row(ctx: &Ctx, mut atoms: Vec<Atom>, style: MathStyle) -> (HBox, Vec<f64>) {
    unbin(&mut atoms);
    let gaps: Vec<f64> = atoms
        .windows(2)
        .map(|w| between(ctx, &w[0], &w[1], style))
        .collect();
    let mut xs = Vec::with_capacity(atoms.len());
    if atoms.len() == 1 {
        xs.push(0.0);
        let only = atoms.into_iter().next().map(|a| a.hbox);
        return (only.unwrap_or_else(|| HBox::empty(AtomClass::Ord)), xs);
    }
    let mut row = HBox::empty(AtomClass::Ord);
    let mut x = 0.0;
    for (i, atom) in atoms.into_iter().enumerate() {
        if i > 0 {
            x += gaps.get(i - 1).copied().unwrap_or(0.0);
        }
        xs.push(x);
        let width = atom.hbox.width;
        row.place(atom.hbox, x, 0.0);
        x += width;
    }
    row.width = x;
    (row, xs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use AtomClass::*;

    #[test]
    fn the_table_spaces_as_tex_does() {
        let text = MathStyle::TEXT;
        let script = text.sup();
        assert_eq!(space(Ord, Rel, text), THICK);
        assert_eq!(space(Rel, Ord, text), THICK);
        assert_eq!(space(Ord, Bin, text), MEDIUM);
        assert_eq!(space(Ord, Op, text), THIN);
        assert_eq!(space(Op, Ord, text), THIN);
        assert_eq!(space(Ord, Ord, text), 0.0);
        assert_eq!(space(Punct, Ord, text), THIN);
        assert_eq!(space(Open, Ord, text), 0.0);
        // Medium and thick vanish in scripts, and the unconditional thin stays.
        assert_eq!(space(Ord, Rel, script), 0.0);
        assert_eq!(space(Ord, Bin, script), 0.0);
        assert_eq!(space(Punct, Ord, script), 0.0);
        assert_eq!(space(Ord, Op, script), THIN);
    }

    fn classes(row: &[AtomClass]) -> Vec<AtomClass> {
        let mut atoms: Vec<Atom> = row.iter().map(|&c| Atom::plain(HBox::empty(c))).collect();
        unbin(&mut atoms);
        atoms.iter().map(|a| a.hbox.class).collect()
    }

    #[test]
    fn a_bin_without_operands_is_ord() {
        // Rule 5: first, or after Bin, Op, Rel, Open or Punct.
        assert_eq!(classes(&[Bin, Ord]), [Ord, Ord]);
        for left in [Op, Rel, Open, Punct] {
            assert_eq!(
                classes(&[Ord, left, Bin, Ord]),
                [Ord, left, Ord, Ord],
                "{left:?}"
            );
        }
        assert_eq!(classes(&[Ord, Bin, Bin, Ord]), [Ord, Bin, Ord, Ord]);
        // Rule 6: before Rel, Close or Punct.
        for right in [Rel, Close, Punct] {
            assert_eq!(classes(&[Ord, Bin, right]), [Ord, Ord, right], "{right:?}");
        }
        // Between operands it stays.
        assert_eq!(classes(&[Ord, Bin, Ord]), [Ord, Bin, Ord]);
        assert_eq!(classes(&[Close, Bin, Open]), [Close, Bin, Open]);
        assert_eq!(classes(&[Inner, Bin, Op]), [Inner, Bin, Op]);
    }
}
