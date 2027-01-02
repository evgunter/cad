//! **The curve × face crossing reading** ([`super::cross()`]): the pose
//! ([`super::pose()`]) and then the door's one method, the meetings placed
//! against the span's ends, ascending, and decided apart by their chord.
//!
//! The answer is one-sided: a [`Meeting`] is where the span meets the
//! surface, placed by its parameter on the span ([`OnSpan`]), with no
//! reading of the surface's side. A refusal ([`CrossRefusal`]) is read
//! like the boundary pass's located reading (`super::Located`): the
//! meetings it decided are exact outside its windows, and it says
//! nothing inside them. Each window is the pose's or the method's own
//! ([`super::pose::PoseRefusal`]'s rung list, [`Walked`]); one that
//! misses the span is dropped, but for a located root's slack, which the
//! end rule reads ([`place_past`]); overlapping ones are one
//! ([`merged_tracked`]), and no found meeting lies in one.

use geom_core::k_stats::{Wanting, decide};
use geom_core::solved::Reach;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign};

use super::carrier_distance::{Run, RunReading};
use super::pose::{Formed, Pose, PoseRefusal, Touch};
use super::{Door, Undecided, route};
use crate::curve_pair::{MeetFault, RootGap, RootPlace, RootUnplaced, Span, SpanEnd};
use crate::half_angle::Left;
use crate::roots::{RootRefusal, Unsettled};

geom_core::decisions! {
    /// How the crossings an edge makes with a face are told apart and
    /// placed on the edge.
    pub enum CrossRead {
        /// The scalar tells a bracket's two parameters apart.
        BracketScalarOrder,
        /// Two crossings stand apart.
        Apart,
        /// Which of two crossings comes first.
        Order,
        /// A crossing stands off its edge's end.
        EndReach,
        /// The meter an end decided on the surface is refused on where no
        /// meeting holds it or lies within the band's escalation of it
        /// ([`owed_ends`]).
        EndOwed,
    }
}

/// **How the span reads a meeting**: strictly inside it, or at one of
/// its ends, by its chord or by a run. A root placed by its parameter has
/// no on-carrier reading past the span, so there is no `Past`. The
/// meeting's root is its [`Place`]; what this holds is on the value
/// channel (`V`, [`Real::Value`]), where every reader of it decides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OnSpan<V> {
    /// Strictly inside the span.
    Inside,
    /// Within the band of an end's point, by its chord.
    End(SpanEnd),
    /// **An end's meeting by a run** (the span's end rule,
    /// [`Span::place_root`]): every root the run joins to `end` is this
    /// one meeting, whatever its chord to the end.
    ///
    /// The run is read on the surface's carrier, with no reading of a
    /// face's trim. So this is the end's meeting with the *surface*. A
    /// reader that places meetings in a trimmed face owes the trim's
    /// reading over `run` before the meeting is the end vertex's there: a
    /// face's boundary crossing the run parts the end from a root, one of
    /// them in the face and the other off it.
    Joined {
        /// The end.
        end: SpanEnd,
        /// The carrier's parameters from the end to the farthest root
        /// joined to it, ascending, everywhere decided on the surface, on
        /// the value channel: every reader of the run decides on it (the
        /// trim's reading over it), and its far end may be a searched
        /// root's, which holds no `T`.
        run: (V, V),
        /// Whether the run joins several roots. Where it joins one, the
        /// meeting's [`Place`] is that root's; where it joins several, the
        /// place is the first one placed and stands for none of them, and
        /// `run` is the meeting's extent.
        several: bool,
    },
}

impl<V> OnSpan<V> {
    /// The end this meeting is at, by its chord or by its run; `None`
    /// strictly inside the span. For a reader of the carrier alone: one
    /// that reads a trim matches [`Self::Joined`] and reads its run.
    pub fn end(self) -> Option<SpanEnd> {
        match self {
            Self::Inside => None,
            Self::End(end) | Self::Joined { end, .. } => Some(end),
        }
    }
}

/// **Where a meeting's root is on the carrier**: solved, or proposed.
///
/// A root in closed form (the plane crossing, a line's quadratic and
/// quartic, a circle's on a sphere, the pose's touch) is *solved*: it is a
/// `T`, and at a dual it carries the crossing's own tangent. A root a
/// search found (a spline arm's, a conic's bisected on the surface's
/// residual, or a line's on a spline chart) is *proposed* ([`Proposal`]):
/// it holds no `T`.
#[derive(Clone, Copy, Debug)]
pub enum Place<T: Real> {
    /// A root in closed form.
    Solved {
        /// The carrier's parameter, within half a turn of the span's
        /// middle on a conic.
        t: T,
        /// The carrier's point there.
        point: Point3<T>,
    },
    /// A root a search found.
    Proposed(Proposal<T>),
}

/// **How far along the carrier a searched root's other candidates lie
/// from the one proposed** (`geom-core` README, DL5.2: nothing is decided
/// from an admitted proposal beyond what its check bounded). The check a
/// proposal is stored by reads its point ON the surface, which bounds its
/// distance across the surface and says nothing of where along the
/// carrier it stands; the door that searched states that, and every
/// reading of where the root stands is decided for all of them
/// ([`Self::decide_every`]). Every searched door states one
/// ([`Held`]): the bracket the search proved holds the crossing (a ring
/// composite's residual sign change, a conic's bisection, a line's walk
/// of a spline chart), whose length is the whole reach because the
/// stored check admits no parameter outside it.
///
/// - `arc` is the carrier's length over the bracket, in metres: at
///   `f64` a float step or a few for a steep crossing, about twice the
///   band over the sine for a ring composite's shallow one (its band
///   bracket), at an enclosure scalar as far as the members' roots
///   spread; `None` where the bracket is one parameter the model
///   holds, a span end the composite reads as the meeting;
/// - `over` is the bracket's parameters, which hold every candidate.
///
/// Each term is computed at the scalar: real numbers at `f64` (DESIGN
/// `[simple.conditioned]`), enclosures at `Interval`.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct Along<T> {
    arc: Option<T>,
    over: (T, T),
}

/// What a reading taken at a proposed root's point is for every
/// candidate ([`Along::decide_every`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EveryCandidate {
    /// Past the band at every candidate.
    Apart,
    /// Within the band's zero at every candidate.
    Within,
    /// Neither holds at every candidate.
    Neither,
}

impl<T: Real> Along<T> {
    /// A bracket stated whole: the carrier's length `arc` over the
    /// parameters `over`, which hold every candidate.
    pub(super) fn whole(arc: Option<T>, over: (T, T)) -> Self {
        Self {
            arc,
            over: super::ascending(over),
        }
    }
}

/// **What a searched root's door proved holds it**: the stretch of the
/// carrier every parameter its stored check admits lies on, as the
/// search minted it. The storing door ([`super::StoresCrossing`]) reads
/// the variant its searched door mints and no other, and the reach a
/// reader is handed is this one's ([`Proposal::along`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum Held<T> {
    /// The bracket a ring composite's crossing was closed on, about the
    /// metred residual's sign change.
    Composite(super::composite::Bracket<T>),
    /// The bracket a conic's root was bisected to.
    Bisected(crate::half_angle::Bisected<T>),
    /// The line's parameters a crossing's region on a spline chart spans.
    /// A line's parameter is its length, its direction being a unit.
    Advance(super::line_patch::Advance<T>),
    /// The two parameters a conic's root was located between and not placed
    /// ([`crate::half_angle::Located`]), held only where the root and both
    /// of them are one span end's meeting by their runs ([`place_past`]).
    /// The storing door takes no such pair, and is asked for none: such a
    /// root is its end's, and no reader stores it.
    Located(crate::half_angle::Located<T>),
}

impl<T: Real> Held<T> {
    /// The parameters that hold every candidate, in the search's order.
    pub(crate) fn ends(&self) -> (T, T) {
        match self {
            Self::Composite(bracket) => bracket.ends(),
            Self::Bisected(bracket) => bracket.ends(),
            Self::Advance(advance) => advance.ends(),
            Self::Located(located) => located.ends(),
        }
    }

    /// How far along the carrier the **crossing** could stand from the
    /// proposed parameter: the bracket's length, or a span end's arc. A
    /// reader that places what stands on the curve there asks this
    /// ([`Place::reach`]). Not the bound on what may be stored, for which an
    /// end has no other candidate ([`Self::along`]).
    pub(crate) fn reach(&self) -> T {
        match self {
            Self::Composite(bracket) => bracket.reach(),
            Self::Bisected(bracket) => bracket.length(),
            Self::Located(located) => located.length(),
            Self::Advance(advance) => {
                let (lo, hi) = advance.ends();
                hi - lo
            }
        }
    }

    /// The bracket every **parameter the door stores** lies in ([`Along`]):
    /// an end's is the end alone, with no reach. Not how far off the
    /// crossing itself could be, which an end's arc bounds ([`Self::reach`]).
    pub(super) fn along(&self) -> Along<T> {
        match self {
            Self::Composite(bracket) => Along::whole(bracket.length(), bracket.ends()),
            Self::Bisected(_) | Self::Located(_) | Self::Advance(_) => {
                Along::whole(Some(self.reach()), self.ends())
            }
        }
    }
}

impl<T: Decide> Along<T> {
    /// A bracket a row states: the carrier's length `arc` over the
    /// parameters `over`.
    #[cfg(test)]
    pub(super) fn stated(arc: T, over: (T, T)) -> Self {
        Self::whole(Some(arc), over)
    }

    /// The parameters that hold every candidate, ascending.
    pub(crate) const fn over(self) -> (T, T) {
        self.over
    }

    /// Two roots' reaches, for a reading between their points.
    fn with(self, other: Self) -> Self {
        Self {
            arc: match (self.arc, other.arc) {
                (Some(a), Some(b)) => Some(a + b),
                (one, None) | (None, one) => one,
            },
            over: (self.over.0.min(other.over.0), self.over.1.max(other.over.1)),
        }
    }

    /// **A chord read at the proposed root's point, decided for every
    /// candidate** under `row`, at the reach `r` this states (`arc`) and
    /// no further out, as
    /// [`geom_core::solved::decide_reaching`] decides a reach in metres. A candidate's
    /// chord is at least `chord − r` and at most `chord + r`: every
    /// candidate is past the band where `chord − r` is decided past it,
    /// and within its zero where `chord + r` is decided so. With no reach
    /// the chord is read once.
    ///
    /// It is two decisions, and not [`Margin::within`]'s one: candidates
    /// decided on both sides are an answer here, [`EveryCandidate::Neither`],
    /// on which a root's place is refused for its reach, with nothing left
    /// undecided on the record.
    ///
    /// # Errors
    ///
    /// The band's escalation of the reading that would have answered.
    pub(super) fn decide_every<N: geom_core::decision::Names>(
        self,
        row: N,
        chord: geom_core::Vec3<T>,
        band: Band,
    ) -> Result<EveryCandidate, N::Escalation> {
        let chord = Margin::norm3(chord);
        let Some(reach) = self.arc.map(Reach::of) else {
            return Ok(match decide(row, chord, band)? {
                Sign::Zero => EveryCandidate::Within,
                Sign::Positive | Sign::Negative => EveryCandidate::Apart,
            });
        };
        if decide(row, chord.less_reach_floored(reach), band)? == Sign::Positive {
            return Ok(EveryCandidate::Apart);
        }
        Ok(match decide(row, chord.plus_reach(reach), band)? {
            Sign::Zero => EveryCandidate::Within,
            Sign::Positive | Sign::Negative => EveryCandidate::Neither,
        })
    }
}

// sole-bounds: payload — `metres` reads a searched crossing's reach along its carrier at its
// bracket's upper end, into the f64 its storing door bounds the other candidates by
// (`solved::CandidateBound`) and stops; nothing branches on it here. A poisoned one is a NaN, which the
// storing door refuses (`Unadmitted::Unbounded`)
impl<T: geom_core::Bounds> Along<T> {
    /// **The reach in metres**, an upper bound read off the scalar's
    /// bracket for the door that stores the root
    /// (`geom_core::solved::Encloses`): `arc` at its bracket's upper end,
    /// rounded up a step where it is not zero, so the `f64` bounds the arc
    /// at every scalar. NaN where it does not certify, which bounds
    /// nothing, and `None` where no other candidate stands along it.
    #[must_use]
    pub fn metres(self) -> Option<f64> {
        let arc = self.arc?.ends().map_or(f64::NAN, geom_core::Ends::hi);
        Some(if arc > 0.0 { arc.next_up() } else { arc })
    }
}

/// **The enclosure the storing door admits a searched root inside**
/// (`geom_core::solved::Encloses`), for every searched door alike: the
/// parameters its search's own bracket holds, at their outer bounds, and
/// the carrier's length over them ([`Held::along`], the one place each
/// mint's reach is derived). A crossing's bracket encloses the model's
/// root. A span end the ring composite reads as the meeting is the end
/// itself, with no length: the end rule names it the meeting, its point
/// within the band's zero of the face across, so the door admits that one
/// parameter and no other. The run and the arc the end stands for say
/// where the crossing may lie, not what may be stored.
impl<T: geom_core::CertifiedBounds> geom_core::solved::Encloses for Held<T> {
    fn over(&self) -> (f64, f64) {
        let (lo, hi) = self.along().over;
        (
            lo.ends().map_or(f64::NAN, geom_core::Ends::lo),
            hi.ends().map_or(f64::NAN, geom_core::Ends::hi),
        )
    }

    fn length(&self) -> Option<f64> {
        self.along().metres()
    }
}

/// **A root a search found** (DUAL-DESIGN DL5.2): the candidate, the
/// bracket the search closed on and the carrier's point at the candidate,
/// each on the value channel ([`Real::Value`]). It holds no `T`: a reader
/// that decides reads it there, or through [`Place::decide`], and a
/// reader that stores a crossing gets its `T` through the one door
/// ([`super::StoresCrossing`]).
///
/// What it means at each scalar: at `f64` the candidate is an end, or
/// the middle, of a bracket about a sign change of the residual; at
/// `Interval`, one candidate for the whole family; at a dual, its own
/// search's, which decides on the value channel and so closes on the
/// base search's candidate and bracket, bit for bit; a reader is handed
/// them with no tangent.
///
/// The bracket is what its search proved holds the crossing ([`Held`]),
/// and no parameter outside it is stored for this root
/// ([`super::StoresCrossing`]), so every reading of where the root
/// stands is decided for the bracket's reach ([`Self::along`]).
///
/// Storing one without the door does not compile, at any scalar:
///
/// ```compile_fail,E0308
/// use geom_brep::curve_face::Proposal;
/// fn stored<T: geom_core::Decide>(found: &Proposal<T>) -> T {
///     found.candidate()
/// }
/// ```
///
/// nor does carrying the place out of a decision, by its answer
///
/// ```compile_fail,E0277
/// use geom_brep::curve_face::Place;
/// fn stored<T: geom_core::Decide>(place: &Place<T>) -> T {
///     place.decide(|t, _| t)
/// }
/// ```
///
/// or by its refusal
///
/// ```compile_fail,E0277
/// use geom_brep::curve_face::Place;
/// fn stored<T: geom_core::Decide>(place: &Place<T>) -> Result<(), T> {
///     place.decide(|t, _| Err(t))
/// }
/// ```
///
/// or into a capture it writes
///
/// ```compile_fail,E0277
/// use geom_brep::curve_face::Place;
/// fn stored<T: geom_core::Decide>(place: &Place<T>, kept: &mut Vec<T>) {
///     place.decide(|t, _| kept.push(t));
/// }
/// ```
///
/// or a shared cell it moves in
///
/// ```compile_fail,E0277
/// use geom_brep::curve_face::Place;
/// use std::{cell::RefCell, rc::Rc};
/// fn stored<T: geom_core::Decide>(place: &Place<T>) -> Rc<RefCell<Vec<T>>> {
///     let kept = Rc::new(RefCell::new(Vec::new()));
///     let into = Rc::clone(&kept);
///     place.decide(move |t, _| into.borrow_mut().push(t));
///     kept
/// }
/// ```
///
/// while a decision compiles:
///
/// ```
/// use geom_brep::curve_face::Place;
/// use geom_core::{Band, Decide};
/// fn past<T: Decide>(place: &Place<T>, at: T, band: Band) -> bool {
///     place.decide(|t, _| (t - at).sign_within(band).is_ok_and(|d| d.sign.is_positive()))
/// }
/// ```
#[derive(Clone, Copy)]
pub struct Proposal<T: Real> {
    /// The search's iterate as it was computed at `T`: its value is the
    /// candidate, and at a dual its tangent is the bracket's, which no
    /// reader is handed.
    t: T,
    held: Held<T>,
    point: Point3<T>,
    door: Door,
    rect: Option<[f64; 4]>,
}

/// Printed on the value channel alone: the search's iterate carries its
/// bracket's tangent at a dual, which no reader is handed.
impl<T: Real> core::fmt::Debug for Proposal<T>
where
    T::Value: core::fmt::Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            t: _,
            held: _,
            point: _,
            door,
            rect,
        } = self;
        f.debug_struct("Proposal")
            .field("candidate", &self.candidate())
            .field("bracket", &self.bracket())
            .field("point", &self.point())
            .field("door", door)
            .field("rect", rect)
            .finish_non_exhaustive()
    }
}

