//! **A spline edge at the sweep's curved arm** ([`super::spline_wall_event`]):
//! the curve × face table's ring-composite arm read against a cylinder,
//! a sphere, a cone and a torus face.
//!
//! The operand `A` is a planar sheet bounded by one quadratic NURBS edge
//! and the chord back ([`spline_sheet`]); `B` is one wall face. `A`'s
//! direction of the sweep runs directly (`planar_lane_carrier_rows`), so
//! the rows read what the curved arm does with the spline: where it
//! split the edge, which contact it recorded, or what it refused.
//!
//! The oracles are closed forms, never the kernel's evaluator: each net's
//! Bernstein form, and each surface's distance in its own terms, with a
//! crossing located by bisecting that closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::planar_lane_carrier_rows::{on_face, sweep_a};
use crate::boolean::{BooleanError, CoverSide, GluedPairs, Operand};
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, fresh_keyed_body, set_sheet_sense};
use crate::{Body, EdgeKey, FaceKey};
use geom::Curve3;
use geom_brep::roots::Unsettled;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::{Point3, Sign, Tol, Vec3};

/// A planar sheet bounded by the quadratic NURBS edge on `control`
/// (weights `weights`) and the chord back from its last point to its
/// first. `normal` is the sheet's plane normal, chosen so the net bulges
/// to `normal × (last − first)`'s side, the side the chord leaves the
/// face on. The sheet, its face, and its spline edge.
pub(super) fn spline_sheet(
    control: [Point3<f64>; 3],
    weights: [f64; 3],
    normal: Vec3<f64>,
) -> (Body<f64>, FaceKey, EdgeKey) {
    spline_sheet_on(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0], &control, &weights, normal)
}

/// [`spline_sheet`] on a quadratic NURBS edge of any clamped `knots`.
pub(super) fn spline_sheet_on(
    knots: &[f64],
    control: &[Point3<f64>],
    weights: &[f64],
    normal: Vec3<f64>,
) -> (Body<f64>, FaceKey, EdgeKey) {
    spline_sheet_at(knots, control, weights, normal)
}

/// [`spline_sheet_on`] at the scalar `T`, every number entered as a
/// constant.
fn spline_sheet_at<T: geom_core::Decide + crate::props::AtRestPolicy>(
    knots: &[f64],
    control: &[Point3<f64>],
    weights: &[f64],
    normal: Vec3<f64>,
) -> (Body<T>, FaceKey, EdgeKey) {
    let at = |p: Point3<f64>| p.map(T::from_f64);
    spline_sheet_placed(knots, control, weights, normal, at)
}

/// [`spline_sheet_on`] at the scalar `T`, its points placed by the
/// translation `at`, on an edge of the degree its net says.
fn spline_sheet_placed<T: geom_core::Decide + crate::props::AtRestPolicy>(
    knots: &[f64],
    control: &[Point3<f64>],
    weights: &[f64],
    normal: Vec3<f64>,
    at: impl Fn(Point3<f64>) -> Point3<T>,
) -> (Body<T>, FaceKey, EdgeKey) {
    let tol = Tol::witness();
    let along = |v: Vec3<f64>| v.map(T::from_f64);
    let (p0, p1) = (control[0], control[control.len() - 1]);
    let u_ref = (p1 - p0) / (p1 - p0).norm();
    let v_ref = normal.cross(u_ref);
    let degree = knots.len() - control.len() - 1;
    let kv = || geom_core::spline::KnotVector::clamped(knots.to_vec(), degree).unwrap();
    let net = geom::NurbsCurve3::new(
        geom_core::spline::Knots::from(kv()).fixture_at(T::from_f64),
        control.iter().map(|&p| at(p)).collect(),
        weights.iter().map(|&w| T::from_f64(w)).collect(),
    )
    .unwrap();
    let image = geom::NurbsCurve2::new(
        kv(),
        control
            .iter()
            .map(|&p| geom_core::Point2::new((p - p0).dot(u_ref), (p - p0).dot(v_ref)))
            .collect(),
        weights.to_vec(),
    )
    .unwrap();
    let mut body = fresh_keyed_body::<T>();
    let seed = body.mvfs(at(p0), geom_brep::FaceSense::ALONG).unwrap();
    let plane = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Plane {
                    frame: geom::Frame::new(at(p0), along(normal), along(u_ref)),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(p1),
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Chart {
                    surface: plane,
                    // A stated net: a fit is made only by the fitted lane's door.
                    image: Some(geom_brep::Pcurve::General(std::sync::Arc::new(
                        image.fixture_at(T::from_f64),
                    ))),
                    wrap: false,
                    declared: None,
                },
                carrier: Curve3::Nurbs(std::sync::Arc::new(net)),
                param_start: T::from_f64(knots[0]),
                param_end: T::from_f64(knots[knots.len() - 1]),
            },
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: e.he_minus,
            he2: e.he_plus,
        },
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(plane),
            carrier: Curve3::Line(geom::Line {
                origin: at(p1),
                dir: geom_core::UnitVec3::squared(along(-u_ref)),
            }),
            param_start: T::zero(),
            param_end: T::from_f64((p1 - p0).norm()),
        },
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )
    .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let face = body.faces().map(|(k, _)| k).next().unwrap();
    (body, face, e.edge)
}

/// The quadratic Bernstein form of a non-rational net at `t`.
fn bernstein(control: [Point3<f64>; 3], t: f64) -> Point3<f64> {
    let [a, b, c] = control.map(|p| p - Point3::origin());
    Point3::origin() + a * (1.0 - t).powi(2) + b * (2.0 * t * (1.0 - t)) + c * (t * t)
}

/// The root of `f` in `[lo, hi]`, where `f` changes sign, by bisection.
fn root(f: impl Fn(f64) -> f64, (mut lo, mut hi): (f64, f64)) -> f64 {
    assert!(f(lo) * f(hi) < 0.0, "the oracle brackets a root");
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(lo) * f(mid) <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    0.5 * (lo + hi)
}

/// A wall of the cylinder of `radius` about `z` through the origin over
/// azimuths `seam + [0, width]` and heights `zs`, and its face, the
/// patch; its lamina twin is the rest of the cylinder.
fn wall(radius: f64, seam: f64, width: f64, zs: (f64, f64)) -> (Body<f64>, FaceKey) {
    wall_at(radius, seam, width, zs)
}

