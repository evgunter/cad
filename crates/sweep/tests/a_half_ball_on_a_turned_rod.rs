//! **A half ball on a rod's cap, both turned off the coordinate axes, is united
//! by one record at a point and over a box of no width.** The ball's poles stand
//! on the axis of its rim, and in such a frame doubles put them a rounding off
//! it, which the box holds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Affine3, Bounds, Interval, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y_at;
use topo::FinishedBody as _;

/// What the union records of a rod of radius 1 and length 2 and the half ball on
/// its cap, both turned about `axis` by `angle`.
fn united<T: topo::AtRestPolicy + Bounds>(axis: [f64; 3], angle: f64) -> Recorded {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let axis = Vec3::new(k(axis[0]), k(axis[1]), k(axis[2]));
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, k(angle));
    let turn = geom_core::test_support::rigid(&turn, tol);
    let part = |outline: &[(f64, f64, f64)]| {
        let outline = outline
            .iter()
            .map(|&(x, y, b)| (Point2::new(k(x), k(y)), k(b)));
        let body = revolved_about_y_at::<T>(outline.collect(), Revolution::Full, tol);
        let body = topo::test_support::finished("a part", body, tol);
        body.moved(&turn, tol).expect("a turn carries a body")
    };
    let rod = part(&[
        (0.0, -2.0, 0.0),
        (1.0, -2.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ]);
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let ball = part(&[(0.0, 0.0, 0.0), (1.0, 0.0, quarter), (0.0, 1.0, 0.0)]);
    let bracket = Bracket::open();
    let built = topo::union(&rod, &ball, tol);
    let recorded = bracket.finish();
    built.expect("the union builds");
    recorded
}

/// The frame turned about `(1, 2, 3)` is the one in which the document of
/// `editor-core`'s `a_half_ball_on_a_rod_certifies_interval` was refused at
/// every width. Red where an edge that a pole is off leaves which reading said
/// so.
#[test]
fn a_half_ball_on_a_turned_rod_unites_by_one_record_over_a_thin_box() {
    for (axis, angle) in [
        ([1.0, 2.0, 3.0], 1.1),
        ([1.0, 1.0, 0.0], 0.6),
        ([3.0, 1.0, 2.0], 0.8),
        ([2.0, 1.0, -1.0], 1.9),
        ([1.0, 0.0, 0.0], 0.3),
    ] {
        let (point, thin) = (united::<f64>(axis, angle), united::<Interval>(axis, angle));
        let label = format!("turned about {axis:?} by {angle}");
        assert!(
            thin.escalations.is_empty(),
            "{label}: {:?}",
            thin.escalations
        );
        let parts = (point.verdicts.iter().zip(&thin.verdicts)).position(|(a, b)| a != b);
        assert_eq!(parts, None, "{label}: the first verdict that parts");
        assert_eq!(point.verdicts.len(), thin.verdicts.len(), "{label}");
        assert_eq!(point.marks, thin.marks, "{label}");
    }
}
