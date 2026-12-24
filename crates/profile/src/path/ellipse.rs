//! **`ellipse_to(Stretched { c, along, factor, winding, p })`: the
//! stretched circle's arc from the tip** (PATHS-DESIGN §2 "Legs").
//!
//! The leg is [`Center`](super::Center)'s, drawn in the plane with the
//! stretch undone. Pulling the tip back by `1/factor` along `along` about
//! `c` puts it on a circle about `c`. The stretch carries that circle to
//! the ellipse and keeps the winding, so the circle's sweep from the tip
//! to the end is the ellipse arc's, in its eccentric anomaly.
//!
//! The authored data is redundant by one number, as `Center`'s is: `p`
//! must lie on that ellipse. It is checked and never repaired. So is a
//! direction bound at the tip, against the ellipse's own start tangent.

use geom_core::k_stats::{decide, prove};
use geom_core::{ArcSweep, Band, Decide, Ellipse2, Margin, Point2, Real, Sign, Tol, Vec2};

use super::program::{ClosedLoop, Step, Target};
use super::verbs::gate_positive;
use super::{
    ArcVerbLeg, ArrivesTangent, Curve, Drawn, Flavor, HasPos, NoAng, PartialPath, PathError,
    SeamArrival, Start, Stretched, UnitVec2, WithIncoming, authored_ratio, center_sweep, length,
    linear_band, order, sealed,
};
use crate::gate::Gate;
use crate::{BuiltEllipse, seg};

/// An [`ellipse_to`](PartialPath::ellipse_to) spec: [`Stretched`] ending
/// at an authored point, or closing at [`Start`] or
/// [`Start::arrives_tangent`]. Sealed.
///
/// `A` is what the tip says of the departure: nothing ([`NoAng`]), so the
/// ellipse binds it, or a direction ([`HasAng`](super::HasAng)), which
/// the ellipse's own is checked against.
pub trait EllipseLeg<T: Decide, F: Flavor, A>: sealed::Sealed {
    /// A directed point for an interior target; the closed loop for a
    /// close.
    type Out;
    #[doc(hidden)]
    fn ellipse_from(path: PartialPath<T, HasPos<F>, A>, spec: Self, tol: Tol) -> Self::Out;
}

impl<T: Real, Tgt> sealed::Sealed for Stretched<T, Tgt> {}

impl<T: Real, Tgt> Stretched<T, Tgt> {
    /// The same ellipse arc, ending at `p`.
    pub(super) fn ending<P>(self, p: P) -> Stretched<T, P> {
        Stretched {
            c: self.c,
            along: self.along,
            factor: self.factor,
            winding: self.winding,
            p,
        }
    }

    /// The step this spec records, ending at `target`.
    fn step(self, target: Target<T>) -> Step<T> {
        Step::EllipseTo {
            c: self.c,
            along: self.along,
            factor: self.factor,
            winding: self.winding,
            target,
        }
    }
}

impl<T: Decide, F: Flavor, A> EllipseLeg<T, F, A> for Stretched<T, Point2<T>> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn ellipse_from(mut path: PartialPath<T, HasPos<F>, A>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(spec.step(Target::Point(spec.p)));
        let departs = path.departs()?;
        path.self_aiming_leg_may_leave(order::site::ELLIPSE_TO)?;
        let leg = ellipse_leg(departs.at(), spec, tol)?;
        path.leaving_as_bound(departs, &leg, tol)?
            .curved_leg_to_point(spec.p, leg, tol)
    }
}

impl<T: Decide, F: Flavor, A> EllipseLeg<T, F, A> for Stretched<T, Start> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn ellipse_from(mut path: PartialPath<T, HasPos<F>, A>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(spec.step(Target::Start));
        close(path, spec, SeamArrival::Undeclared, tol)
    }
}

/// The close with its arrival DECLARED: the ellipse fixes the end
/// tangent, and the target checks it.
impl<T: Decide, F: Flavor, A> EllipseLeg<T, F, A> for Stretched<T, ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn ellipse_from(mut path: PartialPath<T, HasPos<F>, A>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(spec.step(Target::StartArriving));
        close(path, spec, SeamArrival::Checked, tol)
    }
}

/// The leg closing at the entry, its step recorded.
fn close<T: Decide, F: Flavor, A, Tgt>(
    path: PartialPath<T, HasPos<F>, A>,
    spec: Stretched<T, Tgt>,
    seam: SeamArrival,
    tol: Tol,
) -> Result<ClosedLoop<T>, PathError<T>> {
    let departs = path.departs()?;
    path.self_aiming_leg_may_leave(order::site::ELLIPSE_TO)?;
    let p = path.core.start_target(order::Closer::Ellipse)?;
    let leg = ellipse_leg(departs.at(), spec.ending(p), tol)?;
    path.leaving_as_bound(departs, &leg, tol)?
        .curved_leg_to_start(p, leg, seam, tol)
}

/// **The leg `spec` draws from the tip `at`**, its data checked and its
/// tangents and arms read off what it stores ([`stored`]): the
/// ellipse's own at each end's phase, which is how validation reads them.
fn ellipse_leg<T: Decide>(
    at: Point2<T>,
    spec: Stretched<T, Point2<T>>,
    tol: Tol,
) -> Result<ArcVerbLeg<T>, PathError<T>> {
    let band = linear_band(tol)?;
    let end = spec.p;
    let built = stretched_arc(at, spec, band)?;
    let chord = (end - at).norm_squared().sqrt();
    gate_positive(Gate::PathArcChord, chord, band, |chord| {
        PathError::DegenerateEllipseChord {
            chord: length(chord),
        }
    })?;
    let BuiltEllipse { ellipse, turn } = built;
    Ok(ArcVerbLeg {
        start: ellipse.heading(ellipse.phase_at(at), turn),
        start_arm: seg::ellipse_lever(ellipse, at, chord),
        end: ellipse.heading(ellipse.phase_at(end), turn),
        arm: seg::ellipse_lever(ellipse, end, chord),
        leaving: stored(built, band)?,
    })
}

