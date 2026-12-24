//! **`ellipse_to(Stretched { c, along, factor, winding, p })`: the
//! stretched circle's arc from a point tip** (PATHS-DESIGN §2 "Legs").
//!
//! The leg is [`Center`](super::Center)'s, drawn in the plane with the
//! stretch undone. Pulling the tip back by `1/factor` along `along` about
//! `c` puts it on a circle about `c`, whose arc from the tip to the
//! pulled-back end turns by [`super::center_sweep`]; the stretch carries
//! that circle to the ellipse and keeps the winding, so the same sweep is
//! the ellipse arc's, in its eccentric anomaly.
//!
//! The authored data is redundant by one number, as `Center`'s is: `p`
//! must lie on that ellipse. It is checked and never repaired.

use geom_core::k_stats::decide;
use geom_core::{ArcSweep, Band, Decide, Ellipse2, Margin, Point2, Real, Sign, Tol, Vec2};

use super::program::{ClosedLoop, Step, Target};
use super::verbs::gate_positive;
use super::{
    ArcVerbLeg, ArrivesTangent, Drawn, Flavor, HasPos, NoAng, PartialPath, PathError, SeamArrival,
    Start, Stretched, UnitVec2, WithIncoming, authored_ratio, center_sweep, length, linear_band,
    order, sealed,
};
use crate::gate::Gate;
use crate::{BuiltEllipse, seg};

/// An [`ellipse_to`](PartialPath::ellipse_to) spec: [`Stretched`] ending
/// at an authored point, or closing at [`Start`] or
/// [`Start::arrives_tangent`]. Sealed.
pub trait EllipseLeg<T: Decide, F: Flavor>: sealed::Sealed {
    /// A directed point for an interior target; the closed loop for a
    /// close.
    type Out;
    #[doc(hidden)]
    fn ellipse_from(path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out;
}

impl<T: Real, Tgt> sealed::Sealed for Stretched<T, Tgt> {}

/// The step `spec` records, ending at `target`.
fn step<T: Real, Tgt>(spec: &Stretched<T, Tgt>, target: Target<T>) -> Step<T> {
    Step::EllipseTo {
        c: spec.c,
        along: spec.along,
        factor: spec.factor,
        winding: spec.winding,
        target,
    }
}

impl<T: Decide, F: Flavor> EllipseLeg<T, F> for Stretched<T, Point2<T>> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn ellipse_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(step(&spec, Target::Point(spec.p)));
        path.arc_leg_from_the_tip(order::site::ELLIPSE_TO)?;
        let leg = ellipse_leg(path.tip_pos()?.at, spec, tol)?;
        path.curved_leg_to_point(spec.p, leg, tol)
    }
}

impl<T: Decide, F: Flavor> EllipseLeg<T, F> for Stretched<T, Start> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn ellipse_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(step(&spec, Target::Start));
        close(path, spec, SeamArrival::Undeclared, tol)
    }
}

/// The close with its arrival DECLARED: the ellipse fixes the end
/// tangent, and the target checks it.
impl<T: Decide, F: Flavor> EllipseLeg<T, F> for Stretched<T, ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn ellipse_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(step(&spec, Target::StartArriving));
        close(path, spec, SeamArrival::Checked, tol)
    }
}

/// The leg closing at the entry, its step recorded.
fn close<T: Decide, F: Flavor, Tgt>(
    path: PartialPath<T, HasPos<F>, NoAng>,
    spec: Stretched<T, Tgt>,
    seam: SeamArrival,
    tol: Tol,
) -> Result<ClosedLoop<T>, PathError<T>> {
    path.arc_leg_from_the_tip(order::site::ELLIPSE_TO)?;
    let p = path.ellipse_start_target()?;
    let Stretched {
        c,
        along,
        factor,
        winding,
        p: _,
    } = spec;
    let spec = Stretched {
        c,
        along,
        factor,
        winding,
        p,
    };
    let leg = ellipse_leg(path.tip_pos()?.at, spec, tol)?;
    path.curved_leg_to_start(p, leg, seam, tol)
}

