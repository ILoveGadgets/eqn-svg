# eqn-svg notation rules

Status: signed off by the owner, 1 November 2026, after a test against the hard constructs of SICM chapter 5, and tested since against the whole chapter. The owner accepted the recommendation on each open point below, as `docs/notes/eqn-signoff.html` (in the `sicm-eqn-corpus` repository) states them. Two of those change the code. No U+2062 between an undeclared name and `(` is done (Decision 28). An `operator` statement with `operator D` in `mechanics.defs` is done (Decision 29). The parser answers to this document, and the corpus check revises it from evidence. Each revision is in the Decisions list at the end.

Sources: `docs/notes/sicm-5.1-notes.md` (in `sicm-eqn-corpus`) §2 and §4, and `docs/specs/eqn-svg-project-outline.md` §2, §3 and §5. Where this document differs from them, this document wins, and it says so.

Every rule is judged on how the source reads raw (outline §2.1).

## How to read the examples

Each table gives the source on the left and the book's rendered form on the right, as Unicode. The third column says where the example comes from: a corpus case such as `5.12/i3`, an outline section, or a dash for an illustration of the rule that is not taken from the book.

The right-hand column shows the expression as set, not the output of `to_text`, which outline §3 defines separately. Two conventions stand in for what Unicode cannot show:

- **Built fractions** are written "A over B".
- **Scripts with no Unicode form** are written `C_H` or `p_(q′)`. Those parentheses mark the extent of the script and are not drawn.

## 1. Tokens

**Names.** A name is a run of ASCII letters. It is one token and is never split: `sinx` is not `sin x`, and `kx` is not `k x`.

- A single letter is an italic variable.
- A word in the symbol table is that symbol, a word with a meaning in §5, §6 or §7 has that meaning, and a word defined under §8 means what its definition says.
- Any other multi-letter name is an upright name, under outline §5.1. A warning is given only where the rule is genuinely ambiguous.

**Numbers.** A number is a run of digits, optionally followed by `.` and more digits (`r^(-2.3)`, case 5.242/i4). A digit and a letter need no space between them: `2m` is `2` then `m`.

**Symbols.** Greek letters take their AsciiMath names:

`alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi pi rho sigma tau upsilon phi chi psi omega`, and `Gamma Delta Theta Lambda Xi Pi Sigma Phi Psi Omega`.

Small Greek is italic, like any variable. Capital Greek is upright, as in the book: its MathML sets them as `mo` and its HTML outside the italics. `delta` is δ, `Delta` is Δ, and `del` is ∂, which is an operator. The names are AsciiMath's and they stay, though the three are easy to confuse.

All operator-like tokens are symbols. Each Unicode form in this table means exactly the same as its spelling, as does each Greek letter:

| Spelling | Unicode | Meaning |
| --- | --- | --- |
| `del` | `∂` | partial derivative |
| `nabla` | `∇` | |
| `oo` | `∞` | |
| `...` | `…` | ellipsis on the line |
| `cdots` | `⋯` | ellipsis at the height of `+` |
| `ddots` | `⋱` | diagonal ellipsis, an atom like `cdots` |
| `*` | `·` | the book's product dot |
| `@` | `∘` | composition |
| `-` | `−` | minus |
| `+` | | plus |
| `+-` | `±` | plus or minus, a sign like `+` and `-` |
| `xx` | `×` | the times sign: a cross product, or a dimension as in `n xx n` |
| `star` | `⋆` | a dual, as a script |
| `//` | | solidus: a fraction left on the line |
| `=`, `<`, `>` | | relations |
| `<=`, `>=`, `!=` | `≤`, `≥`, `≠` | relations |
| `->`, `to` | `→` | relation |
| `mapsto` | `↦` | relation, as in `tau mapsto (q(tau), t(tau))` |
| `approx` | `≈` | relation, as in `sin x approx x` |
| `gets` | `←` | relation, the mirror of `->`, as in `a gets a + b` |
| `prop` | `∝` | relation |
| `in` | `∈` | relation, as in `a in A`. Like any symbol word it is the symbol in a script too: `x_in` is x with the relation `∈` as a subscript, and the label is `x_"in"` |
| `:` | | relation, as in `T : A -> B`. It must not touch a brace |
| `sum`, `prod` | `∑`, `∏` | large operators |
| `int`, `oint` | `∫`, `∮` | integrals |
| `sqrt` | `√` | root |
| `'` | `′` | prime |
| `''`, `'''` | `″`, `‴` | double and triple prime. These are here for the Unicode forms: each `'` is one prime, so `''''` is four |
| `!` | | factorial, after its term as a prime is (§2) |
| `langle`, `rangle` | `⟨`, `⟩` | angle brackets, a pair as `(` and `)` are (§6) |
| `\|\|` | `‖` | norm fence |

The rest is punctuation: `( ) [ ] { } , ; . _ ^ / ' |`. Primes and the norm fence are in the table only for their Unicode forms. `!=` is read before `!`, so `n!=1` is n ≠ 1 and a factorial before `=` needs its space: `n! = 1`.

**Fonts.** `bold` and `script` set the next letter in that font: `bold J`, `script L`. `bold` also takes a digit (`bold 1`). `script` takes capitals only. They take exactly one letter: `bold xy` is an error (`eqn.bad-font`). A script after it sits outside, as for an accent: `bold J_n`. A letter keeps its role in any font, so `script D` and `bold D` are operators wherever `D` is declared with `operator`, and `function P` also covers `script P`. The book's `𝒟` is not its `D`: (5.36) has both. Inline HTML in the book shows no fonts, so there a letter's font is decided by what it means (Decision 3). Three faces take one quoted text: `mono "(make-rat"` is code, in the typewriter face, `italic "compilation of consequent"` is in the serif italic of the mathematics, and `bold "Theorem"` is bold. `bold` still takes a letter or digit as well, but `italic` and `mono` take only quoted text, since a letter is already italic and code is always text. Anything else after either is `eqn.bad-font`, as `mono x` is, and faces do not combine, so `mono italic "x"` is an error too. `mono` text gets no word space from the writers on either side, because code carries its own spaces inside the quotes, as in `mono "(make-rat " langle n rangle " " langle d rangle mono ")"`. Plain quoted text beside it keeps its own space on that side, and `italic` and `bold` text are spaced as plain quoted text is (§6). SICP sets a template's slot names in slanted typewriter. They are written `italic "…"`, in the serif italic, because legibility on screen outranks the print (Decision 38).

**The product dot.** `*` is `·` because a bare `.` must stay punctuation. Do not confuse it with `dot`, the accent: `a dot b` sets a dot over `b`.

**Primes.** `'` is a prime attached to the preceding atom. Repeated primes stack, up to 255 on one atom (`eqn.too-many-primes`): (5.222) has four. Write a prime before a script on the same base: `q'^i`, `p'_x`. A prime straight after a script is an error (`eqn.prime-after-script`), because the eye cannot tell whose prime it is: see §4.

**Upright text.** `"…"` is upright text, spaces included. It serves for labels (`C_"H"`) and for words inside equations (`"and"`). Unclosed text is an error, and so is a newline inside it (`eqn.newline-in-text`), so that `to_text` keeps to one line per row. Quoted text must not contain `{:` or `:}`, whatever the fence around the expression (`eqn.reserved-sequence`). No token in this notation contains either (outline §2.1), and a `:` may not touch a brace, for the same reason.

**Brackets.** `(`, `[` and `{` are visible, and each must be closed by its partner. Braces in an expression are always visible; they are syntax only as the body of a `define` (§8). There are no invisible brackets. Only parentheses can be dropped (§3). A bracket holds at least one item, and each separator has an item after it, so `()`, `(,a)` and `(a,)` are errors.

**Trailing punctuation.** A trailing `.`, `,` or `;` belongs to the expression and is set with it, as in the book ((5.96), (5.248)). In a display it ends a row. A `.` anywhere else is an error, and `,` and `;` go on to the next item. This holds at the top level too, so a comma may stand between two equations in the middle of a row, and quoted text may stand with it, as in (5.312): `e = sqrt(…), p = L^2/(m mu) "and" theta = phi_0 - phi(r) - pi/2.` is one row with three equations. The first relation is the one a display aligns on.

**Spaces.** Spaces are not significant. They separate tokens and do nothing else, so they never choose between application and multiplication, never change precedence, and the indentation of a row means nothing. `F (x)` is `F(x)`. The one effect they have is the one any separator has: `p v` is two names and `pv` is one, so the book's `pv` is written `p v`, and its `DC_H` is written `D C_"H"`. Tokens of two or three characters are recognised by adjacency, as part of tokenisation: `<=`, `->`, `+-`, `//`, `...`, and `||`, so `| |` is two bars and `+ -` is two signs. Primes need none: each `'` is a prime.

**Differentials.** The book sets `dq` as an italic d beside q. The rules have no differential token: `d q` is a product of two letters, which is the book's picture and its MathML. A package may spell it shorter with `define dq { d q }`, since expansion replaces tokens, so `dq'^i` would read `d q'^i`, with the script on `q`. `corpus/sicm/mechanics.defs` no longer does: cold readers had to open the defs for `dq` and `dE`, and the defs format has no comments to explain them, so the book's sources write `d q^i`, `d E'` and so on, with the same output. After `/` a differential needs its parentheses: `(d r)/(r sqrt(x))`. The word `d` is declared a function there, so that `d(p'_i q'^i)` (5.138) is application.

