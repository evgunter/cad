//! **A wedge's reach, known from both sides, and the one door that
//! decides a reading levered at it** (`crates/geom-core/README.md`,
//! "Float rounding", the lever bullet).
//!
//! A reach is the faces' extent from an edge: read from below off points
//! of the faces (their vertices and the edge's ends), from above off
//! what holds them (their covers), and folded with the faces' curvature
//! arms where a reading levers at the fold ([`ReachBounds::folded`]). A
//! margin levered at it grows with it, so a definite sign read at the
//! bound from below stands at every length the reach can be, and a Zero
//! read at the bound from above stands at every shorter one. Where the
//! two readings differ no reading answers for the length between them,
//! and the reading is in band: [`decide_at_reach`] is that rule, and
//! every reading levered at a reach is decided through it.
//!
//! **The bound from above is read on first ask** ([`ReadAbove`]): a
//! definite sign from below never reads a cover. A door that knows its
//! faces are not yet on their own surface or boundary states that
//! nothing bounds the reach from above ([`ReachBounds::below_only`]), and no
//! cover is read at all; there a definite sign stands and a Zero is
//! refused in band. A bound from above read short of the bound from
//! below by more than the band is no bound either: the reading takes the
//! same case, and is counted ([`inverted_reaches`]), since on a finished
//! body a cover holds its face's points and the count is zero.

use std::sync::atomic::{AtomicU64, Ordering};

use geom_core::{Band, Decide, Decided, Indeterminate, Lever, Margin, Real, Sign, SizedPass};

/// **Reads a reach's bound from above** for [`ReachBounds::lazy`]: the
/// farthest of what holds the faces, or `None` where nothing does.
pub trait ReadAbove<T: Real> {
    /// The bound from above.
    fn above(&self) -> Option<Lever<T>>;
}

/// **A reach** (module docs): its bound from below, the curvature arms
/// a fold caps it with, and how its bound from above is read.
#[derive(Clone, Copy)]
pub struct ReachBounds<'r, T: Real> {
    below: Lever<T>,
    cap: Option<Lever<T>>,
    above: Above<'r, T>,
}

#[derive(Clone, Copy)]
enum Above<'r, T: Real> {
    Exact,
    Read(Lever<T>),
    Lazy(&'r dyn ReadAbove<T>),
    Missing,
}

impl<T: Real> core::fmt::Debug for ReachBounds<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let above = match self.above {
            Above::Exact => "exact",
            Above::Read(_) => "read",
            Above::Lazy(_) => "lazy",
            Above::Missing => "missing",
        };
        f.debug_struct("ReachBounds")
            .field("below", &self.below)
            .field("cap", &self.cap)
            .field("above", &above)
            .finish()
    }
}

impl<T: Real> From<Lever<T>> for ReachBounds<'_, T> {
    fn from(length: Lever<T>) -> Self {
        Self::exact(length)
    }
}

static INVERTED: AtomicU64 = AtomicU64::new(0);

/// **How many bounds from above this process has read short of their
/// bound from below by more than the band** (module docs). Each is
/// decided as a reach with no bound from above.
#[must_use]
pub fn inverted_reaches() -> u64 {
    INVERTED.load(Ordering::Relaxed)
}

impl<'r, T: Real> ReachBounds<'r, T> {
    /// A reach known exactly.
    #[must_use]
    pub fn exact(length: Lever<T>) -> Self {
        Self {
            below: length,
            cap: None,
            above: Above::Exact,
        }
    }

    /// A reach between two read bounds.
    #[must_use]
    pub fn between(below: Lever<T>, above: Lever<T>) -> Self {
        Self {
            below,
            cap: None,
            above: Above::Read(above),
        }
    }

    /// A reach whose bound from above `read` reads on first ask.
    #[must_use]
    pub fn lazy(below: Lever<T>, read: &'r dyn ReadAbove<T>) -> Self {
        Self {
            below,
            cap: None,
            above: Above::Lazy(read),
        }
    }

    /// A reach nothing bounds from above: the faces are not yet on their
    /// own surface or boundary (module docs).
    #[must_use]
    pub fn below_only(below: Lever<T>) -> Self {
        Self {
            below,
            cap: None,
            above: Above::Missing,
        }
    }

    /// The reach folded with an arm the reading also levers at (a
    /// face's curvature arm): each bound the lesser of it and the arm.
    #[must_use]
    pub fn folded(self, arm: Lever<T>) -> Self {
        Self {
            below: self.below.min(arm),
            cap: Some(self.cap.map_or(arm, |cap| cap.min(arm))),
            above: self.above,
        }
    }

