//! **The oblique trihedron fillets at a scalar with no fitted door.**
//! Its corner octants are bounded by general circles on their spheres.
//! Such a circle stores its projected image, whose certificate is
//! closed-form arithmetic on the circle (its incidence is
//! `off_sphere_sup`) and reads no fitted door. So a dual, which holds no
//! such door (`AtRestPolicy::fitted_lane` answers `None`, DL1), mints
//! the corners' rows as `f64` does. Tier 3's pass at the dual then
//! reports nothing: no row is missing, and each stored row's interval,
//! joints and windings decide clean. It re-certifies no stored row
//! there (a dual runs no certify half, `geom_core::Real::certified`),
//! so the rows' certification is what the mint above ran, not a replay.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Dual, Dual64, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::build::fillet_edges;
use sweep::test_support::finished;
use sweep::{Extrusion, extrude};
use topo::Body;
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::query;

/// The oblique clip `m5_pr12_fix_pass`'s f4 row fillets, at `Dual64`.
/// Deliberately NOT `common::oblique::f4`: every literal lifts through
/// `Dual::constant`, which the shared `f64` fixture does not carry.
fn oblique_clip() -> Body<Dual64> {
    let lift = Dual::constant;
    let prism = |pts: &[(f64, f64)], h: f64| -> Body<Dual64> {
        let lp = bulge_loop(
            pts.iter()
                .map(|(x, y)| (Point2::new(*x, *y), 0.0))
                .collect(),
        );
        let profile = Profile::new(SketchPlane::<Dual64>::xy(), vec![lp.map_scalar(lift)])
            .validate(Tol::witness())
            .unwrap();
        extrude(
            &profile,
            Extrusion::Distance {
                depth: lift(h),
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .unwrap()
        .body
        .into_body()
    };
    let v = |x: f64, y: f64, z: f64| Vec3::new(lift(x), lift(y), lift(z));
    let c1 = prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0);
    let c2 = prism(&[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)], 3.0);
    let c2 = topo::transform_rigid(
        &c2,
        &geom_core::RigidMotion::translation(v(-1.55, -1.55, -2.45)).unwrap(),
    )
    .unwrap();
    let c2 = topo::transform_rigid(
        &c2,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(
                Point3::new(lift(1.0), lift(1.0), lift(1.0)),
                v(1.0, -1.0, 0.0).normalize(),
                lift(0.4),
            ),
            Tol::witness(),
        ),
    )
    .unwrap();
    boolean_op_with(
        BooleanOp::Intersect,
        &finished("the unit cube", c1, Tol::witness()),
        &finished("the tilted cube", c2, Tol::witness()),
        &topo::BooleanInputs::default(),
        SweepStrategy::Realized,
        Tol::witness(),
    )
    .expect("the oblique clip")
    .body()
    .expect("a body")
    .body
    .clone()
    .into_body()
}

/// Red if a doorless scalar's mint leaves an oblique corner rowless,
/// or refuses the fillet, instead of minting its projected rows.
#[test]
fn the_oblique_trihedron_fillets_at_the_dual_scalar() {
    let clipped = oblique_clip();
    let edges = query::all_edges(&clipped);
    let f = fillet_edges(
        &sweep::test_support::at_rest(&clipped, Tol::witness()),
        &edges,
        Dual::constant(0.08),
        Tol::witness(),
    )
    .expect("the oblique trihedron fillets at a dual");
    let mut projected = 0;
    for &corner in &f.corner_faces {
        let face = f.body.get_face(corner).unwrap();
        let topo::LoopBoundary::Cycle { first } = f.body.get_loop(face.outer).unwrap().boundary
        else {
            continue;
        };
        for he in f.body.loop_cycle(first).unwrap() {
            let row = f
                .body
                .pcurve(he)
                .unwrap_or_else(|| panic!("corner {corner:?}: {he:?} is rowless at a dual"));
            if matches!(row.pcurve(), geom_brep::Pcurve::Projected(_)) {
                projected += 1;
            }
        }
    }
    assert!(
        projected > 0,
        "the oblique corners' general circles carry projected rows at a dual"
    );
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let findings = topo::pcurves::validate_pcurves(&f.body, band);
    // Presence, intervals, joints and windings; no re-certification
    // of a stored row runs at a dual.
    assert!(findings.is_empty(), "AT-REST at a dual: {findings:?}");
}

/// PROBE M23b (boxfinish/probe-3): the dual row's construction at f64.
fn probe_oblique_clip_f64() -> Body<f64> {
    let lift = |x: f64| x;
    let prism = |pts: &[(f64, f64)], h: f64| -> Body<f64> {
        let lp = bulge_loop(
            pts.iter()
                .map(|(x, y)| (Point2::new(*x, *y), 0.0))
                .collect(),
        );
        let profile = Profile::new(SketchPlane::<f64>::xy(), vec![lp.map_scalar(lift)])
            .validate(Tol::witness())
            .unwrap();
        extrude(
            &profile,
            Extrusion::Distance {
                depth: lift(h),
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .unwrap()
        .body
        .into_body()
    };
    let v = |x: f64, y: f64, z: f64| Vec3::new(lift(x), lift(y), lift(z));
    let c1 = prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0);
    let c2 = prism(&[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)], 3.0);
    let c2 = topo::transform_rigid(
        &c2,
        &geom_core::RigidMotion::translation(v(-1.55, -1.55, -2.45)).unwrap(),
    )
    .unwrap();
    let c2 = topo::transform_rigid(
        &c2,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(
                Point3::new(lift(1.0), lift(1.0), lift(1.0)),
                v(1.0, -1.0, 0.0).normalize(),
                lift(0.4),
            ),
            Tol::witness(),
        ),
    )
    .unwrap();
    boolean_op_with(
        BooleanOp::Intersect,
        &finished("the unit cube", c1, Tol::witness()),
        &finished("the tilted cube", c2, Tol::witness()),
        &topo::BooleanInputs::default(),
        SweepStrategy::Realized,
        Tol::witness(),
    )
    .expect("the oblique clip")
    .body()
    .expect("a body")
    .body
    .clone()
    .into_body()
}

#[test]
fn probe_m23b_f64_twin() {
    let clipped = probe_oblique_clip_f64();
    let edges = query::all_edges(&clipped);
    let f = fillet_edges(
        &sweep::test_support::at_rest(&clipped, Tol::witness()),
        &edges,
        0.08,
        Tol::witness(),
    );
    println!("PROBE_M23B_F64 oblique trihedron fillet: {:?}", f.as_ref().map(|_| ()));
}
