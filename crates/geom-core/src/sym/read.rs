//! **The read door** (ERROR-DESIGN E12): over a box a value is its
//! expression, and a margin's sign is read on the intersection of the
//! value's enclosure and the certified enclosures of the value's
//! expression over the box's brackets; where the expression gives none,
//! on the value's.
//!
//! # Where it sits
//!
//! [`Sym::sign_within`](crate::Decide::sign_within) at a lane whose value
//! speaks for a box ([`LaneBox`]) reads, in order, the paths that cost
//! least: the value's own interval, the identity test (a `Zero` there is
//! a theorem), and only then this door, for a margin the value leaves
//! undecided or reads as invalid. A sign the value reads, an in-band
//! `Zero` included, is a settled read and is never re-asked: the value's
//! interval may settle a read and never leaves one unsettled (E12). The
//! door names no method: [`read`] asks each method behind it in turn and
//! intersects what each returns.
//!
//! It is open only for a node whose expression reaches a parameter of
//! real width in the leaf (`opens`, the one place the condition is
//! written): at a zero-width replay, and for fixed geometry inside a wide
//! leaf, the value's interval is the read, as the plain lane reads it.
//!
//! # The methods, in order
//!
//! 1. **The first-order enclosure** ([`first_order`]): the expression's
//!    graph read op by op as an affine form in the moving parameters,
//!    `c + Σ kᵢ·εᵢ + r·δ` with each `εᵢ`, `δ` in `[-1, 1]`, every
//!    coefficient rounded outward. Memoized per node for the leaf.
//! 2. **The normal form's enclosure**, read only where the identity test
//!    built the margin's plain form for this ask: the form enclosed over
//!    the brackets through its atoms (`signed`'s deep enclosure, the
//!    decision read's own instrument). It builds no form.
//!
//! # Soundness
//!
//! - **Each method encloses the expression's real at every member of
//!   the box.** The first-order form is built in outward-rounded
//!   [`Interval`] arithmetic; a linearised function's remainder is
//!   bounded by an interval evaluation of its derivative over the hull
//!   of its argument's range and centre, and where that evaluation is
//!   invalid the function's image over the range enters whole, or the
//!   read declines. The normal form is an exact rewrite of the
//!   expression wherever the expression is defined.
//! - **The intersection is taken only of two enclosures of one real.**
//!   The value channel encloses its node's real at every member (the
//!   interval contract). Over a box a value is its expression, with one
//!   exception the door declines: [`crate::Decide::free_identity`]'s
//!   margin, whose number is a measured bound and not its expression's
//!   value, carries a [`SymOp::Free`] variable, which has no enclosure.
//!   An opaque value (a proposal admitted within the band of its point,
//!   an iterate) and a hull (a function of its operands' enclosures)
//!   are no expression of their reals: the first declines, the second
//!   reads the hull of its operands' enclosures and nothing more.
//!   Where the value is invalid, there is no value enclosure to meet,
//!   and the expression's own reading is required to stay inside every
//!   operation's domain at every member ([`Domain::Checked`]); where the
//!   value is valid, every operation on the path the value took was
//!   inside its domain over the whole box, so an operation may read its
//!   argument's part inside its domain ([`Domain::Held`]).
//! - **A zero read here is measured, not proven**: the margin returned
//!   is the intersection's, never `as_proven`.

use super::{IdMap, SESSION, Session, SymId, SymNode, SymOp, indet_param, plain_form, signed};
use crate::interval::Interval;
use crate::predicate::{Band, Decide, Decided, Indeterminate};
use crate::real::{Bounds, Real};
use std::sync::Arc;

/// **What a margin of `Sym<Self>` speaks for at a decision**: the lane's
/// half of the read door. Every [`Real`] declares it and none defaults
/// it, so a new scalar does not compile until it says which side it is
/// on.
///
/// - **`f64`** (and the K recorder `Probe`): a point. The rounded
///   reading is the comparison the construction makes, `Sym<f64>` asks
///   the identity test where it does not settle, and there is no box to
///   read an expression over.
/// - **`Interval`**: as a lane of `Sym`, the value of one quantity over
///   the parameter box the session brackets; its decision passes the
///   read door. Bare, outside `Sym`, it is one real at a point or a box
///   in a chart's own coordinates and decides on its own enclosure.
/// - **`Dual<T>`**: `None`: a dual's value part is not asked.
/// - **`Sym<T>`**: what its lane speaks for.
pub trait LaneBox: Copy {
    /// The value's reading over the box `Sym<Self>` speaks for (an
    /// invalid one included), or `None` where it speaks for no box and
    /// a decision reads its value alone.
    fn over_a_box(self) -> Option<Interval>;
}

impl LaneBox for f64 {
    fn over_a_box(self) -> Option<Interval> {
        None
    }
}

impl LaneBox for Interval {
    fn over_a_box(self) -> Option<Interval> {
        Some(self)
    }
}

/// A `Sym` speaks for what its lane speaks for.
impl<T: LaneBox> LaneBox for super::Sym<T> {
    fn over_a_box(self) -> Option<Interval> {
        self.own_number().over_a_box()
    }
}

/// **What the leaf has read**: the moving parameters, in order, whether
/// each node read reaches one, and the first-order form of each node
/// read, under each domain rule (`None` where it declined). A function
/// of the nodes and the leaf's brackets, so the session clears it where
/// a bracket is recorded or moved.
#[derive(Default)]
pub(super) struct Memo {
    axes: Option<Arc<[Axis]>>,
    moving: IdMap<bool>,
    held: IdMap<Option<Arc<Affine>>>,
    checked: IdMap<Option<Arc<Affine>>>,
}

/// One moving parameter: its indeterminate and its bracket.
type Axis = (u128, (f64, f64));

/// **Which domain rule a read is under.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Domain {
    /// The value is valid: every operation the value took was inside its
    /// domain over the whole box, so an operation reads only the part of
    /// its argument's range inside its domain (`sqrt` of the
    /// non-negative part).
    Held,
    /// The value is invalid: the read must show every operation inside
    /// its domain at every member, or decline.
    Checked,
}