/// **A proposal's record map**: its iterate, proof and point walked,
/// its door and the region's rectangle (structure the search stated)
/// kept. Its projection is what the storing door's dual side hands to
/// the base's side (`curve_face::store`): what the base's own search
/// proposes, bit for bit, since the dual's search decides on the value
/// channel, whose arithmetic is the base's. It has no inclusion: a
/// proposal is no stored geometry, so no other scalar's proposal reaches
/// one ([`geom_core::scalar_map::Included`]).
///
/// ```compile_fail,E0599
/// use geom_brep::curve_face::Proposal;
/// use geom_core::scalar_map::Included;
/// fn enclosed(p: &Proposal<f64>) {
///     let _ = p.included::<geom_core::Interval>();
/// }
/// ```
///
/// ```compile_fail,E0308
/// use geom_brep::curve_face::Proposal;
/// use geom_core::scalar_map::MapScalar;
/// fn widened(p: &Proposal<f64>) -> Proposal<geom_core::Interval> {
///     p.projected()
/// }
/// ```
///
/// Nor does a named read carry one, or the proof types it holds, to
/// another scalar: none of them opts in to
/// [`geom_core::scalar_map::Reads`]. Each bracket-read pin below fails on
/// that alone. The three `f64` shadow pins on `Proposal` (`lower_ends`,
/// `bracket_middles`, `point_values`) also need
/// [`geom_core::scalar_map::HoldsNoDirection`], which a proposal does not
/// have either, so each fails twice over.
///
/// ```compile_fail,E0599
/// use geom_brep::curve_face::Proposal;
/// use geom_core::scalar_map::Reads;
/// fn widened(p: &Proposal<f64>) -> Proposal<geom_core::Interval> {
///     p.read_brackets()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_brep::curve_face::Proposal;
/// use geom_core::scalar_map::Reads;
/// fn narrowed(p: &Proposal<geom_core::Interval>) -> Proposal<f64> {
///     p.lower_ends()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_brep::curve_face::Proposal;
/// use geom_core::scalar_map::Reads;
/// fn narrowed(p: &Proposal<geom_core::Interval>) -> Proposal<f64> {
///     p.bracket_middles()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_brep::curve_face::Proposal;
/// use geom_core::scalar_map::Reads;
/// fn read(p: &Proposal<geom_core::Dual64>) -> Proposal<f64> {
///     p.point_values()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_brep::curve_face::Along;
/// use geom_core::scalar_map::Reads;
/// fn widened(a: &Along<f64>) -> Along<geom_core::Interval> {
///     a.read_brackets()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_brep::half_angle::Bisected;
/// use geom_core::scalar_map::Reads;
/// fn widened(b: &Bisected<f64>) -> Bisected<geom_core::Interval> {
///     b.read_brackets()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_brep::half_angle::Located;
/// use geom_core::scalar_map::Reads;
/// fn widened(l: &Located<f64>) -> Located<geom_core::Interval> {
///     l.read_brackets()
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_core::scalar_map::Reads;
/// fn widened(e: &geom_brep::EdgeCurve<f64>) {
///     let _ = e.read_brackets();
/// }
/// ```
///
/// ```compile_fail,E0599
/// use geom_core::scalar_map::Reads;
/// fn widened(r: &geom_brep::PcurveCache<f64>) {
///     let _ = r.read_brackets();
/// }
/// ```
impl<T: Real> geom_core::scalar_map::MapScalar<T> for Proposal<T> {
    type At<U: Real> = Proposal<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> Proposal<W::To> {
        let Self {
            t,
            held,
            point,
            door,
            rect,
        } = self;
        Proposal {
            t: walk.of(*t),
            held: held.walked(walk),
            point: point.walked(walk),
            door: *door,
            rect: *rect,
        }
    }
}

impl<T: Real> Proposal<T> {
    /// The candidate, on the value channel.
    #[must_use]
    pub fn candidate(&self) -> T::Value {
        self.t.without_tangent()
    }

    /// The bracket the search closed on, ascending, on the value channel:
    /// it holds the candidate, and the residual's sign change where the
    /// search bisected one.
    #[must_use]
    pub fn bracket(&self) -> (T::Value, T::Value) {
        let (lo, hi) = self.held.ends();
        (lo.without_tangent(), hi.without_tangent())
    }

    /// The carrier's point at the candidate, on the value channel.
    #[must_use]
    pub fn point(&self) -> Point3<T::Value> {
        geom_core::scalar_map::MapScalar::projected(&self.point)
    }

    /// The door whose search found it.
    #[must_use]
    pub const fn door(&self) -> Door {
        self.door
    }

    /// The chart rectangle `[u0, u1, v0, v1]` that holds it, against a
    /// spline chart.
    #[must_use]
    pub const fn rect(&self) -> Option<[f64; 4]> {
        self.rect
    }

    /// The search's iterate at `T`, for the storing door alone.
    pub(crate) const fn iterate(&self) -> T {
        self.t
    }

    /// What the search proved holds the root, for the storing door alone.
    pub(crate) const fn held(&self) -> &Held<T> {
        &self.held
    }

    /// How far along the carrier another candidate its check would admit
    /// lies from this one, as its door stated it.
    #[must_use]
    pub fn along(&self) -> Along<T> {
        self.held.along()
    }
}

#[cfg(test)]
impl<T: Decide> Proposal<T> {
    /// A proposal a row states: the candidate `t` on `carrier`, as `door`
    /// would have proposed it with `held` proved to hold the root.
    pub(crate) fn stated(carrier: &geom::Curve3<T>, t: T, door: Door, held: Held<T>) -> Self {
        Self {
            t,
            held,
            point: carrier.eval(t),
            door,
            rect: None,
        }
    }

    /// As [`Self::stated`], of the ring composite, with the bracket its
    /// walk closed on.
    pub(crate) fn stated_within(
        carrier: &geom::Curve3<T>,
        t: T,
        bracket: super::composite::Bracket<T>,
    ) -> Self {
        Self::stated(carrier, t, Door::SplineComposite, Held::Composite(bracket))
    }

    /// As [`Self::stated_within`], a span end that is its own meeting.
    pub(crate) fn stated_at(carrier: &geom::Curve3<T>, t: T) -> Self {
        let end = super::composite::Bracket::End {
            at: t,
            run: (t, t),
            arc: T::zero(),
            touch: false,
        };
        Self::stated_within(carrier, t, end)
    }

    /// This proposal with another candidate, its bracket kept: the
    /// parameter a search that stopped elsewhere would have proposed.
    pub(crate) fn moved_to(&self, carrier: &geom::Curve3<T>, t: T) -> Self {
        Self {
            t,
            point: carrier.eval(t),
            ..*self
        }
    }
}

/// **A reading that selects and holds no scalar of the build**
/// (DUAL-DESIGN DL5.3): a side, a sign, a count, a placement, a refusal.
/// It is what a decision on a proposed place returns
/// ([`Place::decide`]). Sealed: its implementations are the ones below,
/// each built from types that hold no `T`, and no crate can add one, so
/// no `T` leaves a decision by its answer:
///
/// ```compile_fail,E0277
/// use geom_brep::curve_face::{Place, Selection};
/// struct Leak<T>(T);
/// impl<T> Selection for Leak<T> {}
/// fn stored<T: geom_core::Decide>(place: &Place<T>) -> Leak<T> {
///     place.decide(|t, _| Leak(t))
/// }
/// ```
///
/// A refusal's why ([`CrossWhy`]) and a kernel fault's words
/// (`&'static str`) are selections, so a reading that walks a searched
/// root's run (the boolean's joined-end reading) answers its verdict,
/// its refusal or its fault through the door. Neither carries a `T`
/// beside it:
///
/// ```compile_fail,E0277
/// use geom_brep::curve_face::{CrossWhy, Place};
/// fn kept<T: geom_core::Decide>(place: &Place<T>) -> Result<Result<T, CrossWhy>, &'static str> {
///     place.decide(|t, _| Ok(Ok(t)))
/// }
/// ```
pub trait Selection: selection::Sealed {}

mod selection {
    use geom_core::Indeterminate;

    /// [`super::Selection`]'s seal.
    pub trait Sealed {}
    impl Sealed for () {}
    impl Sealed for bool {}
    impl Sealed for usize {}
    impl Sealed for geom_core::Sign {}
    impl Sealed for crate::curve_pair::SpanEnd {}
    impl Sealed for crate::curve_pair::Ringed {}
    impl Sealed for Indeterminate {}
    impl Sealed for &'static str {}
    impl Sealed for super::CrossWhy {}
    impl<S: Sealed> Sealed for Option<S> {}
    impl<S: Sealed> Sealed for Vec<S> {}
    impl<S: Sealed, E: Sealed> Sealed for Result<S, E> {}
    impl<A: Sealed, B: Sealed> Sealed for (A, B) {}
    impl<A: Sealed, B: Sealed, C: Sealed> Sealed for (A, B, C) {}
}

impl Selection for () {}
impl Selection for bool {}
impl Selection for usize {}
impl Selection for Sign {}
impl Selection for SpanEnd {}
impl Selection for crate::curve_pair::Ringed {}
impl Selection for Indeterminate {}
impl Selection for &'static str {}
impl Selection for CrossWhy {}
impl<S: Selection> Selection for Option<S> {}
impl<S: Selection> Selection for Vec<S> {}
impl<S: Selection, E: Selection> Selection for Result<S, E> {}
impl<A: Selection, B: Selection> Selection for (A, B) {}
impl<A: Selection, B: Selection, C: Selection> Selection for (A, B, C) {}

impl<T: Real> Place<T> {
    /// The parameter and point of a solved place; `None` for a proposal.
    #[must_use]
    pub const fn solved(&self) -> Option<(T, Point3<T>)> {
        match *self {
            Self::Solved { t, point } => Some((t, point)),
            Self::Proposed(_) => None,
        }
    }

    /// The parameter on the value channel: the root's, or the candidate.
    #[must_use]
    pub fn value(&self) -> T::Value {
        match self {
            Self::Solved { t, .. } => t.without_tangent(),
            Self::Proposed(found) => found.candidate(),
        }
    }

    /// The carrier's point there, on the value channel.
    #[must_use]
    pub fn point(&self) -> Point3<T::Value> {
        match self {
            Self::Solved { point, .. } => geom_core::scalar_map::MapScalar::projected(point),
            Self::Proposed(found) => found.point(),
        }
    }

    /// How far along the carrier another candidate could stand from this
    /// place, in metres at `T`: a searched root's bracket's arc
    /// ([`Along`]), or a span end's arc; `None` for a root in closed
    /// form.
    #[must_use]
    pub(crate) fn reach(&self) -> Option<T> {
        match self {
            Self::Solved { .. } => None,
            Self::Proposed(found) => Some(found.held.reach()),
        }
    }

    /// The parameters from a span end into the span that a ring
    /// composite's meeting at that end stands for, ascending, on the value
    /// channel; `None` for any other place.
    pub(super) fn end_run(&self) -> Option<(T::Value, T::Value)> {
        match self {
            Self::Proposed(Proposal {
                held: Held::Composite(super::composite::Bracket::End { run: (lo, hi), .. }),
                ..
            }) => Some((lo.without_tangent(), hi.without_tangent())),
            _ => None,
        }
    }

    /// **A decision on the place**: `read` is handed the parameter and
    /// the carrier's point, and answers a [`Selection`] and nothing else.
    /// A decision reads the value channel alone, so a proposal's are
    /// handed as the search computed them, and nothing of them leaves:
    /// the return type holds no `T`.
    ///
    /// **Why no `T` leaves, and where only convention holds it.** The
    /// answer is a [`Selection`], which is sealed: every implementation is
    /// built from types that hold no `T`, and no crate can add one
    /// ([`Selection`]'s row). The closure is `Copy`, so it holds no `&mut`
    /// borrow and owns no handle to shared state: a capture it writes, or
    /// a cell it moves in, does not compile ([`Proposal`]'s rows). What no
    /// type here can close, and convention alone holds (no reader does
    /// any of them):
    ///
    /// - any shared borrow with interior mutability that takes a `T`
    ///   (`&Cell`, `&RefCell`, `&Mutex`, `&OnceLock`, an atomic), or a
    ///   sending end (`&mpsc::Sender`), written through from inside the
    ///   closure;
    /// - a `thread_local!` (or any static) the closure writes;
    /// - `std::panic::panic_any` carrying the `T`, caught by the caller's
    ///   `catch_unwind`;
    /// - a number read out as an `f64` and entered again as a constant
    ///   (`Real::from_f64`), which the from-f64 gate holds at every site;
    /// - more generally, bits or text read out through a selection (a
    ///   `usize` holding `to_bits`, or a `&'static str` such as a
    ///   `Box::leak` of a formatted string) and handed to a concrete
    ///   constructor outside (`Dual64::new(value, tangent)`), which rebuilds
    ///   the whole iterate, its tangent included, in one call. A
    ///   selection's type cannot tell a count from an encoding, so this is
    ///   held by convention alone: no reader encodes a scalar in what it
    ///   answers.
    pub fn decide<R: Selection>(&self, read: impl FnOnce(T, Point3<T>) -> R + Copy) -> R {
        match *self {
            Self::Solved { t, point } => read(t, point),
            Self::Proposed(found) => read(found.t, found.point),
        }
    }
}

/// **What [`Place::decide_each`] read.**
#[derive(Clone, Debug)]
pub enum Each<R> {
    /// A root in closed form: its one parameter's reading.
    One(R),
    /// A searched root whose bracket holds few scalars: the reading at
    /// each scalar of the bracket, ascending, which are every parameter
    /// the root could be stored at.
    Every(Vec<R>),
    /// A searched root whose candidates lie along a stretch its scalars
    /// do not cover by a few readings: not read. At an enclosure scalar
    /// this is a crossing's usual reading (its bracket's ends are proved
    /// apart); at `f64`, a ring composite's shallow crossing (its band
    /// bracket, [`super::composite::Closing`]) and a line's cell the
    /// search could not close on.
    Stretch,
}

/// The most scalars of a bracket [`Place::decide_each`] reads: a
/// bisected bracket holds two and a line's closed advance a few, and a
/// bracket of more is a stretch.
// work-bound: construction — a bracket of more is read whole as a stretch, or refused where its reader has no reading of a stretch
const EACH_SCALARS: usize = 4;

/// **Every scalar of the bracket `(lo, hi)`**, ascending, where a few
/// readings cover it ([`EACH_SCALARS`]).
///
/// Two ends the scalar does not tell apart (one number; two enclosures
/// that overlap) are the bracket: a reading that answers at both
/// answers for every parameter between them. Two it orders are halved,
/// which makes no number the search did not, until a middle is one of
/// its two ends (`f64`, and a dual's base: the two are adjacent). A
/// middle the scalar neither orders between its ends nor reads as one
/// of them (an enclosure's) leaves the gap uncovered.
fn every_scalar<T: Decide>((lo, hi): (T, T)) -> Option<Vec<T>> {
    let order = |a: T, b: T| geom_core::k_stats::param_order(CrossRead::BracketScalarOrder, b, a);
    match order(lo, hi) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Negative) => return None,
        Ok(Sign::Zero) | Err(_) => return Some(vec![lo, hi]),
    }
    let two = T::from_f64(2.0);
    let mut scalars = vec![lo];
    // The gaps still to halve, the rightmost first so the scalars come
    // out ascending.
    let mut gaps = vec![(lo, hi)];
    while let Some((from, to)) = gaps.pop() {
        let middle = (from + to) / two;
        match (order(from, middle), order(middle, to)) {
            (Ok(Sign::Positive), Ok(Sign::Positive)) => {
                gaps.push((middle, to));
                gaps.push((from, middle));
            }
            (Ok(Sign::Zero), _) | (_, Ok(Sign::Zero)) => scalars.push(to),
            _ => return None,
        }
        if scalars.len() + gaps.len() > EACH_SCALARS {
            return None;
        }
    }
    Some(scalars)
}

impl<T: Decide> Place<T> {
    /// **A decision on every parameter the place could be stored at,
    /// where a few scalars are all of them** (`geom-core` README, DL5.2):
    /// `read` is handed each, and answers a [`Selection`], as
    /// [`Self::decide`]'s does.
    ///
    /// A ring composite's crossing is stored inside the bracket its walk
    /// closed on ([`super::composite::Bracket`]), and a bisected conic
    /// root inside its bracket ([`crate::half_angle::Bisected`], on the
    /// copy of the turn the root is reported on): at `f64` two adjacent
    /// scalars, or one, for a steep crossing, and a stretch for a ring
    /// composite's shallow one (its band bracket). A line's
    /// crossing of a spline chart is stored inside its closed advance
    /// ([`super::line_patch::Advance`]): at `f64` a few scalars. Each is
    /// read at every scalar it holds ([`every_scalar`]), asked of the
    /// scalar by exact order alone, which reads no bracket. At an
    /// enclosure scalar a bracket whose two ends overlap is read at both,
    /// and one whose ends stand apart is a stretch: a ring composite's or
    /// a conic's crossing is closed on two ends each proved on its own
    /// side, which never overlap, so at `Interval` its reading is
    /// [`Each::Stretch`], and a reader decides it for every candidate by
    /// its reach ([`Along`]) or refuses. A reader whose answers agree has
    /// every candidate's; one whose answers differ has none, and refuses.
    pub fn decide_each<R: Selection>(&self, read: impl Fn(T) -> R + Copy) -> Each<R> {
        match self {
            Self::Solved { t, .. } => Each::One(read(*t)),
            Self::Proposed(found) => every_scalar(found.held.ends())
                .map_or(Each::Stretch, |scalars| {
                    Each::Every(scalars.into_iter().map(read).collect())
                }),
        }
    }
}

/// **What a meeting is** ([`Meeting`]).
///
/// Two curves that meet have a kind of their own
/// ([`crate::curve_pair::MeetingKind`]), whose touch gives where they stand
/// clear of the band. This one's gives the opposite, the stretch that may
/// be in it.
#[derive(Clone, Copy, Debug)]
pub enum MeetingKind<T> {
    /// A crossing: the residual changes sign there.
    Cross,
    /// The pose's double root ([`Pose::Tangent`]), or a point a spline span
    /// turns back from an analytic surface at, beside its other meetings
    /// (`super::composite`): `arc` holds every span parameter about it whose
    /// point is within the band of the surface.
    Touch {
        /// The in-band arc, never understated on the span
        /// ([`super::pose::Touch::arc`]).
        arc: (T, T),
    },
}

/// **One meeting of a span with a surface.**
#[derive(Clone, Copy, Debug)]
pub struct Meeting<T: Real> {
    /// Where its root is on the carrier. For a meeting held at an end
    /// ([`OnSpan::End`], [`OnSpan::Joined`]) it is the root's parameter,
    /// not a point of the arc: a shallow crossing's root is placed only to
    /// its residual's rounding over its slope, and may stand off the arc
    /// past the end it is held at, by far more than `ε` of arc. What
    /// such a meeting states is the end and its run; a reader that wants
    /// a point of the arc reads the end's.
    pub place: Place<T>,
    /// How the span reads it.
    pub on_span: OnSpan<T::Value>,
    /// A crossing or a touch.
    pub kind: MeetingKind<T>,
    /// Where a spline chart's cells hold it: `None` on an analytic
    /// surface.
    pub chart: Option<OnChart>,
}

impl<T: Real> Meeting<T> {
    /// Its place, where the span reads it strictly inside.
    #[must_use]
    pub fn inside(&self) -> Option<&Place<T>> {
        matches!(self.on_span, OnSpan::Inside).then_some(&self.place)
    }

    /// A touch's arc: `None` for a crossing.
    #[must_use]
    pub fn touch(&self) -> Option<(T, T)> {
        match self.kind {
            MeetingKind::Touch { arc } => Some(arc),
            MeetingKind::Cross => None,
        }
    }
}