/// [`wall`] at the scalar `T`.
fn wall_at<T: geom_core::Decide + crate::props::AtRestPolicy>(
    radius: f64,
    seam: f64,
    width: f64,
    zs: (f64, f64),
) -> (Body<T>, FaceKey) {
    let mut b = Body::<T>::new();
    let frame = CylFrame {
        u_ref: Vec3::new(seam.cos(), seam.sin(), 0.0),
        ..CylFrame::canonical(radius)
    };
    let face = cyl_wall_sheet(&mut b, frame, (0.0, width), zs, Tol::witness());
    set_sheet_sense(&mut b, face, geom_brep::FaceSense::AGAINST, Tol::witness());
    (b, face)
}

/// Whether `got` holds a point within `1e-9` of each of `want`, and no
/// other.
fn lands_at(got: &[Point3<f64>], want: &[Point3<f64>]) -> bool {
    let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
    got.iter().all(|&p| want.iter().any(|&q| near(p, q)))
        && want.iter().all(|&q| got.iter().any(|&p| near(p, q)))
}

/// The arc from the origin through `(1, 2, 0)` to `(2, 0, 0)`:
/// `(2t, 4t(1 − t), 0)`.
const ARC: [Point3<f64>; 3] = [
    Point3::new(0.0, 0.0, 0.0),
    Point3::new(1.0, 2.0, 0.0),
    Point3::new(2.0, 0.0, 0.0),
];

/// Where [`ARC`] leaves the cylinder or sphere of `radius` about the
/// origin: its distance from the `z` axis is `√(4t² + 16t²(1 − t)²)`,
/// rising from 0 past 1.
fn arc_leaves(radius: f64) -> Point3<f64> {
    let rho2 = |t: f64| 4.0 * t * t + 16.0 * (t * (1.0 - t)).powi(2) - radius * radius;
    bernstein(ARC, root(rho2, (0.0, 0.5)))
}

