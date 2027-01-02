//! **The deferring session** ([`with_deferred_session`](crate::sym::deferred::with_deferred_session)): every decision
//! is taken by the numeric channel, as the base scalar takes it, and a
//! decision it calls `Zero` keeps its margin's node on a list instead
//! of being discharged on the spot. A reader that wants to know whether
//! one of those Zeros is proven asks for it by its margin
//! ([`discharge`](crate::sym::deferred::discharge)), inside the same session, and pays the identity tier
//! for that margin alone.
//!
//! A replay that discharges every Zero as it is taken pays the tier on
//! every decision of the build, the curve-on-surface residuals of each
//! edge certificate among them; a reader that asks about a handful of
//! decisions pays for those. The decisions are the same either way: a
//! symbolic `Zero` is only ever offered where the numeric channel did
//! not call the sign definite, which is where it calls `Zero` or
//! escalates, so deferring changes which sign an escalation reads and
//! nothing else.
//!
//! A margin names its entry by a number no other entry in the process
//! carries (`NEXT`), so a margin carried out of its session reads as
//! no Zero in any other one, never as that one's entry of the same
//! place. Past the last number a Zero is kept as no entry at all, which
//! discharges as nothing: the door then reports the row unproven.

use std::collections::HashMap;

use super::resting::{Rests, Zero};
use super::{Beside, SESSION, SymBudget, SymCounts, SymId, SymRetry, SymRules};
use crate::predicate::{MarginDiag, OpenSign, SettledSign, Sign};

/// One entry of a deferring session's list: a Zero's margin, a proof
/// already in hand, or two entries a decision stands on together
/// ([`MarginDiag::jointly`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Pending {
    /// A margin the numeric channel called `Zero`, with what its number
    /// says of its node, for the check its discharge passes, and what the
    /// margin's value rests on.
    Zero(SymId, Beside, Rests),
    /// A decision that already carried its proof.
    Proven,
    /// Both entries.
    Both(u32, u32),
}

/// **What a deferring session holds**: its Zeros, by the number each
/// margin carries, and the sets of them its values rest on.
#[derive(Default)]
pub(super) struct Deferred {
    entries: HashMap<u32, Pending>,
    pub(super) rests: super::resting::Sets,
}

impl Deferred {
    /// How many entries the list holds.
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    /// **Every Zero `first` stands on**, in [`discharge`]'s order, each
    /// with what its value rests on; `None` where one is no entry of this
    /// session's.
    pub(super) fn under(&self, first: Pending) -> Option<Vec<(Zero, Rests)>> {
        let mut zeros = Vec::new();
        let mut stack = vec![first];
        while let Some(next) = stack.pop() {
            match next {
                Pending::Proven => {}
                Pending::Zero(node, beside, rests) => zeros.push(((node, beside), rests)),
                Pending::Both(a, b) => {
                    stack.extend([*self.entries.get(&a)?, *self.entries.get(&b)?]);
                }
            }
        }
        Some(zeros)
    }
}

/// [`super::with_session_retry`] as a **deferring** session: no decision
/// inside it is discharged as it is taken.
pub fn with_deferred_session<R>(
    budget: SymBudget,
    rules: SymRules,
    retry: SymRetry,
    f: impl FnOnce() -> R,
) -> (R, SymCounts) {
    super::with_session_retry(budget, rules, retry, || {
        SESSION.with(|s| {
            if let Some(sess) = s.borrow_mut().as_mut() {
                sess.deferred = Some(Deferred::default());
            }
        });
        f()
    })
}

