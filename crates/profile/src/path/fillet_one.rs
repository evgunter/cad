//! **`fillet_one(from, r, to)`: the one fillet verb** (PATHS-DESIGN §2,
//! "Fillet"). Both sides of the corner are its own data, so it draws all
//! of its pieces at its own step and leaves nothing to a later one.
//!
//! - [`FilletIncoming`] is `from`: [`Ahead`], the ray along the bound
//!   bearing, or an arc spec, admitted where `arc_to` of it is.
//!   [`Radius`] is one more, from a bound bearing alone.
//! - [`FilletArrival`] is `to`: [`Line::along`], [`Line::ends_at`],
//!   [`Arc::center`], [`Arc::radius`] or [`Arc::via`].
//!
//! The verb derives its two sides and draws what the fit answers. The
//! fits, the choice among corners and the refusals are the ones every
//! fillet shares ([`Core::fit_lines`], [`Core::fit_arcs`]), and so are the
//! pieces ([`Core::emit_fillet_in`], [`Core::emit_fillet_arc`],
//! [`Core::straight_run_out`], [`family::land_on_circle`],
//! [`family::close_on_circle`]).
//!
//! **A rounded square**, each pose fixing one side's line. The last
//! fillet draws its own straight on to the entry, so the loop has nine
//! pieces.
//!
//! ```
//! use geom_core::{Point2, Tol};
//! use profile::{Ahead, Bearing, Line, Pose, Start, start};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let side = |x, y, dx, dy| {
//!     Line::along(Pose { point: Point2::new(x, y), dir: Bearing::Toward { dx, dy } })
//! };
//! let square = start(Point2::new(0.0, -2.0))
//!     .toward(1.0, 0.0, tol)?
//!     .fillet_one(Ahead, 0.5, side(2.0, 0.0, 0.0, 1.0), tol)?
//!     .tangent()
//!     .fillet_one(Ahead, 0.5, side(0.0, 2.0, -1.0, 0.0), tol)?
//!     .tangent()
//!     .fillet_one(Ahead, 0.5, side(-2.0, 0.0, 0.0, -1.0), tol)?
//!     .tangent()
//!     .fillet_one(Ahead, 0.5, Line::ends_at(Start.arrives_tangent()), tol)?;
//! assert_eq!(square.loop_.vertices().len(), 9);
//! assert!(square.loop_.vertices()[0].equals_exactly(Point2::new(0.0, -2.0)));
//! # Ok(())
//! # }
//! ```
//!
//! **`Ahead` needs a bearing**, which a leg end has not yet:
//!
//! ```compile_fail,E0277
//! use geom_core::{Point2, Tol};
//! use profile::{Ahead, Bearing, Line, Pose, start};
//! let tol = Tol::witness();
//! let to = Line::along(Pose { point: Point2::new(2.0, 1.0), dir: Bearing::Angle(1.5) });
//! let _ = start(Point2::new(0.0, 0.0)).fillet_one(Ahead, 0.5, to, tol);
//! ```

use geom_core::{Decide, Point2, Real, Sign, Tol};

use super::arc_fillet::{self, ArcCarrierScalar, ArrivalSide, FilletSide, SideCarrier};
use super::family::{self, ArrivalCircle, DirectedIncoming, PointIncoming};
use super::program::{ArcData, ClosedLoop, Target, TargetKind};
use super::verbs::{
    self, ArcLen, ArcSide, BoundSide, Bulge, Center, DirectedPoint, End, Radius, RaySide,
    SideStart, Sweep, Via,
};
use super::{
    ArrivesTangent, BoundDeparture, Core, Departs, Emitted, Fitted, Flavor, HasAng, HasPos,
    Incoming, LineFrom, NoAng, PartialPath, PathError, Run, SeamArrival, Start, UnitVec2,
    WithIncoming, departure_check, directed_tip, in_state, linear_band, order, sealed, seam_joint,
};
use crate::structure::PieceRole;
use crate::sugar::ArcSweep;

// ------------------------------------------------------------------
// The written form.
// ------------------------------------------------------------------

