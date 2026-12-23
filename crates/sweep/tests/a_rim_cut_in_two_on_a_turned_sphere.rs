//! **Two faces of one sphere, parted by a circle stored as two arcs, are
//! embedded however the ball is turned.** The faces share both arcs and
//! nothing parts them but the circle's plane, which the embedding question
//! offers once for the circle, on both arcs. No record or tie is in it: the
//! ball is one shell, cut along its equator.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::seam_region_common::{sphere_faces, split_faces_at_equator, split_meridians_at_equator};
use geom_core::{Affine3, Band, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

/// The ball cut along its equator, the equator cut in two, then turned
/// `angle` about `x`: its two halves asked of each other and of themselves.
/// At `0` the circle's lift is a point and the plane was always read as one;
/// at `1.2` it is a bracket. *Breaks if* two arcs of one stored circle are
/// offered a plane each, neither of which lies on both.
#[test]
fn a_ball_cut_along_an_equator_in_two_arcs_is_embedded_however_it_is_turned() {
    let tol = Tol::witness();
    let mut ball = ball_poled_z(1.0, Vec3::zero(), tol);
    split_meridians_at_equator(&mut ball, tol);
    split_faces_at_equator(&mut ball, tol);
    let halves = sphere_faces(&ball);
    let on_equator = |p: Point3<f64>| p.z.abs() < 1e-9;
    let equator: Vec<_> = ball
        .edges()
        .filter_map(|(k, e)| {
            let c = ball.get_curve_geom(e.curve)?.certified()?;
            let (t0, t1) = c.params();
            let mid = 0.5 * (t0 + t1);
            on_equator(c.carrier().eval(mid)).then_some((k, mid))
        })
        .collect();
    let [(rim, mid)] = equator[..] else {
        panic!("one equator on {} faces: {equator:?}", halves.len());
    };
    ball.split_edge(rim, mid, tol).unwrap();
    for angle in [0.0, 1.2] {
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), angle);
        let turned =
            topo::transform_rigid(&ball, &geom_core::test_support::rigid(&turn, tol)).unwrap();
        let turned = finished("the cut ball", turned, tol);
        let faces = sphere_faces(&turned);
        assert_eq!(faces.len(), 2, "two halves");
        let read = topo::clearance::embedded(
            &turned.geometric(),
            faces,
            Band::linear(tol).expect("a band"),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        assert!(
            matches!(read.verdict, Embedding::Embedded),
            "turned {angle}: {:?} {:?}",
            read.verdict,
            read.receipt
        );
    }
}
