//! **A long edge over the seam of two tied walls is classed as over flush
//! ones** where a wall's boundary or the wall itself is curved: how far such a
//! face runs from the seam is read off its curved edges' covers, and seen
//! square to its tangent plane.
#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::test_support::{extruded, finished};
use topo::{AtRestBody, BooleanResult, SideCode};

const TALL: f64 = 0.5;

/// The corners `(x, y, bulge)` extruded [`TALL`].
fn prism(corners: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let (plane, tol) = (SketchPlane::xy(), Tol::witness());
    let body = extruded(plane, vec![bulge_loop(corners.collect())], TALL, tol);
    finished("a prism", body, tol)
}

fn moved(body: &AtRestBody<f64>, by: RigidMotion<f64>) -> AtRestBody<f64> {
    body.moved_by(&topo::Isometry::Proper(by), Tol::witness())
        .expect("a moved body")
}

fn turn(axis: UnitVec3<f64>, by: f64) -> RigidMotion<f64> {
    RigidMotion::rotation(axis, by).expect("a turn")
}

fn body_of(result: Result<BooleanResult<f64>, topo::BooleanError>) -> topo::BooleanBody<f64> {
    match result {
        Ok(BooleanResult::Body(body)) => body,
        other => panic!("a body: {other:?}"),
    }
}

/// The two walls gathered, the second leaning `lean` rad about the seam, and
/// met with a prism whose edge, 30 long either way, crosses the seam's middle
/// at `bearing` degrees: the class of each edge at a crossing.
fn classes(walls: &[AtRestBody<f64>; 2], lean: f64, bearing: f64) -> Vec<SideCode> {
    let tol = Tol::witness();
    let mut both = topo::Assembled::<f64>::new();
    both.graft_finished(&walls[0], None, tol).expect("a wall");
    both.graft_finished(&walls[1], Some(turn(UnitVec3::exact_z(), lean)), tol)
        .expect("a wall");
    let both = topo::finish_assembled(both, tol).expect("two walls").body;
    let (s, c) = bearing.to_radians().sin_cos();
    let (s, c) = (30.0 * s, 30.0 * c);
    let tool = prism(&[(-c, -s, 0.0), (c, s, 0.0), (-s, c, 0.0)]);
    let up = RigidMotion::translation(Vec3::new(0.0, 0.0, 0.5 * TALL)).expect("a shift");
    let met = body_of(topo::intersect(&both, &moved(&tool, up), tol));
    let mut classes: Vec<_> = met
        .naming
        .edge_classes
        .iter()
        .filter(|c| c.operand == topo::Operand::B)
        .map(|c| c.class)
        .collect();
    classes.sort();
    classes
}

/// Two walls drilled through; two whose rounded sides touch along the seam;
/// and a round one in its socket. The second wall leans 0.9 ε into the first
/// at its far end. Red where one curved edge leaves a wall's run unknown (the
/// drilled ones), or a curved face does (the other two): the edge then reads
/// inside past the seam.
#[test]
fn a_long_edge_over_two_tied_walls_is_classed_as_over_flush_ones() {
    let tol = Tol::witness();
    let bulge = (0.5_f64 / 4.0).tan();
    let (far, sunk) = (0.5_f64.sin(), 1.0 - 0.5_f64.cos());
    let left = prism(&[
        (0.0, 0.0, 0.0),
        (0.0, 0.5, 0.0),
        (-0.5, 0.5, 0.0),
        (-0.5, 0.0, 0.0),
    ]);
    let right = prism(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.5, 0.5, 0.0),
        (0.0, 0.5, 0.0),
    ]);
    let round = prism(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.5, far, 0.0),
        (sunk, far, bulge),
    ]);
    let back = prism(&[
        (0.0, 0.0, bulge),
        (-sunk, far, 0.0),
        (-0.5, far, 0.0),
        (-0.5, 0.0, 0.0),
    ]);
    let socket = prism(&[
        (0.0, 0.0, -bulge),
        (sunk, far, 0.0),
        (-0.5, far, 0.0),
        (-0.5, 0.0, 0.0),
    ]);
    let rod = finished(
        "a rod",
        extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.05, 0.0), 1.0),
                (Point2::new(-0.05, 0.0), 1.0),
            ])],
            2.0,
            tol,
        ),
        tol,
    );
    let across = turn(UnitVec3::exact_y(), core::f64::consts::FRAC_PI_2)
        .translated(Vec3::new(-1.0, 0.25, 0.15))
        .expect("a motion");
    let rod = moved(&rod, across);
    let drilled = |wall| body_of(topo::subtract(wall, &rod, tol)).body;
    let lean = 0.9 * tol.eps() / 0.5;
    for (name, walls, bearing) in [
        ("drilled", [drilled(&left), drilled(&right)], 7.0),
        ("back to back", [back, round.clone()], 7.0),
        ("in a socket", [socket, round], 97.0),
    ] {
        let flush = classes(&walls, 0.0, bearing);
        assert!(flush.contains(&SideCode::Out), "{name}: {flush:?}");
        assert_eq!(classes(&walls, lean, bearing), flush, "{name}");
    }
}