/// **A direction as its author wrote it**: an angle from the profile's
/// +x, or a ray by its components, kept exactly (`.angle(θ)`'s and
/// `.toward(dx, dy)`'s data, as a value).
#[derive(Clone, Copy, Debug)]
pub enum Bearing<T> {
    /// An angle, radians.
    Angle(T),
    /// A ray, of which only the ratio is read.
    Toward {
        /// x component.
        dx: T,
        /// y component.
        dy: T,
    },
}

impl<T: Decide> Bearing<T> {
    /// The unit ray it names, as the two directors read theirs.
    fn unit(self, tol: Tol) -> Result<UnitVec2<T>, PathError<T>> {
        match self {
            Self::Angle(theta) => Ok(UnitVec2::of_angle(theta)),
            Self::Toward { dx, dy } => super::unit_from_components(dx, dy, tol),
        }
    }
}

/// **A pose**: a point and a direction.
#[derive(Clone, Copy, Debug)]
pub struct Pose<T: Real> {
    /// The point.
    pub point: Point2<T>,
    /// The direction.
    pub dir: Bearing<T>,
}

impl<T: Decide> Pose<T> {
    fn directed(self, tol: Tol) -> Result<DirectedPoint<T>, PathError<T>> {
        Ok(DirectedPoint {
            at: self.point,
            dir: self.dir.unit(tol)?,
        })
    }
}

/// **The side a fillet leaves the tip along**, as a step stores it.
#[derive(Clone, Copy, Debug)]
pub enum FilletFrom<T: Real> {
    /// The ray along the bound bearing.
    Ahead,
    /// An arc the step draws, and fillets off.
    Arc(ArcData<T>),
}

/// **The side a fillet arrives on**, as a step stores it.
#[derive(Clone, Copy, Debug)]
pub enum FilletTo<T: Real> {
    /// [`Line::along`] a pose.
    Along(Pose<T>),
    /// [`Line::ends_at`].
    EndsAt(Arriving<T>),
    /// [`Arc::center`].
    Center {
        /// The arc's centre.
        c: Point2<T>,
        /// Travel sense about it (structural).
        winding: ArcSweep,
        /// Where the arc ends.
        target: Target<T>,
    },
    /// [`Arc::radius`].
    Radius {
        /// The arc's radius.
        r: T,
        /// Which side of the arrival direction its centre sits on.
        side: ArcSide,
        /// Where it ends, and the direction it arrives along.
        end: Pose<T>,
    },
    /// [`Arc::via`].
    Via {
        /// A point the arc passes through.
        q: Point2<T>,
        /// Where it ends, and the direction it arrives along.
        end: Arriving<T>,
    },
}

/// **Where an arrival ends, and the direction it arrives along.**
#[derive(Clone, Copy, Debug)]
pub enum Arriving<T: Real> {
    /// At a pose.
    Point(Pose<T>),
    /// At the entry, along a written direction: closes.
    Start(Bearing<T>),
    /// At the entry, along [`Start`]'s own direction: closes, the seam's
    /// joint tangent.
    StartArriving,
}

impl<T: Real> Arriving<T> {
    /// Where it ends, values erased.
    pub(super) fn kind(&self) -> TargetKind {
        match self {
            Self::Point(_) => TargetKind::Point,
            Self::Start(_) => TargetKind::Start,
            Self::StartArriving => TargetKind::StartArriving,
        }
    }
}

// ------------------------------------------------------------------
// The typed specs.
// ------------------------------------------------------------------

/// The incoming side that is the ray along the bound bearing. After
/// `.tangent()` it extends the last piece along its end tangent, whatever
/// that piece was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ahead;

/// **A straight arrival**: [`Line::along`] and [`Line::ends_at`].
#[derive(Clone, Copy, Debug)]
pub struct Line;

/// **An arc arrival**: [`Arc::center`], [`Arc::radius`] and [`Arc::via`].
#[derive(Clone, Copy, Debug)]
pub struct Arc;