/// The hook `Sym`'s decisions call with the numeric channel's answer
/// and what the margin's number says of its node: `None` outside a deferring session, where
/// the decision goes on to the tier; inside one, that answer, a `Zero`'s
/// margin stamped with its place on the list. The `Zero` of a reading that
/// asks for no sign ([`Against`](crate::predicate::Against)) is listed as
/// any other and asked for by no one: its door hands out no margin to ask
/// by.
pub(super) fn defer(
    node: SymId,
    rests: Rests,
    numeric: Result<SettledSign, OpenSign>,
    beside: Beside,
) -> Option<Result<SettledSign, OpenSign>> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let list = slot.as_mut()?.deferred.as_mut()?;
        Some(match numeric {
            Ok(SettledSign {
                sign: Sign::Zero,
                margin,
            }) => Ok(SettledSign {
                sign: Sign::Zero,
                margin: match push(&mut list.entries, Pending::Zero(node, beside, rests)) {
                    Some(index) => margin.deferred_at(index),
                    None => margin,
                },
            }),
            other => other,
        })
    })
}

/// Entries `a` and `b` together, as one entry of the installed
/// deferring session's list; `None` outside one.
pub(crate) fn join(a: Pending, b: Pending) -> Option<u32> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let list = slot.as_mut()?.deferred.as_mut()?;
        let list = &mut list.entries;
        let (a, b) = (push(list, a)?, push(list, b)?);
        push(list, Pending::Both(a, b))
    })
}

/// The next entry's number, process-wide: an entry's number names it
/// in no other session.
static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The last number an entry can carry: the margin's word spends three
/// values on "none", "proven" and "unasked".
// work-bound: cap — a zero past it gets no entry, and its margin reads as unproven
const LAST: u32 = u32::MAX - 3;

fn push(list: &mut HashMap<u32, Pending>, entry: Pending) -> Option<u32> {
    use std::sync::atomic::Ordering;
    let index = NEXT
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
            (n < LAST).then_some(n + 1)
        })
        .ok()?;
    list.insert(index, entry);
    Some(index)
}

/// **Whether `margin`'s Zero is proven**: every Zero it stands on
/// discharged, run now through the installed session's tier for a
/// margin it deferred. `false` where one of them does not discharge,
/// where the margin was not a Zero, or outside the session that decided
/// it.
#[must_use]
pub fn discharge(margin: MarginDiag) -> bool {
    first_open(margin).is_ok_and(|open| open.is_none())
}

/// **Why a margin is not proven** ([`discharge_or_why`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undischarged {
    /// The Zero that did not discharge keeps a place in its early form
    /// ([`super::Numbered::Place`]): a number the code chose, so the
    /// coincidence was read at that choice and may not hold at another.
    /// Read before an opaque value, since asserting such a coincidence
    /// would hide that.
    KeepsAPlace,
    /// The Zero that did not discharge keeps an opaque value in its
    /// early form: a value computed apart from the parameter symbols
    /// ([`super::SymOp::Opaque`]), a margin's bound
    /// ([`super::Numbered::Bound`]) or a rule's remainder
    /// ([`super::Numbered::Left`]), which no rebuilding of the variables
    /// exposes.
    KeepsAnOpaqueAtom,
    /// The Zero that did not discharge is over the parameter symbols
    /// alone, and its early form froze a node on the session's budget
    /// (a term or degree bound): the tier did not read the whole form,
    /// so whether it is zero is not decided at this budget.
    OverTheBudget,
    /// Any other way: a Zero whose form is over the parameter symbols
    /// alone, read whole, and not zero, or frozen on the ring's guards
    /// (a coefficient past its bound, an exponent overflow), which no
    /// larger budget reads past; a margin that was not a Zero, or one
    /// outside the session that decided it.
    Otherwise,
}

/// **[`discharge`], saying why not**: `Ok` where proven, or what the
/// first Zero that did not discharge keeps ([`Undischarged`]). The
/// Zeros a margin stands on are tried in [`discharge`]'s order, so a
/// Zero that discharged is never the one read.
///
/// # Errors
///
/// [`Undischarged`] where `margin` is not proven.
pub fn discharge_or_why(margin: MarginDiag) -> Result<(), Undischarged> {
    why(first_open(margin))
}

/// **Whether every Zero of `rests` is an identity**, asked of the tier as
/// a margin's own Zeros are ([`discharge_or_why`]).
///
/// # Errors
///
/// [`Undischarged`] for the first Zero the tier does not prove, or for a
/// set the installed session does not hold.
pub fn rests_or_why(rests: Rests) -> Result<(), Undischarged> {
    why(rests
        .zeros()
        .map(|zeros| zeros.into_iter().find(open))
        .ok_or(()))
}

