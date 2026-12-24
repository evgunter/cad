//! **Where three surfaces meet at a vertex, each pair along its own
//! section edge, the body is embedded.** There each of the two faces on
//! one section edge leaves the vertex along another section edge of its
//! own, a spline whose row has no form past the vertex, and the face
//! between is read in no cell as one run on.
//!
//! The bodies ask the two readings that part such a pair:
//!
//! - a corner under a straight angle read in columns along its next edge
//!   (`topo`'s `injective::along_the_next_edge`);
//! - a shared row read zero by tier 3's fact that the edge lies on the
//!   other face's surface (`injective::edges_on_its_surface`).

#![allow(clippy::unwrap_used)]

use crate::common::departure_floor::each_solid_is_embedded;
use crate::common::germ_pair::{cyl, spin};
use crate::conic_edge_curved_face::{ball, drum_lower};
use crate::ellipse_torus::donut;
use core::f64::consts::PI;
use geom_core::{Band, RigidMotion, Tol, Vec3};
use sweep::test_support::finished;
use topo::clearance::{
    Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};

/// **A ball across a drum's slanted rim, less the drum**, needs both
/// readings: either alone refuses at `Departure` on a section edge.
#[test]
fn a_ball_less_the_drum_whose_rim_it_crosses() {
    let (ball, drum) = (ball(0.1, [0.45, 0.0, 0.3]), drum_lower());
    let tol = Tol::witness();
    each_solid_is_embedded(
        "the ball less the drum",
        topo::subtract(&ball, &drum, tol),
        tol,
    );
}

/// **A drum less a tilted rod through its rim** needs the fact, and the
/// fact alone parts it: without it the drum's wall and the rod's refuse
/// at `Departure` on their section edge.
#[test]
fn a_drum_less_a_tilted_rod_through_its_rim() {
    let tol = Tol::witness();
    let moved = |body, by: [f64; 3]| {
        let by = RigidMotion::translation(Vec3::new(by[0], by[1], by[2])).unwrap();
        topo::transform_rigid(&body, &by).unwrap()
    };
    let drum = finished("the drum", moved(cyl(1.0, 1.0), [0.0, 0.0, 1.0]), tol);
    let rod = spin(&cyl(0.3, 1.5), Vec3::unit_x(), PI / 6.0);
    let rod = finished("the rod", moved(rod, [0.95, 0.1, 2.0]), tol);
    each_solid_is_embedded(
        "the drum less the rod",
        topo::subtract(&drum, &rod, tol),
        tol,
    );
}

/// **Two donuts joined, their axes 0.7 apart**: at two vertices each face's
/// first reading runs on past the shared section edge, one at a straight
/// angle and the other, along the join of its tube, at one of 163°. They are
/// parted by the second's corner read up to the vertex, whose two edges' ends
/// lie nearer than the frame sheared to that angle can tell.
#[test]
fn two_donuts_joined_at_a_tilt() {
    let tol = Tol::witness();
    let on = |c, axis| finished("a donut", donut(0.6, 0.2, c, axis), tol);
    let upright = on(Vec3::new(0.0, 0.0, 0.0), Vec3::unit_y());
    let (sin, cos) = 0.7_f64.sin_cos();
    let tilted = on(Vec3::new(0.1, 0.35, 0.2), Vec3::new(0.0, cos, sin));
    each_solid_is_embedded(
        "two donuts joined",
        topo::union(&upright, &tilted, tol),
        tol,
    );
}

/// **A drum with a ring about its axis across its slanted rim** needs a
/// coarse cell's corner split: the cut plane's narrow corner, 18.8°, is read
/// on no chart axis, and in columns along its next edge only in a cell small
/// enough to hold one run of each edge. Refused at the coarse cell, where the
/// ring's face across the edge, past a straight angle, is stuck too, the pair
/// is `Departure`. Asked of each plane face and ring face that share an edge.
///
/// **Below an ε of 1e-11 one such pair is still refused**, valid as it is: it
/// splits to the depth floor on the section edge, though tier 3 keeps both facts
/// there. Pinned as it stands, so that whoever reads it finds this row
/// (`work/embedchart/a-section-edge-between-a-plane-and-a-ring-splits-to-the-floor-at-a-tight-tolerance.md`).
#[test]
fn a_drum_with_a_ring_about_its_axis_across_its_rim() {
    let tol = Tol::witness();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let ring = finished("the ring", donut(0.45, 0.1, z * 0.5, z), tol);
    let built = topo::union(&drum_lower(), &ring, tol).unwrap();
    let at = &built.body().unwrap().body;
    let of = |plane: bool| {
        at.faces()
            .map(|(face, _)| face)
            .filter(|&face| match at.face(face).unwrap().surface().unwrap() {
                geom::Surface::Plane { .. } => plane,
                geom::Surface::Torus { .. } => !plane,
                _ => false,
            })
            .collect::<Vec<_>>()
    };
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let band = Band::linear(tol).unwrap();
    let mut shared = 0;
    let mut refused = 0;
    for plane in of(true) {
        for torus in of(false) {
            let edges = |face| {
                let on = move |e| topo::readback::edge_sides(at, e).unwrap();
                at.edges()
                    .map(|(e, _)| e)
                    .filter(move |&e| <[_; 2]>::from(on(e).faces()).contains(&face))
            };
            if !edges(plane).any(|e| edges(torus).any(|f| f == e)) {
                continue;
            }
            shared += 1;
            let verdict = embedded(&at.geometric(), vec![plane, torus], band, budgets).verdict;
            let departs = matches!(
                verdict,
                Embedding::Refused(EngineRefusal::Uncertified {
                    arm: CertificateArm::Departure,
                    ..
                })
            );
            refused += usize::from(departs);
            assert!(
                departs || matches!(verdict, Embedding::Embedded),
                "{plane:?} and {torus:?}: {verdict:?}"
            );
        }
    }
    assert!(shared > 0, "the plane and the ring share a section edge");
    let tight = band.zero() < 1e-11;
    assert_eq!(refused, usize::from(tight), "pairs refused of {shared}");
}
