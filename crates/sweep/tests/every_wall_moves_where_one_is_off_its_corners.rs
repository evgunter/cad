//! **Every wall of an ordinary prism moves, where one of them is stored off its
//! corners by less than ε.** Six equal sides, no two near parallel. The one
//! wall's four corners stand off it, above it at one end and below it at the
//! other, which tier 3 and the at-rest gate admit.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use sweep::test_support::{corners, extruded, finished};
use topo::construction::{Construct as _, Rechart, Redescription};

const SIDES: u32 = 6;

/// The prism, 1 m in its corners' circle and high, and its walls with the
/// planes that they were extruded on. The first is stored `off` ε from its
/// corners, turned about its level middle line.
fn prism(off: f64) -> (topo::AtRestBody<f64>, Vec<topo::FaceKey>) {
    let (tol, up) = (Tol::witness(), Vec3::unit_z());
    let ring: Vec<(f64, f64)> = (0..SIDES)
        .map(|i| (std::f64::consts::TAU * f64::from(i) / f64::from(SIDES)).sin_cos())
        .map(|(y, x)| (x, y))
        .collect();
    let floor = RigidMotion::from_aim_and_reference(
        Point3::origin(),
        UnitVec3::along(up),
        Vec3::unit_x(),
        geom_core::test_support::StandIn::Reading,
        Band::linear(tol).unwrap(),
    )
    .unwrap();
    let plane = profile::SketchPlane::from_frame(floor);
    let mut body = extruded(plane, vec![bulge_loop(corners(&ring))], 1.0, tol);
    let walls: Vec<_> = body
        .faces()
        .filter_map(|(f, face)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => Some((f, *frame, face.sense)),
            _ => None,
        })
        .filter(|(_, frame, _)| frame.axis().dot(up).abs() < 0.5)
        .collect();
    assert_eq!(walls.len(), SIDES as usize);

    let (face, frame, sense) = walls[0];
    let level = frame.axis();
    let on = Point3::origin() + level * level.dot(frame.origin() - Point3::origin()) + up * 0.5;
    let normal = UnitVec3::along(level + up * (off * tol.eps() / 0.5));
    let charts = vec![Rechart::new(
        geom::Surface::Plane {
            frame: geom::Frame::new(on, normal.get(), frame.u_ref()),
        },
        face,
        sense,
    )];
    let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
    body.set_face_surfaces_describing(charts, &specs, tol)
        .unwrap();
    let walls = walls.into_iter().map(|(wall, ..)| wall).collect();
    (finished("the prism", body, tol), walls)
}

/// **Each wall moves, in and out.** Red where an edge keeps the section of its
/// two planes although that section stands between ε and 2 ε from a corner: the
/// certificate asks the edge's end within ε of the vertex.
#[test]
fn every_wall_moves_where_one_is_stored_off_its_corners() {
    let tol = Tol::witness();
    for off in [0.0, 0.5, 0.9] {
        let (body, walls) = prism(off);
        for (i, &wall) in walls.iter().enumerate() {
            for d in [0.1, -0.1] {
                let mut one = topo::Body::clone(&body);
                topo::replace_face_offset(&mut one, wall, d, tol, WorkAllowance::ONE)
                    .unwrap_or_else(|e| panic!("{off} ε off, wall {i} by {d}: {e:?}"));
                topo::validate_geometric(&one, tol)
                    .unwrap_or_else(|e| panic!("{off} ε off, wall {i} by {d}: {e:?}"));
            }
        }
    }
}

/// **A moved edge runs on both its planes where that line passes its corners**,
/// and not from corner to corner, half an ε off the wall. Red where every edge
/// between two planes is run between its corners.
#[test]
fn a_moved_edge_keeps_its_planes_line_where_it_passes_the_corners() {
    let tol = Tol::witness();
    let (body, walls) = prism(0.5);
    for d in [0.1, -0.1] {
        let mut one = topo::Body::clone(&body);
        topo::replace_face_offset(&mut one, walls[0], d, tol, WorkAllowance::ONE).unwrap();
        let (mut read, mut stand) = (0, 0.0_f64);
        for view in one.edge_views() {
            let edge = view.key();
            let sides = topo::edge_faces(&one, edge);
            // Against a cap the edge is carried with the wall, and not derived.
            if !sides.contains(&walls[0]) || !sides.iter().all(|f| walls.contains(f)) {
                continue;
            }
            let curve = view.certified().unwrap();
            let (t0, t1) = curve.params();
            for at in [t0, t1].map(|t| curve.carrier().eval(t)) {
                for side in sides {
                    let gap = geom_brep::implicit_residual(one.face_surface(side).unwrap(), at);
                    assert!(gap.abs() < 0.1 * tol.eps(), "by {d}: {gap:e} off a plane");
                }
            }
            read += 1;
        }
        assert_eq!(read, 2, "by {d}");
        for (_, p) in one.vertex_points() {
            let gap = geom_brep::implicit_residual(one.face_surface(walls[0]).unwrap(), p).abs();
            if gap < 0.05 {
                stand = stand.max(gap);
            }
        }
        // The corners do stand off the wall, so the two lines differ.
        assert!(stand > 0.4 * tol.eps(), "by {d}: {stand:e}");
    }
}
