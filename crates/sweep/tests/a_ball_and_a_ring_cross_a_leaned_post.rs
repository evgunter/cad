//! **A ball, a ring and a cone that cross a leaned wall combine with it** in
//! all four ways, the wall a post's and a bore's: what a tool shares with the
//! post is, at every height, the lens of two circles, and with the bored slab
//! the rest of the tool.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{OPS, four, same};
use crate::a_plane_splits_a_leaned_wall::{LEAN, tol, volume};
use crate::a_round_wall_clear_of_a_leaned_one_combines::{leaned, turned};
use geom_core::{RigidMotion, Vec3};
use sweep::test_support::{ball_poled, ball_poled_z, finished};
use topo::AtRestBody;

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

/// **Each result holds what the tool, of volume `whole`, and the wall's body
/// make with `shared` of the tool inside the wall**: against the post and
/// against the slab bored by it, whose material is on the wall's other side.
fn holds(what: &str, bored: bool, tool: &AtRestBody<f64>, whole: f64, shared: f64) {
    let body = leaned::<f64>(bored);
    let (what, meet) = if bored {
        (format!("{what} in the bore"), whole - shared)
    } else {
        (format!("{what} in the post"), shared)
    };
    let of = volume(&what, &body).0;
    let want = [of + whole - meet, meet, of - meet, whole - meet];
    for (op, (got, want)) in four(&what, &body, tool).iter().zip(want).enumerate() {
        same(&format!("{what}, {}", OPS[op]), got.volume, (want, 1e-8));
    }
}

/// `body` moved along `v`.
fn moved(body: &AtRestBody<f64>, v: Vec3<f64>) -> AtRestBody<f64> {
    let to = RigidMotion::translation(v).unwrap();
    finished("moved", topo::transform_rigid(body, &to).unwrap(), tol())
}

/// A ball across the wall's flank.
fn ball(bored: bool) {
    let (at, r) = ((1.2, 0.1), 0.5);
    let ball = finished(
        "the ball",
        ball_poled_z(r, Vec3::new(at.0, at.1, 1.0), tol()),
        tol(),
    );
    let shared = over(1.0, r, |z| {
        lens(at, (r * r - (z - 1.0).powi(2)).max(0.0).sqrt(), z)
    });
    holds("a ball", bored, &ball, 4.0 / 3.0 * PI * r.powi(3), shared);
}

/// A small ball let into the wall off every edge, its chart turned: at some
/// of the turns the ball's own seam meets the wall, and at the others no edge
/// of either solid meets a face of the other, and the ball is cut in along a
/// meridian that does.
///
/// Mutants: the elliptic wall left out of the kinds that a sphere is cut in
/// against, and out of those that the section pass takes.
fn ball_let_in(bored: bool, turns: impl Iterator<Item = u8>) {
    let (r, z) = (0.15, 0.5 * LEAN[2]);
    let (s, c) = 4.0_f64.sin_cos();
    let at = (LEAN[0] / LEAN[2] * z + c, LEAN[1] / LEAN[2] * z + s);
    let shared = over(z, r, |h| {
        lens(at, (r * r - (h - z).powi(2)).max(0.0).sqrt(), h)
    });
    for turn in turns {
        let (s, c) = (0.2 + PI / 6.0 * f64::from(turn)).sin_cos();
        let ball = finished(
            "the ball",
            ball_poled(r, Vec3::new(at.0, at.1, z), Vec3::new(c, s, 0.3), tol()),
            tol(),
        );
        let whole = 4.0 / 3.0 * PI * r.powi(3);
        holds(
            &format!("a ball let in at turn {turn}"),
            bored,
            &ball,
            whole,
            shared,
        );
    }
}

/// A ring whose tube runs through the wall twice.
fn ring(bored: bool) {
    let (at, big, r) = ((2.35, -0.2), 2.0, 0.25);
    let ring = moved(
        &turned(&[(big + r, 1.0, 1.0), (big - r, 1.0, 1.0)]),
        Vec3::new(at.0, at.1, 0.0),
    );
    let shared = over(1.0, r, |z| {
        let tube = (r * r - (z - 1.0).powi(2)).max(0.0).sqrt();
        lens(at, big + tube, z) - lens(at, big - tube, z)
    });
    holds("a ring", bored, &ring, 2.0 * PI * PI * big * r * r, shared);
}

/// A cone's frustum across the wall's flank, its two rims with it.
fn frustum(bored: bool) {
    let (at, (z0, r0), (z1, r1)) = ((1.2, 0.1), (0.6, 0.5), (1.4, 0.3));
    let frustum = moved(
        &turned(&[(0.0, z0, 0.0), (r0, z0, 0.0), (r1, z1, 0.0), (0.0, z1, 0.0)]),
        Vec3::new(at.0, at.1, 0.0),
    );
    let half = 0.5 * (z1 - z0);
    let shared = over(z0 + half, half, |z| {
        lens(at, r0 + (r1 - r0) * (z - z0) / (z1 - z0), z)
    });
    let whole = PI * (z1 - z0) * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0;
    holds("a frustum", bored, &frustum, whole, shared);
}

#[test]
fn a_ball_combines_with_a_leaned_post() {
    ball(false);
}

#[test]
fn a_ball_combines_with_a_leaned_bore() {
    ball(true);
}

#[test]
fn a_ball_let_into_a_leaned_post_combines_however_it_is_turned() {
    ball_let_in(false, 0..12);
}

#[test]
fn a_ball_let_into_a_leaned_bore_combines_however_it_is_turned() {
    ball_let_in(true, (0..12).step_by(3));
}

#[test]
fn a_ring_combines_with_a_leaned_post() {
    ring(false);
}

#[test]
fn a_ring_combines_with_a_leaned_bore() {
    ring(true);
}

#[test]
fn a_frustum_combines_with_a_leaned_post() {
    frustum(false);
}

#[test]
fn a_frustum_combines_with_a_leaned_bore() {
    frustum(true);
}