/// **A spline's `meetings` for a reader that takes crossings alone**: the
/// crossings, and each touch's arc as a stretch not read. The surface grazes
/// the carrier there, so there is no root to take.
#[must_use]
pub fn crossings_alone<T: Real>(
    meetings: Vec<Meeting<T>>,
) -> (Vec<Meeting<T>>, Vec<Undecided<T, CrossWhy>>) {
    let mut windows = Vec::new();
    let crossings = (meetings.into_iter())
        .filter(|m| {
            windows.extend(m.touch().map(|window| Undecided {
                window,
                why: CrossWhy::Method {
                    door: Door::SplineComposite,
                    fault: MeetFault::Unsettled(crate::roots::Unsettled::Tangency),
                },
            }));
            m.touch().is_none()
        })
        .collect();
    (crossings, windows)
}

/// **Where a meeting with a spline chart is held** ([`Meeting::chart`]):
/// a chart rectangle that holds it and no other meeting, and the side the
/// span passes the chart's orientation at it. The stretch of the span
/// that holds it is its place's bracket ([`Proposal::bracket`]).
#[derive(Clone, Copy, Debug)]
pub struct OnChart {
    /// The rectangle, `[u0, u1, v0, v1]`.
    pub rect: [f64; 4],
    /// The sign of the span's direction against `S_u × S_v` there.
    pub incidence: Sign,
}

/// **The crossing reading's answer** ([`super::cross()`]): the pose, and
/// the meetings, ascending along the span and decided apart by their
/// chord. `Lies` and `Apart` hold none, `Tangent` its one touch where it
/// is on the span, `Through` the meetings other than the singular point.
#[derive(Clone, Debug)]
pub struct Crossings<T: Real> {
    /// The pose.
    pub pose: Pose<T>,
    /// The meetings.
    pub meetings: Vec<Meeting<T>>,
}

/// **Why a stretch of the span was not read** ([`CrossRefusal`]).
#[derive(Clone, Copy, Debug)]
pub enum CrossWhy {
    /// The pose refused, over the window its rung confines
    /// ([`PoseRefusal`]).
    Pose(PoseRefusal),
    /// The door's method, or the placement of what it found, refused.
    Method {
        /// The door.
        door: Door,
        /// What refused.
        fault: MeetFault,
    },
    /// **An end of the span whose own point the band reads in its gap of
    /// the surface**, by its distance
    /// ([`super::carrier_distance::EndRunRead`],
    /// [`super::composite::CompositeRead::RootOn`]): held by no meeting
    /// ([`cross()`]'s end pass), the end a root's place turns on
    /// ([`RootGap::End`]), a composite's near end, or an end given a
    /// meeting that its vertex contradicts ([`ends_agree`]). What is
    /// undecided is where that end stands, and
    /// not where a crossing lands: a reader names the end's vertex.
    End {
        /// The door.
        door: Door,
        /// The end, in the span's own direction.
        end: SpanEnd,
        /// The end's reading.
        diag: Indeterminate,
    },
}

impl CrossWhy {
    /// **What an end rule's refusal of a root says**
    /// ([`crate::curve_pair::RootUnplaced`]): the end's, where the reading
    /// it quotes is the end's own; otherwise the method's, on the root's
    /// reading, or on the meter of a run's certificate run out (`None`).
    #[must_use]
    pub fn unplaced(door: Door, gap: Option<RootGap>) -> Self {
        let fault = super::carrier_distance::uncertified_fault;
        match gap {
            Some(RootGap::End(end, diag)) => Self::End { door, end, diag },
            Some(RootGap::Root(diag)) => Self::Method {
                door,
                fault: fault(Some(diag)),
            },
            None => Self::Method {
                door,
                fault: fault(None),
            },
        }
    }

    /// **The window's fault, where it is one**: readings that contradict,
    /// or a carrier or surface an arm does not read. A kernel fault,
    /// never a stretch the band leaves undecided: a reader fails loud on
    /// it rather than set it aside.
    #[must_use]
    pub fn fault(self) -> Option<&'static str> {
        match self {
            Self::Pose(PoseRefusal::Fault(what)) => Some(what),
            Self::Method {
                fault: MeetFault::Contradiction { readings },
                ..
            } => Some(readings),
            Self::Method {
                fault: MeetFault::Desync,
                ..
            } => Some("a carrier read by an arm not its own"),
            Self::Pose(_) | Self::Method { .. } | Self::End { .. } => None,
        }
    }

    /// **The window's diagnostics, where it was read in the band**: a
    /// pose rung's, the placement's or a method's escalation (a root in
    /// band of an end, two roots the band cannot order), or an end's own
    /// reading. `None` for a window no margin reads: a limit, an unbuilt
    /// arm, a fault.
    #[must_use]
    pub fn diag(self) -> Option<Indeterminate> {
        match self {
            Self::Pose(PoseRefusal::InBand { diag, .. }) => Some(diag.reading()),
            Self::Method {
                fault: MeetFault::Escalated(diag) | MeetFault::Touch(diag),
                ..
            }
            | Self::End { diag, .. } => Some(diag),
            Self::Pose(_) | Self::Method { .. } => None,
        }
    }
}

/// **The crossing reading, read past what it could not read**: the
/// meetings decided outside the windows, never the complete set, and the
/// windows of the span it could not read. Exact outside the windows,
/// silent inside them.
#[derive(Clone, Debug)]
pub struct CrossRefusal<T: Real> {
    /// The meetings decided outside every window, ascending.
    pub found: Vec<Meeting<T>>,
    /// The stretches not read.
    pub windows: Vec<Undecided<T, CrossWhy>>,
    /// The windows that are a span end's chord in the band's gap over one
    /// root a search found and closed ([`BesideEnd`]): each is one of
    /// [`Self::windows`], left as the placement made it, and carries that
    /// root. Empty where no window is one.
    pub beside_ends: Vec<BesideEnd<T>>,
    /// **Whether an end of the span, outside every window, is held by a
    /// meeting that may not hold it**: how far the end stands from the
    /// meeting was left open against the band's escalation (C5's ring), so at
    /// some member the end may be on the surface with no meeting and no
    /// window said of it. What was left open of it is on the record alone,
    /// and a reader that answers past the windows still rests on it.
    pub open_end: bool,
}

/// **A span-end window over one root a search found**: the window
/// [`Self::window`] of [`CrossRefusal::windows`] is the end rule's (the
/// root's chord to the span's end in the band's gap, so whether the
/// meeting is the end's is not read), and the root inside it is one a
/// searched door proposed and closed in its bracket. The window's own
/// question stays unanswered; a reader whose question is the root
/// wherever it lies on the carrier, and not the span's end, stores it
/// through the storing door ([`Self::stored`]), the one way it is read.
#[derive(Clone, Copy, Debug)]
pub struct BesideEnd<T: Real> {
    window: (T, T),
    proposal: Proposal<T>,
    /// The window's index among the windows the door's reading handed
    /// [`finish`]: which window it is, whatever its values.
    source: usize,
}

impl<T: Real> BesideEnd<T> {
    /// The window, as [`CrossRefusal::windows`] holds it.
    #[must_use]
    pub const fn window(&self) -> (T, T) {
        self.window
    }

    /// The root's parameter on the value channel: where it lies, to
    /// choose among roots by, never a value to store. Its one reader is
    /// the corner's root along a spline edge (topo's `plane_spline_root`),
    /// which picks by it the root nearest its seed, or the first on the
    /// corner's walk: a comparison, whose pick is then stored through [`Self::stored`] (DL5.1, "only
    /// compared").
    #[must_use]
    pub fn value(&self) -> T::Value {
        self.proposal.candidate()
    }
}

impl<T: super::StoresCrossing> BesideEnd<T> {
    /// **The root as a body stores it**, through the storing door
    /// ([`Place::stored`]): admitted inside the bracket its search proved.
    ///
    /// # Errors
    ///
    /// The door's.
    pub fn stored(
        &self,
        span: &Span<'_, T>,
        surface: &geom::Surface<T>,
        band: Band,
    ) -> Result<super::Stored<T>, super::StoreRefusal> {
        Place::Proposed(self.proposal).stored(span, surface, band)
    }
}

impl<T: Real> CrossRefusal<T> {
    /// **The window a reader of one window reads**: the first whose why is
    /// a fault ([`CrossWhy::fault`]), so no fault is read past behind an
    /// escalation, else the first.
    ///
    /// # Panics
    ///
    /// On a refusal with no window, which `cross` never answers.
    #[must_use]
    pub fn leading(&self) -> &Undecided<T, CrossWhy> {
        self.windows
            .iter()
            .find(|w| w.why.fault().is_some())
            .or_else(|| self.windows.first())
            .unwrap_or_else(|| unreachable!("a crossing refusal holds a window"))
    }
}

#[cfg(test)]
impl CrossRefusal<f64> {
    /// **Whether a window over `t` escalated on the band's reading
    /// `predicate`** (the door's method, [`MeetFault::Escalated`], or an
    /// end, [`CrossWhy::End`]): the rows' one reading of a refusal over a
    /// parameter.
    pub(crate) fn escalated_over(&self, t: f64, predicate: geom_core::Predicate) -> bool {
        self.windows.iter().any(|w| {
            w.window.0 <= t
                && t <= w.window.1
                && matches!(
                    w.why,
                    CrossWhy::Method {
                        fault: MeetFault::Escalated(diag),
                        ..
                    }
                    | CrossWhy::End { diag, .. } if diag.predicate == predicate
                )
        })
    }
}

/// **What a door's method found, and where it could not read**: the
/// roots it read outside its windows, each within half a turn of the
/// span's middle on a conic, and each window with what refused it. A
/// method with nothing local answers one window over the whole span. A
/// kernel fault is no window: the method's `Err`.
#[derive(Clone, Debug)]
pub(super) struct Walked<T> {
    pub(super) roots: Vec<T>,
    /// What holds each root where a search found the roots, in their
    /// order ([`Held`]); empty where they are closed forms.
    pub(super) held: Vec<Held<T>>,
    /// Each window with whose it is and what refused it ([`WindowOf`]).
    pub(super) windows: Vec<WalkWindow<T>>,
    /// Whether the walk read a point of the whole carrier on the surface
    /// ([`crate::half_angle::ReadPast::touched`]).
    touched: bool,
    /// Each touch read in a window that the walk refused, by its root's index,
    /// with that window ([`Self::take_back`]).
    touches: Vec<(usize, WalkWindow<T>)>,
}

/// A window of [`Walked`]: where its meetings lie, whose it is, and what its
/// walk left undecided off the record ([`crate::half_angle::UnsettledPiece`]).
pub(super) type WalkWindow<T> = ((T, T), WindowOf<T>, Left);

/// **Whose a walk's window is, with what refused it.**
#[derive(Clone, Copy, Debug)]
pub(super) enum WindowOf<T> {
    /// A stretch the walk could not read, on the method's fault.
    Stretch(MeetFault),
    /// One root's slack or bracket ([`crate::half_angle::Located`]), on the
    /// method's fault.
    Root(crate::half_angle::Located<T>, MeetFault),
    /// A span end's, on the reading of its own point in the band's gap of
    /// the surface.
    End(SpanEnd, Indeterminate),
}

impl<T> WindowOf<T> {
    /// What the window says of `door`: its end's, or the method's.
    fn why(&self, door: Door) -> CrossWhy {
        match *self {
            Self::Stretch(fault) | Self::Root(_, fault) => CrossWhy::Method { door, fault },
            Self::End(end, diag) => CrossWhy::End { door, end, diag },
        }
    }
}

/// **What the ring composite's refusal is to a reader of the table**: the
/// one home of the mapping.
///
/// - `EndInGap` is that end's, on its reading;
/// - `Escalated` is a band reading where the carrier comes within the band
///   of the surface: [`MeetFault::Touch`], a meeting in band, ranked by its
///   margin, which a finer tolerance can settle. It is no placement's
///   escalation about a root (which a reader may read off its window's
///   centre): the window is the whole span;
/// - `Unsettled` is the walk's limit or a reading it has no arm for (a
///   tangency, a crease, the floor, the budget): [`MeetFault::Unsettled`],
///   with no margin;
/// - `FaceDegenerate` is the face's own datum (a frame or a meter that does
///   not read): [`MeetFault::SurfaceUnread`], a limit, which a reader may
///   blame on the operand whose face it is;
/// - `Unread` is a composite the arm could not form (a weight not shown
///   positive, a carrier that does not cut to Bézier pieces, a degree that
///   takes its rows past the range): [`MeetFault::Unsupported`], a limit,
///   and no word against the face, nor against a carrier, which a sound
///   spline of a very high degree reaches;
/// - `Contradiction` is the walk contradicting itself:
///   [`MeetFault::Contradiction`], a kernel fault every reader fails loud on
///   (a classification invariant at the Boolean, a fault at the split).
impl<T> From<super::composite::CompositeRefusal> for WindowOf<T> {
    fn from(refusal: super::composite::CompositeRefusal) -> Self {
        use super::composite::CompositeRefusal as R;
        Self::Stretch(match refusal {
            R::EndInGap(end, diag) => return Self::End(end, diag),
            R::Escalated(diag) => MeetFault::Touch(diag),
            R::Unsettled(why) => MeetFault::Unsettled(why),
            R::FaceDegenerate(datum) => MeetFault::SurfaceUnread { datum },
            R::Unread(pose) => MeetFault::Unsupported { pose },
            R::Contradiction(readings) => MeetFault::Contradiction { readings },
        })
    }
}

/// A located root whose slack misses the span, with its window's fault and
/// what that window rests on, for [`place`] to read against the span's ends
/// ([`Walked::past_ends`]).
pub(super) type PastEnd<T> = (crate::half_angle::Located<T>, MeetFault, Left);

/// **A window beside what a refusal on it rests on**, off the record until
/// the refusal is made ([`Unrested`]). A reading that put its own undecided
/// readings on the record hands a window that holds none.
#[derive(Clone, Copy, Debug)]
pub(super) struct Standing<T: Real> {
    window: Undecided<T, CrossWhy>,
    left: Left,
}

impl<T: Real> Standing<T> {
    /// A refusal on the window, which rests on what it holds.
    fn rests(self) -> Undecided<T, CrossWhy> {
        self.left.rests();
        self.window
    }
}

impl<T: Real> From<Undecided<T, CrossWhy>> for Standing<T> {
    fn from(window: Undecided<T, CrossWhy>) -> Self {
        Self {
            window,
            left: Left::on_the_record(),
        }
    }
}

/// **A crossing refusal whose windows still hold what they rest on.** Three
/// doors open it: the refusal stands ([`Self::rests`]), a reader reads past its
/// windows ([`Self::past`]), or one reads each of them whole
/// ([`cross_read_of_windows`]). At the last two the reader says what came of the
/// windows, and that settles which of their readings stay. It is no [`geom_core::k_stats::OpenRuns`]: a window holds no
/// run but the one escalation that it would leave ([`Wanting`]),
/// and lets it go where a reader answers past it.
#[must_use = "a refusal's windows hold readings that are not on the record yet"]
pub(super) struct Unrested<T: Real> {
    found: Vec<Meeting<T>>,
    windows: Vec<Standing<T>>,
    beside_ends: Vec<BesideEnd<T>>,
    /// [`CrossRefusal::open_end`]. Its readings are on the record already,
    /// whichever door the refusal leaves by.
    open_end: bool,
}

impl<T: Real> Unrested<T> {
    /// A refusal over one window, whose readings are on the record.
    fn over(window: Undecided<T, CrossWhy>) -> Self {
        Self {
            found: Vec::new(),
            windows: vec![window.into()],
            beside_ends: Vec::new(),
            open_end: false,
        }
    }

    /// **The refusal stands**, and rests on what each window holds.
    pub(super) fn rests(self) -> CrossRefusal<T> {
        CrossRefusal {
            found: self.found,
            windows: self.windows.into_iter().map(Standing::rests).collect(),
            beside_ends: self.beside_ends,
            open_end: self.open_end,
        }
    }

    /// **The refusal, and what its brackets rest on beside it**, off the record
    /// ([`Left::bracketed`]): one reading for all of them ([`Wanting::then`]).
    /// Every other window rests on what it holds, ahead of it.
    fn beside_brackets(self) -> (CrossRefusal<T>, Wanting) {
        let mut held = Wanting::default();
        for w in &self.windows {
            match w.left.bracketed() {
                Ok(open) => held = held.then(open),
                Err(left) => left.rests(),
            }
        }
        let refusal = CrossRefusal {
            found: self.found,
            windows: self.windows.into_iter().map(|w| w.window).collect(),
            beside_ends: self.beside_ends,
            open_end: self.open_end,
        };
        (refusal, held)
    }

    /// **A reader that may answer past the windows**, from the meetings outside
    /// them and from where they lie. What its answer rests on is what it did
    /// with each ([`Past`]). Where it refuses, it rests on them all.
    ///
    /// # Errors
    ///
    /// `read`'s.
    pub(super) fn past<R, E>(
        self,
        read: impl FnOnce(Vec<Meeting<T>>, &[Seen<T>]) -> Result<Past<R, Seen<T>>, E>,
    ) -> Result<R, E> {
        let seen: Vec<_> = self.windows.into_iter().map(Seen).collect();
        match read(self.found, &seen) {
            Ok(Past::Short(answer)) => Ok(answer),
            Ok(Past::Over { answer, window, to }) => {
                window.0.left.stepped_over(to);
                Ok(answer)
            }
            Err(why) => {
                for Seen(standing) in seen {
                    standing.left.rests();
                }
                Err(why)
            }
        }
    }
}

/// **A refusal's window as a reader past it sees it** ([`Unrested::past`]): where
/// it lies and why, and what it holds out of reach. A reader makes none, so the
/// one that it says it stepped over is one that it was shown.
#[derive(Clone, Copy)]
pub(super) struct Seen<T: Real>(Standing<T>);

/// A stretch that a crossing reading could not read. `Infallible` is the one of a
/// reading that answered, which has none.
pub(super) trait Unread<T: Real>: Copy {
    /// Where it lies, and why.
    fn window(&self) -> &Undecided<T, CrossWhy>;
}

impl<T: Real> Unread<T> for Seen<T> {
    fn window(&self) -> &Undecided<T, CrossWhy> {
        &self.0.window
    }
}

impl<T: Real> Unread<T> for core::convert::Infallible {
    fn window(&self) -> &Undecided<T, CrossWhy> {
        match *self {}
    }
}

#[cfg(test)]
impl<T: Real> Unread<T> for Undecided<T, CrossWhy> {
    fn window(&self) -> &Undecided<T, CrossWhy> {
        self
    }
}