/// Whether a Zero does not discharge.
fn open(&(node, beside): &Zero) -> bool {
    super::discharge_checked(node, beside, super::Path::Decision).is_none()
}

/// The first Zero `margin` stands on that does not discharge; `Err`
/// where the margin, or an entry it stands on, is not one the installed
/// session holds.
fn first_open(margin: MarginDiag) -> Result<Option<Zero>, ()> {
    Ok(zeros_of(margin).ok_or(())?.into_iter().find(open))
}

/// The Zeros `margin` stands on, in [`discharge`]'s order.
fn zeros_of(margin: MarginDiag) -> Option<Vec<Zero>> {
    let first = margin.pending()?;
    SESSION.with(|s| {
        let slot = s.borrow();
        let list = slot.as_ref()?.deferred.as_ref()?;
        let zeros = list.under(first)?;
        Some(zeros.into_iter().map(|(zero, _)| zero).collect())
    })
}

/// What the Zero left open keeps ([`Undischarged`]).
fn why(open: Result<Option<Zero>, ()>) -> Result<(), Undischarged> {
    let node = match open {
        Ok(None) => return Ok(()),
        Ok(Some((node, _))) => node,
        Err(()) => return Err(Undischarged::Otherwise),
    };
    use super::{Numbered, SymOp};
    let keeps = |op| super::keeps_a(node, op) == Some(true);
    Err(if keeps(SymOp::Numbered(Numbered::Place)) {
        Undischarged::KeepsAPlace
    } else if keeps(SymOp::Opaque)
        || keeps(SymOp::Numbered(Numbered::Bound))
        || keeps(SymOp::Numbered(Numbered::Left))
    {
        Undischarged::KeepsAnOpaqueAtom
    } else if super::froze_on_its_budget(node) == Some(true) {
        Undischarged::OverTheBudget
    } else {
        Undischarged::Otherwise
    })
}

/// **The two parameter symbols the open Zeros of `rests` are a
/// difference of**, in their order: where every Zero of it that does not
/// discharge, and at least one does not, has an early form
/// `c·(s₁ − s₂)` over one pair of symbols, a constant `c` over a
/// constant denominator, or the absolute value of one such, so that
/// reading one symbol for both makes each of them zero. `None` for any
/// other set, one that is proven, or outside the session that holds it.
#[must_use]
pub fn difference_of_two_symbols(rests: Rests) -> Option<[super::ParamSymbol; 2]> {
    let mut pair = None;
    for zero in rests.zeros()?.iter().filter(|zero| open(zero)) {
        let this = super::difference_of_two_params(zero.0)?;
        if *pair.get_or_insert(this) != this {
            return None;
        }
    }
    pair
}

/// The entry at `index` of the installed session's list.
pub(crate) fn entry(index: u32) -> Option<Pending> {
    SESSION.with(|s| {
        s.borrow()
            .as_ref()?
            .deferred
            .as_ref()?
            .entries
            .get(&index)
            .copied()
    })
}

#[cfg(any(test, feature = "read-pins-testing"))]
thread_local! {
    /// Whether a margin's text says what it defers ([`spelling_entries`]).
    static SPELLING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// **`compare` run with every deferred Zero written as what it defers**: for a
/// comparison by text of one derivation's margins with another's, which their
/// entries' numbers would part and which leaving the number out would pass
/// over.
#[cfg(any(test, feature = "read-pins-testing"))]
pub(crate) fn spelling_entries<R>(compare: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            SPELLING.set(self.0);
        }
    }
    let _restore = Restore(SPELLING.replace(true));
    compare()
}

/// Whether this is inside [`spelling_entries`].
#[cfg(any(test, feature = "read-pins-testing"))]
pub(crate) fn spelling() -> bool {
    SPELLING.get()
}

