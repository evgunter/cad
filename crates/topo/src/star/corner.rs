//! **Whether a direction lies inside a corner**: the one reading of a
//! direction out of a vertex against a face's corner there, taken by the
//! cut's fate (`boolean::fate`), its overlap's half-turns, the split's
//! cone corners, tier 3's pinch corners and the census's corners alike
//! ([`corner_holds`]).

use geom_brep::EdgeReach;
use geom_brep::sector_shape::CornerArm;
use geom_core::{Band, Decide, Indeterminate, Real, Sign, UnitVec3, Vec3};

use crate::rows::WedgeNames;

use super::Departure;

/// **A direction leaving a vertex, as a corner reads it**: an edge's
/// ([`Self::of_departure`]), a piece of an edge's or a secant's, its
/// reach `R` known; or, as a [`Aim`], one with no edge behind it (a
/// sector's divider), whose reach is `None`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Leaving<T: Real, R = EdgeReach<T>> {
    /// The unit direction: the edge's tangent, or its secant.
    pub dir: UnitVec3<T>,
    /// How far the edge reaches from the vertex.
    pub reach: R,
    /// The edge's curvature vector where `dir` is its tangent: a line's
    /// zero, a circle's or an ellipse's. `None` for a secant, for a
    /// spiric or a spline edge, whose bend carries no bound
    /// ([`geom_brep::BendBounds::Unbounded`]), and for a direction with
    /// no edge behind it. What tells a direction apart from a bound it
    /// leaves along at first order ([`corner_holds`]).
    pub bend: Option<Vec3<T>>,
}

/// A direction read against a corner ([`corner_holds`]): an edge's
/// [`Leaving`], or one with no edge behind it, which has no reach.
pub(crate) type Aim<T> = Leaving<T, AimReach<T>>;

/// What a direction read against a corner reaches.
#[derive(Debug, Clone, Copy)]
pub(crate) enum AimReach<T: Real> {
    /// An edge's reach from the vertex.
    Edge(EdgeReach<T>),
    /// A direction drawn inside a corner, with that corner's arm: it has
    /// no extent of its own ([`CornerArm::beside_divider`]).
    Divider(CornerArm<T>),
    /// A direction with neither: a divider of a sector that does not yet
    /// carry its corner's arm (the boolean's, until
    /// `work/oneround/the-bound-side-reading-takes-the-departure-record.md`),
    /// read at the bound's reach alone.
    Bare,
}

impl<T: Real> Leaving<T> {
    /// How an edge leaves its vertex, as its departure record says.
    pub(crate) fn of_departure(d: &Departure<T>) -> Self {
        Self {
            dir: d.dir(),
            reach: d.reach(),
            bend: d.bend(),
        }
    }

    /// As a direction read against a corner, its reach its own.
    pub(crate) fn ray(self) -> Aim<T> {
        Leaving {
            dir: self.dir,
            reach: AimReach::Edge(self.reach),
            bend: self.bend,
        }
    }
}

#[cfg(test)]
impl<T: Real> Leaving<T> {
    /// A row's direction `dir`, squared to unit, reaching `reach`, with
    /// curvature vector `bend`.
    pub(crate) fn fixture(
        dir: Vec3<T>,
        reach: geom_brep::LeverBounds<T>,
        bend: Option<Vec3<T>>,
    ) -> Self {
        Self {
            dir: UnitVec3::squared(dir),
            reach: EdgeReach::fixture(reach),
            bend,
        }
    }
}

impl<T: Real, R> Leaving<T, R> {
    /// The same edge's direction the other way along it, from a point
    /// inside it: its reach and its curvature vector are the edge's.
    #[must_use]
    pub(crate) fn reversed(self) -> Self {
        Leaving {
            dir: self.dir.reversed(),
            reach: self.reach,
            bend: self.bend,
        }
    }
}

impl<T: Real> Aim<T> {
    /// This direction placed at `at`, a corner's point: an edge's reach
    /// read from there ([`EdgeReach::read_from`]).
    #[must_use]
    pub(crate) fn placed_at(self, at: geom_core::Point3<T>) -> Self {
        Leaving {
            reach: match self.reach {
                AimReach::Edge(r) => AimReach::Edge(r.read_from(at)),
                other => other,
            },
            ..self
        }
    }

    /// A direction drawn inside a corner whose arm is `corner`.
    pub(crate) fn divider(d: UnitVec3<T>, corner: CornerArm<T>) -> Self {
        Leaving {
            dir: d,
            reach: AimReach::Divider(corner),
            bend: None,
        }
    }

    /// A direction with no edge behind it.
    pub(crate) fn bare(d: UnitVec3<T>) -> Self {
        Leaving {
            dir: d,
            reach: AimReach::Bare,
            bend: None,
        }
    }
}

/// **The arm a direction's side of a bound is read at**: the corner the
/// two make, the lesser of their reaches ([`CornerArm::of`]); against a
/// divider, the divider's corner's arm, no longer than the bound's reach
/// ([`CornerArm::beside_divider`]); the bound's own reach where the
/// direction carries neither.
fn pair_arm<T: Real>(bound: EdgeReach<T>, own: AimReach<T>) -> CornerArm<T> {
    match own {
        AimReach::Edge(own) => CornerArm::of(bound, own),
        AimReach::Divider(corner) => CornerArm::beside_divider(bound, corner),
        AimReach::Bare => CornerArm::of(bound, bound),
    }
}

