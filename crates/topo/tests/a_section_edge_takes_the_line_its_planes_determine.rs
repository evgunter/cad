//! **A section edge two planes cut lies along their line, and one a plane
//! cuts a cylinder in along its axis** (`chord_join`'s `planes_chord` and
//! `ruling_chord`), whatever its length and wherever it stands.
//!
//! The body is a brick a millimetre along x, turned `TURN` about z and
//! carried 500 m out. Its vertices are worth about `1e-13` m there, so the
//! chord of a millimetre edge turns by about `1e-11`, where the two planes'
//! normals determine the direction to rounding.

#![allow(clippy::unwrap_used)]

use geom_core::{Point3, RigidMotion, Tol, UnitVec3, Vec3};
use topo::test_support::{brick, finished, seamless_drum, split_plane};
use topo::{AtRestBody, Body};

/// The turn of the brick about z.
const TURN: f64 = 0.3;

/// How far out the bodies stand.
const OUT: Vec3<f64> = Vec3::new(500.1, 300.7, 200.3);

/// How far a direction read off two normals may stand from the exact one.
const SLACK: f64 = 1e-14;

/// The brick `[0, 1e-3] × [0, 1] × z`, turned and carried out.
fn far_sliver(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    carried_out(
        &brick::<f64>(x, y, z, Tol::witness()),
        RigidMotion::rotation(UnitVec3::exact_z(), TURN).unwrap(),
    )
}

/// `body` turned by `turn` and then carried out by `OUT`.
fn carried_out(body: &Body<f64>, turn: RigidMotion<f64>) -> AtRestBody<f64> {
    let motion = |body: &Body<f64>, motion| topo::transform_rigid(body, &motion).unwrap();
    let out = motion(&motion(body, turn), RigidMotion::translation(OUT).unwrap());
    finished("the body carried out", out, Tol::witness())
}

/// The most any edge of `body` lying at height `z` turns from the brick's
/// own axis it runs along, and how many edges lie there.
fn section_turn(body: &Body<f64>, z: f64) -> (usize, f64) {
    let (sin, cos) = TURN.sin_cos();
    let axes = [Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0)];
    let mut found = (0, 0.0_f64);
    for (_, edge) in body.edges() {
        let curve = body
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        let (t0, t1) = curve.params();
        let at = |t| -> Point3<f64> { curve.carrier().eval(t) };
        if [t0, t1].iter().all(|&t| (at(t).z - z).abs() < 1e-9) {
            let dir = curve.carrier().as_line().unwrap().dir.get();
            let turn = axes.map(|a| a.cross(dir).norm());
            found = (found.0 + 1, found.1.max(turn[0].min(turn[1])));
        }
    }
    found
}

/// **Both pieces of a split hold their section's edges on the two planes'
/// lines.** Red with a section edge minted as the chord of its ends.
#[test]
fn a_splits_section_edges_lie_along_their_planes_lines() {
    let sliver = far_sliver((0.0, 1e-3), (0.0, 1.0), (0.0, 1.0));
    let z = OUT.z + 0.625;
    let plane = split_plane(Point3::new(OUT.x, OUT.y, z), Vec3::unit_z(), Tol::witness());
    let cut = topo::split(&sliver, &plane, Tol::witness()).unwrap();
    for side in [&cut.above, &cut.below] {
        let (edges, turn) = section_turn(side.body().unwrap(), z);
        assert_eq!(edges, 4, "the section is a rectangle");
        assert!(turn < SLACK, "a section edge turned by {turn:e}");
    }
}

/// **A boolean's seam does too**, in every operation and either operand
/// first. Red with the first operand's chord drawn between its ends. The
/// result keeps that operand's copy of each seam edge, so the second's
/// chord, which is read off the same two planes, shows in no result and is
/// not held here.
#[test]
fn a_booleans_seam_edges_lie_along_their_planes_lines() {
    let tol = Tol::witness();
    let sliver = far_sliver((0.0, 1e-3), (0.0, 1.0), (0.0, 1.0));
    let block = far_sliver((-1.0, 1.0), (-1.0, 2.0), (0.625, 2.0));
    for (order, a, b) in [("sliver", &sliver, &block), ("block", &block, &sliver)] {
        for (op, out) in [
            ("union", topo::union(a, b, tol)),
            ("intersect", topo::intersect(a, b, tol)),
            ("subtract", topo::subtract(a, b, tol)),
        ] {
            let (edges, turn) = section_turn(&out.unwrap().body().unwrap().body, OUT.z + 0.625);
            assert!(edges >= 4, "{op}, {order} first: {edges} seam edges");
            assert!(turn < SLACK, "{op}, {order} first: turned by {turn:e}");
        }
    }
}

/// **A split along a cylinder's axis holds its two rulings along the
/// axis.** A drum a millimetre tall, its axis turned into the plane
/// `z = 0` and carried out, cut by a plane through it holding the axis's
/// direction. Red with a ruling minted as the chord of its ends.
#[test]
fn a_splits_rulings_lie_along_the_cylinders_axis() {
    let tol = Tol::witness();
    let drum = seamless_drum::<f64>(1.0, 1e-3, tol);
    let tilt = RigidMotion::rotation(UnitVec3::exact_x(), TURN).unwrap();
    let axis = Vec3::new(0.0, -TURN.sin(), TURN.cos());
    let drum = carried_out(&drum, tilt);
    let plane = split_plane(
        Point3::origin() + OUT + Vec3::unit_x() * 0.25,
        Vec3::unit_x(),
        tol,
    );
    let cut = topo::split(&drum, &plane, tol).unwrap();
    for side in [&cut.above, &cut.below] {
        let body = side.body().unwrap();
        let mut rulings = 0;
        for (_, edge) in body.edges() {
            let curve = body
                .get_curve_geom(edge.curve)
                .unwrap()
                .certified()
                .unwrap();
            let Some(line) = curve.carrier().as_line() else {
                continue;
            };
            let along = line.dir.get().dot(axis).abs() > 0.5;
            if along && (curve.mid_point().x - OUT.x - 0.25).abs() < 1e-9 {
                rulings += 1;
                let turn = line.dir.get().cross(axis).norm();
                assert!(turn < SLACK, "a ruling turned by {turn:e}");
            }
        }
        assert_eq!(rulings, 2, "the section's two rulings");
    }
}
