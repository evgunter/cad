//! **A donut united with a prism that it bulges out of is one body in
//! either order of the two.** The prism's walls cut the donut's skin along
//! two closed sections, one round each sharp end. The first divides the skin
//! while the second is still a ring in it, and the join has to say which of
//! the two pieces holds that ring. The order of the operands decides which
//! pieces it asks about, and may not decide whether it can answer.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom::Surface;
use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism, revolved_about_y};
use topo::{AtRestBody, Body};

/// The donut's radii: its ring's, and its tube's.
const RING: f64 = 1.5;
const TUBE: f64 = 0.5;
/// The hexagon's sharp ends stand at `x = ±SHARP`, and its walls run from
/// there to `(±1, ±DEEP)`, in `x` and `z`.
const SHARP: f64 = 1.8;
const DEEP: f64 = 2.5;

/// The donut about `y`.
fn donut(tol: Tol) -> AtRestBody<f64> {
    let end = |y| (Point2::new(RING, y), 1.0);
    let body = revolved_about_y(vec![end(-TUBE), end(TUBE)], Revolution::Full, tol);
    finished("the donut", body, tol)
}

/// The prism over the hexagon, along `y` from -1 to 1.
fn hexagonal(tol: Tol) -> AtRestBody<f64> {
    let hexagon = [
        (-SHARP, 0.0),
        (-1.0, -DEEP),
        (1.0, -DEEP),
        (SHARP, 0.0),
        (1.0, DEEP),
        (-1.0, DEEP),
    ];
    let along_z = prism(
        hexagon.map(|(x, z)| (Point2::new(x, z), 0.0)).to_vec(),
        2.0,
        tol,
    );
    // The turn takes `z` to `-y`.
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let turned =
        topo::transform_rigid(&along_z, &geom_core::test_support::rigid(&turn, tol)).unwrap();
    let up = RigidMotion::translation(Vec3::new(0.0, 1.0, 0.0)).unwrap();
    finished(
        "the prism",
        topo::transform_rigid(&turned, &up).unwrap(),
        tol,
    )
}

/// **The union's volume, read off no Boolean**: the prism, and what of the
/// donut stands outside it.
///
/// The hexagon's area is `2·DEEP·(SHARP + 1)`, over a height of 2. At the
/// tube's angle `t`, `y = TUBE·sin t`, the donut's slice is a ring whose inner
/// circle lies inside the hexagon and whose outer one has the radius
/// `ρ = RING + TUBE·cos t`. Of the disc of radius `ρ`, the part past the four
/// walls `x = SHARP − m·z`, `m = (SHARP − 1)/DEEP`, is
///
/// `A(ρ) = 4 ∫ (√(ρ² − z²) − SHARP + m·z) dz`
///
/// between the two `z ≥ 0` where the circle crosses the wall, the lower one 0
/// once `ρ ≥ SHARP`. The volume outside is `2 ∫ A(ρ)·TUBE·cos t dt`, from 0 to
/// the angle where `ρ` is the wall's distance from the axis. `A` has a
/// corner at `ρ = SHARP`, so the integral is cut there, and each part is
/// summed by Simpson's rule in `s`, `t = end − (end − start)·(1 − s)²`, which
/// takes out the power 3/2 that `A` leaves its far end by.
fn volume_by_slices() -> f64 {
    let slope = (SHARP - 1.0) / DEEP;
    let wall = SHARP / slope.hypot(1.0);
    let past_the_walls = |rho: f64| {
        let (a, half_b) = (1.0 + slope * slope, SHARP * slope);
        let root = (half_b * half_b - a * (SHARP * SHARP - rho * rho))
            .max(0.0)
            .sqrt();
        let (lo, hi) = (((half_b - root) / a).max(0.0), (half_b + root) / a);
        let under = |z: f64| {
            let circle = z * (rho * rho - z * z).sqrt() + rho * rho * (z / rho).asin();
            0.5 * circle - SHARP * z + 0.5 * slope * z * z
        };
        4.0 * (under(hi) - under(lo))
    };
    let part = |start: f64, end: f64| {
        const N: usize = 2000;
        let at = |k: usize| {
            let left = 1.0 - k as f64 / N as f64;
            let t = end - (end - start) * left * left;
            past_the_walls(RING + TUBE * t.cos()) * TUBE * t.cos() * 2.0 * (end - start) * left
        };
        let inner: f64 = (1..N)
            .map(|k| at(k) * if k % 2 == 1 { 4.0 } else { 2.0 })
            .sum();
        (at(0) + inner + at(N)) / (3.0 * N as f64)
    };
    let angle = |rho: f64| ((rho - RING) / TUBE).acos();
    let outside = 2.0 * (part(0.0, angle(SHARP)) + part(angle(SHARP), angle(wall)));
    2.0 * 2.0 * DEEP * (SHARP + 1.0) + outside
}

#[test]
fn a_donut_and_a_prism_unite_in_either_order() {
    let tol = Tol::witness();
    let (donut, prism) = (donut(tol), hexagonal(tol));
    let expected = volume_by_slices();
    // The pad measured 1.086e-5 at ε 1e-6, 5.13e-8 at 1e-9 and 2.08e-10 at
    // 1.37e-12: the envelopes of the cut edges' images, which stand near ε
    // (`work/sect/a-long-spans-image-envelope-is-left-near-eps-so-a-volumes-pad-stands-there.md`).
    let pad_at_most = match tol.eps() {
        eps if eps > 1e-7 => 1.2e-5,
        eps if eps > 1e-10 => 6e-8,
        _ => 2.2e-10,
    };
    for (order, a, b) in [
        ("donut first", &donut, &prism),
        ("prism first", &prism, &donut),
    ] {
        let united = topo::union(a, b, tol).unwrap_or_else(|e| panic!("{order}: refused: {e:?}"));
        let united = &united.body().expect("a union of two solids").body;
        let m = topo::mass_properties(united, tol, topo::test_support::pinned_resolution(tol))
            .unwrap_or_else(|e| panic!("{order}: does not measure: {e:?}"))
            .met()
            .unwrap_or_else(|e| panic!("{order}: stops short of its resolution: {e:?}"));
        assert!(
            (m.volume - expected).abs() <= m.volume_pad + 1e-11,
            "{order}: {} ± {} against {expected} by slices",
            m.volume,
            m.volume_pad
        );
        assert!(
            m.volume_pad <= pad_at_most,
            "{order}: the pad {} is past {pad_at_most}",
            m.volume_pad
        );
        let body: &Body<f64> = united;
        let tori = body
            .faces()
            .filter(|&(f, _)| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
            .count();
        // The prism's eight faces, and the donut's two bulges.
        assert_eq!(
            (body.faces().count(), tori),
            (10, 2),
            "{order}: faces, tori"
        );
    }
}
