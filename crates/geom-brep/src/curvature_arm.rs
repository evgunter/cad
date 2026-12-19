//! **The curvature arms' home**: a lever read off a carrier's own
//! curvature (`crates/geom-core/README.md`, "Float rounding": a
//! verdict's lever arm is a read of the consumed extent, a curvature arm
//! `1/κ_rel`, or the session box). Each reader here takes the carrier it
//! reads. Two kinds of reader also take a point, which is the caller's to
//! answer for: one reads that point's distance from the carrier's axis
//! ([`curvature_lever_arm`] on a cone, [`parallel_curvature_arm`]), and
//! [`chart_curvature_arm`] reads a spline chart's certified arm at the
//! point, over a reach, through the scalar's lane.
//!
//! The radii those arms are minted from are read here too, as lengths,
//! for a reader that wants the radius itself rather than an arm
//! ([`principal_radius`], [`parallel_radius`]): a radius of curvature
//! charged as a sagitta's (`crate::min_radius_of_curvature_toward`) is
//! geometry, and one table holds it.
//!
//! `geom_core::Lever`'s bare curvature doors are this file's to call.
//! `scripts/gates/lever-doors.sh` pins the references that still stand
//! elsewhere, each a site with a number where a carrier belongs.

use geom::{Circle, Curve3, NurbsSurface, Surface};
use geom_core::spline::SpanLocate;
use geom_core::{Lever, Point3, Real, poison};

/// The local curvature lever arm of `s` at `p` (`implicit`'s module
/// docs): the chart's own length scale, `f64::MAX` for a plane (the practical
/// `min` identity — see those docs for why not `+∞`), poison for
/// [`Surface::Nurbs`].
///
/// Per kind: sphere/cylinder — the radius; cone — the radial distance
/// ρ of `p` from the axis; torus — the tube radius `r`. It is the scale
/// the implicit forms are normalized by (`|∇F| − 1` is the elevation
/// over it for all four), which is how its readers use it: to meter a
/// dimensionless residual or a relative curvature as a length at the
/// chart's own scale (`face_normal`'s on-chart certificate, the
/// dihedral fold, the contact and SSI jet checks). Each value is a
/// principal radius of curvature at `p` (the torus's along its
/// meridian), so it is minted as a curvature arm
/// ([`Lever::curvature_radius`]).
///
/// **It is NOT a bound on the curvature on a fat torus.** On a ring
/// with `R < 2r` the inner equator bends at `1/(R − r)`, harder than
/// the tube's `1/r`. A reader that charges a SAGITTA against the
/// tightest bend wants [`crate::min_radius_of_curvature`] instead, and the two
/// must not be swapped: a smaller value here LOOSENS the readers above
/// (their margins shrink toward Zero), while a smaller radius of
/// curvature tightens a sagitta charge.
pub fn curvature_lever_arm<T: Real>(s: &Surface<T>, p: Point3<T>) -> Lever<T> {
    Lever::curvature_radius(principal_radius(s, p))
}

/// **A spline chart's curvature arm at a jet of it**, within `extent`:
/// the radius of its largest principal curvature there
/// ([`crate::shape_operator::max_principal_curvature`]) folded with the
/// extent ([`Lever::within_curvature`]), the pointwise counterpart of
/// [`curvature_lever_arm`]'s per-kind radius, which the two agree with on
/// a sphere or a cylinder. A flat jet reads the extent; a singular chart
/// reads poison. The one spelling of a chart's arm at a jet: the station
/// reader's ([`crate::dihedral`]) at the session box, a placed foot's
/// ([`crate::dihedral_side::chart_normal_at`]) at the faces' reach.
pub(crate) fn chart_jet_arm<T: Real>(jet: &geom::SurfaceJet<T>, extent: Lever<T>) -> Lever<T> {
    extent.within_curvature(crate::shape_operator::max_principal_curvature(jet))
}

/// **The principal radius [`curvature_lever_arm`] levers at, as a
/// length**: a cone's parallel radius at `p` ([`parallel_radius`]), any
/// other surface's uniform radius ([`uniform_radius`]).
#[must_use]
pub(crate) fn principal_radius<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    match s {
        Surface::Cone { .. } => parallel_radius(s, p),
        _ => uniform_radius(s),
    }
}