impl Line {
    /// The line through a [`Pose`], the fillet ending at its tangent point
    /// on it. The pose's point only fixes the line: it need not be on the
    /// path, no trim is held to it, and it has no say in which corner is
    /// rounded where the line meets an incoming arc's circle at two.
    #[must_use]
    pub fn along<T: Real>(line: Pose<T>) -> Along<T> {
        Along(line)
    }

    /// The line that arrives as `end` says, and stops there: at a
    /// [`Pose`], at [`Start::arriving`]`(dir)`, or at
    /// [`Start::arrives_tangent`]. The end is a written point of the path,
    /// so a trim past it refuses.
    ///
    /// The last is the seam fillet: it runs on along the entry's line to
    /// the entry, whose joint is tangent by construction.
    #[must_use]
    pub fn ends_at<E>(end: E) -> EndsAt<E> {
        EndsAt(end)
    }
}

impl Arc {
    /// The arc about `c` that ends at `p`: a point, [`Start`], or
    /// [`Start::arrives_tangent`].
    #[must_use]
    pub fn center<T: Real, Tgt>(c: Point2<T>, winding: ArcSweep, p: Tgt) -> Center<T, Tgt> {
        Center { c, winding, p }
    }

    /// The arc of radius `r` that arrives at `at` along `dir`, its centre
    /// on `side` of it.
    #[must_use]
    pub fn radius<T: Real>(
        r: T,
        side: ArcSide,
        at: Point2<T>,
        dir: Bearing<T>,
    ) -> ArrivingRadius<T> {
        ArrivingRadius {
            spec: Radius { r, side },
            end: Pose { point: at, dir },
        }
    }

    /// The arc through `q` that arrives as `end` says: at a [`Pose`], at
    /// [`Start::arriving`]`(dir)`, or at [`Start::arrives_tangent`].
    #[must_use]
    pub fn via<T: Real, E>(q: Point2<T>, end: E) -> ArrivingVia<T, E> {
        ArrivingVia { q, end }
    }
}

impl Start {
    /// The entry, arrived at along `dir`.
    #[must_use]
    pub fn arriving<T>(self, dir: Bearing<T>) -> StartAlong<T> {
        StartAlong(dir)
    }
}

/// [`Line::along`]'s arrival.
#[derive(Clone, Copy, Debug)]
pub struct Along<T: Real>(Pose<T>);

/// [`Line::ends_at`]'s arrival.
#[derive(Clone, Copy, Debug)]
pub struct EndsAt<E>(E);

/// [`Arc::radius`]'s arrival.
#[derive(Clone, Copy, Debug)]
pub struct ArrivingRadius<T: Real> {
    spec: Radius<T>,
    end: Pose<T>,
}

/// [`Arc::via`]'s arrival.
#[derive(Clone, Copy, Debug)]
pub struct ArrivingVia<T: Real, E> {
    q: Point2<T>,
    end: E,
}

/// [`Start::arriving`]'s end.
#[derive(Clone, Copy, Debug)]
pub struct StartAlong<T>(Bearing<T>);

impl<T: ArcCarrierScalar> StartAlong<T> {
    fn directed(self, corner: &Corner<T>, tol: Tol) -> Result<DirectedPoint<T>, PathError<T>> {
        Ok(DirectedPoint {
            at: corner.core.entry_target()?,
            dir: self.0.unit(tol)?,
        })
    }
}

impl sealed::Sealed for Ahead {}
impl<T: Real> sealed::Sealed for Along<T> {}
impl<E> sealed::Sealed for EndsAt<E> {}
impl<T: Real> sealed::Sealed for ArrivingRadius<T> {}
impl<T: Real, E> sealed::Sealed for ArrivingVia<T, E> {}

// ------------------------------------------------------------------
// The incoming side.
// ------------------------------------------------------------------