/// **The read door**: the sign of the margin `node`, whose value reads
/// `value` over the box and no definite sign, read on the intersection
/// of `value` (where it is valid) and each method's enclosure. `climbed`
/// says the identity test built the margin's plain form for this ask.
///
/// `None` where no method gave an enclosure (the value's answer stands);
/// otherwise the intersection's own reading, settled or not.
pub(super) fn read(
    node: SymId,
    value: Interval,
    band: Band,
    climbed: bool,
) -> Option<Result<Decided, Indeterminate>> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        read_in(sess, node, value, band, climbed)
    })
}

/// **Whether the door is open for `node`**: the one place its condition
/// is written. It is open where the session's rules leave it open
/// ([`super::SymRules::read`]) and the node's expression reaches a
/// parameter whose bracket has real width. Everywhere else (every node
/// of a zero-width replay, and fixed geometry inside a wide leaf) the
/// value's operation-by-operation interval is the read, as the plain
/// lane reads it, so a witness and its zero-width replay record alike by
/// construction (ERROR-DESIGN E6).
fn opens(sess: &mut Session, node: SymId) -> bool {
    sess.rules.read && moves(sess, node)
}

/// Whether `root`'s expression reaches a parameter of real width in this
/// leaf, memoized per node for the leaf.
fn moves(sess: &mut Session, root: SymId) -> bool {
    let mut memo = core::mem::take(&mut sess.reads.moving);
    let mut stack = vec![(root, false)];
    while let Some((id, expanded)) = stack.pop() {
        if memo.contains_key(&id) {
            continue;
        }
        let Some(n) = sess.node_of(id) else {
            memo.insert(id, false);
            continue;
        };
        if !expanded {
            stack.push((id, true));
            stack.extend(n.kids().iter().map(|k| (*k, false)));
            continue;
        }
        let own = n.op == SymOp::Param
            && sess
                .params
                .get(&indet_param(n.payload))
                .is_some_and(|&(lo, hi)| lo < hi);
        let out = own
            || n.kids()
                .iter()
                .any(|k| memo.get(k).copied().unwrap_or(false));
        memo.insert(id, out);
    }
    let out = memo.get(&root).copied().unwrap_or(false);
    sess.reads.moving = memo;
    out
}

fn read_in(
    sess: &mut Session,
    node: SymId,
    value: Interval,
    band: Band,
    climbed: bool,
) -> Option<Result<Decided, Indeterminate>> {
    if !opens(sess, node) {
        return None;
    }
    let held = value.is_certified();
    let domain = if held { Domain::Held } else { Domain::Checked };
    #[cfg(feature = "sym-profile-testing")]
    let t0 = std::time::Instant::now();
    #[cfg(feature = "sym-profile-testing")]
    let before = sess.reads.held.len() + sess.reads.checked.len();
    let mut at = held.then_some(value);
    let mut read_any = false;
    let mut answer = None;
    for method in [Method::FirstOrder, Method::NormalForm] {
        let enclosure = match method {
            Method::FirstOrder => first_order(sess, node, domain),
            Method::NormalForm if climbed && held => form_enclosure(sess, node),
            Method::NormalForm | Method::Declined => None,
        };
        let Some(e) = enclosure else { continue };
        read_any = true;
        let x = match at {
            Some(v) => meet(v, e)?,
            None => e,
        };
        at = Some(x);
        if let Ok(decided) = x.sign_within(band) {
            #[cfg(feature = "sym-profile-testing")]
            if method == Method::NormalForm {
                tally::door_form();
            }
            answer = Some((method, Ok(decided)));
            break;
        }
    }
    if answer.is_none() && read_any {
        answer = at.map(|x| (Method::Declined, x.sign_within(band)));
    }
    #[cfg(feature = "sym-profile-testing")]
    tally::asked(
        answer.as_ref().map_or(Method::Declined, |(m, r)| {
            if r.is_ok() { *m } else { Method::Declined }
        }),
        t0.elapsed(),
        axes(sess).is_empty() && answer.as_ref().is_some_and(|(_, r)| r.is_ok()),
    );
    #[cfg(feature = "sym-profile-testing")]
    if tally::reach_on() {
        let walked = sess.reads.held.len() + sess.reads.checked.len() - before;
        tally::reached(reach(sess, node), walked, t0.elapsed());
    }
    answer.map(|(_, r)| r)
}

impl super::Sym<Interval> {
    /// **This value's enclosure over the leaf's box, through the door**:
    /// its value's enclosure met with its expression's first-order one,
    /// memoized per node for the leaf, so every reader of one node over
    /// one leaf reads the same bits. `None` where the value is invalid
    /// and the expression shows no member defined; the value where the
    /// door is shut, outside a session, or where the value is a point
    /// (nothing to narrow, nothing walked).
    #[must_use]
    pub fn enclosure_over_the_box(self) -> Option<Interval> {
        let value = self.own_number();
        let held = value.is_certified();
        if held && value.lo() == value.hi() {
            return Some(value);
        }
        let read = SESSION.with(|s| {
            let mut slot = s.borrow_mut();
            let sess = slot.as_mut()?;
            if !opens(sess, self.node()) {
                return None;
            }
            let domain = if held { Domain::Held } else { Domain::Checked };
            Some(first_order(sess, self.node(), domain))
        });
        match (read, held) {
            (Some(Some(e)), true) => meet(value, e),
            (Some(Some(e)), false) => Some(e),
            (_, true) => Some(value),
            (_, false) => None,
        }
    }
}

/// The number of nodes under `root`, itself included (the instrument's
/// measure of a margin's history).
#[cfg(feature = "sym-profile-testing")]
fn reach(sess: &Session, root: SymId) -> usize {
    let mut seen = super::IdSet::default();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if seen.insert(id, ()).is_some() {
            continue;
        }
        if let Some(n) = sess.node_of(id) {
            stack.extend(n.kids().iter().copied());
        }
    }
    seen.len()
}

/// The methods behind the door, in the order asked, and what the
/// instrument counts an ask under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Method {
    FirstOrder,
    NormalForm,
    /// Asked, and no method settled it.
    Declined,
}

