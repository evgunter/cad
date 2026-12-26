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
    ArcVerbLeg, ArrivesTangent, Flavor, HasPos, NoAng, PartialPath, PathError, SeamArrival, Start,
    WithIncoming, onto_arc_geom, order, sealed,
};

/// [`Start`] with the direction the closing arc arrives along, built by
/// [`Start::arrives`]. The seam it closes is classified as every seam is.
#[derive(Clone, Copy, Debug)]
pub struct StartArrives<T: Real>(pub(super) Direction<T>);

impl Start {
    /// The entry, arrived at along `dir`: an [`arc_onto`](PartialPath::arc_onto)
    /// target. Where `dir` is `Start`'s own direction the seam is tangent,
    /// and is spelled [`Start::arrives_tangent`].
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
        let departs = path.departs()?;
        path.self_aiming_leg_may_leave(order::site::ARC_ONTO)?;
        let leg = path.onto_leg(p, dir.ray(tol)?, tol)?;
        path.leaving_as_bound(departs, &leg, tol)?
            .curved_leg_to_point(p, leg, tol)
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
    let departs = path.departs()?;
    path.self_aiming_leg_may_leave(order::site::ARC_ONTO)?;
    let p = path.core.start_target(order::Closer::Arc)?;
    let (seam, arrival) = match arrival {
        Some(dir) => (SeamArrival::Undeclared, dir.ray(tol)?),
        None => (
            SeamArrival::Supplied,
            path.core.start_ang.ok_or(PathError::UnderdeterminedLeg {
                site: "close before the entry direction is bound",
            })?,
        ),
    };
    let leg = path.onto_leg(p, arrival, tol)?;
    path.leaving_as_bound(departs, &leg, tol)?
        .curved_leg_to_start(p, leg, seam, tol)
}

impl<T: Decide, F: Flavor, A> PartialPath<T, HasPos<F>, A> {
    /// The arc from the tip to `p` that arrives along `arrival`, or the
    /// line it lowers to where the tip is on that ray.
    fn onto_leg(
        &self,
        p: Point2<T>,
        arrival: UnitVec2<T>,
        tol: Tol,
    ) -> Result<ArcVerbLeg<T>, PathError<T>> {
        let (g, departure) = onto_arc_geom(self.tip_pos()?.at, arrival, p, tol)?;
        let (leaving, arm) = self.core.tangent_leg(&g, p)?;
        Ok(ArcVerbLeg {
            start: departure,
            start_arm: arm,
            end: arrival,
            arm,
            leaving,
        })
    }
}