/// **The leg `spec` draws from the tip `at`**, its data checked and its
/// tangents and end arm read off what it stores ([`stored`]): the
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
        Ok(Sign::Positive | Sign::Negative) => Ok(Drawn::Ellipse(built)),
        Ok(Sign::Zero) => Err(PathError::StretchNearCircle {
            difference: length(difference),
        }),
        Err(source) => Err(PathError::escalated(source)),
    }
}

/// **The ellipse arc `spec` names from `at`**, each datum checked before
/// anything is divided or metered by it: the centre clear of both ends,
/// `along` a unit vector, the factor positive, the pulled-back circle's
/// radius positive, and the end on the ellipse.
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
    // Unsourced lever: the tip's distance from the centre, for `along` and
    // the factor alike, a length of the leg with no 2D door
    // (`work/lever/profile-has-no-lever-door-a-2d-crate-can-call.md`).
    let over_reach = |ratio: T| Margin::levered(ratio, geom_core::Lever::unsourced(reach));
    // `powi(2)`: a component may straddle zero ([`super::unit_from_components`]).
    let norm = (along.x.powi(2) + along.y.powi(2)).sqrt();
    match decide(Gate::PathStretchAlong, over_reach(norm - T::one()), band) {
        Ok(Sign::Zero) => {}
        Ok(Sign::Positive | Sign::Negative) => {
            return Err(PathError::StretchAlongNotUnit {
                dx: authored_ratio(along.x),
                dy: authored_ratio(along.y),
                norm: super::ratio(norm),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    let principal = UnitVec2::normalized(along);
    match decide(Gate::PathStretchFactor, over_reach(factor), band) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero | Sign::Negative) => {
            return Err(PathError::NonpositiveStretchFactor {
                factor: authored_ratio(factor),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    // A point's offset from the centre in the principal frame, and with
    // the stretch undone: the plane the circle is drawn in.
    let pulled_back = |p: Point2<T>| {
        let w = p - c;
        Point2::new(
            w.dot(principal.get()) / factor,
            w.dot(principal.quarter_turn().get()),
        )
    };
    let origin = Point2::new(T::zero(), T::zero());
    let (a, b) = (pulled_back(at), pulled_back(end));
    let radius = (a - origin).norm();
    gate_positive(Gate::PathStretchSemiAxis, radius, band, |radius| {
        PathError::DegenerateStretch {
            factor: authored_ratio(factor),
            semi_axis: length(radius),
        }
    })?;
    let end_radius = (b - origin).norm();
    let off = off_ellipse(b, end_radius, radius, factor);
    match decide(Gate::PathStretchEnd, Margin::of(off), band) {
        Ok(Sign::Zero) => {}
        Ok(Sign::Positive | Sign::Negative) => {
            return Err(PathError::StretchEndOffEllipse {
                tip_radius: length(radius),
                end_radius: length(end_radius),
                off: length(off),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    Ok(built(c, principal, factor, radius, winding, (a, b)))
}

/// **How far the end stands off the ellipse**, metres, from its
/// pulled-back point `b` at `end_radius` from the centre: the circle's
/// difference `end_radius − radius`, times the metres the stretch makes
/// of it there. That is [`Ellipse2::off_carrier`] with its nested
/// quotients cleared, first order in itself: the level set through `b`
/// has gradient `(b.x/factor, b.y)/end_radius` over the principal frame.
fn off_ellipse<T: Real>(b: Point2<T>, end_radius: T, radius: T, factor: T) -> T {
    (end_radius - radius) * (end_radius / Vec2::new(b.x / factor, b.y).norm())
}

/// The arc from the pulled-back ends `a` to `b`, on the circle of
/// `radius` stretched by `factor` along `principal` about `c`: the
/// `Center` lowering's sweep on that circle, and its carrier pushed
/// forward.
fn built<T: Real>(
    c: Point2<T>,
    principal: UnitVec2<T>,
    factor: T,
    radius: T,
    winding: ArcSweep,
    (a, b): (Point2<T>, Point2<T>),
) -> BuiltEllipse<T> {
    let origin = Point2::new(T::zero(), T::zero());
    BuiltEllipse {
        ellipse: Ellipse2 {
            centre: c,
            principal,
            semi_u: radius * factor,
            semi_v: radius,
            sweep: center_sweep(a, b, origin, radius, winding),
        },
        turn: winding,
    }
}
