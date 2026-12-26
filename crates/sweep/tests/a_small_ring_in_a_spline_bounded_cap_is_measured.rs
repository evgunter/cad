//! **A Boolean that leaves a small ring in a sphere face is measured,
//! however many rounds the ring takes to be decided.** What a cylinder off
//! the ball's centre keeps of the unit ball has a sphere face that one spline
//! bounds. A small ball meets that face inside, so in most results the face
//! has a ring, and round 0 of the quadrature leaves the way that ring winds
//! undecided: its mean width reads from about −0.24 to 0.07 m. The face's
//! first reading goes on to the round that decides it
//! (`geom_brep::props::quad::RoundWindow::first_enclosure`).
//!
//! Every op runs in both operand orders, and each result is sound and holds
//! its volume: the small ball's part of the unit ball is a lens in closed
//! form, and the core's is its slices, two discs' common area each.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_y, finished, revolved_about_y};

use crate::common::differential::{every_op_both_orders, finest_pad, judged_within};
use crate::common::oracles::{ball_volume, lens_volume, simpson};

/// The core's radius, how far its axis passes from the ball's centre, and
/// where along `−x` it starts.
const RADIUS: f64 = 0.5;
const OFF: (f64, f64) = (0.1, 0.05);
const START: f64 = 0.3;

fn tol() -> Tol {
    Tol::witness()
}

/// The area two discs of radii `a` and `b` share, their centres `d` apart.
fn discs(a: f64, b: f64, d: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 || d >= a + b {
        return 0.0;
    }
    if d <= (a - b).abs() {
        return PI * a.min(b).powi(2);
    }
    let x = (d * d + a * a - b * b) / (2.0 * d);
    let segment = |r: f64, h: f64| {
        r * r * (h / r).clamp(-1.0, 1.0).acos() - h * (r * r - h * h).max(0.0).sqrt()
    };
    segment(a, x) + segment(b, d - x)
}

/// The core's volume: the slices of the ball in the cylinder, along `−x`. A
/// slice is smooth but where a disc comes to hold the other, or first meets
/// it, so the panels end there.
fn core_volume() -> f64 {
    let off = OFF.0.hypot(OFF.1);
    let slice = |s: f64| discs((1.0 - s * s).max(0.0).sqrt(), RADIUS, off);
    let at_disc = |r: f64| (1.0 - r * r).sqrt();
    let ends = [START, at_disc(RADIUS + off), at_disc(RADIUS - off), 1.0];
    ends.windows(2)
        .map(|w| {
            let at = |i: i32| w[0] + (w[1] - w[0]) * f64::from(i) / 8.0;
            (0..8)
                .map(|i| simpson(&slice, at(i), at(i + 1)))
                .sum::<f64>()
        })
        .sum()
}

#[test]
fn every_op_with_a_small_ball_in_the_cap_measures() {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let rod = revolved_about_y(
        vec![p(0.0, START), p(RADIUS, START), p(RADIUS, 2.0), p(0.0, 2.0)],
        sweep::Revolution::Full,
        tol(),
    );
    // Its axis from `+y` to `−x`, and its seam to `+z`.
    let about = |axis, angle| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let turn = about(Vec3::unit_z(), FRAC_PI_2) * about(Vec3::unit_y(), -FRAC_PI_2);
    let turned = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&turn, tol()));
    let shift = geom_core::RigidMotion::translation(Vec3::new(0.0, OFF.0, OFF.1)).unwrap();
    let rod = topo::transform_rigid(&turned.unwrap(), &shift).unwrap();
    let ball = finished("the ball", ball_poled_y(1.0, Vec3::zero(), tol()), tol());
    let rod = finished("the rod", rod, tol());
    let core = topo::intersect(&ball, &rod, tol()).unwrap();
    let core = core.body().unwrap().body.clone();

    let (small, latitude) = (0.12, 0.05_f64);
    let middle = Vec3::new(-latitude.cos(), latitude.sin(), 0.0);
    let bead = finished("the small ball", ball_poled_y(small, middle, tol()), tol());
    let volumes = (
        core_volume(),
        ball_volume(small),
        lens_volume(1.0, small, 1.0),
    );
    for (op, built, want) in every_op_both_orders(&core, &bead, volumes, tol()) {
        let line = judged_within(built, Some(want), tol(), finest_pad(tol(), 12.0)).line;
        assert!(line.starts_with("OK SOUND"), "{op}: {line}");
    }
}
