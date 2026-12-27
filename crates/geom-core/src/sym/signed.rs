//! **The decision read, and the one door a value comes through**
//! ([`SymRules::decision_read`]): the arm a `Select` takes where its
//! decision's sign is certified over the leaf's box, and the arm
//! `min`/`max` takes, which is the same read (`max(A, B)` IS
//! `select(B − A, A, B)`). One read, one enclosure, and this module is
//! the whole of how the FORMS read a value; the one other reader of
//! the brackets is the point reading ([`point`](crate::sym::point)), which a
//! decision asks before the tier and which builds no form. It also
//! holds the exact
//! polynomial square root (`poly_sqrt`), which reads no value.
//!
//! # What is read, and through which door
//!
//! Nothing at the lane scalar. The session records, per document
//! parameter, the `f64` BRACKET the analysis box handed it
//! ([`Sym::param_over`](super::Sym::param_over) — the caller that mints
//! a parameter axis already holds `(lo, hi)` as two `f64`s), and the
//! decision is enclosed over those brackets in the always-compiled,
//! outward-rounded [`Interval`](crate::interval::Interval). No type is
//! punned, no feature is gated, no bound is added. The enclosure goes
//! through the session's atoms (`enclose_deep`): a `sqrt`, `abs`, `min`
//! or `max` atom is entered and its argument enclosed in turn, to
//! `ENCLOSE_DEPTH` levels, and so is a trigonometric atom of a constant
//! (`enclose_indet`). An opaque real, a place, a frozen node, any
//! other atom, or an atom past that depth is not enclosable, and the
//! read declines: a place is an unknown to the identity test, which
//! asks this read. The read door's form enclosure (`enclose_form`,
//! the module's other reader) encloses a place at the number its node
//! carries, finding the node by the indeterminate, which is its id.
//!
//! # Why a zero through it is E12's claim
//!
//! E12's claim is a zero at every value where the construction takes
//! the decisions it took. At an EXACT witness ([`crate::Witness`]) the
//! construction's comparison is a certified sign of the same real the
//! read encloses, so a certified read answers which arm the
//! construction takes at every point of the box: the form with the
//! node replaced by that arm is equal to the node wherever the
//! construction takes that decision, and a zero reached through it is
//! a zero there. At an inexact witness (`f64`, a probe) the
//! construction compares a ROUNDED value, which can sit on the other
//! side of zero from the exact one, so the read's arm need not be the
//! construction's; there the session never asks the read (`combine`'s
//! `read`, behind `Session::witness`). A bracket that straddles zero,
//! or a refused one, takes no arm; the node stays an atom and the
//! numeric channel answers, which is the conservative direction.
//!
//! # Where it runs
//!
//! Per node, in the EARLY memo only (`super::early_form`), never in the
//! plain form, and behind every value-free fold at its node. It answers
//! at the node: a parent that would have cancelled two equal nodes as
//! one atom sees the arms instead, and the cancellation is reached
//! through them.

use crate::real::Bounds;
use core::cell::RefCell;
use core::f64::consts::PI;

use super::form::{Form, Mono, Poly, leading, mono_div, trailing};
use super::rational::Rat;
use super::{AtomInfo, INDET_PI, IndetMap, Session, SymBudget, SymOp, manifest};
use crate::interval::Interval;
use crate::interval::certification::Certification;
use crate::real;

/// The most terms a candidate root may grow to before `poly_sqrt` gives
/// up: a real residual's root is a handful of terms, and the bound keeps
/// a non-square polynomial from being chased term by term.
// work-bound: construction — a polynomial whose root has more terms stays under its `sqrt`; the symbolic question reads it, and what it leaves unproved is built by its other spelling
const ROOT_TERMS: usize = 64;

