//! Layout: the tree as boxes, and the boxes as a `Scene` (stage A4).
//!
//! Each node lays out to an `HBox` whose items are relative to its own origin. A row,
//! the terms of a `Seq`, `Times`, `Infix`, `Unary`, `Apply` or `OpApply`, is flattened
//! into atoms and spaced by TeX's table, as TeX spaces a math list: so `r cos θ` is
//! spaced at the edges of `cos θ`, which is one node. Structures, from `Group` on,
//! are boxes within the row.
//!
//! The walk recurses, and the tree's height is bounded by `max_depth`, which the
//! parser holds to `Limits::DEPTH_CEILING`. The walk counts its own depth anyway.
//! Every item counts against `max_items` as it is made.

mod atoms;
mod bigop;
mod boxes;
mod fence;
mod frac;
mod rows;
mod scripts;
mod spacing;
mod stack;
pub mod templates;

pub(crate) use boxes::{Extent, HBox};
pub(crate) use spacing::{Atom, AtomClass};

use crate::ast::{Expr, Node, TextFace};
use crate::codes;
use crate::parse::Style;
use crate::symbols::Sym;
use crate::text::is_suffix;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use figure_base::{
    Code, Diagnostic, FontRole, Item, Limits, MathConstants, Metrics, Origin, Outcome, Output,
    Overhang, Scene, Span,
};

/// What [`Expr::layout`] needs besides the expression.
pub struct LayoutOptions<'a> {
    /// Decided by the caller, and independent of the parse style: the parse style
    /// fixes the rows, and this the sizes.
    pub style: Style,
    /// User units per em.
    pub font_size: f64,
    /// Where text measures come from; [`BuiltinMetrics`](crate::BuiltinMetrics) for the
    /// built-in font (DejaVu).
    pub metrics: &'a dyn Metrics,
    /// The bounds on the scene. `max_items` and `max_depth` apply to layout.
    pub limits: Limits,
}

/// A laid-out expression. The scene's baseline is `ascent`, its height
/// `ascent + descent` and its width `width`.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    /// The drawing, whose baseline is `ascent`.
    pub scene: Scene,
    /// The width, in the options' user units.
    pub width: f64,
    /// Above the baseline.
    pub ascent: f64,
    /// Below the baseline.
    pub descent: f64,
    /// The alignment point, when the expression has a written `mark` or `lineup`.
    pub mark_x: Option<f64>,
}

impl Expr {
    /// Lays the expression out as a [`Figure`]: a scene with its width, ascent and
    /// descent, so that a caller can sit it on a line of text. Sizes are in user units,
    /// `opts.font_size` to the em.
    ///
    /// # Errors
    ///
    /// `Err` holds one error. These may fire:
    ///
    /// - `eqn.bad-font-size`, when `font_size` is not a positive finite number;
    /// - `limit.items`, when the scene would hold more than `max_items` items;
    /// - `limit.depth`, when the tree is deeper than `max_depth`.
    ///
    /// `limit.steps` cannot fire: eqn-svg never reads `max_steps`.
    ///
    /// # Example
    ///
    /// ```
    /// use eqn_svg::{parse, BuiltinMetrics, Defs, LayoutOptions, Limits, Style};
    ///
    /// let limits = Limits::default();
    /// let expr = parse(&Defs::empty(), "a/b", Style::Display, &limits).unwrap().value;
    /// let opts = LayoutOptions {
    ///     style: Style::Display,
    ///     font_size: 16.0,
    ///     metrics: &BuiltinMetrics,
    ///     limits,
    /// };
    /// let figure = expr.layout(&opts).unwrap().value;
    /// assert!(figure.width > 0.0 && figure.ascent > 0.0);
    /// ```
    pub fn layout(&self, opts: &LayoutOptions) -> Outcome<Figure> {
        let size = opts.font_size;
        if !(size.is_finite() && size > 0.0) {
            return Err(vec![error(
                codes::BAD_FONT_SIZE,
                "the font size must be a positive number",
            )]);
        }
        let consts = checked(
            opts.metrics
                .math_constants()
                .unwrap_or(&MathConstants::BUILTIN),
        );
        let mut ctx = Ctx::new(opts.metrics, &consts, size, &opts.limits);
        let style = match opts.style {
            Style::Display => MathStyle::DISPLAY,
            Style::Inline => MathStyle::TEXT,
        };
        let figure = figure(&mut ctx, self, style);
        figure
            .map(|value| Output {
                value,
                warnings: Vec::new(),
            })
            .map_err(|d| vec![d])
    }
}