| Source | Book | From |
| --- | --- | --- |
| `L` | L | 5.0/i1 |
| `phi` | φ | 5.11/i1 |
| `q'` | q′ | 5.12/i21 |
| `C_"H"` | C_H | 5.12/i4 |
| `H' = H @ C_"H" + K` | H′ = H ∘ C_H + K | 5.12 |
| `v = del_1 F(t, q') v'.` | v = ∂₁F(t, q′)v′. | 5.9 |
| `F prop r^(1 - n),` | F ∝ r¹⁻ⁿ, | 5.240 |
| `∂_1 F(t, q′)` | ∂₁F(t, q′) | 5.9 |

## 2. Precedence

Tightest first. Application over composition over `·` over multiplication over addition is fixed by outline §2.2. The position of `/` and of relations is decided here.

| Level | Forms |
| --- | --- |
| 1 | atoms, primes, `_` and `^`, function application `F(…)`, curried `K(a)(b)`, and the factorial `!`, which applies to the whole level-1 term before it: `(n - 1)!`, `n_k!`, `F(x)!` |
| 2 | operator application: `del_1 F`, `D_s H` acts on the next term, and an argument list then applies the result (§5). An upright function name without parentheses (§5) sits here too: `cos theta` |
| 3 | `/` and `//` |
| 4 | `@` composition |
| 5 | `*`, the product dot, and `xx` |
| 6 | juxtaposition |
| 7 | unary and binary `+ - +-` |
| 8 | relations `= < > <= >= -> mapsto approx gets prop in :` |
| 9 | `,` and `;` |

`!=`, `in`, `mapsto` and `to` are relations at level 8. `to` is another spelling of `->`.

An atom is a name, number, symbol, quoted text, bracketed group or structural form (§6). An accent belongs to its atom. Level 1 reads left to right, so `F(x)^2` scripts the whole application.

The binary operators at levels 3, 4, 5 and 7 group to the left. Relations form a flat chain. `star` has no level: it is an atom, because the book sets it only as a script. `...` and `cdots` are atoms too, so each stands as an operand like a letter: `script L_(1, 2) @ cdots @ script L_(0, 1)` (5.330), `(q^0, ..., q^n)` (5.291).

A sign after a comma, an opening bracket or a relation is unary, as in `(1, +del_2 H(s), -del_1 H(s))` (5.36) and `p' = -del_2 F_1(t, q, q')` (5.94). A sign cannot follow a binary operator of levels 3 to 5: `a * -b` is an error, and `a * (-b)` is the spelling. The book never needs it.

| Source | Book | Reads as | From |
| --- | --- | --- | --- |
| `del_1 F @ C_"H"` | ∂₁F ∘ C_H | (∂₁F) ∘ C_H | outline §2.2 |
| `D_s H @ C_"H" = D C_"H" * D_s H'` | D_sH ∘ C_H = DC_H · D_sH′ | operators first, then `@`, then `*` | outline §2.2 |
| `a * b c` | a · b c | (a · b) c | — |
| `a + b c` | a + b c | a + (b c) | — |
| `1/2 m v^2` | ½mv² | (½) m v² | 5.12/i2 |
| `alpha/2 x^2 cot theta` | α over 2, then x² cot θ | (α/2) x² cot θ | 5.109 |
| `D I(t) 1/sqrt(2 I(t) alpha) sin theta(t)` | DI(t), then 1 over √(2I(t)α), then sin θ(t) | (DI)(t) beside a fraction beside sin θ(t) | 5.64 |
| `-del_1 H(t, q, p)` | −∂₁H(t, q, p) | −(∂₁H(…)) | 5.13 |
| `p v = p' (del_1 F(t, q'))^(-1) del_1 F(t, q') v' = p' v',` | pv = p′(∂₁F(t, q′))⁻¹∂₁F(t, q′)v′ = p′v′, | flat chain | 5.10 |

Since `/` binds tighter than juxtaposition, it takes only the adjacent terms. `n(n+1)/2` sets n beside "n+1 over 2", and n(n+1) over 2 is written `(n(n+1))/2`. The book needs this reading: `alpha/2 x^2 cot theta` (5.107) and `1/2 k x^2` (5.22) are fractions beside a term, and a numerator of several terms always has its parentheses in the source, as `(alpha I)/m (cos theta)^2` (5.30).

An upright function is at level 2, so `/` takes it, with its argument, only when it stands next to the `/`: `a/sin c` has sin c as its denominator, and `sin x/2` is (sin x)/2. After any other term `/` is done, and the function that follows is the next term: `p'_phi/r' sin phi'` (5.215) is p′_φ over r′, beside sin φ′.

An upright function without parentheses takes one level-1 term and no more, so an operator after it starts a new term. `p_theta/l sin theta D y_s(t)` (5.255) has three terms: p_θ over l, then sin θ, then (D y_s)(t). So does `m l sin theta D y_s(t)` (5.257), after its letters.

**The solidus.** `/` builds a fraction and `//` does not: `a//b` sets a, a slash and b on the line, with any parentheses showing. The book uses both, often for the same kind of thing: `D x = p_x//m` (5.23) and `D x = p_x/m` (5.196). In a root, an argument list and inline it is usually the solidus: `sqrt(k//m)` (5.26), `L(t, q_e, v_e//v_t)` (5.261), `(D q^i @ tau)//(D q^n @ tau)` (5.295). `//` takes the adjacent terms, as `/` does. So `m_1 a//(m_1 + m_2)` is m₁ beside a/(…) in the tree. Its value and picture are those of m₁a/(…), and `(m_1 a)//(…)` would draw parentheses the book does not.

`/` in a script still builds a fraction, smaller: `(…)^(-1/2)` is minus a built one half, as the book sets it in (5.305). `//` is the solidus there too. Which to use follows the book's picture, not where the expression stands.

## 3. Parentheses

**Parentheses are dropped around a script operand and around a fraction operand, and kept around the base of a script.**

This corrects the loose wording of outline §2.2, which speaks of the sole operand of `/`, `^` or `_`. The corpus settles it: the book's (v′)² keeps its parentheses.

The pair is dropped only when it is the whole operand. Only `(` is dropped, never `[` or `{`, and only the outer pair goes. Parentheses that belong to an application, as in `F(x)/2`, are not grouping and stay. `//` never drops parentheses: `a//(b + c)` draws them.

| Source | Book | From |
| --- | --- | --- |
| `(x+1)^2` | (x+1)² | — |
| `1/2 m (v')^2` | ½m(v′)² | 5.12/i3 |
| `(del_1 F(t, q'))^(-1)` | (∂₁F(t, q′))⁻¹ | 5.5 |
| `x^(2n)` | x²ⁿ | outline §3 |
| `R_(q^i, p_i)` | R_(qⁱ,pᵢ) | 5.91 |
| `(a+b)/(c+d)` | a+b over c+d | outline §2 |
| `(1/2 p_r^2)/m` | ½pᵣ² over m | 5.11/u1 |
| `eta^2/(2 R_0)` | η² over 2R₀ | 5.224 |
| `(-p + a P)^2/(2 m_1)` | (−p+aP)² over 2m₁ | 5.186 |

The drop applies to the expression as set. `to_text` is linear, so it keeps grouping parentheses wherever removing them would change the reading (outline §3): `(a+b)/(c+d)` stays exactly that.

## 4. Scripts

`_` and `^` take one atom, or a parenthesised group. A symbol or quoted text counts as an atom. `_` and `^` may follow in either order and attach to the same base, which may carry primes. Nested scripts need a group.

A prime on a script's operand goes in the group: `x_(q')`. A prime on the base comes before the script: `x'_q`. `x_q'` and `x_(a)'` are errors (`eqn.prime-after-script`), because a reader typing from the picture will write `p_x'` for p′ₓ, as in LaTeX, and `f_p'` could as well mean a primed script. An error teaches the spelling, where either reading would be silently wrong for some reader.

`^` and `_` may take a lone operator symbol, meaning any symbol with a level in §2, as a label, but then the script stops: `x^-` is allowed, and `x^-1` and `x^= 2` are errors (`eqn.bad-script`). The first would otherwise read as x to the minus, times 1. Write `x^(-1)`.

| Source | Book | From |
| --- | --- | --- |
| `x_i^2` | xᵢ² | outline §2 |
| `q'^i` | q′ⁱ | 5.92 |
| `p'_x` | p′ₓ | 5.45 |
| `s^star` | s^⋆ | 5.48/i1 |
| `F_1(t, x, y)` | F₁(t, x, y) | 5.112 |
| `f_(p')(t, q, q')` | f_(p′)(t, q, q′) | 5.127 |
| `f'_(q'_i)(t, q, p')` | f′ with subscript q′ᵢ, applied | 5.137 |
| `p'_r^2/(2m)` | p′ᵣ² over 2m | 5.212 |
| `F_2^e(tau; q, t; p', p'_t)` | F₂ᵉ(τ; q, t; p′, p′ₜ) | 5.315 |
| `C_"H"` | C_H | 5.12/i4 |

