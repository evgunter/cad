//! **An `Intersection`'s crossing between its samples is read over its
//! span** (C2's limb 3, C7). Every lane that certifies the class reads
//! the surfaces' transversality at its samples, and a sample proves it
//! only where it stands. Each row here is an edge whose samples all read
//! transversal while the surfaces turn tangent between two of them, so
//! the refusal is the span's reading: the analytic lane's contact over
//! the whole edge, or a spline lane's uniqueness tube.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{
    CertCheck, CertifyError, CurveSelector, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec,
    NurbsLane, PlaneNurbsRefusal, SurfaceKey, SurfacePair,
};
use geom_core::lift::Embed;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use slotmap::SlotMap;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `EdgeCurve::certify` of the `Intersection` of `s1` and `s2` over
/// `carrier` on `span`, witnessed at its middle, every argument lifted to
/// `T`.
fn certify<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    (s1, s2): (&Surface<f64>, &Surface<f64>),
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
) -> Result<(), CertifyError> {
    let carrier: Curve3<T> = carrier.fixture_at(Embed);
    let (t0, t1) = (T::from_f64(t0), T::from_f64(t1));
    let mut arena: SlotMap<SurfaceKey, Surface<T>> = SlotMap::with_key();
    let (k1, k2) = (
        arena.insert(s1.fixture_at(Embed)),
        arena.insert(s2.fixture_at(Embed)),
    );
    EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(k1, k2),
                selector: CurveSelector::Witness(carrier.mid_point(t0, t1)),
            },
            carrier: carrier.clone(),
            param_start: t0,
            param_end: t1,
        },
        carrier.eval(t0),
        carrier.eval(t1),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(T::from_f64(1.0))),
        band(),
        NurbsLane::certified(),
    )
    .map(|_| ())
}

/// Each row at `f64` and at `Interval`, labelled.
fn at_both(
    pair: (&Surface<f64>, &Surface<f64>),
    carrier: &Curve3<f64>,
    span: (f64, f64),
) -> [(&'static str, Result<(), CertifyError>); 2] {
    [
        ("f64", certify::<f64>(pair, carrier, span)),
        ("Interval", certify::<Interval>(pair, carrier, span)),
    ]
}

/// **An analytic crossing that turns between its samples refuses as
/// turning** (C7). The plane bitangent to the torus `R = 2, r = 1` cuts it
/// in two Villarceau circles, which cross where the plane touches the
/// torus. Along one circle the faces' crossing changes sign there, at
/// `θ = −asin(r/R)`. An arc through that point, none of whose samples
/// lands on it, reads transversal at every sample, and the contact read
/// over the whole edge finds the turn. The same circle short of the
/// point certifies.
///
/// Red against: the contact over the whole edge left unread for a
/// crossing (`edge_contact` answering `Ok` for an `Intersection`).
#[test]
fn a_villarceau_arc_through_the_planes_touch_refuses_as_turning() {
    let (big, small) = (2.0_f64, 1.0_f64);
    let alpha = (small / big).asin();
    let normal = Vec3::new(-alpha.sin(), 0.0, alpha.cos());
    let along = Vec3::new(alpha.cos(), 0.0, alpha.sin());
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, along),
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, small, Tol::witness()),
    };
    let circle = Curve3::circle(
        Point3::new(0.0, small, 0.0),
        normal,
        geom_core::Size::fixture(big),
        along,
    );
    for (scalar, got) in at_both((&plane, &torus), &circle, (-alpha - 0.33, -alpha + 0.5)) {
        assert!(
            matches!(got, Err(CertifyError::ContactTurns { .. })),
            "{scalar}: through the touch: {got:?}"
        );
    }
    for (scalar, got) in at_both((&plane, &torus), &circle, (-alpha + 0.1, -alpha + 0.5)) {
        assert!(got.is_ok(), "{scalar}: short of the touch: {got:?}");
    }
}

/// A bilinear chart through four corners, `control[iu * 2 + iv]`.
fn bilinear(corners: [Point3<f64>; 4]) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(k.clone(), k, corners.to_vec(), vec![1.0; 4]).unwrap(),
    ))
}

