//! **A wedge's reach, known from both sides, and the one door that
//! decides a reading levered at it** (`crates/geom-core/README.md`,
//! "A verdict's lever arm").
//!
//! A reach is the faces' extent from an edge: read from below off points
//! of the faces (their vertices and the edge's ends), from above off
//! what holds them (their covers), and folded with the faces' curvature
//! arms where a reading levers at the fold ([`ReachBounds::folded`]),
//! the arm then a bound from above of its own. A reading levered at it
//! is a coefficient fixed before the lever enters, times the lever or
//! half its square ([`Levered`]), so its size grows with the reach and
//! its sign does not move: a definite sign read at the bound from below
//! stands at every length the reach can be, and a Zero read at the bound
//! from above stands at every shorter one. Where the two readings differ
//! no reading answers for the length between them, and the reading is
//! in band, unless its decision acts on the two signs alike
//! ([`Acts`]). [`decide_at_reach`] is that rule, and every reading
//! levered at a reach whose Zero is acted on is decided through it; a
//! gate that passes only a definite sign is decided at the bound from
//! below alone ([`gate_at_reach`]), since a Zero is refused there
//! whichever bound reads it.
//!
//! **The bound from above is read on first ask** ([`ReadAbove`]): a
//! definite sign from below never reads a cover. A door that knows its
//! faces are not yet on their own surface or boundary states that
//! nothing bounds the reach from above ([`ReachBounds::below_only`]), and
//! no cover is read; there a definite sign stands and a Zero is refused
//! in band, unless a fold's arm bounds the reach.
//!
//! This door reads the bound from above only on a Zero at the bound from
//! below. `topo::validate`'s `decide_at_lever` over
//! [`crate::LeverBounds`] reads both bounds always and serves only their
//! agreement. For a reading of this door's shape the two serve the same
//! verdicts: a definite sign at the bound from below is one at the bound
//! from above too, since the reading's sign does not depend on its
//! lever. They differ in the log, where the other door records a reading
//! at the bound from above for every sign, and in that this door takes
//! only readings of that shape.

use geom_core::decision::Names;
use geom_core::scalar_map::MapScalar as _;
use geom_core::{Band, Decide, Decided, Lever, Margin, Real, Sign, SizedPass};

geom_core::decisions! {
    /// What sets a reading's reach.
    pub enum ReachRead {
        /// A fold's arm is short of the points' reach, so the arm
        /// sets the reach at both bounds.
        FoldBinds,
    }
}

/// **Reads a reach's bound from above** for [`ReachBounds::lazy`]: the
/// farthest of what holds the faces, or `None` where nothing does.
pub trait ReadAbove<T: Real> {
    /// The bound from above.
    fn above(&self) -> Option<Lever<T>>;
}

/// **Reads the shorter run of an edge's two faces**, what the edge's
/// class is metered over ([`mod@crate::face_parting`], "The run", which
/// says what it does not see). A face's run is how far the face gets from
/// the edge's line anywhere, or straight across the edge at a station.
/// Each length here is the lesser of the two faces'.
pub trait ReadRun<T: Real> {
    /// The run from below, each face's by the farthest a point of its
    /// boundary stands from the edge's carrier, whole.
    fn run(&self) -> Lever<T>;
    /// The run from below, each face's the greater of [`Self::run`]'s
    /// reading and how far the face goes straight across the edge at
    /// `station`, which serves a face whose boundary keeps to the edge's
    /// own carrier. Asked only where [`Self::run`] does
    /// not settle a crease.
    fn run_at(&self, station: &crate::Station<T>) -> Lever<T>;
    /// The run from above, or `None` where nothing bounds it.
    fn above(&self) -> Option<Lever<T>>;
}

/// **A reach** (module docs): the bound from below its points read, the
/// curvature arm a fold caps it with, and how its bound from above is
/// read.
#[derive(Clone, Copy)]
pub struct ReachBounds<'r, T: Real> {
    points: Lever<T>,
    cap: Option<Lever<T>>,
    above: Above<'r, T>,
    across: Option<&'r dyn ReadRun<T>>,
}

