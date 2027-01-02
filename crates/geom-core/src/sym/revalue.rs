//! **The re-valuation instrument** (FORK-S4F's guard against a computed
//! value re-entering the symbolic lane as a constant; ERROR-DESIGN E12).
//!
//! A symbolic `Zero` is a theorem about the DAG the decision saw. That
//! DAG is the computation only if every value the kernel computed
//! stayed in the scalar: a value read out to `f64` and re-entered
//! through [`crate::Real::from_f64`] is a `Lit`, a constant, where the
//! computation had a function of the parameters. This module makes that
//! visible. [`record`](crate::sym::revalue::record) keeps every decision a `Sym` lane takes — its
//! predicate, its margin's node and, at `Sym<f64>`, its value — and
//! [`revalue`](crate::sym::revalue::revalue) evaluates a recorded node's DAG at another parameter
//! point. A `Sym`'s number is its node evaluated under the run's inputs
//! (`crates/geom-core/README.md` EX2), so built at `p0` and re-valued at
//! `p1`, a margin equals the `p1` build's own margin bit for bit; a
//! `Lit` that should have moved stays where `p0` put it, and the two
//! differ.
//!
//! An [`Opaque`](crate::sym::SymOp::Opaque) node has no value away from its
//! own build, nor has a [`Place`](crate::sym::Numbered::Place) (a build at
//! other values would choose another place), nor a
//! [`Hull`](crate::sym::SymOp::Hull) (a function of enclosures, not of
//! the reals they stand for), so a DAG reaching any of them re-values to
//! `None`: no claim is made about it, and no identity is proved over it
//! either.
//!
//! Test-only (`sym-revalue-testing`): with the feature off nothing here
//! compiles, and the hook in `Sym`'s decisions is absent.

use std::cell::RefCell;

use super::{Asks, ParamSymbol, SESSION, Sym, SymId};
use crate::Real;
use crate::predicate::{OpenSign, SettledSign, Sign};

/// One decision a `Sym` lane took, in the order it took it (D9).
#[derive(Clone, Debug)]
pub struct Decision {
    /// The funnel predicate in flight (`k_stats::decide`'s name).
    pub predicate: crate::decision::Predicate,
    /// The margin's DAG node.
    pub node: SymId,
    /// The value channel, where it is an `f64` (`Sym<f64>`): read back
    /// from its `Debug` rendering, which at `f64` is round-trip exact
    /// (the scalar's bits are reached through no other door here).
    pub value: Option<f64>,
    /// Whether the value bounds another real than the node's
    /// ([`crate::Decide::free_identity`]), and so is not what the node
    /// re-values to.
    pub bounds_another_real: bool,
    /// The sign the decision answered; `None` where it answered none
    /// (indeterminate, or refused). Two builds that decided one
    /// predicate with different signs may have branched after it.
    pub sign: Option<Sign>,
    /// **Whether the decision this margin was compared in was answered.**
    /// One that compares several margins (`k_stats::decide_measured`, a
    /// quantity's two ends) keeps an entry for each, with its own `sign`,
    /// and all of them hold whether that decision was answered: a bound
    /// with no sign beside a measurement that shows the miss is no
    /// escalation.
    pub answered: bool,
    /// Whether the symbolic tier proved the decision's `Zero`
    /// ([`crate::MarginDiag::marked_proven`]): `false` for a sign read off the
    /// value channel, or no sign at all.
    pub proven: bool,
    /// What the decision did where it was taken
    /// ([`crate::k_stats::Role`]): a check can only make the build
    /// refuse, so a reader of this record may align the checks apart
    /// from the choices that steered the build.
    pub role: crate::k_stats::Role,
    /// `Some` where no node's record holds it: it was taken in an unlogged
    /// scope ([`crate::k_stats::unlogged`] and its kin), or as a step of a
    /// question's attempt ([`crate::k_stats::read_in_turn_with`]), whose
    /// answer alone is recorded. Two builds of one document may take
    /// different ones. It says which question's step it is.
    pub off_record: Option<Question>,
    /// What the margin is: the contradiction instrument counts a definite
    /// sign of a [`Asks::HullBound`] and does not walk it.
    pub asks: Asks,
}