/// **An analytic face's curvature arm bounded over an edge**, from below
/// and from above: [`curvature_lever_arm`] at every point of `carrier`
/// over `span`. A uniform arm where the face's is the same at every point
/// ([`uniform_curvature_arm`]); a cone's parallel radius, the carrier's
/// distance from its axis ([`crate::contact::parallel_radii_along`]),
/// except along a ruling, where the cone's normal is one vector and the
/// cone bounds no arm, as a plane does.
/// `None` for a spline face, or a cone along a carrier that is neither a
/// line nor a conic.
#[must_use]
pub(crate) fn arms_along<T: geom_core::Decide>(
    s: &Surface<T>,
    carrier: &Curve3<T>,
    span: (T, T),
) -> Option<(Lever<T>, Lever<T>)> {
    match *s {
        Surface::Nurbs(_) | Surface::Approx(_) => None,
        // Along a ruling the cone's normal holds still, as a plane's does:
        // its parallel's bend levers no turn of the dihedral along the
        // edge, which the apex does not close, so it bounds no arm there.
        Surface::Cone { .. } if matches!(carrier, Curve3::Line(_)) => {
            let flat = Lever::curvature_radius(T::from_f64(f64::MAX));
            Some((flat, flat))
        }
        Surface::Cone { frame, .. } => {
            let (lo, hi) = crate::contact::parallel_radii_along(
                (frame.origin(), frame.axis()),
                carrier,
                span,
            )?;
            Some((Lever::curvature_radius(lo), Lever::curvature_radius(hi)))
        }
        _ => {
            let arm = uniform_curvature_arm(s);
            Some((arm, arm))
        }
    }
}

/// K name: whether a spline chart's arm read at a point of an edge covers
/// a stretch of the edge ([`chart_arm_over`]): the arm past the
/// stretch's farthest reach from the point.
pub const CHART_ARM_COVERS: &str = "chart_arm_covers";

/// How many times [`chart_arm_over`] halves a stretch the arm read at its
/// middle does not cover.
const CHART_ARM_HALVINGS: u8 = 6;

/// **A spline chart's curvature arm bounded from below over an edge**:
/// `read` (the lane's [`crate::NurbsLane::chart_arm`]) at the middle of
/// `carrier` over `span`, which bounds the chart's principal curvatures
/// on every cell within that arm of the point, so the arm bounds the
/// chart's own at every point of the face that near; it stands for the
/// stretch where it is decided past the length of the carrier from the
/// middle to either end (`"chart_arm_covers"`), the carrier within the
/// band of the face. A stretch it does not cover is halved, up to
/// [`CHART_ARM_HALVINGS`] times. `None` where a read refuses or a stretch
/// stays uncovered.
#[must_use]
pub(crate) fn chart_arm_over<T: geom_core::Decide>(
    read: crate::ArmReader<T>,
    chart: &NurbsSurface<T>,
    carrier: &Curve3<T>,
    span: (T, T),
    reach: Lever<T>,
    band: geom_core::Band,
) -> Option<Lever<T>> {
    fn over<T: geom_core::Decide>(
        read: crate::ArmReader<T>,
        (chart, carrier): (&NurbsSurface<T>, &Curve3<T>),
        (a, b): (T, T),
        reach: T,
        depth: u8,
        band: geom_core::Band,
    ) -> Option<T> {
        let m = geom::mid_param(a, b);
        // from_computed: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — chart_arm_over:
        //   the lane's f64 arm entering T
        let arm = T::from_computed(read(chart, carrier.eval(m), reach).ok()?);
        let far = geom::carrier_speed::length_hi(carrier, a, m)
            .max(geom::carrier_speed::length_hi(carrier, m, b));
        if crate::dihedral::decide_positive(
            CHART_ARM_COVERS,
            geom_core::Margin::of(arm - far),
            band,
        )
        .is_ok()
        {
            return Some(arm);
        }
        let depth = depth.checked_sub(1)?;
        let halves = (chart, carrier);
        Some(over(read, halves, (a, m), reach, depth, band)?.min(over(
            read,
            halves,
            (m, b),
            reach,
            depth,
            band,
        )?))
    }
    over(
        read,
        (chart, carrier),
        span,
        reach.length(),
        CHART_ARM_HALVINGS,
        band,
    )
    .map(Lever::curvature_radius)
}

