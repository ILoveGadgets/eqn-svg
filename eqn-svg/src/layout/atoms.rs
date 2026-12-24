//! Atoms set as text: names, numbers, quoted text, symbols and punctuation.
//!
//! An atom is one `Item::Text`, anchored at its start. Its box is the advance plus
//! the ink that leaves it on each side, with the glyphs shifted right by the left
//! overhang: the italic rule of the font spike. The right overhang is also the box's
//! italic correction. Its face extents are the font's, and its ink the highest top and
//! lowest bottom of its characters' own.

use super::boxes::{Extent, HBox};
use super::spacing::AtomClass;
use super::{Ctx, MathStyle};
use crate::ast::TextFace;
use crate::font::{drawn, ident_role, number_role, symbol_role};
use crate::symbols::{Sym, SymClass, is_upright_fn};
use alloc::string::String;
use alloc::vec;
use figure_base::{Anchor, ColourRole, Diagnostic, FontRole, Item, Paint, Point};

/// `text` in `role` at the style's size, as an atom of class `class`.
pub(crate) fn glyphs(
    ctx: &mut Ctx,
    text: &str,
    role: FontRole,
    style: MathStyle,
    class: AtomClass,
) -> Result<HBox, Diagnostic> {
    let size = ctx.size(style);
    glyphs_at(ctx, text, role, size, class)
}

/// `text` in `role` at font size `size`, in user units.
pub(crate) fn glyphs_at(
    ctx: &mut Ctx,
    text: &str,
    role: FontRole,
    size: f64,
    class: AtomClass,
) -> Result<HBox, Diagnostic> {
    let advance = ctx.advance(role, text);
    let left = text
        .chars()
        .next()
        .map_or(0.0, |c| ctx.overhang(role, c).left);
    let right = text
        .chars()
        .next_back()
        .map_or(0.0, |c| ctx.overhang(role, c).right);
    let (ascent, descent) = ctx.vertical(role);
    let ink = text
        .chars()
        .map(|c| ctx.ink(role, c))
        .reduce(|a, b| Extent {
            ascent: a.ascent.max(b.ascent),
            descent: a.descent.max(b.descent),
        });
    let ink = ink.unwrap_or(Extent::ZERO);
    let ink = Extent {
        ascent: ink.ascent * size,
        descent: ink.descent * size,
    };
    let item = ctx.item(Item::Text {
        at: Point {
            x: left * size,
            y: 0.0,
        },
        text: String::from(text),
        role,
        size,
        anchor: Anchor::Start,
        paint: Paint::Role(ColourRole::Foreground),
    })?;
    Ok(HBox {
        width: (advance + left + right) * size,
        ascent: ascent * size,
        descent: descent * size,
        ink,
        body: ink,
        items: vec![item],
        class,
        italic: right * size,
    })
}

/// A name. Upright function names are operators, so `r cos θ` is spaced.
pub(crate) fn ident(ctx: &mut Ctx, name: &str, style: MathStyle) -> Result<HBox, Diagnostic> {
    let class = if is_upright_fn(name) {
        AtomClass::Op
    } else {
        AtomClass::Ord
    };
    glyphs(ctx, drawn(name), ident_role(name), style, class)
}

pub(crate) fn number(ctx: &mut Ctx, text: &str, style: MathStyle) -> Result<HBox, Diagnostic> {
    glyphs(ctx, drawn(text), number_role(text), style, AtomClass::Ord)
}

/// Quoted text, upright. The word spaces around it are the row's to give.
pub(crate) fn text(ctx: &mut Ctx, text: &str, style: MathStyle) -> Result<HBox, Diagnostic> {
    glyphs(ctx, text, FontRole::MathUpright, style, AtomClass::Ord)
}

/// A quoted text in a face: `mono` is typewriter, `italic` and `bold` the maths faces.
pub(crate) fn styled_text(
    ctx: &mut Ctx,
    face: TextFace,
    text: &str,
    style: MathStyle,
) -> Result<HBox, Diagnostic> {
    let role = match face {
        TextFace::Mono => FontRole::Mono,
        TextFace::Italic => FontRole::MathItalic,
        TextFace::Bold => FontRole::MathBold,
    };
    glyphs(ctx, text, role, style, AtomClass::Ord)
}

/// The class a symbol has where it stands as a term or a relation. A binary operator
/// standing alone is Ord, as TeX makes one with no operand. `∂` is Ord, so `∂₁F` is
/// tight, as the book sets it.
fn symbol_class(s: Sym) -> AtomClass {
    match s.class() {
        SymClass::Relation => AtomClass::Rel,
        SymClass::BigOp(_) => AtomClass::Op,
        SymClass::Ordinary | SymClass::Operator | SymClass::Binary | SymClass::Accent => {
            AtomClass::Ord
        }
    }
}

pub(crate) fn symbol(ctx: &mut Ctx, s: Sym, style: MathStyle) -> Result<HBox, Diagnostic> {
    let mut buf = [0; 4];
    glyphs(
        ctx,
        s.glyph().encode_utf8(&mut buf),
        symbol_role(s),
        style,
        symbol_class(s),
    )
}

/// A sign or operator between or before its operands, as an atom of class `class`.
pub(crate) fn operator(
    ctx: &mut Ctx,
    s: Sym,
    style: MathStyle,
    class: AtomClass,
) -> Result<HBox, Diagnostic> {
    let mut buf = [0; 4];
    glyphs(
        ctx,
        s.glyph().encode_utf8(&mut buf),
        symbol_role(s),
        style,
        class,
    )
}

/// The `!` of a factorial: a closing mark, as in TeX.
pub(crate) fn factorial(ctx: &mut Ctx, style: MathStyle) -> Result<HBox, Diagnostic> {
    glyphs(ctx, "!", FontRole::MathUpright, style, AtomClass::Close)
}

pub(crate) fn punct(ctx: &mut Ctx, c: char, style: MathStyle) -> Result<HBox, Diagnostic> {
    let mut buf = [0; 4];
    glyphs(
        ctx,
        c.encode_utf8(&mut buf),
        FontRole::MathUpright,
        style,
        AtomClass::Punct,
    )
}