/// A question whose steps no node's record holds: the outermost unlogged
/// scope or attempt they were taken in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    /// One more for each that this thread has opened.
    pub number: u64,
    /// The scope's ledger row, or the key of what the attempt answers.
    pub name: &'static str,
}

thread_local! {
    // kept-result: instrument — the re-valuation recorder's list
    static RECORDER: RefCell<Option<Vec<Decision>>> = const { RefCell::new(None) };
}

/// Runs `f`, keeping every decision a `Sym` lane takes inside it.
///
/// # Panics
///
/// Nested inside another `record` on this thread: one recorder at a
/// time, so a decision is never charged to two runs.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Vec<Decision>) {
    RECORDER.with(|r| {
        let mut r = r.borrow_mut();
        assert!(r.is_none(), "revalue::record does not nest");
        *r = Some(Vec::new());
    });
    let out = f();
    let decisions = RECORDER.with(|r| r.borrow_mut().take()).unwrap_or_default();
    (out, decisions)
}

/// How many decisions the installed recorder holds, `None` without one
/// ([`super::aside`]'s mark, and [`settle_as_one`]'s).
pub(crate) fn mark() -> Option<usize> {
    RECORDER.with(|r| r.borrow().as_ref().map(Vec::len))
}

/// Drops every decision recorded after `mark` ([`super::Aside::discard`]);
/// nothing where no recorder was installed at the mark.
pub(super) fn truncate(mark: Option<usize>) {
    if let Some(mark) = mark {
        RECORDER.with(|r| {
            if let Some(v) = r.borrow_mut().as_mut() {
                v.truncate(mark);
            }
        });
    }
}

/// The hook `Sym`'s decisions call before they decide: one
/// thread-local read when no recorder is installed. Returns the
/// decision's index for [`settle`].
pub(super) fn note<T: Real>(margin: Sym<T>, asks: Asks) -> Option<usize> {
    debug_assert!(
        !SESSION.with(|s| s.borrow().as_ref().is_some_and(|s| s.instrumented)),
        "a decision after `contradiction::check` in its session: the instrument is asked last, \
         because its walks are in the session's memos"
    );
    RECORDER.with(|r| {
        r.borrow_mut().as_mut().map(|v| {
            v.push(Decision {
                predicate: crate::k_stats::current_predicate(),
                node: margin.node(),
                value: format!("{:?}", margin.own_number()).parse::<f64>().ok(),
                bounds_another_real: margin.bounds_another_real(),
                sign: None,
                answered: false,
                proven: false,
                role: crate::k_stats::current_role(),
                off_record: crate::k_stats::off_the_record::here(),
                asks,
            });
            v.len() - 1
        })
    })
}

/// The hook `Sym`'s decisions call with what they decided: the sign of
/// the decision [`note`] numbered.
pub(super) fn settle(noted: Option<usize>, decided: &Result<SettledSign, OpenSign>) {
    let (Some(i), Ok(d)) = (noted, decided) else {
        return;
    };
    RECORDER.with(|r| {
        if let Some(x) = r.borrow_mut().as_mut().and_then(|v| v.get_mut(i)) {
            x.sign = Some(d.sign);
            x.answered = true;
            x.proven = d.margin.marked_proven();
        }
    });
}

/// The hook of a decision that compared every margin noted since `mark`:
/// whether it was `answered`.
pub(crate) fn settle_as_one(mark: Option<usize>, answered: bool) {
    let Some(mark) = mark else { return };
    RECORDER.with(|r| {
        if let Some(v) = r.borrow_mut().as_mut() {
            for d in v.iter_mut().skip(mark) {
                d.answered = answered;
            }
        }
    });
}