/// The caller's constants, with each field that is not a finite size taken from
/// `BUILTIN`. A script scale must lie in (0, 1], and scriptscript be no larger than
/// script: if either fails, both scales are `BUILTIN`'s. The prime scale must lie in
/// (0, 1] too, and the italic slant in [0, 1], a lean of at most 45°: otherwise each
/// is `BUILTIN`'s, so that a huge one is not reported as a font size too large.
fn checked(c: &MathConstants) -> MathConstants {
    let b = &MathConstants::BUILTIN;
    let pick = |v: f64, d: f64| if v.is_finite() && v >= 0.0 { v } else { d };
    macro_rules! each {
        ($($field:ident),* $(,)?) => {
            MathConstants { $($field: pick(c.$field, b.$field)),* }
        };
    }
    let mut out = each!(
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
    );
    let scale = |v: f64| v > 0.0 && v <= 1.0;
    if !(scale(out.script_scale)
        && scale(out.script_script_scale)
        && out.script_script_scale <= out.script_scale)
    {
        out.script_scale = b.script_scale;
        out.script_script_scale = b.script_script_scale;
    }
    if !scale(out.prime_scale) {
        out.prime_scale = b.prime_scale;
    }
    if out.italic_slant > 1.0 {
        out.italic_slant = b.italic_slant;
    }
    out
}

/// The expression's rows as a figure. The alignment point is the column's, inline the
/// x of the marked point.
fn figure(ctx: &mut Ctx, e: &Expr, style: MathStyle) -> Result<Figure, Diagnostic> {
    let (hbox, column) = rows::rows(ctx, &e.rows, style)?;
    let mark_x = column.filter(|_| e.has_mark());
    // The face's box, and the ink too where it reaches further.
    let HBox {
        width,
        ascent,
        descent,
        ink,
        mut items,
        ..
    } = hbox;
    let (ascent, descent) = (ascent.max(ink.ascent), descent.max(ink.descent));
    if ![width, ascent, descent, ascent + descent]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(error(
            codes::BAD_FONT_SIZE,
            "the font size is too large to lay out",
        ));
    }
    boxes::shift(&mut items, 0.0, ascent);
    let group = ctx.item(Item::Group {
        class: "eqn",
        items,
    })?;
    let scene = Scene {
        width,
        height: ascent + descent,
        baseline: ascent,
        items: vec![group],
    };
    Ok(Figure {
        scene,
        width,
        ascent,
        descent,
        mark_x,
    })
}

/// A row's box, and the x of each item of its `Seq`, or nothing for another node.
fn row_box(ctx: &mut Ctx, node: &Node, style: MathStyle) -> Result<(HBox, Vec<f64>), Diagnostic> {
    let Node::Seq(items) = node else {
        return Ok((self::node(ctx, node, style)?, Vec::new()));
    };
    let mut atoms = Vec::new();
    let mut firsts = Vec::with_capacity(items.len());
    for item in items {
        firsts.push(atoms.len());
        ctx.descend(|ctx| flatten(ctx, item, style, &mut atoms))?;
    }
    let (hbox, xs) = spacing::set_row(ctx, atoms, style);
    let starts = firsts
        .iter()
        .map(|&i| xs.get(i).copied().unwrap_or(hbox.width))
        .collect();
    Ok((hbox, starts))
}

/// TeX's four styles, each cramped or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Display,
    Text,
    Script,
    ScriptScript,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MathStyle {
    pub level: Level,
    /// Superscripts sit lower: under a fraction bar, in a subscript, under a root.
    pub cramped: bool,
}

impl MathStyle {
    pub const DISPLAY: MathStyle = MathStyle {
        level: Level::Display,
        cramped: false,
    };
    pub const TEXT: MathStyle = MathStyle {
        level: Level::Text,
        cramped: false,
    };

    /// The font size in this style, for a base size of `base`. Script sizes stop at
    /// scriptscript, however deep.
    pub fn size(&self, base: f64, consts: &MathConstants) -> f64 {
        match self.level {
            Level::Display | Level::Text => base,
            Level::Script => base * consts.script_scale,
            Level::ScriptScript => base * consts.script_script_scale,
        }
    }

    pub fn is_script(&self) -> bool {
        matches!(self.level, Level::Script | Level::ScriptScript)
    }

    pub fn is_display(&self) -> bool {
        self.level == Level::Display
    }

    fn smaller(level: Level) -> Level {
        match level {
            Level::Display | Level::Text => Level::Script,
            Level::Script | Level::ScriptScript => Level::ScriptScript,
        }
    }

