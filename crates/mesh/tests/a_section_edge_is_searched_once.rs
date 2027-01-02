//! **An edge where two curved faces meet is searched once, and not once a
//! tessellation.** The chord schedule asks the speed of the edge's image
//! over tens of its pieces, and that is most of what meshing a small body
//! with a ball, a cone or a ring in it costs. What the asks read depends on
//! the image's numbers alone, and it is counted here where it is formed
//! (`geom_brep::pcurve_cache::net_speeds_formed`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::pcurve_cache::net_speeds_formed;
use geom_core::{Affine3, Tol, Vec3};
use topo::AtRestBody;

use crate::reach_probes::{ball, rod};

/// The ball of radius 0.29 centred `x` off the axis of a rod of radius
/// 0.5, cut out of it.
fn dimpled(x: f64, tol: Tol) -> AtRestBody<f64> {
    let to = Affine3::translation(Vec3::new(x, 0.0, 0.0));
    let ball = topo::transform_rigid(&ball(0.29), &geom_core::test_support::rigid(&to, tol))
        .expect("a ball moves");
    let ball = sweep::test_support::finished("the ball", ball, tol);
    let cut = topo::subtract(&rod(0.5, -1.0, 2.0), &ball, tol).expect("the ball cuts the rod");
    let cut = cut.body().expect("a body is left");
    sweep::test_support::finished("the dimpled rod", cut.body.clone().into_body(), tol)
}

/// How many images' tables `mesh` forms, and how many of their spans it
/// works out.
fn formed(mesh: impl FnOnce()) -> (usize, usize) {
    let before = net_speeds_formed();
    mesh();
    let after = net_speeds_formed();
    (after.0 - before.0, after.1 - before.1)
}

/// **A second tessellation forms no table and works no span out**, and one
/// at another δ, whose schedules cut elsewhere, forms no table. The ball's
/// face reads the section's edges on their projected images, one table
/// each.
///
/// Red where the reading is held by one tessellation, or an ask is keyed by
/// anything but its image and its span.
#[test]
fn a_second_tessellation_searches_no_edge_again() {
    let tol = Tol::witness();
    let body = dimpled(0.503, tol);
    let mesh = |delta: f64| {
        mesh::tessellate(&body, delta, tol).expect("the dimpled rod meshes");
    };
    let (tables, spans) = formed(|| mesh(1e-2));
    assert!(
        tables > 0 && spans > tables,
        "the search asks each image over its pieces: {tables} tables, {spans} spans"
    );
    assert_eq!(formed(|| mesh(1e-2)), (0, 0), "again");
    assert_eq!(formed(|| mesh(2e-3)).0, 0, "at another delta");
    assert_eq!(formed(|| mesh(2e-3)), (0, 0), "and again there");
}
