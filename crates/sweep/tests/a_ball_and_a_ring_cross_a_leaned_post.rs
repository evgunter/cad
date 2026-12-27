//! **A ball, a ring and a cone that cross a leaned post's wall combine with
//! it**: what the bodies share is, at every height, the lens of two circles.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{combine, held, same};
use crate::a_plane_splits_a_leaned_wall::{DISC, LEAN, both, tol};
use crate::a_round_wall_clear_of_a_leaned_one_combines::turned;
use geom_core::{RigidMotion, Vec3};
use sweep::test_support::{ball_poled_z, finished};

/// The area that a circle of radius `r` about `(x, y)` shares with the unit
/// post's section at the height `z`.
fn lens((x, y): (f64, f64), r: f64, z: f64) -> f64 {
    let d = (x - LEAN[0] / LEAN[2] * z).hypot(y - LEAN[1] / LEAN[2] * z);
    if r <= 0.0 || d >= 1.0 + r {
        return 0.0;
    }
    if d <= (1.0 - r).abs() {
        return PI * r.min(1.0).powi(2);
    }
    let at = (d * d + 1.0 - r * r) / (2.0 * d);
    let segment = |r: f64, x: f64| {
        let share = (x / r).clamp(-1.0, 1.0);
        r * r * share.acos() - x * (r * r - x * x).max(0.0).sqrt()
    };
    segment(1.0, at) + segment(r, d - at)
}

/// `∫ area dz` over `half` either side of `z`, by the angle whose sine the
/// height is, so that a round end's root enters smooth.
fn over(z: f64, half: f64, area: impl Fn(f64) -> f64) -> f64 {
    let n = 1 << 16;
    let step = PI / f64::from(n);
    (0..n)
        .map(|k| {
            let (s, c) = (step * (f64::from(k) + 0.5) - 0.5 * PI).sin_cos();
            area(z + half * s) * half * c * step
        })
        .sum()
}

/// **A ball let into the post's flank** shares with it the lens of their two
/// sections at each height.
#[test]
fn a_ball_in_a_leaned_posts_flank_holds_its_volume() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let (at, r) = ((1.2, 0.1), 0.5);
    let ball = finished(
        "the ball",
        ball_poled_z(r, Vec3::new(at.0, at.1, 1.0), tol()),
        tol(),
    );
    let got = combine(1, &post, &ball).unwrap_or_else(|e| panic!("{e}"));
    let want = over(1.0, r, |z| {
        lens(at, (r * r - (z - 1.0).powi(2)).max(0.0).sqrt(), z)
    });
    same("the flank", held("the flank", got).volume, (want, 1e-8));
}

/// **A ring whose tube runs through the post** shares with it the lens of its
/// outer circle less its inner one's.
#[test]
fn a_ring_through_a_leaned_post_holds_its_volume() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let (at, big, r) = ((2.35, -0.2), 2.0, 0.25);
    let ring = turned(&[(big + r, 1.0, 1.0), (big - r, 1.0, 1.0)]);
    let to = RigidMotion::translation(Vec3::new(at.0, at.1, 0.0)).unwrap();
    let ring = finished(
        "the ring",
        topo::transform_rigid(&ring, &to).unwrap(),
        tol(),
    );
    let got = combine(1, &post, &ring).unwrap_or_else(|e| panic!("{e}"));
    let want = over(1.0, r, |z| {
        let tube = (r * r - (z - 1.0).powi(2)).max(0.0).sqrt();
        lens(at, big + tube, z) - lens(at, big - tube, z)
    });
    same("the ring", held("the ring", got).volume, (want, 1e-8));
}

/// **A cone's frustum let into the post's flank**, its two rims across the wall
/// with it.
#[test]
fn a_frustum_in_a_leaned_posts_flank_holds_its_volume() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let (at, (z0, r0), (z1, r1)) = ((1.2, 0.1), (0.6, 0.5), (1.4, 0.3));
    let frustum = turned(&[(0.0, z0, 0.0), (r0, z0, 0.0), (r1, z1, 0.0), (0.0, z1, 0.0)]);
    let to = RigidMotion::translation(Vec3::new(at.0, at.1, 0.0)).unwrap();
    let frustum = finished(
        "the frustum",
        topo::transform_rigid(&frustum, &to).unwrap(),
        tol(),
    );
    let got = combine(1, &post, &frustum).unwrap_or_else(|e| panic!("{e}"));
    let half = 0.5 * (z1 - z0);
    let want = over(z0 + half, half, |z| {
        lens(at, r0 + (r1 - r0) * (z - z0) / (z1 - z0), z)
    });
    same("the frustum", held("the frustum", got).volume, (want, 1e-8));
}
