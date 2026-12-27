//! **Rule D — trig of `atan`, `asin` and `atan2`, exact** behind
//! [`SymRules::trig_of_atan`](super::SymRules::trig_of_atan): a `sin`
//! or `cos` node whose argument form is `q · atan(X)` or `q · asin(X)`,
//! with `q` a dyadic rational, or `k · atan2(Y, X)`, with `k` an integer,
//! rewrites to its CLOSED FORM in the operands and the atom
//! `sqrt(1 + X²)`, `sqrt(1 − X²)` or `sqrt(X² + Y²)`. Nothing here reads a
//! value: every identity below is a theorem about the reals, and the
//! fold is an equality of forms.
//!
//! # Why the two spellings of an arc need it
//!
//! A sketch arc is pushed forward through `sin(s·θ)` and `−2·sin²(s·θ/2)`
//! with `θ` the segment's stored sweep (`geom-brep`'s
//! `SketchSegment::eval`), which the profile's lowering mints as
//! `4·atan(bulge)`, and its carrier is evaluated through `cos t`,
//! `sin t` at `t = (i/8)·σ·θ`, the span signed by the decided turn σ
//! (`Curve3::circle_at` over the certifier's schedule). Held opaque,
//! `sin(½·atan b)` and `cos(atan b)` are two unrelated indeterminates
//! and the residual between the spellings is
//! not the zero form anywhere the trig has not collapsed. Written in
//! closed form both sides are rational functions of `X` and one
//! `sqrt` atom, and rules A/B (`super::algebra`) close the ring.
//!
//! # The identities, and why each is unconditional
//!
//! Let `φ = atan X`. For EVERY real `X`, `φ ∈ (−π/2, π/2)`, so `cos φ >
//! 0` and
//!
//! ```text
//! cos φ = 1 / sqrt(1 + X²),      sin φ = X / sqrt(1 + X²).
//! ```
//!
//! **Halves, on the positive branch.** Every angle this module halves
//! is `φ / 2ʲ` for some `j ≥ 0`, and every such angle lies in
//! `(−π/2, π/2)`; its half lies in `(−π/4, π/4)`, where the cosine is
//! strictly positive. So for such a `θ`
//!
//! ```text
//! cos(θ/2) = + sqrt((1 + cos θ) / 2),    sin(θ/2) = sin θ / (2·cos(θ/2)),
//! ```
//!
//! the first because the half-angle formula's sign is the sign of
//! `cos(θ/2)`, which the RANGE of `atan` fixes — a fact about the
//! function, not about any value of `X` — and the second the
//! double-angle identity `sin θ = 2·sin(θ/2)·cos(θ/2)` divided by a
//! cosine the same range keeps away from zero. Neither reads a sign:
//! the sign of `sin(θ/2)` rides in `sin θ`, i.e. in `X`, as a form.
//!
//! **Integer multiples** by angle addition, `cos((n+1)ψ) = cos(nψ)·cos
//! ψ − sin(nψ)·sin ψ` and `sin((n+1)ψ) = sin(nψ)·cos ψ + cos(nψ)·sin
//! ψ`, and `cos(−kψ) = cos(kψ)`, `sin(−kψ) = −sin(kψ)`.
//!
//! # The arcsine
//!
//! A circle meets a plane at `φ₀ ± 2·asin(√ρ)` (`geom::arc_past`), and
//! the point there lies on that plane only through
//! `cos(2·asin √ρ) = 1 − 2ρ`.
//!
//! `φ = asin X` exists for `X ∈ [−1, 1]`, and there `φ ∈ [−π/2, π/2]`,
//! so `cos φ ≥ 0` and
//!
//! ```text
//! sin φ = X,      cos φ = sqrt(1 − X²).
//! ```
//!
//! Outside `[−1, 1]` the angle has no value, and no more has the root:
//! the numeric channel answers both first (clause 1 of the zero test).
//!
//! **Halves, at the ends of the domain too.** At `X = ±1` the cosine of
//! `φ` itself is zero, but nothing divides by it. What a halving divides
//! by is the half's cosine, and the half lies in `[−π/4, π/4]`, ends
//! included, where the cosine is at least `cos(π/4)`.
//!
//! **An even multiple of an `X` that is non-negative by its form** is
//! read over `ψ = 2φ ∈ [0, π]`: `cos ψ = 1 − 2X²` and
//! `sin ψ = 2·sqrt(X²·(1 − X²))`, whose root is ONE atom, as a
//! construction writes a half chord. As `X·sqrt(1 − X²)` with `X = √ρ`
//! it would be a product of two root atoms, which the ring does not
//! know for the root of their product. The price is the other
//! spelling: `2·sin φ·cos φ` is that product and does not meet it.
//!
//! **A sum with such a term is split** ([`split`]): `sin(ω + q·asin X)`
//! and its cosine by angle addition, the arcsine's part in closed form
//! and `ω`'s asked of the rules again. A root's angle is such a sum, its
//! crest's angle and the half chord's, and no rule sees into an atom
//! over the whole of it. A sum with an `atan` is left whole.
//!
//! # The angle of a direction
//!
//! `φ = atan2(Y, X)` is the angle of `(X, Y)`, so for a direction with a
//! length
//!
//! ```text
//! cos φ = X / sqrt(X² + Y²),      sin φ = Y / sqrt(X² + Y²).
//! ```
//!
//! **The length is a premise.** `atan2(0, 0)` is `0` at a point, and the
//! two quotients have no value there, so an `atan2` folds only where
//! `X² + Y²` is POSITIVE by its form (`manifest::positive`). Read bare,
//! `cos(atan2(λ²b, λ²))` would be `1/sqrt(1 + b²)` at `λ = 0` as well,
//! where it is `1`. A construction that decided the length says so in what
//! it writes ([`Real::direction_angle`](crate::Real::direction_angle)):
//! the angle of the unit direction `(X/ρ, Y/ρ)`, whose square is `1` by its
//! form and which has no value at the origin either.
//!
//! Its integer multiples fold, by angle addition, and no fraction: the
//! range is `(−π, π]`, and the half of `π` has a cosine of zero.
//!
//! # What folds, and what never does
//!
//! Only an argument whose form is EXACTLY `q · A` — one term, the
//! indeterminate `A` an `atan` or `asin` atom to the first power, the
//! coefficient `q = k / 2ᵐ` with `|k| ≤ MAX_MULTIPLE` and `m ≤ MAX_HALVINGS`
//! — or an integer multiple of a direction's angle, or a sum with a term
//! of either of the last two, and nothing else: `q·atan(X) + c` (two terms),
//! `atan(X)·atan(Y)` (degree two), a non-dyadic `q`
//! (`atan(X)/3` has no closed form this module states), or an atom
//! over a poisoned argument, all stay opaque, which is the conservative
//! direction. The certifier's schedule produces `q = i/2` and `i/4` for
//! `i ∈ 0..=8` (`sample_param` at the span `σ·θ`, and the pushforward's
//! `s·θ` and `s·θ/2` at `s = i/8`) plus the mid-parameter `σ·2·atan b`;
//! the bounds hold those with room and nothing folds past them.
//!
//! The `sqrt` atoms this module mints are recorded like every other
//! atom, so rule A reaches their squares, and they are keyed by their
//! argument's form, so the two spellings of one arc mint ONE atom each
//! — at a literal bulge and at a parameter one alike, because the
//! carrier's span is the pushforward's own sweep signed by a decided
//! `Sign`, never `atan|b|`. At a bulge that is not `1` what stands is
//! not this module's: at `bulge = 2` every trig atom folds and the
//! residue is the coefficient ring's width, the carrier's radius being
//! spelled with its decided literal sign and no `abs`
//! (`m10_10_evidence_interval`
//! at `CAD_M10_10_DOC=r1_segment_boss` and the `r2_d_tab_*` documents;
//! the pins in `m10_bulge_interval`).
//!
//! **The second fold: `atan2(0, N) = 0` for an `N` non-negative by its
//! syntax** (`manifest::nonneg`, which is where that predicate lives
//! and where rule F sharpens it to strict positivity) — the cylinder
//! chart's phase,
//! `atan2(a_r · v_ref, a_r · u_ref)` with `u_ref` the start's own
//! radial, is `atan2(0, r²/sqrt(r²))`, and the arc exists only where
//! that radial length is positive. `atan2(z, n)` is the angle of the
//! point `(n, z)`; with `z` the zero form it is `0` for `n > 0` and `π`
//! for `n < 0`, and such an `N` is `> 0` at every parameter point where
//! it is defined and not zero, so the fold is a theorem there; where
//! `N = 0` the geometry it comes from is degenerate (a radial of length
//! zero), clause 1 — the numeric channel's own domain answer — decides
//! first, and IEEE's `atan2(0, 0) = 0` agrees with the fold wherever a
//! value exists. NON-negativity is enough here, where rule F needs
//! strict positivity, because `atan2`'s value at the zero is the
//! folded one under either spelling of that zero; a `copysign`'s is
//! not. Every other `atan2` stays an atom, whose sine and cosine fold
//! where its direction has a length (above): `atan2(0, X)` for a plain
//! parameter `X` (an odd power, no sign known), `atan2(Y, N)` with `Y`
//! not the zero form (a numeric zero is a coincidence, not a form),
//! and any `N` that is non-negative only in value.
//!
//! **Its twin: `atan2(Y, 0) = ±π/2` for a `Y` positive or negative by its
//! syntax.** The point `(0, Y)` is a quarter turn round either way. Here the
//! sign has to be strict (`manifest::positive`, `manifest::negative`):
//! `atan2(0, 0)` is `0` and no quarter turn. The second operand is the zero
//! form, as the first is above.
//!
//! **The third fold: `sin`/`cos` at an exact half-multiple of π**
//! (`fold_at_half_pi`) — what the branch-stabilized azimuth leaves
//! behind on a definitely-negative frame, where the phase is
//! `atan2(−y, −x) + π` and, once the `atan2` has folded, `π` itself:
//! `cos π = −1`, `sin π = 0`, and the other three quadrants likewise.
//! `π` is the form's own indeterminate, so this is the value of a
//! function at a known constant read off the form; `cos(π/3)` and
//! `π` beside anything else stay atoms.
//!
//! Both A1 folds live under rule D's dial: they are the same rule's
//! posture (a function's range or value at a form the rule can read,
//! no value of any parameter read) and the same measurement's
//! mechanism — the chart's phase is what stood between the plate and
//! its real study, and the two folds together are what takes it.