/// **A spline leaving a cylinder wall is split where it crosses it**,
/// and the point lands in the wall: at azimuth `0.96`, inside its window
/// `[0.5, 1.5]`.
#[test]
fn a_spline_leaving_a_cylinder_wall_is_split_where_it_crosses() {
    let at = arc_leaves(1.0);
    let (a, _, _) = spline_sheet(ARC, [1.0; 3], Vec3::unit_z());
    let (b, face) = wall(1.0, 0.5, 1.0, (-1.0, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(lands_at(&got, &[at]), "on the wall at {at:?}: {got:?}");
}

/// **A crossing outside the wall's trim is a sibling face's.** The same
/// spline against the window `[1.2, 1.9]`, which the spline's box meets
/// but its crossing, at azimuth `0.96`, is outside: no event, and no
/// refusal.
#[test]
fn a_crossing_outside_the_walls_trim_is_no_event_here() {
    let at = arc_leaves(1.0);
    let azimuth = at.y.atan2(at.x);
    assert!(
        !(1.2..=1.9).contains(&azimuth),
        "the oracle crossing is off the window: {azimuth}"
    );
    let (a, _, _) = spline_sheet(ARC, [1.0; 3], Vec3::unit_z());
    let (b, face) = wall(1.0, 1.2, 0.7, (-1.0, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(got.is_empty(), "nothing on the wall: {got:?}");
}

/// **A spline leaving a sphere's zone is split where it crosses it.**
#[test]
fn a_spline_leaving_a_sphere_zone_is_split_where_it_crosses() {
    let at = arc_leaves(1.0);
    let (a, _, _) = spline_sheet(ARC, [1.0; 3], Vec3::unit_z());
    let (b, face) =
        crate::boxes::sphere_rect_rows::sphere_zone_sheet((0.5, 1.5), (-0.5, 0.5), Tol::witness());
    let got = on_face(sweep_a(&a, &b), face);
    assert!(lands_at(&got, &[at]), "on the zone at {at:?}: {got:?}");
}

/// **An end of the spline on the wall is that end's incidence.** The
/// arc ends at `(2, 0, 0)` on the cylinder of radius 2, inside the window
/// about azimuth `0`, and runs inside it before: the arm reads the end
/// through the vertex door and records it, rather than refuse.
#[test]
fn a_spline_ending_on_a_wall_records_its_end() {
    let rho2 = |t: f64| 4.0 * t * t + 16.0 * (t * (1.0 - t)).powi(2);
    assert!(
        (1..100).all(|i| rho2(f64::from(i) / 100.0) < 4.0),
        "the oracle runs inside the wall before its end"
    );
    let (a, _, _) = spline_sheet(ARC, [1.0; 3], Vec3::unit_z());
    let (b, face) = wall(2.0, -0.5, 1.0, (-1.0, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(
        lands_at(&got, &[Point3::new(2.0, 0.0, 0.0)]),
        "the end on the wall: {got:?}"
    );
}

/// **The first crossing the torus face holds is the pierce; one outside
/// its trim is a sibling face's.** The spline `(1 + 2t, 1.2t(1 − t), 0)`
/// runs from the torus's hole out past it, crossing the tube (`R = 2`,
/// `r = ½`) where its distance from the axis is `1.5` and `2.5`. The
/// face is the tube's outer part about azimuth `0`, `|v| ≤ 1.2`, so the
/// first crossing, on the inner equator, is outside it, and the second
/// lands in it.
#[test]
fn a_spline_through_a_torus_tube_pierces_its_outer_face() {
    let control = [
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(2.0, 0.6, 0.0),
        Point3::new(3.0, 0.0, 0.0),
    ];
    let rho2 = |t: f64| (1.0 + 2.0 * t).powi(2) + (1.2 * t * (1.0 - t)).powi(2);
    let at = bernstein(control, root(|t| rho2(t) - 6.25, (0.5, 1.0)));
    let (a, _, _) = spline_sheet(control, [1.0; 3], Vec3::unit_z());
    let seam = -0.5f64;
    let (mut b, face) = crate::boxes::tests::torus_wall(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::new(seam.cos(), seam.sin(), 0.0),
        2.0,
        0.5,
        (0.0, 1.0),
        (-1.2, 1.2),
    );
    twin_on_the_carrier(&mut b, face);
    // The chord back crosses the outer equator at azimuth 0, in the face.
    let chord = Point3::new(2.5, 0.0, 0.0);
    let got = on_face(sweep_a(&a, &b), face);
    assert!(
        lands_at(&got, &[at, chord]),
        "on the outer face at {at:?} and {chord:?}: {got:?}"
    );
}

/// The spline in the plane `x = 0` from `(0, 0, z0)` up through
/// `(0, 1, z0 + 2)` to `(0, 2, z0)`: `(0, 2t, z0 + 4t(1 − t))`.
fn rising(z0: f64) -> [Point3<f64>; 3] {
    [
        Point3::new(0.0, 0.0, z0),
        Point3::new(0.0, 1.0, z0 + 2.0),
        Point3::new(0.0, 2.0, z0),
    ]
}

/// The upper nappe's wall of the right cone about `z` with its apex at
/// the origin, over azimuths `[1, 2]` and heights `[0.1, 2]`. The
/// fixture's face, its sense `true`, is the rest of the cone, and its
/// twin the patch: the body and the patch.
fn upper_cone() -> (Body<f64>, FaceKey) {
    let alpha = core::f64::consts::FRAC_PI_4;
    let (mut b, rest) = crate::boxes::tests::cone_wall(alpha, 1.0, 2.0, 0.1, 2.0);
    let patch = twin_on_the_carrier(&mut b, rest);
    (b, patch)
}

/// Puts `face`'s lamina twin, which the wall fixtures leave pending,
/// on `face`'s carrier under sense `true`, and
/// returns it.
fn twin_on_the_carrier(b: &mut Body<f64>, face: FaceKey) -> FaceKey {
    let carrier = b.proven_face(face).surface().unwrap().clone();
    let twin = b.faces().map(|(k, _)| k).find(|&k| k != face).unwrap();
    b.lifting_rechart_refusals_for_tests(|b| {
        b.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                carrier,
                twin,
                geom_brep::FaceSense::ALONG,
            )],
            &[],
            Tol::witness(),
        )
    })
    .unwrap();
    twin
}

/// **A crossing on the cone face's own nappe pierces it.** [`rising`]
/// from `z0 = 0.2` starts on the axis inside the upper nappe and leaves
/// it where its distance from the axis, `2t`, meets its height.
#[test]
fn a_spline_leaving_a_cone_on_its_faces_nappe_pierces_it() {
    let control = rising(0.2);
    let t = root(|t| 2.0 * t - (0.2 + 4.0 * t * (1.0 - t)), (0.0, 1.0));
    let at = bernstein(control, t);
    assert!(
        at.z > 0.1 && at.z < 2.0,
        "the oracle lands in the window: {at:?}"
    );
    let (a, _, _) = spline_sheet(control, [1.0; 3], Vec3::unit_x());
    let (b, face) = upper_cone();
    // The chord back, at height 0.2, leaves the cone where `y = 0.2`.
    let chord = Point3::new(0.0, 0.2, 0.2);
    let got = on_face(sweep_a(&a, &b), face);
    assert!(
        lands_at(&got, &[at, chord]),
        "on the cone at {at:?} and {chord:?}: {got:?}"
    );
}

/// **A crossing on the far nappe is not the face's.** [`rising`] from
/// `z0 = −½` starts on the axis inside the lower nappe and crosses it
/// once, at `2t = ½ − 4t(1 − t)`, below the apex; it then stays outside
/// the double cone, its box reaching the upper face's. The crossing is
/// the double cone's, told off the face's nappe: no event, no refusal.
#[test]
fn a_spline_crossing_the_far_nappe_is_no_event_on_the_cone_face() {
    let control = rising(-0.5);
    let t = root(|t| 2.0 * t + (-0.5 + 4.0 * t * (1.0 - t)), (0.0, 0.25));
    assert!(
        bernstein(control, t).z < 0.0,
        "the oracle crosses below the apex"
    );
    assert!(
        (1..100)
            .map(|i| bernstein(control, f64::from(i) / 100.0))
            .filter(|p| p.y > 2.0 * t)
            .all(|p| p.y > p.z.abs()),
        "the oracle stays outside the double cone after it"
    );
    let (a, _, _) = spline_sheet(control, [1.0; 3], Vec3::unit_x());
    let (b, face) = upper_cone();
    let got = on_face(sweep_a(&a, &b), face);
    assert!(got.is_empty(), "nothing on the cone: {got:?}");
}

/// **A spline lying on the wall refuses as a tangency.** The rational
/// quarter circle from `(1, 0, 0)` to `(0, 1, 0)` lies on the unit
/// cylinder: the composite is zero along it, and the face holds it.
#[test]
fn a_spline_lying_on_a_wall_refuses_as_a_tangency() {
    let control = [
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
    ];
    let (a, _, edge) = spline_sheet(
        control,
        [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        -Vec3::unit_z(),
    );
    let (b, _) = wall(1.0, -0.3, 2.2, (-1.0, 1.0));
    match sweep_a(&a, &b) {
        Err(BooleanError::SplineCrossingUnsettled {
            operand: Operand::A,
            edge: e,
            face_of: Operand::B,
            why: Unsettled::Tangency,
            ..
        }) => assert_eq!(e, edge, "the refusal names the spline"),
        other => panic!("the spline lies on the wall: {other:?}"),
    }
}

/// The spline in the plane `y = 1`, tangent to the unit cylinder about
/// `z` along its ruling at azimuth `π/2`: `(t − ½, 1, 2t(1 − t) − ½)`
/// from `(−½, 1, −½)` up through `(0, 1, ½)` to `(½, 1, −½)`. It meets
/// the ruling at `t = ½`, at `(0, 1, 0)`, touching the cylinder there
/// from outside. The chord back runs at `z = −½`, below the wall.
const TANGENT: [Point3<f64>; 3] = [
    Point3::new(-0.5, 1.0, -0.5),
    Point3::new(0.0, 1.0, 0.5),
    Point3::new(0.5, 1.0, -0.5),
];

/// The unit wall about azimuth `π/2` over heights `[−0.3, 1]`, clear of
/// the tangent sheet's chord.
fn tangent_wall() -> (Body<f64>, FaceKey) {
    wall(1.0, 1.0, 1.2, (-0.3, 1.0))
}

/// **A spline touching the wall inside the face escalates, located at
/// the edge and the face**, when no declaration covers it: the arm reads
/// the touch in the band's gap, where it cannot tell it from two
/// crossings, and the face holds it.
#[test]
fn an_uncovered_spline_touching_a_wall_escalates() {
    assert!(
        bernstein(TANGENT, 0.5).z.abs() < 1e-15,
        "the oracle touches at (0, 1, 0)"
    );
    let (a, _, edge) = spline_sheet(TANGENT, [1.0; 3], -Vec3::unit_y());
    let (b, _) = tangent_wall();
    match sweep_a(&a, &b) {
        Err(BooleanError::CurvedPierceEscalated { edge: e, diag, .. }) => {
            assert_eq!(e, edge, "located at the spline");
            assert_eq!(
                diag.predicate,
                Some(geom_brep::CompositeRead::PastTheBand.key()),
                "the composite's reading escalates"
            );
        }
        other => panic!("the spline touches the wall: {other:?}"),
    }
}

/// **A touch of the wall outside the face is no event there.** The
/// spline `(t − ½, 1, …)` in the tangent plane `y = 1`, from
/// `(−½, 1, −½)` through `(0, 1, −0.4)` to `(½, 1, ½)`, meets the ruling
/// `x = 0` at height `−0.2`, below the wall's window `[0.1, 1]`, which its
/// box reaches. The composite reads the touch in the band's gap;
/// localized, it is certified off the face. The chord back touches
/// the ruling at height 0, below the window too.
#[test]
fn a_spline_touching_a_wall_below_the_face_is_no_event() {
    let control = [
        Point3::new(-0.5, 1.0, -0.5),
        Point3::new(0.0, 1.0, -0.4),
        Point3::new(0.5, 1.0, 0.5),
    ];
    assert!(
        (bernstein(control, 0.5) - Point3::new(0.0, 1.0, -0.2)).norm() < 1e-15,
        "the oracle touches the ruling at height −0.2"
    );
    let (a, _, _) = spline_sheet(control, [1.0; 3], Vec3::unit_y());
    let (b, face) = wall(1.0, 1.0, 1.2, (0.1, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(got.is_empty(), "nothing on the wall: {got:?}");
}

/// [`sweep_a`] under `declared`.
pub(super) fn sweep_declared(
    a: &Body<f64>,
    b: &Body<f64>,
    declared: &GluedPairs<f64>,
) -> Result<(), BooleanError> {
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut acc = super::ContactAcc::default();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(a)),
        &mut y,
        Operand::A,
        declared,
        &mut acc,
        band,
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(crate::boxes::axis_key),
        Tol::witness(),
    )
    .map(|_| ())
}

/// [`TANGENT`] moved off the wall by `delta` along `+y`, so it passes the
/// unit cylinder at distance `delta` at `t = ½`.
fn tangent_off(delta: f64) -> [Point3<f64>; 3] {
    TANGENT.map(|p| Point3::new(p.x, p.y + delta, p.z))
}

/// **A spline passing the wall inside the face at a distance in the
/// band's gap does not read clear.** Half the escalation threshold from
/// the cylinder, inside the window: the meter's lower bound on the
/// distance there is below `escalate`, so no piece about the near point
/// reads past the band, and the arm refuses rather than answer no event.
/// Reds a meter that divides by less than an upper bound on the divisor
/// (a quartered divisor, or its lower end).
#[test]
fn a_spline_passing_the_wall_in_the_gap_does_not_read_clear() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let delta = 0.5 * band.escalate();
    let control = tangent_off(delta);
    let (a, _, _) = spline_sheet(control, [1.0; 3], -Vec3::unit_y());
    let (b, _) = tangent_wall();
    let got = sweep_a(&a, &b);
    assert!(
        got.is_err(),
        "a pass at {delta} m, in the band's gap, inside the face, reads clear"
    );
}

/// **Under the one-sided cover the same touch is deferred to the
/// fragments.** The sheet's plane `y = 1` lies outside the cylinder,
/// which the cover certifies: the spline, with both ends off the wall on
/// that side, touches it, if at all, strictly inside. The pair lands in
/// the deferred list, not cleared.
#[test]
fn a_covered_spline_touch_lands_in_the_deferred_list() {
    let (a, _, edge) = spline_sheet(TANGENT, [1.0; 3], -Vec3::unit_y());
    let (b, face) = tangent_wall();
    let declared = cover_all(&a, &b, CoverSide::Off(Sign::Positive));
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut acc = super::ContactAcc::default();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let mut deferred = Vec::new();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(&a)),
        &mut y,
        Operand::A,
        &declared,
        &mut acc,
        band,
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut deferred,
        &crate::separating::OperandAxes::new(crate::boxes::axis_key),
        Tol::witness(),
    )
    .unwrap();
    assert!(
        deferred.iter().any(|d| d.edge == edge && d.face == face),
        "the spline × wall pair is deferred: {deferred:?}"
    );
}

/// **An end off the carrier on the side no cover admits keeps the
/// door.** The sheet lies outside the cylinder (its ends read positive),
/// but the cover certifies the negative side: the spline arm refuses.
#[test]
fn a_covered_spline_with_an_end_on_the_unadmitted_side_keeps_the_door() {
    let (a, _, edge) = spline_sheet(TANGENT, [1.0; 3], -Vec3::unit_y());
    let (b, _) = tangent_wall();
    let declared = cover_all(&a, &b, CoverSide::Off(Sign::Negative));
    match sweep_declared(&a, &b, &declared) {
        Err(BooleanError::CurvedPierceUnsupported { edge: e, .. }) => {
            assert_eq!(e, edge, "the refusal names the spline");
        }
        other => panic!("the cover contradicts the ends: {other:?}"),
    }
}

/// Every face of `a` covered against every face of `b` on `side`.
pub(super) fn cover_all(a: &Body<f64>, b: &Body<f64>, side: CoverSide) -> GluedPairs<f64> {
    let mut declared = GluedPairs::<f64>::default();
    for parent in a.faces().map(|(k, _)| k) {
        for target in b.faces().map(|(k, _)| k) {
            declared.one_sided.insert(
                (
                    super::super::tagged(Operand::A, parent),
                    super::super::tagged(Operand::B, target),
                ),
                side,
            );
        }
    }
    declared
}

/// The parabola `y = 1 − 0.8x²` in the plane `z = 0` over `x ∈ [−0.4,
/// 1.5]`, as a quadratic Bézier. Against the unit cylinder about `z` it
/// is inside the wall at its start, touches it from inside at `(0, 1)`
/// (azimuth `π/2`), and leaves it at `x = √0.6/0.8` (azimuth `0.2527`):
/// `x² + y² − 1 = x²(0.64x² − 0.6)`.
const KISS_THEN_LEAVE: [Point3<f64>; 3] = [
    Point3::new(-0.4, 0.872, 0.0),
    Point3::new(0.55, 1.48, 0.0),
    Point3::new(1.5, -0.8, 0.0),
];

/// Where [`KISS_THEN_LEAVE`] leaves the unit cylinder, from its closed
/// form.
fn kiss_leaves() -> Point3<f64> {
    let x = 0.6f64.sqrt() / 0.8;
    Point3::new(x, 1.0 - 0.8 * x * x, 0.0)
}

fn kiss_sheet() -> (Body<f64>, FaceKey, EdgeKey) {
    for (x, p) in [(-0.4, KISS_THEN_LEAVE[0]), (1.5, KISS_THEN_LEAVE[2])] {
        assert!(
            (p.y - (1.0 - 0.8 * x * x)).abs() < 1e-15 && (p.x - x).abs() < 1e-15,
            "the net's ends are the parabola's"
        );
    }
    // A quadratic's middle control point is where its end tangents meet:
    // `(x0 + x1)/2`, `1 − 0.8·x0·x1`.
    assert!(
        (KISS_THEN_LEAVE[1] - Point3::new(0.55, 1.0 + 0.8 * 0.4 * 1.5, 0.0)).norm() < 1e-15,
        "the net is the parabola"
    );
    spline_sheet(KISS_THEN_LEAVE, [1.0; 3], Vec3::unit_z())
}

/// **A spline that touches the wall off the face and leaves it through
/// the face is split where it leaves.** The wall's window is azimuths
/// `[0, 0.6]`: it holds the crossing at `0.2527` and not the touch at
/// `π/2`. The arm's refusal at the touch is a window over the touch
/// alone, read off the face, and the crossing outside it is the pierce.
/// The chord back crosses the wall at azimuth `−0.32`, off the face.
#[test]
fn a_spline_touching_the_wall_off_the_face_and_leaving_through_it_is_split() {
    let at = kiss_leaves();
    let azimuth = at.y.atan2(at.x);
    assert!(
        (0.0..=0.6).contains(&azimuth) && (at.x * at.x + at.y * at.y - 1.0).abs() < 1e-15,
        "the oracle leaves through the face: {at:?}"
    );
    let (a, _, _) = kiss_sheet();
    let (b, face) = wall(1.0, 0.0, 0.6, (-1.0, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(lands_at(&got, &[at]), "on the wall at {at:?}: {got:?}");
}

/// **The same spline against the face that holds the touch refuses.**
/// The window is azimuths `[1.2, 1.9]`: the crossing is a sibling
/// face's, and the touch, which the arm does not read, may be this
/// face's.
#[test]
fn a_spline_touching_the_wall_in_the_face_refuses_beside_a_crossing_elsewhere() {
    let (a, _, edge) = kiss_sheet();
    let (b, _) = wall(1.0, 1.2, 0.7, (-1.0, 1.0));
    // The wall is a lamina: the refusal names whichever of its two faces
    // the sweep reads first.
    match sweep_a(&a, &b) {
        Err(
            BooleanError::CurvedPierceEscalated { edge: e, .. }
            | BooleanError::SplineCrossingUnsettled { edge: e, .. },
        ) => assert_eq!(e, edge, "located at the spline"),
        other => panic!("the spline touches the face: {other:?}"),
    }
}

/// **Against a face that holds neither, the spline is no event.** The
/// window is azimuths `[2.2, 2.9]`, which the spline's box reaches.
#[test]
fn a_spline_touching_and_leaving_the_wall_off_the_face_is_no_event() {
    let (a, _, _) = kiss_sheet();
    let (b, face) = wall(1.0, 2.2, 0.7, (-1.0, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(got.is_empty(), "nothing on the wall: {got:?}");
}

/// **A crossing under a one-sided cover keeps the door, wherever it
/// lands.** [`TANGENT`] moved `0.1` into the wall crosses it twice, at
/// `x = ±√0.19`, height `2t(1 − t) − ½ = −0.31` there, below the wall's
/// window `[−0.3, 1]`; its ends stand outside, where the cover puts them.
/// The crossings are no event of this face, and they contradict the
/// cover: the frontier, naming the spline.
#[test]
fn a_covered_spline_crossing_the_wall_keeps_the_door() {
    let control = tangent_off(-0.1);
    let t = 0.5 - 0.19f64.sqrt();
    let at = bernstein(control, t);
    assert!(
        (at.x * at.x + at.y * at.y - 1.0).abs() < 1e-15 && at.z < -0.3,
        "the oracle crosses the wall below the face: {at:?}"
    );
    let (a, _, edge) = spline_sheet(control, [1.0; 3], -Vec3::unit_y());
    let (b, _) = tangent_wall();
    let declared = cover_all(&a, &b, CoverSide::Off(Sign::Positive));
    match sweep_declared(&a, &b, &declared) {
        Err(BooleanError::CurvedPierceUnsupported { edge: e, .. }) => {
            assert_eq!(e, edge, "the refusal names the spline");
        }
        other => panic!("the cover contradicts the crossing: {other:?}"),
    }
}

/// A quadratic spline in the plane `z = 0` with a crease at its middle
/// knot, where it leaves the unit cylinder about `z`: its first piece
/// runs inside the wall (its control points lie in the unit disc, the
/// last on the circle at azimuth 1), and its second outside, each leaving
/// the crease's point outward (`P₂·(P₂ − P₁) > 0`, `P₂·(P₃ − P₂) > 0`).
/// It meets the wall once, at the crease.
fn creased() -> (Body<f64>, FaceKey, EdgeKey) {
    let on_wall = Point3::new(1.0f64.cos(), 1.0f64.sin(), 0.0);
    let control = [
        Point3::new(0.2, 0.1, 0.0),
        Point3::new(0.5, 0.6, 0.0),
        on_wall,
        Point3::new(0.9, 1.3, 0.0),
        Point3::new(1.6, 0.9, 0.0),
    ];
    let radial = on_wall - Point3::origin();
    assert!(
        control[..2].iter().all(|p| p.x * p.x + p.y * p.y < 1.0)
            && radial.dot(control[2] - control[1]) > 0.1
            && radial.dot(control[3] - control[2]) > 0.1,
        "the oracle crosses the wall at the crease alone"
    );
    // The second piece, `P₂(1−s)² + 2P₃s(1−s) + P₄s²`, stays outside.
    assert!(
        (1..=100).all(|i| {
            let p = bernstein([control[2], control[3], control[4]], f64::from(i) / 100.0);
            p.x * p.x + p.y * p.y > 1.0
        }),
        "the oracle stays outside past the crease"
    );
    spline_sheet_on(
        &[0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0],
        &control,
        &[1.0; 5],
        Vec3::unit_z(),
    )
}

/// **A crossing on a crease off the face is no event there, whatever the
/// ends' sides.** The wall's window is azimuths `[0.2, 0.8]`; the crease
/// is at azimuth 1. The spline's ends stand on opposite sides of the wall
/// and the arm locates no crossing: the one there is lies in the crease's
/// window, read off the face, so the count inside it is unknown and
/// contradicts nothing. The chord back, `(0.2 + 1.4s, 0.1 + 0.8s)`,
/// crosses the wall in the face where `2.6s² + 0.72s − 0.95 = 0`, at
/// azimuth `0.507`: the one vertex on the face.
#[test]
fn a_crossing_on_a_crease_off_the_face_is_no_event() {
    let s = (-0.72 + (0.72f64 * 0.72 + 4.0 * 2.6 * 0.95).sqrt()) / 5.2;
    let chord = Point3::new(0.2 + 1.4 * s, 0.1 + 0.8 * s, 0.0);
    assert!(
        (chord.x * chord.x + chord.y * chord.y - 1.0).abs() < 1e-15
            && (0.2..=0.8).contains(&chord.y.atan2(chord.x)),
        "the oracle's chord crosses in the face: {chord:?}"
    );
    let (a, _, _) = creased();
    let (b, face) = wall(1.0, 0.2, 0.6, (-1.0, 1.0));
    let got = on_face(sweep_a(&a, &b), face);
    assert!(
        lands_at(&got, &[chord]),
        "the chord's crossing alone: {got:?}"
    );
}

/// **The same crossing in the face refuses as the crease's.** The window
/// is azimuths `[0.7, 1.4]`.
#[test]
fn a_crossing_on_a_crease_in_the_face_refuses() {
    let (a, _, edge) = creased();
    let (b, _) = wall(1.0, 0.7, 0.7, (-1.0, 1.0));
    match sweep_a(&a, &b) {
        Err(BooleanError::SplineCrossingUnsettled {
            edge: e,
            why: Unsettled::Crease,
            ..
        }) => assert_eq!(e, edge, "the refusal names the spline"),
        other => panic!("the spline crosses the face at its crease: {other:?}"),
    }
}

/// `A`'s direction of the sweep at `Dual64`, every number a constant: the
/// points at which it put a vertex of `A` on `face` of `B`, by their
/// values.
fn dual_on_face(
    a: &Body<geom_core::Dual64>,
    b: &Body<geom_core::Dual64>,
    face: FaceKey,
) -> Result<Vec<Point3<f64>>, BooleanError> {
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut acc = super::ContactAcc::default();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(a)),
        &mut y,
        Operand::A,
        &GluedPairs::default(),
        &mut acc,
        band,
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(crate::boxes::axis_key),
        Tol::witness(),
    )?;
    let contacts = acc.finish().0;
    Ok(contacts
        .on(Operand::A)
        .filter(|c| c.record.face == face)
        .map(|c| {
            x.vertex_points()
                .find_map(|(v, p)| (v == c.record.vertex).then_some(p.map(|x| x.value)))
                .expect("a contact's vertex is in the swept sheet")
        })
        .collect())
}

const ARC_KNOTS: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

/// **At a dual, a spline edge whose crossing of the carrier clears the
/// face builds**: the row above
/// ([`a_crossing_outside_the_walls_trim_is_no_event_here`]) at `Dual64`.
/// The crossing is stored through the storing door's dual side and placed
/// outside the trim; nothing refuses.
#[test]
fn at_a_dual_a_spline_crossing_outside_the_walls_trim_builds() {
    let (a, _, _) =
        spline_sheet_at::<geom_core::Dual64>(&ARC_KNOTS, &ARC, &[1.0; 3], Vec3::unit_z());
    let (b, face) = wall_at::<geom_core::Dual64>(1.0, 1.2, 0.7, (-1.0, 1.0));
    let got = dual_on_face(&a, &b, face).unwrap_or_else(|e| panic!("the sweep builds: {e:?}"));
    assert!(got.is_empty(), "nothing on the wall: {got:?}");
}

/// **At a dual, a spline leaving a wall is split at the `f64` build's
/// crossing**: the same point, to the bit, as the `f64` sweep's, which
/// the closed form places.
#[test]
fn at_a_dual_a_spline_leaving_a_wall_is_split_at_the_f64_builds_crossing() {
    let at = arc_leaves(1.0);
    let (a, _, _) = spline_sheet(ARC, [1.0; 3], Vec3::unit_z());
    let (b, face) = wall(1.0, 0.5, 1.0, (-1.0, 1.0));
    let base = on_face(sweep_a(&a, &b), face);
    assert!(lands_at(&base, &[at]), "on the wall at {at:?}: {base:?}");
    let (a, _, _) =
        spline_sheet_at::<geom_core::Dual64>(&ARC_KNOTS, &ARC, &[1.0; 3], Vec3::unit_z());
    let (b, face) = wall_at::<geom_core::Dual64>(1.0, 0.5, 1.0, (-1.0, 1.0));
    let got = dual_on_face(&a, &b, face).unwrap_or_else(|e| panic!("the sweep builds: {e:?}"));
    let bits = |ps: &[Point3<f64>]| -> Vec<[u64; 3]> {
        ps.iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect()
    };
    assert_eq!(
        bits(&got),
        bits(&base),
        "the dual build's crossing is the f64 build's"
    );
}

/// **The census reads a spline edge against a wall** (its point-touch
/// confirmation, `census::point::edge_face`, a reader of `cross`): the
/// arc crosses the cylinder once and touches it nowhere, so an edge–face
/// record on the pair reads stale, with no finding pushed. Before `cross`
/// read the composite arm the pair was one window over the whole span and
/// the census refused it.
#[test]
fn the_census_reads_a_spline_edge_crossing_a_wall_as_no_touch() {
    let (mut body, _, edge) = spline_sheet(ARC, [1.0; 3], Vec3::unit_z());
    let frame = CylFrame {
        u_ref: Vec3::new(0.5f64.cos(), 0.5f64.sin(), 0.0),
        ..CylFrame::canonical(1.0)
    };
    let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.0), (-1.0, 1.0), Tol::witness());
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let (stale, errors) = crate::census::point::edge_face_reads_stale(&body, edge, face, band);
    assert!(stale && errors.is_empty(), "stale {stale}: {errors:?}");
}

/// **And a spline edge touching the wall is refused as its own reading**,
/// not as a pair with no arm: the finding is the method's, in the band or
/// unread, never [`crate::contact::ContactReach::NoLane`].
#[test]
fn the_census_refuses_a_spline_edge_touching_a_wall_as_a_reading_that_ran() {
    let (mut body, _, edge) = spline_sheet(TANGENT, [1.0; 3], -Vec3::unit_y());
    // [`tangent_wall`]'s wall, in the sheet's own body.
    let cyl = CylFrame {
        u_ref: Vec3::new(1.0f64.cos(), 1.0f64.sin(), 0.0),
        ..CylFrame::canonical(1.0)
    };
    let face = cyl_wall_sheet(&mut body, cyl, (0.0, 1.2), (-0.3, 1.0), Tol::witness());
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let (stale, errors) = crate::census::point::edge_face_reads_stale(&body, edge, face, band);
    assert!(!stale && !errors.is_empty(), "refused: {errors:?}");
    assert!(
        !format!("{errors:?}").contains("NoLane"),
        "the reading ran: {errors:?}"
    );
}

/// The one event of the edge of `a` against the spline face `f` of `b`,
/// `b`'s sheet recharted onto the spline patch `[−4, 4]²` of its plane
/// `z = 0`.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls curved_face_arm, which
// carries the bound; reads no bracket of its own
fn against_a_spline_face<T: geom_core::Bounds + crate::props::AtRestPolicy>(
    (a, edge): (&Body<T>, EdgeKey),
    (b, face): (&mut Body<T>, FaceKey),
) -> Result<super::CurvedEvent<T>, BooleanError> {
    let kv = geom_core::spline::KnotVector::unit_segment(core::num::NonZeroUsize::new(1).unwrap());
    let control = [(-4.0, -4.0), (-4.0, 4.0), (4.0, -4.0), (4.0, 4.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .to_vec();
    let patch =
        geom::surfaces::nurbs::NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap();
    b.lifting_rechart_refusals_for_tests(|body| {
        body.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                geom::Surface::Nurbs(std::sync::Arc::new(patch.fixture_at(T::from_f64))),
                face,
                geom_brep::FaceSense::ALONG,
            )],
            &[],
            Tol::witness(),
        )
    })
    .unwrap();
    let ((u, pu), (v, pv)) = super::edge_ends(a, edge).unwrap();
    super::curved_face_arm(
        a,
        b,
        Operand::A,
        a.proven_edge(edge),
        u,
        v,
        face,
        pu,
        pv,
        &GluedPairs::default(),
        &mut super::ContactAcc::default(),
        geom_core::Band::linear(Tol::witness()).unwrap(),
        Tol::witness(),
    )
}