/// **An answer read past a refusal's windows** ([`Unrested::past`]), by what
/// the reader did with them.
pub(super) enum Past<R, W> {
    /// It stopped short of every window: their meetings are past what it read, at
    /// every member, and it rests on none.
    Short(R),
    /// It stepped over one, and stopped short of the others. A member may read
    /// its own first stretch inside it, so the answer rests on that window, but
    /// where the window keeps to the side answered ([`Left::stepped_over`]).
    Over {
        answer: R,
        /// The window.
        window: W,
        /// The side of the surface answered, `None` where it is no side.
        to: Option<Sign>,
    },
}

impl<T: Decide> Walked<T> {
    /// Closed-form roots, every one read.
    pub(super) const fn closed(roots: Vec<T>) -> Self {
        Self {
            roots,
            held: Vec::new(),
            windows: Vec::new(),
            touched: false,
            touches: Vec::new(),
        }
    }

    /// A window whose method put what it left undecided on the record.
    pub(super) fn push_window(&mut self, (window, of): ((T, T), WindowOf<T>)) {
        self.windows.push((window, of, Left::on_the_record()));
    }

    /// No root yet of a search: its roots are pushed each with its
    /// bracket ([`Self::propose`]).
    pub(super) const fn searched() -> Self {
        Self::closed(Vec::new())
    }

    /// The ring composite's root and the bracket it closed on.
    pub(super) fn propose(&mut self, t: T, bracket: super::composite::Bracket<T>) {
        self.roots.push(t);
        self.held.push(Held::Composite(bracket));
    }

    /// A touch read at `t` in the walk's refused `window`.
    pub(super) fn touch(
        &mut self,
        t: T,
        bracket: super::composite::Bracket<T>,
        window: WalkWindow<T>,
    ) {
        self.touches.push((self.roots.len(), window));
        self.propose(t, bracket);
    }

    /// Whether any of `roots`, by index, is a touch with a window to go back to.
    fn has_touch(&self, roots: &[usize]) -> bool {
        self.touches.iter().any(|(i, _)| roots.contains(i))
    }

    /// **Each touch of `roots` the window again that it was read in**, as the walk
    /// left it. Over a box a touch's place can reach further than the band, and so
    /// it can by rounding alone at a fine one, so that it is an end's at one
    /// member and not at another, and is then no one place. The window holds it wherever it is, and says more of it: that the
    /// curve keeps to one side there.
    fn take_back(&mut self, roots: &[usize]) {
        let (back, kept) = core::mem::take(&mut self.touches)
            .into_iter()
            .partition::<Vec<_>, _>(|(i, _)| roots.contains(i));
        self.touches = kept;
        for (i, window) in back.into_iter().rev() {
            self.roots.remove(i);
            self.held.remove(i);
            for (j, _) in &mut self.touches {
                *j -= usize::from(*j > i);
            }
            self.windows.push(window);
        }
    }

    /// **Each root's reach, as its door states it to the placement**
    /// ([`place`]), in the roots' order.
    ///
    /// - Closed forms state none: each is the model's own parameter, an
    ///   enclosure of every member's root at an enclosure scalar, and
    ///   there is no other candidate.
    /// - Every searched root states one ([`Held`]).
    pub(super) fn reaches(&self) -> Vec<Along<T>> {
        self.held.iter().map(Held::along).collect()
    }

    /// Nothing local: one window over the whole span `params`.
    pub(super) fn whole(params: (T, T), fault: MeetFault) -> Self {
        Self::windowed(params, WindowOf::Stretch(fault))
    }

    /// [`Self::whole`], the window being `of`'s.
    pub(super) fn windowed(params: (T, T), of: WindowOf<T>) -> Self {
        Self {
            roots: Vec::new(),
            held: Vec::new(),
            windows: vec![(super::ascending(params), of, Left::on_the_record())],
            touched: false,
            touches: Vec::new(),
        }
    }

    /// **A root core's answer**: its roots, a miss none, and a refusal one
    /// window over the whole span.
    ///
    /// # Errors
    ///
    /// A fault's readings.
    pub(super) fn of_core<const N: usize>(
        params: (T, T),
        found: Result<crate::roots::Roots<T, N, crate::roots::OnCarrier>, RootRefusal>,
    ) -> Result<Self, &'static str> {
        match found {
            Ok(found) => Ok(Self::closed(roots_of(found))),
            Err(RootRefusal::Fault(fault)) => Err(fault.readings()),
            Err(why) => Ok(Self::whole(params, why.into())),
        }
    }

    /// **One root on each of `stretches`**, placed on the surface's
    /// `residual` along the carrier ([`crate::half_angle::placed_between`]):
    /// each a start with the residual's sign there and an end past which
    /// it is the other, which the pose showed hold one root between them.
    /// Reported about `middle` on a carrier at most `speed_hi` fast. A
    /// root that does not read on the surface under `row` is a window over
    /// its bracket, or over its stretch where it has none.
    ///
    /// # Errors
    ///
    /// A fault's readings.
    pub(super) fn between<N: geom_core::decision::Names>(
        residual: &impl Fn(T) -> T,
        stretches: &[((T, geom_core::Sign), T)],
        about: (T, T),
        row: N,
        band: Band,
    ) -> Result<Self, &'static str> {
        let mut found = Self::searched();
        for &((from, start), to) in stretches {
            match crate::half_angle::placed_between(residual, ((from, start), to), about, row, band)
            {
                Ok(placed) => {
                    found.roots.push(placed.root);
                    found.held.push(Held::Bisected(placed.bracket));
                }
                Err(unplaced) => match unplaced.why {
                    RootRefusal::Fault(fault) => return Err(fault.readings()),
                    why => {
                        let fault = why.into();
                        found.push_window(
                            unplaced
                                .located
                                .map_or(((from, to), WindowOf::Stretch(fault)), |root| {
                                    (root.ends(), WindowOf::Root(root, fault))
                                }),
                        );
                    }
                },
            }
        }
        Ok(found)
    }

    /// **A walk read past its refusals** ([`crate::half_angle::ReadPast`]):
    /// its roots and its windows, a refusal of the turn one window over
    /// the whole span.
    ///
    /// # Errors
    ///
    /// A fault's readings, of the turn or of a piece.
    pub(super) fn of_walk(
        params: (T, T),
        found: Result<crate::half_angle::ReadPast<T>, RootRefusal>,
    ) -> Result<Self, &'static str> {
        match found {
            Ok(walk) => Ok(Self {
                touched: walk.touched,
                touches: Vec::new(),
                roots: walk.roots,
                held: walk.brackets.into_iter().map(Held::Bisected).collect(),
                windows: walk
                    .refused
                    .into_iter()
                    .map(|piece| match piece.why {
                        RootRefusal::Fault(fault) => Err(fault.readings()),
                        why => {
                            let (window, fault) = (piece.window, why.into());
                            let of = piece.located.map_or(WindowOf::Stretch(fault), |root| {
                                WindowOf::Root(root, fault)
                            });
                            Ok((window, of, piece.left()))
                        }
                    })
                    .collect::<Result<_, _>>()?,
            }),
            Err(RootRefusal::Fault(fault)) => Err(fault.readings()),
            Err(why) => Ok(Self::whole(params, why.into())),
        }
    }

    /// **The windows, each the band's escalation wider than where its
    /// meetings lie** ([`super::widened`]): a method's window
    /// holds its unread meetings and no more.
    fn widened(&self, span: &Span<'_, T>, band: Band) -> impl Iterator<Item = WalkWindow<T>> {
        self.windows
            .iter()
            .map(move |&(window, of, open)| (super::widened(span, window, band), of, open))
    }

    /// **The located roots whose slack misses the span**, taken out of
    /// the windows for [`place`] to read against the span's ends: a window
    /// past an end, which [`super::on_span`] holds to nothing, may hold a
    /// root a run on the surface joins to that end, the end's meeting. Every
    /// other window stays as the walk made it.
    fn past_ends(mut self, span: &Span<'_, T>, band: Band) -> (Self, Vec<PastEnd<T>>) {
        let mut past = Vec::new();
        self.windows.retain(|&(window, of, open)| match of {
            WindowOf::Root(root, fault)
                if super::on_span(span, super::widened(span, window, band), band).is_empty() =>
            {
                past.push((root, fault, open));
                false
            }
            _ => true,
        });
        (self, past)
    }

    /// The crossings among the roots, a touch being none.
    #[cfg(test)]
    pub(super) fn crossings(&self) -> Vec<T> {
        let touch = |i: usize| {
            matches!(
                self.held.get(i),
                Some(Held::Composite(super::composite::Bracket::Touch { .. }))
            )
        };
        let roots = self.roots.iter().enumerate();
        roots.filter(|&(i, _)| !touch(i)).map(|(_, &t)| t).collect()
    }

    /// Whether a touch's run meets the span.
    #[cfg(test)]
    pub(super) fn touches(&self, span: &Span<'_, T>, band: Band) -> bool {
        self.held.iter().any(|held| match held {
            &Held::Composite(super::composite::Bracket::Touch { run, .. }) => {
                !super::on_span(span, run, band).is_empty()
            }
            _ => false,
        })
    }

    /// **The windows that meet the span**, widened, each piece of each
    /// where it meets the span ([`super::on_span`]: W3, at every turn), in
    /// the method's order.
    #[cfg(test)]
    pub(super) fn on_span(&self, span: &Span<'_, T>, band: Band) -> Vec<WalkWindow<T>> {
        self.widened(span, band)
            .flat_map(|(window, of, open)| {
                super::on_span(span, window, band)
                    .into_iter()
                    .map(move |piece| (piece, of, open))
            })
            .collect()
    }
}

/// **What `cross` gives an end checked against what a reader's vertex
/// rows decide of that end's vertex** (C5's curve × face clause). What an
/// end owns is [`cross()`]'s answer, by the span's end rule; whether the
/// end's vertex lies on the surface is the vertex rows'. A reader that
/// holds both combines them here and decides neither by the other. The
/// check runs one way: a meeting `cross` gives an end (by its chord or its
/// run), or the span lying on the surface, stands on a vertex not decided
/// off it. The other way, an end on the surface or in the band's gap with
/// no meeting holding it, is `cross`'s own end pass (`owed_ends`),
/// which refuses it.
///
/// `off` is each end's vertex as the reader decided it, the start's first:
/// `true` where decided off the surface. Where `one_vertex`, both ends are
/// one vertex (a closed edge), and a meeting at either end is its. A
/// refusal's windows may hold an end's meeting, so of a refused answer
/// only the meetings found are read.
///
/// # Errors
///
/// Where a met end's vertex is decided off, the carrier's own end read
/// against the surface ([`super::carrier_distance::end_reading`]): read
/// neither way, that end's refusal ([`CrossWhy::End`]); decided either
/// way, [`MeetFault::Contradiction`]. On a surface with no
/// distance here (a spline, a spheroid, a spindle's sheet) the carrier's
/// end is unread and nothing is checked.
pub fn ends_agree<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    answer: &Result<Crossings<T>, CrossRefusal<T>>,
    (off, one_vertex): ([bool; 2], bool),
    band: Band,
) -> Result<(), CrossWhy> {
    let door = route(span.carrier().kind(), surface.kind()).door;
    let (meetings, lies) = match answer {
        Ok(found) => (&found.meetings[..], matches!(found.pose, Pose::Lies(_))),
        Err(refusal) => (&refusal.found[..], false),
    };
    let met = |end: SpanEnd| {
        lies || meetings
            .iter()
            .any(|m| m.on_span.end().is_some_and(|at| at == end || one_vertex))
    };
    for ((end, off), (t, _)) in [SpanEnd::Start, SpanEnd::Stop]
        .into_iter()
        .zip(off)
        .zip(span.ends())
    {
        if !off || !met(end) {
            continue;
        }
        match super::carrier_distance::end_reading(surface, span.carrier(), t, band) {
            RunReading::Unread => {}
            RunReading::EndInGap(diag) => return Err(CrossWhy::End { door, end, diag }),
            RunReading::Uncertified(diag) => {
                return Err(CrossWhy::unplaced(door, diag.map(RootGap::Root)));
            }
            RunReading::On | RunReading::Off => {
                return Err(CrossWhy::Method {
                    door,
                    fault: MeetFault::Contradiction {
                        readings: "a meeting the crossing reading gives an edge's end, and that \
                                   end's vertex decided off the surface",
                    },
                });
            }
        }
    }
    Ok(())
}

/// **The pose, then the door's one method** ([`super::cross()`]).
///
/// Every root is placed by the span's end rule ([`place`]): a root a run
/// decided on the surface joins to an end is that end's one meeting
/// ([`OnSpan::Joined`]) and no inside one, whatever its chord to the end,
/// so a crossing `50ε` into the span from an end `0.5ε` off the surface
/// is answered at the end, with its run. The run is read on the surface
/// and not on a face: what a face's reader owes it is [`OnSpan::Joined`]'s
/// to say.
///
/// # Errors
///
/// [`CrossRefusal`]: its windows, and the meetings outside them.
pub fn cross<T: crate::ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Crossings<T>, CrossRefusal<T>> {
    unrested(span, surface, band).map_err(Unrested::rests)
}

/// **[`cross`] for a reader that asks where on the surface the crossings lie**,
/// and not where on the span: `read`'s outcome, read off `cross`'s answer. Where
/// `of_whole_windows` says that the outcome is so of the whole of every window,
/// it rests on nothing that the search for a root's place in its bracket left
/// undecided ([`Left::bracketed`]). Any other outcome rests on that, ahead of
/// what `read` left ([`geom_core::k_stats::read_behind`]).
///
/// What the other windows rest on, a touch's or a stretch's cut short, goes on
/// the record before `read`, whatever comes of it.
pub fn cross_read_of_windows<T: crate::ScalarLanes, R>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
    read: impl FnOnce(Result<Crossings<T>, CrossRefusal<T>>) -> R,
    of_whole_windows: impl FnOnce(&R) -> bool,
) -> R {
    match unrested(span, surface, band) {
        Ok(found) => read(Ok(found)),
        Err(refusal) => {
            let (refusal, held) = refusal.beside_brackets();
            geom_core::k_stats::read_behind(
                held,
                || read(Err(refusal)),
                |outcome, _| !of_whole_windows(outcome),
            )
        }
    }
}

/// **[`cross`]'s answer, its refusal's windows still holding what they rest
/// on** ([`Unrested`]): for a reader that may answer past them.
///
/// # Errors
///
/// [`cross`]'s, unrested.
pub(super) fn unrested<T: crate::ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Crossings<T>, Unrested<T>> {
    use super::pose::Answers;
    let conic = span.carrier().conic().is_some();
    // Beside the answer, whether the walk read a point of the carrier on the
    // surface.
    let (answer, _) = super::pose::clear_first(
        span,
        surface,
        band,
        || {
            let apart = Crossings {
                pose: Pose::Apart,
                meetings: Vec::new(),
            };
            (Ok(apart), false)
        },
        || {
            let mut touched = false;
            let answer = super::pose::arm(span, surface, band)
                .map_err(|undecided| {
                    Unrested::over(Undecided {
                        window: undecided.window,
                        why: CrossWhy::Pose(undecided.why),
                    })
                })
                .and_then(|pose| {
                    let answer = met(span, surface, pose, &mut touched, band);
                    touched |= pose.meets(span);
                    answer
                });
            (answer, touched)
        },
        |(answer, touched)| {
            let found = match answer {
                Ok(found) => &found.meetings,
                Err(refusal) => &refusal.found,
            };
            match answer {
                _ if *touched || !found.is_empty() => Answers::Meets,
                Ok(found) if !conic || matches!(found.pose, Pose::Apart) => Answers::Nowhere,
                Ok(_) | Err(_) => Answers::Unsaid,
            }
        },
    );
    answer
}

/// **[`cross`]'s meetings under a decided `pose`**, by the door's one method.
/// `touched` is set where its walk read a point of the carrier on the surface.
///
/// # Errors
///
/// As [`cross`].
fn met<T: crate::ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    pose: Pose<T>,
    touched: &mut bool,
    band: Band,
) -> Result<Crossings<T>, Unrested<T>> {
    let door = route(span.carrier().kind(), surface.kind()).door;
    let params = span.params();
    // The end rule's run, read on this surface three ways on every door
    // ([`Span::place_root`]: a root whose place turns on a run neither
    // certified nor decided off escalates over it).
    let on = |run| super::carrier_distance::run_reading(surface, span.carrier(), run, band);
    let fault = |readings| Walked::whole(params, MeetFault::Contradiction { readings });
    let desync = || Walked::whole(params, MeetFault::Desync);
    let walked = match pose {
        Pose::Lies(_) | Pose::Apart => {
            return Ok(Crossings {
                pose,
                meetings: Vec::new(),
            });
        }
        Pose::Tangent(touch) => {
            let placed = place(span, &[touch.at], &[], &on, band);
            let past = placed.meetings.is_empty() && placed.refused.is_empty();
            let (meetings, mut windows) = placed.read(door, Some(touch), &[]);
            if past {
                // A touch past the span is not `Apart` only where its reach
                // at `Kε` covers part of the span (`pose`'s `reaches`,
                // decided definitely positive at some turn): that part is
                // the window ([`finish`] holds it to the span).
                windows.push(
                    Undecided {
                        window: touch.reach,
                        why: CrossWhy::Method {
                            door,
                            fault: MeetFault::Unsettled(Unsettled::Tangency),
                        },
                    }
                    .into(),
                );
            }
            let open_end = owed_ends(
                span,
                (surface, &on),
                door,
                &meetings,
                None,
                &mut windows,
                band,
            );
            return finish(span, pose, meetings, (windows, open_end), band);
        }
        Pose::Through(apex) => match door {
            Door::ConicQuadric => super::conic_quadric::through_the_apex(span, surface, apex, band)
                .unwrap_or_else(fault),
            // A line through the apex meets the cone there alone: its
            // residual is `A·(t − t_apex)²`. The pose names that meeting,
            // to a reader and to [`owed_ends`].
            Door::LineRoots => Walked::closed(Vec::new()),
            Door::PlaneCrossing
            | Door::ConicTorus
            | Door::SpiricPlane
            | Door::SplineComposite
            | Door::SplineFace
            | Door::Spiric
            | Door::Sheet
            | Door::EllipticCylinder
            | Door::Spheroid => desync(),
        },
        Pose::Isolated(form) => match door {
            Door::PlaneCrossing => plane_method(form.0).unwrap_or_else(desync),
            Door::LineRoots => match *span.carrier() {
                geom::Curve3::Line(line) => {
                    super::line_quadric::line_method(line, params, surface, form.0, band)
                        .unwrap_or_else(fault)
                }
                _ => desync(),
            },
            Door::ConicQuadric => {
                super::conic_quadric::conic_quadric_method(span, surface, form.0, band)
                    .unwrap_or_else(fault)
            }
            Door::ConicTorus => {
                super::circle_torus::torus_method(span, surface, form.0, band).unwrap_or_else(fault)
            }
            Door::SpiricPlane => match form.0 {
                Formed::SpiricPlane { line, across, sine } => {
                    super::spiric_plane::spiric_plane_method(span, (line, across, sine), band)
                        .unwrap_or_else(fault)
                }
                _ => desync(),
            },
            Door::SplineComposite => super::composite::method(span, surface, band),
            Door::SplineFace => return line_patch_method(span, surface, pose, &on, band),
            Door::Spiric | Door::Sheet | Door::EllipticCylinder | Door::Spheroid => desync(),
        },
    };
    *touched = walked.touched;
    let (mut walked, past) = walked.past_ends(span, band);
    let placed_on =
        |walked: &Walked<T>| place_past(span, (&walked.roots, &walked.reaches()), &past, &on, band);
    let mut placed = geom_core::k_stats::step(
        "the placement is read again with a touch's own window in its place",
        || placed_on(&walked),
        |placed| walked.has_touch(&placed.unplaced),
    );
    if walked.has_touch(&placed.unplaced) {
        walked.take_back(&placed.unplaced);
        placed = placed_on(&walked);
    }
    let windows = walked
        .widened(span, band)
        .map(|(window, of, left)| Standing {
            window: Undecided {
                window,
                why: of.why(door),
            },
            left,
        })
        .collect::<Vec<_>>();
    let beside = placed.beside_ends(door, &walked.held, windows.len());
    let (meetings, placed) = placed.read(door, None, &walked.held);
    let mut windows: Vec<_> = windows.into_iter().chain(placed).collect();
    let apex = match pose {
        Pose::Through(apex) => Some(apex),
        Pose::Lies(_) | Pose::Apart | Pose::Tangent(_) | Pose::Isolated(_) => None,
    };
    let open_end = owed_ends(
        span,
        (surface, &on),
        door,
        &meetings,
        apex,
        &mut windows,
        band,
    );
    finish_beside(span, pose, meetings, (windows, open_end), band)
        .map_err(|(refusal, sources)| carrying(refusal, &sources, beside))
}