use std::rc::Rc;
use std::sync::Arc;

use super::form::{Form, Mono, Poly, within};
use super::rational::{Int, Rat};
use super::{INDET_PI, Session, SymOp};

/// The largest `|k|` in `q = k / 2ᵐ` this rule folds.
// work-bound: construction — a larger multiple of an arctangent or an arcsine is not folded; the symbolic question reads it, and what it leaves unproved is built by its other spelling
pub(super) const MAX_MULTIPLE: i128 = 32;

/// **Lowest terms leans on the halving being at LEAST one.** The normal
/// form's soundness argument ([`Form`]'s "why the zero test stays a theorem") covers the denominators this module manufactures
/// by `c₂ = cos(φ/2ʲ) > cos(π/4)`, which holds because every halving
/// this loop performs has `j ≥ 1`; a zeroth halving would put `c₂` at
/// `cos φ`, which `atan`'s range keeps positive but not away from
/// zero, and which is zero at the ends of `asin`'s domain. The number
/// below bounds `j` from ABOVE and is not what that argument needs.
///
/// The most halvings `m` in `q = k / 2ᵐ` this rule folds: the
/// certifier's schedule needs quarter angles at most (`q = i/2` from
/// the carrier's samples and `i/4` from the pushforward's `s·θ/2`), and
/// past that the ring does NOT close — at `m = 3` the fold of
/// `3/8 · atan X` and the angle-addition spelling `1/4 + 1/8` carry the
/// same three `c₂` atoms but the per-node reduction never meets them
/// (R2's note: `3/8 = 1/4 + 1/8` refuses over every box). A fold that
/// cannot be met by its own algebra is a missed cancellation, never a
/// wrong one, but stating a schedule wider than the algebra closes is
/// a claim the code does not keep, so the number is the schedule's.
///
/// **What the minted atoms are keyed on.** `sqrt(1 + X²)` is keyed on
/// the form `1 + X·X` exactly as built here — the un-reduced square —
/// and each half-angle `c₂` on the quotient `(D + C)/(2D)` in lowest
/// terms, `(½D + ½C)/D` — the form the walk itself holds, so the two
/// spellings of one arc mint one atom. A hand-spelled
/// `sqrt(1 + x·x)` over the same `x` shares the atom either way; one
/// spelled with a `sqrt` or a denominator inside `X` mints a different
/// atom and the residual stays NUMERIC (never false: two atoms that
/// are not the same node are two indeterminates).
// work-bound: construction — a finer fraction of an arctangent or an arcsine is not folded; the symbolic question reads it, and what it leaves unproved is built by its other spelling
pub(super) const MAX_HALVINGS: u32 = 2;