    /// The lesser of two readings of one reach (two stations' folds of
    /// it): each bound the lesser of the two's, the bound from above
    /// read the way `self`'s is.
    #[must_use]
    pub fn least(self, other: Self) -> Self {
        let cap = match (self.cap, other.cap) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        Self {
            below: self.below.min(other.below),
            cap,
            above: self.above,
        }
    }

    /// Whether one reading answers for the reach: the length is known.
    pub(crate) fn is_exact(self) -> bool {
        matches!(self.above, Above::Exact)
    }

    /// The bound from below: the length a refusal quotes, and the one a
    /// gate that passes only a definite sign is levered at. A definite
    /// sign there stands at every length the reach can be, and a Zero is
    /// refused whichever bound reads it, so for such a gate the bound
    /// from above changes no outcome and is not read.
    #[must_use]
    pub fn below(self) -> Lever<T> {
        self.below
    }
}

impl<T: Real> ReachBounds<'_, T> {
    /// The bound from above, read on first ask, capped by the fold;
    /// `None` where nothing bounds the reach from above.
    #[must_use]
    pub fn above(self) -> Option<Lever<T>> {
        let read = match self.above {
            Above::Exact => return Some(self.below),
            Above::Read(above) => above,
            Above::Lazy(read) => read.above()?,
            Above::Missing => return None,
        };
        Some(self.cap.map_or(read, |cap| cap.min(read)))
    }
}

/// **A bound from above checked against its bound from below**, for a
/// [`ReadAbove`] to hand on: `above`, or `None` where it falls definitely
/// short of `below` under `band` (`"reach_inversion"`, counted: module
/// docs).
#[must_use]
pub fn checked_above<T: Decide>(below: Lever<T>, above: Lever<T>, band: Band) -> Option<Lever<T>> {
    let short = Margin::of(above.length() - below.length());
    if let Ok(Decided {
        sign: Sign::Negative,
        ..
    }) = geom_core::k_stats::decide_reported("reach_inversion", short, band)
    {
        INVERTED.fetch_add(1, Ordering::Relaxed);
        return None;
    }
    Some(above)
}

/// **The one door a reading levered at a reach is decided through**
/// (module docs): `margin` at the bound from below, where a definite
/// sign stands; a Zero there read again at the bound from above, where
/// a Zero stands and a definite sign makes the two a straddle of the
/// band, refused under `names.1`, the decision's straddle row. With no
/// bound from above a Zero is refused under `names.0`, the decision's
/// own row. `margin` grows with the length it is levered at.
///
/// # Errors
///
/// The reading's escalation at either bound, the straddle, or the Zero
/// no bound from above stands behind.
pub fn decide_at_reach<T: Decide>(
    names: (&'static str, &'static str),
    reach: ReachBounds<'_, T>,
    margin: impl Fn(Lever<T>) -> Margin<T>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    decide_at_reach_read(names, reach, margin, band).map(|(decided, _)| decided)
}