/// **`from`, at the tips it is admitted at.** `A` is what the tip says of
/// the departure, as in [`ArcLeg`](super::ArcLeg):
///
/// - [`Bulge`], [`Via`] and [`Center`] fix their own departure. From a
///   point they bind it, and from a directed tip it is checked against the
///   one bound, as `arc_to` checks it;
/// - [`Ahead`], [`Sweep`], [`ArcLen`], [`End`] and [`Radius`] leave along
///   the bound bearing, so only a directed tip has them.
///
/// Sealed: an inadmissible pair is a missing impl.
pub trait FilletIncoming<T: ArcCarrierScalar, F: Flavor, A>: sealed::Sealed {
    #[doc(hidden)]
    fn written(&self) -> FilletFrom<T>;
    #[doc(hidden)]
    fn leave(
        &self,
        path: &mut PartialPath<T, HasPos<F>, A>,
        tol: Tol,
    ) -> Result<Leaving<T>, PathError<T>>;
}

/// The incoming side a [`FilletIncoming`] fixes at the tip.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct Leaving<T: Real> {
    side: BoundSide<T>,
    /// Where the side's own data fix its departure from a directed tip:
    /// the bearing bound there, and the direction it leaves along.
    held_to: Option<(BoundDeparture<T>, UnitVec2<T>)>,
}

impl<T: ArcCarrierScalar, F: Flavor> FilletIncoming<T, F, HasAng> for Ahead {
    fn written(&self) -> FilletFrom<T> {
        FilletFrom::Ahead
    }
    fn leave(
        &self,
        path: &mut PartialPath<T, HasPos<F>, HasAng>,
        _tol: Tol,
    ) -> Result<Leaving<T>, PathError<T>> {
        let (at, dir) = path.dep()?;
        Ok(Leaving {
            side: BoundSide::Ray(RaySide {
                start: SideStart::at_tip(at),
                dir,
            }),
            held_to: None,
        })
    }
}

/// The specs that leave along the bound bearing.
macro_rules! bearing_taking {
    ($($spec:ty),*) => { $(
        impl<T: ArcCarrierScalar, F: Flavor> FilletIncoming<T, F, HasAng> for $spec {
            fn written(&self) -> FilletFrom<T> {
                FilletFrom::Arc(DirectedIncoming::to_wire(self))
            }
            fn leave(
                &self,
                path: &mut PartialPath<T, HasPos<F>, HasAng>,
                tol: Tol,
            ) -> Result<Leaving<T>, PathError<T>> {
                let (at, dir) = path.dep()?;
                Ok(Leaving {
                    side: self.side(DirectedPoint { at, dir }, tol)?,
                    held_to: None,
                })
            }
        }
    )* };
}

bearing_taking!(Sweep<T>, ArcLen<T>, End<Point2<T>>, Radius<T>);

/// The specs whose own data fix their departure.
macro_rules! self_aiming {
    ($($spec:ty),*) => { $(
        impl<T: ArcCarrierScalar, F: Flavor, A> FilletIncoming<T, F, A> for $spec {
            fn written(&self) -> FilletFrom<T> {
                FilletFrom::Arc(PointIncoming::to_wire(self))
            }
            fn leave(
                &self,
                path: &mut PartialPath<T, HasPos<F>, A>,
                tol: Tol,
            ) -> Result<Leaving<T>, PathError<T>> {
                leave_self_aimed(self, path, tol)
            }
        }
    )* };
}

self_aiming!(Bulge<T, Point2<T>>, Via<T, Point2<T>>, Center<T, Point2<T>>);

/// The side of a spec that fixes its own departure. From a point it is
/// junction-checked against the arriving leg, and is the entry direction
/// where it is the first; from a directed tip it is checked against the
/// bearing bound, over the written arc's arm, as `arc_to` of the spec is.
fn leave_self_aimed<T: ArcCarrierScalar, F: Flavor, A, S: PointIncoming<T>>(
    spec: &S,
    path: &mut PartialPath<T, HasPos<F>, A>,
    tol: Tol,
) -> Result<Leaving<T>, PathError<T>> {
    let departs = path.departs()?;
    let at = departs.at();
    let (side, leaves) = spec.side(at, tol)?;
    let held_to = match departs {
        Departs::Free(_) => {
            if let Some(inc) = path.tip_pos()?.incoming {
                path.core.pend_junction(&inc, leaves, tol)?;
            }
            path.core.start_ang.get_or_insert(leaves);
            None
        }
        Departs::Bound(_, bound) => {
            let chord = (side.start.anchor() - at).norm_squared().sqrt();
            let arm = crate::seg::arc_lever(side.radius, chord);
            departure_check(bound, leaves, arm, tol)?;
            Some((bound, leaves))
        }
    };
    Ok(Leaving {
        side: BoundSide::Arc(side),
        held_to,
    })
}