#[derive(Clone, Copy)]
enum Above<'r, T: Real> {
    Exact,
    Lazy(&'r dyn ReadAbove<T>),
    Across(&'r dyn ReadRun<T>),
    Missing,
}

impl<T: Real> core::fmt::Debug for ReachBounds<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            points,
            cap,
            above,
            across,
        } = self;
        let above = match above {
            Above::Exact => "exact",
            Above::Lazy(_) => "lazy",
            Above::Across(_) => "across",
            Above::Missing => "missing",
        };
        f.debug_struct("ReachBounds")
            .field("points", points)
            .field("cap", cap)
            .field("above", &above)
            .field("across", &across.is_some())
            .finish()
    }
}

impl<'r, T: Real> ReachBounds<'r, T> {
    /// A reach known exactly: a length that is not a wedge's reach (a
    /// fixture's, a caller's stated scale), read once.
    #[must_use]
    pub fn exact(length: Lever<T>) -> Self {
        Self {
            points: length,
            cap: None,
            above: Above::Exact,
            across: None,
        }
    }

    /// A reach whose bound from above `read` reads on first ask.
    #[must_use]
    pub fn lazy(below: Lever<T>, read: &'r dyn ReadAbove<T>) -> Self {
        Self {
            points: below,
            cap: None,
            above: Above::Lazy(read),
            across: None,
        }
    }

    /// A reach no cover bounds from above: the faces are not yet on
    /// their own surface or boundary (module docs).
    #[must_use]
    pub fn below_only(below: Lever<T>) -> Self {
        Self {
            points: below,
            cap: None,
            above: Above::Missing,
            across: None,
        }
    }

    /// The reach with the shorter run of the edge's two faces read
    /// through `read`: what an edge's class is metered over
    /// ([`mod@crate::face_parting`]). A reach handed none is its own run, folded: a
    /// fixture's stated scale, or an edge not yet in its faces'
    /// boundaries, whose run is no more than the reach.
    #[must_use]
    pub fn with_run(self, read: &'r dyn ReadRun<T>) -> Self {
        Self {
            across: Some(read),
            ..self
        }
    }

    /// The reach with no run read.
    #[must_use]
    pub(crate) fn alone(self) -> Self {
        Self {
            across: None,
            ..self
        }
    }

    /// The shorter run as a reach of its own: what a touch over the whole
    /// edge is decided at (`crate::contact`). The reach itself where no
    /// run is read.
    #[must_use]
    pub(crate) fn shorter_run(self) -> Self {
        match self.across {
            None => self,
            Some(read) => Self {
                points: read.run(),
                above: Above::Across(read),
                across: None,
                ..self
            },
        }
    }

    /// The shorter run from below ([`ReadRun::run`]). Where none is read the reach stands for it, folded: the reach is the
    /// farther face's extent, and a face bends away from the section's
    /// first two orders past its own radius of curvature.
    pub(crate) fn run(self) -> Lever<T> {
        self.across.map_or(self.below(), ReadRun::run)
    }

    /// The shorter run from below with what the faces reach straight
    /// across `station` ([`ReadRun::run_at`]); `None` where no run is
    /// read, and [`Self::run`] is all there is.
    pub(crate) fn run_at(self, station: &crate::Station<T>) -> Option<Lever<T>> {
        self.across.map(|read| read.run_at(station))
    }

    /// The shorter run from above: the faces' own; for a reach
    /// handed none, the reach's, or where nothing bounds that, the fold's
    /// arm, the reach such a door is levered at. No two points of a model
    /// stand farther apart than the session box's corners, which bound it
    /// where nothing else does, or where a cover's bound is not finite.
    pub(crate) fn run_above(self) -> Lever<T> {
        let read = match (self.across, self.above) {
            (Some(read), _) | (None, Above::Across(read)) => read.above(),
            (None, Above::Exact) => Some(self.points),
            (None, Above::Lazy(read)) => read.above(),
            (None, Above::Missing) => self.cap,
        };
        let most = crate::extent::across_the_session_box();
        read.filter(|run| run.length().is_bounded())
            .map_or(most, |run| run.min(most))
    }