/// `a ∩ b` of two certified enclosures of one real. Empty is a kernel
/// bug (ERROR-DESIGN E12: one of them does not enclose the real),
/// asserted in debug builds; a release build reads no expression.
fn meet(a: Interval, b: Interval) -> Option<Interval> {
    let (lo, hi) = (a.lo().max(b.lo()), a.hi().min(b.hi()));
    debug_assert!(
        lo <= hi,
        "`{}`: the read door's enclosure [{:e}, {:e}] misses the value's [{:e}, {:e}]",
        crate::k_stats::current_predicate(),
        b.lo(),
        b.hi(),
        a.lo(),
        a.hi(),
    );
    (lo <= hi).then(|| Interval::from_bounds(lo, hi))
}

/// The normal form's enclosure over the brackets, where the identity
/// test built the plain form for this ask (so this reads a memo).
fn form_enclosure(sess: &mut Session, node: SymId) -> Option<Interval> {
    let form = plain_form(sess, node);
    signed::enclose_form(&form, sess)
}

// ------------------------------------------------------------------
// The first-order enclosure.
// ------------------------------------------------------------------

/// **One node's first-order form** over the leaf's moving parameters:
/// the real at a member whose parameters sit at `centre + εᵢ·half-widthᵢ`
/// is `c + Σ k[i]·εᵢ + r·δ` for some `δ` in `[-1, 1]`, and lies in `v`.
#[derive(Debug)]
pub(super) struct Affine {
    c: f64,
    k: Box<[f64]>,
    r: f64,
    v: Interval,
}

/// The moving parameters (brackets of non-zero width), by indeterminate,
/// in a fixed order: the axes every form of the leaf is written over.
fn axes(sess: &mut Session) -> Arc<[Axis]> {
    if let Some(a) = &sess.reads.axes {
        return Arc::clone(a);
    }
    let mut out: Vec<Axis> = sess
        .params
        .iter()
        .filter(|(_, b)| b.0 < b.1)
        .map(|(k, b)| (*k, *b))
        .collect();
    out.sort_unstable_by_key(|(k, _)| *k);
    let a: Arc<[Axis]> = out.into();
    sess.reads.axes = Some(Arc::clone(&a));
    a
}

/// `node`'s first-order enclosure over the leaf's brackets, `None` where
/// the reading declines.
fn first_order(sess: &mut Session, node: SymId, domain: Domain) -> Option<Interval> {
    let axes = axes(sess);
    let mut memo = core::mem::take(match domain {
        Domain::Held => &mut sess.reads.held,
        Domain::Checked => &mut sess.reads.checked,
    });
    let out = walk(sess, &mut memo, node, &axes, domain);
    *match domain {
        Domain::Held => &mut sess.reads.held,
        Domain::Checked => &mut sess.reads.checked,
    } = memo;
    out.map(|a| a.v)
}

