//! **The points a contact finding is placed by**
//! ([`topo::ContactPlaces`]): every point two edges cross at and
//! not the one the finding is witnessed at, and the middle of a run along
//! a ruling.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_6;

use geom_core::{Band, Point2, Point3, Tol};
use topo::{Body, CensusContact, EdgeKey, ValidationError};

use crate::common::cone_nappe::revolved;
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
    let band = Band::linear(Tol::witness()).unwrap();
    let places = topo::ContactPlaces::new(body, band).of(&finding)?;
    Some(places.into_iter().map(|place| place.point).collect())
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

/// **An elliptic wall's ruling is placed as a round one's is.** A half disc
/// meets a brick along the ruling where its flat side ends: extruded straight
/// its wall is round, and slid it is elliptic, with one tangent plane along the
/// ruling too. The finding is validation's own.
///
/// Mutant: the elliptic cylinder left out of the kinds that a run is placed on.
#[test]
fn a_slid_walls_ruling_in_a_face_is_placed_as_its_round_twins_is() {
    let tol = Tol::witness();
    let corners: crate::an_arc_extrudes_along_any_lean::Bulges =
        &[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)];
    let half = crate::an_arc_extrudes_along_any_lean::profile::<f64>(
        profile::SketchPlane::xy(),
        &[corners],
    );
    for x in [0.0, 0.5] {
        let post = sweep::extrude(
            &half,
            sweep::Extrusion::Distance {
                depth: 1.0,
                side: sweep::ExtrudeSide::Along,
                slide: Some(geom_core::Vec2::new(x, 0.0)),
            },
            tol,
        )
        .unwrap();
        let mut body = (*post.body).clone();
        let brick = sweep::test_support::brick((-2.0, 2.0), (1.0, 2.0), (0.2, 0.8), tol);
        topo::graft_disjoint(&mut body, &brick).unwrap();
        let ruling = edge_between(&body, [[0.0, 1.0, 0.0], [x, 1.0, 1.0]]);
        let findings = topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), tol)
            .expect_err("the two touch");
        let runs: Vec<CensusContact> = findings
            .iter()
            .filter_map(|finding| match finding {
                ValidationError::UnrecordedContact { contact, .. } => Some(*contact),
                _ => None,
            })
            .filter(|c| matches!(c, CensusContact::EdgeFaceOverlap { edge, .. } if *edge == ruling))
            .collect();
        let [run] = runs[..] else {
            panic!("slid {x}: {findings:?}")
        };
        let points = placed(&body, run).expect("a ruling");
        let middle = Point3::new(0.5 * x, 1.0, 0.5);
        assert!(
            matches!(points[..], [p] if (p - middle).norm() < 1e-9),
            "slid {x}: {points:?}"
        );
    }
}

/// **A run that a cone shares with a cylinder is not placed**: the two
/// are tangent along one ruling, and which lies inside the other can
/// change along it, so its middle does not answer for the rest. Two
/// cylinders along the same ruling are placed.
#[test]
fn a_ruling_a_cone_shares_with_a_cylinder_is_not_placed() {
    let along = |x1: f64| {
        let mut body = revolved(&[(0.0, 0.0), (0.5, 0.0), (x1, 1.0), (0.0, 1.0)]);
        let lean = topo::transform_rigid(
            &revolved(&[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)]),
            &geom_core::RigidMotion::rotation_about_normalized_axis(
                Point3::new(0.5, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                (0.5 - x1).atan(),
            )
            .unwrap(),
        )
        .expect("the cylinder leans");
        topo::graft_disjoint(&mut body, &lean).expect("the cylinder grafts");
        let rulings: Vec<EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (v, w) = body.edge_vertices(e).unwrap();
                let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (p, q) = (at(v), at(w));
                // From the shared foot, up.
                (p - Point3::new(0.5, 0.0, 0.0))
                    .norm()
                    .min((q - Point3::new(0.5, 0.0, 0.0)).norm())
                    < 1e-9
                    && (p.y - q.y).abs() > 0.5
            })
            .collect();
        let [a, b] = rulings[..] else {
            panic!("a ruling of each: {rulings:?}");
        };
        placed(&body, CensusContact::EdgeEdgeOverlap { a, b })
    };
    assert_eq!(along(0.6).map(|p| p.len()), None, "a cone and a cylinder");
    assert_eq!(along(0.5).map(|p| p.len()), Some(1), "two cylinders");
}

/// **A touch at a pinch is not placed**: two blocks that meet along one
/// upright line, bridged into one solid, hold two edges on the line, and
/// neither says which block the touch is of. The same tool across an edge
/// that stands alone is placed.
///
/// *Breaks if* an edge is read as one wedge of material without asking
/// what else of its solid is there.
#[test]
fn a_touch_at_a_pinched_line_is_not_placed() {
    let tol = Tol::witness();
    let brick = |x, y, z| {
        let body: Body<f64> = sweep::test_support::brick(x, y, z, tol);
        sweep::test_support::at_rest(&body, tol)
    };
    let joined = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| match topo::union(a, b, tol)
        .expect("the two unite")
    {
        topo::BooleanResult::Body(out) => out.body,
        topo::BooleanResult::Empty => panic!("a union of blocks is not empty"),
    };
    let near = brick((0.0, 1.0), (0.0, 1.0), (0.0, 2.0));
    let bridge = brick((0.0, 2.0), (0.0, 2.0), (1.5, 2.0));
    let far = brick((1.0, 2.0), (1.0, 2.0), (0.0, 2.0));
    let pinched = joined(&joined(&near, &bridge), &far).into_body();
    assert_eq!(pinched.solids().count(), 1, "one solid");
    // The upright edges about `(x, 1)` at half height, and what places a
    // tool's edge crossing the first of them.
    let crossed = |x: f64| {
        let mut body = pinched.clone();
        let tool: Body<f64> =
            sweep::test_support::brick((x - 0.4, x + 0.4), (1.0, 1.2), (0.5, 0.7), tol);
        topo::graft_disjoint(&mut body, &tool).expect("the tool grafts");
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let on = |p: Point3<f64>| (p.x - x).abs() < 1e-9 && (p.y - 1.0).abs() < 1e-9;
        let upright: Vec<EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (v, w) = body.edge_vertices(e).unwrap();
                on(at(v)) && on(at(w)) && at(v).z.min(at(w).z) < 0.5
            })
            .collect();
        let b = edge_between(&body, [[x - 0.4, 1.0, 0.5], [x + 0.4, 1.0, 0.5]]);
        let crossing = CensusContact::EdgeEdgeCross {
            a: upright[0],
            b,
            side: None,
        };
        (upright.len(), placed(&body, crossing).map(|p| p.len()))
    };
    assert_eq!(crossed(1.0), (2, None), "two edges on the pinched line");
    assert_eq!(crossed(2.0), (1, Some(1)), "one edge that stands alone");
}