## 5. Functions and operators

**Application.** A name declared with `function` (§8), followed by `(`, is application. Greek names may be declared. This holds:

- after primes, subscripts and accents: `L'(…)`, `F_1(…)`, `tilde J(…)` (5.47);
- after a superscript that is not a bare number, which is a label: `Q^i(zeta_1)` (5.71), `F_2^e(…)` (5.315). A bare number is a power, so `(m mu)/L^2 (1 - e)` (5.310) is multiplication. So is any `^` after an argument list: `F(x)^a (y)`;
- with `[` in place of `(`, for a path: `Gamma[q_e, t]`, `S_e[q_e, t](tau_1, tau_2)` (5.260);
- for a further `(`, which is curried application: `K(Omega)(…)`.

Two other things are functions without being declared. What an operator gives takes one argument list (below). A Poisson bracket takes one too: `{f, g}(s)` (5.75).

Anything else is multiplication. Mostly this changes only the MathML (U+2061 against U+2062). Open point 1 lists where a declaration changes more, and what the rule still gets wrong.

A name that is not declared (a Latin or Greek letter, also in `bold` or `script`), followed by `(` and not application, writes neither mark in MathML: not U+2061 and not U+2062, because the tree cannot know which the author meant (Decision 28). This holds for a name with primes, scripts and accents: `p (a + b)`, `p' (a + b)`, `p_x (a + b)`, `Omega (x)`. Two names (`p q`), a number (`2 (a + b)`), a group (`(a) (b)`) and a name before `[` still write U+2062. So does a name before a group with a script of its own, `p (a)^2`, `p (a)_2`, `p (a)'`, because such a group is a term and no argument list. The script that counts is the name's, so `p^2 (a)` writes neither. Text output does not change.

The book needs this rule, because both of these occur and nothing in the syntax separates them, with `F` declared and `p` not:

| Source | Book | Reads as | From |
| --- | --- | --- | --- |
| `F(t, q')` | F(t, q′) | application | 5.2 |
| `L'(t, q', v')` | L′(t, q′, v′) | application, after a prime | 5.2 |
| `C_"H"(t, q', p')` | C_H(t, q′, p′) | application, after a subscript | 5.6 |
| `p' (del_1 F(t, q'))^(-1)` | p′(∂₁F(t, q′))⁻¹ | multiplication | 5.5 |
| `K(Omega)(t; x', y', z'; p'_x, p'_y, p'_z)` | K(Ω)(t; x′, y′, z′; p′ₓ, p′_y, p′_z) | curried application | 5.45 |
| `R(Omega)(t, q')` | R(Ω)(t, q′) | curried application | 5.43 |
| `tilde J([a, b, c])` | J̃([a, b, c]) | application, after an accent | 5.47 |
| `{f, g}(s)` | {f, g}(s) | application of a Poisson bracket | 5.75 |
| `(D q^i @ tau)(D tau)` | (Dqⁱ ∘ τ)(Dτ) | multiplication | 5.295 |

**Operators.** `del` is an operator, built in by its symbol class. Any other operator is declared with `operator` (§8), as `corpus/sicm/mechanics.defs` does for `D`. An operator keeps its role in any font, so `script D` and `bold D` are operators when `D` is declared. Each takes any `_` and `^` of its own. An operator acts on the next term: a name, an accented atom such as `tilde J` in `D tilde J` (5.48), or a group, with its primes and scripts, up to but not including an argument list. So `del_1 (del_2 F_1)_j` (5.113) is ∂₁ of the whole (∂₂F₁)ⱼ, script included. If that term is another operator, they nest to the right: `del_2 del_1 F_1` (5.116/i1) is ∂₂ of ∂₁F₁. An operator with no term after it stands alone.

What an operator gives is a function, so an argument list straight after the term applies it: `del_1 F(t, q')` is (∂₁F)(t, q′), and `D(f @ C_"H")(s')` is (D(f ∘ C_H))(s′). This holds for an operator, and the name it acts on need not be declared, since `D q(t)` means (Dq)(t). So `D y_s(t)` (5.255) is (D y_s)(t), the derivative of y_s evaluated at t, never D of the value y_s(t). `[` counts only after a declared name. Only one list is taken: a further `(` after that list is a product, as in `del_2 L(t, q_e, v_e//v_t)(v_e//v_t)` (5.265), which is (∂₂L)(t, q_e, v_e/v_t) times (v_e/v_t), and `D theta(t) (2 cos^2 theta(t) - 1)` (5.65). A term with a power takes no list, as for a name: `D V^2 (R_0)` is a product. A superscript label is no power, so its term keeps the list: `D q_r^i(x)` (5.300) and `D p_i^r(x)` (5.301) are (D q_r^i)(x) and (D p_i^r)(x). A bare number is a power, and anything else after `^` is a label. A power on the operator is the operator's own script, and is no such term: `D^2 V(R_0)` (5.225) is (D²V)(R₀).

**A group followed by a list.** A group, with or without scripts, is no head, so a `(` after it is a product in the markup, however it reads. `(del_1 F_2^e)_n(tau; q, t; p', p'_t)` (5.316) draws the group, its script, then the list, and `(T^(script T)(g))(a)` (5.330/i22) draws the two groups side by side. Both are what the book draws. That they are applications is the reader's reading, by meaning: MathML writes U+2062 between them (open point 1).

A script after the list belongs to the whole application: `del_1 F(t)^2` is the square of (∂₁F)(t), drawn with no outer parentheses. The book's (∂₁F(t, q′))⁻¹ keeps its drawn parentheses in the source. The third line of (5.7) has the exponent on (t, q′) alone, which is a slip, and the case carries a note.

| Source | Book | From |
| --- | --- | --- |
| `del_0 F = 0` | ∂₀F = 0 | 5.8/i7 |
| `del_2 L'(t, q', v')` | ∂₂L′(t, q′, v′) | 5.3 |
| `D_s H(t, q, p)` | D_sH(t, q, p) | 5.13 |
| `D(C_"H" @ sigma')` | D(C_H ∘ σ′) | 5.16 |
| `D^2 V(R_0)` | D²V(R₀) | 5.226 |
| `del_1 del_0 F_1` | ∂₁∂₀F₁ | 5.113 |
| `(del_1 (del_2 F_1)_j)_i` | (∂₁(∂₂F₁)ⱼ)ᵢ | 5.113 |
| `D_s H @ C_"H" = D C_"H" * D_s H'.` | D_sH ∘ C_H = DC_H · D_sH′. | 5.20 |
| `del_(2,0) L'_e(tau; q_e, t; v_e, v_t)` | ∂_(2,0)L′ₑ(τ; qₑ, t; vₑ, vₜ) | 5.264 |
| `script D f(s)` | 𝒟f(s) | 5.75 |
| `bold D bold C_"H"(s')` | 𝐃𝐂_H(s′) | 5.59 |

**Upright function names.** `sin cos tan cot sec csc log ln exp det` are set upright. Each is a function without being declared. Followed by `(`, it is application as for any function, and the parentheses are kept. Otherwise it applies by juxtaposition to the next level-1 term, argument list included: `cos F(x)` is cos of F(x). An operator differs, and stops before the list: `D F(x)` is (DF)(x). An upright function may take a script of its own.

| Source | Book | From |
| --- | --- | --- |
| `r cos theta` | r cos θ | 5.171 |
| `x' cos(Omega t)` | x′ cos(Ωt) | 5.44 |
| `2 cos^2 theta(t) - 1` | 2 cos²θ(t) − 1 | 5.65 |
| `det(D hat C_t)` | det(DĈ_t) | 5.68 |

**A fraction with no drawn parentheses.** `frac(…)` holds one fraction built with `/` and draws no parentheses: they are syntax, as for `abs(x)`. It is an atom, so an upright function or an operator takes it as its next term, and `sin frac(x/3)` is sin of x over 3, where `sin x/3` is (sin x)/3 and `sin(x/3)` draws its parentheses. Trigonometry writes both forms, so both are offered. The top of the contents must be `/`: `frac(a/b/c)` is (a/b)/c and is allowed, but `frac(a + b)`, `frac(x//3)` and `frac(a/b, c)` are `eqn.bad-frac`, at the word. A prime, script or `!` straight after it is `eqn.bad-frac` too, because `frac(x/3)^2` would look like x over 3²: write `(x/3)^2`. `frac()` is `eqn.missing-operand`, as `abs()` is. With `function frac` declared, `frac(x)` is a call, as for `left` and `right`.

| Source | Book | From |
| --- | --- | --- |
| `sin x = 3 sin frac(x/3) - 4 sin^3 frac(x/3)` | sin x = 3 sin, then x over 3, − 4 sin³, then x over 3 | SICP 3388 |
| `sin(x/3)` | sin(x over 3), with the parentheses drawn | — |

## 6. Structure