    /// A superscript's style.
    pub fn sup(self) -> MathStyle {
        MathStyle {
            level: Self::smaller(self.level),
            cramped: self.cramped,
        }
    }

    /// A subscript's style.
    pub fn sub(self) -> MathStyle {
        MathStyle {
            level: Self::smaller(self.level),
            cramped: true,
        }
    }

    /// A numerator's style.
    pub fn num(self) -> MathStyle {
        let level = match self.level {
            Level::Display => Level::Text,
            level => Self::smaller(level),
        };
        MathStyle {
            level,
            cramped: self.cramped,
        }
    }

    /// A denominator's style.
    pub fn den(self) -> MathStyle {
        MathStyle {
            cramped: true,
            ..self.num()
        }
    }

    /// The same style, cramped, as under a root.
    pub fn cramp(self) -> MathStyle {
        MathStyle {
            cramped: true,
            ..self
        }
    }
}

/// What a layout carries down the tree.
pub(crate) struct Ctx<'a> {
    pub metrics: &'a dyn Metrics,
    pub consts: &'a MathConstants,
    /// The font size of display and text style, in user units.
    pub base_size: f64,
    pub limits: &'a Limits,
    /// Scene items made so far.
    pub items_used: u32,
    /// Ancestors of the node being laid out.
    depth: u32,
    max_depth: u32,
}

impl<'a> Ctx<'a> {
    pub fn new(
        metrics: &'a dyn Metrics,
        consts: &'a MathConstants,
        base_size: f64,
        limits: &'a Limits,
    ) -> Ctx<'a> {
        let max_depth = limits.max_depth.min(Limits::DEPTH_CEILING);
        Ctx {
            metrics,
            consts,
            base_size,
            limits,
            items_used: 0,
            depth: 0,
            max_depth,
        }
    }

    /// The font size in `style`, in user units.
    pub fn size(&self, style: MathStyle) -> f64 {
        style.size(self.base_size, self.consts)
    }

    /// A measure from the metrics, in em. A metrics implementation is the caller's,
    /// so what is not a finite size is taken as none.
    fn measure(v: f64) -> f64 {
        if v.is_finite() && v > 0.0 { v } else { 0.0 }
    }

    pub fn advance(&self, role: FontRole, text: &str) -> f64 {
        Self::measure(self.metrics.advance(role, text))
    }

    pub fn overhang(&self, role: FontRole, c: char) -> Overhang {
        let o = self.metrics.overhang(role, c);
        Overhang {
            left: Self::measure(o.left),
            right: Self::measure(o.right),
        }
    }

    /// The face's ascent and descent, in em.
    pub fn vertical(&self, role: FontRole) -> (f64, f64) {
        let f = self.metrics.font(role);
        (Self::measure(f.ascent), Self::measure(f.descent))
    }

    /// The ink of `c` in `role`, in em. Either side may be negative. A metrics
    /// implementation is the caller's, so a side that is not finite, or further from
    /// the baseline than any glyph reaches, is taken as the face's.
    pub fn ink(&self, role: FontRole, c: char) -> Extent {
        const REACH: f64 = 16.0;
        let ink = self.metrics.ink(role, c);
        let (ascent, descent) = self.vertical(role);
        let pick = |v: f64, face: f64| {
            if v.is_finite() && v.abs() <= REACH {
                v
            } else {
                face
            }
        };
        Extent {
            ascent: pick(ink.ascent, ascent),
            descent: pick(ink.descent, descent),
        }
    }

    /// The maths axis above the baseline in `style`, in user units.
    pub fn axis(&self, style: MathStyle) -> f64 {
        Self::measure(self.metrics.font(FontRole::MathSymbol).axis_height) * self.size(style)
    }

    /// Count `item` against `max_items`, and give it back.
    pub fn item(&mut self, item: Item) -> Result<Item, Diagnostic> {
        if self.items_used >= self.limits.max_items {
            let msg = format!(
                "the figure needs more than {} scene items",
                self.limits.max_items
            );
            return Err(error(codes::LIMIT_ITEMS, msg));
        }
        self.items_used += 1;
        Ok(item)
    }

    /// Run `f` one level further down the tree.
    pub fn descend<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, Diagnostic>,
    ) -> Result<T, Diagnostic> {
        if self.depth >= self.max_depth {
            let msg = format!("nested more than {} levels deep", self.max_depth);
            return Err(error(codes::LIMIT_DEPTH, msg));
        }
        self.depth += 1;
        let out = f(self);
        self.depth -= 1;
        out
    }
}

