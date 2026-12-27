//! **The read door** (ERROR-DESIGN E12): over a box a value is its
//! expression, and every read of it is on the intersection of the
//! value's enclosure and a certified enclosure of the value's expression
//! over the box's brackets; where the expression gives none, on the
//! value's.
//!
//! # The two reads
//!
//! - **The ends** ([`ends`]): the one view of a moving value that every
//!   bracket read at [`Sym`](super::Sym) answers (`Sym::door_ends`), and
//!   the validity read, which is whether there are any.
//! - **A margin's sign** ([`read`]): read on the ends first and, where
//!   they leave it unsettled, on more of the expression.
//!
//! Both start from one enclosure of the node, remembered for the leaf
//! ([`first_view`]). A sign is read on a subset of the ends, so the two
//! never contradict; a value can have a sign its ends do not show, and
//! [`ends`] says why they stop where they do.
//!
//! # Where a sign's read sits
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
//! A bound over a stretch is read on its interval and by the first method
//! alone ([`read_first_order`], for [`crate::Decide::hull_bound_within`]).
//!
//! # Where it is open
//!
//! Only for a node whose expression reaches a parameter of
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
//! 2. **The normal form's enclosure**, where the first-order read leaves
//!    a valid value's margin unsettled: the margin's plain form, built
//!    within the session's budget or read from the memo where the
//!    identity test built it, enclosed over the brackets through its
//!    atoms (`signed`'s deep enclosure, the decision read's own
//!    instrument). Not for an invalid value: the form is an exact rewrite
//!    only where the expression is defined.
//! 3. **The early form's enclosure**, where those two leave a valid
//!    value's margin unsettled: the form that the identity test's second
//!    rung reads for zero (`early_form`), under the session's rules,
//!    enclosed the same way. Where the two spellings of one distance
//!    cancel under a rule and not op by op, the margin is a constant
//!    there, or narrow, and in the first two it is as wide as the box or
//!    its square. The form is read from its memo where the identity test
//!    built it, and else built: a margin that the point reading refutes
//!    (`point::refutes`), as a constant past the band is refuted, was
//!    asked no identity test. Here it is an enclosure and no more: a meet
//!    inside the zero band is a measured zero, as after the other two
//!    methods, and never an identity.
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
//!   expression wherever the expression is defined. The early form is one
//!   too, at every member that takes the arms the walk took: a rule rewrites an
//!   atom by an identity, and a `Select`, `min` or `max` gives way to an
//!   arm only where its decision is certified over the whole box
//!   (`signed::decision`), so every member takes that arm. Its enclosure
//!   is as good as its zero, which the identity test hands out as a
//!   theorem: the same form, over the same members. Where it misses the
//!   value's enclosure over brackets that no one moved, a rule is wrong,
//!   and a debug build says so.
//! - **The intersection is taken only of two enclosures of one real.**
//!   The value channel encloses its node's real at every member (the
//!   interval contract). Over a box a value is its expression, but for
//!   the named exceptions `sym::scalar` lists, each read as follows:
//!   [`Sym::meeting`](super::Sym)'s number is the meet of two readings of
//!   its first reading's real and its node is that reading's, so it is an
//!   enclosure of the node's real and the door meets it as any value
//!   (`review_probe`'s `a_met_reading_is_read_on_its_first_readings_expression`);
//!   [`crate::Decide::free_identity`]'s margin, whose number is a
//!   measured bound and its node another real, is never handed to the
//!   door, as its caller reads off the value; a hull's number is the hull
//!   of its operands' enclosures and the door reads that and nothing
//!   more; a lifted number (`Sym::tangentless`) is its lift's reading of
//!   the same real, an enclosure where the lift is one (`Bracket`, `Certified`, a dual's
//!   value part). An opaque value (a proposal admitted within the band of
//!   its point, an iterate) is no expression of its real: the door
//!   declines on it. A place ([`Numbered::Place`](super::Numbered::Place)) is a number the build
//!   chose and computed with at every member, so both methods read it
//!   at that number, taken from its node; what the door then certifies
//!   is the margin at that place. That stands for each member's own
//!   build only where the margin's sign does not depend on which place
//!   was chosen (a quantity of the set the place represents, as a turn
//!   about an axis is the same from any point of it): the condition a
//!   place step's callers answer for (DL5.2's place row). A margin's
//!   bound ([`Numbered::Bound`](super::Numbered::Bound)) is one number for the box too, which the
//!   interval beside it already takes at that number, so both methods
//!   read it there; that it holds at every member is its caller's debt
//!   ([`crate::Allowance`]).
//!   Where the value is invalid, there is no value enclosure to meet,
//!   and the expression's own reading is required to stay inside every
//!   operation's domain at every member ([`Domain::Checked`]); where the
//!   value is valid, every operation on the path the value took was
//!   inside its domain over the whole box, so an operation may read its
//!   argument's part inside its domain ([`Domain::Held`]).
//! - **A zero read here is measured, not proven**: the margin returned
//!   is the intersection's, never `as_proven`.

use super::{
    IdMap, SESSION, Session, SymId, SymNode, SymOp, early_form, indet_param, plain_form, signed,
};
use crate::interval::{Interval, certified_hi, certified_lo, max_bound};
use crate::predicate::{Against, Decide, OpenSign, SettledSign, Sign};
use crate::real::{Bounds, Real};
use crate::{Ends, SpanLocate as _};
use std::sync::Arc;

/// **What a value of `Sym<Self>` speaks for where it is read**: the
/// lane's half of the read door, for a margin's sign and for a value's
/// ends, its validity and whether it is bounded ([`ends`]). Every [`Real`] declares it and none defaults
/// it, so a new scalar does not compile until it says which side it is
/// on.
///
/// - **`f64`** (and the K recorder `Probe`): a point. The number is the
///   value's ends, and its rounded reading is the comparison the construction makes, `Sym<f64>` asks
///   the identity test where it does not settle, and there is no box to
///   read an expression over.
/// - **`Interval`**: as a lane of `Sym`, the value of one quantity over
///   the parameter box the session brackets; its decisions and its ends
///   pass the read door. Bare, outside `Sym`, it is one real at a point or a box
///   in a chart's own coordinates and decides on its own enclosure.
/// - **`Dual<T>`**: `None`: a dual's value part is not asked.
/// - **`Sym<T>`**: what its lane speaks for.
pub trait LaneBox: Copy {
    /// The value's reading over the box `Sym<Self>` speaks for (an
    /// invalid one included), or `None` where it speaks for no box and
    /// every read is of its value alone.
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
    counts: ReadCounts,
    /// Whether a bracket this session held was moved: a value made
    /// before the move encloses its real over the old bracket, so a
    /// meet with it may take one end from each box ([`meet`]).
    moved: bool,
    /// The parameters minted with no bracket recorded ([`Sym::param`]):
    /// a value made of one encloses its real at the value it was given,
    /// so a bracket recorded for it later is a move.
    ///
    /// [`Sym::param`]: super::Sym::param
    bare: super::IndetMap<()>,
}

impl Memo {
    /// What a recorded or moved bracket for `p` leaves: the counts,
    /// whether a bracket was ever moved (`moved`: recorded where one was,
    /// or where `p` was minted with none), the parameters minted bare,
    /// and nothing read over the old brackets. Reads made between
    /// brackets recorded one at a time are therefore made again, at a cost
    /// cubic in the brackets; the drive binds them all before it reads.
    pub(super) fn forget(&mut self, p: u128, moved: bool) {
        let moved = self.moved || moved || self.bare.contains_key(&p);
        *self = Self {
            counts: self.counts,
            moved,
            bare: core::mem::take(&mut self.bare),
            ..Self::default()
        };
    }

    /// `p` was minted with no bracket recorded.
    pub(super) fn minted_bare(&mut self, p: u128) {
        self.bare.insert(p, ());
    }
}

/// **What the door did in this leaf**: a count of each outcome of an
/// ask, and of the nodes its walks computed. A receipt of the leaf's
/// session, read through [`read_counts`]; the door's cost is guarded in
/// these counts and not in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadCounts {
    /// Asks the door took (it was open).
    pub asks: u64,
    /// Asks it settled with a definite sign or a measured zero.
    pub decided: u64,
    /// Of those, settled by the normal form's enclosure.
    pub by_form: u64,
    /// Of those, settled by the early form's enclosure.
    pub by_early: u64,
    /// Asks it read and left unsettled.
    pub unsettled: u64,
    /// Asks no method read, or whose two enclosures missed.
    pub declined: u64,
    /// Nodes its walks computed: the opening predicate's and each
    /// domain rule's first-order walk, each node at most once a leaf.
    pub walked: u64,
}