fn iv(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// The larger magnitude of `x`'s ends.
fn mag(x: Interval) -> f64 {
    x.lo().abs().max(x.hi().abs())
}

/// The midpoint of `x` and an upper bound on its distance to either end.
/// Spelled `lo + ½(hi − lo)`, which a point at `f64::MAX` keeps finite
/// (`½(lo + hi)` overflows there, and a `min(·, f64::MAX)` cap would
/// decline every read above it).
fn mid(x: Interval) -> (f64, f64) {
    let m = crate::bracket_mid((x.lo(), x.hi()));
    let d = (iv(x.hi()) - iv(m)).hi().max((iv(m) - iv(x.lo())).hi());
    (m, d.max(0.0))
}

/// The hull of two enclosures.
fn hull(a: Interval, b: Interval) -> Interval {
    Interval::from_bounds(a.lo().min(b.lo()), a.hi().max(b.hi()))
}

/// An outward bound on `r + Σ|k|`.
fn radius(k: &[f64], r: f64) -> f64 {
    let mut rad = iv(r);
    for x in k {
        rad = rad + iv(x.abs());
    }
    rad.hi()
}

/// **An affine form from interval-valued parts**: centre `c`,
/// coefficients `k`, remainder bound `r`, and `nat`, another enclosure of
/// the same real (the op read on its arguments' ranges). Each interval
/// part is split into its midpoint and a deviation the remainder takes,
/// and the range is met with `nat`. `None` where a part is no certified
/// finite value or the two enclosures miss each other.
fn make(c: Interval, k: &[Interval], r: Interval, nat: Interval) -> Option<Affine> {
    if !c.is_certified() || !r.is_certified() || k.iter().any(|x| !x.is_certified()) {
        return None;
    }
    let (cm, cd) = mid(c);
    let mut rr = iv(mag(r)) + iv(cd);
    let mut ks = Vec::with_capacity(k.len());
    for x in k {
        let (m, d) = mid(*x);
        ks.push(m);
        rr = rr + iv(d);
    }
    let r = rr.hi();
    if !(cm.is_finite() && r.is_finite() && ks.iter().all(|x| x.is_finite())) {
        return None;
    }
    let rad = radius(&ks, r);
    let range = Interval::from_bounds((iv(cm) - iv(rad)).lo(), (iv(cm) + iv(rad)).hi());
    let v = if nat.is_certified() {
        let (lo, hi) = (nat.lo().max(range.lo()), nat.hi().min(range.hi()));
        if lo > hi {
            return None;
        }
        Interval::from_bounds(lo, hi)
    } else {
        range
    };
    Some(Affine {
        c: cm,
        k: ks.into(),
        r,
        v,
    })
}

/// A constant enclosure, no parameter in it.
fn fresh(x: Interval, axes: usize) -> Option<Affine> {
    if !x.is_certified() {
        return None;
    }
    make(x, &vec![Interval::zero(); axes], Interval::zero(), x)
}

/// `Σ wⱼ·xⱼ + add`, `nat` its natural enclosure.
fn lin(terms: &[(Interval, &Affine)], add: Interval, nat: Interval, axes: usize) -> Option<Affine> {
    let mut c = add;
    let mut k = vec![Interval::zero(); axes];
    let mut r = Interval::zero();
    for (w, x) in terms {
        c = c + *w * iv(x.c);
        for (ki, xk) in k.iter_mut().zip(x.k.iter()) {
            *ki = *ki + *w * iv(*xk);
        }
        r = r + iv(mag(*w)) * iv(x.r);
    }
    make(c, &k, r, nat)
}

/// `f(x)` linearised about `x`'s centre, by the mean value theorem: `f`
/// and its derivative `df` over intervals. The derivative is enclosed
/// over the hull of `x`'s range and centre; where that is no certified
/// value the image over the range enters whole, and where the image is
/// none either the reading declines.
fn unary(
    x: &Affine,
    axes: usize,
    f: &dyn Fn(Interval) -> Interval,
    df: &dyn Fn(Interval) -> Interval,
) -> Option<Affine> {
    let fx = f(x.v);
    if !fx.is_certified() {
        return None;
    }
    let around = hull(x.v, iv(x.c));
    let (f0, d) = (f(iv(x.c)), df(around));
    if !(f(around).is_certified() && d.is_certified() && f0.is_certified()) {
        return fresh(fx, axes);
    }
    let alpha = iv(mid(d).0);
    let e = (d - alpha) * (around - iv(x.c));
    lin(&[(alpha, x)], f0 - alpha * iv(x.c) + e, fx, axes)
}

/// `a·b` = `ac·bc + ac·(b − bc) + bc·(a − ac) + (a − ac)(b − bc)`.
fn product(a: &Affine, b: &Affine, axes: usize) -> Option<Affine> {
    let cross = Interval::from_bounds(-1.0, 1.0) * iv(radius(&a.k, a.r)) * iv(radius(&b.k, b.r));
    let (ac, bc) = (iv(a.c), iv(b.c));
    lin(&[(bc, a), (ac, b)], cross - ac * bc, a.v * b.v, axes)
}

/// `1/a`, none where `a`'s enclosure holds zero.
fn reciprocal(a: &Affine, axes: usize) -> Option<Affine> {
    if a.v.lo() <= 0.0 && a.v.hi() >= 0.0 {
        return None;
    }
    let one = iv(1.0);
    unary(a, axes, &|x| one / x, &|x| -(one / Real::powi(x, 2)))
}

/// Every real between `a`'s and `b`'s at each member: `(a + b)/2 +
/// t·(a − b)/2`, `t` in `[-1, 1]`.
fn between(a: &Affine, b: &Affine, nat: Interval, axes: usize) -> Option<Affine> {
    let d = lin(
        &[(iv(1.0), a), (iv(-1.0), b)],
        Interval::zero(),
        a.v - b.v,
        axes,
    )?;
    let half = iv(0.5);
    let spread = Interval::from_bounds(-1.0, 1.0) * iv(mag(d.v)) * half;
    lin(&[(half, a), (half, b)], spread, nat, axes)
}

/// **The first-order walk** of `root`'s graph into `memo`, children
/// first, without recursion. A `select` reads its decision first and
/// then only the arm the decision takes over the box (both where it
/// straddles).
#[allow(clippy::too_many_lines)]
fn walk(
    sess: &Session,
    memo: &mut IdMap<Option<Arc<Affine>>>,
    root: SymId,
    axes: &[Axis],
    domain: Domain,
) -> Option<Arc<Affine>> {
    let np = axes.len();
    let mut stack = vec![(root, false)];
    while let Some((id, expanded)) = stack.pop() {
        if memo.contains_key(&id) {
            continue;
        }
        let Some(n) = sess.node_of(id) else {
            memo.insert(id, None);
            continue;
        };
        if n.op == SymOp::Select && !expanded {
            match memo.get(&n.kids[0]) {
                None => {
                    stack.push((id, false));
                    stack.push((n.kids[0], false));
                }
                Some(d) => {
                    stack.push((id, true));
                    for &k in select_arms(d.as_deref()) {
                        stack.push((n.kids[k], false));
                    }
                }
            }
            continue;
        }
        if !expanded {
            stack.push((id, true));
            stack.extend(n.kids().iter().map(|k| (*k, false)));
            continue;
        }
        let out = node(&n, memo, (axes, &sess.params), np, domain);
        memo.insert(id, out.map(Arc::new));
    }
    memo.get(&root).cloned().flatten()
}

/// The arms of a `select` whose decision reads `d` over the box: as the
/// value channel takes them ([`Real::select_le_zero`]).
fn select_arms(d: Option<&Affine>) -> &'static [usize] {
    match d {
        None => &[],
        Some(d) if d.v.hi() <= 0.0 => &[1],
        Some(d) if d.v.lo() > 0.0 => &[2],
        Some(_) => &[1, 2],
    }
}