/// A layout error. The tree keeps no spans, so it is placed at the start.
fn error(code: Code, message: impl Into<alloc::string::String>) -> Diagnostic {
    Diagnostic::error(code, Origin(0), Span { start: 0, end: 0 }, message)
}

// `node` and `flatten` recurse, so each is a dispatcher with a small frame, and the
// work of each kind is in a function of its own. A debug build gives every arm's
// temporaries their own stack slots, and a frame of several KiB per level would not
// fit `DEPTH_CEILING` levels on a 2 MiB thread.

/// Lay out `n` in `style` as one box.
pub(crate) fn node(ctx: &mut Ctx, n: &Node, style: MathStyle) -> Result<HBox, Diagnostic> {
    match n {
        Node::Ident(name) => atoms::ident(ctx, name, style),
        Node::Number(text) => atoms::number(ctx, text, style),
        Node::Text(text) => atoms::text(ctx, text, style),
        Node::StyledText { face, text } => atoms::styled_text(ctx, *face, text, style),
        Node::Symbol(s) => atoms::symbol(ctx, *s, style),
        Node::Punct(c) => atoms::punct(ctx, *c, style),
        Node::Group { inner } => group(ctx, inner, style),
        Node::Seq(_)
        | Node::Times(_)
        | Node::Infix { .. }
        | Node::Unary { .. }
        | Node::Apply { .. }
        | Node::OpApply { .. }
        | Node::Factorial(_)
        | Node::Fence { .. }
        | Node::Delimited { .. }
        | Node::Stack { .. } => row(ctx, n, style),
        Node::Prime { base, count } => scripts::prime(ctx, base, *count, style),
        Node::Script { base, sub, sup } => {
            scripts::script(ctx, base, sub.as_deref(), sup.as_deref(), style)
        }
        Node::Frac { num, den } => frac::fraction(ctx, num, den, style),
        Node::Sqrt(inner) => frac::root(ctx, inner, style),
        Node::Accent { accent, base } => scripts::accent(ctx, *accent, base, style),
        Node::BigOp { op, lower, upper } => {
            bigop::bigop(ctx, *op, lower.as_deref(), upper.as_deref(), style)
        }
    }
}

/// A dropped group is a subformula, Ord as TeX's braces make it.
fn group(ctx: &mut Ctx, inner: &Node, style: MathStyle) -> Result<HBox, Diagnostic> {
    let mut b = ctx.descend(|ctx| node(ctx, inner, style))?;
    b.class = AtomClass::Ord;
    Ok(b)
}

/// A row, or a bracket, as one box.
fn row(ctx: &mut Ctx, n: &Node, style: MathStyle) -> Result<HBox, Diagnostic> {
    let mut atoms = Vec::new();
    flatten(ctx, n, style, &mut atoms)?;
    Ok(spacing::set_row(ctx, atoms, style).0)
}

/// Append the atoms of `n` to `out`: a row's terms one by one, a bracket's delimiters
/// and items, or its box once drawn, a stack in its brackets, and anything else as
/// one box.
pub(crate) fn flatten(
    ctx: &mut Ctx,
    n: &Node,
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    match n {
        Node::Seq(items) => each(ctx, items, style, out),
        Node::Times(items) => product(ctx, items, style, out),
        Node::Infix { op, left, right } => infix(ctx, *op, left, right, style, out),
        Node::Unary { op, arg } => unary(ctx, *op, arg, style, out),
        Node::Apply { func: a, args: b } | Node::OpApply { op: a, arg: b } => {
            each(ctx, [&**a, &**b], style, out)
        }
        Node::Factorial(base) => {
            ctx.descend(|ctx| flatten(ctx, base, style, out))?;
            out.push(Atom::plain(atoms::factorial(ctx, style)?));
            Ok(())
        }
        Node::Fence {
            open,
            close,
            items,
            seps,
        } => fence::atoms(ctx, *open, *close, items, seps, style, out),
        Node::Delimited { open, close, inner } => {
            let mut atoms = Vec::new();
            ctx.descend(|ctx| flatten(ctx, inner, style, &mut atoms))?;
            fence::delimit(ctx, *open, *close, atoms, style, out)
        }
        Node::Stack { kind, rows } => stack::atoms(ctx, *kind, rows, style, out),
        _ => boxed(ctx, n, style, out),
    }
}

/// The atoms of each of `items` in turn.
fn each<'n>(
    ctx: &mut Ctx,
    items: impl IntoIterator<Item = &'n Node>,
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    for item in items {
        ctx.descend(|ctx| flatten(ctx, item, style, out))?;
    }
    Ok(())
}