/// **This leaf's door counts**, `None` outside a session.
#[must_use]
pub fn read_counts() -> Option<ReadCounts> {
    SESSION.with(|s| s.borrow().as_ref().map(|sess| sess.reads.counts))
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

/// **What a value brings to the door's reads**: its enclosure where it is
/// valid, and the rule its expression is then read under; an invalid one
/// encloses nothing, and its expression answers alone, where every
/// operation is shown inside its domain ([`Domain`]).
fn asked_of(value: Interval) -> (Option<Interval>, Domain) {
    if value.is_certified() {
        (Some(value), Domain::Held)
    } else {
        (None, Domain::Checked)
    }
}

/// A method's enclosure `e` met with what is held already ([`meet`]): `e`
/// itself where nothing is ([`asked_of`]), `None` where the two miss.
fn met(at: Option<Interval>, e: Interval) -> Option<Interval> {
    at.map_or(Some(e), |v| meet(v, e))
}

/// **The read door**: the sign of the margin `node`, whose value reads
/// `value` over the box and no definite sign, read on the intersection
/// of `value` (where it is valid) and each method's enclosure.
///
/// `None` where the door is shut or declines: no method gave an
/// enclosure, or the two enclosures miss each other (a value made before
/// its bracket moved; [`meet`]). The value's answer stands there.
/// Otherwise the intersection's own reading, settled or not.
pub(super) fn read(
    node: SymId,
    value: Interval,
    against: Against,
) -> Option<Result<SettledSign, OpenSign>> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        read_in(sess, node, value, against)
    })
}

/// **The door's first method alone** ([`first_order`]), which is all a
/// bound over a stretch is read by past its number
/// ([`Asks::HullBound`](super::Asks::HullBound)): the sign of `node` on the
/// meet of `value` and its first-order enclosure, settled or not. `None`
/// where the door is shut or declines, and the value's answer stands.
pub(super) fn read_first_order(
    node: SymId,
    value: Interval,
    against: Against,
) -> Option<Result<SettledSign, OpenSign>> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        if !opens(sess, node) {
            return None;
        }
        sess.reads.counts.asks += 1;
        let View::Met { x, e } = first_view(sess, node, value) else {
            sess.reads.counts.declined += 1;
            return None;
        };
        if let Some(decided) = settled(sess, x, e, against) {
            sess.reads.counts.decided += 1;
            return Some(Ok(decided));
        }
        unsettled(sess, x, against)
    })
}

/// **A moving value's one view of its ends** (E12: a value whose
/// expression holds a parameter bracketed with real width is read
/// through its expression, its ends included): the certified enclosure
/// [`first_view`] reads, the one a sign is read on first. `None` where
/// the door is shut for `node` (nothing in its expression moves), where
/// a bracket this session held was moved, and where the expression
/// gives no enclosure: the value's own answer, a refusal included, is
/// its read there.
///
/// An invalid value has ends here exactly where its expression is shown
/// defined at every member ([`Domain::Checked`]), so validity and the
/// ends are one answer.
///
/// **The normal form is not asked.** A sign may read its enclosure
/// besides ([`read`]), so a value can have a sign its ends do not show;
/// they never contradict, since the form's enclosure is met with this
/// one. It is left out because the ends of a value are asked of every
/// value a lane touches and the form is built for a margin: building one
/// spends the session's budget, which a decision's identity test would
/// then find spent, and answering with a form only where one is already
/// built would make the ends depend on what was asked before.
pub(super) fn ends(node: SymId, value: Interval) -> Option<Interval> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut()?;
        // After a moved bracket the value encloses its real over the
        // old box and the expression is read over the new one: their
        // meet holds neither family, so the value's own ends stand
        // (`settled`'s rule).
        if sess.reads.moved || !opens(sess, node) {
            return None;
        }
        match first_view(sess, node, value) {
            View::Met { x, .. } => Some(x),
            View::Unread | View::Missed => None,
        }
    })
}

/// What [`first_view`] reads of a moving value.
enum View {
    /// `x`, the value's enclosure met with `e`, its expression's; `x` is
    /// `e` where the value is invalid and has no enclosure to meet.
    Met { x: Interval, e: Interval },
    /// The expression gives no enclosure.
    Unread,
    /// The two miss each other ([`meet`]).
    Missed,
}

/// **The door's one view of a moving value**: `value` (where it is
/// valid) met with the first-order enclosure of its expression over the
/// leaf's brackets. The ends ([`ends`]) and the first read of a sign
/// ([`read_in`], [`read_first_order`]) are both this, over one enclosure of the node: that is
/// remembered per node for the leaf and is a function of the node and
/// the brackets alone, so the answer does not depend on what was read
/// before. The meet is taken per ask, since one node can stand under
/// more than one number ([`Sym::meeting`](super::Sym)).
fn first_view(sess: &mut Session, node: SymId, value: Interval) -> View {
    let (at, domain) = asked_of(value);
    let Some(e) = first_order(sess, node, domain) else {
        return View::Unread;
    };
    met(at, e).map_or(View::Missed, |x| View::Met { x, e })
}

/// **Whether the door is open for `node`**: the one place its condition
/// is written. It is open where the session's rules leave it open
/// ([`super::SymRules::read_door`]) and the node's expression reaches a
/// parameter whose bracket has real width. Everywhere else (every node
/// of a zero-width replay, and fixed geometry inside a wide leaf) the
/// value's operation-by-operation interval is the read, as the plain
/// lane reads it, so a witness and its zero-width replay record alike by
/// construction (ERROR-DESIGN E6).
fn opens(sess: &mut Session, node: SymId) -> bool {
    sess.rules.read_door && moves(sess, node)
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
        sess.reads.counts.walked += 1;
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
    against: Against,
) -> Option<Result<SettledSign, OpenSign>> {
    if !opens(sess, node) {
        return None;
    }
    sess.reads.counts.asks += 1;
    let (mut at, domain) = asked_of(value);
    let held = domain == Domain::Held;
    // 1. The first-order enclosure: the value's ends ([`ends`]).
    match first_view(sess, node, value) {
        View::Met { x, e } => {
            if let Some(decided) = settled(sess, x, e, against) {
                sess.reads.counts.decided += 1;
                return Some(Ok(decided));
            }
            at = Some(x);
        }
        View::Unread => {}
        View::Missed => {
            sess.reads.counts.declined += 1;
            return None;
        }
    }
    // 2. The normal form's enclosure, where the value is valid (the form
    // is an exact rewrite where the expression is defined, so it says
    // nothing about an invalid value's domain).
    if held && let Some(e) = form_enclosure(sess, node) {
        let Some(x) = met(at, e) else {
            sess.reads.counts.declined += 1;
            return None;
        };
        if let Some(decided) = settled(sess, x, e, against) {
            sess.reads.counts.decided += 1;
            sess.reads.counts.by_form += 1;
            return Some(Ok(decided));
        }
        at = Some(x);
    }
    // 3. PROBE: the early form's enclosure, with the review's mutants.
    let mt = probe::mutant();
    if mt != 1 && (held || mt == 2) {
        let t0 = std::time::Instant::now();
        let before = sess.over_brackets.forms_early.len();
        let got = early_enclosure(sess, node);
        probe::note(t0.elapsed(), sess.over_brackets.forms_early.len() - before, got.is_some());
        if got.is_none() && mt == 5 {
            sess.reads.counts.declined += 1;
            return None;
        }
        if let Some(e) = got {
            let m = if mt == 3 { Some(e) } else { met(at, e) };
            let Some(x) = m else {
                debug_assert!(
                    sess.reads.moved || mt == 7,
                    "`{}`: the early form's enclosure {e:?} misses the margin's own {at:?}: a rule \
                     rewrote it to another real",
                    crate::k_stats::current_predicate(),
                );
                sess.reads.counts.declined += 1;
                return None;
            };
            if let Some(decided) = settled(sess, x, e, against) {
                sess.reads.counts.decided += 1;
                sess.reads.counts.by_early += 1;
                probe::settled();
                if mt == 4 {
                    return Some(Ok(SettledSign { margin: decided.margin.as_proven(), ..decided }));
                }
                return Some(Ok(decided));
            }
            at = Some(x);
        }
    }
    // Neither method narrowed an invalid value: no read.
    let Some(x) = at else {
        sess.reads.counts.declined += 1;
        return None;
    };
    unsettled(sess, x, against)
}