/// Every indeterminate id of `p`, sorted.
fn ids_of(p: &Poly) -> Vec<u128> {
    let mut ids: Vec<u128> = p.monos().flat_map(|m| m.iter().map(|(i, _)| *i)).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// The monomial whose square is `m`, if every exponent is even.
fn mono_sqrt(m: &Mono) -> Option<Mono> {
    m.iter()
        .map(|&(i, e)| (e % 2 == 0).then_some((i, e / 2)))
        .collect()
}

/// **The exact polynomial square root**: `Some(r)` with `r² == x` as
/// polynomials over the rationals, or `None` where `x` is not a perfect
/// square (or the search runs past its bounds). The classical leading-
/// term recurrence: the root's leading term is the root of `x`'s
/// leading term, and each further term is the leading term of the
/// remainder `x − r²` divided by twice the root's leading term. Under a
/// monomial order the recurrence is unique, so `r² == x` at the end is
/// both necessary and sufficient, and it is checked rather than
/// assumed.
///
/// Cost matters here more than anywhere else in the tier: this runs at
/// EVERY `sqrt` node of the early walk, and nearly every argument is
/// not a square. So the non-squares are turned away cheaply — the
/// trailing term must be a square too (a necessary condition that
/// costs one coefficient root), the root can never carry more terms
/// than `x` (`r²`'s terms `lead(r)·t` are distinct for distinct `t`),
/// and the remainder is updated incrementally (`−2·r·t − t²` per new
/// term `t`) rather than re-squared.
pub(super) fn poly_sqrt(x: &Poly, budget: SymBudget) -> Option<Poly> {
    if x.is_zero() {
        return Some(Poly::zero());
    }
    let ids = ids_of(x);
    let (lm, lc) = leading(x)?;
    let r0m = mono_sqrt(lm)?;
    let r0c = lc.sqrt_exact()?;
    // The trailing term of a square is the square of the root's
    // trailing term: an odd exponent or a non-square coefficient there
    // settles it without building anything.
    let (tm, tc) = trailing(x)?;
    mono_sqrt(tm)?;
    tc.sqrt_exact()?;
    // And a square polynomial takes a square VALUE at every rational
    // point: one evaluation at small odd integers turns away nearly
    // every non-square before the recurrence is run at all (a
    // non-square that happens to evaluate to a square there is merely
    // handed on to the recurrence, which is exact).
    if !is_square_at_a_point(x, &ids) {
        return None;
    }
    let twice = r0c.add(&r0c)?;
    let mut root = Poly::zero();
    root.insert(r0m.clone(), r0c.clone())?;
    let mut rem = x.add(
        &Poly::constant(r0c.mul(&r0c)?)
            .mul(&mono_poly(&r0m, 2), budget)?
            .neg()?,
    )?;
    let cap = x.terms().len().min(ROOT_TERMS);
    while !rem.is_zero() {
        if root.terms().len() >= cap {
            return None;
        }
        let (tm, tc) = leading(&rem)?;
        let nm = mono_div(tm, &r0m)?;
        let nc = tc.mul(&twice.recip()?)?;
        // rem -= 2·root·t + t²
        let t = Poly::term(nm.clone(), nc.clone());
        let two_root_t = root
            .mul(&t, budget)?
            .mul(&Poly::constant(Rat::new(2, 1, 0)?), budget)?;
        rem = rem.add(&two_root_t.neg()?)?;
        rem = rem.add(&t.mul(&t, budget)?.neg()?)?;
        root.insert(nm, nc)?;
    }
    Some(root)
}

/// Whether `x` evaluates to a perfect-square rational at the point
/// `id_k = 2k + 3` — a necessary condition for `x` to be a square
/// polynomial, checked in exact arithmetic.
fn is_square_at_a_point(x: &Poly, ids: &[u128]) -> bool {
    let value_of = |id: u128| -> i128 {
        let k = ids.iter().position(|i| *i == id).unwrap_or(0);
        2 * k as i128 + 3
    };
    let mut acc = Rat::zero();
    for (m, c) in x.terms() {
        let mut term = c.clone();
        for &(id, e) in m {
            let v = value_of(id);
            let mut pw = 1i128;
            for _ in 0..e.min(40) {
                pw = match pw.checked_mul(v) {
                    Some(p) => p,
                    None => return true,
                };
            }
            if e > 40 {
                return true;
            }
            term = match term.mul(&Rat::new(pw, 1, 0).unwrap_or_else(Rat::one)) {
                Some(t) => t,
                None => return true,
            };
        }
        acc = match acc.add(&term) {
            Some(a) => a,
            None => return true,
        };
    }
    acc.sqrt_exact().is_some()
}

/// The monomial `m^e` as a polynomial with coefficient one.
fn mono_poly(m: &Mono, e: u32) -> Poly {
    Poly::term(m.iter().map(|&(i, k)| (i, k * e)).collect(), Rat::one())
}

/// A rational coefficient as a certification enclosure ([`Rat::f64_bracket`]):
/// refused where the value is out of `f64`'s range rather than a flushed
/// zero, which would not be conservative.
fn rat_enclosure(c: &Rat) -> Interval {
    match c.f64_bracket() {
        Some((lo, hi)) => Interval::from_bounds(lo, hi),
        None => Interval::refused(),
    }
}

// ------------------------------------------------------------------
// The DECISION READ (DECIDE-3): the arm the decision door and
// `min`/`max` take where the comparison is certified over the box.
// ------------------------------------------------------------------

/// π to the ring's own rounding — the one spelling, read by every
/// enclosure this module builds.
fn pi_bracket() -> Interval {
    Interval::from_bounds(PI.next_down(), PI.next_up())
}

/// How many atom levels the deep enclosure descends before it declines.
/// A frame's conditioning floor nests a `min` over a `max` over an
/// `abs` over a `sqrt` over the normal's own root — four — and the
/// candidate norms of a tilted frame add two more; past that the cost
/// of one node's read is the cost of a sub-tree, and declining is the
/// conservative direction.
// work-bound: unsettled — a sign nested deeper is left unread, and whether reading it can lose a proof is not known (work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own)
const ENCLOSE_DEPTH: usize = 8;

fn ring_abs(x: Interval) -> Interval {
    match x.ends() {
        None => x,
        Some(e) if e.lo() >= 0.0 => x,
        Some(e) if e.hi() <= 0.0 => -x,
        Some(e) => Interval::from_bounds(0.0, e.mag()),
    }
}

fn ring_min(a: Interval, b: Interval) -> Interval {
    let Some((a, b)) = a.ends().zip(b.ends()) else {
        return Interval::refused();
    };
    Interval::from_bounds(a.lo().min(b.lo()), a.hi().min(b.hi()))
}

fn ring_max(a: Interval, b: Interval) -> Interval {
    let Some((a, b)) = a.ends().zip(b.ends()) else {
        return Interval::refused();
    };
    Interval::from_bounds(a.lo().max(b.lo()), a.hi().max(b.hi()))
}

/// What each trigonometric atom reads as a constant, by the level it is
/// read at: `None` where it was not asked there, else the enclosure, a
/// decline included. The level is in the key because the descent is capped
/// ([`ENCLOSE_DEPTH`]), so a kept answer is the one that reading again would
/// give. No entry reads a bracket: an atom that reaches one declines, over
/// every box. Without it a decision whose form holds one constant in many of
/// its terms encloses it once a term.
pub(super) type Constants = RefCell<IndetMap<[Option<Option<Interval>>; ENCLOSE_DEPTH]>>;

/// The atoms an enclosure enters, and what it keeps of the constants among
/// them.
#[derive(Clone, Copy)]
struct Atoms<'a> {
    records: &'a IndetMap<AtomInfo>,
    constants: &'a Constants,
}