/// One node's first-order form from its children's.
#[allow(clippy::too_many_lines)]
fn node(
    n: &SymNode,
    memo: &IdMap<Option<Arc<Affine>>>,
    (axes, params): (&[Axis], &super::IndetMap<(f64, f64)>),
    np: usize,
    domain: Domain,
) -> Option<Affine> {
    let kid = |i: usize| -> Option<Arc<Affine>> { memo.get(&n.kids[i]).cloned().flatten() };
    let one = iv(1.0);
    match n.op {
        SymOp::Param => {
            let indet = indet_param(n.payload);
            match axes.iter().position(|(k, _)| *k == indet) {
                Some(i) => {
                    let (lo, hi) = axes[i].1;
                    let mut k = vec![Interval::zero(); np];
                    k[i] = (iv(hi) - iv(lo)) * iv(0.5);
                    let c = crate::mid_param(iv(lo), iv(hi));
                    make(c, &k, Interval::zero(), Interval::from_bounds(lo, hi))
                }
                // A parameter of no width is its point; one with no
                // bracket (a lane that recorded none) has no enclosure.
                None => {
                    let &(lo, hi) = params.get(&indet)?;
                    fresh(Interval::from_bounds(lo, hi), np)
                }
            }
        }
        SymOp::Lit => fresh(iv(f64::from_bits(n.payload)), np),
        SymOp::Pi => fresh(<Interval as Real>::pi(), np),
        // An opaque value has no expression: a proposal a check admitted
        // (within the band of its point, not enclosed by it), a value
        // found by iteration, a bracket another engine handed back. Its
        // number is no enclosure of its real at every member, so the
        // read declines. The free variable of a limb identity is no value
        // over the box either, and the margin that holds it reads a
        // measured bound, not its expression.
        SymOp::Opaque | SymOp::Free => None,
        SymOp::Add | SymOp::Sub => {
            let (a, b) = (kid(0)?, kid(1)?);
            let s = if n.op == SymOp::Add { 1.0 } else { -1.0 };
            lin(
                &[(one, &a), (iv(s), &b)],
                Interval::zero(),
                a.v + iv(s) * b.v,
                np,
            )
        }
        SymOp::Neg => {
            let a = kid(0)?;
            lin(&[(-one, &a)], Interval::zero(), -a.v, np)
        }
        SymOp::Mul => product(&*kid(0)?, &*kid(1)?, np),
        // `a / b` as `a·b⁻¹`, the form's reading of it; no reciprocal
        // where `b`'s enclosure holds zero.
        SymOp::Quotient => product(&*kid(0)?, &reciprocal(&*kid(1)?, np)?, np),
        // A posed reading's real is its formula's, the one child an
        // expression walk reads; its grouped operands are no expression.
        SymOp::Reading => kid(0).map(|a| Affine::clone_of(&a)),
        SymOp::Group => None,
        SymOp::Powi => {
            let a = kid(0)?;
            let e = n.payload as u32 as i32;
            if e == 0 {
                return fresh(one, np);
            }
            unary(&a, np, &|x| Real::powi(x, e), &|x| {
                iv(f64::from(e)) * Real::powi(x, e - 1)
            })
        }
        SymOp::Sqrt => {
            let a = kid(0)?;
            if a.v.lo() > 0.0 && a.c > 0.0 {
                return unary(&a, np, &|x| Real::sqrt(x), &|x| {
                    one / (iv(2.0) * Real::sqrt(x))
                });
            }
            // The root's slope is unbounded at zero: its image enters
            // whole, over the non-negative part of the radicand where
            // the value showed every member inside the domain.
            match domain {
                Domain::Held if a.v.hi() >= 0.0 => fresh(
                    Real::sqrt(Interval::from_bounds(a.v.lo().max(0.0), a.v.hi())),
                    np,
                ),
                Domain::Checked if a.v.lo() >= 0.0 => fresh(Real::sqrt(a.v), np),
                _ => None,
            }
        }
        SymOp::Abs => {
            let a = kid(0)?;
            if a.v.lo() >= 0.0 {
                Some(Affine::clone_of(&a))
            } else if a.v.hi() <= 0.0 {
                lin(&[(-one, &a)], Interval::zero(), -a.v, np)
            } else {
                // |x| lies between x and −x.
                let neg = lin(&[(-one, &a)], Interval::zero(), -a.v, np)?;
                between(&a, &neg, Real::abs(a.v), np)
            }
        }
        SymOp::Sin => unary(&*kid(0)?, np, &|x| Real::sin_cos(x).0, &|x| {
            Real::sin_cos(x).1
        }),
        SymOp::Cos => unary(&*kid(0)?, np, &|x| Real::sin_cos(x).1, &|x| {
            -Real::sin_cos(x).0
        }),
        SymOp::Tan => unary(&*kid(0)?, np, &|x| Real::tan(x), &|x| {
            one + Real::powi(Real::tan(x), 2)
        }),
        SymOp::Atan => unary(&*kid(0)?, np, &|x| Real::atan(x), &|x| {
            one / (one + Real::powi(x, 2))
        }),
        SymOp::Asin => unary(&*kid(0)?, np, &|x| Real::asin(x), &|x| {
            one / Real::sqrt(one - Real::powi(x, 2))
        }),
        SymOp::Acos => unary(&*kid(0)?, np, &|x| Real::acos(x), &|x| {
            -(one / Real::sqrt(one - Real::powi(x, 2)))
        }),
        SymOp::LessSin => unary(&*kid(0)?, np, &|x| Real::less_sin(x), &|x| {
            one - Real::sin_cos(x).1
        }),
        // A step: its image over the argument's range, whole.
        SymOp::Floor => fresh(Real::floor(kid(0)?.v), np),
        SymOp::Copysign => {
            let (a, b) = (kid(0)?, kid(1)?);
            let m = Real::abs(a.v);
            let v = if b.v.lo() > 0.0 {
                m
            } else if b.v.hi() < 0.0 {
                -m
            } else {
                hull(m, -m)
            };
            fresh(v, np)
        }
        SymOp::Atan2 => {
            let (y, x) = (kid(0)?, kid(1)?);
            let image = Real::atan2(y.v, x.v);
            if !image.is_certified() {
                return None;
            }
            let (yr, xr) = (hull(y.v, iv(y.c)), hull(x.v, iv(x.c)));
            let den = Real::powi(xr, 2) + Real::powi(yr, 2);
            let f0 = Real::atan2(iv(y.c), iv(x.c));
            if (xr.lo() <= 0.0 && yr.lo() <= 0.0 && yr.hi() >= 0.0)
                || den.lo() <= 0.0
                || !f0.is_certified()
            {
                return fresh(image, np);
            }
            let (dy, dx) = (xr / den, -(yr / den));
            let (ay, ax) = (iv(mid(dy).0), iv(mid(dx).0));
            let e = (dy - ay) * (yr - iv(y.c)) + (dx - ax) * (xr - iv(x.c));
            lin(
                &[(ay, &y), (ax, &x)],
                f0 - ay * iv(y.c) - ax * iv(x.c) + e,
                image,
                np,
            )
        }
        SymOp::Min | SymOp::Max => {
            let (a, b) = (kid(0)?, kid(1)?);
            let min = n.op == SymOp::Min;
            if a.v.hi() <= b.v.lo() {
                Some(Affine::clone_of(if min { &a } else { &b }))
            } else if b.v.hi() <= a.v.lo() {
                Some(Affine::clone_of(if min { &b } else { &a }))
            } else {
                // (a + b)/2 ∓ |a − b|/2
                let nat = if min {
                    Real::min(a.v, b.v)
                } else {
                    Real::max(a.v, b.v)
                };
                let d = lin(&[(one, &a), (-one, &b)], Interval::zero(), a.v - b.v, np)?;
                let s = Interval::from_bounds(0.0, mag(d.v)) * iv(0.5);
                let half = iv(0.5);
                lin(&[(half, &a), (half, &b)], if min { -s } else { s }, nat, np)
            }
        }
        // A hull is a function of its operands' enclosures, not of the
        // reals they stand for: its real lies in the hull of the two,
        // and nothing ties it to the parameters.
        SymOp::Hull => {
            let (a, b) = (kid(0)?, kid(1)?);
            fresh(hull(a.v, b.v), np)
        }
        SymOp::Select => {
            let c = kid(0)?;
            if c.v.hi() <= 0.0 {
                kid(1).map(|a| Affine::clone_of(&a))
            } else if c.v.lo() > 0.0 {
                kid(2).map(|a| Affine::clone_of(&a))
            } else {
                let (a, b) = (kid(1)?, kid(2)?);
                between(&a, &b, hull(a.v, b.v), np)
            }
        }
    }
}