**Roots.** `sqrt` takes one atom, with any primes, or a parenthesised group. The bar replaces the parentheses. A script straight after a bare atom is an error (`eqn.ambiguous-root`), because `sqrt x_1` looks like a script under the root and would be one on it: write `sqrt(x_1)` or `(sqrt x)_1`. After a group, a script or prime goes on the root, as it goes on an application: `sqrt(x)^2`, `sqrt(x)'`. The book writes every root with a group.

| Source | Book | From |
| --- | --- | --- |
| `sqrt(x+1)` | √(x+1), with the bar over x+1 | outline §3 |
| `sqrt(2 I(t) alpha)` | √(2I(t)α), with the bar over the group | 5.63 |
| `sqrt((xi + R_0)^2 + eta^2)` | the bar over (ξ+R₀)²+η² | 5.222 |

**Large operators.** `sum`, `int`, `oint` and `prod` take limits with `_` and `^`, read like scripts. They take no operand: what follows is simply the next term.

`sum` and `prod` set their limits beneath and above in a display, and beside inline and inside a fraction, as the book does ((5.323), 5.330/i42). `int` and `oint` always set them beside, as scripts. All four keep their display size in a row of a display, outside fractions and scripts (Decision 31). A limit is a script operand, so §3 drops its outer parentheses: `int_(q_0, q'_0)^(q, q')` (5.129) sets the pair bare, as the book does.

| Source | Book | From |
| --- | --- | --- |
| `sum_(i=0)^n x_i^2` | ∑_(i=0)ⁿ xᵢ² | outline §2 |
| `oint_(del R) sum_i p_i d q^i` | ∮_(∂R) ∑ᵢ pᵢ dqⁱ | 5.92 |
| `int_(x_0)^x` | ∫_(x₀)ˣ | 5.330/u1 |
| `int^r L/r^2 d r` | ∫ʳ, L over r², dr | 5.307 |
| `sum_(i<j) f_(i j)(\|\|x_i - x_j\|\|)` | ∑ with i<j beneath, f_ij(‖xᵢ−xⱼ‖) | 5.320 |
| `(sum_(j=0)^i m_j x_j)/(sum_(j=0)^i m_j)` | a sum over a sum | 5.323 |
| `oint_(del R_(q^i, p_i)) p_i d q^i` | ∮_(∂R_(qⁱ,pᵢ)) pᵢ dqⁱ | 5.91 |

`d q` is a product of two letters: see §1.

**Accents.** `tilde dot bar hat vec` apply to the next atom. A script after it sits outside the accent.

| Source | Book | From |
| --- | --- | --- |
| `hat v + vec u` | v̂ + u⃗ | outline §2 |
| `tilde J` | J̃ | 5.47/i1 |
| `hat C_t` | Ĉ_t | 5.68 |
| `p_r = hat r * vec p` | pᵣ = r̂ · p⃗ | 5.174/i1 |
| `bar G_(t, q'_0, p'_0)(q', p')` | Ḡ_(t,q′₀,p′₀)(q′, p′) | 5.123 |
| `L(t, q, dot q)` | L(t, q, q̇) | 5.243 |
| `hat 1` | 1̂ | 5.68 |

**Tuples.** Up tuples are written in parentheses and down tuples in square brackets, side by side. `,` and `;` both separate items inside a bracket and are both set; `;` separates the parts of a state. `{…}` serves for Poisson brackets. `langle … rangle`, or `⟨ … ⟩`, is the angle-bracket pair, SICP's mark of a template's slot. It is visible and stretches as the others do, holds items parted by `,` and `;` as they do, and `langle` must be closed by `rangle`. In the stacks below, separators are syntax and are not set.

