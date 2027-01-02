//! **`fillet_one(from, round, to)`: the one fillet verb** (PATHS-DESIGN §2,
//! "Fillet"). Both sides of the corner are its own data, so it draws all
//! of its pieces at its own step and leaves nothing to a later one.
//!
//! - [`FilletIncoming`] is `from`: [`Ahead`], the ray along the bound
//!   bearing, or an arc spec, admitted where `arc_to` of it is.
//!   [`Radius`] is one more, from a bound bearing alone.
//! - [`FilletArrival`] is `to`: [`Line::along`], [`Line::ends_at`],
//!   [`Arc::center`], [`Arc::radius`] or [`Arc::via`].
//!
//! **`round` says which corner is rounded, where there can be two**
//! ([`Rounds`]). Two lines meet once, so between them it is a length. A
//! carrier that is a circle can cross the other side's twice, and the path
//! turns left at one crossing and right at the other, so beside an arc it
//! is a [`Radius`], whose side is the way the path turns.
//!
//! The verb derives its two sides and draws what the fit answers. The
//! fits and the refusals are the ones every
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
//! use profile::{Ahead, Line, Start, start};
//! use profile::path::program::toward;
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let side = |x, y, dx, dy| Line::along((Point2::new(x, y), toward(dx, dy)));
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
//! use profile::{Ahead, Line, path::program::angle, start};
//! let tol = Tol::witness();
//! let to = Line::along((Point2::new(2.0, 1.0), angle(1.5)));
//! let _ = start(Point2::new(0.0, 0.0)).fillet_one(Ahead, 0.5, to, tol);
//! ```
//!
//! **Beside an arc the round says its side**, on whichever side the arc is:
//!
//! ```
//! use geom_core::{ArcSweep, Point2, Tol};
//! use profile::{Ahead, Arc, ArcSide::Left, Line, Radius, Sweep, path::program::toward, start};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let (tol, p) = (Tol::witness(), Point2::new);
//! let round = Radius { r: 0.25, side: Left };
//! let east = start(p(0.0, 0.0)).toward(1.0, 0.0, tol)?;
//! let onto = Arc::center(p(0.0, 0.0), ArcSweep::Ccw, p(0.0, 2.0));
//! east.clone().fillet_one(Ahead, round, onto, tol)?;
//! let quarter = Sweep { r: 2.0, side: Left, angle: 1.0 };
//! east.fillet_one(quarter, round, Line::along((p(0.0, 3.0), toward(-1.0, 0.0))), tol)?;
//! # Ok(())
//! # }
//! ```
//!
//! and a length is no round there,
//!
//! ```compile_fail,E0277
//! # use geom_core::{ArcSweep, Point2, Tol};
//! # use profile::{Ahead, Arc, start};
//! # let (tol, p) = (Tol::witness(), Point2::new);
//! let east = start(p(0.0, 0.0)).toward(1.0, 0.0, tol).unwrap();
//! let onto = Arc::center(p(0.0, 0.0), ArcSweep::Ccw, p(0.0, 2.0));
//! let _ = east.fillet_one(Ahead, 0.25, onto, tol);
//! ```
//!
//! ```compile_fail,E0277
//! # use geom_core::{Point2, Tol};
//! # use profile::{ArcSide::Left, Line, Sweep, path::program::toward, start};
//! # let (tol, p) = (Tol::witness(), Point2::new);
//! let east = start(p(0.0, 0.0)).toward(1.0, 0.0, tol).unwrap();
//! let quarter = Sweep { r: 2.0, side: Left, angle: 1.0 };
//! let _ = east.fillet_one(quarter, 0.25, Line::along((p(0.0, 3.0), toward(-1.0, 0.0))), tol);
//! ```
//!
//! ```compile_fail,E0277
//! # use geom_core::{ArcSweep, Point2, Tol};
//! # use profile::{Arc, ArcSide::Left, Sweep, start};
//! # let (tol, p) = (Tol::witness(), Point2::new);
//! let east = start(p(0.0, 0.0)).toward(1.0, 0.0, tol).unwrap();
//! let quarter = Sweep { r: 2.0, side: Left, angle: 1.0 };
//! let onto = Arc::center(p(0.0, 5.0), ArcSweep::Ccw, p(0.0, 9.0));
//! let _ = east.fillet_one(quarter, 0.25, onto, tol);
//! ```
//!
//! nor is a side written between two lines:
//!
//! ```compile_fail,E0277
//! # use geom_core::{Point2, Tol};
//! # use profile::{Ahead, ArcSide::Left, Line, Radius, path::program::toward, start};
//! # let (tol, p) = (Tol::witness(), Point2::new);
//! let east = start(p(0.0, 0.0)).toward(1.0, 0.0, tol).unwrap();
//! let to = Line::along((p(4.0, 0.0), toward(0.0, 1.0)));
//! let _ = east.fillet_one(Ahead, Radius { r: 0.25, side: Left }, to, tol);
//! ```

