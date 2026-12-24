//! **The Zeros a value's form was chosen on** ([`Rests`](crate::sym::resting::Rests)): the
//! mark a [`Sym`](crate::Sym) carries beside its node (`[coincidence.structural]`:
//! "a proof may rest on a Zero only where that Zero is itself such an
//! identity, or is a coincidence the lint reads").
//!
//! A construction that takes a closed form because a margin read Zero
//! holds that form only while the margin is zero, and the form's
//! expression does not say so: a wall read as a cylinder holds one end's
//! radius, and its other end is nowhere in it. So the construction marks
//! the numbers the form states ([`Decide::resting_on`](crate::Decide::resting_on)),
//! and every number computed from one inherits its mark, a mark on
//! either operand being the result's.
//!
//! **A mark is no part of the expression.** It is held beside the node
//! and not in the graph, so no node's id, no normal form and no freeze
//! reads it: marking a number changes nothing the tier proves about it.
//! A mark therefore outlives a cancellation (`r − r` is the zero form and
//! still rests on what `r` rests on), which is what a reader of a proof
//! wants and a reduced polynomial cannot give.
//!
//! **Only a deferring session marks** ([`deferred`](crate::sym::deferred)): its reader
//! asks what a proof rests on. A session that decides over a parameter
//! box asks a proof only about the values at which the construction
//! takes the decisions it took (ERROR-DESIGN E12), where every such Zero
//! holds.
//!
//! **What a mark does not follow** is a value that leaves the lane as a
//! number and enters it again (`from_f64`, an opaque value, a place):
//! what enters is a new input, with no expression and no mark.
//!
//! A set of Zeros is interned in the session, each under a number no
//! other session's carries (as [`deferred`](crate::sym::deferred)'s entries are), so two
//! values that rest on the same Zeros carry one word. A set the installed
//! session does not hold is [`Rests::LOST`](crate::sym::resting::Rests::LOST), which nothing
//! discharges.

use std::collections::HashMap;

use super::{SESSION, SymId};
use crate::predicate::MarginDiag;

/// **The Zeros a value rests on**, as one word: a set the installed
/// deferring session holds ([module docs](self)).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rests(u32);

/// Whether it rests on any Zero, never the set's number, which is the
/// process's count and no fact about the value.
impl core::fmt::Debug for Rests {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match *self {
            Self::NONE => "Rests(none)",
            _ => "Rests(some)",
        })
    }
}

/// One Zero a form was chosen on: its margin's node, and the certified
/// enclosure its discharge is checked against.
pub(super) type Zero = (SymId, Option<(f64, f64)>);

/// The sets a deferring session holds, and the unions it has taken.
#[derive(Default)]
pub(super) struct Sets {
    held: HashMap<Rests, Vec<Zero>>,
    named: HashMap<Box<[SymId]>, Rests>,
    joined: HashMap<(Rests, Rests), Rests>,
}

/// The next set's number, process-wide.
static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

impl Sets {
    /// The Zeros of `rests`; `None` for a set this session does not hold.
    fn zeros(&self, rests: Rests) -> Option<&[Zero]> {
        match rests {
            Rests::NONE => Some(&[]),
            _ => self.held.get(&rests).map(Vec::as_slice),
        }
    }

    /// The set of `zeros`, in any order and with repeats.
    fn intern(&mut self, mut zeros: Vec<Zero>) -> Rests {
        zeros.sort_unstable_by_key(|(node, _)| node.bits());
        zeros.dedup_by_key(|(node, _)| *node);
        if zeros.is_empty() {
            return Rests::NONE;
        }
        let name: Box<[SymId]> = zeros.iter().map(|(node, _)| *node).collect();
        if let Some(&held) = self.named.get(&name) {
            return held;
        }
        use std::sync::atomic::Ordering;
        let Ok(number) = NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
            (n < Rests::LOST.0).then_some(n + 1)
        }) else {
            return Rests::LOST;
        };
        let rests = Rests(number);
        self.named.insert(name, rests);
        self.held.insert(rests, zeros);
        rests
    }

    fn join(&mut self, a: Rests, b: Rests) -> Rests {
        let key = if a.0 < b.0 { (a, b) } else { (b, a) };
        if let Some(&joined) = self.joined.get(&key) {
            return joined;
        }
        let joined = match (self.zeros(a), self.zeros(b)) {
            (Some(x), Some(y)) => {
                let zeros = [x, y].concat();
                self.intern(zeros)
            }
            _ => Rests::LOST,
        };
        self.joined.insert(key, joined);
        joined
    }
}

impl Rests {
    /// Resting on no Zero.
    pub const NONE: Self = Self(0);

    /// A set the installed session cannot name: never discharged.
    const LOST: Self = Self(u32::MAX);

    /// **What rests on both**: the union of the two sets.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        if self == other || other == Self::NONE {
            return self;
        }
        if self == Self::NONE {
            return other;
        }
        SESSION.with(|s| {
            s.borrow_mut()
                .as_mut()
                .and_then(|sess| sess.deferred.as_mut())
                .map_or(Self::LOST, |list| list.rests.join(self, other))
        })
    }

    /// **What stands on `zero` rests on**, a form chosen on it or a proof
    /// that reads it: that Zero, and what its margin rests on in turn.
    /// [`Self::NONE`] outside a deferring session, which marks nothing;
    /// inside one, a margin that is no Zero of its list is lost, and
    /// nothing discharges it.
    #[must_use]
    pub fn on(zero: MarginDiag) -> Self {
        let first = zero.pending();
        SESSION.with(|s| {
            let mut slot = s.borrow_mut();
            let Some(list) = slot.as_mut().and_then(|sess| sess.deferred.as_mut()) else {
                return Self::NONE;
            };
            let Some(entries) = first.and_then(|first| list.under(first)) else {
                return Self::LOST;
            };
            let mut zeros = Vec::new();
            for (zero, rests) in entries {
                zeros.push(zero);
                match list.rests.zeros(rests) {
                    Some(more) => zeros.extend_from_slice(more),
                    None => return Self::LOST,
                }
            }
            list.rests.intern(zeros)
        })
    }

    /// **What every number of `x` rests on together.**
    #[must_use]
    pub fn of_all<T: crate::Real>(x: &impl crate::scalar_map::MapScalar<crate::Sym<T>>) -> Self
    where
        crate::Sym<T>: crate::Real,
    {
        crate::scalar_map::numbers(x)
            .into_iter()
            .fold(Self::NONE, |all, n| all.and(n.rests()))
    }

    /// The set's Zeros, `None` where the installed session holds no such
    /// set.
    pub(super) fn zeros(self) -> Option<Vec<Zero>> {
        SESSION.with(|s| {
            let slot = s.borrow();
            match slot.as_ref().and_then(|sess| sess.deferred.as_ref()) {
                Some(list) => list.rests.zeros(self).map(<[Zero]>::to_vec),
                None => (self == Self::NONE).then(Vec::new),
            }
        })
    }
}