/// The inverse function whose multiple an argument is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Inverse {
    Atan,
    Asin,
    /// `atan2`, of a direction whose square is positive by its form.
    Direction,
}

/// An argument form read as `(k / 2ᵐ) · of(X)`, or `k · atan2(Y, X)`.
struct Multiple {
    k: i128,
    m: u32,
    of: Inverse,
    x: Arc<Form>,
    /// `Y`, of a direction alone.
    y: Option<Arc<Form>>,
}

/// `arg` as a [`Multiple`], or `None` where it is not of that shape.
fn read_argument(arg: &Form, sess: &Session) -> Option<Multiple> {
    if arg.poisoned {
        return None;
    }
    let den = arg.den.as_constant()?;
    let [(mono, coeff)] = arg.num.terms() else {
        return None;
    };
    let [(atom, 1)] = mono.as_slice() else {
        return None;
    };
    let info = sess.atoms.get(atom)?;
    let of = match info.op {
        SymOp::Atan => Inverse::Atan,
        SymOp::Asin if sess.rules.trig_of_asin => Inverse::Asin,
        SymOp::Atan2 if sess.rules.trig_of_asin => Inverse::Direction,
        _ => return None,
    };
    // `atan2`'s operands are `(Y, X)`.
    let (x, y) = match of {
        Inverse::Atan | Inverse::Asin => (info.args[0].clone()?, None),
        Inverse::Direction => (info.args[1].clone()?, info.args[0].clone()),
    };
    let q = coeff.mul(&den.recip()?)?;
    // A dyadic rational is `k · 2^e` with an odd `k` and no other
    // denominator (`Rat` keeps its integers odd).
    if !q.den.is_one() {
        return None;
    }
    let Int::Small(k) = q.num else {
        return None;
    };
    // The multiple `k · 2^e` is formed by CHECKED multiplication, never
    // by a shift: `i128::checked_shl` refuses only a shift of 128 or
    // more and WRAPS below that, so a coefficient such as `(2¹²³ + 1) ·
    // 2⁵` read through it came back as `32` and folded — a false
    // theorem, unreachable from any document (a 53-bit product is
    // `Int::Big` and refused above) but a false theorem all the same
    // (M10's closed
    // `rule-d-multiple-reader-wraps-on-a-huge-dyadic-coefficient`;
    // R1's `r1_the_multiple_reader_wraps_on_a_huge_dyadic_coefficient`
    // is the pin). An overflow here is a multiple past every cap, and
    // `None` is the answer.
    let (k, m) = if q.exp2 >= 0 {
        let scale = 2_i128.checked_pow(u32::try_from(q.exp2).ok()?)?;
        (k.checked_mul(scale)?, 0)
    } else {
        (k, q.exp2.unsigned_abs())
    };
    if k.unsigned_abs() > MAX_MULTIPLE.unsigned_abs() || m > MAX_HALVINGS {
        return None;
    }
    // The half of a direction's angle has a cosine of zero at `π`, which
    // is in `atan2`'s range, so nothing here halves one.
    if of == Inverse::Direction && m > 0 {
        return None;
    }
    Some(Multiple { k, m, of, x, y })
}

