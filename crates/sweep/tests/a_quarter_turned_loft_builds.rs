//! **A loft whose top corners are listed from the second reads a crease
//! along every edge.** Its corners turn a quarter by correspondence alone,
//! so its walls twist, and near the top rim they bend to a radius near a
//! millimetre with their normals nowhere zero. Every rim and strut still
//! crosses far past the band there, and is marked so. Red where a wall
//! that bends that hard reads no arm to lever the crossing at.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::stacked_at;
use topo::ContactMark;

#[test]
fn a_loft_whose_corners_turn_a_quarter_is_creased_along_every_edge() {
    let tol = Tol::witness();
    let straight = |pts: [(f64, f64); 4]| {
        vec![bulge_loop(
            pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
        )]
    };
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let trapezoid = [(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut top = square;
    top.rotate_left(1);
    let body = sweep::loft_body::<f64>(
        &[straight(square), straight(trapezoid), straight(top)],
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the twisted loft builds")
    .body
    .into_body();
    let marks = topo::contact_marks(&body, tol).expect("the body is valid");
    assert_eq!(marks.iter().count(), 12, "four struts and eight rims");
    let other: Vec<_> = marks
        .iter()
        .filter(|(_, m)| **m != ContactMark::Transverse)
        .collect();
    assert!(other.is_empty(), "every edge is a crease: {other:?}");
}