impl<'a> Atoms<'a> {
    fn of(sess: &'a Session) -> Self {
        Self {
            records: &sess.atoms,
            constants: &sess.constants,
        }
    }
}

/// The enclosure of one indeterminate: a parameter's bracket, `π`, a
/// `sqrt`/`abs`/`min`/`max` ATOM over arguments this function can enclose
/// in turn, or a trigonometric atom that is a CONSTANT. `None` for
/// anything else — an opaque real, a frozen node, a `select` — because an
/// indeterminate with no bracket has no enclosure, and a guess would be a
/// value the tier is not entitled to.
///
/// **No sign of a function comes off the box.** A trigonometric atom's
/// argument is enclosed over an EMPTY parameter table, with places
/// unknown, so an argument that reaches a parameter, a place or an opaque
/// value declines, and what is enclosed is one real, the same at every
/// member: `atan 1` answers a decision, `atan p` never does. An argument
/// whose enclosure leaves the function's domain or holds a point where it
/// has no value (`acos` past one, `tan` at a pole, `atan2` at the origin)
/// is not certified and declines. One across `atan2`'s cut reads the whole
/// turn, which holds the value whichever side it is on.
fn enclose_indet(
    id: u128,
    params: &IndetMap<(f64, f64)>,
    atoms: Atoms<'_>,
    places: Places<'_>,
    depth: usize,
) -> Option<Interval> {
    if id == INDET_PI {
        return Some(pi_bracket());
    }
    if let Some(&(lo, hi)) = params.get(&id) {
        return Some(Interval::from_bounds(lo, hi));
    }
    if let Places::Read(sess) = places
        && let Some(node) = sess.node_of(super::SymId(id))
        && matches!(node.op, SymOp::Numbered(_))
        && let Some(x) = node.held_number()
    {
        return Some(Interval::from_bounds(x, x));
    }
    if depth >= ENCLOSE_DEPTH {
        #[cfg(feature = "sym-profile-testing")]
        super::profile::read_note(|| "depth exhausted".into());
        return None;
    }
    let Some(atom) = atoms.records.get(&id) else {
        #[cfg(feature = "sym-profile-testing")]
        super::profile::read_note(|| {
            format!(
                "unbracketed@{depth} no atom (an opaque value, a place, or a parameter under a function)"
            )
        });
        return None;
    };
    #[cfg(feature = "sym-profile-testing")]
    super::profile::read_entered(depth + 1);
    let arg = |k: usize| argument(atom, k, params, atoms, places, depth);
    let out = match atom.op {
        // A domain restriction, not an outside fact: the tier's `sqrt` is
        // `Real::sqrt` of the lane value, which has no real value below zero
        // (NaN at f64, refused at `Interval`), so the atom's real lies over
        // the radicand's non-negative part alone and enclosing only that part
        // encloses every value the atom can take.
        SymOp::Sqrt => arg(0)?.clamped_to(0.0, f64::INFINITY).sqrt(),
        SymOp::Abs => ring_abs(arg(0)?),
        SymOp::Min => ring_min(arg(0)?, arg(1)?),
        SymOp::Max => ring_max(arg(0)?, arg(1)?),
        SymOp::Sin
        | SymOp::Cos
        | SymOp::Tan
        | SymOp::Asin
        | SymOp::Acos
        | SymOp::Atan
        | SymOp::Atan2 => return function_of_a_constant(id, atom, atoms, depth),
        _ => {
            #[cfg(feature = "sym-profile-testing")]
            super::profile::read_note(|| format!("unbracketed@{depth} {:?}", atom.op));
            return None;
        }
    };
    #[cfg(feature = "sym-profile-testing")]
    if !out.is_certified() {
        super::profile::read_note(|| format!("poison@{depth}"));
    }
    out.is_certified().then_some(out)
}