// ------------------------------------------------------------------
// The arrival side.
// ------------------------------------------------------------------

/// **`to`**: the side the fillet arrives on, and where it ends.
///
/// `Out` is a leg end, or the closed loop for an arrival at [`Start`].
/// Sealed.
pub trait FilletArrival<T: ArcCarrierScalar>: sealed::Sealed {
    /// The state the step leaves the chain in.
    type Out;
    #[doc(hidden)]
    fn written(&self) -> FilletTo<T>;
    #[doc(hidden)]
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>>;
}

/// The chain where a leg ends.
type LegEnd<T> = PartialPath<T, HasPos<WithIncoming>, NoAng>;

/// **A corner whose incoming side is fixed**: what an arrival is handed.
#[doc(hidden)]
pub struct Corner<T: Real> {
    core: Core<T>,
    leaving: Leaving<T>,
    radius: T,
    /// The fillet's own step.
    step: usize,
}

impl<T: ArcCarrierScalar> Corner<T> {
    /// **Fits the fillet against `arrival` and draws its run in**, the one
    /// part of the drawing that no arrival changes.
    ///
    /// A departure held to a bound bearing is read again here, over the
    /// arm of the piece that leaves the tip, which is the run the trim
    /// left and is what validation reads the joint over.
    fn round(&mut self, arrival: ArrivalSide<T>, tol: Tol) -> Result<Fitted<T>, PathError<T>> {
        let side = self.leaving.side;
        let fitted = match (&side, arrival.side().carrier) {
            (BoundSide::Ray(ray), SideCarrier::Ray(_)) => {
                self.core
                    .fit_lines(self.step, ray, &arrival, self.radius, tol)?
            }
            _ => self.core.fit_arcs(
                arc_fillet::resolve::<T>,
                self.step,
                &side,
                arrival,
                self.radius,
                tol,
            )?,
        };
        let from = self.core.verts.len() - 1;
        self.core
            .emit_fillet_in(&fitted, &side, self.leaving.held_to.is_some())?;
        if let Some((bound, leaves)) = self.leaving.held_to {
            departure_check(bound, leaves, self.core.leaving_arm(from)?, tol)?;
        }
        Ok(fitted)
    }

    /// The straight side that arrives at `at`, recorded for a pass that
    /// draws.
    fn line(&self, DirectedPoint { at, dir }: DirectedPoint<T>) -> FilletSide<T> {
        let side = FilletSide {
            anchor: at,
            carrier: SideCarrier::Ray(dir),
        };
        self.core.arrival_side(self.step, side);
        side
    }

    /// Lands on `circle` at `end`, a leg end. `radius` is the circle's
    /// where the arrival writes one.
    fn land_on_circle(
        mut self,
        end: Point2<T>,
        circle: ArrivalCircle<T>,
        radius: Option<T>,
        tol: Tol,
    ) -> Result<LegEnd<T>, PathError<T>> {
        let arrival = family::arriving_on_circle(&self.core, self.step, end, &circle, tol)?;
        let fitted = self.round(ArrivalSide::on_circle(arrival, circle.through), tol)?;
        let tip =
            family::land_on_circle(&mut self.core, &fitted, self.step, end, circle, radius, tol)?;
        Ok(in_state(self.core, tip))
    }

    /// Closes on `circle` at the entry.
    fn close_on_circle(
        mut self,
        circle: ArrivalCircle<T>,
        seam: SeamArrival,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let entry = self.core.entry_target()?;
        let arrival = family::arriving_on_circle(&self.core, self.step, entry, &circle, tol)?;
        let fitted = self.round(ArrivalSide::on_circle(arrival, circle.through), tol)?;
        family::close_on_circle(&mut self.core, &fitted, self.step, circle, seam, tol)
    }