/// `node`'s DAG evaluated at `f64` with every parameter read from
/// `env`, each node numbered by the function that numbered it at
/// `Sym<f64>` (EX2).
///
/// `None` when the DAG reaches an opaque value, a place or a hull, when `env`
/// has no value for a parameter, or outside a session (the nodes live
/// in the installed session's table, so call this inside the session
/// that built `node`).
#[must_use]
pub fn revalue(node: SymId, env: &dyn Fn(ParamSymbol) -> Option<f64>) -> Option<f64> {
    SESSION.with(|s| {
        let s = s.borrow();
        let sess = s.as_ref()?;
        // A point: its `select` takes one arm, or reads both at `NaN`.
        let arms = |d: Option<f64>| -> &'static [usize] {
            match d {
                None => &[],
                Some(d) if d <= 0.0 => &[1],
                Some(d) if d > 0.0 => &[2],
                Some(_) => &[1, 2],
            }
        };
        super::point::evaluate(
            sess,
            &mut Default::default(),
            node,
            &|symbol| env(ParamSymbol(symbol)),
            &|_| None,
            &arms,
        )
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::scalar::readings as r;
    use super::super::{ParamSymbol, Sym, SymBudget, with_session};
    use super::revalue;
    use crate::Real;

    type S = Sym<f64>;

    /// **A place re-values to nothing**: `x + p`, `p` the place `0.5`,
    /// re-valued at another `x` makes no claim, since a build there would
    /// choose another place, while `x + 0.5` with the literal re-values.
    /// Red where a place is valued as its number away from its build.
    #[test]
    fn a_place_re_values_to_nothing() {
        let x = ParamSymbol::new(1);
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let (out, _) = with_session(budget, || {
            let env = |s: ParamSymbol| (s == x).then_some(2.0);
            let at = |p: S| revalue((Sym::param(x, 1.0) + p).node(), &env);
            (at(S::from_place(0.5)), at(S::from_f64(0.5)))
        });
        assert_eq!(out, (None, Some(2.5)), "a place, then the literal");
    }

    /// **Every posed reading re-values to its own number at `Sym<f64>`**
    /// (EX2), at samples where its digits and its plain formula's part.
    /// Red where a reading's node is numbered by anything but the function
    /// re-valuation calls: a reading node re-valued through its plain
    /// child, or a value taken from `T`'s reading over the plain node.
    #[test]
    fn a_posed_reading_re_values_to_its_own_bits() {
        type Row = (&'static str, fn(S, S) -> S, Option<fn(f64, f64) -> f64>);
        let rows: [Row; 11] = [
            ("tau", r::tau, None),
            (
                "sin_of_a_twelfth",
                r::sin_of_a_twelfth,
                Some(r::plain_twelfth),
            ),
            ("difference_dot", r::difference_dot, Some(r::plain_dot)),
            ("harmonic_belly", r::harmonic_belly, Some(r::plain_belly)),
            ("quartic_disc", r::quartic_disc, Some(r::plain_disc)),
            ("quartic_depth", r::quartic_depth, Some(r::plain_depth)),
            (
                "nearest_rotation",
                r::read_rotation,
                Some(r::plain_rotation),
            ),
            ("nearest_unit", r::read_unit, Some(r::plain_unit)),
            ("unit_along", r::read_unit_along, None),
            (
                "cross_of_units",
                r::read_cross_of_units,
                Some(r::plain_cross_of_units),
            ),
            (
                "meet_of_planes",
                r::read_meet_of_planes,
                Some(r::plain_meet_of_planes),
            ),
        ];
        let samples = [
            (0.3, 0.7),
            (1.0 / 3.0, 0.1),
            (0.7, 0.9),
            (0.123_456_789, 1.1),
        ];
        let (x, y) = (ParamSymbol::new(1), ParamSymbol::new(2));
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        for (what, built, plain) in rows {
            let mut parted = false;
            for (vx, vy) in samples {
                let ((value, again), _) = with_session(budget, || {
                    let m = built(Sym::param(x, vx), Sym::param(y, vy));
                    let env = |s: ParamSymbol| (s == x).then_some(vx).or((s == y).then_some(vy));
                    (m.value(), revalue(m.node(), &env))
                });
                assert_eq!(
                    again.map(f64::to_bits),
                    Some(value.to_bits()),
                    "{what} at ({vx}, {vy}): re-valued {again:?}, built {value:?}"
                );
                parted |= plain.is_some_and(|p| p(vx, vy).to_bits() != value.to_bits());
            }
            assert!(
                plain.is_none() || parted,
                "{what}: no sample parts the posed reading from the plain formula"
            );
        }
    }
}