/// The enclosure of `atom`'s argument `k`, one level down.
fn argument(
    atom: &AtomInfo,
    k: usize,
    params: &IndetMap<(f64, f64)>,
    atoms: Atoms<'_>,
    places: Places<'_>,
    depth: usize,
) -> Option<Interval> {
    let Some(f) = atom.args[k].as_deref() else {
        #[cfg(feature = "sym-profile-testing")]
        super::profile::read_note(|| format!("unbracketed@{depth} {:?} arity", atom.op));
        return None;
    };
    enclose_form_deep(f, params, atoms, places, depth + 1)
}

/// The enclosure of the trigonometric atom `id` where it is a constant
/// ([`enclose_indet`] says what that is), read once a level and kept
/// ([`Constants`]).
fn function_of_a_constant(
    id: u128,
    atom: &AtomInfo,
    atoms: Atoms<'_>,
    depth: usize,
) -> Option<Interval> {
    let kept = atoms.constants.borrow().get(&id).and_then(|k| k[depth]);
    let read = kept.unwrap_or_else(|| {
        let no_params = IndetMap::default();
        let arg = |k: usize| argument(atom, k, &no_params, atoms, Places::Unknown, depth);
        let read = (|| {
            Some(match atom.op {
                SymOp::Sin => real::Real::sin(arg(0)?),
                SymOp::Cos => real::Real::cos(arg(0)?),
                SymOp::Tan => real::Real::tan(arg(0)?),
                SymOp::Asin => real::Real::asin(arg(0)?),
                SymOp::Acos => real::Real::acos(arg(0)?),
                SymOp::Atan => real::Real::atan(arg(0)?),
                _ => real::Real::atan2(arg(0)?, arg(1)?),
            })
        })();
        let read = read.filter(|e| e.is_certified());
        let mut constants = atoms.constants.borrow_mut();
        constants.entry(id).or_default()[depth] = Some(read);
        read
    });
    #[cfg(feature = "sym-profile-testing")]
    if read.is_none() {
        super::profile::read_note(|| format!("unbracketed@{depth} {:?}", atom.op));
    }
    read
}

fn enclose_deep(
    p: &Poly,
    params: &IndetMap<(f64, f64)>,
    atoms: Atoms<'_>,
    places: Places<'_>,
    depth: usize,
) -> Option<Interval> {
    let mut acc = Interval::zero();
    for (m, c) in p.terms() {
        let mut term = rat_enclosure(c);
        for &(id, e) in m {
            let x = enclose_indet(id, params, atoms, places, depth)?;
            let Ok(e) = i32::try_from(e) else {
                #[cfg(feature = "sym-profile-testing")]
                super::profile::read_note(|| format!("exponent@{depth}"));
                return None;
            };
            term = term * x.powi(e);
        }
        acc = acc + term;
    }
    #[cfg(feature = "sym-profile-testing")]
    if !acc.is_certified() {
        super::profile::read_note(|| format!("poison@{depth}"));
    }
    acc.is_certified().then_some(acc)
}

fn enclose_form_deep(
    f: &Form,
    params: &IndetMap<(f64, f64)>,
    atoms: Atoms<'_>,
    places: Places<'_>,
    depth: usize,
) -> Option<Interval> {
    if f.poisoned {
        #[cfg(feature = "sym-profile-testing")]
        super::profile::read_note(|| format!("poisoned argument@{depth}"));
        return None;
    }
    let q = enclose_deep(&f.num, params, atoms, places, depth)?
        / enclose_deep(&f.den, params, atoms, places, depth)?;
    #[cfg(feature = "sym-profile-testing")]
    if !q.is_certified() {
        super::profile::read_note(|| format!("poison@{depth}"));
    }
    q.is_certified().then_some(q)
}