    /// Closes along the line that arrives at the entry as `end`, moving no
    /// earlier piece.
    fn close_on_line(
        mut self,
        end: DirectedPoint<T>,
        seam: SeamArrival,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        let side = self.line(end);
        let fitted = self.round(ArrivalSide::Ending(side), tol)?;
        let Self { mut core, step, .. } = self;
        let start_ang = core.start_ang.ok_or(PathError::UnderdeterminedLeg {
            site: "close before the entry direction is bound",
        })?;
        if fitted.fit_out == Sign::Positive {
            core.emit_fillet_arc(&fitted, Some(side.carrier), step)?;
            let line = if fitted.on_its_rays {
                LineFrom::Along(end.dir)
            } else {
                LineFrom::Chord
            };
            let held = core.head_stride(line, end.at)?;
            let arriving = Incoming::fresh(end.dir, held.get().length());
            seam_joint(&mut core, seam, &arriving, start_ang, tol)?;
            core.close_leaving(Emitted::Line(LineFrom::Held(held)), PieceRole::RunOut)?;
        } else {
            core.close_on_fillet_arc(&fitted, step, side.carrier)?;
            let arriving = Incoming::fresh(end.dir, fitted.arc.radius);
            seam_joint(&mut core, seam, &arriving, start_ang, tol)?;
        }
        core.build(tol)
    }