/// The sheet whose chord is the line `x = 0` from `(0, −1, 0)` to
/// `(0, 1, 0)`, its parameter `y + 1`: the boundary the rows below meet.
const CHORD_ON_Y: [Point3<f64>; 3] = [
    Point3::new(0.0, 1.0, 0.0),
    Point3::new(2.0, 0.0, 0.0),
    Point3::new(0.0, -1.0, 0.0),
];

/// An edge of `a` on the net `swept`, `a` moved by `slide` along `x`, split
/// with the boundary edge it meets of a spline face bounded by the arc on
/// `arc` and its chord: the parameters stored in the two split bodies, the
/// boundary edge's a line's where `chord`.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls curved_face_arm, which
// carries the bound; reads no bracket of its own
fn split_with_the_boundary<T: geom_core::Bounds + crate::props::AtRestPolicy>(
    slide: T,
    (knots, swept): (&[f64], &[Point3<f64>]),
    (arc, chord): (&[Point3<f64>; 3], bool),
) -> [T; 2] {
    // Where the split edge of `body` was cut: the end two of its pieces
    // share.
    fn cut<T: geom_core::Decide>(body: &Body<T>, w: crate::VertexKey, line: bool) -> T {
        body.edges_of_vertex(w)
            .unwrap()
            .into_iter()
            .find_map(|e| {
                let curve = super::certified(body.proven_edge(e)).unwrap();
                assert_eq!(matches!(curve.carrier(), Curve3::Line(_)), line);
                let (from, _) = crate::query::edge_ends(body, e);
                (from == w).then_some(curve.params().0)
            })
            .expect("a piece starts at the split")
    }
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let c = T::from_f64;
    let (mut a, _, edge) = spline_sheet_placed(
        knots,
        swept,
        &vec![1.0; swept.len()],
        -Vec3::unit_z(),
        |p| Point3::new(c(p.x) + slide, c(p.y), c(p.z)),
    );
    let (mut b, face, _) = spline_sheet_at::<T>(&ARC_KNOTS, arc, &[1.0; 3], Vec3::unit_z());
    let event = against_a_spline_face((&a, edge), (&mut b, face));
    let Ok(super::CurvedEvent::Pierce {
        t,
        p,
        at: crate::contain::FaceContainment::OnEdge(on),
        on_edge,
        ..
    }) = event
    else {
        panic!("the edge meets the boundary: {event:?}");
    };
    let acc = &mut super::ContactAcc::default();
    let by = crate::boolean::Cell::Face(face);
    let w = super::split_logged(&mut a, Operand::A, edge, t, Some(p), by, tol, acc).unwrap();
    let by = crate::boolean::Cell::Edge(edge);
    let held = (p, on_edge);
    let wy = super::split_other_at_point(&mut b, Operand::B, on, held, by, band, tol, acc);
    [cut(&a, w, false), cut(&b, wy.unwrap(), chord)]
}