/// **A form's enclosure** over the session's brackets, through its atoms:
/// the read door's methods past its first-order one, which ask it of a
/// margin's normal form and of its early one (`sym::read`). The same
/// enclosure the decision read takes of a `select`'s decision, of a
/// whole form, but that a place reads as its point here (the door
/// reads over the box that chose it), where the decision read, which
/// the identity test asks, finds it unbracketed; `None` where an atom
/// is not enclosable.
pub(super) fn enclose_form(f: &Form, sess: &Session) -> Option<Interval> {
    enclose_form_deep(f, &sess.params, Atoms::of(sess), Places::Read(sess), 0)
}

/// Whether an enclosure reads a place ([`SymOp::Numbered`]) as its number:
/// the read door's form enclosure does, finding the node by its
/// indeterminate (the node's id) in the session's expression table, which
/// the drive's memo serves too; the decision read, which the identity
/// test asks, does not, so the identity test reads no value of a place.
#[derive(Clone, Copy)]
enum Places<'a> {
    Read(&'a Session),
    Unknown,
}

/// `p` with every manifestly POSITIVE indeterminate of its content
/// divided out. A factor that is `> 0` wherever it has a value moves
/// neither the sign of the product nor its zero set, and dividing it
/// out is what lets a decision whose halves are dressed in norms be
/// read from the polynomial underneath.
fn strip_positive_content(p: &Poly, sess: &Session) -> Poly {
    // The normal form's content split, asked rather than re-derived: the
    // monomial every term is divisible by, then the division. What is
    // this rule's own is the middle line — keeping only the factors
    // whose sign the form settles.
    let mut common = super::form::content(p);
    common.retain(|&(id, _)| manifest::indet_positive(id, sess));
    if common.is_empty() {
        return p.clone();
    }
    super::form::divide(p, &common).unwrap_or_else(|| p.clone())
}

/// **The decision read** for `Select(d, when_le, when_gt)`:
/// `Some(true)` where `d ≤ 0` is CERTIFIED at every point of the box,
/// `Some(false)` where `d > 0` is, `None` otherwise (straddling,
/// poisoned, or not enclosable).
///
/// **`d ≤ 0` is read as `d < 0` in practice, and that is a property of
/// the instrument, not of the rule.** The enclosure is outwardly
/// rounded and a rational coefficient is padded to an `f64` bracket
/// ([`rat_enclosure`]), so an exact `d = 0` at the tie comes back as a
/// bracket that touches zero from both sides and the read declines.
/// The door's own comparison is `≤`, and a tie the read declined is
/// answered by the numeric channel exactly as it was before the read
/// existed: a missed discharge, never a wrong arm. Sharpening it would
/// take an exact rational enclosure at the tie, which is a different
/// instrument. Manifestly positive factors are
/// stripped from both halves first: the sign of `P/Q` with `Q > 0` is
/// the sign of `P`, and so is its zero set.
pub(super) fn decision(d: &Form, sess: &Session) -> Option<bool> {
    #[cfg(feature = "sym-profile-testing")]
    let (t0, mark) = (super::profile::clock(), super::profile::read_enclose_mark());
    let out = read_decision(d, sess);
    #[cfg(feature = "sym-profile-testing")]
    if let Some(t0) = t0 {
        let spent = t0.elapsed();
        let class = instrument::classify(d, sess, out.is_some());
        super::profile::read_done(spent, mark, d.digest(), &class);
    }
    out
}

fn read_decision(d: &Form, sess: &Session) -> Option<bool> {
    if d.poisoned {
        return None;
    }
    let enclose = |p: &Poly| {
        #[cfg(feature = "sym-profile-testing")]
        let t0 = super::profile::clock();
        let stripped = strip_positive_content(p, sess);
        #[cfg(feature = "sym-profile-testing")]
        super::profile::read_strip(t0);
        #[cfg(feature = "sym-profile-testing")]
        let t0 = super::profile::clock();
        let e = enclose_deep(&stripped, &sess.params, Atoms::of(sess), Places::Unknown, 0);
        #[cfg(feature = "sym-profile-testing")]
        super::profile::read_enclose(t0);
        e.map(|e| square_tightened(&stripped, e, sess))
    };
    let den = enclose(&d.den)?.ends()?;
    let den_positive = if manifest::positive(&Form::poly(d.den.clone()), sess) || den.lo() > 0.0 {
        true
    } else if den.hi() < 0.0 {
        false
    } else {
        return None;
    };
    let num = enclose(&d.num)?.ends()?;
    if (num.hi() <= 0.0 && den_positive) || (num.lo() >= 0.0 && !den_positive) {
        return Some(true);
    }
    if (num.lo() > 0.0 && den_positive) || (num.hi() < 0.0 && !den_positive) {
        return Some(false);
    }
    None
}