/// **What each span end is owed** (C5: an end the band reads in its gap
/// owns no meeting; the end rule). Each end of the span that no window
/// holds is read against the surface once
/// ([`super::carrier_distance::end_reading`]):
/// - decided off: nothing is owed;
/// - in the band's gap, or decided on: a meeting holds it (one placed at
///   that end, by its chord or its run) or lies within the band's
///   escalation width of it (the curve-pair rule's ring,
///   `MeetRead::Same`: a meeting held at an end at that end's
///   point, so a closed edge's meeting at one end rings the other, and
///   any other at its root's);
/// - decided on, and neither: held too by a meeting whose root is joined
///   to both ends, which is neither end's (the end rule: a root linked
///   to both ends by runs on the surface belongs to neither). Such a root
///   is held at the other end or its run to it reads on, and its run to
///   this end reads on. An end in the gap is never held so: a run with a
///   point in the gap joins neither way;
/// - decided on, and joined by a run to `apex`, the pose's singular point
///   ([`Pose::Through`]), from its copy nearest that end: the span meets
///   the surface there, and the pose, not a meeting, says so. The run
///   to an end between the band's zero and its escalation from the apex is
///   not proved, so such an end is owed a meeting as any other is;
/// - otherwise the end is refused, a window of the escalation about it
///   (the whole span where it has none, [`super::escalation_reach`]):
///   where it is in the gap, as that end's, on its own reading
///   ([`CrossWhy::End`]), and where it is decided on, on the meter
///   `CrossRead::EndOwed` (a meeting owed the end that the door's method
///   did not place).
///
/// A meeting's run to an end is read from its copy nearest that end, so
/// on a closed carrier the run may cross the span's gap, past the seam.
/// The end rule says a root in the gap joined to both ends is each end's,
/// and a root inside the span joined to both is neither's; a root joined
/// to one end through the gap and to the other inside the span is not
/// ruled, and is held here as neither's. That is a choice that stands
/// until
/// `work/splice/a-closed-carriers-end-held-by-a-run-across-the-spans-gap-is-not-ruled.md`
/// is settled, and the answer it gives turns on which copy names the root.
///
/// An end a window holds is not read: the window already refuses there,
/// and a reader that sets it aside as off the face sets the end aside
/// with it. The other end is read on its own. A surface with no distance
/// here (a spline, a spheroid, a spindle's sheet) reads no end, and
/// nothing is owed.
///
/// Answers whether a ring that holds an end was left open
/// ([`CrossRefusal::open_end`]).
fn owed_ends<T: Decide>(
    span: &Span<'_, T>,
    (surface, on): (&geom::Surface<T>, &RunReader<'_, T>),
    door: Door,
    meetings: &[(Meeting<T>, T)],
    apex: Option<super::pose::Singular<T>>,
    windows: &mut Vec<Standing<T>>,
    band: Band,
) -> bool {
    let metered = super::escalation_reach(span, band).is_some();
    let speed = span.speed_inf().get();
    let ends: [(T, Point3<T>); 2] = {
        let mut ends = span.ends();
        let (Some(start), Some(stop)) = (ends.next(), ends.next()) else {
            return false;
        };
        [start, stop]
    };
    let index = |end: SpanEnd| usize::from(end == SpanEnd::Stop);
    let at = |end: SpanEnd| ends[index(end)];
    let pieces: Vec<(T, T)> = windows
        .iter()
        .flat_map(|w| super::on_span(span, w.window.window, band))
        .collect();
    // A window holds `t` where `t` stands past neither of its edges by
    // more than the band's zero (`WindowRead::Gap`). Where no gap meters
    // ([`super::escalation_reach`]) every window is the whole span, and
    // holds both ends.
    let within = |gap: T| {
        matches!(
            super::window_gap(gap, speed, band),
            Ok(Sign::Zero | Sign::Negative)
        )
    };
    let unwindowed = ends.map(|(t, _)| {
        !pieces
            .iter()
            .any(|&(lo, hi)| !metered || (within(lo - t) && within(t - hi)))
    });
    let period = span.carrier().period();
    // A meeting's run to the end at `t`, read on its copy nearest `t`.
    let run_on = |m: &Meeting<T>, t: T| {
        m.place.decide(|at, _| {
            let root = period.map_or(at, |p| p.near(at, t));
            on(Run { root, end: t }) == RunReading::On
        })
    };
    // A meeting held at an end stands at that end's point (its run
    // reaches it), and any other at its root's.
    let mut open_end = false;
    let mut rings = |m: &Meeting<T>, point: Point3<T>| {
        let read = match m.on_span.end() {
            Some(held_at) => crate::curve_pair::ringed_by([at(held_at).1], point, band),
            None => m
                .place
                .decide(|_, root| crate::curve_pair::ringed_by([root], point, band)),
        };
        open_end |= read == crate::curve_pair::Ringed::Open;
        read != crate::curve_pair::Ringed::Out
    };
    for (end, other) in [
        (SpanEnd::Start, SpanEnd::Stop),
        (SpanEnd::Stop, SpanEnd::Start),
    ] {
        if !unwindowed[index(end)] {
            continue;
        }
        let ((t, point), (t_other, _)) = (at(end), at(other));
        let reading = super::carrier_distance::end_reading(surface, span.carrier(), t, band);
        let decided_on = match reading {
            RunReading::Off | RunReading::Unread => continue,
            RunReading::On => true,
            RunReading::EndInGap(_) | RunReading::Uncertified(_) => false,
        };
        let from_apex = |at: T| {
            let root = period.map_or(at, |p| p.near(at, t));
            on(Run { root, end: t }) == RunReading::On
        };
        if apex.is_some_and(|apex| from_apex(apex.at)) {
            continue;
        }
        let mut held = |m: &Meeting<T>| m.on_span.end() == Some(end) || rings(m, point);
        let joined_to_both =
            |m: &Meeting<T>| (m.on_span.end() == Some(other) || run_on(m, t_other)) && run_on(m, t);
        if meetings
            .iter()
            .any(|(m, _)| held(m) || (decided_on && joined_to_both(m)))
        {
            continue;
        }
        let why = match reading {
            RunReading::EndInGap(diag) => CrossWhy::End { door, end, diag },
            RunReading::Uncertified(diag) => CrossWhy::unplaced(door, diag.map(RootGap::Root)),
            RunReading::On | RunReading::Off | RunReading::Unread => CrossWhy::Method {
                door,
                fault: MeetFault::Unsettled(Unsettled::Meter {
                    row: CrossRead::EndOwed.erased(),
                }),
            },
        };
        windows.push(
            Undecided {
                window: super::widened(span, (t, t), band),
                why,
            }
            .into(),
        );
    }
    open_end
}

/// A run's reading on the surface, as [`cross`] reads it.
type RunReader<'a, T> = dyn Fn(Run<T>) -> RunReading + 'a;

/// **The refusal with the span-end windows that carry their root**: each
/// of `beside` whose own window the refusal holds as the placement made
/// it (`sources`, [`finish_beside`]): held to the span in one piece,
/// neither widened over a meeting nor merged with another window, so it
/// holds that one root and nothing else.
fn carrying<T: Real>(
    mut refusal: Unrested<T>,
    sources: &[Option<usize>],
    beside: Vec<BesideEnd<T>>,
) -> Unrested<T> {
    refusal.beside_ends = beside
        .into_iter()
        .filter_map(|b| {
            let at = sources.iter().position(|s| *s == Some(b.source))?;
            Some(BesideEnd {
                window: refusal.windows[at].window.window,
                ..b
            })
        })
        .collect();
    refusal
}

/// **The spline face door's line method** ([`super::line_patch`]): the
/// crossings it holds, placed on the span as every door's roots are
/// (`on` the end rule's run, [`place`]), each with its cell's rectangle
/// and incidence; its unread stretches as windows.
fn line_patch_method<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    pose: Pose<T>,
    on: &dyn Fn(Run<T>) -> RunReading,
    band: Band,
) -> Result<Crossings<T>, Unrested<T>> {
    use super::line_patch::{PatchRefusal, read_on};
    let door = Door::SplineFace;
    let whole = |fault| {
        Unrested::over(Undecided {
            window: super::ascending(span.params()),
            why: CrossWhy::Method { door, fault },
        })
    };
    let &geom::Curve3::Line(line) = span.carrier() else {
        return Err(whole(MeetFault::Desync));
    };
    let (found, unread) = match read_on(&line, span.params(), surface, band) {
        Ok(found) => (found, Vec::new()),
        Err(PatchRefusal::Stretches { found, unread }) => (found, unread),
        Err(PatchRefusal::Whole(fault)) => return Err(whole(fault)),
    };
    let two = T::from_f64(2.0);
    let roots: Vec<T> = found
        .iter()
        .map(|c| {
            let (lo, hi) = c.advance.ends();
            (lo + hi) / two
        })
        .collect();
    let held: Vec<Held<T>> = found.iter().map(|c| Held::Advance(c.advance)).collect();
    let reaches: Vec<Along<T>> = held.iter().map(Held::along).collect();
    let charts: Vec<OnChart> = found
        .iter()
        .map(|c| OnChart {
            rect: c.rect,
            incidence: c.incidence,
        })
        .collect();
    let (meetings, placed) =
        place(span, &roots, &reaches, on, band).read_charted(door, None, &held, &charts);
    let windows = unread
        .into_iter()
        .map(|u| Undecided {
            window: u.window,
            why: CrossWhy::Method {
                door,
                fault: u.fault,
            },
        })
        .map(Standing::from)
        .chain(placed)
        .collect::<Vec<_>>();
    // No end is read here ([`owed_ends`]), so none is left open.
    finish(span, pose, meetings, (windows, false), band)
}

/// **The answer, or the refusal where any window stands** (W1, W3, W4):
/// each window held to the span where it meets it ([`super::on_span`],
/// at every turn); a found meeting the band cannot read outside a window
/// is taken into it, so no found meeting lies in one; then windows that
/// overlap or touch within the band are one ([`merged_tracked`]).
///
/// **A window off the span leaves nothing**: its meetings are the carrier's
/// and not the span's, at every member, since the gap that shows it off
/// (`WindowRead::Gap`) is read on the window that holds every member's. A
/// gap left undecided keeps the window, which then rests on that gap too.
/// Windows made one hold what each held.
///
/// The windows come with whether an end outside them was left open
/// ([`owed_ends`]), which the refusal says ([`CrossRefusal::open_end`]).
fn finish<T: Decide>(
    span: &Span<'_, T>,
    pose: Pose<T>,
    meetings: Vec<(Meeting<T>, T)>,
    windows: (Vec<Standing<T>>, bool),
    band: Band,
) -> Result<Crossings<T>, Unrested<T>> {
    finish_beside(span, pose, meetings, windows, band).map_err(|(refusal, _)| refusal)
}

/// A refusal beside each of its windows' sources ([`finish_beside`]).
type Tracked<T> = (Unrested<T>, Vec<Option<usize>>);

/// [`finish`], each window of the refusal beside the index of the window
/// handed in that it is, where it is that window as the reading made it:
/// held to the span in one piece, not widened over a meeting, not merged
/// with another. `None` for any other.
fn finish_beside<T: Decide>(
    span: &Span<'_, T>,
    pose: Pose<T>,
    meetings: Vec<(Meeting<T>, T)>,
    (windows, open_end): (Vec<impl Into<Standing<T>>>, bool),
    band: Band,
) -> Result<Crossings<T>, Tracked<T>> {
    let mut windows: Vec<(Standing<T>, Option<usize>)> = windows
        .into_iter()
        .enumerate()
        .flat_map(|(source, w)| {
            let Standing { window: w, left } = w.into();
            let pieces = super::on_span(span, w.window, band);
            let whole = (pieces.len() == 1).then_some(source);
            pieces.into_iter().map(move |window| {
                let window = Undecided { window, why: w.why };
                (Standing { window, left }, whole)
            })
        })
        .collect();
    if windows.is_empty() {
        return Ok(Crossings {
            pose,
            meetings: meetings.into_iter().map(|(meeting, _)| meeting).collect(),
        });
    }
    let Some(reach) = super::escalation_reach(span, band) else {
        // No gap along the span meters, so the windows are one, the whole
        // span, and no meeting stands outside it.
        let window = super::ascending(span.params());
        let why = windows
            .iter()
            .map(|(w, _)| w.window.why)
            .find(|why| why.fault().is_some())
            .unwrap_or(windows[0].0.window.why);
        // The one window over them all takes in whatever lies between them.
        let first = windows[0].0.left;
        let left = windows[1..]
            .iter()
            .fold(first, |left, (w, _)| left.then(w.left));
        let left = left.crossed();
        return Err((
            Unrested {
                found: Vec::new(),
                windows: vec![Standing {
                    window: Undecided { window, why },
                    left,
                }],
                beside_ends: Vec::new(),
                open_end,
            },
            vec![None],
        ));
    };
    let speed = span.speed_inf().get();
    let mut found = Vec::with_capacity(meetings.len());
    for (meeting, t) in meetings {
        match windows.iter().position(|(w, _)| {
            super::undecided_over(core::slice::from_ref(&w.window), (t, t), speed, band).is_some()
        }) {
            // Taken into the window as a window of its own escalation
            // about it (W2), held to the span.
            Some(k) => {
                let (w, source) = &mut windows[k];
                let (lo, hi) = w.window.window;
                let (t0, t1) = super::ascending(span.params());
                w.window.window = ((t - reach).max(t0).min(lo), (t + reach).min(t1).max(hi));
                w.left = w.left.crossed();
                *source = None;
            }
            None => found.push(meeting),
        }
    }
    let (windows, sources) = merged_tracked(span, windows, band).into_iter().unzip();
    Err((
        Unrested {
            found,
            windows,
            beside_ends: Vec::new(),
            open_end,
        },
        sources,
    ))
}

/// [`finish_beside`] where no end was left open, for the rows that read the
/// windows alone.
#[cfg(test)]
pub(super) fn finish_tracked<T: Decide>(
    span: &Span<'_, T>,
    pose: Pose<T>,
    meetings: Vec<(Meeting<T>, T)>,
    windows: Vec<impl Into<Standing<T>>>,
    band: Band,
) -> Result<Crossings<T>, Tracked<T>> {
    finish_beside(span, pose, meetings, (windows, false), band)
}

/// [`merged_tracked`] with no sources, for the rows that read the merge
/// alone.
#[cfg(test)]
pub(super) fn merged<T: Decide>(
    span: &Span<'_, T>,
    windows: Vec<Undecided<T, CrossWhy>>,
    band: Band,
) -> Vec<Undecided<T, CrossWhy>> {
    let standing = windows.into_iter().map(|w| (w.into(), None)).collect();
    merged_tracked(span, standing, band)
        .into_iter()
        .map(|(w, _)| w.window)
        .collect()
}

/// **W4**: windows that overlap, or stand apart by a gap that is not
/// definitely positive (`WindowRead::Gap`, at the span's least speed),
/// are one window over their hull, ascending. Its why is a fault's
/// ([`CrossWhy::fault`]) ahead of anything else, otherwise the earlier
/// window's (by its start, `WindowRead::Gap`; a level start keeps the
/// one read first).
///
/// Each window comes and goes beside its source index (the window handed
/// in it is), which a merge drops.
fn merged_tracked<T: Decide>(
    span: &Span<'_, T>,
    windows: Vec<(Standing<T>, Option<usize>)>,
    band: Band,
) -> Vec<(Standing<T>, Option<usize>)> {
    let speed = span.speed_inf().get();
    let positive = |gap: T| matches!(super::window_gap(gap, speed, band), Ok(Sign::Positive));
    let before =
        |a: &Undecided<T, CrossWhy>, b: &Undecided<T, CrossWhy>| positive(b.window.0 - a.window.1);
    let mut out: Vec<(Standing<T>, Option<usize>)> = Vec::with_capacity(windows.len());
    for (
        Standing {
            mut window,
            mut left,
        },
        mut source,
    ) in windows
    {
        while let Some(k) = out
            .iter()
            .position(|(o, _)| !before(&o.window, &window) && !before(&window, &o.window))
        {
            let (
                Standing {
                    window: held,
                    left: held_left,
                },
                _,
            ) = out.remove(k);
            left = held_left.then(left);
            let why = match (held.why.fault(), window.why.fault()) {
                (Some(_), _) => held.why,
                (None, Some(_)) => window.why,
                (None, None) if positive(held.window.0 - window.window.0) => window.why,
                (None, None) => held.why,
            };
            window = Undecided {
                window: (
                    held.window.0.min(window.window.0),
                    held.window.1.max(window.window.1),
                ),
                why,
            };
            source = None;
        }
        let at = out
            .iter()
            .position(|(o, _)| before(&window, &o.window))
            .unwrap_or(out.len());
        out.insert(at, (Standing { window, left }, source));
    }
    out
}

