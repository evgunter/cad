//! Placing the classified wall catalog into 3-space, plus the one edge
//! spec that is a revolve's own: the latitude strut/rim, whose carrier
//! is the rotation trajectory of a sketch point. Meridian chain edges
//! and cap points come from the shared lowering
//! ([`crate::swept`]) — a revolve places them, it does not derive
//! them differently.
//!
//! Every revolution surface takes the call's **shared azimuthal
//! frame** about the authored axis ([`AxisFrame::chart`]) — `axis` the
//! authored heading placed, `u_ref = u₃` towards the profile,
//! re-anchored on the placed axis line via [`AxisFrame::foot3`] and
//! never re-squared — so identical-by-construction surfaces are bitwise
//! identical and every seam sits on the angle-0 meridian (module docs).

use geom::Surface;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, MappedCurve, MappedSource};
use geom_core::{ArcSweep, Decide, Point2, Real, scalar_map::resting_on};

use super::SweptSeg;
use super::axis::{AxisFrame, WallKind};

/// The wall surface a classified off-axis segment sweeps, in the
/// call's shared azimuthal frame (file docs).
pub(super) fn wall_surface<T: Decide, E>(
    kind: &WallKind<T>,
    seg: &SweptSeg<T, E>,
    frame: &AxisFrame<T>,
) -> Surface<T> {
    match *kind {
        WallKind::Plane { level, .. } => Surface::Plane {
            frame: resting_on(&frame.chart().with_origin(frame.world(seg.a)), level),
        },
        WallKind::Cylinder { radius } => Surface::Cylinder {
            frame: frame.chart().with_origin(frame.foot3(seg.a)),
            radius,
        },
        WallKind::Cone { apex_axial, slope } => {
            let about = frame.chart().with_origin(frame.foot3_at(apex_axial));
            let up = |p| (frame.axial(p) - apex_axial).abs();
            let far = geom::cone_mutant("CONE_REV")
                // The wall's farther end, `f` of the way up from the apex.
                .map(|f| up(seg.a).max(up(seg.b)) * T::from_f64(f));
            let inside = geom::cone_mutant("CONE_REV_IN")
                // Inside the wall, `f` of the way from its one end to its other.
                .map(|f| up(seg.a) * T::from_f64(1.0 - f) + up(seg.b) * T::from_f64(f));
            match far.or(inside) {
                Some(h) => Surface::Cone(geom::Cone::mutant_up(about, slope, h)),
                None => Surface::Cone(geom::Cone::at_apex(about, slope)),
            }
        }
        WallKind::Sphere { center_sk, radius } => Surface::Sphere {
            frame: frame.chart().with_origin(frame.foot3(center_sk)),
            radius,
        },
        WallKind::Spheroid { center_sk, radii } => Surface::Spheroid {
            frame: frame.chart().with_origin(frame.foot3(center_sk)),
            radii,
        },
        WallKind::Torus { center_sk, ring } => Surface::Torus {
            frame: frame.chart().with_origin(frame.foot3(center_sk)),
            ring,
        },
        WallKind::Spindle { center_sk, sheet } => Surface::Spindle {
            frame: frame.chart().with_origin(frame.foot3(center_sk)),
            sheet,
        },
    }
}

/// A latitude strut/rim spec: the sketch point's trajectory under the
/// rotation family (`MappedSource::RevolvedPoint`), carrier the
/// latitude circle. `axis_c` is the θ sense of the carrier axis (forward
/// interval `(0, |θ|]`); `u_ref` points at the sketch point placed,
/// which lies on the seam side of the axis (`r > 0`), so it is the
/// frame's `u₃`.
///
/// Not `extrude`'s `extruded_strut_spec`, which mints the same
/// topological edge out of the translation family: a line carrier over
/// `0..w_norm` under an `ExtrudedPoint` description. Neither spec is
/// derivable from the other, so they do not share a name.
pub(super) fn revolved_strut_spec<T: Real>(
    point: Point2<T>,
    radius: geom_core::Size<T>,
    frame: &AxisFrame<T>,
    theta: T,
    axis_c: ArcSweep,
) -> EdgeCurveSpec<T> {
    let center = frame.foot3(point);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
            MappedSource::RevolvedPoint {
                point,
                place: frame.place,
                axis: frame.line3(),
                angle: theta,
            },
        )),
        carrier: geom_brep::StatedCurve::new(frame.latitude(
            center,
            radius,
            axis_c,
            frame.motion.into(),
        )),
        param_start: T::zero(),
        param_end: theta.abs(),
    }
}