/// `e`, the term-by-term enclosure of `p`, met, where it straddles zero
/// and `p` is a perfect square (`poly_sqrt`), with the square of its
/// root's enclosure: both enclose `p`, so their meet
/// ([`Certification::meet_sound`]) is never looser than either and
/// still sound. The sum read monomial by monomial counts each
/// indeterminate once per term, and a square's cross terms then cancel
/// nothing (`1/16 + x/2 + x²` reads `[−0.0175, 0.088]` over
/// `x ∈ [−0.16, 0]`, `(1/4 + x)²` reads `[0.0081, 0.0625]`).
fn square_tightened(p: &Poly, e: Interval, sess: &Session) -> Interval {
    if e.ends().is_none_or(|e| e.lo() >= 0.0 || e.hi() <= 0.0) {
        return e;
    }
    poly_sqrt(p, sess.budget)
        .and_then(|root| enclose_deep(&root, &sess.params, Atoms::of(sess), Places::Unknown, 0))
        .map_or(e, |root| e.meet_sound(root.powi(2)))
}

/// **The certified ORDER read** at `min`/`max` — `max(A, B)` IS
/// `select(B − A, A, B)`, so the arm is the same read: the one the
/// comparison `A ≤ B` picks wherever that comparison is certified over
/// the box. `None` where it is not. The read door takes the arm by the same
/// rule, off its first-order forms (`read::node`, at `Min` and `Max`).
pub(super) fn order(op: SymOp, a: &Form, b: &Form, sess: &Session) -> Option<Form> {
    #[cfg(feature = "sym-profile-testing")]
    let t0 = super::profile::clock();
    let diff = b.neg().and_then(|nb| a.add(&nb, sess.cx(true)));
    #[cfg(feature = "sym-profile-testing")]
    super::profile::read_order(t0, diff.as_ref().is_none_or(|d| d.poisoned));
    let diff = diff?;
    if diff.poisoned {
        return None;
    }
    #[cfg(feature = "sym-profile-testing")]
    super::profile::read_in_order(true);
    let le = decision(&diff, sess);
    #[cfg(feature = "sym-profile-testing")]
    super::profile::read_in_order(false);
    match (op, le?) {
        (SymOp::Max, true) | (SymOp::Min, false) => Some(b.clone()),
        (SymOp::Max, false) | (SymOp::Min, true) => Some(a.clone()),
        _ => None,
    }
}

/// The read's INSTRUMENT (`sym-profile-testing` only): why one call of
/// [`decision`] declined, whether an id-walk over its two halves could
/// have said so before enclosing, and how deep its enclosure reaches.
/// It re-encloses what the read enclosed, reads the refusal the
/// enclosure noted at its own arms (`profile::read_note`), and decides
/// nothing.
#[cfg(feature = "sym-profile-testing")]
mod instrument {
    use super::super::profile::{ReadClass, read_classifying, read_noted};
    use super::super::{Session, manifest};
    use super::{Atoms, Form, Interval, Places, Poly, enclose_deep, strip_positive_content};
    use crate::real::Bounds;

    /// One half re-enclosed: the enclosure, the refusal it noted, and
    /// the deepest atom level it entered.
    fn half(p: &Poly, sess: &Session) -> (Option<Interval>, Option<String>, usize) {
        read_classifying(true);
        let e = enclose_deep(p, &sess.params, Atoms::of(sess), Places::Unknown, 0);
        let (note, deepest) = read_noted();
        read_classifying(false);
        (e, note, deepest)
    }

    /// Whether a refusal is one an id-walk sees without an interval.
    fn structural(note: Option<&String>) -> bool {
        note.is_some_and(|c| {
            c.starts_with("unbracketed") || c.starts_with("depth") || c.starts_with("poisoned")
        })
    }

    pub(in super::super) fn classify(d: &Form, sess: &Session, settled: bool) -> ReadClass {
        if d.poisoned {
            return ReadClass {
                cause: Some("poisoned form".into()),
                prepass: false,
                depth: None,
            };
        }
        let (de, dn, dd) = half(&strip_positive_content(&d.den, sess), sess);
        let (ne, nn, nd) = half(&strip_positive_content(&d.num, sess), sess);
        let prepass = structural(dn.as_ref()) || structural(nn.as_ref());
        let depth = (de.is_some() && ne.is_some()).then_some(dd.max(nd));
        if settled {
            return ReadClass {
                cause: None,
                prepass,
                depth,
            };
        }
        // The read's own order: the denominator's half first, and its
        // sign before the numerator is looked at.
        let unnoted = || "unnoted".to_owned();
        let cause = match de {
            None => dn.unwrap_or_else(unnoted),
            Some(dv) => {
                let signed = manifest::positive(&Form::poly(d.den.clone()), sess)
                    || dv.ends().is_some_and(|dv| dv.lo() > 0.0 || dv.hi() < 0.0);
                if !signed {
                    "straddle (den)".into()
                } else if ne.is_none() {
                    nn.unwrap_or_else(unnoted)
                } else {
                    "straddle (num)".into()
                }
            }
        };
        ReadClass {
            cause: Some(cause),
            prepass,
            depth,
        }
    }