| Source | Book | From |
| --- | --- | --- |
| `(t, q, p) = C_"H"(t, q', p')` | (t, q, p) = C_H(t, q′, p′) | 5.6 |
| `F_2(t; r, theta; p_x, p_y)` | F₂(t; r, θ; pₓ, p_y) | 5.172 |
| `[p_r, p_theta]` | [pᵣ, p_θ] | outline §2.2 |
| `(q^0, ..., q^n)` | (q⁰, …, qⁿ) | 5.291 |
| `{A^i, B_j}` | {Aⁱ, Bⱼ} | 5.56 |
| `langle italic "compilation of consequent" rangle` | ⟨compilation of consequent⟩, the words in italic | SICP 33893 |
| `mono "(and" langle e_1 rangle ...` | (and ⟨e₁⟩ …, with `(and` in the typewriter face | SICP 1968 |

**Stacks.** Structural forms take call syntax, and their parentheses are syntax, not drawn as such.

- `col(…)` stacks its items in a column, inside parentheses. Items are separated by `,` or `;`, which mean the same here and are not drawn. The book's sources use `,`.
- `row(…)` sets its items side by side with no separators drawn and no delimiters of its own.
- `pile(…)` stacks its items with no delimiters.
- `matrix(…)` takes one parenthesised group per row, and sets them inside parentheses.
- `cases(…)` takes rows as `matrix` does, and sets the columns left-aligned a quad apart, with no brackets. Write the brace with `left {`.

**One-sided brackets.** `left B` opens a bracket and `right B` closes one, each drawn as a single stretched bracket on its own side, with nothing on the other. `left` takes `(`, `[`, `{` or `langle`, and `right` takes `)`, `]`, `}` or `rangle`, the angle brackets also as `⟨` and `⟩`. Anything else, or nothing, is `eqn.bad-delimiter`, at the word. The bracket grows to the height of what it brackets, as a pair does. A span is not a bracket: in a display a newline at the top still ends the row, so `|x| = left {` with `cases(…)` on the next line is two rows, and the first lacks its operand.

- A `left` span runs from its bracket to its `right`. With no `right` it runs to where the enclosing group ends.
- Inside any bracket (a parenthesised group, a `|…|` or `‖…‖` fence, or an item of a `pile`, `matrix`, `cases`, `col` or `row`) a `left` span ends at the next `,` or `;` at that level, at the closing bracket, or at its `right`.
- At the top of a row it runs to the end of the row, including any `,`, `;` and a final `.`, unless a `right` closes it first.
- A lone `right B`, with no `left`, brackets everything before it in its item, or in its row at the top, separators included. After it only a `,`, a `;` or the closing bracket may follow inside a bracket, and only the end of the row or a final `.` at the top. Anything else is `eqn.unexpected-token`. At the top this puts any relation inside the bracket, so such a row has no alignment point.
- `mark` and `lineup` inside a `left` span, or before a lone `right` at the top, are `eqn.bad-mark`.
- With `function left` or `function right` declared, `left(x)` is a call, as for any function.

| Source | Book | From |
| --- | --- | --- |
| `col(t, q, p)` | a column of t, q, p, in parentheses | outline §2 |
| `[row(p_x, p_y)] col(r cos theta, r sin theta)` | [pₓ p_y], then a column of r cos θ, r sin θ, in parentheses | 5.172 |
| `col(xi(t), eta(t)) = eta_0 col(0, 1)` | two columns, each in parentheses | 5.236 |
| `pile(a, b)` | a over b, stacked, with no delimiters and no fraction bar | — |
| `matrix((a,b),(c,d))` | rows a b and c d, in parentheses | outline §2 |
| `matrix((bold 0_(n xx n), bold 1_(n xx n)), (-bold 1_(n xx n), bold 0_(n xx n)))` | the block matrix of (5.60), in parentheses | 5.60 |
| `\|x\| = left { cases((x, "if" x > 0), (0, "if" x = 0), (-x, "if" x < 0))` | \|x\| = x if x > 0, 0 if x = 0, −x if x < 0, in one left brace | SICP 1.1.6 |
| `left [ cases((a, b), (c, d)) right )` | the cases, in a left bracket and a right parenthesis | — |
| `cases((a, b), (c, d)) right }` | the cases, in a right brace alone | — |
| `left { pile(a, b)` | a over b, in a left brace alone | — |

**Fences.** `|…|` and `||…||` are fences, set as `|…|` and `‖…‖`. `abs(x)` means `|x|` and `norm(x)` means `||x||`. A fence is an atom, and its contents are a whole expression.

- `|x| < 1`, set as |x| < 1. Illustration.
- `V(||x||)`, set as V(‖x‖). From 5.186.
- `||x_1 - x_2||`, set as ‖x₁ − x₂‖. From 5.178/i9.
- `abs(x)`, set as |x|. From outline §2.1.
- `norm(x)`, set as ‖x‖. From outline §2.1.

Fences pair from the left, within the current bracket:

- A `|` closes an open `|` fence, and otherwise opens one.
- An unspaced `||` closes an open `‖` fence, and otherwise opens one. If a `|` fence is open, its first `|` closes that fence instead and its second is read afresh, so `|x||y|` is |x| |y|.
- For nested fences, use `abs(…)` and `norm(…)`.

In an inline node, a body that begins with `|` or `:` needs the explicit separator, as `{:eqn | |x| < 1:}`. This is why `abs(x)` and `norm(x)` exist (outline §2.1).

**Words in an equation.** Quoted text sits among the terms, and relations go on around it. Inside it, spaces are kept. Outside it, spaces mean nothing as always: quoted text beside a term gets a word space from the writers, on each side that has a neighbour, so `" and "` is not needed. A label in a script gets none. A text that begins with a hyphen goes on from the term before it, so it gets no space on that side: `p dot q "-part"` is pq̇-part.

| Source | Book | From |
| --- | --- | --- |
| `(t, q, p) = C_a(t, q', p') "and" (t, q', p') = C_b(t, q'', p'')` | … and … | 5.259/u1 |
| `-("the" p_x "such that" f(q_r, x; p^r, p_x) = E).` | −(the pₓ such that f(qᵣ, x; pʳ, pₓ) = E). | 5.296 |
| `p dot q "-part"` | pq̇-part | 5.267/i1 |

**A symbol alone.** A relation of level 8, a sign `+ - +-`, or one of the binary operators `* xx @ //`, may stand alone as the whole of an expression, and sets as that symbol: `mapsto` is ↦, for a text that says what the sign is called. This holds only for the whole of an inline expression or of a one-row display. In an item, a bracket, a row among several or a script the operand is still missing: `(mapsto)`, `a, mapsto` and a lone `mapsto` row in a display are `eqn.missing-operand`, and `x_mapsto` stays a label (§4). `/`, `!` and a prime are not symbols of this kind, so each alone is still `eqn.missing-operand`. Such an expression has no alignment point.

| Source | Book | From |
| --- | --- | --- |
| `mapsto` | ↦ | SICP 5003 |

## 7. Display rows

The parser must know whether a body is inline or display, because the same text is one row inline and several in display. So `parse` takes the style, where outline §4 passes it only to layout. In an inline body, newlines are ordinary whitespace.

In a display body, in short: a row with a relation puts it in the one column, and a row beginning at `=` has nothing to its left there. A row with no relation and no leading operator stands alone at the margin, whether it is the first row or a new left side, and a row beginning with `+`, `-` or `+-` continues the right-hand side before it. On the first row a leading sign is unary, or binary after `lineup`. The rules:

1. Each newline outside brackets and `|` or `‖` fences starts a row. A newline inside them is whitespace. A blank line adds no row, and CRLF is one newline.
2. Rows are split after definitions are expanded. A body is read as if typed there, so its brackets count. Its own newlines are whitespace, and so are those in the arguments of a call, whose brackets go with it. So a macro cannot add a row.
3. A display has one alignment column. Each row that has a top-level relation puts its first one in that column, whatever stands to its left, and the column clears the widest left side. So the four `=` of (5.173) are one above another, as in the book. Top-level means outside all brackets and fences.
4. A row that begins with a binary `+`, `-` or `+-` continues the previous row's right-hand side. It sits at the start of that right-hand side, just past the column ((5.8), (5.186)), whatever the source's indentation. With no right-hand side to continue, `to_text` gives it a fixed indent, and MathML sets it as a row of its own. On the first row a leading sign is unary, unless the row opens with `lineup` (rule 8). On any later row it is binary: the book has no later row that begins with a real unary minus, in 337 displays, so there is no spelling for one. A continuation that has its own relation aligns at that relation, like any other row, and keeps its operator binary.
5. A first row with no relation stands alone at the margin, outside the column. So does any later row with no relation and no leading operator, as a new left side ((5.113), Decisions). The rows with a relation keep the one column around it. With no left side anywhere, the column is a fixed indent in `to_text`, and in MathML an empty left cell.
6. A row may begin at its relation, as `= b` does. On a later row this is the ordinary case: the row has an empty left side and its relation sits in the column by rule 3, as in (5.3) and (5.7). Inline this is `eqn.missing-operand`, and so is `lineup = b`. On a first row it is a fragment going on from an earlier display, as (5.224) does from (5.223): the `=` sits at the margin, or at the group's column under `{:group :class align}`. A row after it that begins with a sign continues its right-hand side as rule 4 says, just past the column, as in (5.225).
7. `mark` overrides all of this. `mark` is a word placed at the alignment point, and `lineup` is a synonym for it. A row with a mark aligns there, in place of its first relation, and rows without one still align at theirs, in the same column. Automatic alignment does not count as a mark: `has_mark()` is true only for a written one. A row with two marks is `eqn.bad-mark`. No stress case needed `mark`.
8. `mark` and `lineup` are valid directly before a top-level relation, inline as in display: after a term, or at the start of a display row, as `lineup = c`. They are also valid at the very start of a display's first row, before `+`, `-` or `+-`: `lineup + x` says the sum goes on from an equation before this one, so the sign is binary, as in (5.237), and the alignment point is the row's start. Anywhere else, including inside brackets and after an operator, they are `eqn.bad-mark`. They leave nothing in the tree. A definition of the word replaces it as usual, and after `function mark`, `mark(x)` is an application. Quoted, `"mark"` is text.

Across separately numbered equations, in `{:group :class align}`, every equation marks its own alignment point. The crate reports this as `mark_x`, and BCCB does the alignment (outline §5.2).

**Rows aligned at the first relation**, (5.3). The source is laid out as the book is.

```
p' = del_2 L'(t, q', v')
   = del_2 L(t, F(t, q'), del_0 F(t, q') + del_1 F(t, q') v') del_1 F(t, q')
   = p del_1 F(t, q'),
```

```
p′ = ∂₂L′(t, q′, v′)
   = ∂₂L(t, F(t, q′), ∂₀F(t, q′) + ∂₁F(t, q′)v′) ∂₁F(t, q′)
   = p ∂₁F(t, q′),
```

**A first row that stands alone**, (5.7).

```
H'(t, q', p')
  = p' v' - L'(t, q', v')
  = p v - L(t, q, v) - p del_0 F(t, q')
```

```
H′(t, q′, p′)
  = p′v′ − L′(t, q′, v′)
  = pv − L(t, q, v) − p ∂₀F(t, q′)
```

(5.7) has five rows. Two are omitted here.

**A first row with no relation, then rows beginning at `=`**, (5.50). Rule 5 puts the first row at the margin, and rule 6 puts the `=` in the column.

```
J * D H(C_"H"(s'))
  = D C_"H"(s') * J * ((D C_"H"(s'))^(script T) * D H(C_"H"(s'))).
```

**A second left side**, (5.113). The first row and the third stand alone, at the margin. The `=` rows share the one column, which here has nothing to its left: see rule 5.

```
-(del_2 H')^j (del_1 (del_2 F_1)_j)_i
  = (del_1 H)_i + (del_2 H)^j (del_1 (del_1 F_1)_j)_i + (del_1 del_0 F_1)_i
(del_1 H')_i - (del_2 H')^j (del_2 (del_2 F_1)_j)_i
  = (del_2 H)^j (del_2 (del_1 F_1)_j)_i + (del_2 del_0 F_1)_i
```

**Rows with semicolons, and two left sides on one column**, (5.173).

```
(x, y)         = del_2 F_2(t; r, theta; p_x, p_y)
               = (r cos theta, r sin theta)
[p_r, p_theta] = del_1 F_2(t; r, theta; p_x, p_y)
               = [p_x cos theta + p_y sin theta, -p_x r sin theta + p_y r cos theta].
```

**A continuation row**, (5.8).

```
H'(t, q', p') = H(t, F(t, q'), p' (del_1 F(t, q'))^(-1))
                - (p' (del_1 F(t, q'))^(-1)) del_0 F(t, q').
```

```
H′(t, q′, p′) = H(t, F(t, q′), p′(∂₁F(t, q′))⁻¹)
                − (p′(∂₁F(t, q′))⁻¹) ∂₀F(t, q′).
```

The source is laid out as the output will be. That is a courtesy: indentation means nothing, and rule 4 alone places the row.

**`mark` and `lineup`**, from outline §2 and §6. §5.1 of the book never needed them.

```
(x+1)^2 mark = (x+1)(x+1)
lineup = x^2 + 2x + 1
```

```
(x+1)² = (x+1)(x+1)
       = x² + 2x + 1
```

**A first row that goes on from an earlier equation**, (5.237). The book numbers (5.236) to (5.238) separately, and each `+` is binary.

```
lineup + xi_0 col(1, -2 A t)
```

## 8. Definitions

Definitions are written in the notation itself, in a document's `eqn :class defs` blocks and in packages. There are three statements.

`function` declares names as functions:

```
function F L H K V C
```

A reader cannot see a declaration in a source, so a reader of the book's sources needs the list. It is in `corpus/sicm/mechanics.defs`: `operator D`, then the functions `F L H K V C A B E J P Q R S T U f g x y t d sigma gamma tau omega phi theta I Gamma`. `p q r v` and `G` are not declared: open point 1 says why.

`operator` declares names as operators, which act on the next term (§5):

```
operator D
```

It takes a name with no role of its own. A word that already has one is refused, `eqn.bad-def`: any symbol spelled in letters (a Greek letter, `del`, `in`, `mapsto`, `sum`, `sqrt`, `tilde`, `oo`), `bold` and `script`, the upright functions of §5, and `mark` and `lineup` (Decision 35).

`del` is built in and needs no declaration. `corpus/sicm/mechanics.defs` declares `operator D`, so a document that does not load it may use `D` as any other letter.

`define` declares a macro, with or without parameters. Its braces are syntax, and this is the only place braces are not visible.

```
define avg(x) { bar x }
define norm(x) { ||x|| }
```

| Source | Book | From |
| --- | --- | --- |
| `avg(x)` | x̄ | outline §6 |
| `norm(a)` | ‖a‖ | outline §2 |

The rules, from outline §5.3:

- Package definitions come first, then the document's. A document definition may override a package one.
- A duplicate within either layer is an error that names both origins.
- All of a document's defs blocks apply to every equation in it, wherever they sit.
- A definition may use another defined later. Expansion happens at use, bounded by `max_depth` and `max_tokens`.
- A definition cycle is an error at definition time. The search follows names, so a call that feeds itself (`define w(x) { x(x) }`, then `w(w)`) has no cycle and stops at `max_depth` instead.

The statements:

- Each statement begins on a line of its own. Blank lines are allowed, and a body may run over several lines, in which newlines are whitespace. Nothing may follow its `}` on the line.
- A name may be any word: a name of §1, or a symbol spelled in letters, so `define rot(theta) { … }` works. `operator` is narrower, as above. `a0` is not a word, because §1 reads it as `a` then `0`.
- `function`, `operator` and `define` share one set of names, within a layer and across an override. A definition comes before anything built in, so `define norm(x)` replaces §6's.
- An `operator` declares a name, in any font, to be an operator in §5's sense; it is not an application before `(`, since the operator rule decides that. A `define` replaces a word entirely. `function` decides only what the word means before `(`: that is an application, ahead of any built-in reading, so after `function norm` or `function col`, `norm(x)` and `col(x)` are applications, and likewise `hat(x)`, `sqrt(x)` and `sum(x)` for symbols. The word's other readings stay: `hat x` is still an accent and `sqrt x` still a root. A word with a level is not covered, so `prop` stays a relation.
- Parameters are parted by `,`, and a macro without parameters has no parentheses. A body may not be empty.
- Two cases are refused that a reader might expect to work. `define to { x }` is `eqn.bad-def`, because `to` is another spelling of `->`, which is not a word. `define f(x) { f_x }` is `eqn.def-cycle`, because the search for cycles follows names, though `f` without `(` is the plain name and the expansion would stop.

Expansion:

- Expansion replaces tokens, not trees. The body is read in place of the call, and the arguments in place of the parameters, as if typed there, so `define sq(x) { x^2 }` makes `sq(a+b)` read `a+b^2`. A body that needs its parameter whole says so, in the source a reader will see: `define sq(x) { (x)^2 }`.
- Two `|` from different places never touch, so they never make a `‖`.
- A macro with parameters is a call only when `(` comes next. Otherwise it is the plain name.
- A `,` outside every bracket and fence parts the arguments, and `;` does not, so `define g(x) { F(x) }` takes `g(t; q)`. Their number must match (`eqn.bad-args`), and none may be empty.
- A call and its `(` must come from one body or one source, after parameters are filled in: `define g { f }` does not make `g(a)` a call of `f`.
- `max_tokens` counts each token as an expansion writes it, on top of the source, even one a later expansion replaces. So `define a { x x x }` makes `a` cost four tokens.
- `max_depth` is one budget: a bracket inside an expansion counts both.

## Open points

These were left for the owner, and are settled by the sign-off in the status line above. The text is kept as the reasoning. The rules above say what happens now in each case.

1. **Declarations are invisible, and tree and meaning can disagree. This is the main question for the owner.** Whether `name(` is application or a product depends on a list the source does not show. It was the most common stumble in the cold read. What is wrong today: Decision 28 settles it.
   - **The same shape means two things.** `omega(zeta_1, zeta_2)` (5.71) is application and `-Omega(x' p'_y - y' p'_x)` (5.45) a product. `theta(t)` (5.35) is application and `p'(t)` (5.14/i3) a product, though it means application. This changes only the MathML: U+2061 against U+2062, which a screen reader voices.
   - **It can change the picture.** Where `/` stops depends on the list. `1/r (p_x x + p_y y)` (5.174) is a fraction beside a group only because `r` is undeclared. Declare `r`, and the group goes into the denominator, with no diagnostic.
   - **A group as head reads as a product**, though it means application: `(D tilde J)(s^star)` (5.48), `({f, g} @ C_"H")(s')` (5.76), `(script D f @ C_"H")(s')` (5.77). `(D C_"H" @ sigma')(D_s H' @ sigma')` (5.17) has the same shape and is a product.
   - **A product after a declared application reads as curried**, because `K(Omega)(…)` has that shape: `V(R_0)(xi + y)` would. The operator rule of §5 now settles the cases the book has. `D V(R_0)(xi + …)` (5.225) and `del_2 L(…)(v_e//v_t)` (5.265) are products, and `D H(C_"H"(s'))` (5.50) and `D V(R_0)` (5.206/i5) are (DH)(…) and (DV)(…), as the book means, where the first draft had D of the value.
   - **A name used both ways.** `p'(t)` (5.14/i3) means application and `p' (del_1 F(t, q'))^(-1)` (5.5) a product. `v(t(tau))` (5.259/i31) and `v_lambda (v_t - D f(tau))` (5.263) are the same. Each name can be listed for one use only, and `p q r v` are left off, so the products are right and `p'(t)` is not. `G` is left off too: `G (m_1 + m_2)` (5.276/i11) is the gravitational constant, a product, and no spelling keeps a declared name from applying to a `(` while keeping the book's picture. So `G(t, q)` (5.242/i9), which means application, is an undeclared name before a list, and writes neither mark, as `p'(t)` does (Decision 28). `L` is declared as the Lagrangian, and is the angular momentum in (5.307).

   - **The operator rule has edges of its own**, and no source so far reaches them. `a/D x (b + c)` puts the group in the denominator with no diagnostic, because the list goes with `D x`. `D F[q](t)` and `D sin^2(x)` are products, though `F[q](t)` and `sin^2(x)` are application: the operator takes the one list or the power, and `(t)` or `(x)` is left over.

   No syntax can separate these while spaces mean nothing. **Recommendation:** keep `function`, as a best-effort record for MathML and not a promise; publish each package's list beside the rules, as §8 now does; and keep the list to names that are functions wherever they are followed by `(`. Leave a group as head as a product. The alternatives are a visible application mark, used only where the tree would be wrong, which costs the source its plainness for something no sighted reader sees; or dropping U+2062 after an undeclared name, so that the MathML says nothing rather than something false. The second is worth doing if the owner accepts that the list stays incomplete. It leaves `/` depending on the list, which is the one effect a sighted reader can see, and a diagnostic would not help, because `a/f(x)` is right when `f` is a function. That is the choice the owner has to make.
2. **Which names are operators.** The rules say `del` and `D`, in any font. `del` is an operator by its symbol class and `D` by its exact name, because the reading of `D_s H @ C_"H" = D C_"H" * D_s H'` needs it. So `D` is an operator in every document, including one where D is a diffusion constant. The alternative is an `operator` statement in a package, a third statement beside `function` and `define`. `nabla` is not an operator: the chapter never uses it. **Settled by Decision 29:** `del` is built in and any other operator, `D` included, is declared with `operator`.
3. **A line break inside brackets.** (5.77) breaks after a comma inside `omega(…)`, the only such break in the chapter's 337 displays. A newline inside brackets is whitespace, so the source keeps the book's layout but the output has one row fewer, and the case is marked `open-point:`. A fix would make a newline after a separator a visible break, which takes away free wrapping of a long source line, and would need a writer that breaks inside a fence. Line breaking at layout may serve as well.
4. **Macros replace tokens.** §8's `sq(a+b)` reads `a+b^2`, as eqn's `define` would, and `define s { a + b }` makes `2 s` read `2 a + b`. The stress cases cut both ways. `define dq { d q }` works only because tokens are replaced: with the macro grouped, `dq^i` would be (d q) to the i. The same rule would make `x/dr` read `(x/d) r` silently. A cold reader also found `dq'^i` hard to read without knowing the macro, and would not have guessed `dE`, so `corpus/sicm/mechanics.defs` dropped these macros in Task 9 (§1).
5. **Long chains.** `max_depth` bounds the height of the tree, because every output walks it. `+ - * @ / //` group left, so a chain nests one level per operator, and one of more than `max_depth` terms (256 by default) is `limit.depth`. The relation chain and juxtaposition are flat. The longest chain in the chapter is 6 operators on a line, in (5.40), so nothing comes close, but the limit falls on a rule that reads as flat.
6. **`abs` and `norm`.** Outline §2 defines `norm` with `define`, yet the rules supply it, because §6 needs them for nested fences. A `define` of either replaces the built-in form. No case decides whether they belong in a package.
7. **Accents.** Whether `hat(a+b)` keeps its parentheses is unsettled: for now it does, and no accent in the chapter covers a group. Combining marks follow their base, so a pasted `J̃` is an error, not a spelling of `tilde J`.
8. **Spellings chosen here.** `//`, `bold`, `script`, `d q` and `lineup +` are new in this draft, and the owner has not seen them. AsciiMath's `bb` and `cc` were passed over, because `bold J` and `script L` read aloud. The transpose is the longest of them: `(D C_"H"(s'))^(script T)` (5.50). A package could spell that shorter with a `define`.

## Decisions

Revisions made since the first draft, against the hard constructs of the chapter and then against all of it. Most were forced by a case, which is named. Decisions 14, 15, 20, 21 and 35 record a choice that no case forced, and say so.

1. **Differentials are `d q`, and a package may spell them `dq`.** (5.90), (5.91), (5.92). The book's MathML is an italic d beside q. `dq` alone would be an upright name, which is the wrong picture. `define` needs no rule, though `corpus/sicm/mechanics.defs` no longer uses it for this: see §1. This replaces the sentence "`dq` is not `d q`".
2. **`//` is a solidus.** (5.26), (5.23), (5.261), (5.295), (5.299). The book's `<mo>/</mo>` keeps its parentheses, and `/` drops them and builds a fraction, so the notation could not say what the book sets. The spelling is AsciiMath's. It takes the level of `/`.
3. **`bold` and `script` are font words, and a letter keeps its role in a font.** (5.36) sets `𝒟H` beside `T(s)` and (5.20) sets `D`, which are different operators. (5.50) sets a script T, (5.59) and (5.60) bold, (5.244) script P, (5.330) ℒ. All of this was invisible: the normaliser dropped `mathvariant`, and the previews do not show it, so the oracle now reads fonts. Output is the Unicode mathematical letter, because MathML Core ignores `mathvariant` on anything but `normal`. The first draft's open point 11 asked about bold. This holds only for cases with MathML. The 558 inline-html cases carry no font at all, since their only tags are em, sub and sup, so a D, T, P or J there is decided by what it means, from the MathML that sets the same object: `𝒟` where the text speaks of the phase-space derivative of (5.36).
4. **A prime after a script is an error.** (5.137) `f'_(q'_i)` and (5.212) `p'_r^2` show that a base prime and a prime in a script both occur. `x_q'` used to prime the `q`, and a reader who types `p_x'` from the picture means the `p`. This also settles `x_(a)'`.
5. **A prime and a script share one superscript in MathML.** (5.45), (5.212). `<msubsup>` stacks the prime over the subscript, as the book does, where `<msub><msup>` staggers them.
6. **A superscript label keeps the head, and a bare number ends it.** (5.71) `Q^i(zeta_1)` and (5.315) `F_2^e(…)` are applications. (5.310) `(m mu)/L^2 (1 - …)` is a product, which ruled out letting every superscript through.
7. **An accent keeps the head.** (5.47) `tilde J([a, b, c])`, (5.123).
8. **`[` is an argument list after a function.** (5.260) `Gamma[q_e, t]`, `S_e[q_e, t](…)`.
9. **An operator acts on the function, and one argument list applies what it gives. A Poisson bracket is a function too.** (5.74) `D(f @ C_"H")(s')`, (5.50) `D H(C_"H"(s'))`, (5.206/i5), (5.75) `{f, g}(s)`. The first version took the operator over the application, D of the value H(x), which is not what the book means: its derivatives act on functions throughout. One list only, because (5.265) `del_2 L(…)(v_e//v_t)` and (5.225) `D V(R_0)(xi + …)` are products after it. A plain group stays multiplication, because (5.17) `(D C_"H" @ sigma')(D_s H' @ sigma')` is a product of two groups. The cold read found this.
10. **`xx` is a product at the level of `*`.** (5.174/i2) `||vec r xx vec p||`. `star` stays an atom, because (5.48) uses it only as a script. The first draft's open point 7 asked this.
11. **`...` and `cdots`.** (5.291), (5.225), (5.330). `...` is `…` and is lexed whole, so it cannot be confused with the full stop that ends a row.
12. **`:` is a relation that may not touch a brace.** (5.330/i17) `T^(script T) : A^star -> A^star`.
13. **A trailing `;` is punctuation like `.` and `,`.** (5.96), (5.248), (5.330/u1).
14. **`x^-1` is an error, and so is `x^= 2`: a script that is an operator stops the term.** No case forced this, since the book never writes it. It was a silent wrong reading, carried from the review of the parser. `x^-` remains, as a label.
15. **A bare root takes no script.** No case forced this, since all of the book's roots have a group, as in (5.222). It was a silent wrong reading, and the same reasoning as Decision 4 applies.
16. **A later row with no relation and no leading operator stands alone, at the margin.** (5.113), (5.114). The book starts a second left side there. `to_text` used to indent it.
17. **`/` stays tighter than juxtaposition.** (5.107), (5.22), (5.30). The book's `α/2 x²` needs it, and every multi-term numerator has parentheses in its source. The first draft's open point 4 asked this about `n(n+1)/2`, which stands.
18. **`x^a^b` stays an error.** (5.326), where the book nests `p_i^′^2`, is written `p'_i^2`, and no case needs more.
19. **`col` and `matrix` draw parentheses, and `row` and `pile` do not.** (5.60), (5.172), (5.176), (5.236). `[(a,b),(c,d)]` stays a down tuple of up tuples, as outline §2.2 reads it, so the compact matrix of outline §2.1 is not offered.
20. **A row with a mark beside rows without one aligns in the same column.** No case needed it, and this is what the writers do. A later row cannot begin with a real unary minus, and no case in the chapter needs to: see §7.
21. **`left` and `right` are not added.** No case needs them. Outline §2 names them, but §5.5 stretches delimiters without them.
22. **A display has one alignment column.** (5.173): the book's MathML is a two-column table with all four `=` in the second column. The earlier headings said that each left side aligned on its own, which was wrong. The writers already had one column.
23. **A continuation sits at the start of the right-hand side.** (5.8) and (5.222) put it there, and (5.186) a little past. MathML used to put it under the relation, against `to_text`, and now adds a space of 1em.
24. **`lineup + x` opens a first row that goes on from an earlier equation.** (5.237), (5.238). Their `+` is binary in meaning, across an equation number, and a first-row sign must stay unary for (5.113) and (5.114). `=` needs no such thing, so (5.224) and (5.225) keep rule 6.
25. **Capital Greek is upright.** (5.45), (5.87): `mo` at all 49 occurrences in the corpus's MathML, and outside the italics at every occurrence in its inline HTML.
26. **Quoted text beside a term has a word space from the writers.** (5.259/u1), (5.296). MathML writes it as no-break spaces in the `mtext`.
27. **Stacks do not draw separators, and `,` and `;` mean the same in them.** (5.172): a cold reader saw the two side by side for no reason, so the sources now use `,`.
28. **No U+2062 between an undeclared name and `(`.** Open point 1; the owner's sign-off of 1 November 2026 accepted the recommendation. `p (a + b)` and `p'(t)` may be a product or application, and the tree cannot know, so MathML writes neither U+2061 nor U+2062. Declared names are unchanged. Text output is unchanged.
29. **`D` is declared, not built in: `operator D`.** Open point 2. `del` stays an operator by its symbol class, but the notation named one mechanics letter in its rules, and a document where D is a diffusion constant could not say so. `operator` is a third statement beside `function` and `define`, sharing their names (a clash is `eqn.duplicate-def`). A letter declared an operator keeps the role in `bold` and `script`, as `D` did. `corpus/sicm/mechanics.defs` declares `D` on its first line, so the corpus reads as before, and without it `D q` is a product.
30. **`in` is the relation `∈`.** 5.330/i21 (Task 5), the book's only membership sign: `a ∈ A` could not be written, since `∈` was not a character of the notation and `in` was an upright name. The spelling is AsciiMath's. No filled source used `in` as a name.
31. **A big operator keeps its display size in a display row.** (5.120), (5.122) (Task 7): a row of several is an `mtable`, whose cells are compact, so `∫`, `∮` and a bare `∑` came out at text size, where the book's `mstyle` sets them large. MathML now does the same for all of them, as it already did for `∑` and `∏` with limits. No source and no text output changes.
32. **`+-` is the sign `±`.** 5.T1/r3c7 (Task 8), the book's only such sign: the table's ±i could not be written, since `±` was not a character of the notation and `+-` read as `+` then a unary `-`, silently. The spelling is AsciiMath's. It is a sign at level 7, unary and binary, one token by adjacency, so `+ -` is still two. No filled source had `+` touching `-`.
33. **`mapsto` is the relation `↦`.** 5.259/x4 (Task 9), the book's only such sign: `(q_e, t) : τ ↦ (q_e(τ), t(τ))` could not be written, since `↦` was not a character of the notation. AsciiMath's `|->` is not used, because `|` is a fence: `|x|->y` would stop reading as a fence then an arrow, with no diagnostic. A word has no such edge, and reads aloud as `prop` and `in` do. It is a relation at level 8, like `->`. No filled source used `mapsto` as a name.
34. **Quoted text that begins with a hyphen takes no space before it.** 5.267/i1 (Task 9), the book's pq̇-part: Decision 26 gave `p dot q "-part"` a word space the book does not have, and a term cannot be cut from the words that follow it, since the case's MathML holds both. This holds whatever stands before it, in both writers, so `sin x "-part"` and `"and" "-part"` have no space either. The space after is unchanged. The writers alone change, and no filled source had such a text.
35. **`operator` refuses a word with a role of its own.** No case forced this: `mechanics.defs` declares only `D`. The final review of the chapter stage found the statement accepted any word. `operator Omega` was silently ignored, because a symbol never reaches the name test, while `function Omega` works. `operator del` said what was already so, and `operator in` and `operator bold` could mean nothing. `operator sin` did act, and turned `sin x(t)` from sin of x(t) into (sin x)(t) with no notice. Making them all work is no choice at all, since a relation or a font word cannot act on a term, and it would give the built-in `sin` a second reading. A refusal is one rule for all of them, says what is wrong where the author wrote it, and can be lifted later for Greek letters, if a book needs `operator Delta`, with nothing to undo. It is `eqn.bad-def`, as `operator +-` was. `function` and `define` do not change, nor does `operator D`, and no filled case changes.
36. **`!` is the factorial.** SICP 2676 (`sicp.texi`), 29 uses, all in §1.2: `n! = n * (n - 1) * cdots * 3 * 2 * 1.` could not be written, since `!` was a character of the notation only in `!=`, and the converter fell back to `n "!"`, which sets it as prose. It is postfix at level 1, like a prime, and applies to the whole level-1 term before it, so `(n - 1)!` (2679) is the factorial of the group, `n_k!` of nₖ and `F(x)!` of the application. Unlike a prime it sits on the baseline, so x₁! has one reading and needs no error. A bare root is a level-1 term, so `sqrt n!` is (√n)!, as TeX's `\sqrt n!` is, while `sqrt n'` is √(n′), since a prime belongs to its atom: the factorial of a radicand is written `sqrt(n!)`. Each `!` is one factorial: `n!!` sets two, and no source needs a double factorial. A prime or script straight after it is `eqn.bad-script`, because the eye cannot tell what the script is on, as in Decision 4: write `(n!)^2`. A `!` with nothing before it, at the start of an item or after an operator or relation, is `eqn.missing-operand`. The lexer still reads `!=` first, so `n!=1` is n ≠ 1, silently: the notation cannot tell, and the converter must write a space after every `!`. The text writer never writes `!` straight before `=`, so text output reads back as it was written. The layout spaces it as TeX does, tight on its left and as a closing bracket on its right. A bare `!` was an error, so nothing that set before changes.
37. **`langle … rangle` is a fourth bracket pair.** SICP 11501, 17040–17282 and 28429, 19 uses: the book's mark of a template's slot, `⟨name⟩`, could not be written inside mathematics. A word was chosen over `<<` and `>>`, which sit next to `<` and `<=`. `⟨` and `⟩` mean the same, as every Unicode form in the symbol table does, and `left langle` and `right rangle` are one-sided brackets beside the other three. The LaTeX and MathML are those of a `(` pair: `\langle` and `\rangle`, sized with `\left…\right` only when the contents are tall, and MathML's fence attributes only on a one-sided bracket. The SVG always draws the bracket as two strokes, since the built-in metrics give ⟨ and ⟩ no width, and a glyph is used only where they are measured. Text output writes the glyphs `⟨ ⟩`, not the words, as it writes every other bracket and symbol as its glyph, and the lexer reads them back.
38. **`mono`, `italic` and `bold` set a face on quoted text.** SICP 8106 and the `\hbox{\tt(and }\langle{e_1}\rangle\ldots` of the special forms, 11 uses of code in mathematics, and the slot names of Decision 37, which are italic words. `italic` and `mono` take only quoted text, and `bold` a letter, digit or quoted text, as before. Faces do not combine, since no source needs two. `mono` text gets no word space from the writers, because code carries its own spaces, and plain quoted text beside it keeps its own on that side. `italic` and `bold` text are spaced as plain quoted text is, so nothing that sets today changes. The book sets 13 of the 16 slot names inside `@math` in slanted typewriter. They are the serif italic here, because legibility on screen outranks the print. The SVG sets `mono` in the monospace role, `italic` in the maths italic and `bold` in the maths bold. MathML writes the face as `mathvariant` on the `mtext`, never `style` or `class`, because Lamina's filter drops the whole equation on either: a MathML Core browser ignores it and sets the plain text face, readable but unfaced. LaTeX writes `\texttt`, `\textit` and `\textbf`, and text output the source form.
39. **`approx` is the relation `≈`.** SICP 3025 and 3376, 4 uses: `sin x approx x` could not be written. A word, not `~~`, reads aloud as `prop` and `mapsto` do (Decision 33). It is a relation at level 8.
40. **`gets` is the relation `←`.** SICP 2746 and 3621, 7 uses: `a gets a + b`, the book's assignment, could not be written. `<-` is not used, because it would silently turn `x<-1`, x < −1, into x ← 1. It is a relation at level 8, the mirror of `->`.
41. **`ddots` is the atom `⋱`.** SICP 5108, the book's only diagonal ellipsis, in a continued fraction. It is an atom, as `cdots` is.
42. **`frac(…)` is a fraction with no drawn parentheses.** SICP 3388, `sin x = 3 sin frac(x/3) - 4 sin^3 frac(x/3)`, the only place in the book, though every `\sin {…}` in a TeX source needs it: `sin x/3` is (sin x)/3, as §2 means it to be, and `sin(x/3)` draws the parentheses the book does not. Both forms stay, since trigonometry writes both. It is a structural form with call syntax, as `abs` is, and holds exactly one fraction built with `/`, not `//`, which needs its parentheses. Anything else in it is `eqn.bad-frac`, a new code, at the word. So is a prime, script or `!` straight after it, since x over 3² and x over 3! cannot be told from (x/3)² and (x/3)!. `frac()` is `eqn.missing-operand`, as `abs()` is, and `function frac` makes it a call, as for `left` and `right`. Text output writes `frac(…)` wherever a bare fraction would read back differently: as a function's or operator's argument, a script, the denominator of `/`, the right operand of `//` (which text output writes as `/`), or an accent's base. A fraction as a numerator, or as the left operand of `//`, reads back as it was, since `/` groups to the left. As a factor of a product it writes the bare fraction, as it did before, and that reads back as it was too, since `/` (level 3) binds tighter than juxtaposition (level 6): `2 frac(x/3)`, `frac(x/3) y`, `x frac(a/b)/c` and `(2 frac(x/3))/y` each read back to the same tree.
43. **A symbol standing alone sets as that symbol.** SICP 5003, a footnote that says what `↦` is called: `mapsto` alone was a missing operand. Not only a relation may stand alone: so may a sign `+ - +-` or one of the binary operators `* xx @ //`, since a text that names `∘` or `±` is the same case. `/` builds a fraction and is no symbol, and `!` and a prime are postfix, so none of them stands alone. It holds for the whole of an inline expression or of a one-row display, never for an item, a bracket, a row among several or a script, so nothing that was an error elsewhere changes, and such an expression has no alignment point.