/// [`split_with_the_boundary`]'s two parameters are `want`'s, each with its
/// rate, at a dual over either base.
fn splits_at(
    swept: (&[f64], &[Point3<f64>]),
    boundary: (&[Point3<f64>; 3], bool),
    want: [(f64, f64); 2],
) {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual, Interval, Real, TangentSlot};
    let over_f64 = split_with_the_boundary(Dual::variable(0.0), swept, boundary);
    let slide = Dual::variable(Interval::from_f64(0.0));
    let over_interval = split_with_the_boundary(slide, swept, boundary);
    for (k, (t, dt)) in want.into_iter().enumerate() {
        let near = |x: f64, y: f64| (x - y).abs() < 1e-8;
        let slot = TangentSlot(0);
        let (at, moved) = (over_f64[k].value, over_f64[k].slot(slot).unwrap());
        assert!(
            near(at, t) && near(moved, dt),
            "parameter {k} over f64: {at} moving at {moved}, for {t} at {dt}"
        );
        let (at, moved) = (over_interval[k].value, over_interval[k].slot(slot).unwrap());
        assert!(
            [at.lo(), at.hi()].iter().all(|&x| near(x, t))
                && [moved.lo(), moved.hi()].iter().all(|&x| near(x, dt)),
            "parameter {k} over Interval: {at:?} moving at {moved:?}, for {t} at {dt}"
        );
    }
}