    /// **Every refusal of the enclosure is noted, and named as the
    /// enclosure made it** — at the shapes a decision form carries: an
    /// opaque id at the top, a root chain either side of the cap over a
    /// bracketed or an opaque leaf, `abs`, both arguments of
    /// `min`/`max`, a missing argument, an unbracketed id in an
    /// argument's DENOMINATOR, a poisoned argument, a root of a
    /// negative bracket, and an atom no enclosure reaches. A refusal
    /// arm without its note reds here as `None`.
    #[cfg(test)]
    #[allow(clippy::unwrap_used)]
    mod tests {
        use std::sync::Arc;

        use super::super::super::profile::{read_classifying, read_noted};
        use super::super::super::{AtomInfo, IndetMap, SymOp};
        use super::super::{Atoms, Constants, ENCLOSE_DEPTH, Form, Poly, enclose_deep};

        const PARAM: u128 = 1;
        const NEG: u128 = 2;
        const OPAQUE: u128 = 999;
        const TOP: u128 = 7;

        fn f(id: u128) -> Option<Arc<Form>> {
            Some(Arc::new(Form::poly(Poly::indet(id))))
        }

        /// `k` nested `sqrt` atoms over `leaf`, ids `100 ..`; answers
        /// the outermost.
        fn chain(atoms: &mut IndetMap<AtomInfo>, k: usize, leaf: u128) -> u128 {
            let mut inner = leaf;
            for i in 0..k {
                let id = 100 + i as u128;
                atoms.insert(
                    id,
                    AtomInfo {
                        op: SymOp::Sqrt,
                        payload: 0,
                        args: [f(inner), None, None],
                    },
                );
                inner = id;
            }
            inner
        }

        /// One atom at the top: what it is, its op, its arguments, and
        /// the note its enclosure must make (`None`: it encloses).
        type AtTop<'a> = (&'a str, SymOp, [Option<Arc<Form>>; 3], Option<&'a str>);

        fn noted(
            p: &Poly,
            params: &IndetMap<(f64, f64)>,
            atoms: &IndetMap<AtomInfo>,
        ) -> (bool, Option<String>, usize) {
            read_classifying(true);
            let atoms = Atoms {
                records: atoms,
                constants: &Constants::default(),
            };
            let e = enclose_deep(p, params, atoms, super::Places::Unknown, 0);
            let (note, deepest) = read_noted();
            read_classifying(false);
            (e.is_some(), note, deepest)
        }

