//! **Where three surfaces meet at a vertex, each pair along its own
//! section edge, the body is embedded.** There each of the two faces on
//! one section edge leaves the vertex along another section edge of its
//! own, a spline whose row has no form past the vertex, and the face
//! between is read in no cell as one run on.
//!
//! The two bodies ask the two readings that part such a pair:
//!
//! - a corner under a straight angle read in columns along its next edge
//!   (`topo`'s `injective::along_the_next_edge`);
//! - a shared row read zero by tier 3's fact that the edge lies on the
//!   other face's surface (`injective::edges_on_its_surface`).

#![allow(clippy::unwrap_used)]

use crate::common::departure_floor::each_solid_is_embedded;
use crate::common::germ_pair::{cyl, spin};
use crate::conic_edge_curved_face::{ball, drum_lower};
use core::f64::consts::PI;
use geom_core::{RigidMotion, Tol, Vec3};
use sweep::test_support::finished;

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