    /// The reach folded with an arm the reading also levers at (a
    /// face's curvature arm): each bound the lesser of it and the arm,
    /// the arm a bound from above whether or not a cover is read.
    #[must_use]
    pub fn folded(self, arm: Lever<T>) -> Self {
        Self {
            cap: Some(self.cap.map_or(arm, |cap| cap.min(arm))),
            ..self
        }
    }

    /// The lesser of two folds of one reach (two stations'): the points
    /// and the cover are the reach's, so the two read them alike, and
    /// the cap is the lesser of the two's.
    #[must_use]
    pub fn least(self, other: Self) -> Self {
        let cap = match (self.cap, other.cap) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        Self { cap, ..self }
    }

    /// The bound from below: the points' reach, folded. The length a
    /// gate that passes only a definite sign is levered at
    /// ([`gate_at_reach`]), and the one a refusal quotes.
    #[must_use]
    pub(crate) fn below(self) -> Lever<T> {
        self.cap.map_or(self.points, |cap| self.points.min(cap))
    }
}

/// **A reach read on the value channel**
/// ([`geom_core::real::Real::without_tangent`]): the same reach, each
/// bound without its tangent, for a reading whose coefficient is read
/// on that channel. It owns the reach it reads, so its bounds can read
/// the bound from above on first ask, as the reach's own do.
pub struct TangentFree<'r, T: Real> {
    reach: ReachBounds<'r, T>,
}

impl<'r, T: Real> TangentFree<'r, T> {
    /// `reach`, read on the value channel.
    #[must_use]
    pub fn of(reach: ReachBounds<'r, T>) -> Self {
        Self { reach }
    }

    /// The reach's bounds without their tangents.
    #[must_use]
    pub fn bounds(&self) -> ReachBounds<'_, T::Value> {
        ReachBounds {
            points: self.reach.points.projected(),
            cap: self
                .reach
                .cap
                .map(|x| geom_core::scalar_map::MapScalar::projected(&x)),
            above: match self.reach.above {
                Above::Exact => Above::Exact,
                Above::Lazy(_) | Above::Across(_) => Above::Lazy(self),
                Above::Missing => Above::Missing,
            },
            // The run at a station is read at the reach's own scalar.
            across: None,
        }
    }
}

impl<T: Real> ReadAbove<T::Value> for TangentFree<'_, T> {
    fn above(&self) -> Option<Lever<T::Value>> {
        match self.reach.above {
            Above::Lazy(read) => read
                .above()
                .map(|x| geom_core::scalar_map::MapScalar::projected(&x)),
            Above::Across(read) => read
                .above()
                .map(|x| geom_core::scalar_map::MapScalar::projected(&x)),
            Above::Exact | Above::Missing => None,
        }
    }
}

impl<T: Decide> ReachBounds<'_, T> {
    /// The bound from above: the cover's reach, read on first ask, and
    /// the fold's arm, which bounds the reach whether or not a cover is
    /// read. Where the arm is short of the points' reach
    /// (`ReachRead::FoldBinds`) the arm is the reach and no cover is read.
    /// `None` where neither bounds the reach.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a bound from above decides nothing: its escalation is not a cause, its verdicts are kept"
    )]
    pub fn above(self, band: Band) -> Option<Lever<T>> {
        let cover = |above| match above {
            Above::Exact => Some(self.points),
            Above::Lazy(read) => read.above(),
            Above::Across(read) => read.above(),
            Above::Missing => None,
        };
        let Some(cap) = self.cap else {
            return cover(self.above);
        };
        // An undecided reading reads the cover, and the nearer of the two
        // bounds from above stands: it decides nothing, so its escalation
        // is not logged as a cause; its verdicts are.
        let (binds, log) = geom_core::k_stats::detached(|| {
            geom_core::k_stats::decide_reported(
                ReachRead::FoldBinds,
                Margin::of(self.points.length() - cap.length()),
                band,
            )
        });
        // This verdict is the answer's only record: a splice that dropped
        // it would let two runs answer differently unseen.
        geom_core::k_stats::splice_superseded(log);
        if matches!(
            binds,
            Ok(Decided {
                sign: Sign::Positive,
                ..
            })
        ) {
            return Some(cap);
        }
        Some(cover(self.above).map_or(cap, |read| read.min(cap)))
    }

    fn is_exact(self) -> bool {
        matches!(self.above, Above::Exact)
    }
}