/// A root core's answer's roots: none for a miss. The pose has decided
/// `Lies`, so an `On` from a method is a contradiction the caller never
/// sees: the method reads no constant residual.
fn roots_of<T: Real, const N: usize>(
    found: crate::roots::Roots<T, N, crate::roots::OnCarrier>,
) -> Vec<T> {
    match found {
        crate::roots::Roots::Certified(found) => found.roots().to_vec(),
        crate::roots::Roots::Miss | crate::roots::Roots::On(_) => Vec::new(),
    }
}

/// **The plane arm's method**: the roots its pose computed in closed
/// form. `None` for a form of another arm.
fn plane_method<T: Decide>(form: Formed<T>) -> Option<Walked<T>> {
    match form {
        Formed::PlaneLine { root } => Some(Walked::closed(vec![root])),
        Formed::PlaneConic { roots } => Some(Walked::closed(roots.to_vec())),
        _ => None,
    }
}

/// **Why the placement could not read a root** ([`Placed`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum PlaceWhy<T> {
    /// A root's chord to an end in the band's gap, with no run decided on
    /// the surface joining it to that end (the end rule,
    /// [`Span::place_root`]), and the reading the refusal quotes: the
    /// chord's, or the end's own where that binds.
    End(RootGap),
    /// A searched root whose place against an end, or against another
    /// root, is not the same at every candidate within its reach
    /// ([`Along`]).
    Reach,
    /// Two roots within the band of each other by their chord: one
    /// meeting the band cannot part, at the first's parameter, a window
    /// over both.
    Together(T),
    /// Two roots' chord, or their order, in the band's gap.
    Apart(Indeterminate),
    /// Readings that contradict: a kernel fault.
    Contradiction(&'static str),
    /// A located root past the span whose three readings by the end rule
    /// do not agree ([`place_past`]): the walk's own fault on its slack.
    Located(MeetFault),
    /// A root whose place turns on a run to an end that is neither
    /// certified on the surface nor decided off it
    /// ([`RunReading::Uncertified`], [`RunReading::EndInGap`],
    /// [`place_by_runs`]): the run's reading in the band's gap, or, with
    /// none, its certificate's budget spent.
    /// The window reaches from the root over the run (its parameters,
    /// ascending whichever side of its end the root lies on, on the copy
    /// of the turn the root was read on) to that end; over every such run
    /// where there are two.
    Unjoined(Option<RootGap>, (T, T)),
}

/// Two roots apart past the band by their chord read level along the span.
const ORDER_CONTRADICTS: &str =
    "two roots apart past the band by their chord read level along the span";

/// A root placed on the span ([`place`]): the parameter and point it is
/// ordered by (an end's, for a joined end), where it sits, its index
/// among the roots placed, and the parameter its place is at (the root's
/// own).
type Item<T> = (T, OnSpan<<T as Real>::Value>, Point3<T>, usize, T);

/// Why a root placed past the span leaves nothing on the record: a member
/// may find one there where the box refuses a window off the span.
const PAST_THE_SPAN: &str = "a root past the span is the carrier's and not the span's";

/// An end's run while the roots are placed ([`place`]): the first root
/// it joins and its parameter, the hull of every joined root's parameter,
/// and whether it joins several.
type JoinedRun<T> = ((usize, T), (T, T), bool);

/// [`Placed::read`]'s answer: each meeting with its parameter, and the
/// windows.
type Read<T> = (Vec<(Meeting<T>, T)>, Vec<Standing<T>>);

/// **The roots placed on the span** ([`place`]): the meetings, ascending,
/// and the roots it could not place, each with its window.
pub(super) struct Placed<T: Real> {
    pub(super) meetings: Vec<(T, OnSpan<T::Value>)>,
    /// Each with what its window holds: a located root's what its walk left,
    /// and any other's on the record.
    pub(super) refused: Vec<((T, T), PlaceWhy<T>, Left)>,
    /// Each meeting's root, by its index among the roots placed, and the
    /// parameter and point its place is at.
    roots: Vec<(usize, T, Point3<T>)>,
    /// Each end-rule refusal's root ([`PlaceWhy::End`]): the refusal's
    /// index in [`Self::refused`], the root's index among the roots
    /// placed, and its parameter and point.
    end_roots: Vec<(usize, usize, T, Point3<T>)>,
    /// The roots that the end rule placed nowhere, by their index among the
    /// roots placed.
    unplaced: Vec<usize>,
    /// Each located root [`place_past`] read as an end's meeting, by its
    /// index among the roots placed: its holder ([`Held::Located`]).
    located: Vec<(usize, crate::half_angle::Located<T>)>,
}

impl<T: Decide> Placed<T> {
    /// **The end-rule windows over one searched root each**, before
    /// [`Self::read`] takes the windows: each window with the proposal
    /// of the root it holds, where `held` (by the root's index) says a
    /// search found it. A closed form's root carries nothing.
    /// `first` is the index the first of [`Self::refused`]'s windows
    /// takes among the windows handed [`finish`].
    fn beside_ends(&self, door: Door, held: &[Held<T>], first: usize) -> Vec<BesideEnd<T>> {
        self.end_roots
            .iter()
            .filter_map(|&(k, root, t, point)| {
                held.get(root).map(|&held| BesideEnd {
                    window: self.refused[k].0,
                    source: first + k,
                    proposal: Proposal {
                        t,
                        held,
                        point,
                        door,
                        rect: None,
                    },
                })
            })
            .collect()
    }

    /// The meetings, each a crossing or the pose's touch with its
    /// parameter, and the windows, each the method's. `held` is what
    /// holds each root where a search found the roots (by the root's
    /// index among the roots placed), and empty where they are closed
    /// forms.
    fn read(self, door: Door, touch: Option<Touch<T>>, held: &[Held<T>]) -> Read<T> {
        self.read_charted(door, touch, held, &[])
    }

    /// [`Self::read`], each meeting held where `charts` (each root's,
    /// by its index among the roots placed) says a spline chart holds it.
    fn read_charted(
        self,
        door: Door,
        touch: Option<Touch<T>>,
        held: &[Held<T>],
        charts: &[OnChart],
    ) -> Read<T> {
        let kind = touch.map_or(MeetingKind::Cross, |t| MeetingKind::Touch { arc: t.arc });
        let meetings = self
            .meetings
            .into_iter()
            .zip(self.roots)
            .map(|((t, on_span), (root, at, point))| {
                let chart = charts.get(root).copied();
                let joined = self.located.iter().find(|&&(i, _)| i == root);
                let kind = match held.get(root) {
                    Some(Held::Composite(
                        super::composite::Bracket::Touch { run, .. }
                        | super::composite::Bracket::End {
                            run, touch: true, ..
                        },
                    )) => MeetingKind::Touch { arc: *run },
                    _ => kind,
                };
                let place = match held
                    .get(root)
                    .copied()
                    .or(joined.map(|&(_, l)| Held::Located(l)))
                {
                    Some(held) => Place::Proposed(Proposal {
                        t: at,
                        held,
                        point,
                        door,
                        rect: chart.map(|c| c.rect),
                    }),
                    None => Place::Solved { t: at, point },
                };
                (
                    Meeting {
                        place,
                        on_span,
                        kind,
                        chart,
                    },
                    t,
                )
            })
            .collect();
        let windows = self
            .refused
            .into_iter()
            .map(|(window, why, left)| Standing {
                left,
                window: Undecided {
                    window,
                    why: {
                        let method = |fault| CrossWhy::Method { door, fault };
                        match why {
                            PlaceWhy::End(gap) => CrossWhy::unplaced(door, Some(gap)),
                            PlaceWhy::Unjoined(gap, _) => CrossWhy::unplaced(door, gap),
                            PlaceWhy::Located(fault) => method(fault),
                            PlaceWhy::Reach => method(MeetFault::Unsettled(Unsettled::Reach)),
                            PlaceWhy::Apart(diag) => method(MeetFault::Touch(diag)),
                            PlaceWhy::Together(_) => {
                                method(MeetFault::Unsettled(Unsettled::Tangency))
                            }
                            PlaceWhy::Contradiction(readings) => {
                                method(MeetFault::Contradiction { readings })
                            }
                        }
                    },
                },
            })
            .collect();
        (meetings, windows)
    }
}

/// **The roots placed on the span** (`curve_face_cross_*`): each root
/// read against the span's ends by the span's end rule
/// ([`Span::place_root`], `on` the reader's certificate that a run of the
/// carrier is everywhere decided on the surface the roots are of): inside,
/// at an end by its chord, an end's by its run, past (no meeting), or a
/// chord in the band's gap of an end no run joins it to (a window of the
/// escalation band about it, at the span's least speed). A root inside
/// the span is named within half a turn of its middle on a periodic
/// carrier, its one copy there; a joined end's extent is the run the end
/// rule certified, named on the run's copy ([`EndRun`](crate::curve_pair::EndRun)), and a refused
/// root's window is named on the turn from the start, as the end rule
/// names it. The roots a run joins to one end, and any root its chord
/// puts at that end, are that end's one meeting ([`OnSpan::Joined`]); a
/// root inside the span a run joins to both ends is no end's over the
/// other, and reads by its chords, and one in a closed span's gap so
/// joined is each end's. The meetings
/// are then ordered
/// ascending, each pair decided apart by its chord
/// (`CrossRead::Apart`) and ordered by its parameters
/// (`CrossRead::Order`, at the carrier's greatest speed, a chord
/// being at most its arc): two within the band of each other are a
/// window over both, neither kept: the found meetings sit outside every
/// window.
///
/// **A searched root is placed for every candidate within its reach**
/// (`reaches`, each root's by its index; empty for closed forms, which
/// are the model's own parameters). The end rule's answer at the
/// proposed candidate stands only where it is every candidate's
/// ([`every_end`], [`every_candidates`]), and two roots are apart, or one, only where
/// every pair of their candidates is ([`Along::decide_every`]); a reading that
/// is not is a window ([`PlaceWhy::Reach`]).
pub(super) fn place<T: Decide>(
    span: &Span<'_, T>,
    roots: &[T],
    reaches: &[Along<T>],
    on: &dyn Fn(Run<T>) -> RunReading,
    band: Band,
) -> Placed<T> {
    place_past(span, (roots, reaches), &[], on, band)
}

/// **[`place`], and the located roots whose slack misses the span**
/// (`past`, [`Walked::past_ends`]), each indexed after `roots`.
///
/// A located root is read by the end rule at its root and at both ends of
/// its slack ([`crate::half_angle::Located`]), each named about the span's
/// middle as a root is:
///
/// - joined, all three, to the same end or ends: the root is that end's
///   meeting, its slack its reach ([`Held::Located`]). The runs from both
///   ends of the slack are certified, so every candidate is joined; the
///   certificate from the proposed parameter alone, which a joined root
///   of another door rests on, is
///   `work/splice/a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus.md`'s;
/// - past, all three: no meeting of the span's, as for any root past it;
/// - otherwise (some reading joined and another not, past and joined to
///   different ends, or one at an end by its chord or undecided): the
///   slack, reaching along the carrier to each end some reading joined it
///   to, or where none did to the start ahead of it and the stop behind
///   it, refused on the walk's own fault ([`PlaceWhy::Located`]). A
///   refusal reaching an end a run joins another root to is dropped: that
///   end's meeting stands whatever else is there (the end rule).
pub(super) fn place_past<T: Decide>(
    span: &Span<'_, T>,
    (roots, reaches): (&[T], &[Along<T>]),
    past: &[PastEnd<T>],
    on: &dyn Fn(Run<T>) -> RunReading,
    band: Band,
) -> Placed<T> {
    let carrier = span.carrier();
    let (t0, t1) = span.params();
    let mid = geom::mid_param(t0, t1);
    let period = carrier.period();
    let widened = |window: (T, T)| super::widened(span, window, band);
    let mut inside: Vec<Item<T>> = Vec::new();
    let mut refused = Vec::new();
    let on_the_record = Left::on_the_record();
    let mut end_roots = Vec::new();
    let mut unplaced = Vec::new();
    // Each end's run: the first root it joins, the hull of every joined
    // root's parameter, and that root's parameter while it is the only
    // one.
    let mut joined: [Option<JoinedRun<T>>; 2] = [None, None];
    // A candidate's parameter on the copy of the root's naming `at`.
    let on_copy = |x: T, at: T| period.map_or(x, |p| p.near(x, at));
    let read = |x: T| span.place_root(on_copy(x, mid), |_, run| on(run), band);
    let mut located = Vec::new();
    // Each located root's refusal, by the end it reaches.
    let mut beside: Vec<(SpanEnd, (T, T), MeetFault, Left)> = Vec::new();
    let found = roots.iter().map(|&root| (root, None));
    let past_ends = past
        .iter()
        .map(|&(l, fault, open)| (l.root(), Some((l, fault, open))));
    for (index, (root, past_end)) in found.chain(past_ends).enumerate() {
        let t = on_copy(root, mid);
        let stated = match past_end {
            Some((l, ..)) => Some(Along::whole(Some(l.length()), l.ends())),
            None => reaches.get(index).copied(),
        };
        let placed = match past_end {
            Some((l, fault, open)) => {
                let (lo, hi) = l.ends();
                let readings = geom_core::k_stats::step(
                    PAST_THE_SPAN,
                    || [root, lo, hi].map(&read),
                    |places| places.iter().all(|at| matches!(at, Ok(RootPlace::Past))),
                );
                match located_place(span, readings, (lo, hi)) {
                    Ok(at) => {
                        if matches!(at, RootPlace::Joined(_)) {
                            located.push((index, l));
                        }
                        Ok(at)
                    }
                    Err(windows) => {
                        // Named on the turn from the start, each moved whole.
                        let a = span.on_turn(t);
                        for (end, (lo, hi)) in windows {
                            let by = on_copy(lo, a) - lo;
                            beside.push((end, widened((lo + by, hi + by)), fault, open));
                        }
                        continue;
                    }
                }
            }
            None => geom_core::k_stats::step(
                PAST_THE_SPAN,
                || {
                    place_by_runs(span, t, on, band).and_then(|at| match stated {
                        Some(along) => every_end(at, along, &read)
                            .map_or_else(|| every_candidates(span, (t, at), along, band), Ok),
                        None => Ok(at),
                    })
                },
                |at| matches!(at, Ok(RootPlace::Past)),
            ),
        };
        // The parameters every candidate of the root lies in.
        let (lo, hi) = stated.map_or((t, t), Along::over);
        match placed {
            Ok(RootPlace::Inside) => inside.push((t, OnSpan::Inside, carrier.eval(t), index, t)),
            Ok(RootPlace::End(end)) => {
                // Ordered at its end: on a whole turn the root's own copy may
                // stand beside the other, which is the same point.
                let at = match end {
                    SpanEnd::Start => t0,
                    SpanEnd::Stop => t1,
                };
                inside.push((on_copy(t, at), OnSpan::End(end), carrier.eval(t), index, t));
            }
            Ok(RootPlace::Joined(joins)) => {
                for (end, run) in joins.ends() {
                    // The run reaches as far as any candidate's does, each
                    // named on the run's own copy.
                    let (lo, hi) = (on_copy(lo, run.at), on_copy(hi, run.at));
                    let (lo, hi) = (lo.min(run.run.0), hi.max(run.run.1));
                    let slot = &mut joined[usize::from(end == SpanEnd::Stop)];
                    *slot = Some(
                        slot.map_or(((index, run.at), (lo, hi), false), |(first, (l, h), _)| {
                            (first, (l.min(lo), h.max(hi)), true)
                        }),
                    );
                }
            }
            Ok(RootPlace::Past) => {}
            Err(why) => {
                if matches!(why, PlaceWhy::End(_)) {
                    end_roots.push((refused.len(), index, t, carrier.eval(t)));
                }
                unplaced.push(index);
                // Named on the turn from the start, as the end rule reads it;
                // an unjoined root's window reaches over its run to the end.
                let a = span.on_turn(t);
                let (lo, hi) = (on_copy(lo, a), on_copy(hi, a));
                let (lo, hi) = match why {
                    PlaceWhy::Unjoined(_, (r0, r1)) => {
                        // Ascending by `Unjoined`'s contract.
                        let by = on_copy(r0, a) - r0;
                        (lo.min(r0 + by), hi.max(r1 + by))
                    }
                    _ => (lo, hi),
                };
                refused.push((widened((lo, hi)), why, on_the_record));
            }
        }
    }
    // An end its run joins a root to holds one meeting, at the end's own
    // parameter and point, and it is the end's by that run whatever else
    // stands there: a root its chord put at the same end is within the
    // band of the end's point, a point of the run, and is the same
    // meeting, so the run is never dropped for it.
    // An end a run joins a root to holds its meeting whatever else stands
    // there: a located root's refusal reaching that end is not owed, and what
    // its walk left undecided goes with it. That was how near the root lies to
    // where it was read, and the end's run is on the surface at every member.
    let held = joined.map(|run| run.is_some());
    refused.extend(
        beside
            .into_iter()
            .filter(|&(end, ..)| !held[usize::from(end == SpanEnd::Stop)])
            .map(|(_, window, fault, left)| (window, PlaceWhy::Located(fault), left)),
    );
    for ((end, (at, point)), run) in [SpanEnd::Start, SpanEnd::Stop]
        .into_iter()
        .zip(span.ends())
        .zip(joined)
    {
        let Some(((index, root), (lo, hi), several)) = run else {
            continue;
        };
        // A root its chord put at this end is one more root of the run.
        let held = inside.len();
        inside.retain(|m| !matches!(m.1, OnSpan::End(held) if held == end));
        let several = several || inside.len() != held;
        let run = (lo.min(at).without_tangent(), hi.max(at).without_tangent());
        inside.push((at, OnSpan::Joined { end, run, several }, point, index, root));
    }
    // A meeting's reach for a reading between two: a joined end is read
    // at the end's own point, the model's.
    let stated = |m: &Item<T>| match m.1 {
        OnSpan::Joined { .. } => None,
        OnSpan::Inside | OnSpan::End(_) => reaches.get(m.3).copied(),
    };
    // Insertion by decided order: a pair the band cannot part is a
    // window over both.
    let mut ordered: Vec<Item<T>> = Vec::with_capacity(inside.len());
    'next: for item in inside {
        let mut at = ordered.len();
        while at > 0 {
            let before = &ordered[at - 1];
            let window = (before.0.min(item.0), before.0.max(item.0));
            // A pair the band cannot part is one window over both, and
            // neither is a found meeting: found meetings sit outside every
            // window.
            let chord = item.2 - before.2;
            let apart = match (stated(&item), stated(before)) {
                (None, None) => {
                    decide(CrossRead::Apart, Margin::norm3(chord), band).map(|sign| match sign {
                        Sign::Zero => EveryCandidate::Within,
                        Sign::Positive | Sign::Negative => EveryCandidate::Apart,
                    })
                }
                (Some(a), Some(b)) => a.with(b).decide_every(CrossRead::Apart, chord, band),
                (Some(along), None) | (None, Some(along)) => {
                    along.decide_every(CrossRead::Apart, chord, band)
                }
            };
            match apart {
                Ok(EveryCandidate::Within) => {
                    refused.push((window, PlaceWhy::Together(before.0), on_the_record));
                    ordered.remove(at - 1);
                    continue 'next;
                }
                Ok(EveryCandidate::Apart) => {}
                // Apart at some candidates and one at others.
                Ok(EveryCandidate::Neither) => {
                    refused.push((window, PlaceWhy::Reach, on_the_record));
                    ordered.remove(at - 1);
                    continue 'next;
                }
                Err(diag) => {
                    refused.push((window, PlaceWhy::Apart(diag.erased()), on_the_record));
                    ordered.remove(at - 1);
                    continue 'next;
                }
            }
            match decide(
                CrossRead::Order,
                Margin::metered_sup(item.0 - before.0, span.speed_sup()),
                band,
            ) {
                Ok(Sign::Positive) => break,
                Ok(Sign::Negative) => at -= 1,
                // Apart past the band by their chord, which is at most
                // their arc: level along the span is a contradiction.
                Ok(Sign::Zero) => {
                    refused.push((
                        window,
                        PlaceWhy::Contradiction(ORDER_CONTRADICTS),
                        on_the_record,
                    ));
                    ordered.remove(at - 1);
                    continue 'next;
                }
                Err(diag) => {
                    refused.push((window, PlaceWhy::Apart(diag.erased()), on_the_record));
                    ordered.remove(at - 1);
                    continue 'next;
                }
            }
        }
        ordered.insert(at, item);
    }
    let roots = ordered
        .iter()
        .map(|m| {
            let point = match m.1 {
                // A joined end is ordered at the end; its place is its root's.
                OnSpan::Joined { .. } => carrier.eval(m.4),
                OnSpan::Inside | OnSpan::End(_) => m.2,
            };
            (m.3, m.4, point)
        })
        .collect();
    Placed {
        meetings: ordered.into_iter().map(|m| (m.0, m.1)).collect(),
        refused,
        roots,
        end_roots,
        unplaced,
        located,
    }
}