/// **A circle's curvature arm**: its radius, the arm of a turn of its
/// plane or along it.
#[must_use]
pub fn circle_curvature_arm<T: Real>(circle: &Circle<T>) -> Lever<T> {
    Lever::curvature_radius(circle.radius())
}

/// **`arm`, no longer than `carrier`'s radius of curvature at `t`**:
/// the lesser of the two, `κ = |C′ × C″| / |C′|³` read off the carrier's
/// own derivatives there. A straight carrier (`κ = 0`) reads `arm`.
#[must_use]
pub fn within_carrier_bend<T: SpanLocate>(arm: Lever<T>, carrier: &Curve3<T>, t: T) -> Lever<T> {
    let (d1, d2) = (carrier.deriv(t), carrier.deriv2(t));
    arm.within_curvature(d1.cross(d2).norm() / d1.norm().powi(3))
}

/// **A surface's curvature arm where it is the same at every point**
/// ([`curvature_lever_arm`] with no point to read at): a sphere's or a
/// cylinder's radius, a torus's or a spindle's tube radius, `f64::MAX`
/// for a plane. Poison for a cone, whose arm is its parallel's radius
/// through the point read, and for a spline.
#[must_use]
pub fn uniform_curvature_arm<T: Real>(s: &Surface<T>) -> Lever<T> {
    Lever::curvature_radius(uniform_radius(s))
}

/// **The radius [`uniform_curvature_arm`] levers at, as a length.**
#[must_use]
fn uniform_radius<T: Real>(s: &Surface<T>) -> T {
    match *s {
        Surface::Plane { .. } => T::from_f64(f64::MAX),
        Surface::Sphere { radius, .. } | Surface::Cylinder { radius, .. } => radius.get(),
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (_, minor_radius) = s.revolved_radii();
            minor_radius
        }
        // A spline has no implicit form, and its stand-in no closed arm
        // to lend.
        Surface::Cone { .. } | Surface::Nurbs(_) | Surface::Approx(_) => poison(),
    }
}

/// **The radius of `s`'s parallel through `p`**: `p`'s distance from the
/// surface's own axis ([`Surface::axis_line`]), the arm of a turn about
/// that axis at `p`, and a cone's whole arm ([`curvature_lever_arm`]).
/// On a torus it is the scale its azimuthal sections bend at, which the
/// tube radius does not bound. Poison for a surface with no axis.
#[must_use]
pub fn parallel_curvature_arm<T: Real>(s: &Surface<T>, p: Point3<T>) -> Lever<T> {
    Lever::curvature_radius(parallel_radius(s, p))
}

/// **The radius of `s`'s parallel through `p`, as a length**: the size
/// [`parallel_curvature_arm`] levers at, for a reader that wants the
/// radius itself (a cone's radius of curvature toward its inside,
/// [`principal_radius`]).
#[must_use]
pub(crate) fn parallel_radius<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    s.axis_line().map_or_else(poison, |axis| axis.distance(p))
}

/// **A spline chart's curvature arm at `p` over `reach`, from below**:
/// the certified lower bound `lane` reads on the chart's length scale
/// there ([`crate::NurbsLaneOf::chart_arm`]). Poison where the scalar has
/// no lane (`None`) or the lane reads no bound, which a reading levered
/// at it escalates.
#[must_use]
pub fn chart_curvature_arm<T: Real>(
    lane: Option<impl crate::NurbsLaneOf<T>>,
    chart: &NurbsSurface<T>,
    p: Point3<T>,
    reach: Lever<T>,
) -> Lever<T> {
    // from_computed: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — chart_curvature_arm:
    //   the lane's f64 arm entering Lever<T>
    Lever::curvature_radius(
        lane.and_then(|lane| lane.chart_arm(chart, p, reach.length()).ok())
            .map_or_else(poison, T::from_computed),
    )
}