/// **The door's answer where no method settled `x`**, the intersection it
/// read: `x`'s own escalation.
fn unsettled(
    sess: &mut Session,
    x: Interval,
    against: Against,
) -> Option<Result<SettledSign, OpenSign>> {
    // read-door: door — the intersection's own reading, unsettled
    match x.sign_within(against) {
        // Only a zero `settled` refused reads as settled here: the door
        // declines it, and the value's answer stands.
        Ok(_) => {
            sess.reads.counts.declined += 1;
            None
        }
        escalation => {
            sess.reads.counts.unsettled += 1;
            Some(escalation)
        }
    }
}

/// **The meet `x` of the value and a method's enclosure `e`, where it
/// settles and the door may answer so.** A definite sign stands
/// whichever boxes the two enclose over: the value alone read no sign,
/// so the meet's end past the band is `e`'s, and every member reads it
/// over `e`'s box. A `Zero` takes one end from each, which is sound only
/// where both enclose one real over one box; after a bracket the
/// session held was moved (a value made over the old bracket, its
/// expression read over the new one) a `Zero` stands only where `e`
/// alone reads it. That covers the `Zero` of a reading that asks for no
/// sign ([`Against`]): the value did not answer it, so an end that does is
/// a method's.
fn settled(sess: &Session, x: Interval, e: Interval, against: Against) -> Option<SettledSign> {
    // read-door: door — the intersection with a method's enclosure
    let decided = x.sign_within(against).ok()?;
    // read-door: door — a zero across a moved bracket, on the method alone
    let alone = || matches!(e.sign_within(against), Ok(d) if d.sign == Sign::Zero);
    (decided.sign != Sign::Zero || !sess.reads.moved || alone()).then_some(decided)
}

/// **`a ∩ b`**, the door's one intersection: of the value's enclosure
/// and a method's, and of an operation's natural enclosure and its
/// first-order range ([`make`]). `None` where they miss or one is refused.
///
/// Two enclosures of one real over one box cannot miss. They can over
/// two boxes: a value made before its bracket moved ([`Sym::param_over`]
/// twice in one session) encloses its real over the first bracket, and
/// its expression is read over the second. Where the two miss the door
/// declines: the value's answer stands. Where they meet, the value is
/// read only because it read no sign (a definite one is never re-asked),
/// so a definite sign of the meet is the new enclosure's own; a `Zero`
/// takes one end from each and is not, so after a moved bracket the
/// door answers `Zero` only where the new enclosure alone reads it
/// ([`settled`]). Not `Interval::meet_readings`, whose two readings are
/// of one real by contract and whose miss is a defect it asserts.
///
/// [`Sym::param_over`]: super::Sym::param_over
fn meet(a: Interval, b: Interval) -> Option<Interval> {
    let (a, b) = (a.ends()?, b.ends()?);
    let (lo, hi) = (a.lo().max(b.lo()), a.hi().min(b.hi()));
    (lo <= hi).then(|| Interval::from_bounds(lo, hi))
}