/// **`sin`/`cos` at an exact half-multiple of π** — the third fold of
/// rule D: an argument form that is exactly `(k/2) · π`, `k` an
/// integer, has `cos = 1, 0, −1, 0` and `sin = 0, 1, 0, −1` by `k mod
/// 4`. The value of a function at a known constant, read off the form
/// (π is the form's own indeterminate, [`INDET_PI`]); no value is
/// read. It is what the branch-stabilized azimuth leaves behind: on a
/// definitely-negative frame the chart's phase is `atan2(−y, −x) + π`,
/// and once the `atan2` has folded to the zero form the phase IS `π`.
/// Any other multiple (`π/3`), or a `π` beside anything else, stays an
/// atom.
///
/// **What this fold depends on.** `INDET_PI` is read as the TRUE π —
/// `cos π = −1` exactly — which is only right because the scalar's
/// `pi()` node is the interval `[fl(π), next_up(fl(π))]`, the 1-ulp
/// enclosure of the real π (`interval.rs`'s constants test pins that
/// `Interval::pi()` has exactly those bounds), so every value the
/// numeric channel ever computes for that node encloses the constant
/// the form folds at. If the node were ever built from the `f64`
/// literal `PI` alone the fold would be a theorem about a number the
/// value never was; `geom-core`'s
/// `tests/m10_10_atan2_interval::the_pi_fold_and_the_interval_pi_enclose_the_same_constant`
/// ties the two.
fn fold_at_half_pi(op: SymOp, arg: &Form) -> Option<Form> {
    if arg.poisoned {
        return None;
    }
    let den = arg.den.as_constant()?;
    let [(mono, coeff)] = arg.num.terms() else {
        return None;
    };
    if mono.as_slice() != [(INDET_PI, 1)] {
        return None;
    }
    // `q = k/2`: a dyadic with at most one halving.
    let q = coeff.mul(&den.recip()?)?;
    if !q.den.is_one() || q.exp2 < -1 {
        return None;
    }
    let Int::Small(n) = q.num else {
        return None;
    };
    // Only `k mod 4` is read, for `k = n · 2^(e+1)` with `n` ODD (`Rat`
    // keeps its integer odd): `e ≥ 1` makes `k` a multiple of 4, `e =
    // 0` makes it `2 mod 4`, and `e = −1` leaves `n` itself. No shift
    // and no product is formed, so the wrap the multiple reader had
    // (`read_argument`) has no counterpart here — and never did, since
    // a wrapped shift preserves the low two bits.
    let k_mod_4 = match q.exp2 {
        _ if n == 0 => 0,
        e if e >= 1 => 0,
        0 => 2,
        _ => n.rem_euclid(4),
    };
    let (c, s) = match k_mod_4 {
        0 => (1, 0),
        1 => (0, 1),
        2 => (-1, 0),
        _ => (0, -1),
    };
    let v = match op {
        SymOp::Sin => s,
        _ => c,
    };
    Some(Form::poly(Poly::constant(Rat::new(v, 1, 0)?)))
}