/// **The power of the lever a reading grows with**: once (an angle's
/// sine or cosine, a gap) or half squared (a relative curvature's
/// sagitta, [`Margin::sagitta`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// `x · l` ([`Margin::levered`]).
    First,
    /// `x · l² / 2` ([`Margin::sagitta`]).
    Second,
}

/// **A reading levered at a reach**: its coefficient, fixed before the
/// lever enters, and the order the lever enters at. Its sign is the
/// coefficient's at every lever; its size grows with the lever. That is
/// what makes a definite sign at the bound from below stand, and the door
/// takes no other shape.
#[derive(Clone, Copy, Debug)]
pub struct Levered<T> {
    coefficient: T,
    order: Order,
    /// Whether the coefficient is a bound over a stretch, so that the
    /// margin at each lever is decided as one ([`Margin::hull_bound`]).
    over_a_stretch: bool,
}

impl<T: Real> Levered<T> {
    /// `x · l`.
    #[must_use]
    pub fn first(coefficient: T) -> Self {
        Self {
            coefficient,
            order: Order::First,
            over_a_stretch: false,
        }
    }

    /// `x · l² / 2`.
    #[must_use]
    pub fn second(coefficient: T) -> Self {
        Self {
            coefficient,
            order: Order::Second,
            over_a_stretch: false,
        }
    }

    /// `x · l`, `x` a bound over a stretch ([`Margin::hull_bound`], whose
    /// terms its caller owes).
    #[must_use]
    pub fn first_hull_bound(coefficient: T) -> Self {
        Self {
            coefficient,
            order: Order::First,
            over_a_stretch: true,
        }
    }

    /// The margin at `lever`, not yet marked a bound where it is one
    /// ([`Levered::decide`] marks it).
    fn at(self, lever: Lever<T>) -> Margin<T> {
        match self.order {
            Order::First => Margin::levered(self.coefficient, lever),
            Order::Second => Margin::sagitta(self.coefficient, lever),
        }
    }

    /// The reading decided at `lever` under `name`.
    fn decide<N: Names>(
        self,
        name: N,
        lever: Lever<T>,
        band: Band,
    ) -> Result<Decided, N::Escalation>
    where
        T: Decide,
    {
        let margin = self.at(lever);
        if self.over_a_stretch {
            geom_core::k_stats::decide_reported(name, margin.hull_bound(), band)
        } else {
            geom_core::k_stats::decide_reported(name, margin, band)
        }
    }
}

mod sealed {
    pub trait Sealed {}
}

/// **Which of a decision's signs are one action, and so what the door
/// hands back**: every sign its own ([`EverySign`]: a class, a side,
/// answered as the three-valued [`Decided`]), or a Zero acted on as a
/// Positive is ([`ZeroAsPositive`]: a test that asks only whether the
/// reading is Negative, answered as that `bool`). A Zero at the bound
/// from below with the alike sign at the bound from above is one action
/// at every length between them, and is served. The declaration is the
/// answer's type, so a caller cannot declare two signs one action and
/// then act on them apart: what it is handed does not tell them apart.
pub trait Acts: sealed::Sealed + Copy {
    /// What the door hands back for a decided reading.
    type Answer;
    /// Whether a Zero at the bound from below over `sign` at the bound
    /// from above is one action.
    fn alike(sign: Sign) -> bool;
    /// The answer a decided reading gives.
    fn answer(decided: Decided) -> Self::Answer;
}