The new words `langle rangle mono italic approx gets ddots frac` are reserved. No filled source in `corpus/`, and no eqn source in Lamina's corpus, used any of them as a name.

Twenty cases are overridden, each with a note in the corpus. 5.67/i8, 5.166/i6, 5.325/i3 and 5.326/i4 also have a `book-wrong:` note, but they are inline HTML, so they have no oracle to override.

| Case | Why |
| --- | --- |
| 5.7 | `book-wrong:` the exponent sits on (t, q′), where the book elsewhere writes (∂₁F(t, q′))⁻¹ |
| 5.65 | `book-wrong:` capital P_x, where (5.63) and the text set p_x |
| 5.77 | `open-point:` a line break inside brackets: open point 3 |
| 5.83 | `book-wrong:` the first J_n is upright, where the rest of the line sets it bold |
| 5.115 | `book-wrong:` D_y for Dy. (5.117) is Hamilton's equation for y(t), and the same line has (Dx)ʲ |
| 5.116 | `book-wrong:` as 5.115 |
| 5.117 | `book-wrong:` as 5.115, here D_y(t), where (5.118) has Dp_y(t) |
| 5.210 | `book-wrong:` pr with no subscript, where (5.177) sets p_r and (5.211) is its partner |
| 5.224 | `book-wrong:` three full stops, where the next line sets ⋯ |
| 5.231 | `book-wrong:` as 5.224, where the line before sets ⋯ |
| 5.256 | `book-wrong:` −, where killing the linear term of (5.255) by (5.252) needs + |
| 5.257 | `book-wrong:` +, where (5.247) with (5.256) as corrected needs − |
| 5.258 | `book-wrong:` (y_s(t))² for (Dy_s(t))²: the Dy_s² terms of (5.255) sum to −(m/2)(Dy_s)² |
| 5.298 | `book-wrong:` (∂₀f)ⁿ, where the next row sets the same object (∂₀f)ᵢ and ∂₀f is a down tuple |
| 5.315 | `book-wrong:` F₂(t, q, p), where the sentence before gives F₂ the arguments (t, q, p′) |
| 5.316 | `book-wrong:` as 5.315 |
| 5.317 | `book-wrong:` as 5.315, where (5.251) has this very line with p′ |
| 5.319 | `book-wrong:` the subscript swallows the comma: x_(0,)x₁ |
| 5.325/i1 | `book-wrong:` x′ᵢ for 0 < i < n, where (5.324) defines x′ᵢ₋₁ for that range |
| 5.330/i42 | `book-wrong:` Greek Σ for the summation sign |