/// Mints (or finds) the `sqrt` atom over `arg`, recorded in the session
/// so rule A can look its argument back up, and answers its
/// indeterminate id. Payload zero, which is what every `sqrt` node the
/// scalar mints carries, so an expression that spells `sqrt(1 + X²)`
/// itself shares the atom.
///
/// The argument is a form built by the arithmetic, so it is in lowest
/// terms with its scale canonical, as a walked one is: the two
/// spellings of one arc (`c₂`'s `(D + C)/(2·D)` against the walk's
/// `(½D + ½C)/D`) key one atom.
fn sqrt_atom(arg: Form, sess: &mut Session) -> Form {
    // Through rule G's door, like every other `sqrt` in the tier: a
    // root this rule builds by hand and one the walk mints over the
    // same argument have to be one atom, and the door is what makes
    // that structural. `early = true` is this rule's own contract.
    super::root::mint(arg, sess)
}

/// `c · p` for a small integer `c` — [`Poly::scaled`](super::form::Poly::scaled)
/// with the rational built, which is the one home for a polynomial
/// times a constant.
fn scaled(p: &Poly, c: i128) -> Option<Poly> {
    p.scaled(&Rat::new(c, 1, 0)?)
}

/// **The fold**: the closed form of `sin`/`cos` (`op`) at the argument
/// form `arg`, or `None` where the argument is no [`Multiple`] of a
/// foldable shape or the closed form does not fit the session's budget
/// (the caller then keeps the opaque atom — a missed cancellation, never
/// a wrong one).
///
/// # The representation, and why it is the whole of the cost
///
/// `cos ψ` and `sin ψ` are carried as `C / D` and `S / D` over ONE
/// shared denominator `D`, a monomial in the `sqrt` atoms, and the
/// angle-addition recurrence then stays polynomial: `cos((n+1)ψ) =
/// (Cₙ·C − Sₙ·S) / Dⁿ⁺¹`. Built as two independent quotient forms and
/// combined through the ring's own `add`, the two denominators are
/// cross-multiplied at every step because the normal form cancels no
/// common factor, and the seventh multiple of a quarter angle was past
/// the term budget before it was squared — which froze the very
/// `sin²(s·θ/2)` node the pushforward spells. The half-angle step keeps
/// the shape: with `cos(θ/2) = c₂` the atom, `cos(θ/2) = (1 + cos θ) /
/// (2·c₂)` (the half-angle identity `2·cos²(θ/2) = 1 + cos θ`, divided
/// through by the positive `c₂`) and `sin(θ/2) = sin θ / (2·c₂)`, so
/// both numerators stay polynomial and the denominator gains one atom
/// and a factor of two.
pub(super) fn fold(op: SymOp, arg: &Form, sess: &mut Session) -> Option<Form> {
    debug_assert!(matches!(op, SymOp::Sin | SymOp::Cos));
    if let Some(f) = fold_at_half_pi(op, arg) {
        return Some(f);
    }
    let closed = closed_forms(arg, sess)?;
    let out = Form::quotient(
        match op {
            SymOp::Sin => closed.sin.clone(),
            _ => closed.cos.clone(),
        },
        closed.den.clone(),
        sess.cx(true),
    )?;
    // Each quotient is held to the budget on its own, exactly as the
    // two separate folds were.
    within(sess.budget, &out).then_some(out)
}

/// `(cos kψ, sin kψ)` over their shared denominator for one argument
/// form, built ONCE per session: the recurrence yields both at every
/// step, and `sin` and `cos` of one argument are two nodes that used
/// to run it twice (R2's Q7). A budget refusal is memoized too, so the
/// pair fails once.
pub(super) struct Closed {
    cos: Poly,
    sin: Poly,
    den: Poly,
}

/// The closed forms of one argument as held in the session's memo:
/// under the rules and the ring bound they were built under, a refusal
/// included.
pub(super) struct Held {
    rules: super::SymRules,
    bits: u64,
    forms: Option<Rc<Closed>>,
    /// What the build came to, noted again on a hit.
    since: super::form::Since,
}