        #[test]
        fn every_refusal_of_the_enclosure_is_noted_where_it_is_made() {
            let mut params = IndetMap::default();
            params.insert(PARAM, (1.0, 2.0));
            params.insert(NEG, (-2.0, -1.0));
            // Root chains, behind a bracketed term the enclosure meets
            // first: `(depth entered or the note)`.
            let chains: [(usize, u128, Result<usize, &str>); 6] = [
                (0, PARAM, Ok(0)),
                (
                    0,
                    OPAQUE,
                    Err(
                        "unbracketed@0 no atom (an opaque value, a place, or a parameter under a function)",
                    ),
                ),
                (2, PARAM, Ok(2)),
                (
                    2,
                    OPAQUE,
                    Err(
                        "unbracketed@2 no atom (an opaque value, a place, or a parameter under a function)",
                    ),
                ),
                (ENCLOSE_DEPTH, PARAM, Ok(ENCLOSE_DEPTH)),
                (ENCLOSE_DEPTH, OPAQUE, Err("depth exhausted")),
            ];
            for (k, leaf, want) in chains {
                let mut atoms = IndetMap::default();
                let top = chain(&mut atoms, k, leaf);
                let p = Poly::indet(PARAM).add(&Poly::indet(top)).unwrap();
                let (encloses, note, deepest) = noted(&p, &params, &atoms);
                match want {
                    Ok(d) => {
                        assert!(encloses && note.is_none(), "{k} over {leaf}: {note:?}");
                        assert_eq!(deepest, d, "{k} over {leaf}: the depth entered");
                    }
                    Err(c) => {
                        assert!(!encloses, "{k} over {leaf}");
                        assert_eq!(note.as_deref(), Some(c), "{k} over {leaf}");
                    }
                }
            }
            // One atom at the top, by op and arguments.
            let x = f(PARAM);
            let o = f(OPAQUE);
            let over = Some(Arc::new(
                Form::quotient(
                    Poly::indet(PARAM),
                    Poly::indet(OPAQUE),
                    super::super::super::form::Cx::plain(super::super::super::SymBudget {
                        max_terms: 64,
                        max_degree: 64,
                    }),
                )
                .unwrap(),
            ));
            let atoms_at: [AtTop<'_>; 10] = [
                (
                    "abs of the parameter",
                    SymOp::Abs,
                    [x.clone(), None, None],
                    None,
                ),
                ("max of two", SymOp::Max, [x.clone(), x.clone(), None], None),
                (
                    "max, opaque second",
                    SymOp::Max,
                    [x.clone(), o.clone(), None],
                    Some(
                        "unbracketed@1 no atom (an opaque value, a place, or a parameter under a function)",
                    ),
                ),
                (
                    "min, opaque second",
                    SymOp::Min,
                    [x.clone(), o, None],
                    Some(
                        "unbracketed@1 no atom (an opaque value, a place, or a parameter under a function)",
                    ),
                ),
                (
                    "min, second missing",
                    SymOp::Min,
                    [x.clone(), None, None],
                    Some("unbracketed@0 Min arity"),
                ),
                (
                    "atan of the parameter",
                    SymOp::Atan,
                    [x.clone(), None, None],
                    Some(
                        "unbracketed@1 no atom (an opaque value, a place, or a parameter under a function)",
                    ),
                ),
                (
                    "sqrt over x / opaque",
                    SymOp::Sqrt,
                    [over, None, None],
                    Some(
                        "unbracketed@1 no atom (an opaque value, a place, or a parameter under a function)",
                    ),
                ),
                (
                    "sqrt over poison",
                    SymOp::Sqrt,
                    [Some(Arc::new(Form::poison())), None, None],
                    Some("poisoned argument@1"),
                ),
                (
                    "sqrt of a negative bracket",
                    SymOp::Sqrt,
                    [f(NEG), None, None],
                    Some("poison@0"),
                ),
                (
                    "select over parameters",
                    SymOp::Select,
                    [x.clone(), x.clone(), x],
                    Some("unbracketed@0 Select"),
                ),
            ];
            for (what, op, args, want) in atoms_at {
                let mut atoms = IndetMap::default();
                atoms.insert(
                    TOP,
                    AtomInfo {
                        op,
                        payload: 0,
                        args,
                    },
                );
                let (encloses, note, _) = noted(&Poly::indet(TOP), &params, &atoms);
                assert_eq!(encloses, want.is_none(), "{what}: the enclosure");
                assert_eq!(note.as_deref(), want, "{what}: the note");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support::RawEnds as _;

    fn budget() -> SymBudget {
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        }
    }

    fn rat(n: i128, d: i128) -> Rat {
        Rat::new(n, d, 0).unwrap()
    }

    /// `(a + 2r)²` as a polynomial over ids 1 (`a`) and 2 (`r`).
    fn square_of_linear() -> (Poly, Poly) {
        let mut root = Poly::zero();
        root.insert(vec![(1, 1)], rat(1, 1)).unwrap();
        root.insert(vec![(2, 1)], rat(2, 1)).unwrap();
        let sq = root.mul(&root, budget()).unwrap();
        (root, sq)
    }

    #[test]
    fn a_perfect_square_polynomial_has_its_root_recovered() {
        let (root, sq) = square_of_linear();
        assert_eq!(poly_sqrt(&sq, budget()).unwrap(), root);
    }

    #[test]
    fn a_non_square_polynomial_has_no_root() {
        let (_, mut sq) = square_of_linear();
        // `(a + 2r)² + 1` is not a square; neither is `a·r`.
        sq.insert(Mono::new(), rat(1, 1)).unwrap();
        assert!(poly_sqrt(&sq, budget()).is_none());
        let mut ar = Poly::zero();
        ar.insert(vec![(1, 1), (2, 1)], rat(1, 1)).unwrap();
        assert!(poly_sqrt(&ar, budget()).is_none());
        // A square coefficient is required too: `2·a²` has no rational root.
        let mut two_a2 = Poly::zero();
        two_a2.insert(vec![(1, 2)], rat(2, 1)).unwrap();
        assert!(poly_sqrt(&two_a2, budget()).is_none());
    }

    #[test]
    fn the_rational_enclosure_is_outward() {
        let c = Rat::new(1, 3, 0).unwrap();
        let e = rat_enclosure(&c);
        assert!(e.lo() < 1.0 / 3.0 && e.hi() > 1.0 / 3.0);
        assert!(!rat_enclosure(&Rat::new(1, 1, 2000).unwrap()).is_certified());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod constant_rows;
