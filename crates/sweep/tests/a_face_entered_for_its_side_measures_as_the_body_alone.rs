//! **Check 7 reads a face check 6 entered at the face's own sense and
//! about its shell's own point.** The volume a validation keeps is the one
//! read from the body alone, bit for bit, where what the entered face is
//! placed by is not what it was entered at: a sphere face against its
//! chart's normal, off the world origin, and a torus face, whose side
//! check 6 does not read.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point3, RigidMotion, Tol, Vec3};
use sweep::test_support::{ball_poled, finished, tube_frame};
use sweep::{TubeWindow, tube_along_arc};
use topo::boolean::{BooleanResult, intersect, subtract};
use topo::{AtRestBody, Body, LeafBody};

fn body_of(r: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("one body: {other:?}"),
    }
}

/// The volume enclosure and area `validate_geometric_certificate` keeps
/// against the ones the measurement reads with nothing entered before it.
fn reads_as_alone(what: &str, body: &Body<f64>, tol: Tol) {
    let kept = topo::validate_geometric_certificate(body, tol).unwrap();
    let coarse = topo::test_support::resolution(1.0);
    // Raw door: tier 3 passes this body (above), and the measurement of it alone is the subject.
    let alone = topo::test_support::measure_unvalidated(body, tol, coarse).unwrap();
    let ends = |e: topo::VolumeEnclosure<f64>| {
        [e.volume_lo, e.volume_hi, e.surface_area].map(f64::to_bits)
    };
    assert_eq!(
        ends(kept.enclosure()),
        ends(alone.enclosure.enclosure()),
        "{what}"
    );
}

/// The half-space block below a tilted plane near the origin.
fn block(tol: Tol) -> AtRestBody<f64> {
    let turn = Affine3::<f64>::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.3, 0.0).normalize(),
        0.7,
    );
    let block = topo::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.3), tol);
    let block = topo::transform_rigid(&block, &geom_core::test_support::rigid(&turn, tol)).unwrap();
    finished("the block", block, tol)
}

fn moved(body: &Body<f64>, tol: Tol) -> AtRestBody<f64> {
    let by = RigidMotion::translation(Vec3::new(3.0, -2.0, 1.0)).unwrap();
    finished("moved", topo::transform_rigid(body, &by).unwrap(), tol)
}

/// **A ball's dimple in a tilted block, and the ball's own piece**: the
/// sphere face against its chart's normal and along it, off the origin.
#[test]
fn a_dimples_sphere_face_measures_as_the_body_alone() {
    let tol = Tol::witness();
    let pole = Vec3::new(0.0, 0.0, 1.0);
    let ball = ball_poled(1.0, Vec3::new(0.0, 0.0, 0.0), pole, tol);
    let ball = finished("the ball", ball, tol);
    let block = block(tol);
    let dimpled = moved(&body_of(subtract(&block, &ball, tol)), tol);
    assert!(
        dimpled.faces().any(|(k, f)| !f.sense.same_sense()
            && matches!(dimpled.face_surface(k), Ok(geom::Surface::Sphere { .. }))),
        "the dimple's face is against its sphere's normal"
    );
    reads_as_alone("the dimple", &dimpled, tol);
    let piece = moved(&body_of(intersect(&ball, &block, tol)), tol);
    reads_as_alone("the ball's piece", &piece, tol);
}

/// **A torus cut along its axis**: check 6 reads no side of its wall, and
/// check 7 measures it.
#[test]
fn a_spiric_torus_wall_measures_as_the_body_alone() {
    let tol = Tol::witness();
    let frame = tube_frame(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        tol,
    );
    let torus = tube_along_arc(frame, 2.0, TubeWindow::Full, 0.5, tol).unwrap();
    let torus = finished("the torus", torus.body.into_body(), tol);
    let half = topo::test_support::brick::<f64>((0.3, 9.0), (-9.0, 9.0), (-9.0, 9.0), tol);
    let half = finished("the half-space", half, tol);
    let cut = moved(&body_of(intersect(&torus, &half, tol)), tol);
    reads_as_alone("the cut torus", &cut, tol);
}