use geom_core::{Decide, Point2, Real, Sign, Tol};

use super::arc_fillet::{self, ArcCarrierScalar, ArrivalSide, FilletSide, SideCarrier};
use super::family::{self, ArrivalCircle, DirectedIncoming, PointIncoming};
use super::onto::StartArrives;
use super::program::{ArcData, ClosedLoop, DirectedTarget, Direction, Target};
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

/// A point, and the direction the path arrives there along.
type Pose<T> = (Point2<T>, Direction<T>);

/// The pose, its direction read to a unit.
fn directed<T: Decide>((at, dir): Pose<T>, tol: Tol) -> Result<DirectedPoint<T>, PathError<T>> {
    Ok(DirectedPoint {
        at,
        dir: dir.ray(tol)?,
    })
}

/// **What a fillet step holds**: its two sides, and the round between them.
///
/// Which round it is follows the sides ([`Rounds`]), and here they are one
/// value, so a program holds no side to turn to between two lines, and none
/// without one beside an arc.
#[derive(Clone, Copy, Debug)]
pub enum Rounding<T: Real> {
    /// From the ray along the bound bearing onto a line.
    Lines {
        /// The fillet radius.
        r: T,
        /// The line, and where it ends.
        to: LineArrival<T>,
    },
    /// From the ray along the bound bearing onto an arc.
    OntoArc {
        /// The fillet radius, and the way the path turns.
        round: Radius<T>,
        /// The arc, and where it ends.
        to: ArcArrival<T>,
    },
    /// Off an arc that the step draws.
    OffArc {
        /// The arc.
        from: ArcData<T>,
        /// The fillet radius, and the way the path turns.
        round: Radius<T>,
        /// The side it arrives on.
        to: FilletTo<T>,
    },
}

impl<T: Real> Rounding<T> {
    /// The fillet of `radius` between two sides, turning to `side` where
    /// either is an arc: what an author that varies the sides writes.
    /// Between two straight sides there is no side to turn to, and `side`
    /// is not read.
    #[must_use]
    pub fn between(from: FilletFrom<T>, radius: T, side: ArcSide, to: FilletTo<T>) -> Self {
        let round = Radius { r: radius, side };
        match (from, to) {
            (FilletFrom::Ahead, FilletTo::Line(to)) => Self::Lines { r: radius, to },
            (FilletFrom::Ahead, FilletTo::Arc(to)) => Self::OntoArc { round, to },
            (FilletFrom::Arc(from), to) => Self::OffArc { from, round, to },
        }
    }

    /// The side it leaves the tip along.
    #[must_use]
    pub fn from(&self) -> FilletFrom<T> {
        match *self {
            Self::Lines { .. } | Self::OntoArc { .. } => FilletFrom::Ahead,
            Self::OffArc { from, .. } => FilletFrom::Arc(from),
        }
    }