/// **An edge that meets a spline face's boundary is split, and splits the
/// boundary edge, at parameters that carry the model's tangents**, at a
/// dual over either base. The edge is the cubic
/// `(0.3t − 0.12, 0.03t² − 0.01t³)` sliding along `x` at unit rate, and the
/// boundary the line `x = 0`. They meet at `t = 0.4`, which moves at
/// `−1/0.3`, and at `y + 1` on the line, which moves at
/// `(0.06t − 0.03t²)·(−1/0.3) = −0.064`. The parameters are read off the
/// split bodies.
///
/// Mutant: either parameter stored as the search left it, red at
/// `Dual<Interval>`: a zero tangent.
#[test]
fn an_edge_splits_with_a_spline_faces_boundary_at_the_models_tangents() {
    let cubic = [(-0.12, 0.0), (-0.02, 0.0), (0.08, 0.01), (0.18, 0.02)]
        .map(|(x, y)| Point3::new(x, y, 0.0));
    let rate = -1.0 / 0.3;
    splits_at(
        (&[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], &cubic),
        (&CHORD_ON_Y, true),
        [(0.4, rate), (1.004_16, (0.06 * 0.4 - 0.03 * 0.16) * rate)],
    );
}

/// **The tangents are read where the two curves meet, and not where a
/// search from the boundary edge's middle ends.** The boundary is the
/// skewed parabola `(3s² − 2s, 12s(1 − s))`, met at `s = 0.1`, the point
/// `(−0.17, 1.08)`, on the arm that rises from its start. Its middle is
/// past the turn, and the gap to that point falls from there down the other
/// arm, to a foot `0.8` away. The edge is `(0.4t − 0.37, 0.98 + 0.4t²)`,
/// sliding along `x` at unit rate, and meets it at `t = 1/2`. The two rates
/// solve `0.4t′ + 1 = −1.4s′` and `0.4t′ = 9.6s′`: `s′ = −1/11`,
/// `t′ = −24/11`.
///
/// Mutant: the boundary edge's place searched from its middle, red on `t′`.
#[test]
fn a_tangent_is_read_on_the_arm_of_the_boundary_the_edge_meets() {
    let edge = [(-0.37, 0.98), (-0.17, 0.98), (0.03, 1.38)].map(|(x, y)| Point3::new(x, y, 0.0));
    let arc = [(0.0, 0.0), (-1.0, 6.0), (1.0, 0.0)].map(|(x, y)| Point3::new(x, y, 0.0));
    splits_at(
        (&ARC_KNOTS, &edge),
        (&arc, false),
        [(0.5, -24.0 / 11.0), (0.1, -1.0 / 11.0)],
    );
}