/// A refusal's stretch of a located root, by the end it reaches.
type EndWindow<T> = (SpanEnd, (T, T));

/// **A root's place by the end rule** ([`Span::place_root`]), its runs
/// read three ways by `on`: a root whose place turns on a run neither
/// certified nor decided off is refused over the run
/// ([`PlaceWhy::Unjoined`]). C5's end rule owes an end a meeting or a
/// refusal, never a meeting dropped for a certificate that ran out.
pub(super) fn place_by_runs<T: Decide>(
    span: &Span<'_, T>,
    t: T,
    on: &dyn Fn(Run<T>) -> RunReading,
    band: Band,
) -> Result<RootPlace<T>, PlaceWhy<T>> {
    span.place_root(t, |_, run| on(run), band)
        .map_err(|why| match why {
            RootUnplaced::Band(gap) => PlaceWhy::End(gap),
            RootUnplaced::Run(gap, run) => PlaceWhy::Unjoined(gap, run),
        })
}

/// **A located root's place from its three readings** ([`place_past`]):
/// the root's, and its slack's two ends' (`lo`, `hi`). The place where all
/// three are joined to the same ends, or all three are past; otherwise
/// the stretches the refusal stands on, each the slack reaching to an end
/// and named by it: to the start's copy ahead of the slack, and back to
/// the stop's behind it, since a slack past a closed carrier's span stands
/// in its gap.
fn located_place<T: Decide>(
    span: &Span<'_, T>,
    readings: [Result<RootPlace<T>, RootUnplaced<T>>; 3],
    (lo, hi): (T, T),
) -> Result<RootPlace<T>, Vec<EndWindow<T>>> {
    let ends = |at: &Result<RootPlace<T>, RootUnplaced<T>>| match at {
        Ok(RootPlace::Joined(joins)) => joins.ends().map(|(end, _)| end).collect(),
        _ => Vec::new(),
    };
    match readings {
        [
            Ok(at @ RootPlace::Joined(_)),
            a @ Ok(RootPlace::Joined(_)),
            b @ Ok(RootPlace::Joined(_)),
        ] if ends(&Ok(at)) == ends(&a) && ends(&a) == ends(&b) => {
            return Ok(at);
        }
        [
            Ok(RootPlace::Past),
            Ok(RootPlace::Past),
            Ok(RootPlace::Past),
        ] => {
            return Ok(RootPlace::Past);
        }
        _ => {}
    }
    // Each end a reading joined the slack to, or both where none did.
    let mut reached: Vec<SpanEnd> = readings.iter().flat_map(ends).collect();
    if reached.is_empty() {
        reached = vec![SpanEnd::Start, SpanEnd::Stop];
    }
    let (t0, t1) = span.params();
    let period = span.carrier().period();
    let mut windows = Vec::new();
    // The slack stands in the span's gap on a closed carrier: the start's
    // copy ahead of it, the stop's behind it. An open carrier's slack (no
    // door locates one there) reaches the end as their hull. The start's
    // copy is at or past the slack's top; over a box that does not tell the
    // two apart its enclosure can end short of it, so the window holds both.
    if reached.contains(&SpanEnd::Start) {
        windows.push((
            SpanEnd::Start,
            period.map_or((lo.min(t0), hi.max(t0)), |p| {
                (lo, p.at_or_above(t0, hi).max(hi))
            }),
        ));
    }
    if reached.contains(&SpanEnd::Stop) {
        windows.push((
            SpanEnd::Stop,
            period.map_or((lo.min(t1), hi.max(t1)), |p| {
                (p.at_or_above(t1, lo - p.length()), hi)
            }),
        ));
    }
    Err(windows)
}

/// **Whether a searched root at `t` is apart from both the span's ends at
/// every candidate** (`along`, its reach): its point's chord to each end
/// decided past the band by more than the reach
/// ([`Along::decide_every`]). A candidate reaches an end, or passes it,
/// only along the carrier through that end's point, so a root this
/// clears stands where the proposed one does, inside or past, at every
/// candidate. The one reading of it, [`place`]'s.
///
/// # Errors
///
/// A chord's reading in the band's gap.
fn clear_of_ends<T: Decide>(
    span: &Span<'_, T>,
    t: T,
    along: Along<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    let point = span.carrier().eval(t);
    let read = |end: Option<(T, Point3<T>)>| match end {
        Some((_, p)) => along.decide_every(CrossRead::EndReach, point - p, band),
        // An endless span has no end to stand at.
        None => Ok(EveryCandidate::Apart),
    };
    let mut ends = span.ends();
    let (start, stop) = (
        read(ends.next()).map_err(geom_core::decision::Escalation::erased)?,
        read(ends.next()).map_err(geom_core::decision::Escalation::erased)?,
    );
    Ok(start == EveryCandidate::Apart && stop == EveryCandidate::Apart)
}

/// **The end rule's answer `at` for a searched root at `t`, where it is
/// every candidate's** (`along`, the root's reach; [`place`]).
///
/// - **Inside, or past**: every candidate is, where the root's point is
///   apart from both ends by more than its reach ([`clear_of_ends`]).
/// - **An end's by its chord**: where every candidate's chord to the end
///   is within the band's zero, the reach added to the proposed one's.
/// - **An end's by its run**: the run the rule itself read.
///
/// # Errors
///
/// [`PlaceWhy::Reach`] where the answer is not every candidate's, and
/// [`PlaceWhy::End`] where a chord's reading is in the band's gap.
fn every_candidates<T: Decide>(
    span: &Span<'_, T>,
    (t, at): (T, RootPlace<T>),
    along: Along<T>,
    band: Band,
) -> Result<RootPlace<T>, PlaceWhy<T>> {
    match at {
        RootPlace::Inside | RootPlace::Past => {
            if clear_of_ends(span, t, along, band)
                .map_err(|diag| PlaceWhy::End(RootGap::Root(diag)))?
            {
                Ok(at)
            } else {
                Err(PlaceWhy::Reach)
            }
        }
        RootPlace::End(end) => {
            let mut ends = span.ends();
            let (start, stop) = (ends.next(), ends.next());
            let held = match end {
                SpanEnd::Start => start,
                SpanEnd::Stop => stop,
            };
            // An endless span has no end to stand at.
            let Some((_, p)) = held else {
                return Err(PlaceWhy::Reach);
            };
            let chord = span.carrier().eval(t) - p;
            match along
                .decide_every(CrossRead::EndReach, chord, band)
                .map_err(|e| PlaceWhy::End(RootGap::Root(e.erased())))?
            {
                EveryCandidate::Within => Ok(at),
                EveryCandidate::Apart | EveryCandidate::Neither => Err(PlaceWhy::Reach),
            }
        }
        RootPlace::Joined(_) => Ok(at),
    }
}

/// **The end that every candidate of a root is at, by its chord or its run**,
/// where the candidates stand further along than the band: `read` places each end
/// of the reach `along`, and both are at the end `at` that the proposed one's
/// chord puts it at. A touch has such a reach, over a box or by rounding alone at
/// a fine band: what is within the zero there is a stretch, longer than the band.
fn every_end<T: Decide>(
    at: RootPlace<T>,
    along: Along<T>,
    read: &impl Fn(T) -> Result<RootPlace<T>, RootUnplaced<T>>,
) -> Option<RootPlace<T>> {
    let RootPlace::End(end) = at else {
        return None;
    };
    geom_core::k_stats::step(
        "the root is at the end by its chord or its run, whichever places each end of its reach",
        || {
            let (lo, hi) = along.over();
            let both = [read(lo).ok()?, read(hi).ok()?];
            let at_end = |at: &RootPlace<T>| match at {
                RootPlace::End(held) => *held == end,
                RootPlace::Joined(joins) => joins.ends().all(|(held, _)| held == end),
                RootPlace::Inside | RootPlace::Past => false,
            };
            let by_run = |at: &RootPlace<T>| matches!(at, RootPlace::Joined(_));
            (both.iter().all(at_end)).then(|| both.into_iter().find(by_run).unwrap_or(at))
        },
        |_| true,
    )
}

/// **A carried root is joined to its own window by index**
/// ([`Placed::beside_ends`] against [`finish_beside`]): the walk's own
/// windows come first among the windows handed in, so the end window's
/// index is past them; and a window that the span splits in two (a
/// periodic carrier's window across its seam) is no window the
/// placement made whole, and carries nothing.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod beside_end_index_rows {
    use super::{
        BesideEnd, Door, Held, Left, PlaceWhy, Placed, Pose, Standing, Undecided, carrying,
        finish_tracked,
    };
    use crate::curve_face::CrossWhy;
    use crate::curve_pair::{MeetFault, RootGap, Span};
    use crate::roots::Unsettled;
    use geom::Curve3;
    use geom_core::{Band, Point3, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    fn window(lo: f64, hi: f64) -> Undecided<f64, CrossWhy> {
        Undecided {
            window: (lo, hi),
            why: CrossWhy::Method {
                door: Door::SplineComposite,
                fault: MeetFault::Unsettled(Unsettled::Reach),
            },
        }
    }

    /// The end-rule refusal over the root at `t`, its window `(lo, hi)`.
    fn placed(line: &Curve3<f64>, t: f64, (lo, hi): (f64, f64)) -> Placed<f64> {
        let diag = geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            geom_core::Margin::of(5e-9),
            band(),
        )
        .map_err(geom_core::Escalation::erased)
        .unwrap_err();
        Placed {
            meetings: Vec::new(),
            refused: vec![(
                (lo, hi),
                PlaceWhy::End(RootGap::Root(diag)),
                Left::on_the_record(),
            )],
            roots: Vec::new(),
            end_roots: vec![(0, 0, t, line.eval(t))],
            unplaced: Vec::new(),
            located: Vec::new(),
        }
    }

    fn held(t: f64) -> Vec<Held<f64>> {
        vec![Held::Composite(super::super::composite::Bracket::stated(
            t,
            t.next_up(),
            1.0,
        ))]
    }

    /// The walk left two windows of its own; the end window is the third
    /// handed in, and the carried root is joined to it, not to the walk's
    /// first.
    ///
    /// Mutant: `first` taken as zero (the root is carried on the walk's
    /// own window).
    #[test]
    fn a_carried_root_is_joined_past_the_walks_own_windows() {
        let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let span = Span::new(&line, (0.0, 1.0));
        let walk = vec![window(0.1, 0.2), window(0.4, 0.5)];
        let placed = placed(&line, 0.95, (0.9, 1.0));
        let beside = placed.beside_ends(Door::SplineComposite, &held(0.95), walk.len());
        let (meetings, ends) = placed.read(Door::SplineComposite, None, &held(0.95));
        let Err((refusal, sources)) = finish_tracked(
            &span,
            Pose::Apart,
            meetings,
            walk.into_iter()
                .map(Standing::from)
                .chain(ends)
                .collect::<Vec<_>>(),
            band(),
        ) else {
            panic!("three windows refuse");
        };
        let refusal = carrying(refusal, &sources, beside).rests();
        let [carried]: [BesideEnd<f64>; 1] = refusal.beside_ends.try_into().unwrap();
        assert_eq!(
            carried.window(),
            (0.9, 1.0),
            "the root is carried on its own end window"
        );
    }

    /// A circle's span short of the whole turn by a hundredth: a window
    /// across the seam is two pieces on the span, so it is no window the
    /// placement made whole and its root is not carried.
    ///
    /// Mutant: a split window keeps its source.
    #[test]
    fn a_window_the_span_splits_carries_nothing() {
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let turn = core::f64::consts::TAU;
        let span = Span::new(&circle, (0.0, turn - 0.01));
        let across = (-0.05, 0.05);
        assert_eq!(
            crate::curve_face::on_span(&span, across, band()).len(),
            2,
            "the window across the seam is two pieces on the span"
        );
        let placed = placed(&circle, 0.0, across);
        let beside = placed.beside_ends(Door::SplineComposite, &held(0.0), 0);
        let (meetings, ends) = placed.read(Door::SplineComposite, None, &held(0.0));
        let Err((refusal, sources)) = finish_tracked(&span, Pose::Apart, meetings, ends, band())
        else {
            panic!("the window refuses");
        };
        assert!(
            sources.iter().all(Option::is_none),
            "no piece is the window whole: {sources:?}"
        );
        let refusal = carrying(refusal, &sources, beside).rests();
        assert!(refusal.beside_ends.is_empty(), "nothing is carried");
    }
}

/// **What a window rests on reaches the refusal whatever the window goes
/// through** ([`Standing`]): made one with another, spread over a span that no
/// gap meters, or a located root's at an end.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod standing_rows {
    use super::{
        Door, Left, Meeting, MeetingKind, OnSpan, Past, Place, PlaceWhy, Pose, Standing, Undecided,
        finish_tracked, place_past,
    };
    use crate::curve_face::CrossWhy;
    use crate::curve_face::carrier_distance::RunReading;
    use crate::curve_pair::{MeetFault, Span};
    use crate::roots::Unsettled;
    use geom::Curve3;
    use geom_core::k_stats::{Bracket, Wanting, decide};
    use geom_core::{Band, Margin, Point3, Sign, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// A window left with one reading in the band's gap.
    fn left_open() -> Left {
        let ((), open) = Wanting::reading("a row's reading in the gap", || {
            let row = geom_core::test_support::StandIn::Reading;
            assert!(decide(row, Margin::of(5e-9), band()).is_err());
        });
        Left::open(open)
    }

    fn window(over: (f64, f64), left: Left) -> Standing<f64> {
        Standing {
            window: Undecided {
                window: over,
                why: CrossWhy::Method {
                    door: Door::ConicQuadric,
                    fault: MeetFault::Unsettled(Unsettled::Tangency),
                },
            },
            left,
        }
    }

    /// How many windows a refusal on `windows` has, and how many readings it
    /// leaves open.
    fn refused(span: &Span<'_, f64>, windows: Vec<Standing<f64>>) -> (usize, usize) {
        let Err((refusal, _)) = finish_tracked(span, Pose::Apart, vec![], windows, band()) else {
            panic!("a window on the span refuses");
        };
        let log = Bracket::open();
        let windows = refusal.rests().windows.len();
        (windows, log.finish().escalations.len())
    }

    /// Red where windows made one keep what one of them held alone.
    #[test]
    fn windows_made_one_rest_on_what_each_held() {
        let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let span = Span::new(&line, (0.0, 1.0));
        let none = Left::on_the_record();
        for held in [[left_open(), none], [none, left_open()]] {
            let windows = vec![window((0.2, 0.5), held[0]), window((0.4, 0.7), held[1])];
            assert_eq!(refused(&span, windows), (1, 1));
        }
        let apart = vec![
            window((0.2, 0.3), left_open()),
            window((0.6, 0.7), left_open()),
        ];
        assert_eq!(refused(&span, apart), (2, 2));
    }

    /// A window stepped over to a side leaves nothing where all that it is made
    /// of keeps to that side. Red where the side of one part, or of a window that
    /// took a crossing in, is taken for the whole's.
    #[test]
    fn a_window_keeps_to_a_side_only_where_all_of_it_does() {
        let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let span = Span::new(&line, (0.0, 1.0));
        let (above, below) = (Sign::Positive, Sign::Negative);
        let keeps = |side| left_open().keeping(side);
        let crossing = (
            Meeting {
                place: Place::Solved {
                    t: 0.45,
                    point: line.eval(0.45),
                },
                on_span: OnSpan::Inside,
                kind: MeetingKind::Cross,
                chart: None,
            },
            0.45,
        );
        for (first, second, meetings, open) in [
            (keeps(above), keeps(above), vec![], 0),
            (keeps(below), keeps(below), vec![], 1),
            (keeps(above), keeps(below), vec![], 1),
            (keeps(below), keeps(above), vec![], 1),
            (keeps(above), left_open(), vec![], 1),
            (left_open(), keeps(above), vec![], 1),
            (keeps(above), keeps(above), vec![crossing], 1),
        ] {
            let windows = vec![window((0.2, 0.5), first), window((0.4, 0.7), second)];
            let Err((refusal, _)) = finish_tracked(&span, Pose::Apart, meetings, windows, band())
            else {
                panic!("a window on the span refuses");
            };
            let log = Bracket::open();
            let stepped: Result<(), ()> = refusal.past(|_, windows| {
                assert_eq!(windows.len(), 1);
                Ok(Past::Over {
                    answer: (),
                    window: windows[0],
                    to: Some(above),
                })
            });
            assert_eq!(stepped, Ok(()));
            let left = log.finish().escalations.len();
            assert_eq!(left, open, "{first:?} and {second:?}");
        }
    }

    /// The half of a hairpin past its turn, which no gap meters: every window is
    /// the whole span. Red where the one window drops what each held, and where it
    /// keeps to the side that each part kept to.
    #[test]
    fn the_whole_spans_window_rests_on_what_each_held() {
        use geom_core::spline::{KnotVector, Knots};
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = [[-0.27, 0.0, 0.09], [0.63, 5e-4, -0.21], [-1.47, 1e-3, 0.49]];
        let net = geom::NurbsCurve3::new(
            Knots::from(knots),
            net.map(|[x, y, z]| Point3::new(x, y, z)).to_vec(),
            vec![1.0; 3],
        );
        let c = Curve3::Nurbs(std::sync::Arc::new(net.unwrap()));
        let span = Span::new(&c, (0.3, 1.0));
        assert!(crate::curve_face::escalation_reach(&span, band()).is_none());
        let none = Left::on_the_record();
        for held in [[left_open(), none], [none, left_open()]] {
            let windows = vec![window((0.4, 0.5), held[0]), window((0.8, 0.9), held[1])];
            assert_eq!(refused(&span, windows), (1, 1));
        }
        // What lies between them is in the one window too, and no part showed
        // that it keeps to their side.
        let above = left_open().keeping(Sign::Positive);
        let windows = vec![window((0.4, 0.5), above), window((0.8, 0.9), above)];
        let Err((refusal, _)) = finish_tracked(&span, Pose::Apart, vec![], windows, band()) else {
            panic!("a window on the span refuses");
        };
        let log = Bracket::open();
        let stepped: Result<(), ()> = refusal.past(|_, windows| {
            Ok(Past::Over {
                answer: (),
                window: windows[0],
                to: Some(Sign::Positive),
            })
        });
        assert_eq!(stepped, Ok(()));
        assert_eq!(log.finish().escalations.len(), 1);
    }

    /// A root located past the stop whose slack reaches back to it: its place
    /// turns on where in the slack it stands. Red where the window at the stop
    /// is handed on with nothing of what the walk held.
    #[test]
    fn a_located_roots_window_at_an_end_keeps_what_its_walk_held() {
        let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let span = Span::new(&line, (0.0, 1.0));
        let located = crate::half_angle::Located::stated(1.1, 0.1);
        let fault = MeetFault::Unsettled(Unsettled::Tangency);
        let past = [(located, fault, left_open())];
        let placed = place_past(&span, (&[], &[]), &past, &|_| RunReading::Off, band());
        assert!(!placed.refused.is_empty(), "the root's place is not read");
        for (window, why, left) in placed.refused {
            assert!(matches!(why, PlaceWhy::Located(_)), "{window:?}: {why:?}");
            assert!(left.undecided().is_some(), "{window:?}");
        }
    }
}