impl Affine {
    fn clone_of(a: &Affine) -> Affine {
        Affine {
            c: a.c,
            k: a.k.clone(),
            r: a.r,
            v: a.v,
        }
    }
}

/// **The door's instrument** (test builds of the profile feature): asks
/// by the method that settled them and the time each took.
#[cfg(feature = "sym-profile-testing")]
pub mod tally {
    use super::Method;
    use std::time::Duration;

    /// Asks the door settled by the first-order enclosure, by the
    /// normal form, and those it read and left unsettled, with the
    /// time spent in each.
    /// The path that settled one decision of a `Sym` lane.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Path {
        /// The value's own definite sign.
        Value,
        /// Deferred by a deferring session.
        Deferred,
        /// The identity test's `Zero`.
        Symbolic,
        /// The value's in-band zero, the identity test proving nothing.
        ValueZero,
        /// The door, by the first-order enclosure.
        FirstOrder,
        /// The door, by the normal form's enclosure.
        Form,
        /// Left undecided or invalid, the door asked or not.
        Unsettled,
    }

    /// What the door's instrument has counted since it was last taken.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Tally {
        /// Every decision of a `Sym` lane by the path that settled it:
        /// how many, and the time `decide_sign` took over them.
        pub paths: std::collections::BTreeMap<Path, (u64, Duration)>,
        /// Door asks by the log₂ bucket of the node count under the
        /// margin (its history): asks, nodes the walk computed (memo
        /// misses), time. Filled only while [`measure_reach`] is armed.
        pub reach: std::collections::BTreeMap<u32, (u64, u64, Duration)>,
        /// Asks the door answered on a leaf with no moving parameter (a
        /// zero-width replay), by predicate.
        pub zero_width: std::collections::BTreeMap<&'static str, u64>,
        /// Settled by the first-order enclosure.
        pub first_order: (u64, Duration),
        /// Settled by the normal form's enclosure.
        pub form: (u64, Duration),
        /// Read and left unsettled, or declined.
        pub declined: (u64, Duration),
    }

    /// Every thread's tally, so a drive's worker threads are summed.
    static ALL: std::sync::Mutex<Vec<std::sync::Arc<std::sync::Mutex<Tally>>>> =
        std::sync::Mutex::new(Vec::new());

    std::thread_local! {
        static MINE: std::sync::Arc<std::sync::Mutex<Tally>> = {
            let mine = std::sync::Arc::new(std::sync::Mutex::new(Tally::default()));
            ALL.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(std::sync::Arc::clone(&mine));
            mine
        };
    }

    /// `f` over this thread's tally.
    fn with_mine(f: impl FnOnce(&mut Tally)) {
        MINE.with(|m| f(&mut m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)));
    }

    pub(super) fn asked(m: Method, spent: Duration, at_zero_width: bool) {
        with_mine(|t| {
            if at_zero_width {
                *t.zero_width
                    .entry(crate::k_stats::current_predicate())
                    .or_default() += 1;
            }
            let slot = match m {
                Method::FirstOrder => &mut t.first_order,
                Method::NormalForm => &mut t.form,
                Method::Declined => &mut t.declined,
            };
            slot.0 += 1;
            slot.1 += spent;
        });
    }

    std::thread_local! {
        static LAST: core::cell::Cell<Path> = const { core::cell::Cell::new(Path::Unsettled) };
    }

    /// Notes the path the decision being taken settled on.
    pub(in crate::sym) fn path(p: Path) {
        let p = if p == Path::FirstOrder && FORM.with(|f| f.replace(false)) {
            Path::Form
        } else {
            p
        };
        LAST.with(|l| l.set(p));
    }

    /// Notes that the form settled the door's ask (read by the caller's
    /// path, which says the door answered).
    pub(super) fn door_form() {
        FORM.with(|f| f.set(true));
    }

    std::thread_local! {
        static FORM: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    }

    /// Whether no path was noted since the decision began.
    pub(in crate::sym) fn last_is_unsettled() -> bool {
        LAST.with(|l| l.get() == Path::Unsettled)
    }

    /// Records the decision just taken under the path last noted.
    pub(in crate::sym) fn decided(spent: Duration) {
        let p = LAST.with(|l| l.replace(Path::Unsettled));
        with_mine(|t| {
            let e = t.paths.entry(p).or_default();
            e.0 += 1;
            e.1 += spent;
        });
    }

    static REACH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// Arms (or disarms) the reach instrument: each door ask then walks
    /// its margin's whole graph once more to count it.
    pub fn measure_reach(on: bool) {
        REACH.store(on, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether the reach instrument is armed ([`measure_reach`]).
    pub(super) fn reach_on() -> bool {
        REACH.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(super) fn reached(nodes: usize, walked: usize, spent: Duration) {
        let bucket = usize::BITS - nodes.leading_zeros();
        with_mine(|t| {
            let e = t.reach.entry(bucket).or_default();
            e.0 += 1;
            e.1 += walked as u64;
            e.2 += spent;
        });
    }

    /// Every thread's tally since the last call, summed, which resets them.
    #[must_use]
    pub fn take() -> Tally {
        let mut out = Tally::default();
        for t in ALL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
        {
            let t =
                core::mem::take(&mut *t.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
            for (k, v) in t.paths {
                let e = out.paths.entry(k).or_default();
                e.0 += v.0;
                e.1 += v.1;
            }
            for (k, v) in t.reach {
                let e = out.reach.entry(k).or_default();
                e.0 += v.0;
                e.1 += v.1;
                e.2 += v.2;
            }
            for (k, v) in t.zero_width {
                *out.zero_width.entry(k).or_default() += v;
            }
            for (a, b) in [
                (&mut out.first_order, t.first_order),
                (&mut out.form, t.form),
                (&mut out.declined, t.declined),
            ] {
                a.0 += b.0;
                a.1 += b.1;
            }
        }
        out
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic, clippy::indexing_slicing)]
#[path = "read_review_rows.rs"]
mod review_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::{ParamSymbol, Sym, SymBudget, SymCounts, SymRules, with_session_rules};
    use super::*;
    use crate::predicate::Sign;
    use crate::tolerance::Tol;

    type S = Sym<Interval>;

    fn budget() -> SymBudget {
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("a linear band")
    }

    /// `name` over `[lo, hi]`, its bracket recorded.
    fn param(name: &str, lo: f64, hi: f64) -> S {
        Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id(name)),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    }

    fn lit(x: f64) -> S {
        S::from_f64(x)
    }

    fn shipped<R>(f: impl FnOnce() -> R) -> (R, SymCounts) {
        with_session_rules(budget(), SymRules::shipped(), f)
    }

    /// The margin decided at its own scalar, as a decision site asks it.
    fn decided(m: S) -> Result<Decided, Indeterminate> {
        m.sign_within(band())
    }

    /// **A margin the value reads twice and leaves undecided is decided
    /// on its expression.** `(x + 0.5) − x − 0.25` over `[0, 1]`: the
    /// value reads `x` twice and encloses `[-0.25, 1.75]`; the
    /// expression is the constant `0.25`, which the identity test does
    /// not prove zero. Red on a decision that reads the value alone.
    #[test]
    fn a_margin_the_value_reads_twice_is_decided_on_its_expression() {
        let (out, counts) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            let m = (x + lit(0.5)) - x - lit(0.25);
            (m.value().sign_within(band()).is_err(), decided(m))
        });
        assert!(out.0, "the value alone leaves it undecided");
        let d = out.1.expect("the door decides it");
        assert_eq!(d.sign, Sign::Positive);
        assert!(!d.margin.proven(), "a read is no theorem");
        assert_eq!((counts.symbolic, counts.numeric), (0, 1), "{counts:?}");
    }

    /// **A cap at the largest float is read through**: `min(m, f64::MAX)`,
    /// `m` the twice-read margin above, is decided as `m` is. Red where
    /// the door's midpoint of the point `f64::MAX` overflows (`½(lo + hi)`
    /// is `+∞` there), so the cap, and every node above it, declines: the
    /// tour's pin 1 `dihedral_sign` at four links (BOXFINISH M31b).
    #[test]
    fn a_cap_at_the_largest_float_is_read_through() {
        let (out, _) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            decided(Real::min((x + lit(0.5)) - x - lit(0.25), lit(f64::MAX)))
        });
        assert_eq!(out.map(|d| d.sign), Ok(Sign::Positive), "{out:?}");
    }

    /// **A zero read through the door is measured, never proven.**
    /// `(x + 1e-15) − x` over `[0, 1]` is no identity (its form is the
    /// constant `1e-15`), its value straddles the band, and its
    /// expression lies inside the zero band: `Zero`, with the margin
    /// unproven and counted numeric. Red under the mutant that records
    /// the door's zero as proven.
    #[test]
    fn a_zero_through_the_door_is_measured() {
        let (out, counts) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            decided((x + lit(1e-15)) - x)
        });
        let d = out.expect("the door reads it inside the zero band");
        assert_eq!(d.sign, Sign::Zero);
        assert!(!d.margin.proven(), "a zero read so is measured, not proven");
        assert_eq!(counts.symbolic, 0, "{counts:?}");
    }

    /// **An invalid value whose expression is defined at every member is
    /// decided; one undefined at a member is not.** Over `[0.9, 1.1]`,
    /// `x² − 2x + 1.02` reads `[-0.37, 0.43]` at its value, so its root is
    /// invalid; it is `(x − 1)² + 0.02 ≥ 0.02` at every member, and its
    /// root less `0.05` is positive there. `x² − 2x + 0.999` is negative
    /// at `x = 1`: the read declines and the value's invalid answer
    /// stands. The second is red under a door that clamps a radicand it
    /// cannot show inside the domain.
    #[test]
    fn an_invalid_value_is_decided_only_where_every_member_is_defined() {
        let (out, _) = shipped(|| {
            let x = param("x", 0.9, 1.1);
            let defined = (x * x - lit(2.0) * x + lit(1.02)).sqrt() - lit(0.05);
            let x = param("x", 0.9, 1.1);
            let undefined = (x * x - lit(2.0) * x + lit(0.999)).sqrt() - lit(0.05);
            (
                defined.value().is_certified(),
                decided(defined),
                decided(undefined),
            )
        });
        assert!(!out.0, "the value is invalid");
        assert_eq!(out.1.map(|d| d.sign), Ok(Sign::Positive));
        let e = out.2.expect_err("a member has no value");
        assert!(e.margin.is_invalid(), "the value's answer stands: {e:?}");
    }

    /// **A value that is not its expression's declines**: a
    /// `free_identity` margin's number is a measured bound, and the free
    /// variable it holds has no enclosure.
    #[test]
    fn a_free_variable_declines() {
        let (out, _) = shipped(|| {
            let free = S::free(Interval::from_bounds(-1.0, 1.0));
            decided(free + lit(0.5))
        });
        assert!(out.is_err(), "no expression is read: {out:?}");
    }

    /// **An opaque value declines**: `(x + o) − x − 1.5`, `o` an opaque
    /// value over `[2, 3]`, reads `o` twice through nothing but its
    /// number, which is no enclosure of its real over the box (a
    /// proposal, an iterate): the value's undecided answer stands. Red
    /// under a door that reads an opaque value's number as an enclosure.
    #[test]
    fn an_opaque_value_declines() {
        let (read, _) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            let o = S::opaque(Interval::from_bounds(2.0, 3.0));
            decided((x + o) - x - lit(1.5))
        });
        assert!(read.is_err(), "{read:?}");
    }

    /// Whether the leaf's first-order memo holds `id`, under either rule.
    fn walked(id: SymId) -> bool {
        SESSION.with(|s| {
            s.borrow().as_ref().is_some_and(|s| {
                s.reads.held.contains_key(&id) || s.reads.checked.contains_key(&id)
            })
        })
    }

    /// **Fixed geometry inside a wide leaf reads its plain interval.**
    /// `(o + 0.5) − o − 0.25`, `o` an opaque value over `[-1, 1]`, in a
    /// leaf where `x` moves over `[0, 1]`: its expression reaches no
    /// moving parameter, so the door is shut and the value's undecided
    /// answer stands, with no first-order form walked for it. Red under
    /// a door whose condition is the leaf's width.
    #[test]
    fn fixed_geometry_inside_a_wide_leaf_reads_its_plain_interval() {
        let ((out, walked_it), _) = shipped(|| {
            let _x = param("x", 0.0, 1.0);
            let o = S::opaque(Interval::from_bounds(-1.0, 1.0));
            let m = (o + lit(0.5)) - o - lit(0.25);
            (decided(m), walked(m.node()))
        });
        assert!(out.is_err(), "the value's answer stands: {out:?}");
        assert!(!walked_it, "and no first-order form is built for it");
    }

    /// **At a zero-width box the door is shut**: `(x + o) − o − 0.25`
    /// with `x` at the point `0.3` reads `0.05` through its expression,
    /// and its value is undecided; the replay reads the value, as the
    /// plain lane does, so a witness and its zero-width replay record
    /// alike.
    #[test]
    fn at_a_zero_width_box_the_value_is_the_read() {
        let (out, _) = shipped(|| {
            let x = param("x", 0.3, 0.3);
            let o = S::opaque(Interval::from_bounds(-1.0, 1.0));
            decided((x + o) - o - lit(0.25))
        });
        assert!(out.is_err(), "{out:?}");
        let (out, _) = shipped(|| {
            let x = param("x", 0.3, 0.30001);
            let o = S::opaque(Interval::from_bounds(-1.0, 1.0));
            decided((x + o) - o - lit(0.25))
        });
        assert_eq!(
            out.map(|d| d.sign),
            Ok(Sign::Positive),
            "with width, the door reads it"
        );
    }

    /// **With the door's dial shut, a decision reads its value**: the
    /// first row's margin under `SymRules::none()` is undecided.
    #[test]
    fn with_the_dial_shut_a_decision_reads_its_value() {
        let (out, _) = with_session_rules(budget(), SymRules::none(), || {
            let x = param("x", 0.0, 1.0);
            decided((x + lit(0.5)) - x - lit(0.25))
        });
        assert!(out.is_err(), "{out:?}");
    }

    /// **Each method encloses the real at every member.** A table of
    /// expressions over boxes, each read at a grid of members (the box's
    /// corners and interior points, every parameter at a point), whose
    /// point readings must lie in the first-order enclosure. Red under
    /// the mutant that shrinks the first-order remainder.
    #[test]
    fn the_first_order_enclosure_holds_every_member() {
        type Expr = fn(S, S) -> S;
        type Row = (&'static str, Expr, (f64, f64), (f64, f64));
        let rows: [Row; 10] = [
            ("x·y − x", |x, y| x * y - x, (0.5, 1.5), (-1.0, 1.0)),
            ("(x − y)²", |x, y| (x - y) * (x - y), (0.0, 1.0), (0.2, 0.9)),
            (
                "sqrt(x² + y²)",
                |x, y| (x * x + y * y).sqrt(),
                (0.5, 1.5),
                (-1.0, 1.0),
            ),
            (
                "1/(x + 2) − y",
                |x, y| lit(1.0) / (x + lit(2.0)) - y,
                (-0.5, 0.5),
                (0.0, 0.1),
            ),
            (
                "sin(x)·cos(y)",
                |x, y| x.sin() * y.cos(),
                (-1.0, 1.0),
                (0.0, 2.0),
            ),
            (
                "atan2(y, x)",
                |x, y| Real::atan2(y, x),
                (0.5, 1.5),
                (-0.5, 0.5),
            ),
            ("|x − y|", |x, y| (x - y).abs(), (0.0, 1.0), (0.0, 1.0)),
            (
                "max(x, y) − min(x, y)",
                |x, y| Real::max(x, y) - Real::min(x, y),
                (0.0, 1.0),
                (0.2, 0.8),
            ),
            (
                "select(x − y, x, y)",
                |x, y| (x - y).select_le_zero(x, y),
                (0.0, 1.0),
                (0.4, 0.6),
            ),
            (
                "x³ − y·x",
                |x, y| Real::powi(x, 3) - y * x,
                (-1.0, 1.0),
                (-1.0, 1.0),
            ),
        ];
        const GRID: [f64; 5] = [0.0, 0.25, 0.5, 0.83, 1.0];
        for (what, f, (xl, xh), (yl, yh)) in rows {
            let (enc, _) = shipped(|| {
                let m = f(param("x", xl, xh), param("y", yl, yh));
                SESSION.with(|s| {
                    let mut slot = s.borrow_mut();
                    let sess = slot.as_mut().expect("a session");
                    first_order(sess, m.node(), Domain::Held)
                })
            });
            let enc = enc.unwrap_or_else(|| panic!("{what}: the first-order read declines"));
            for fx in GRID {
                for fy in GRID {
                    let (px, py) = (xl + fx * (xh - xl), yl + fy * (yh - yl));
                    let at = f(S::from_f64(px), S::from_f64(py)).value();
                    assert!(
                        enc.lo() <= at.lo() && at.hi() <= enc.hi(),
                        "{what} at ({px}, {py}) reads [{:e}, {:e}] outside [{:e}, {:e}]",
                        at.lo(),
                        at.hi(),
                        enc.lo(),
                        enc.hi()
                    );
                }
            }
        }
    }

    /// **The memo changes a cost and no answer**: a read asked cold and
    /// asked again warm returns the same bits.
    #[test]
    fn a_warm_read_is_the_cold_read() {
        let ((cold, warm), _) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            let y = param("y", -1.0, 0.5);
            let m = (x * y + x).sin() - y;
            let read = || {
                SESSION.with(|s| {
                    let mut slot = s.borrow_mut();
                    let sess = slot.as_mut().expect("a session");
                    first_order(sess, m.node(), Domain::Held)
                        .map(|v| (v.lo().to_bits(), v.hi().to_bits()))
                })
            };
            (read(), read())
        });
        assert!(cold.is_some());
        assert_eq!(cold, warm);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]
#[path = "read_review_probe.rs"]
mod review_probe;
