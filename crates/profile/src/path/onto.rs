//! **`arc_onto(target)` — the arc known by how it ARRIVES** (PATHS-DESIGN
//! §2a item 6): the mirror of `arc_to(End { p })`. The target names where
//! the arc ends and the direction it arrives along; the departure is
//! derived, the arrival reflected across the chord. So the leg is
//! self-aiming, and its departure is read as any such leg's is: from a
//! point a junction, from a directed tip checked against the bound
//! direction ([`PartialPath::leaving_as_bound`]).
//!
//! The geometry is [`super::onto_arc_geom`]: the tangent arc's kernel run
//! from the target backwards, so this verb's degeneracies are
//! `End`'s, through the same gates.

use geom_core::{Decide, Point2, Real, Tol, UnitVec2};

use super::program::{ClosedLoop, DirectedTarget, Direction, Step};
use super::{
    ArcVerbLeg, ArrivesTangent, Curve, Departs, Drawn, Flavor, HasPos, LineFrom, NoAng,
    PartialPath, PathError, SeamArrival, Start, WithIncoming, onto_arc_geom, order, sealed,
};

/// [`Start`] with the direction the closing arc arrives along, built by
/// [`Start::arrives`]. The seam it closes is classified as every seam is.
#[derive(Clone, Copy, Debug)]
pub struct StartArrives<T: Real>(pub(super) Direction<T>);

impl Start {
    /// The entry, arrived at along `dir`: a target of
    /// [`arc_onto`](PartialPath::arc_onto). Where `dir` is `Start`'s own
    /// direction the seam is tangent, and is spelled
    /// [`Start::arrives_tangent`].
    #[must_use]
    pub fn arrives<T: Real>(self, dir: Direction<T>) -> StartArrives<T> {
        StartArrives(dir)
    }
}

/// An [`arc_onto`](PartialPath::arc_onto) target, which says where the arc
/// ends and the direction it arrives along: a pose `(p, dir)`, the entry
/// along a written direction ([`Start::arrives`]), or the entry along
/// `Start`'s own ([`Start::arrives_tangent`]). Sealed.
///
/// `A` is what the tip says of the departure: nothing ([`NoAng`]), so the
/// arc binds it, or a direction ([`HasAng`](super::HasAng)), which the
/// derived one is checked against.
pub trait OntoTarget<T: Decide, F: Flavor, A>: sealed::Sealed {
    /// A directed point for a pose; the closed loop for a close.
    type Out;
    #[doc(hidden)]
    fn onto_from(path: PartialPath<T, HasPos<F>, A>, target: Self, tol: Tol) -> Self::Out;
}

impl<T: Real> sealed::Sealed for (Point2<T>, Direction<T>) {}
impl<T: Real> sealed::Sealed for StartArrives<T> {}

impl<T: Decide, F: Flavor, A> OntoTarget<T, F, A> for (Point2<T>, Direction<T>) {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn onto_from(mut path: PartialPath<T, HasPos<F>, A>, (p, dir): Self, tol: Tol) -> Self::Out {
        path.core
            .record(Step::ArcOnto(DirectedTarget::Point { p, dir }));
        let leg = |path: &PartialPath<T, HasPos<F>, A>, departs| {
            path.onto_leg(departs, p, dir.ray(tol)?, tol)
        };
        path.self_aiming_leg_to_point(p, order::site::ARC_ONTO, leg, tol)
    }
}

impl<T: Decide, F: Flavor, A> OntoTarget<T, F, A> for StartArrives<T> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn onto_from(mut path: PartialPath<T, HasPos<F>, A>, Self(dir): Self, tol: Tol) -> Self::Out {
        path.core
            .record(Step::ArcOnto(DirectedTarget::Start { dir }));
        close(path, Some(dir), tol)
    }
}

impl<T: Decide, F: Flavor, A> OntoTarget<T, F, A> for ArrivesTangent {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn onto_from(mut path: PartialPath<T, HasPos<F>, A>, _target: Self, tol: Tol) -> Self::Out {
        path.core
            .record(Step::ArcOnto(DirectedTarget::StartArriving));
        close(path, None, tol)
    }
}

/// The leg closing at the entry, its step recorded: along the written
/// `arrival`, the seam classified, or along `Start`'s own direction where
/// the token supplies it, and the seam's joint is constructed.
fn close<T: Decide, F: Flavor, A>(
    path: PartialPath<T, HasPos<F>, A>,
    arrival: Option<Direction<T>>,
    tol: Tol,
) -> Result<ClosedLoop<T>, PathError<T>> {
    let seam = match arrival {
        Some(_) => SeamArrival::Undeclared,
        None => SeamArrival::Supplied,
    };
    let leg = |path: &PartialPath<T, HasPos<F>, A>, departs, p| {
        let arrival = match arrival {
            Some(dir) => dir.ray(tol)?,
            None => path.core.start_ang.ok_or(PathError::UnderdeterminedLeg {
                site: "close before the entry direction is bound",
            })?,
        };
        path.onto_leg(departs, p, arrival, tol)
    };
    let of = (order::site::ARC_ONTO, order::Closer::Arc);
    path.self_aiming_leg_to_start(of, seam, leg, tol)
}

impl<T: Decide, F: Flavor, A> PartialPath<T, HasPos<F>, A> {
    /// The arc to `p` that arrives along `arrival`, or the line it lowers
    /// to where the tip is on that ray. A joint is read off the piece that
    /// is drawn, so the line's tangents are a line's
    /// ([`Departs::straight`]), within ε over its length of the arc's.
    fn onto_leg(
        &self,
        departs: Departs<T>,
        p: Point2<T>,
        arrival: UnitVec2<T>,
        tol: Tol,
    ) -> Result<ArcVerbLeg<T>, PathError<T>> {
        let (g, departure) = onto_arc_geom(departs.at(), arrival, p, tol)?;
        let (leaving, arm) = self.core.tangent_leg(&g, p)?;
        let (leaving, (start, end)) = match leaving {
            Drawn::Line(LineFrom::Held(line)) => (leaving, departs.straight(line.get().director())),
            Drawn::Curve(Curve::Arc(built)) => (
                Drawn::Curve(Curve::Arc(departs.arc(built))),
                (departure, arrival),
            ),
            Drawn::Line(LineFrom::Pen(_) | LineFrom::Along(_) | LineFrom::Chord)
            | Drawn::Curve(Curve::Ellipse(_)) => (leaving, (departure, arrival)),
        };
        Ok(ArcVerbLeg {
            start,
            start_arm: arm,
            end,
            arm,
            leaving,
        })
    }
}