fn closed_forms(arg: &Form, sess: &mut Session) -> Option<Rc<Closed>> {
    // Keyed by the rules and the ring bound beside the argument, as
    // `Session::reductions` is: a retry attempt builds under its own,
    // and a refusal is kept. The bound stands for the budget too: every
    // attempt at one bound runs under one (`attempt_budget`).
    let (key, rules, bits) = (arg.digest(), sess.rules, super::rational::coeff_bound());
    if let Some(held) = sess
        .trig_closed
        .get(&key)
        .and_then(|held| held.iter().find(|h| h.rules == rules && (h.bits == bits || super::mutant(13))))
    {
        held.since.note();
        return held.forms.clone();
    }
    let before = super::form::Mark::now();
    let built = build_closed_forms(arg, sess).map(Rc::new);
    if super::form::spent_out() && !super::mutant(5) {
        return None;
    }
    sess.trig_closed.entry(key).or_default().push(Held {
        rules,
        bits,
        forms: built.clone(),
        since: before.since(),
    });
    built
}

/// `(cos, sin)` of `φ = of(X)`, or of `2φ` where `doubled`, as the
/// numerators over one denominator.
///
/// The shared denominator stays ONE polynomial even when the root is a
/// quotient: `C/(D·S)` with `S = Sn/Sd` is `C·Sd/(D·Sn)`, so a root with
/// a denominator multiplies the numerators instead of splitting the
/// representation ([`fold`] argues why one shared denominator is the
/// whole of rule D's cost).
fn whole_angle(
    Multiple { of, x, y, .. }: &Multiple,
    doubled: bool,
    sess: &mut Session,
) -> Option<(Poly, Poly, Poly)> {
    let budget = sess.budget;
    let one = Form::poly(Poly::one());
    let square = x.mul(x, sess.cx(true))?;
    match of {
        // cos φ = X/R, sin φ = Y/R, R = sqrt(X² + Y²), over one
        // denominator Dx·Dy·R (module docs, "The angle of a direction").
        Inverse::Direction => {
            let y = y.as_ref()?;
            let both = square.add(&y.mul(y, sess.cx(true))?, sess.cx(true))?;
            if !super::manifest::positive(&both, sess) {
                return None;
            }
            let r = sqrt_atom(both, sess);
            let over = r.den.mul(&x.den, budget)?;
            Some((
                x.num.mul(&y.den, budget)?.mul(&r.den, budget)?,
                y.num.mul(&over, budget)?,
                x.den.mul(&y.den, budget)?.mul(&r.num, budget)?,
            ))
        }
        // cos φ = Dx / (Dx·S), sin φ = N / (Dx·S), S = sqrt(1 + X²).
        Inverse::Atan => {
            let s = sqrt_atom(one.add(&square, sess.cx(true))?, sess);
            Some((
                x.den.mul(&s.den, budget)?,
                x.num.mul(&s.den, budget)?,
                x.den.mul(&s.num, budget)?,
            ))
        }
        Inverse::Asin => {
            let rest = one.add(&square.neg()?, sess.cx(true))?;
            if doubled {
                // cos 2φ = (1 − X²) − X², sin 2φ = 2·sqrt(X²·(1 − X²)).
                let c = rest.add(&square.neg()?, sess.cx(true))?;
                let s = sqrt_atom(square.mul(&rest, sess.cx(true))?, sess);
                return Some((
                    c.num.mul(&s.den, budget)?,
                    scaled(&s.num, 2)?.mul(&c.den, budget)?,
                    c.den.mul(&s.den, budget)?,
                ));
            }
            // cos φ = C, sin φ = N / Dx, C = sqrt(1 − X²).
            let c = sqrt_atom(rest, sess);
            Some((
                x.den.mul(&c.num, budget)?,
                x.num.mul(&c.den, budget)?,
                x.den.mul(&c.den, budget)?,
            ))
        }
    }
}

/// `omega = rest + part`: the two parts, at its first term that is a
/// [`Multiple`] of an arcsine or of a direction's angle and has a closed
/// form. `None` where it has none, or is that term alone.
pub(super) fn split(omega: &Form, sess: &mut Session) -> Option<(Form, Form)> {
    if omega.poisoned || omega.num.terms().len() < 2 {
        return None;
    }
    let per = omega.den.as_constant()?.recip()?;
    let term = |(mono, c): &(Mono, Rat)| Some(Form::poly(Poly::term(mono.clone(), c.mul(&per)?)));
    let mut folds = |t: &Form| {
        read_argument(t, sess).is_some_and(|read| read.of != Inverse::Atan)
            && closed_forms(t, sess).is_some()
    };
    let (at, part) = (omega.num.terms().iter().enumerate())
        .find_map(|(i, t)| term(t).filter(|t| folds(t)).map(|part| (i, part)))?;
    let mut rest = Poly::zero();
    for (i, (mono, c)) in omega.num.terms().iter().enumerate() {
        if i != at {
            rest.insert(mono.clone(), c.mul(&per)?)?;
        }
    }
    Some((Form::poly(rest), part))
}