/// Each sign is its own action: the door answers the [`Decided`] reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EverySign;

impl sealed::Sealed for EverySign {}

impl Acts for EverySign {
    type Answer = Decided;
    fn alike(_: Sign) -> bool {
        false
    }
    fn answer(decided: Decided) -> Decided {
        decided
    }
}

/// A Zero is acted on as a Positive is: the door answers whether the
/// reading is Negative, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZeroAsPositive;

impl sealed::Sealed for ZeroAsPositive {}

impl Acts for ZeroAsPositive {
    type Answer = bool;
    fn alike(sign: Sign) -> bool {
        sign == Sign::Positive
    }
    fn answer(decided: Decided) -> bool {
        decided.sign == Sign::Negative
    }
}

/// **A decision levered at a reach**: its row, its straddle row, and
/// which of its signs are one action ([`Acts`]).
#[derive(Clone, Copy, Debug)]
pub struct ReachRows<N, A: Acts> {
    /// The decision's own row: its readings, and a Zero no bound from
    /// above stands behind.
    pub name: N,
    /// The straddle row: a Zero at the bound from below against a sign at
    /// the bound from above it acts on otherwise.
    pub straddle: N,
    /// Which signs are one action, and so what the door answers.
    pub acts: A,
}

/// **The one door a reading levered at a reach is decided through**
/// (module docs): `reading` at the bound from below, where a definite
/// sign stands, and a Zero there decided further ([`decide_past_a_zero`]).
///
/// # Errors
///
/// The reading's escalation at either bound, the straddle, or the Zero
/// no bound from above stands behind.
pub fn decide_at_reach<N: Names, T: Decide, A: Acts>(
    rows: ReachRows<N, A>,
    reading: Levered<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<A::Answer, N::Escalation> {
    let lower = reading.decide(rows.name, reach.below(), band)?;
    if lower.sign != Sign::Zero {
        return Ok(A::answer(lower));
    }
    decide_past_a_zero(rows, lower, reading, reach, band)
}

/// **A Zero at the bound from below, decided further**: `lower`, which
/// a caller's own walk may have decided ([`decide_at_reach`] otherwise),
/// read again at the bound from above. A Zero there stands, and so does
/// a sign the decision acts on as it acts on a Zero ([`Acts`]); the
/// Zero at the bound from below is served, its margin the one quoted. A
/// sign acted on otherwise makes the two a straddle of the band, refused
/// under `rows.straddle`. With no bound from above the Zero is refused
/// under `rows.name`. A reach known exactly answers from `lower`.
///
/// # Errors
///
/// The reading's escalation at the bound from above, the straddle, or the
/// Zero no bound from above stands behind.
pub fn decide_past_a_zero<N: Names, T: Decide, A: Acts>(
    rows: ReachRows<N, A>,
    lower: Decided,
    reading: Levered<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<A::Answer, N::Escalation> {
    debug_assert_eq!(
        lower.sign,
        Sign::Zero,
        "{}: a Zero to decide further",
        rows.name.predicate()
    );
    if reach.is_exact() {
        return Ok(A::answer(lower));
    }
    let Some(above) = reach.above(band) else {
        return Err(geom_core::k_stats::gate_rejection(
            rows.name,
            lower,
            band,
            SizedPass::NonZero,
        ));
    };
    let upper = reading.decide(rows.name, above, band)?;
    match upper.sign {
        Sign::Zero => Ok(A::answer(lower)),
        sign if A::alike(sign) => Ok(A::answer(lower)),
        Sign::Positive => Err(geom_core::k_stats::straddle(
            rows.straddle,
            lower,
            upper,
            band,
        )),
        Sign::Negative => Err(geom_core::k_stats::straddle(
            rows.straddle,
            upper,
            lower,
            band,
        )),
    }
}

/// **A gate levered at a reach that passes only a definite sign**,
/// decided at the bound from below alone (module docs): a Zero is refused
/// whichever bound reads it, so the bound from above changes no outcome
/// and is not read. `decide` is the gate's own door (a nonzero gate, a
/// sign read for a side), handed the lever.
///
/// # Errors
///
/// `decide`'s.
pub fn gate_at_reach<T: Real, R, E>(
    reach: ReachBounds<'_, T>,
    decide: impl FnOnce(Lever<T>) -> Result<R, E>,
) -> Result<R, E> {
    decide(reach.below())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod reach_rows {
    use core::cell::Cell;

    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Lever, Sign, Tol};

    use super::{Levered, ReachBounds, ReachRows, ReadAbove, ZeroAsPositive, decide_at_reach};
    use crate::dihedral::DIHEDRAL_WEDGE_ROWS;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A bound from above that counts how often it is read.
    struct Counted(Option<Lever<f64>>, Cell<u32>);

    impl ReadAbove<f64> for Counted {
        fn above(&self) -> Option<Lever<f64>> {
            self.1.set(self.1.get() + 1);
            self.0
        }
    }

    fn cover(length: f64) -> Counted {
        Counted(Some(fixture_lever(length)), Cell::new(0))
    }

    /// A tenth of ε: in band levered at an arm up to ten, past it at a
    /// thousand, at every ε.
    fn small() -> f64 {
        Tol::witness().eps() / 10.0
    }

    #[test]
    fn a_definite_sign_below_stands_and_reads_nothing_above() {
        let above = cover(1e3);
        let reach = ReachBounds::lazy(fixture_lever(1.0), &above);
        let decided =
            decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(1.0), reach, band()).unwrap();
        assert_eq!(
            decided.sign,
            Sign::Positive,
            "a definite sign at the bound from below"
        );
        assert_eq!(above.1.get(), 0, "no cover is read for a definite sign");
    }

    #[test]
    fn a_zero_stands_only_where_the_bound_from_above_reads_zero_too() {
        let near = cover(2.0);
        let reach = ReachBounds::lazy(fixture_lever(1.0), &near);
        let zero =
            decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(small()), reach, band()).unwrap();
        assert_eq!(zero.sign, Sign::Zero, "zero at both bounds");
        assert_eq!(near.1.get(), 1, "a Zero reads the bound from above once");
        // Zero below, Positive above: the two straddle the band, on the
        // straddle row; with the bounds swapped the reading would serve
        // the Positive.
        let far = cover(1e3);
        let reach = ReachBounds::lazy(fixture_lever(1.0), &far);
        let straddle = decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(small()), reach, band())
            .unwrap_err();
        assert_eq!(
            straddle.decision(),
            DIHEDRAL_WEDGE_ROWS.straddle,
            "refused on the straddle row"
        );
    }

    /// **A Zero over a sign the decision acts on as it acts on a Zero is
    /// served** ([`ZeroAsPositive`]); over the other sign it is a straddle.
    #[test]
    fn a_zero_over_a_sign_acted_on_alike_is_served() {
        let rows = ReachRows {
            name: DIHEDRAL_WEDGE_ROWS.name,
            straddle: DIHEDRAL_WEDGE_ROWS.straddle,
            acts: ZeroAsPositive,
        };
        let far = cover(1e3);
        let negative = decide_at_reach(
            rows,
            Levered::first(small()),
            ReachBounds::lazy(fixture_lever(1.0), &far),
            band(),
        )
        .unwrap();
        assert!(
            !negative,
            "the Zero at the bound from below is served, as a Positive is"
        );
        let other = decide_at_reach(
            rows,
            Levered::first(-small()),
            ReachBounds::lazy(fixture_lever(1.0), &far),
            band(),
        )
        .unwrap_err();
        assert_eq!(
            other.decision(),
            rows.straddle,
            "a Zero over a Negative straddles"
        );
    }

    #[test]
    fn with_no_bound_from_above_a_definite_sign_stands_and_a_zero_is_refused() {
        let reach = ReachBounds::below_only(fixture_lever(1.0));
        let definite =
            decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(-1.0), reach, band()).unwrap();
        assert_eq!(
            definite.sign,
            Sign::Negative,
            "a definite sign stands from below"
        );
        let zero = decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(small()), reach, band())
            .unwrap_err();
        assert_eq!(
            zero.decision(),
            DIHEDRAL_WEDGE_ROWS.name,
            "the Zero is refused on its own row"
        );
    }

    #[test]
    fn an_exact_reach_answers_from_one_reading() {
        let reach = ReachBounds::exact(fixture_lever(1.0));
        let zero =
            decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(small()), reach, band()).unwrap();
        assert_eq!(zero.sign, Sign::Zero, "a known length serves its Zero");
    }

    /// **A fold's arm is a bound from above, cover or no cover**: a reach
    /// no cover bounds, folded with an arm, reads the arm from above, and
    /// a Zero there stands.
    #[test]
    fn a_folds_arm_bounds_a_reach_with_no_cover() {
        let reach = ReachBounds::below_only(fixture_lever(5.0)).folded(fixture_lever(1.0));
        assert_eq!(
            reach.below().length(),
            1.0,
            "the arm caps the bound from below"
        );
        assert_eq!(
            reach.above(band()).map(Lever::length),
            Some(1.0),
            "the arm bounds the reach from above"
        );
        let zero =
            decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(small()), reach, band()).unwrap();
        assert_eq!(zero.sign, Sign::Zero, "a Zero at the arm stands");
        let loose = ReachBounds::below_only(fixture_lever(1.0)).folded(fixture_lever(3.0));
        assert_eq!(
            loose.above(band()).map(Lever::length),
            Some(3.0),
            "an arm past the points bounds the reach from above, with no cover"
        );
    }

    /// **Where the fold's arm is short of the points' reach the arm is the
    /// reach, and no cover is read**; where it is not, the cover is read
    /// and capped by the arm.
    #[test]
    fn a_binding_fold_reads_no_cover() {
        let above = cover(10.0);
        let reach = ReachBounds::lazy(fixture_lever(5.0), &above).folded(fixture_lever(1.0));
        assert_eq!(reach.above(band()).map(Lever::length), Some(1.0));
        assert_eq!(
            above.1.get(),
            0,
            "an arm short of the points reads no cover"
        );
        let loose = ReachBounds::lazy(fixture_lever(1.0), &above).folded(fixture_lever(3.0));
        assert_eq!(
            loose.below().length(),
            1.0,
            "the points set the bound from below"
        );
        assert_eq!(
            loose.above(band()).map(Lever::length),
            Some(3.0),
            "the arm caps the cover"
        );
        assert_eq!(above.1.get(), 1, "an arm past the points reads the cover");
    }

    /// **Entering a face's material acts on its Zero** (a tangent reads
    /// as smooth), so it is decided at both bounds: a direction a tenth of
    /// ε off the face's plane at a reach of 1 and past the band at 1000
    /// straddles, where the bound from below alone would read it tangent.
    #[test]
    fn entering_material_at_a_reach_is_decided_at_both_bounds() {
        use geom_core::Vec3;
        let far = cover(1e3);
        let outward = crate::OutwardNormal::from_chart(Vec3::unit_z(), crate::FaceSense::ALONG);
        let dir = Vec3::new(1.0, 0.0, small());
        let read = crate::enters_material_at_reach(
            dir,
            outward,
            ReachBounds::lazy(fixture_lever(1.0), &far),
            band(),
        );
        assert_eq!(
            read.unwrap_err().diag().predicate,
            Some(crate::ENTERS_MATERIAL_ROWS.straddle.erased()),
            "refused on the straddle row"
        );
    }

    /// **A reading is its coefficient at the lever's power**: once, and
    /// half squared.
    #[test]
    fn a_reading_levers_once_or_half_squared() {
        let l = fixture_lever(4.0);
        assert_eq!(Levered::first(3.0).at(l).value(), 12.0);
        assert_eq!(Levered::second(3.0).at(l).value(), 24.0);
    }
}