/// Where [`corner_holds`] reads a direction against one corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holds {
    /// Strictly inside it.
    In,
    /// Not strictly inside it: outside its turn, or along one of its
    /// bounds at first order and bending away from the corner one order
    /// down.
    Out,
    /// Along its first bound at first order, with no bend on one side
    /// to read it by one order down.
    Along,
    /// Along one of its bounds at both orders, the two bends reading
    /// equal; `along_out` where that bound is the first, the face's own
    /// edge leaving with the direction. Two arcs of one circle, or two
    /// lines, coincide and never part; a curve of equal curvature but
    /// another shape (an ellipse against its osculating circle) parts
    /// only at third order, which is not read.
    Tied {
        /// Whether the bound is the corner's first.
        along_out: bool,
    },
}

/// **Where unit `d.dir` lies against the corner swept counterclockwise
/// about `n` from `out` to `back`**, every sign under `names`. Where the
/// two bounds leave along one ray, `wraps` says whether the face wraps
/// round it, the corner then the whole turn but the ray itself, or the
/// cusp between them.
///
/// Every sign is a verdict on the turn between two directions out of
/// the vertex, used over the part where both run, so each is levered at
/// the arm of the two ([`CornerArm`]): `d`'s side of each bound at the
/// lesser of that bound's reach and `d`'s own (the bound's alone where
/// `d` has none), and the bounds' turn against each other at the lesser
/// of theirs, each decided through the arm's both-bounds door: a verdict
/// only where the two bounds agree, their straddle refused.
///
/// Where `d` leaves along a bound at first order, its side of that bound
/// is read one order down off the two bends
/// ([`geom_brep::parting`], with `û` the unit in-plane direction square
/// to the bound into the corner), at the same arm.
///
/// **Where the rule stops.** Along a bound with no bend to read on
/// either side (a spline or spiric edge, a divider, a secant), `d` is
/// [`Holds::Along`] at `out`, and at `back` leaves `s2` Zero: the corner
/// then holds it only as its turn holds a direction on that bound, a
/// convex corner not and a reflex one by `s1` alone. Along either bound
/// with bends that read equal, `d` is [`Holds::Tied`]. Both answer
/// before `wraps` is asked.
///
/// # Errors
///
/// The escalation of a sign, or the straddle of its two readings, as
/// `refuse` makes it; or `wraps`' own.
#[allow(clippy::too_many_arguments)]
pub(crate) fn corner_holds<T: Decide, E>(
    names: &WedgeNames,
    d: Aim<T>,
    (out, back): (Leaving<T>, Leaving<T>),
    wraps: impl FnOnce() -> Result<bool, E>,
    refuse: impl Fn(Indeterminate) -> E,
    n: Vec3<T>,
    band: Band,
) -> Result<Holds, E> {
    let sign = |name, x: T, arm: CornerArm<T>| {
        arm.decide_levered((name, names.straddle()), x, band)
            .map_err(&refuse)
    };
    // `d`'s side of bound `b` it leaves along, read one order down at
    // `arm`, `u` square to the bound into the corner.
    let past = |b: Leaving<T>, arm: CornerArm<T>, u: Vec3<T>| {
        let (Some(k), Some(kb)) = (d.bend, b.bend) else {
            return Ok(None);
        };
        arm.decide(
            (names.bend(), names.bend_straddle()),
            |l| geom_brep::parting(k - kb, u, l),
            band,
        )
        .map(|decided| Some(decided.sign))
        .map_err(&refuse)
    };
    let (dd, od, bd) = (d.dir.get(), out.dir.get(), back.dir.get());
    // Each side is read in full before the turn asks for it, and kept
    // as read: a side the turn does not need (the other already decides
    // the answer) refuses nothing.
    let at_out = pair_arm(out.reach, d.reach);
    let s1 = match sign(names.after_leaving(), n.dot(od.cross(dd)), at_out) {
        Ok(Sign::Zero) if sign(names.straight(), od.dot(dd), at_out)? == Sign::Positive => {
            match past(out, at_out, n.cross(od))? {
                None => return Ok(Holds::Along),
                Some(Sign::Zero) => return Ok(Holds::Tied { along_out: true }),
                Some(s) => Ok(s),
            }
        }
        read => read,
    };
    let at_back = pair_arm(back.reach, d.reach);
    let s2 = match sign(names.before_arriving(), n.dot(dd.cross(bd)), at_back) {
        Ok(Sign::Zero) if sign(names.straight(), bd.dot(dd), at_back)? == Sign::Positive => {
            match past(back, at_back, bd.cross(n))? {
                None => Ok(Sign::Zero),
                Some(Sign::Zero) => return Ok(Holds::Tied { along_out: false }),
                Some(s) => Ok(s),
            }
        }
        read => read,
    };
    let positive = |s: &Result<Sign, E>| matches!(s, Ok(Sign::Positive));
    let decided = |s: &Result<Sign, E>| s.is_ok();
    // Inside both sides; inside either. Either is answered where one
    // side reads inside, or both read; both where one reads outside, or
    // both read.
    let both = |s1: Result<Sign, E>, s2: Result<Sign, E>| -> Result<bool, E> {
        if (decided(&s1) && !positive(&s1)) || (decided(&s2) && !positive(&s2)) {
            return Ok(false);
        }
        s1?;
        s2?;
        Ok(true)
    };
    let either = |s1: Result<Sign, E>, s2: Result<Sign, E>| -> Result<bool, E> {
        if positive(&s1) || positive(&s2) {
            return Ok(true);
        }
        s1?;
        s2?;
        Ok(false)
    };
    let arm = CornerArm::of(out.reach, back.reach);
    let holds = match sign(names.turn(), n.dot(od.cross(bd)), arm)? {
        Sign::Positive => both(s1, s2)?,
        Sign::Negative => either(s1, s2)?,
        Sign::Zero if sign(names.straight(), od.dot(bd), arm)? == Sign::Positive => {
            wraps()? || both(s1, s2)?
        }
        Sign::Zero => either(s1, s2)?,
    };
    Ok(if holds { Holds::In } else { Holds::Out })
}