    /// The side it arrives on.
    #[must_use]
    pub fn to(&self) -> FilletTo<T> {
        match *self {
            Self::Lines { to, .. } => FilletTo::Line(to),
            Self::OntoArc { to, .. } => FilletTo::Arc(to),
            Self::OffArc { to, .. } => to,
        }
    }

    /// The fillet radius.
    #[must_use]
    pub fn radius(&self) -> T {
        match *self {
            Self::Lines { r, .. } => r,
            Self::OntoArc { round, .. } | Self::OffArc { round, .. } => round.r,
        }
    }

    /// [`Self::radius`], to write.
    #[must_use]
    pub fn radius_mut(&mut self) -> &mut T {
        match self {
            Self::Lines { r, .. } => r,
            Self::OntoArc { round, .. } | Self::OffArc { round, .. } => &mut round.r,
        }
    }

    /// The way the path turns at the corner, where a side is an arc.
    #[must_use]
    pub fn turns(&self) -> Option<ArcSide> {
        match self {
            Self::Lines { .. } => None,
            Self::OntoArc { round, .. } | Self::OffArc { round, .. } => Some(round.side),
        }
    }
}

/// **The side a fillet leaves the tip along.**
#[derive(Clone, Copy, Debug)]
pub enum FilletFrom<T: Real> {
    /// The ray along the bound bearing.
    Ahead,
    /// An arc the step draws, and fillets off.
    Arc(ArcData<T>),
}

/// **The side a fillet arrives on.**
#[derive(Clone, Copy, Debug)]
pub enum FilletTo<T: Real> {
    /// A line.
    Line(LineArrival<T>),
    /// An arc.
    Arc(ArcArrival<T>),
}

/// **The line a fillet arrives on**, as a step stores it.
#[derive(Clone, Copy, Debug)]
pub enum LineArrival<T: Real> {
    /// [`Line::along`].
    Along {
        /// A point of the line.
        p: Point2<T>,
        /// Its direction.
        dir: Direction<T>,
    },
    /// [`Line::ends_at`].
    EndsAt(DirectedTarget<T>),
}

/// **The arc a fillet arrives on**, as a step stores it.
#[derive(Clone, Copy, Debug)]
pub enum ArcArrival<T: Real> {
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
        /// Where it ends.
        p: Point2<T>,
        /// The direction it arrives along.
        dir: Direction<T>,
    },
    /// [`Arc::via`].
    Via {
        /// A point the arc passes through.
        q: Point2<T>,
        /// Where it ends, and the direction it arrives along.
        end: DirectedTarget<T>,
    },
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
    /// The line through a point along a direction, the fillet ending at its tangent point
    /// on it. The point only fixes the line: it need not be on the
    /// path, and no trim is held to it.
    #[must_use]
    pub fn along<T: Real>(line: (Point2<T>, Direction<T>)) -> Along<T> {
        Along(line)
    }

    /// The line that arrives as `end` says, and stops there: at a point
    /// along a direction, `(p, dir)`, at [`Start::arrives`]`(dir)`, or at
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
        dir: Direction<T>,
    ) -> ArrivingRadius<T> {
        ArrivingRadius {
            spec: Radius { r, side },
            end: (at, dir),
        }
    }

    /// The arc through `q` that arrives as `end` says: at a point along
    /// a direction, `(p, dir)`, at [`Start::arrives`]`(dir)`, or at [`Start::arrives_tangent`].
    #[must_use]
    pub fn via<T: Real, E>(q: Point2<T>, end: E) -> ArrivingVia<T, E> {
        ArrivingVia { q, end }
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

/// The entry, arrived at as `end` says.
fn entry_along<T: ArcCarrierScalar>(
    end: StartArrives<T>,
    corner: &Corner<T>,
    tol: Tol,
) -> Result<DirectedPoint<T>, PathError<T>> {
    directed((corner.core.entry_target()?, end.0), tol)
}

impl sealed::Sealed for Ahead {}
impl<T: Real> sealed::Sealed for Along<T> {}
impl<E> sealed::Sealed for EndsAt<E> {}
impl<T: Real> sealed::Sealed for ArrivingRadius<T> {}
impl<T: Real, E> sealed::Sealed for ArrivingVia<T, E> {}

// ------------------------------------------------------------------
// The round.
// ------------------------------------------------------------------

/// A side that is a line.
#[derive(Clone, Copy, Debug)]
pub enum Straight {}

/// A side that is an arc.
#[derive(Clone, Copy, Debug)]
pub enum Curved {}

/// What a step stores of a side of each kind. Sealed.
pub trait SideKind<T: Real>: sealed::Sealed {
    /// The side a fillet leaves along.
    type From;
    /// The side it arrives on.
    type To;
}

impl sealed::Sealed for Straight {}
impl sealed::Sealed for Curved {}

impl<T: Real> SideKind<T> for Straight {
    type From = ();
    type To = LineArrival<T>;
}

impl<T: Real> SideKind<T> for Curved {
    type From = ArcData<T>;
    type To = ArcArrival<T>;
}

/// **The round between an `In` side and an `Out` side**: a length between
/// two that are [`Straight`], and [`Radius`] where either is [`Curved`],
/// its side the way the path turns.
///
/// An inadmissible pairing is a missing impl.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is no round between these two sides",
    note = "between two lines the round is a length; where a side is an arc it is \
            `Radius {{ r, side }}`, `side` being the way the path turns there"
)]
pub trait Rounds<T: Real, In: SideKind<T>, Out: SideKind<T>>: Copy {
    #[doc(hidden)]
    fn rounding(self, from: In::From, to: Out::To) -> Rounding<T>;
    #[doc(hidden)]
    fn round(self) -> (T, Option<ArcSide>);
}