/// The entry at `index` in words: each Zero by its node, what its number says
/// of that, and the nodes its value rests on, which every set holds in one
/// order, and the two halves of a joined one after it, in theirs. An entry that
/// the installed session does not hold is its number, and so equals no other.
#[cfg(any(test, feature = "read-pins-testing"))]
pub(crate) fn spelled(index: u32) -> String {
    use core::fmt::Write as _;
    let mut text = String::from("deferred");
    let mut stack = vec![index];
    while let Some(next) = stack.pop() {
        match entry(next) {
            None => {
                let _ = write!(text, " unheld {next}");
            }
            Some(Pending::Proven) => text.push_str(" proven"),
            Some(Pending::Zero(node, beside, rests)) => {
                let on: Option<Vec<SymId>> = rests
                    .zeros()
                    .map(|zeros| zeros.into_iter().map(|(node, _)| node).collect());
                let _ = write!(text, " zero({node:?}, {beside:?}, {on:?})");
            }
            Some(Pending::Both(a, b)) => {
                text.push_str(" both");
                stack.extend([b, a]);
            }
        }
    }
    text
}

/// **How large the expressions behind `margin`'s Zeros are**: the
/// distinct nodes of their DAGs and, among them, the parameter symbols,
/// a posed reading counted beside the plain formula it reads (its own
/// node and its child's, the group entries not),
/// for the measurement rows that price the door. `None` where the
/// margin stands for no deferred Zero, or outside its session.
#[must_use]
pub fn dag_size(margin: MarginDiag) -> Option<DagSize> {
    let mut roots = Vec::new();
    let mut stack = vec![margin.pending()?];
    while let Some(next) = stack.pop() {
        match next {
            Pending::Zero(node, ..) => roots.push(node),
            Pending::Proven => {}
            Pending::Both(a, b) => {
                stack.push(entry(a)?);
                stack.push(entry(b)?);
            }
        }
    }
    SESSION.with(|s| {
        let s = s.borrow();
        let sess = s.as_ref()?;
        let mut seen = std::collections::HashSet::new();
        let mut size = DagSize::default();
        while let Some(id) = roots.pop() {
            if !seen.insert(id) {
                continue;
            }
            let Some(n) = sess.node_of(id) else {
                continue;
            };
            size.nodes += 1;
            if n.op == super::SymOp::Param {
                size.params += 1;
            }
            roots.extend(n.kids().iter().copied());
        }
        Some(size)
    })
}

/// The size [`dag_size`] reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DagSize {
    /// Distinct nodes.
    pub nodes: usize,
    /// Of them, parameter symbols.
    pub params: usize,
}

/// **The forms behind `margin`'s Zeros, rendered** with the session's
/// rules applied per node (`report::render_early_of`), for a row that
/// reads why a Zero did not discharge. Empty where the margin stands
/// for no deferred Zero.
#[must_use]
pub fn render(margin: MarginDiag) -> Vec<String> {
    let mut out = Vec::new();
    let Some(first) = margin.pending() else {
        return out;
    };
    let mut stack = vec![first];
    while let Some(next) = stack.pop() {
        match next {
            Pending::Zero(node, ..) => {
                out.push(super::report::render_early_of(node).unwrap_or_default());
            }
            Pending::Proven => {}
            Pending::Both(a, b) => stack.extend(entry(a).into_iter().chain(entry(b))),
        }
    }
    out
}

/// **The nodes the forms behind `margin`'s Zeros froze**, each with the
/// DAG below it `levels` deep (`report::explain_frozen`), for a probe
/// that reads where a form stopped growing.
#[must_use]
pub fn explain_frozen(margin: MarginDiag, levels: usize) -> Vec<String> {
    let mut out = Vec::new();
    let Some(first) = margin.pending() else {
        return out;
    };
    let mut stack = vec![first];
    while let Some(next) = stack.pop() {
        match next {
            Pending::Zero(node, ..) => out.extend(super::report::explain_frozen(node, levels)),
            Pending::Proven => {}
            Pending::Both(a, b) => stack.extend(entry(a).into_iter().chain(entry(b))),
        }
    }
    out
}
