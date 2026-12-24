//! **The points a contact finding is placed by**
//! ([`topo::census_contact_points`]): every point two edges cross at and
//! not the one the finding is witnessed at, and the middle of a run along
//! a ruling.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_6;

use geom_core::{Band, Point2, Point3, Tol};
use topo::{Body, CensusContact, EdgeKey, ValidationError};

use crate::common::operands::three_arc_cylinder;

/// A cylinder of 0.5 about `z`, `z` from 0 to 1, its three rulings at 30,
/// 150 and 270 degrees, and a brick beside it, in one body.
fn with_brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let mut body = three_arc_cylinder(Point2::new(0.0, 0.0), 0.5, 0.0, 1.0, 30.0);
    let brick = sweep::test_support::brick(x, y, z, Tol::witness());
    topo::graft_disjoint(&mut body, &brick).expect("the brick grafts");
    body
}

/// What places `contact`, whose recorded witness says nothing.
fn placed(body: &Body<f64>, contact: CensusContact) -> Option<Vec<Point3<f64>>> {
    let finding = ValidationError::UnrecordedContact {
        contact,
        witness: String::new(),
        margin: None,
    };
    topo::census_contact_points(body, &finding, Band::linear(Tol::witness()).unwrap())
}

/// The edge of `body` with an end within 1e-9 of each of `ends`.
fn edge_between(body: &Body<f64>, ends: [[f64; 3]; 2]) -> EdgeKey {
    let ends = ends.map(|[x, y, z]| Point3::new(x, y, z));
    let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (v, w) = body.edge_vertices(e).unwrap();
            let (p, q) = (at(v), at(w));
            near(p, ends[0]) && near(q, ends[1]) || near(p, ends[1]) && near(q, ends[0])
        })
        .expect("the edge")
}

/// **Two edges that cross twice are placed by both points**: a chord of
/// the top rim's arc. Red where only the first meeting is read, so that a
/// touch at the second is spoken for by the first.
#[test]
fn a_line_across_an_arc_is_placed_by_both_crossings() {
    let body = with_brick((-1.0, 1.0), (0.4, 0.8), (1.0, 2.0));
    let line = edge_between(&body, [[-1.0, 0.4, 1.0], [1.0, 0.4, 1.0]]);
    let (c, s) = (0.5 * FRAC_PI_6.cos(), 0.5 * FRAC_PI_6.sin());
    let arc = edge_between(&body, [[c, s, 1.0], [-c, s, 1.0]]);
    for (a, b) in [(line, arc), (arc, line)] {
        let crossing = CensusContact::EdgeEdgeCross { a, b, side: None };
        let mut xs: Vec<f64> = placed(&body, crossing)
            .expect("the two meetings read whole")
            .iter()
            .map(|p| {
                assert!((p.y - 0.4).abs() < 1e-9 && (p.z - 1.0).abs() < 1e-9);
                p.x
            })
            .collect();
        xs.sort_by(f64::total_cmp);
        assert_eq!(xs.len(), 2, "both crossings: {xs:?}");
        assert!((xs[0] + 0.3).abs() < 1e-9 && (xs[1] - 0.3).abs() < 1e-9);
    }
}

/// **A ruling lying in a planar face is placed by the middle of its run
/// there**: the brick's face covers the lower 0.6 of it.
#[test]
fn a_ruling_in_a_face_is_placed_by_the_middle_of_its_run() {
    let (c, s) = (0.5 * FRAC_PI_6.cos(), 0.5 * FRAC_PI_6.sin());
    let body = with_brick((c, 2.0), (0.0, 0.6), (-1.0, 0.6));
    let edge = edge_between(&body, [[c, s, 0.0], [c, s, 1.0]]);
    let q = Point3::new(c, s, 0.3);
    let [solid] = body.solids().skip(1).map(|(k, _)| k).collect::<Vec<_>>()[..] else {
        panic!("the brick is the second solid");
    };
    let holds = |face: topo::FaceKey| match body.face_surface(face) {
        Ok(topo::Surface::Plane { frame }) => {
            (q - frame.origin()).dot(frame.axis()).abs() < 1e-9 && frame.axis().x.abs() > 0.5
        }
        _ => false,
    };
    let face = body
        .faces_of_solid(solid)
        .unwrap()
        .into_iter()
        .find(|&f| holds(f))
        .expect("the brick's face through the ruling");
    let points = placed(&body, CensusContact::EdgeFaceOverlap { edge, face }).expect("a ruling");
    assert!(
        matches!(points[..], [p] if (p - q).norm() < 1e-9),
        "{points:?}"
    );
}