/// [`decide_at_reach`], with the bound from above where the decision
/// read one: a Zero's, which a reading that keeps deciding at the same
/// arm (a tangency's material pairing) is levered at again.
pub(crate) fn decide_at_reach_read<T: Decide>(
    names: (&'static str, &'static str),
    reach: ReachBounds<'_, T>,
    margin: impl Fn(Lever<T>) -> Margin<T>,
    band: Band,
) -> Result<(Decided, Option<Lever<T>>), Indeterminate> {
    let lower = geom_core::k_stats::decide_reported(names.0, margin(reach.below), band)?;
    if lower.sign != Sign::Zero || reach.is_exact() {
        return Ok((lower, reach.is_exact().then_some(reach.below)));
    }
    let Some(above) = reach.above() else {
        return Err(geom_core::k_stats::gate_rejection(
            names.0,
            lower,
            band,
            SizedPass::NonZero,
        ));
    };
    let upper = geom_core::k_stats::decide_reported(names.0, margin(above), band)?;
    match upper.sign {
        Sign::Zero => Ok((upper, Some(above))),
        Sign::Positive => Err(geom_core::k_stats::straddle(names.1, lower, upper, band)),
        Sign::Negative => Err(geom_core::k_stats::straddle(names.1, upper, lower, band)),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::cell::Cell;

    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Lever, Margin, Sign, Tol};

    use super::{ReachBounds, ReadAbove, checked_above, decide_at_reach, inverted_reaches};
    use crate::dihedral::{DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A bound from above that counts how often it is read.
    struct Counted(Lever<f64>, Cell<u32>);

    impl ReadAbove<f64> for Counted {
        fn above(&self) -> Option<Lever<f64>> {
            self.1.set(self.1.get() + 1);
            Some(self.0)
        }
    }

    /// A tenth of ε: in band levered at an arm up to ten, past it at a
    /// thousand, at every ε.
    fn small() -> f64 {
        Tol::witness().eps() / 10.0
    }

    fn levered(x: f64) -> impl Fn(Lever<f64>) -> Margin<f64> {
        move |arm| Margin::levered(x, arm)
    }

    #[test]
    fn a_definite_sign_below_stands_and_reads_nothing_above() {
        let above = Counted(fixture_lever(1e3), Cell::new(0));
        let reach = ReachBounds::lazy(fixture_lever(1.0), &above);
        let decided = decide_at_reach(
            (DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE),
            reach,
            levered(1.0),
            band(),
        )
        .unwrap();
        assert_eq!(
            decided.sign,
            Sign::Positive,
            "a definite sign at the bound from below"
        );
        assert_eq!(above.1.get(), 0, "no cover is read for a definite sign");
    }

    #[test]
    fn a_zero_stands_only_where_the_bound_from_above_reads_zero_too() {
        let near = Counted(fixture_lever(2.0), Cell::new(0));
        let reach = ReachBounds::lazy(fixture_lever(1.0), &near);
        let zero = decide_at_reach(
            (DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE),
            reach,
            levered(small()),
            band(),
        )
        .unwrap();
        assert_eq!(zero.sign, Sign::Zero, "zero at both bounds");
        assert_eq!(near.1.get(), 1, "a Zero reads the bound from above once");
        // Zero below, Positive above: the two straddle the band, on the
        // straddle row; with the bounds swapped the reading would serve
        // the Positive.
        let far = Counted(fixture_lever(1e3), Cell::new(0));
        let reach = ReachBounds::lazy(fixture_lever(1.0), &far);
        let straddle = decide_at_reach(
            (DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE),
            reach,
            levered(small()),
            band(),
        )
        .unwrap_err();
        assert_eq!(
            straddle.predicate,
            Some(DIHEDRAL_WEDGE_STRADDLE),
            "refused on the straddle row"
        );
    }

    #[test]
    fn with_no_bound_from_above_a_definite_sign_stands_and_a_zero_is_refused() {
        let reach = ReachBounds::below_only(fixture_lever(1.0));
        let definite = decide_at_reach(
            (DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE),
            reach,
            levered(-1.0),
            band(),
        )
        .unwrap();
        assert_eq!(
            definite.sign,
            Sign::Negative,
            "a definite sign stands from below"
        );
        let zero = decide_at_reach(
            (DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE),
            reach,
            levered(small()),
            band(),
        )
        .unwrap_err();
        assert_eq!(
            zero.predicate,
            Some(DIHEDRAL_WEDGE),
            "the Zero is refused on its own row"
        );
    }

    #[test]
    fn an_exact_reach_answers_from_one_reading() {
        let reach = ReachBounds::exact(fixture_lever(1.0));
        let zero = decide_at_reach(
            (DIHEDRAL_WEDGE, DIHEDRAL_WEDGE_STRADDLE),
            reach,
            levered(small()),
            band(),
        )
        .unwrap();
        assert_eq!(zero.sign, Sign::Zero, "a known length serves its Zero");
    }

    #[test]
    fn a_bound_from_above_short_of_the_bound_from_below_past_the_band_is_none_and_counted() {
        let before = inverted_reaches();
        let short = checked_above(fixture_lever(1.0), fixture_lever(0.5), band());
        assert!(short.is_none(), "a cover short of the points is no bound");
        assert_eq!(inverted_reaches(), before + 1, "and it is counted");
        let rounding = checked_above(fixture_lever(1.0), fixture_lever(1.0 - small()), band());
        assert!(rounding.is_some(), "a shortfall inside the band stands");
        assert_eq!(inverted_reaches(), before + 1, "and is not counted");
    }

    #[test]
    fn a_fold_caps_both_bounds() {
        let above = Counted(fixture_lever(10.0), Cell::new(0));
        let reach = ReachBounds::lazy(fixture_lever(1.0), &above).folded(fixture_lever(3.0));
        assert_eq!(
            reach.below().length(),
            1.0,
            "the arm past the bound from below"
        );
        assert_eq!(
            reach.above().map(Lever::length),
            Some(3.0),
            "the arm caps the bound from above"
        );
    }
}