/// PROBE: the review's switch and receipts.
#[doc(hidden)]
#[allow(missing_docs)]
pub mod probe {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static ASKS: AtomicU64 = AtomicU64::new(0);
    pub static READ: AtomicU64 = AtomicU64::new(0);
    pub static SETTLED: AtomicU64 = AtomicU64::new(0);
    pub static BUILT: AtomicU64 = AtomicU64::new(0);
    pub static NANOS: AtomicU64 = AtomicU64::new(0);
    pub static WORST: AtomicU64 = AtomicU64::new(0);
    /// 0 none, 1 off, 2 invalid asked, 3 not met, 4 proven, 5 no enclosure
    /// declines, 6 the early memo kept across a bracket, 7 a miss is quiet.
    pub fn mutant() -> u8 {
        static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
        *M.get_or_init(|| std::env::var("EARLY_MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0))
    }
    pub(super) fn note(t: std::time::Duration, built: usize, read: bool) {
        let n = u64::try_from(t.as_nanos()).unwrap_or(u64::MAX);
        ASKS.fetch_add(1, Relaxed);
        READ.fetch_add(u64::from(read), Relaxed);
        BUILT.fetch_add(built as u64, Relaxed);
        NANOS.fetch_add(n, Relaxed);
        WORST.fetch_max(n, Relaxed);
    }
    pub(super) fn settled() {
        SETTLED.fetch_add(1, Relaxed);
    }
    pub fn take() -> [u64; 6] {
        [&ASKS, &READ, &SETTLED, &BUILT, &NANOS, &WORST].map(|c| c.swap(0, Relaxed))
    }
}

/// The normal form's enclosure over the brackets: the margin's plain
/// form, built within the session's budget (or read from its memo where
/// the identity test built it), enclosed through its atoms.
fn form_enclosure(sess: &mut Session, node: SymId) -> Option<Interval> {
    let form = plain_form(sess, node);
    signed::enclose_form(&form, sess)
}

/// The early form's enclosure over the brackets, `None` where the
/// session's rules build none: the form the identity test reads for zero,
/// from its memo or built here.
fn early_enclosure(sess: &mut Session, node: SymId) -> Option<Interval> {
    if !sess.rules.early {
        return None;
    }
    let form = early_form(sess, node);
    signed::enclose_form(&form, sess)
}

// ------------------------------------------------------------------
// The first-order enclosure.
// ------------------------------------------------------------------

/// **One node's first-order form** over the leaf's moving parameters:
/// the real at a member whose parameters sit at `centre + εᵢ·half-widthᵢ`
/// is `c + Σ k[i]·εᵢ + r·δ` for some `δ` in `[-1, 1]`, and lies in `v`.
///
/// **The remainder band is the meet of two that each hold the real less
/// its linear part.** At each member `real − Σkᵢεᵢ` lies in the parts'
/// band `c ± r` (the operation's own), and in the range's band
/// `mid(v) ± (rad(v) + Σ|kᵢ|)`: the real lies in `v` (the meet of the
/// form's range and the operation read on its arguments' ranges, both
/// enclosures of it) and `Σkᵢεᵢ` in `±Σ|kᵢ|`. [`make`] keeps their meet,
/// re-centred on its midpoint, where that gives the smaller remainder; so
/// a remainder grown at an operation whose range stayed sharp does not
/// outlive that range where the linear part later cancels, and the
/// remainder never exceeds the parts' own. [`mid`] bounds a half-width
/// outward and every sum is taken in outward-rounded [`Interval`]
/// arithmetic. One exception: where `v` is too wide to halve to a finite
/// midpoint (a range that ends at an overflowed `±∞`, which an overflowed
/// natural enclosure does not narrow), the parts' band stands alone.
#[derive(Debug)]
pub(super) struct Affine {
    c: f64,
    k: Box<[f64]>,
    r: f64,
    v: Ends,
}

impl Affine {
    /// The range `v`, as an enclosure.
    fn range(&self) -> Interval {
        self.v.into()
    }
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
    let before = memo.len();
    let out = walk(sess, &mut memo, node, &axes, domain);
    sess.reads.counts.walked += (memo.len() - before) as u64;
    *match domain {
        Domain::Held => &mut sess.reads.held,
        Domain::Checked => &mut sess.reads.checked,
    } = memo;
    out.map(|a| a.range())
}

fn iv(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// The larger magnitude of `x`'s ends, NaN where it does not certify.
fn mag(x: Interval) -> f64 {
    x.ends().map_or(f64::NAN, Ends::mag)
}

/// The midpoint of `x` and an upper bound on its distance to either end.
/// Spelled `lo + ½(hi − lo)`, which a point at `f64::MAX` keeps finite
/// (`½(lo + hi)` overflows there, and a `min(·, f64::MAX)` cap would
/// decline every read above it).
fn mid(x: Ends) -> (f64, f64) {
    let m = crate::bracket_mid(x.pair());
    let above = certified_hi(iv(x.hi()) - iv(m));
    let below = certified_hi(iv(m) - iv(x.lo()));
    (m, max_bound(max_bound(above, below), 0.0))
}

/// The hull of a range and an enclosure, refused where the second is.
fn hull(a: Ends, b: Interval) -> Interval {
    Interval::from(a).enclosure_hull(b)
}

/// An outward bound on `r + Σ|k|`.
fn radius(k: &[f64], r: f64) -> f64 {
    let mut rad = iv(r);
    for x in k {
        rad = rad + iv(x.abs());
    }
    certified_hi(rad)
}

/// `[c − r, c + r]`, outward.
fn band(c: f64, r: f64) -> Interval {
    (iv(c) - iv(r)).enclosure_hull(iv(c) + iv(r))
}

/// **An affine form from interval-valued parts**: centre `c`,
/// coefficients `k`, remainder bound `r`, and `nat`, another enclosure of
/// the same real (the op read on its arguments' ranges). Each interval
/// part is split into its midpoint and a deviation the remainder takes,
/// and the range `v` is the form's range met with `nat`. The remainder is
/// then the meet of two bands that each hold `real − Σkᵢεᵢ`: the parts'
/// own, `c ± r`, and the range's, `mid(v) ± (rad(v) + Σ|kᵢ|)`, re-centred
/// on the meet's midpoint ([`Affine`]). `None` where a part is no
/// certified finite value or the two enclosures miss each other.
fn make(c: Interval, k: &[Interval], r: Interval, nat: Interval) -> Option<Affine> {
    let (cm, cd) = mid(c.ends()?);
    let mut rr = iv(r.ends()?.mag()) + iv(cd);
    let mut ks = Vec::with_capacity(k.len());
    for x in k {
        let (m, d) = mid(x.ends()?);
        ks.push(m);
        rr = rr + iv(d);
    }
    let r = certified_hi(rr);
    if !(cm.is_finite() && r.is_finite() && ks.iter().all(|x| x.is_finite())) {
        return None;
    }
    let rad = radius(&ks, r);
    let range = band(cm, rad);
    let v = if nat.is_certified() {
        meet(nat, range)?
    } else {
        range
    }
    .ends()?;
    let (c, r) = remainder_band(cm, r, &ks, v);
    Some(Affine {
        c,
        k: ks.into(),
        r,
        v,
    })
}

/// **The form's centre and remainder**: the meet of the parts' band
/// `cm ± r` and the range's band `mid(v) ± (rad(v) + Σ|kᵢ|)`, re-centred
/// on the meet's midpoint, where that gives a smaller remainder; else
/// `(cm, r)`. Where `mid(v)` or the range's band is not finite (a range
/// too wide to halve) the parts' band stands.
fn remainder_band(cm: f64, r: f64, ks: &[f64], v: Ends) -> (f64, f64) {
    let (vm, vd) = mid(v);
    let alt = certified_hi(iv(vd) + iv(radius(ks, 0.0)));
    // The bands are built only from finite parts.
    if !(vm.is_finite() && alt.is_finite()) {
        return (cm, r);
    }
    match meet(band(cm, r), band(vm, alt))
        .and_then(Bounds::ends)
        .map(mid)
    {
        Some((m, d)) if d < r && m.is_finite() => (m, d),
        _ => (cm, r),
    }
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
    let fx = f(x.range());
    if !fx.is_certified() {
        return None;
    }
    let around = hull(x.v, iv(x.c));
    let (f0, d) = (f(iv(x.c)), df(around));
    if !(f(around).is_certified() && d.is_certified() && f0.is_certified()) {
        return fresh(fx, axes);
    }
    let alpha = iv(mid(d.ends()?).0);
    let e = (d - alpha) * (around - iv(x.c));
    lin(&[(alpha, x)], f0 - alpha * iv(x.c) + e, fx, axes)
}

/// `a·b` = `ac·bc + ac·(b − bc) + bc·(a − ac) + (a − ac)(b − bc)`.
fn product(a: &Affine, b: &Affine, axes: usize) -> Option<Affine> {
    let cross = Interval::from_bounds(-1.0, 1.0) * iv(radius(&a.k, a.r)) * iv(radius(&b.k, b.r));
    let (ac, bc) = (iv(a.c), iv(b.c));
    lin(
        &[(bc, a), (ac, b)],
        cross - ac * bc,
        a.range() * b.range(),
        axes,
    )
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
        a.range() - b.range(),
        axes,
    )?;
    let half = iv(0.5);
    let spread = Interval::from_bounds(-1.0, 1.0) * iv(d.v.mag()) * half;
    lin(&[(half, a), (half, b)], spread, nat, axes)
}

/// **The first-order walk** of `root`'s graph into `memo`, children
/// first, without recursion. **This is where a selection's arm is read**
/// (ERROR-DESIGN E12), off the operands' forms and not off the number the
/// selection was made with, which may be the hull of its arms: a `select`
/// by the sign of its decision, read first so that only the arm it takes is
/// walked ([`select_arms`]), and in [`node`] a `min` or a `max` by the order
/// of its operands, an `abs` by its operand's sign and a `copysign` by its
/// second's. Where the sign or the order is open over the box, both arms
/// are read.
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
#[expect(
    clippy::too_many_lines,
    reason = "one arm per `SymOp`, the walk's whole rule table in one match"
)]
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
                    let c = crate::bracket_mid((iv(lo), iv(hi)));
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
        // A literal is its number; a place is one number at every member
        // of the box whose build chose it, so its point is its enclosure
        // there; a margin's bound is one number for the box.
        SymOp::Lit | SymOp::Numbered(_) => fresh(iv(n.held_number()?), np),
        SymOp::Pi => fresh(<Interval as Real>::pi(), np),
        // An opaque value has no expression: a proposal a check admitted
        // (within the band of its point, not enclosed by it), a value
        // found by iteration, a bracket another engine handed back. Its
        // number is no enclosure of its real at every member, so the
        // read declines. The free variable of a limb identity is no value
        // over the box either.
        SymOp::Opaque | SymOp::Free => None,
        SymOp::Add | SymOp::Sub => {
            let (a, b) = (kid(0)?, kid(1)?);
            let s = if n.op == SymOp::Add { 1.0 } else { -1.0 };
            lin(
                &[(one, &a), (iv(s), &b)],
                Interval::zero(),
                a.range() + iv(s) * b.range(),
                np,
            )
        }
        SymOp::Neg => {
            let a = kid(0)?;
            lin(&[(-one, &a)], Interval::zero(), -a.range(), np)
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
            // A centre re-centred on its range lies in `v`, so `a.c > 0`
            // decides only for a form whose centre is the parts' own.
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
                Domain::Checked if a.v.lo() >= 0.0 => fresh(Real::sqrt(a.range()), np),
                _ => None,
            }
        }
        SymOp::Abs => {
            let a = kid(0)?;
            if a.v.lo() >= 0.0 {
                Some(Affine::clone_of(&a))
            } else if a.v.hi() <= 0.0 {
                lin(&[(-one, &a)], Interval::zero(), -a.range(), np)
            } else {
                // |x| lies between x and −x.
                let neg = lin(&[(-one, &a)], Interval::zero(), -a.range(), np)?;
                between(&a, &neg, Real::abs(a.range()), np)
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
        SymOp::Floor => fresh(Real::floor(kid(0)?.range()), np),
        SymOp::Copysign => {
            let (a, b) = (kid(0)?, kid(1)?);
            let m = Real::abs(a.range());
            let v = if b.v.lo() > 0.0 {
                m
            } else if b.v.hi() < 0.0 {
                -m
            } else {
                m.enclosure_hull(-m)
            };
            fresh(v, np)
        }
        SymOp::Atan2 => {
            let (y, x) = (kid(0)?, kid(1)?);
            let image = Real::atan2(y.range(), x.range());
            if !image.is_certified() {
                return None;
            }
            let (yr, xr) = (hull(y.v, iv(y.c)), hull(x.v, iv(x.c)));
            let den = Real::powi(xr, 2) + Real::powi(yr, 2);
            let f0 = Real::atan2(iv(y.c), iv(x.c));
            let off_the_cut = xr.ends()?.lo() > 0.0 || yr.ends()?.mig() > 0.0;
            if !(off_the_cut && certified_lo(den) > 0.0 && f0.is_certified()) {
                return fresh(image, np);
            }
            let (dy, dx) = (xr / den, -(yr / den));
            let (ay, ax) = (iv(mid(dy.ends()?).0), iv(mid(dx.ends()?).0));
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
            // What is read where `a` is the smaller, and where `b` is.
            let (a_first, b_first) = if min { (&a, &b) } else { (&b, &a) };
            if a.v.hi() <= b.v.lo() {
                return Some(Affine::clone_of(a_first));
            }
            if b.v.hi() <= a.v.lo() {
                return Some(Affine::clone_of(b_first));
            }
            // Two ranges that overlap may still be in one order at every
            // member: what the two share cancels in `a − b`. The identity
            // test reads the same order off normal forms
            // (`signed::order`).
            let d = lin(
                &[(one, &a), (-one, &b)],
                Interval::zero(),
                a.range() - b.range(),
                np,
            )?;
            if d.v.hi() <= 0.0 {
                Some(Affine::clone_of(a_first))
            } else if d.v.lo() >= 0.0 {
                Some(Affine::clone_of(b_first))
            } else {
                // (a + b)/2 ∓ |a − b|/2
                let nat = if min {
                    Real::min(a.range(), b.range())
                } else {
                    Real::max(a.range(), b.range())
                };
                let s = Interval::from_bounds(0.0, d.v.mag()) * iv(0.5);
                let half = iv(0.5);
                lin(&[(half, &a), (half, &b)], if min { -s } else { s }, nat, np)
            }
        }
        // A hull is a function of its operands' enclosures, not of the
        // reals they stand for: its real lies in the hull of the two,
        // and nothing ties it to the parameters.
        SymOp::Hull => {
            let (a, b) = (kid(0)?, kid(1)?);
            fresh(hull(a.v, b.range()), np)
        }
        SymOp::Select => {
            let c = kid(0)?;
            if let &[arm] = select_arms(Some(&c)) {
                return kid(arm).map(|a| Affine::clone_of(&a));
            }
            let (a, b) = (kid(1)?, kid(2)?);
            between(&a, &b, hull(a.v, b.range()), np)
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

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::indexing_slicing
)]
#[path = "read_review_rows.rs"]
mod review_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::{
        ParamSymbol, Sym, SymBudget, SymCounts, SymRules, session_counts, with_session_rules,
    };
    use super::*;
    use crate::predicate::{Band, Sign};
    use crate::test_support::RawEnds as _;
    use crate::tolerance::Tol;

    type S = Sym<Interval>;

    crate::decisions! {
        /// What this module's rows pick.
        enum PickAsked {
            PickRow,
        }
    }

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
    fn decided(m: S) -> Result<SettledSign, OpenSign> {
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

    /// **The identity test proves no zero through a place's number**:
    /// two places of one number are two unknowns, and a place is not the
    /// literal of its number, while one place less itself is zero. Red
    /// where a place's indeterminate is keyed by its bits, or its form is
    /// its number's constant.
    #[test]
    fn the_identity_test_keeps_a_place_an_unknown() {
        use crate::real::Expression;
        let (out, _) = shipped(|| {
            let (p, q) = (S::from_place(0.5), S::from_place(0.5));
            [
                (p - q).node().proves_zero().is_some(),
                (p - lit(0.5)).node().proves_zero().is_some(),
                ((p + lit(1.0)) - lit(1.0) - p)
                    .node()
                    .proves_zero()
                    .is_some(),
            ]
        });
        assert_eq!(
            out,
            [false, false, true],
            "two places, a place and its literal, a place less itself"
        );
    }

    /// **A cap at the largest float is read through**: `min(m, f64::MAX)`,
    /// `m` the twice-read margin above, is decided as `m` is. Red where
    /// the door's midpoint of the point `f64::MAX` overflows (`½(lo + hi)`
    /// is `+∞` there), so the cap, and every node above it, declines: the
    /// tour's pin 1 `geom_brep::WedgeRead::Sign` at four links (BOXFINISH M31b).
    #[test]
    fn a_cap_at_the_largest_float_is_read_through() {
        let ((out, counts), _) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            let m = Real::min((x + lit(0.5)) - x - lit(0.25), lit(f64::MAX));
            (decided(m), read_counts().expect("a session"))
        });
        assert_eq!(out.map(|d| d.sign), Ok(Sign::Positive), "{out:?}");
        assert_eq!(
            (counts.decided, counts.by_form),
            (1, 0),
            "the first-order read settles it: {counts:?}"
        );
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

    /// `√(x²) − |x| − pad`: one distance in two spellings, `pad` apart.
    fn two_spellings(x: S, pad: f64) -> S {
        (x * x).sqrt() - x.abs() - lit(pad)
    }

    /// The box the two spellings are read over, and a pad past the band.
    fn quarter() -> (S, f64) {
        (param("x", 0.2, 0.3), 20.0 * Tol::witness().eps())
    }

    /// **Two spellings of one distance leave their pad, whatever the
    /// box**: `√(x²) − |x| − pad` over `0.25 ± 0.05` is `−pad` at every member,
    /// and is decided so. Its value is as wide as the box and its first-order
    /// enclosure as the box's square, about 0.01, and its normal form keeps
    /// the root and the magnitude as two unknowns. Undecided without the
    /// door's third method.
    #[test]
    fn two_spellings_of_one_distance_leave_their_pad() {
        let ((out, counts), sym) = shipped(|| {
            let (x, pad) = quarter();
            let m = two_spellings(x, pad);
            (decided(m), read_counts().expect("a session"))
        });
        let read = out.expect("the early form is the constant");
        assert_eq!(read.sign, Sign::Negative);
        assert!(!read.margin.proven(), "a read is no theorem");
        assert_eq!(
            (counts.decided, counts.by_form, counts.by_early),
            (1, 0, 1),
            "{counts:?}"
        );
        assert_eq!((sym.symbolic, sym.numeric), (0, 1), "{sym:?}");
    }

    /// **An invalid value is not read on its early form**: the same margin,
    /// with `√(x² − x²)²` added, which the rules drop, over a value whose
    /// root leaves its domain. The form says nothing of whether the expression
    /// has a value, so the value's answer stands. Red where the third method
    /// is asked of an invalid value.
    #[test]
    fn an_invalid_value_is_not_read_on_its_early_form() {
        let ((out, counts), _) = shipped(|| {
            let (x, pad) = quarter();
            let nothing = (x * x - x * x).sqrt();
            let m = two_spellings(x, pad) + nothing * nothing;
            assert!(!m.value().is_certified(), "the value is invalid");
            (decided(m), read_counts().expect("a session"))
        });
        assert!(out.is_err(), "the value's answer stands: {out:?}");
        assert_eq!(counts.by_early, 0, "{counts:?}");
    }

    /// **An early form wider than the value leaves the value's ends**:
    /// `(x − 1)² + 0.005` over `1 ± 0.1`, whose value is `[-0.005, 0.015]`,
    /// expands to `x² − 2x + 1.005`, enclosed on `[-0.4, 0.4]`. The margin
    /// stays undecided, on no more than its value.
    #[test]
    fn a_wider_early_form_leaves_the_values_ends() {
        let ((value, out, counts), _) = shipped(|| {
            let x = param("x", 0.9, 1.1);
            let m = (x - lit(1.0)) * (x - lit(1.0)) + lit(0.005);
            let early = SESSION.with(|s| {
                let mut slot = s.borrow_mut();
                early_enclosure(slot.as_mut().expect("a session"), m.node())
            });
            let early = early.expect("a polynomial is enclosed");
            assert!(early.lo() < -0.1 && early.hi() > 0.1, "{early:?}");
            (m.value(), decided(m), read_counts().expect("a session"))
        });
        let open = out.expect_err("the value holds zero, and so do the enclosures");
        let (lo, hi) = open.margin.bounds().expect("the ends read");
        assert!(value.lo() <= lo && hi <= value.hi(), "[{lo:e}, {hi:e}]");
        assert_eq!((counts.unsettled, counts.by_early), (1, 0), "{counts:?}");
    }

    /// **An early form that no enclosure reads declines**: two spellings
    /// of one distance whose root holds an opaque value, beside that
    /// value. The spellings cancel and the opaque value stays, so the form is
    /// not enclosed and the margin's own answer stands.
    #[test]
    fn an_early_form_with_no_enclosure_declines() {
        let ((out, counts), _) = shipped(|| {
            let (x, pad) = quarter();
            let o = S::opaque(Interval::from_bounds(-1e-3, 1e-3));
            (
                decided(two_spellings(x, pad) + o),
                read_counts().expect("a session"),
            )
        });
        assert!(out.is_err(), "{out:?}");
        assert_eq!((counts.asks, counts.by_early), (1, 0), "{counts:?}");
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

    /// **A free variable has no enclosure**, so a value over one
    /// declines. `(f + x) − x + 1.5`, `f` free at
    /// `[-1, 1]` and `x` over `[0, 1]`: the value straddles (`[-0.5, 3.5]`)
    /// and the door, which reads no enclosure for `f`, leaves it so. Red
    /// where the door reads the free variable's number as an enclosure
    /// (then `f + 1.5` reads positive).
    #[test]
    fn a_free_variable_declines() {
        let ((out, counts), _) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            let free = S::free(Interval::from_bounds(-1.0, 1.0));
            (
                decided((free + x) - x + lit(1.5)),
                read_counts().expect("a session"),
            )
        });
        assert!(out.is_err(), "no expression is read: {out:?}");
        assert_eq!(
            (counts.asks, counts.decided),
            (1, 0),
            "the door was asked and read nothing: {counts:?}"
        );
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
    /// point readings must meet the first-order enclosure: each point
    /// reading encloses the member's real, so a disjoint one is a member
    /// outside. Red under the mutant that drops the first-order remainder.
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
                    // The point reading encloses the real at the member, so
                    // the door's enclosure holds the member's real only if
                    // the two meet (the contract); a point reading may poke
                    // out of it by rounding on a correct door.
                    let at = f(S::from_f64(px), S::from_f64(py)).value();
                    assert!(
                        at.lo() <= enc.hi() && enc.lo() <= at.hi(),
                        "{what} at ({px}, {py}) reads [{:e}, {:e}], disjoint from [{:e}, {:e}]",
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

    /// **An invalid value whose expression the door shows defined at
    /// every member, and straddling, is undecided and not invalid.**
    /// `sqrt(x² − 2x + 1.02) − 0.15` over `[0.9, 1.1]`: the value's
    /// radicand straddles zero, so the value is invalid; at every member
    /// the radicand is `(x − 1)² + 0.02 ≥ 0.02` and the margin lies in
    /// about `[-0.009, 0.023]`. The door shows the root defined and the
    /// margin straddling, so the decision is undecided over a defined
    /// expression. Red where the door's unsettled read falls back to the
    /// value's invalid answer.
    #[test]
    fn an_invalid_value_read_defined_and_straddling_is_undecided() {
        let (out, _) = shipped(|| {
            let x = param("x", 0.9, 1.1);
            let m = (x * x - lit(2.0) * x + lit(1.02)).sqrt() - lit(0.15);
            (m.value().is_certified(), decided(m))
        });
        assert!(!out.0, "the value is invalid");
        let e = out.1.expect_err("the margin straddles over the box");
        assert!(
            !e.margin.is_invalid(),
            "the expression is defined at every member: {e:?}"
        );
    }

    /// **A margin the first-order read leaves unsettled is read on its
    /// normal form**: `x·y − x·y + x − ½` over `x` in `[1, 2]`, `y` in
    /// `[3, 5]` is `x − ½`, in `[½, 3/2]` at every member. The point
    /// reading refutes it as an identity, so the identity test is not
    /// asked; the first-order read keeps both products' remainders and
    /// straddles; the normal form `x − ½` reads it positive. Red where the
    /// normal form is read only on an ask that climbed.
    #[test]
    fn a_margin_the_first_order_read_leaves_unsettled_is_read_on_its_normal_form() {
        let ((out, counts), _) = shipped(|| {
            let (x, y) = (param("x", 1.0, 2.0), param("y", 3.0, 5.0));
            let m = x * y - x * y + x - lit(0.5);
            (decided(m), read_counts().expect("a session"))
        });
        assert_eq!(out.map(|d| d.sign), Ok(Sign::Positive));
        assert_eq!((counts.decided, counts.by_form), (1, 1), "{counts:?}");
    }

    /// **A pick of a margin that is zero at every member asks the identity
    /// test nothing, and is a tie.** `x·y − y·x` over a box is undecided on
    /// its number, and at a point it reads `Zero`; a decision proves both,
    /// and a pick neither. Red where a pick is asked as a decision is.
    #[test]
    fn a_pick_of_an_identically_zero_margin_asks_for_no_proof() {
        use crate::k_stats::{Pick, steer};
        use crate::predicate::Margin;
        fn row<T: crate::Decide>(x: Sym<T>, y: Sym<T>) -> (Result<Sign, OpenSign>, Pick, [u64; 2]) {
            let m = x * y - y * x;
            let pick = steer(PickAsked::PickRow, Margin::of(m), "F32");
            let picked = session_counts().expect("a session").symbolic;
            let decided = m.sign_within(band()).map(|d| d.sign);
            let asked = session_counts().expect("a session").symbolic;
            (decided, pick, [picked, asked])
        }
        let (over_a_box, _) = shipped(|| row(param("x", 1.0, 2.0), param("y", 3.0, 5.0)));
        let at = |name, v| Sym::<f64>::param(ParamSymbol::new(test_utils::symbol_id(name)), v);
        let (at_a_point, _) = shipped(|| row(at("x", 1.5), at("y", 4.0)));
        for (lane, read) in [("box", over_a_box), ("point", at_a_point)] {
            assert_eq!(read, (Ok(Sign::Zero), Pick::Tie, [0, 1]), "{lane}");
        }
    }

    /// **A pick's zero is no entry of a deferring session's list**, where a
    /// decision's is one. Red where a pick's margin is listed.
    #[test]
    fn a_pick_leaves_a_deferring_session_nothing_to_discharge() {
        use crate::k_stats::{Pick, steer};
        use crate::predicate::Margin;
        let listed = || {
            SESSION.with(|s| {
                let s = s.borrow();
                let list = s.as_ref().and_then(|s| s.deferred.as_ref());
                list.expect("a deferring session").len()
            })
        };
        let (out, _) = super::super::deferred::with_deferred_session(
            budget(),
            SymRules::shipped(),
            super::super::SymRetry::none(),
            || {
                let x = Sym::<f64>::param(ParamSymbol::new(test_utils::symbol_id("x")), 1.5);
                let m = x - x;
                let pick = steer(PickAsked::PickRow, Margin::of(m), "F32");
                let after_the_pick = listed();
                let decided = m.sign_within(band()).map(|d| d.sign);
                (pick, after_the_pick, decided, listed())
            },
        );
        assert_eq!(out, (Pick::Tie, 0, Ok(Sign::Zero), 1));
    }

    /// **A pick is read by its normal form where nothing cheaper decides
    /// it**, as a decision is: the margin of
    /// [`a_margin_the_first_order_read_leaves_unsettled_is_read_on_its_normal_form`]
    /// picks the positive side. Red where a pick is read as a bound over a
    /// stretch is.
    #[test]
    fn a_pick_reads_its_normal_form() {
        use crate::k_stats::{Pick, steer};
        use crate::predicate::Margin;
        let ((pick, counts), _) = shipped(|| {
            let (x, y) = (param("x", 1.0, 2.0), param("y", 3.0, 5.0));
            let m = x * y - x * y + x - lit(0.5);
            let pick = steer(PickAsked::PickRow, Margin::of(m), "F32");
            (pick, read_counts().expect("a session"))
        });
        assert_eq!(pick, Pick::Positive);
        assert_eq!((counts.decided, counts.by_form), (1, 1), "{counts:?}");
    }

    /// **A zero across a moved bracket is the new enclosure's alone**:
    /// with `t` a thousandth of `ε`, `x` made over `[-t, 1]` holds the
    /// value `[-t, 1]`; moved to `[-1, t]`, its expression reads `[-1, t]`,
    /// and the meet `[-t, t]` lies in the zero band while the member
    /// `x = -1` is `-1`. The door declines, and the value's answer
    /// (undecided) stands. Over one bracket the same meet of two
    /// enclosures of one real is a zero every member has, and stands
    /// (`a_zero_through_the_door_is_measured`).
    #[test]
    fn a_zero_across_a_moved_bracket_is_the_new_enclosures_alone() {
        let t = Tol::witness().eps() / 1000.0;
        let ((value, read), _) = shipped(|| {
            let x = param("x", -t, 1.0);
            let _moved = param("x", -1.0, t);
            (x.own_number().sign_within(band()), x.sign_within(band()))
        });
        assert!(value.is_err(), "the value alone is undecided: {value:?}");
        assert!(
            read.is_err(),
            "no member reads zero over the new bracket: {read:?}"
        );
    }

    /// **A moving value's ends are read through the door over one
    /// bracket, and not across a moved one.** `y = x − x/2` over `[0, 1]`
    /// holds the value `[−½, 1]`; its expression reads `[0, ½]`, every
    /// member's. Moved from `[0, 1]` to `[−1, ½]`, or back, `x`'s value
    /// holds the first family and its expression the second, and their
    /// meet (`[0, ½]` either way) holds neither: the door reads no
    /// ends and the value's own stand. Red without the moved guard.
    #[test]
    fn a_moving_values_bracket_is_read_through_the_door_and_not_across_a_moved_bracket() {
        use crate::real::Bounds as _;
        let (one, _) = shipped(|| {
            let x = param("x", 0.0, 1.0);
            (x - x * lit(0.5)).ends()
        });
        let (lo, hi) = one.expect("a certified value has ends").pair();
        assert!(
            lo >= -1e-12 && hi <= 0.5 + 1e-12,
            "the expression's enclosure, [0, 1/2]: ({lo}, {hi})"
        );
        for (first, then) in [((0.0, 1.0), (-1.0, 0.5)), ((-1.0, 0.5), (0.0, 1.0))] {
            let (got, _) = shipped(|| {
                let x = param("x", first.0, first.1);
                let _moved = param("x", then.0, then.1);
                x.ends()
            });
            assert_eq!(
                got.map(crate::Ends::pair),
                Some(first),
                "{first:?} moved to {then:?}"
            );
        }
    }

    /// **An invalid value has its expression's bracket where every member
    /// is inside every operation's domain, and none elsewhere**: over `x`
    /// in `[1, 3]`, `x − x/2` holds the value `[−½, 5/2]`, so
    /// `1/(x − x/2)` and `√(x − x/2)` read no valid value, while every
    /// member has its number, `2/x` and `√(x/2)`. Over `[−1, 1]`, `√x` is
    /// undefined at half its members and `x/x` at zero. Red where an
    /// invalid value declines; where its expression is read as a valid
    /// value's ([`Domain::Held`], `√x`); where its normal form answers for
    /// it (`x/x`); and, across a moved bracket, without the moved guard.
    #[test]
    fn an_invalid_values_bracket_is_its_expressions_where_that_is_defined() {
        use crate::real::Bounds as _;
        type Expr = fn(S) -> S;
        type Row = (&'static str, Expr, fn(f64) -> f64);
        let rows: [Row; 2] = [
            (
                "1/(x − x/2)",
                |x| lit(1.0) / (x - x * lit(0.5)),
                |x| 2.0 / x,
            ),
            (
                "√(x − x/2)",
                |x| (x - x * lit(0.5)).sqrt(),
                |x| (x / 2.0).sqrt(),
            ),
        ];
        for (what, f, exact) in rows {
            let ((valid, got), _) = shipped(|| {
                let y = f(param("x", 1.0, 3.0));
                (
                    y.own_number().is_certified(),
                    y.ends().map(crate::Ends::pair),
                )
            });
            assert!(!valid, "{what}: the value is invalid");
            let (lo, hi) = got.unwrap_or_else(|| panic!("{what}: defined at every member"));
            for i in 0..=16 {
                let at = exact(1.0 + f64::from(i) / 8.0);
                assert!(
                    lo - 1e-12 <= at && at <= hi + 1e-12,
                    "{what}: ({lo}, {hi}) misses {at}"
                );
            }
            let (moved, _) = shipped(|| {
                let y = f(param("x", 1.0, 3.0));
                let _moved = param("x", 2.0, 3.0);
                y.ends().map(crate::Ends::pair)
            });
            assert_eq!(moved, None, "{what}: across a moved bracket");
        }
        // Undefined at some member: `√x`'s range inside its domain is
        // `[0, 1]`, and `x/x`'s normal form is 1, a bracket each that some
        // member does not have.
        let undefined: [(&str, Expr); 2] = [("√x", |x| x.sqrt()), ("x/x", |x| x / x)];
        for (what, f) in undefined {
            let ((form, got), _) = shipped(|| {
                let y = f(param("x", -1.0, 1.0));
                let form = SESSION.with(|s| {
                    let mut slot = s.borrow_mut();
                    form_enclosure(slot.as_mut().expect("a session"), y.node())
                });
                (form, y.ends().map(crate::Ends::pair))
            });
            assert!(what != "x/x" || form.is_some(), "{what}: the form encloses");
            assert_eq!(got, None, "{what}: some member has none");
        }
    }

    /// **A first bracket over a parameter minted bare is a move**: `x`
    /// minted by `Sym::param` with the value `[-t, 1]` (`t` a thousandth
    /// of `ε`) and no bracket encloses its real at that value; bracketed
    /// later over `[-1, t]`, its expression reads `[-1, t]`, and the meet
    /// `[-t, t]` lies in the zero band while the member `x = -1` is `-1`.
    /// The door declines, as after a moved bracket
    /// (`a_zero_across_a_moved_bracket_is_the_new_enclosures_alone`).
    #[test]
    fn a_zero_across_a_first_bracket_over_a_bare_parameter_is_the_new_enclosures_alone() {
        let t = Tol::witness().eps() / 1000.0;
        let ((value, read), _) = shipped(|| {
            let symbol = ParamSymbol::new(test_utils::symbol_id("x"));
            let x = Sym::param(symbol, Interval::from_bounds(-t, 1.0));
            let _bracketed = param("x", -1.0, t);
            (x.own_number().sign_within(band()), x.sign_within(band()))
        });
        assert!(value.is_err(), "the value alone is undecided: {value:?}");
        assert!(
            read.is_err(),
            "no member reads zero over the bracket: {read:?}"
        );
    }

    /// **The door's cost, in counts** (the guard a regression turns red):
    /// over one leaf, each node of a margin's expression is walked at
    /// most once by the opening predicate and once by each domain rule's
    /// first-order walk, however many margins over it are asked, and an
    /// ask the leaf already read walks nothing. A chain of `N` products
    /// and sums over two parameters, every prefix asked as a margin.
    #[test]
    fn the_door_walks_each_node_once_a_leaf() {
        const N: usize = 64;
        let (counts, _) = shipped(|| {
            let (x, y) = (param("x", 1.0, 2.0), param("y", -0.5, 0.5));
            let mut m = x;
            let mut margins = Vec::new();
            for i in 0..N {
                m = m * y + x - lit(i as f64);
                margins.push(m);
            }
            let wide = Interval::from_bounds(-1e300, 1e300);
            for m in &margins {
                let _ = read(m.node(), wide, band().into());
            }
            let once = read_counts().expect("a session");
            for m in &margins {
                let _ = read(m.node(), wide, band().into());
            }
            (once, read_counts().expect("a session"))
        });
        let (once, twice) = counts;
        // Each link mints `· y`, `+ x`, the literal and `− lit`: four
        // nodes, over the two parameters.
        let nodes = (4 * N + 2) as u64;
        assert_eq!(once.asks, N as u64, "{once:?}");
        assert!(
            once.walked <= 2 * nodes,
            "{} nodes walked over {nodes} distinct nodes: {once:?}",
            once.walked
        );
        assert_eq!(
            twice.walked, once.walked,
            "a second ask walks nothing: {twice:?}"
        );
    }

    /// **A clamp's remainder does not outlive its range**: `h − (h − q)`
    /// over `h` in `[0.75, 1.25]`, with
    /// `q = max(0.19, min(0.31, ¼ + 8·(sin²h + cos²h − 1)))`.
    /// The clamp's range is sharp, `[0.19, 0.31]`, and
    /// its form carries the loose remainder of `sin² + cos²` through both
    /// arms; the subtraction cancels `h`'s linear part and leaves that
    /// remainder, `[−0.31, 0.81]`, which the normal form (the clamp's
    /// `select` atoms have no enclosure) does not settle either. The form
    /// re-centred on the clamp's range reads the margin positive. Red
    /// where the form never learns from its range.
    #[test]
    fn a_clamps_remainder_does_not_outlive_its_range() {
        let ((out, counts), _) = shipped(|| {
            let h = param("h", 0.75, 1.25);
            let one = h.sin() * h.sin() + h.cos() * h.cos();
            let q = Real::max(
                lit(0.19),
                Real::min(lit(0.31), lit(0.25) + (one - lit(1.0)) * lit(8.0)),
            );
            let m = h - (h - q);
            (decided(m), read_counts().expect("a session"))
        });
        assert_eq!(out.map(|d| d.sign), Ok(Sign::Positive), "{counts:?}");
    }

    /// The first-order form `node` holds after a walk under `Held`.
    fn held_form(sess: &mut Session, node: SymId) -> Option<Arc<Affine>> {
        first_order(sess, node, Domain::Held)?;
        sess.reads.held.get(&node).cloned().flatten()
    }

    /// **Each form's remainder band holds the real less its linear part
    /// at every member**, not only its range: `h` over `[0.75, 1.25]`, 65
    /// members, `real − k·ε` meets `c ± r`. A steep clamp,
    /// `max(0.19, min(0.31, ¼ + 10(h − 1)))`, has a sharp range and a
    /// linear part far wider than it, so the range's band holds the
    /// residual only with `Σ|kᵢ|` in it; a shallow clamp and `3|h − 1| + h`
    /// have ranges whose ends lie far from the residual's centre.
    ///
    /// Red where the range's band leaves out `Σ|kᵢ|` (the steep clamp, 52
    /// members), or is centred on an end of the range rather than its
    /// midpoint (the shallow clamp, 22; `3|h − 1| + h`, 48).
    #[test]
    fn each_forms_remainder_band_holds_every_member() {
        type Expr = fn(S) -> S;
        fn clamp(x: S) -> S {
            Real::max(lit(0.19), Real::min(lit(0.31), x))
        }
        let rows: [(&str, Expr); 3] = [
            ("steep clamp", |h| {
                clamp(lit(0.25) + (h - lit(1.0)) * lit(10.0))
            }),
            ("shallow clamp", |h| {
                clamp(lit(0.25) + (h - lit(1.0)) * lit(0.4))
            }),
            ("3|h − 1| + h", |h| (h - lit(1.0)).abs() * lit(3.0) + h),
        ];
        let (lo, hi) = (0.75, 1.25);
        for (what, f) in rows {
            let (form, _) = shipped(|| {
                let q = f(param("h", lo, hi));
                SESSION.with(|s| {
                    let mut slot = s.borrow_mut();
                    held_form(slot.as_mut().expect("a session"), q.node())
                })
            });
            let a = form.unwrap_or_else(|| panic!("{what}: the first-order read declines"));
            let band = Interval::from_bounds((iv(a.c) - iv(a.r)).lo(), (iv(a.c) + iv(a.r)).hi());
            for i in 0..=64 {
                let x = lo + (hi - lo) * f64::from(i) / 64.0;
                let e = (iv(x) - iv(1.0)) / iv(0.25);
                let res = f(S::from_f64(x)).value() - iv(a.k[0]) * e;
                assert!(
                    res.hi() >= band.lo() && res.lo() <= band.hi(),
                    "{what} at h = {x}: the residual [{:e}, {:e}] misses c ± r = [{:e}, {:e}]",
                    res.lo(),
                    res.hi(),
                    band.lo(),
                    band.hi()
                );
            }
        }
    }

    /// `a + b` as `s + e` exactly (Knuth's two-sum).
    fn two_sum(a: f64, b: f64) -> (f64, f64) {
        let s = a + b;
        let bb = s - a;
        (s, (a - (s - bb)) + (b - bb))
    }

    /// **[`mid`]'s half-width is an outward bound, to the last bit**:
    /// `m − d ≤ lo` and `m + d ≥ hi` in exact arithmetic (each sum split by
    /// [`two_sum`]). Over `[−3·10⁻²⁰, 1]` the centre is `½`, `hi − m` is
    /// exact and `m − lo` rounds down to `½`; over `[−1, 3·10⁻²⁰]` the
    /// two swap. Red where either difference is rounded inward (`lo()`
    /// for `hi()`): `d` is then `½` and misses the end by `3·10⁻²⁰`.
    #[test]
    fn mid_bounds_its_half_width_outward_to_the_last_bit() {
        for (lo, hi) in [(-3e-20, 1.0), (-1.0, 3e-20), (0.1, 0.7), (-1e300, 1e-300)] {
            let (m, d) = mid(Interval::from_bounds(lo, hi).ends().unwrap());
            let (up, up_e) = two_sum(m, d);
            let (down, down_e) = two_sum(m, -d);
            assert!(
                up > hi || (up == hi && up_e >= 0.0),
                "[{lo:e}, {hi:e}]: m + d = {up:e} + {up_e:e} falls short of hi"
            );
            assert!(
                down < lo || (down == lo && down_e <= 0.0),
                "[{lo:e}, {hi:e}]: m − d = {down:e} + {down_e:e} falls short of lo"
            );
        }
    }

    /// **A read one chosen band loses, this graph's meet keeps**: a
    /// property of this one graph, not of every read (the meet can lose an
    /// ask too, more rarely). A graph drawn by the review rows' generator
    /// (seed `0x1235`, graph 2324), `−1.0620869… − max(h, select(h, h,
    /// atan(h − h³)))` over `h` in `[−0.534, 0.466]`, less
    /// `−1.6145782428…`, reads `Positive`. Red where the range's band
    /// replaces the parts' band wherever its remainder is the smaller:
    /// the parts' centre was the better one downstream, and the margin
    /// reads undecided.
    #[test]
    fn a_margin_the_parts_band_settles_stays_settled() {
        let (lo, hi) = (-0.533_998_741_259_736_2, 0.466_001_258_740_263_77);
        let (out, _) = shipped(|| {
            let h = param("h", lo, hi);
            let x3 = h * (h * h);
            let a = Real::atan(h - x3);
            let m = Real::max(h, h.select_le_zero(h, a));
            let root = lit(-1.062_086_919_268_007_4) - m;
            decided(root - lit(-1.614_578_242_838_288))
        });
        assert_eq!(out.map(|d| d.sign), Ok(Sign::Positive));
    }

    /// **A range too wide to halve keeps the parts' band**: over `x` in
    /// `[0, 10³⁰⁸]`, `3x` and `3x + sin x` each have a range and a natural
    /// enclosure that end at `+∞` (the overflowed product still certifies),
    /// so `mid(v)` is not finite and each form's centre and remainder are
    /// the parts' own: `1.5·10³⁰⁸ ± 0` and `1.5·10³⁰⁸ ± 1`. The second has
    /// a remainder above zero, so a meet that shrank it would show.
    ///
    /// Red where the range's band replaces the parts' band (the parameter's
    /// own form then carries a remainder). Dropping the guard alone leaves
    /// it green: the range's band then has an infinite centre, misses the
    /// parts' band, and the parts' band stands all the same.
    #[test]
    fn a_range_too_wide_to_halve_keeps_the_parts_band() {
        type Expr = fn(S) -> S;
        let rows: [(&str, Expr, f64); 2] = [
            ("3x", |x| x * lit(3.0), 0.0),
            ("3x + sin x", |x| x * lit(3.0) + x.sin(), 1.0),
        ];
        for (what, f, r) in rows {
            let (form, _) = shipped(|| {
                let y = f(param("x", 0.0, 1e308));
                SESSION.with(|s| {
                    let mut slot = s.borrow_mut();
                    held_form(slot.as_mut().expect("a session"), y.node())
                })
            });
            let a = form.unwrap_or_else(|| panic!("{what}: the form is built"));
            assert!(
                !mid(a.v).0.is_finite(),
                "{what}: the range is too wide to halve: {:?}",
                a.v
            );
            assert_eq!((a.c, a.r), (1.5e308, r), "{what}: the parts' band: {a:?}");
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]
#[path = "read_review_probe_rows.rs"]
mod review_probe;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "place_review_rows.rs"]
mod place_review;
