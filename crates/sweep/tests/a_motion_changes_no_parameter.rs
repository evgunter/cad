//! **A rigid motion changes no parameter** (`crates/geom-core/README.md`,
//! "A stored direction"). A D swept along an L (`sweep::path_sweep`) has
//! line edges on planes and on cylinder walls, arcs, and a joint stated as
//! a row of both walls (`Structural::SharedRow`). It is turned four
//! hundred times, 7 degrees about `(1, 2, 3)`, so each line's stored
//! direction has rounded four hundred times. Every edge's span, every
//! chart image an edge's description states and every pcurve row is the
//! source's, to the bit; and the body finishes, and moves again through
//! the finished door.
//!
//! Mutants it reds: a line's image divided by its length with the span
//! scaled to match, and a map that drops a line's rows for the door to
//! derive again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom::Curve3;
use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Band, Point2, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::Body;

/// Each edge's span, the images its shared row states, and its two rows,
/// written out so that two agree only to the bit.
fn parameters(body: &Body<f64>) -> Vec<(topo::EdgeKey, String)> {
    body.edges()
        .map(|(ek, e)| {
            let c = body
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            let shared = match c.description() {
                EdgeDescription::Intersection {
                    pair,
                    selector: CurveSelector::Structural(Structural::SharedRow(row)),
                } => format!(
                    "{:?}",
                    pair.keys().map(|k| row.image_on(*pair, k).unwrap().clone())
                ),
                _ => String::new(),
            };
            let rows = [e.he_plus, e.he_minus].map(|he| {
                body.pcurve(he)
                    .map(|row| format!("{:?} {:?}", row.pcurve(), row.params()))
            });
            (ek, format!("{:?} {shared} {rows:?}", c.params()))
        })
        .collect()
}

#[test]
fn a_motion_changes_no_parameter() {
    let tol = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(x, y);
    let d = bulge_loop(vec![
        (p(-0.5, -0.5), 0.0),
        (p(0.5, -0.5), 0.0),
        (p(0.5, 0.5), 0.0),
        (p(-0.5, 0.5), 1.0),
    ]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![d])
        .validate(tol)
        .unwrap();
    let swept = path_sweep::<f64>(
        &profile,
        &[
            PathLeg::Line { length: 2.0 },
            PathLeg::Turn {
                axis: RevolveAxis {
                    origin: p(3.0, 0.0),
                    dir: Vec2::new(0.0, 1.0),
                },
                angle: FRAC_PI_2,
            },
            PathLeg::Line { length: 2.0 },
        ],
        tol,
    )
    .unwrap_or_else(|e| panic!("the L builds: {e}"));
    let start = parameters(&swept.body);
    let lines = swept
        .body
        .edges()
        .filter(|(_, e)| {
            swept
                .body
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .is_some_and(|c| matches!(**c.stored_carrier(), Curve3::Line(_)))
        })
        .count();
    assert!(lines > 0, "the L has line edges");
    assert!(
        start.iter().any(|(_, said)| said.contains("IsoLine")),
        "and closed-form rows"
    );
    let axis = UnitVec3::new(
        Vec3::new(1.0, 2.0, 3.0),
        geom_core::test_support::StandIn::Reading,
        Band::linear(tol).unwrap(),
    )
    .unwrap();
    let motion = RigidMotion::rotation(axis, 7f64.to_radians()).unwrap();
    let mut body = (*swept.body).clone();
    for n in 1..=400 {
        body = topo::transform_rigid(&body, &motion)
            .unwrap_or_else(|e| panic!("step {n}: the L moves: {e:?}"));
        assert_eq!(parameters(&body), start, "step {n}");
    }
    let finished = topo::finish(topo::Built::of(body), tol)
        .unwrap_or_else(|e| panic!("the turned L finishes: {e:?}"));
    let moved = topo::FinishedBody::moved_by(&finished, &topo::Isometry::Proper(motion), tol)
        .unwrap_or_else(|e| panic!("the finished L moves through its door: {e:?}"));
    assert_eq!(parameters(&moved), start, "through the finished door");
}