/// **Where the edge runs parallel to the boundary it meets, its parameter
/// has no tangent, and the arm refuses at a dual by the storing door's own
/// refusal**: an arc of the unit circle about `(−1, 0, 0)` touches the line
/// `x = 0` at the origin. At `f64` the arm answers.
#[test]
fn an_edge_parallel_to_a_spline_faces_boundary_refuses_at_a_dual() {
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls curved_face_arm, which
    // carries the bound; reads no bracket of its own
    fn touch<T: geom_core::Bounds + crate::props::AtRestPolicy>()
    -> Result<super::CurvedEvent<T>, BooleanError> {
        let mut a = Body::<T>::new();
        let frame = CylFrame {
            origin: Point3::new(-1.0, 0.0, 0.0),
            ..CylFrame::canonical(1.0)
        };
        cyl_wall_sheet(&mut a, frame, (-0.4, 0.5), (0.0, 1.0), Tol::witness());
        let rim = a
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let curve = super::certified(a.proven_edge(e)).unwrap();
                let at = curve.carrier().eval(curve.params().0);
                matches!(curve.carrier(), Curve3::Circle(_))
                    && geom_core::test_support::RawEnds::hi(at.z) < 0.5
            })
            .expect("the rim at z = 0");
        let (mut b, face, _) =
            spline_sheet_at::<T>(&ARC_KNOTS, &CHORD_ON_Y, &[1.0; 3], Vec3::unit_z());
        against_a_spline_face((&a, rim), (&mut b, face))
    }
    let plain = touch::<f64>();
    assert!(
        matches!(plain, Ok(super::CurvedEvent::Pierce { .. })),
        "{plain:?}"
    );
    let lifted = touch::<geom_core::Dual64>();
    assert!(
        matches!(
            lifted,
            Err(BooleanError::CrossingNotStored {
                why: geom_brep::curve_face::StoreRefusal::FlatSlope(None),
                ..
            })
        ),
        "{lifted:?}"
    );
    let family = touch::<geom_core::DualInterval>();
    assert!(
        matches!(
            &family,
            Err(BooleanError::Escalated { diag, .. })
                if diag.predicate == Some(geom_brep::LiftRead::Slope.key())
        ),
        "{family:?}"
    );
}