/// **The segment an ellipse leg stores: the one place that says what
/// becomes of a stretch near 1.** An ellipse whose two semi-axes the
/// tolerance does not tell apart is a circle to it, and a circle is a
/// carrier of its own, so the leg refuses and names the verb that writes
/// one ([`PathError::StretchNearCircle`]), as validation refuses the same
/// ellipse in a table (`Gate::EllipseSemiAxesApart`).
fn stored<T: Decide>(built: BuiltEllipse<T>, band: Band) -> Result<Drawn<T>, PathError<T>> {
    let difference = built.ellipse.semi_u - built.ellipse.semi_v;
    match decide(Gate::PathStretchRound, Margin::of(difference), band) {
        Ok(Sign::Positive | Sign::Negative) => Ok(Drawn::Curve(Curve::Ellipse(built))),
        Ok(Sign::Zero) => Err(PathError::StretchNearCircle {
            difference: length(difference),
        }),
        Err(source) => Err(PathError::escalated(source)),
    }
}

/// **The ellipse arc `spec` names from `at`**, each datum checked before
/// anything is divided or metered by it: the centre clear of both ends,
/// `along` a unit vector, the factor positive, both semi-axes positive,
/// and the end on the ellipse.
///
/// **The factor is asked for its sign alone**, exactly
/// ([`geom_core::k_stats::prove`]): it is a ratio, and how small a ratio
/// may be is a fact about the ellipse that it gives. That is read off the
/// two semi-axes, in metres, so an ellipse draws or refuses the same from
/// each of its points, and named along either of its axes.
///
/// `along` is read as a direction only once its length is decided one, so
/// the unit the ellipse stores is its own ratio, exact where the
/// components are.
fn stretched_arc<T: Decide>(
    at: Point2<T>,
    spec: Stretched<T, Point2<T>>,
    band: Band,
) -> Result<BuiltEllipse<T>, PathError<T>> {
    let Stretched {
        c,
        along,
        factor,
        winding,
        p: end,
    } = spec;
    let reach = (at - c).norm();
    for radius in [reach, (end - c).norm()] {
        gate_positive(Gate::PathArcCenterRadius, radius, band, |radius| {
            PathError::DegenerateArcCenter {
                radius: length(radius),
            }
        })?;
    }
    // How far `along` is off unit length, over the tip's distance from
    // the centre, is a length.
    // `powi(2)`: a component may straddle zero ([`super::unit_from_components`]).
    let norm = (along.x.powi(2) + along.y.powi(2)).sqrt();
    match decide(
        Gate::PathStretchAlong,
        Margin::of(reach * norm - reach),
        band,
    ) {
        Ok(Sign::Zero) => {}
        Ok(Sign::Positive | Sign::Negative) => {
            return Err(PathError::StretchAlongNotUnit {
                dx: authored_ratio(along.x),
                dy: authored_ratio(along.y),
                excess: super::ratio(norm - T::one()),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    let principal = UnitVec2::normalized(along);
    match prove(Gate::PathStretchFactor, Margin::of(factor)) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero | Sign::Negative) => {
            return Err(PathError::NonpositiveStretchFactor {
                factor: authored_ratio(factor),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    // The distance from the centre with the stretch undone: the radius of
    // the circle that is stretched, at a point of the ellipse.
    let pulled_back = |p: Point2<T>| {
        let w = p - c;
        Vec2::new(
            w.dot(principal.get()) / factor,
            w.dot(principal.quarter_turn().get()),
        )
        .norm()
    };
    let radius = pulled_back(at);
    let carrier = Ellipse2 {
        centre: c,
        principal,
        semi_u: radius * factor,
        semi_v: radius,
        sweep: T::zero(),
    };
    for (side, semi) in [("along", carrier.semi_u), ("across", carrier.semi_v)] {
        gate_positive(Gate::PathStretchSemiAxis, semi, band, |semi| {
            PathError::DegenerateStretch {
                factor: authored_ratio(factor),
                side,
                semi_axis: length(semi),
            }
        })?;
    }
    let off = carrier.off_carrier(end);
    match decide(Gate::PathStretchEnd, Margin::of(off), band) {
        Ok(Sign::Zero) => {}
        Ok(Sign::Positive | Sign::Negative) => {
            return Err(PathError::StretchEndOffEllipse {
                tip_radius: length(radius),
                end_radius: length(pulled_back(end)),
                off: length(off),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    Ok(BuiltEllipse {
        ellipse: Ellipse2 {
            sweep: anomaly_swept(carrier, at, end, winding),
            ..carrier
        },
        turn: winding,
    })
}

/// **The eccentric anomaly swept from `a` to `b`**, in the `winding`
/// sense: [`center_sweep`] on the unit circle, between the two phases
/// ([`Ellipse2::phase_at`]).
///
/// `b` is on the ellipse only to a decision, and its phase is its foot's,
/// so the arc lands within `b`'s own distance of it. The phase of the
/// ellipse's point on `b`'s ray from the centre would not do: on a slender
/// ellipse that point is as many times farther along as the ellipse is
/// longer than it is wide.
fn anomaly_swept<T: Real>(
    carrier: Ellipse2<T>,
    a: Point2<T>,
    b: Point2<T>,
    winding: ArcSweep,
) -> T {
    let origin = Point2::new(T::zero(), T::zero());
    let phase = |p| origin + carrier.phase_at(p).get();
    center_sweep(phase(a), phase(b), origin, T::one(), winding)
}