impl<T: Real> Rounds<T, Straight, Straight> for T {
    fn rounding(self, (): (), to: LineArrival<T>) -> Rounding<T> {
        Rounding::Lines { r: self, to }
    }
    fn round(self) -> (T, Option<ArcSide>) {
        (self, None)
    }
}

/// [`Radius`], beside an arc.
macro_rules! turning {
    ($in:ty, $out:ty, |$round:ident, $from:pat_param, $to:ident| $rounding:expr) => {
        impl<T: Real> Rounds<T, $in, $out> for Radius<T> {
            fn rounding(
                self,
                $from: <$in as SideKind<T>>::From,
                $to: <$out as SideKind<T>>::To,
            ) -> Rounding<T> {
                let $round = self;
                $rounding
            }
            fn round(self) -> (T, Option<ArcSide>) {
                (self.r, Some(self.side))
            }
        }
    };
}

turning!(Straight, Curved, |round, (), to| Rounding::OntoArc {
    round,
    to
});
turning!(Curved, Straight, |round, from, to| Rounding::OffArc {
    from,
    round,
    to: FilletTo::Line(to)
});
turning!(Curved, Curved, |round, from, to| Rounding::OffArc {
    from,
    round,
    to: FilletTo::Arc(to)
});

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
    /// [`Straight`] or [`Curved`].
    type Side: SideKind<T>;
    #[doc(hidden)]
    fn written(&self) -> <Self::Side as SideKind<T>>::From;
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
    type Side = Straight;
    fn written(&self) {}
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
            type Side = Curved;
            fn written(&self) -> ArcData<T> {
                DirectedIncoming::to_wire(self)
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
            type Side = Curved;
            fn written(&self) -> ArcData<T> {
                PointIncoming::to_wire(self)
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
    /// [`Straight`] or [`Curved`].
    type Side: SideKind<T>;
    #[doc(hidden)]
    fn written(&self) -> <Self::Side as SideKind<T>>::To;
    /// Whether it reads the direction the chain left its entry along, as
    /// every declared tangent seam does. The first side has then to be
    /// another step's (PATHS-DESIGN §1b).
    #[doc(hidden)]
    fn reads_the_start(&self) -> bool {
        false
    }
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
    /// The way the path turns at the corner, where a side is an arc.
    turns: Option<ArcSide>,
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
                (self.radius, self.turns),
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
    type Side = Straight;
    fn written(&self) -> LineArrival<T> {
        let (p, dir) = self.0;
        LineArrival::Along { p, dir }
    }
    /// The arc ends the step. The tip heads along the written line, which
    /// a straight continuation rides.
    fn arrive(self, mut corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let dp = directed(self.0, tol)?;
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
    type Side = Straight;
    fn written(&self) -> LineArrival<T> {
        let (p, dir) = self.0;
        LineArrival::EndsAt(DirectedTarget::Point { p, dir })
    }
    fn arrive(self, mut corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let dp = directed(self.0, tol)?;
        let side = corner.line(dp);
        let fitted = corner.round(ArrivalSide::Ending(side), tol)?;
        let Corner { mut core, step, .. } = corner;
        let follows = fitted.fit_out == Sign::Positive;
        core.emit_fillet_arc(&fitted, follows.then_some(side.carrier), step)?;
        let tip = core.straight_run_out(&fitted, (dp.at, dp.dir), PieceRole::RunOut)?;
        Ok(in_state(core, tip))
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for EndsAt<StartArrives<T>> {
    type Out = ClosedLoop<T>;
    type Side = Straight;
    fn written(&self) -> LineArrival<T> {
        LineArrival::EndsAt(DirectedTarget::Start { dir: self.0.0 })
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = entry_along(self.0, &corner, tol)?;
        corner.close_on_line(end, SeamArrival::Undeclared, tol)
    }
}

/// The token supplies the direction the line arrives along: the seam
/// fillet.
impl<T: ArcCarrierScalar> FilletArrival<T> for EndsAt<ArrivesTangent> {
    type Out = ClosedLoop<T>;
    type Side = Straight;
    fn written(&self) -> LineArrival<T> {
        LineArrival::EndsAt(DirectedTarget::StartArriving)
    }
    fn reads_the_start(&self) -> bool {
        true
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
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        ArcArrival::Center {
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
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        ArcArrival::Center {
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
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        ArcArrival::Center {
            c: self.c,
            winding: self.winding,
            target: Target::StartArriving,
        }
    }
    fn reads_the_start(&self) -> bool {
        true
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        corner.close_on_circle(about(&self), SeamArrival::Checked, tol)
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingRadius<T> {
    type Out = LegEnd<T>;
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        let (p, dir) = self.end;
        ArcArrival::Radius {
            r: self.spec.r,
            side: self.spec.side,
            p,
            dir,
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = directed(self.end, tol)?;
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
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        ArcArrival::Via {
            q: self.q,
            end: DirectedTarget::Point {
                p: self.end.0,
                dir: self.end.1,
            },
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = directed(self.end, tol)?;
        corner.land_on_circle(end.at, through(self.q, end, tol)?, None, tol)
    }
}

impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingVia<T, StartArrives<T>> {
    type Out = ClosedLoop<T>;
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        ArcArrival::Via {
            q: self.q,
            end: DirectedTarget::Start { dir: self.end.0 },
        }
    }
    fn arrive(self, corner: Corner<T>, tol: Tol) -> Result<Self::Out, PathError<T>> {
        let end = entry_along(self.end, &corner, tol)?;
        let circle = through(self.q, end, tol)?;
        corner.close_on_circle(circle, SeamArrival::Undeclared, tol)
    }
}

/// The token supplies the direction the arc arrives along.
impl<T: ArcCarrierScalar> FilletArrival<T> for ArrivingVia<T, ArrivesTangent> {
    type Out = ClosedLoop<T>;
    type Side = Curved;
    fn written(&self) -> ArcArrival<T> {
        ArcArrival::Via {
            q: self.q,
            end: DirectedTarget::StartArriving,
        }
    }
    fn reads_the_start(&self) -> bool {
        true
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
        (radius, turns): (T, Option<ArcSide>),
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
        if to.reads_the_start() {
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
                turns,
                step,
            },
            tol,
        )
    }
}