/// **What each span end is owed, arm by arm** ([`owed_ends`]), at
/// `ε = 1e-12`, `K = 10`: stated meetings and a stated run reader against
/// the plane `z = 0`, the ends read by their true heights. Each row is red
/// where its arm is lost or widened.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod owed_ends_rows {
    use super::{Door, Meeting, MeetingKind, OnSpan, Place, Standing, Undecided, owed_ends};
    use crate::curve_face::CrossWhy;
    use crate::curve_face::carrier_distance::{Run, RunReading};
    use crate::curve_pair::{MeetFault, Span, SpanEnd};
    use crate::roots::Unsettled;
    use geom::{Curve3, Surface};
    use geom_core::{Band, Point3, UnitVec3, Vec3};

    const E: f64 = 1e-12;

    fn band() -> Band {
        Band::new(E, 10.0 * E).unwrap()
    }

    fn plane() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    /// The line through the origin rising at `slope` along `x`.
    fn rising(slope: f64) -> Curve3<f64> {
        let cos = (1.0 - slope * slope).sqrt();
        Curve3::line(
            Point3::origin(),
            UnitVec3::along(Vec3::new(cos, 0.0, slope)),
        )
    }

    fn meeting(c: &Curve3<f64>, t: f64, on_span: OnSpan<f64>) -> (Meeting<f64>, f64) {
        let place = Place::Solved {
            t,
            point: c.eval(t),
        };
        let kind = MeetingKind::Cross;
        (
            Meeting {
                place,
                on_span,
                kind,
                chart: None,
            },
            t,
        )
    }

    /// The span ends of `span` that `owed_ends` refuses, with each one's
    /// why, given `meetings` and the run reader `on`.
    fn refused(
        c: &Curve3<f64>,
        span: (f64, f64),
        meetings: &[(Meeting<f64>, f64)],
        on: &dyn Fn(Run<f64>) -> RunReading,
    ) -> Vec<(SpanEnd, CrossWhy)> {
        refused_beside(c, span, meetings, on, &[])
    }

    /// [`refused`] where the method left a tangency window over each of
    /// `beside`.
    fn refused_beside(
        c: &Curve3<f64>,
        span: (f64, f64),
        meetings: &[(Meeting<f64>, f64)],
        on: &dyn Fn(Run<f64>) -> RunReading,
        beside: &[(f64, f64)],
    ) -> Vec<(SpanEnd, CrossWhy)> {
        let span_ = Span::new(c, span);
        let mut windows: Vec<Standing<f64>> = beside
            .iter()
            .map(|&window| {
                Standing::from(Undecided {
                    window,
                    why: CrossWhy::Method {
                        door: Door::PlaneCrossing,
                        fault: MeetFault::Unsettled(Unsettled::Tangency),
                    },
                })
            })
            .collect();
        owed_ends(
            &span_,
            (&plane(), on),
            Door::PlaneCrossing,
            meetings,
            None,
            &mut windows,
            band(),
        );
        windows[beside.len()..]
            .iter()
            .map(|standing| {
                let w = &standing.window;
                // Each window is the escalation about its end.
                let about = geom::mid_param(w.window.0, w.window.1);
                let end = if (about - span.0).abs() < (about - span.1).abs() {
                    SpanEnd::Start
                } else {
                    SpanEnd::Stop
                };
                (end, w.why)
            })
            .collect()
    }

    /// A reader that reads every run longer than `reach` off, and the
    /// rest on.
    fn within(reach: f64) -> impl Fn(Run<f64>) -> RunReading {
        move |run: Run<f64>| {
            if (run.root - run.end).abs() <= reach {
                RunReading::On
            } else {
                RunReading::Off
            }
        }
    }

    fn owed(why: CrossWhy) -> bool {
        matches!(
            why,
            CrossWhy::Method { fault: MeetFault::Unsettled(Unsettled::Meter { row }), .. }
                if row == super::CrossRead::EndOwed.erased()
        )
    }

    /// The refusal of the end `at` in the gap, naming that end.
    fn in_gap(at: SpanEnd, why: CrossWhy) -> bool {
        matches!(why, CrossWhy::End { end, diag, .. }
            if end == at && diag.predicate == crate::curve_face::carrier_distance::EndRunRead::At.erased())
    }

    /// **An end owed on a span with no least speed is owed the whole
    /// span**, and any window there holds both ends: the half of a hairpin
    /// past its turn, which starts on the plane. Red where the escalation
    /// is taken to parameters over the net's floor, which is negative and
    /// gives a window of no parameter.
    #[test]
    fn an_end_owed_with_no_least_speed_is_owed_the_whole_span() {
        use geom_core::spline::{KnotVector, Knots};
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = [[-0.27, 0.0, 0.09], [0.63, 5e-4, -0.21], [-1.47, 1e-3, 0.49]];
        let net = geom::NurbsCurve3::new(
            Knots::from(knots),
            net.map(|[x, y, z]| Point3::new(x, y, z)).to_vec(),
            vec![1.0; 3],
        );
        let c = Curve3::Nurbs(std::sync::Arc::new(net.unwrap()));
        let span = Span::new(&c, (0.3, 1.0));
        assert!(span.speed_inf().get() < 0.0);
        let off = |_: Run<f64>| RunReading::Off;
        let mut windows = Vec::new();
        let pass = |windows: &mut Vec<Standing<f64>>| {
            let on = (&plane(), &off as &dyn Fn(Run<f64>) -> RunReading);
            let _ = owed_ends(&span, on, Door::PlaneCrossing, &[], None, windows, band());
        };
        pass(&mut windows);
        assert!(
            matches!(&windows[..], [w] if w.window.window == (0.3, 1.0)),
            "{windows:?}"
        );
        pass(&mut windows);
        assert_eq!(windows.len(), 1, "the window holds both ends: {windows:?}");
    }

    /// **A gap end within `Kε` of the other end's meeting is held by its
    /// ring**: the start on the plane holds a meeting, the stop `2ε` up,
    /// `6.7ε` of line from it. Red where the other end's ring is lost.
    #[test]
    fn a_gap_end_ringed_by_the_other_ends_meeting_is_held() {
        let c = rising(0.3);
        let span = (0.0, 2.0 * E / 0.3);
        let got = refused(
            &c,
            span,
            &[meeting(&c, 0.0, OnSpan::End(SpanEnd::Start))],
            &within(0.0),
        );
        assert!(got.is_empty(), "the stop held by the start's ring: {got:?}");
    }

    /// **A gap end within `Kε` of an inside meeting is held by its
    /// ring**: the start decided off, the stop `2ε` up and `6.7ε` of line
    /// from a crossing inside, no run on. Red where the inside meeting's
    /// ring is lost.
    #[test]
    fn a_gap_end_ringed_by_an_inside_meeting_is_held() {
        let c = rising(0.3);
        let span = (-1e-9, 2.0 * E / 0.3);
        let got = refused(&c, span, &[meeting(&c, 0.0, OnSpan::Inside)], &within(0.0));
        assert!(got.is_empty(), "the stop held by the inside ring: {got:?}");
    }

    /// **An end that a found meeting may or may not hold is told beside the
    /// windows.** A line crosses the plane inside its span, and its stop is off
    /// the plane in the band's gap, `1.2·Kε` from that crossing. At a point the
    /// stop is owed a window of its own, and nothing is left open of it; at
    /// `0.8·Kε` the crossing holds it, decided, and nothing is left open. Where
    /// the line stands in a box along itself, how far apart the two are is left
    /// open at `1.2·Kε`: the crossing holds the stop, no window is made for it, and the
    /// answer says that it was left open. Red where it does not say so, or where
    /// a decided distance is told as open.
    #[test]
    fn an_end_whose_ring_is_open_is_told_beside_the_windows() {
        use geom_core::{Decide, Interval};
        fn read<T: Decide>(x: T, stop: f64) -> (usize, bool, usize) {
            let k = T::from_f64;
            let origin = Point3::new(x, T::zero(), T::zero());
            let dir = UnitVec3::along(Vec3::new(k(0.8), T::zero(), k(0.6)));
            let line = Curve3::line(origin, dir);
            let plane = Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            };
            let span = Span::new(&line, (k(-1.0), k(stop)));
            let crossing = Meeting {
                place: Place::Solved {
                    t: T::zero(),
                    point: line.eval(T::zero()),
                },
                on_span: OnSpan::Inside,
                kind: MeetingKind::Cross,
                chart: None,
            };
            let why = CrossWhy::Method {
                door: Door::PlaneCrossing,
                fault: MeetFault::Unsettled(Unsettled::Tangency),
            };
            let window = (k(-0.6), k(-0.5));
            let mut windows = vec![Standing::from(Undecided { window, why })];
            let on = |_: Run<T>| RunReading::Off;
            let bracket = geom_core::k_stats::Bracket::open();
            let open = owed_ends(
                &span,
                (&plane, &on),
                Door::PlaneCrossing,
                &[(crossing, T::zero())],
                None,
                &mut windows,
                band(),
            );
            let rings = bracket.finish().escalations;
            let ring = |e: &&geom_core::k_stats::Escalation| {
                e.predicate() == crate::curve_pair::MeetRead::Same.erased()
            };
            (windows.len(), open, rings.iter().filter(ring).count())
        }
        let (past, within) = (12.0 * E, 8.0 * E);
        for x in [-2.0 * E, 0.0, 2.0 * E] {
            let got = read(x, past);
            assert_eq!(got, (2, false, 0), "a window at the stop, {x:e} along");
            let (windows, open, _) = read(x, within);
            assert_eq!((windows, open), (1, false), "held, {x:e} along");
        }
        let over = Interval::from_bounds(-2.0 * E, 2.0 * E);
        assert_eq!(read(over, past), (1, true, 1), "held, and left open");
    }

    /// **An end decided on, past every ring, is held by a meeting whose
    /// root is joined to both ends** (the end rule: neither end's). At
    /// slope 0.01 both ends `0.3ε` off, `3Kε` apart: the start's meeting
    /// whose run to the stop is on holds the stop; so does an inside
    /// meeting joined to both. Red where the joined hold is lost.
    #[test]
    fn an_end_on_is_held_by_a_meeting_joined_to_both_ends() {
        let c = rising(0.01);
        let start = meeting(&c, 0.0, OnSpan::End(SpanEnd::Start));
        let got = refused(&c, (0.0, 0.3 * E / 0.01), &[start], &within(1.0));
        assert!(
            got.is_empty(),
            "the start's meeting holds the stop: {got:?}"
        );
        let span = (-0.3 * E / 0.01, 0.3 * E / 0.01);
        let inside = meeting(&c, 0.0, OnSpan::Inside);
        let got = refused(&c, span, &[inside], &within(1.0));
        assert!(got.is_empty(), "the inside meeting holds both: {got:?}");
    }

    /// **A meeting held at the other end is joined to it, whatever its
    /// run there reads**: the start on the plane, the stop `20ε` up and
    /// decided off, `2000ε` of line between, a meeting held at the stop
    /// whose run to the start reads on and whose run to the stop reads
    /// neither way. It is joined to both ends, so it holds the start (the
    /// end rule: neither end's). Red where the hold asks the other end's
    /// run of a meeting already held there.
    #[test]
    fn a_meeting_held_at_the_other_end_is_joined_to_it() {
        let c = rising(0.01);
        let span = (0.0, 20.0 * E / 0.01);
        let stop = meeting(&c, span.1, OnSpan::End(SpanEnd::Stop));
        let to_the_start = |run: Run<f64>| {
            if run.end == 0.0 {
                RunReading::On
            } else {
                RunReading::Uncertified(None)
            }
        };
        let got = refused(&c, span, &[stop], &to_the_start);
        assert!(
            got.is_empty(),
            "the start held by the stop's meeting: {got:?}"
        );
    }

    /// **A meeting joined to one end only holds neither end's
    /// neighbour**: the inside meeting's run to the start is on and to the
    /// stop off, so it is the start's by the end rule, not neither's; both
    /// ends, decided on and past every ring, are refused as owed. Red
    /// where one run on excuses an end.
    #[test]
    fn a_meeting_joined_to_one_end_holds_no_end_by_its_runs() {
        let c = rising(0.01);
        let span = (-0.3 * E / 0.01, 0.3 * E / 0.01);
        let to_the_start = |run: Run<f64>| {
            if run.end < 0.0 {
                RunReading::On
            } else {
                RunReading::Off
            }
        };
        let got = refused(&c, span, &[meeting(&c, 0.0, OnSpan::Inside)], &to_the_start);
        assert!(
            matches!(got.as_slice(), [(SpanEnd::Start, a), (SpanEnd::Stop, b)] if owed(*a) && owed(*b)),
            "both ends owed: {got:?}"
        );
    }

    /// **An end in the gap is never held by a run**: the stop `3ε` up,
    /// `3Kε` of line from the start's meeting, every run read on. Red
    /// where the joined hold reaches a gap end.
    #[test]
    fn a_gap_end_is_held_by_no_run() {
        let c = rising(0.1);
        let span = (0.0, 3.0 * E / 0.1);
        let start = meeting(&c, 0.0, OnSpan::End(SpanEnd::Start));
        let got = refused(&c, span, &[start], &within(1.0));
        assert!(
            matches!(got.as_slice(), [(SpanEnd::Stop, why)] if in_gap(SpanEnd::Stop, *why)),
            "the stop escalated on its own reading: {got:?}"
        );
    }

    /// **Each end no window holds is read on its own**: the stop `3ε`
    /// up, `3Kε` of line from a tangency window over the start, no
    /// meeting. The window refuses the start; the stop, which it does not
    /// hold, is refused on its own reading. With the window over the
    /// stop, nothing more is owed there. Red where a window anywhere on
    /// the span stops the pass.
    #[test]
    fn an_end_no_window_holds_is_read_beside_a_window_at_the_other() {
        let c = rising(0.1);
        let span = (0.0, 3.0 * E / 0.1);
        // The windows' edges stand `1.5Kε` inside the end they hold.
        let reach = 15.0 * E;
        let got = refused_beside(&c, span, &[], &within(0.0), &[(-reach, reach)]);
        assert!(
            matches!(got.as_slice(), [(SpanEnd::Stop, why)] if in_gap(SpanEnd::Stop, *why)),
            "the stop escalated on its own reading: {got:?}"
        );
        let got = refused_beside(
            &c,
            span,
            &[],
            &within(0.0),
            &[(span.1 - reach, span.1 + reach)],
        );
        assert!(
            matches!(got.as_slice(), [(SpanEnd::Start, f)] if owed(*f)),
            "the start, decided on, owed; the stop under its window: {got:?}"
        );
    }

    /// **A closed carrier's end is held for now by a run read from the
    /// meeting's copy nearest it, across the span's gap**: a unit circle
    /// in the plane, its span a turn short by `3Kε`, the start's meeting
    /// named at the start. Its run to the stop is `3Kε` back across the
    /// seam, on, and holds the stop; read from the copy as named it is a
    /// whole turn, off. The end rule does not rule a root joined to one
    /// end across the gap and to the other inside the span; this pins the
    /// choice `owed_ends` makes until
    /// `work/splice/a-closed-carriers-end-held-by-a-run-across-the-spans-gap-is-not-ruled.md`
    /// is settled. Red where the run is read from the meeting's own copy.
    #[test]
    fn a_closed_carriers_end_is_held_across_the_gap_until_ruled() {
        let c = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ));
        let span = (0.5, 0.5 + core::f64::consts::TAU - 30.0 * E);
        let start = meeting(&c, 0.5, OnSpan::End(SpanEnd::Start));
        let got = refused(&c, span, &[start], &within(1e-9));
        assert!(got.is_empty(), "the stop held across the seam: {got:?}");
    }
}