/// A product's terms, with quoted text spaced as the MathML writer gives it `&#xA0;`.
fn product(
    ctx: &mut Ctx,
    items: &[Node],
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    for (i, item) in items.iter().enumerate() {
        match item {
            Node::Text(s) => {
                let suffix = is_suffix(item);
                let hbox = ctx.descend(|ctx| atoms::text(ctx, s, style))?;
                out.push(Atom {
                    hbox,
                    word_before: i > 0 && !suffix,
                    word_after: items.get(i + 1).is_some_and(|next| !is_suffix(next)),
                    suffix,
                });
            }
            Node::StyledText { face, text } => {
                let suffix = is_suffix(item);
                let hbox = ctx.descend(|ctx| atoms::styled_text(ctx, *face, text, style))?;
                let spaced = *face != TextFace::Mono;
                out.push(Atom {
                    hbox,
                    word_before: spaced && i > 0 && !suffix,
                    word_after: spaced && items.get(i + 1).is_some_and(|next| !is_suffix(next)),
                    suffix,
                });
            }
            _ => ctx.descend(|ctx| flatten(ctx, item, style, out))?,
        }
    }
    Ok(())
}

fn infix(
    ctx: &mut Ctx,
    op: Sym,
    left: &Node,
    right: &Node,
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    ctx.descend(|ctx| flatten(ctx, left, style, out))?;
    // The solidus is set tight, as the book sets `p²/(2m)`. It is told by name
    // because the tree has no kind for it: the parser too picks `//` out of the
    // symbols by name (`peek_binary`), and makes it an `Infix` like `*` and `@`.
    let class = if op.name() == "//" {
        AtomClass::Ord
    } else {
        AtomClass::Bin
    };
    out.push(Atom::plain(atoms::operator(ctx, op, style, class)?));
    ctx.descend(|ctx| flatten(ctx, right, style, out))
}

/// A sign is Ord, so `−x` is tight.
fn unary(
    ctx: &mut Ctx,
    op: Sym,
    arg: &Node,
    style: MathStyle,
    out: &mut Vec<Atom>,
) -> Result<(), Diagnostic> {
    out.push(Atom::plain(atoms::operator(
        ctx,
        op,
        style,
        AtomClass::Ord,
    )?));
    ctx.descend(|ctx| flatten(ctx, arg, style, out))
}

fn boxed(ctx: &mut Ctx, n: &Node, style: MathStyle, out: &mut Vec<Atom>) -> Result<(), Diagnostic> {
    out.push(Atom::plain(node(ctx, n, style)?));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::boxed::Box;
    use alloc::string::String;
    use figure_base::BuiltinMetrics;

    #[test]
    fn styles_step_down_as_tex_does() {
        let d = MathStyle::DISPLAY;
        assert_eq!(d.sup().level, Level::Script);
        assert!(!d.sup().cramped);
        assert!(d.sub().cramped);
        assert_eq!(d.num(), MathStyle::TEXT);
        assert_eq!(
            d.den(),
            MathStyle {
                level: Level::Text,
                cramped: true
            }
        );
        assert_eq!(MathStyle::TEXT.num().level, Level::Script);
        let ss = d.sup().sup();
        assert_eq!(ss.level, Level::ScriptScript);
        assert_eq!(ss.sup(), ss);
        assert_eq!(ss.num(), ss);
        assert!(ss.den().cramped && ss.cramp().cramped);
        let c = &MathConstants::BUILTIN;
        assert_eq!(d.size(16.0, c), 16.0);
        assert_eq!(d.sup().size(16.0, c), 16.0 * c.script_scale);
        assert_eq!(ss.size(16.0, c), 16.0 * c.script_script_scale);
        assert!(d.is_display() && !d.is_script() && ss.is_script());
    }

    #[test]
    fn the_walk_has_its_own_depth_bound() {
        let limits = Limits::default();
        let metrics = BuiltinMetrics;
        let mut ctx = Ctx::new(&metrics, &MathConstants::BUILTIN, 16.0, &limits);
        ctx.depth = Limits::DEPTH_CEILING;
        let leaf = Node::Ident(String::from("x"));
        assert!(node(&mut ctx, &leaf, MathStyle::TEXT).is_ok());
        let group = Node::Group {
            inner: Box::new(leaf),
        };
        let e = node(&mut ctx, &group, MathStyle::TEXT).unwrap_err();
        assert_eq!(e.code.0, "limit.depth");
        assert_eq!(ctx.depth, Limits::DEPTH_CEILING);
    }
}