fn build_closed_forms(arg: &Form, sess: &mut Session) -> Option<Closed> {
    let read = read_argument(arg, sess)?;
    let (mut k, m) = (read.k, read.m);
    let budget = sess.budget;
    // An even multiple of an arcsine of a non-negative `X`, over `2φ`
    // (module docs, "The arcsine").
    let doubled =
        read.of == Inverse::Asin && m == 0 && k % 2 == 0 && super::manifest::nonneg(&read.x, sess);
    if doubled {
        k /= 2;
    }
    let (mut cn, mut sn, mut den) = whole_angle(&read, doubled, sess)?;
    // ψ = φ / 2ᵐ, each halving on the positive branch (module docs):
    // c₂ = sqrt((1 + cos θ) / 2) = sqrt((D + C) / (2·D)), then
    // cos(θ/2) = (D + C) / (2·c₂·D), sin(θ/2) = S / (2·c₂·D).
    for _ in 0..m {
        let lifted = den.add(&cn)?;
        let c2 = sqrt_atom(
            Form::quotient(lifted.clone(), scaled(&den, 2)?, sess.cx(true))?,
            sess,
        );
        cn = lifted.mul(&c2.den, budget)?;
        sn = sn.mul(&c2.den, budget)?;
        den = scaled(&den.mul(&c2.num, budget)?, 2)?;
    }
    // k·ψ by angle addition from (cos 0, sin 0) = (1, 0), every
    // multiple over Dᵏ.
    let (mut ck, mut sk, mut dk) = (Poly::one(), Poly::zero(), Poly::one());
    for _ in 0..k.unsigned_abs() {
        let next_c = ck.mul(&cn, budget)?.add(&sk.mul(&sn, budget)?.neg()?)?;
        let next_s = sk.mul(&cn, budget)?.add(&ck.mul(&sn, budget)?)?;
        ck = next_c;
        sk = next_s;
        dk = dk.mul(&den, budget)?;
    }
    if k < 0 {
        sk = sk.neg()?;
    }
    Some(Closed {
        cos: ck,
        sin: sk,
        den: dk,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::sym::form::Cx;
    use crate::sym::{AtomInfo, SymBudget, SymRules, indet_atom};

    fn budget() -> SymBudget {
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        }
    }

    /// A bare session with the atoms `atan(x)` and `atan2(x, x)` in
    /// it, for the reader to look up.
    fn session_with(x: &Form, atan: u128, atan2: u128) -> Session {
        let mut sess = Session::new(
            budget(),
            SymRules::all(),
            crate::sym::SymRetry::none(),
            None,
        );
        for (id, op) in [(atan, SymOp::Atan), (atan2, SymOp::Atan2)] {
            sess.atoms.insert(
                id,
                AtomInfo {
                    op,
                    payload: 0,
                    args: [Some(Arc::new(x.clone())), Some(Arc::new(x.clone())), None],
                },
            );
        }
        sess
    }

    /// **A closed form refused under one ring bound is not the answer
    /// under another.** `sin` and `cos` of `¾·atan X` asked first at a
    /// ring bound of one bit, where the build refuses, and then at the
    /// ring's own bound, where it builds: a retry attempt runs its walks
    /// at its own bound and under its own rules, and what it built or
    /// was refused is its own.
    ///
    /// Mutant: a memo keyed by the argument alone serves the first
    /// ask's refusal to the second.
    #[test]
    fn a_closed_form_is_held_under_the_rules_and_ring_bound_it_was_built_under() {
        let x = Form::poly(Poly::indet(7));
        let atan = indet_atom(SymOp::Atan.tag(), 0, &[x.digest()]);
        let atan2 = indet_atom(SymOp::Atan2.tag(), 0, &[x.digest(), x.digest()]);
        let mut sess = session_with(&x, atan, atan2);
        let mut arg = Poly::zero();
        arg.insert(vec![(atan, 1)], Rat::new(3, 4, 0).unwrap())
            .unwrap();
        let arg = Form::poly(arg);
        let narrow =
            crate::sym::rational::with_coeff_bound(1, || closed_forms(&arg, &mut sess).is_some());
        assert!(!narrow, "at one bit the build refuses");
        let before = super::super::form::Mark::now();
        assert!(crate::sym::rational::with_coeff_bound(1, || {
            closed_forms(&arg, &mut sess).is_none()
        }));
        assert!(
            before.lost().stopped,
            "and the memo's refusal notes the bound again"
        );
        assert!(
            closed_forms(&arg, &mut sess).is_some(),
            "at the ring's own bound it builds, whatever was refused before"
        );
    }

    /// **A hit comes to what the build came to at a wider ring**, and one
    /// that ran out of its allowance is not held: it may be half done. Red
    /// with a hit that notes no work, and with the build held.
    #[test]
    fn a_closed_forms_work_is_noted_on_a_hit_and_half_a_one_is_not_held() {
        use super::super::form::{Allowance, Mark};
        let x = Form::poly(Poly::indet(7));
        let atan = indet_atom(SymOp::Atan.tag(), 0, &[x.digest()]);
        let atan2 = indet_atom(SymOp::Atan2.tag(), 0, &[x.digest(), x.digest()]);
        let mut sess = session_with(&x, atan, atan2);
        let mut arg = Poly::zero();
        arg.insert(vec![(atan, 1)], Rat::new(3, 4, 0).unwrap())
            .unwrap();
        let arg = Form::poly(arg);
        crate::sym::rational::with_coeff_bound(1024, || {
            let mut work = || {
                let before = Mark::now();
                let built = closed_forms(&arg, &mut sess).is_some();
                (built, before.since().spent)
            };
            {
                let _none = Allowance::of(0);
                assert!(!work().0);
            }
            let first = work();
            assert!(first.0 && first.1 > 0, "{first:?}");
            assert_eq!(work(), first);
        });
    }

    /// The argument reader takes exactly `q · atan(X)` with a dyadic
    /// `q` in range, and nothing else.
    #[test]
    fn the_argument_reader_is_exact() {
        let x = Form::poly(Poly::indet(7));
        let atan = indet_atom(SymOp::Atan.tag(), 0, &[x.digest()]);
        let atan2 = indet_atom(SymOp::Atan2.tag(), 0, &[x.digest(), x.digest()]);
        let sess = session_with(&x, atan, atan2);
        let scaled = |id: u128, c: Rat| {
            let mut p = Poly::zero();
            p.insert(vec![(id, 1)], c).unwrap();
            Form::poly(p)
        };
        let q = |n, d| Rat::new(n, d, 0).unwrap();
        let read = |f: &Form| read_argument(f, &sess).map(|read| (read.k, read.m));
        assert_eq!(read(&scaled(atan, q(3, 4))), Some((3, 2)), "3/4 · atan X");
        assert_eq!(read(&scaled(atan, q(2, 1))), Some((2, 0)), "2 · atan X");
        assert_eq!(read(&scaled(atan, q(-1, 2))), Some((-1, 1)), "−½ · atan X");
        // `atan(X) / 2` spelled as a quotient with a constant
        // denominator is the same argument.
        let over_two = scaled(atan, q(1, 1))
            .mul(
                &Form::poly(Poly::constant(q(2, 1)))
                    .recip(Cx::plain(budget()))
                    .unwrap(),
                Cx::plain(budget()),
            )
            .unwrap();
        assert_eq!(read(&over_two), Some((1, 1)), "atan(X) / 2");
        assert!(
            read(&scaled(atan, q(1, 3))).is_none(),
            "atan(X)/3 is not dyadic and never folds"
        );
        assert_eq!(read(&scaled(atan2, q(-3, 1))), Some((-3, 0)), "−3 · atan2");
        assert!(
            read(&scaled(atan2, q(1, 2))).is_none(),
            "a direction's angle is never halved"
        );
        let plus_c = scaled(atan, q(1, 2))
            .add(&Form::poly(Poly::one()), Cx::plain(budget()))
            .unwrap();
        assert!(
            read(&plus_c).is_none(),
            "½·atan(X) + 1 has two terms and never folds"
        );
        let squared = scaled(atan, q(1, 1))
            .mul(&scaled(atan, q(1, 1)), Cx::plain(budget()))
            .unwrap();
        assert!(
            read(&squared).is_none(),
            "atan(X)² is degree two and never folds"
        );
        let too_many = scaled(
            atan,
            Rat::new(1, 1, -(i32::try_from(MAX_HALVINGS).unwrap() + 1)).unwrap(),
        );
        assert!(read(&too_many).is_none(), "past MAX_HALVINGS nothing folds");
        let too_big = scaled(atan, q(MAX_MULTIPLE + 1, 1));
        assert!(read(&too_big).is_none(), "past MAX_MULTIPLE nothing folds");
    }
}