/// The diagonal `(0.1, 0.1, 0) + t·(0.6, 0.8, 0)` of the plane `z = 0`.
fn diagonal() -> Curve3<f64> {
    Curve3::line(
        Point3::new(0.1, 0.1, 0.0),
        geom::stated_direction(Vec3::new(0.6, 0.8, 0.0)),
    )
}

/// **A bilinear wall ruled through the diagonal**, its ruling at `t`
/// running from `ẑ + 0.3·n` at `t = −0.1` to `k·ẑ + 0.3·n` at
/// `t = 1.1`, `n` the plane's direction square to the diagonal. Where
/// the ruling's rise passes zero the wall lies flat on `z = 0` and its
/// crossing with the plane changes sign: at `t = 0.5` for `k = −1`, and
/// nowhere on the chart for `k = ½`.
fn ruled_wall(k: f64) -> Surface<f64> {
    let at = |t: f64| Point3::new(0.1 + 0.6 * t, 0.1 + 0.8 * t, 0.0);
    let n = Vec3::new(0.8, -0.6, 0.0);
    let (d0, d1) = (Vec3::unit_z() + n * 0.3, Vec3::unit_z() * k + n * 0.3);
    bilinear([
        at(-0.1) - d0 * 0.5,
        at(-0.1) + d0 * 0.5,
        at(1.1) - d1 * 0.5,
        at(1.1) + d1 * 0.5,
    ])
}

/// A spline lane's uniqueness tube refused the edge: its transversality
/// clearance escalated, or decided across the band.
fn on_the_tube(got: &Result<(), CertifyError>) -> bool {
    matches!(
        got,
        Err(CertifyError::Escalated {
            check: CertCheck::TransversalityTube,
            ..
        }) | Err(CertifyError::PlaneNurbs(
            PlaneNurbsRefusal::TubeStraddles { .. }
        ))
    )
}

/// **A spline lane's crossing between its samples is its tube's** (C2's
/// limb 3). The wall ruled through the diagonal turns past square to
/// `z = 0` at `t = 0.5`, and the diagonal over `[0.42, 0.61]` runs through
/// that point between the lanes' samples. Against the plane `z = 0` (the
/// residual × NURBS lane's chart tube) and against a flat bilinear chart
/// on it (the NURBS × NURBS lane's two-chart tube), every sample reads
/// transversal, since the per-sample refusal comes first and does not
/// fire, and the tube refuses. Short of the turn, the plane's edge
/// certifies; the two-chart tube certifies the same diagonal on the
/// wall that twists without turning (`k = ½`), and proves no one arc on
/// the wall that turns, wherever on it the edge runs.
///
/// Red against: either tube's transversality, or the tube itself, not
/// read at rest.
#[test]
fn a_spline_edge_through_a_turn_between_its_samples_refuses_on_its_tube() {
    let turning = ruled_wall(-1.0);
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.5, 0.5, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let flat = bilinear([
        Point3::new(-0.1, -0.1, 0.0),
        Point3::new(-0.1, 1.1, 0.0),
        Point3::new(1.1, -0.1, 0.0),
        Point3::new(1.1, 1.1, 0.0),
    ]);
    let line = diagonal();
    for (lane, partner) in [("plane × NURBS", &plane), ("NURBS × NURBS", &flat)] {
        for (scalar, got) in at_both((partner, &turning), &line, (0.42, 0.61)) {
            assert!(
                on_the_tube(&got),
                "{lane}, {scalar}: through the turn: {got:?}"
            );
        }
    }
    for (scalar, got) in at_both((&plane, &turning), &line, (0.0, 0.4)) {
        assert!(
            got.is_ok(),
            "plane × NURBS, {scalar}: short of the turn: {got:?}"
        );
    }
    for (scalar, got) in at_both((&flat, &ruled_wall(0.5)), &line, (0.0, 0.4)) {
        assert!(
            got.is_ok(),
            "NURBS × NURBS, {scalar}: a wall that twists: {got:?}"
        );
    }
}