    /// The entry, along the direction the chain left it.
    fn entry_pose(&self) -> Result<DirectedPoint<T>, PathError<T>> {
        Ok(DirectedPoint {
            at: self.core.entry_target()?,
            dir: self.core.start_ang.ok_or(PathError::UnderdeterminedLeg {
                site: "close before the entry direction is bound",
            })?,
        })
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for Along<T> {
    type Out = LegEnd<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Along(self.0)
    }
    /// The arc ends the step. The tip heads along the written line, which
    /// a straight continuation rides.
    fn arrive(self, mut corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let dp = self.0.directed(tol)?;
        corner.line(dp);
        let fitted = corner.round(ArrivalSide::Through(dp), tol)?;
        let arc = corner.core.verts.len() - 1;
        corner.core.emit_fillet_arc(&fitted, None, corner.step)?;
        let tip = directed_tip(
            corner.core.head()?,
            Incoming::continuing(
                Run::bound(dp.at, dp.dir),
                dp.dir,
                corner.core.leaving_arm(arc)?,
            ),
        );
        Ok(in_state(corner.core, tip))
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for EndsAt<Pose<T>> {
    type Out = LegEnd<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::EndsAt(Arriving::Point(self.0))
    }
    fn arrive(self, mut corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let dp = self.0.directed(tol)?;
        let side = corner.line(dp);
        let fitted = corner.round(ArrivalSide::Ending(side), tol)?;
        let Corner { mut core, step, .. } = corner;
        let follows = fitted.fit_out == Sign::Positive;
        core.emit_fillet_arc(&fitted, follows.then_some(side.carrier), step)?;
        let tip = core.straight_run_out(&fitted, (dp.at, dp.dir), PieceRole::RunOut)?;
        Ok(in_state(core, tip))
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for EndsAt<StartAlong<T>> {
    type Out = ClosedLoop<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::EndsAt(Arriving::Start(self.0.0))
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = self.0.directed(&corner, tol)?;
        corner.close_on_line(end, SeamArrival::Undeclared, tol)
    }
}

/// The token supplies the direction the line arrives along: the seam
/// fillet.
impl<T: ArcCarrierScalar> FilletArrival<T> for EndsAt<ArrivesTangent> {
    type Out = ClosedLoop<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::EndsAt(Arriving::StartArriving)
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = corner.entry_pose()?;
        corner.close_on_line(end, SeamArrival::Supplied, tol)
    }
}

/// The circle a [`Center`] arrival is written on.
fn about<T: Real, Tgt>(spec: &Center<T, Tgt>) -> ArrivalCircle<T> {
    ArrivalCircle {
        centre: spec.c,
        winding: spec.winding,
        through: None,
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for Center<T, Point2<T>> {
    type Out = LegEnd<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Center {
            c: self.c,
            winding: self.winding,
            target: Target::Point(self.p),
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        corner.land_on_circle(self.p, about(&self), None, tol)
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for Center<T, Start> {
    type Out = ClosedLoop<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Center {
            c: self.c,
            winding: self.winding,
            target: Target::Start,
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        corner.close_on_circle(about(&self), SeamArrival::Undeclared, tol)
    }
}

/// The centre fixes how the arc arrives, so the target checks it.
impl<T: ArcCarrierScalar> FilletArrival<T> for Center<T, ArrivesTangent> {
    type Out = ClosedLoop<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Center {
            c: self.c,
            winding: self.winding,
            target: Target::StartArriving,
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        corner.close_on_circle(about(&self), SeamArrival::Checked, tol)
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingRadius<T> {
    type Out = LegEnd<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Radius {
            r: self.spec.r,
            side: self.spec.side,
            end: self.end,
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = self.end.directed(tol)?;
        let (centre, winding) = verbs::radius_carrier(end, self.spec, linear_band(tol)?)?;
        let circle = ArrivalCircle {
            centre,
            winding,
            through: None,
        };
        corner.land_on_circle(end.at, circle, Some(self.spec.r), tol)
    }
}

/// The circle through `q` that arrives at `end`.
fn through<T: ArcCarrierScalar>(
    q: Point2<T>,
    end: DirectedPoint<T>,
    tol: Tol,
) -> Result<ArrivalCircle<T>, PathError<T>> {
    let (centre, winding) = verbs::via_carrier(end, q, linear_band(tol)?)?;
    Ok(ArrivalCircle {
        centre,
        winding,
        through: Some(q),
    })
}

impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingVia<T, Pose<T>> {
    type Out = LegEnd<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Via {
            q: self.q,
            end: Arriving::Point(self.end),
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = self.end.directed(tol)?;
        corner.land_on_circle(end.at, through(self.q, end, tol)?, None, tol)
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingVia<T, StartAlong<T>> {
    type Out = ClosedLoop<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Via {
            q: self.q,
            end: Arriving::Start(self.end.0),
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = self.end.directed(&corner, tol)?;
        let circle = through(self.q, end, tol)?;
        corner.close_on_circle(circle, SeamArrival::Undeclared, tol)
    }
}

/// The token supplies the direction the arc arrives along.
impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingVia<T, ArrivesTangent> {
    type Out = ClosedLoop<T>;
    fn written(&self) -> FilletTo<T> {
        FilletTo::Via {
            q: self.q,
            end: Arriving::StartArriving,
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let circle = through(self.q, corner.entry_pose()?, tol)?;
        corner.close_on_circle(circle, SeamArrival::Supplied, tol)
    }
}

// ------------------------------------------------------------------
// The verb.
// ------------------------------------------------------------------

impl<T: ArcCarrierScalar, F: Flavor, A> PartialPath<T, HasPos<F>, A> {
    /// The kernel behind the table's one-fillet row (recording is the
    /// row's, not the kernel's).
    pub(super) fn fillet_one_kernel<I, O>(
        mut self,
        from: &I,
        radius: T,
        to: O,
        tol: Tol,
    ) -> Result<O::Out, PathError<T>>
    where
        I: FilletIncoming<T, F, A>,
        O: FilletArrival<T>,
    {
        // The side it leaves along is the tip's, so it leaves neither an
        // older verb's open fillet nor its bound arrival.
        order::arc_leg_leaves_no_open_fillet(self.core.pending.is_some(), order::site::ARC_FILLET)?;
        self.core.arc_leaves_no_bound_arrival()?;
        if super::shape::ToForm::from(&to.written()).reads_the_start() {
            order::seam_reads_a_first_leg(self.core.drawn())?;
        }
        let leaving = from.leave(&mut self, tol)?;
        family::positive_radius(radius, tol)?;
        let step = self.core.current_step()?;
        self.core.incoming_side(step, radius, &leaving.side);
        to.arrive(
            Corner {
                core: self.core,
                leaving,
                radius,
                step,
            },
            tol,
        )
    }
}
