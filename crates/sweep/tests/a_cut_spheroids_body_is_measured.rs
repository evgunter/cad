//! **A spheroid's body with a notch in it, or cut by a plane aslant, is
//! measured**, volume and area, prolate and oblate to 100:1: at `f64`
//! through the measure door, a face with an edge aslant by the certified
//! quadrature and one of parallels and meridians by its closed form.
//!
//! No body cut aslant from a spheroid comes to rest yet, so each is a
//! ball's, cut and finished, and then stretched (`topo::test_support::stretched_along`),
//! and is measured unvalidated.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Dual64, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y, revolved_about_y_at};
use topo::test_support as ts;
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

const RATIOS: [f64; 6] = [1.0, 1.5, 10.0, 100.0, 0.1, 0.01];

/// The unit ball, its poles on `y`.
fn ball() -> AtRestBody<f64> {
    let half_disc = vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let ball = revolved_about_y(half_disc, Revolution::Full, tol());
    finished("the ball", ball, tol())
}

/// The box between two corners, turned about the origin's `z` by `lean`
/// after its own placing.
fn block(lo: [f64; 3], hi: [f64; 3], lean: f64) -> AtRestBody<f64> {
    let [x, y, z] = [0, 1, 2].map(|k| (lo[k], hi[k]));
    let block = brick(x, y, z, tol());
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), lean);
    let turned = topo::transform_rigid(&block, &geom_core::test_support::rigid(&turn, tol()));
    finished("the box", turned.unwrap(), tol())
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Body<f64> {
    let cut = topo::subtract(a, b, tol()).unwrap();
    Body::clone(&cut.body().unwrap().body)
}

fn common(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Body<f64> {
    let met = topo::intersect(a, b, tol()).unwrap();
    Body::clone(&met.body().unwrap().body)
}

/// The stretched body's volume, its enclosure's half width, and its area.
fn measured(name: &str, body: &Body<f64>, ratio: f64) -> (f64, f64, f64) {
    let body = ts::stretched_along(body, (Point3::origin(), Vec3::unit_y()), ratio, tol());
    // Raw door: the stretch certifies nothing, so the body is not at rest,
    // and its measure is the subject.
    let settle = topo::Settle::Resolution(geom_core::quantity::Length::from_meters(tol().eps()));
    let (_, held) = ts::measure_to(&body, settle, tol())
        .unwrap_or_else(|e| panic!("{name}, ratio {ratio}: {e}"));
    let (lo, hi) = held.volume.expect("an enclosure").pair();
    (0.5 * (lo + hi), 0.5 * (hi - lo), held.surface_area)
}

/// **A ball cut by a plane leaning 0.7 off its axis, 0.3 out, stretched**:
/// the cap's volume is its ball's times the ratio, and its area the
/// oracle's (`scripts/oracles/spheroid_section_area_mpmath.py`) and its
/// flat ellipse's.
///
/// Mutant: the spheroid's face sent to its closed form, which refuses it.
#[test]
fn a_spheroid_cut_by_a_plane_aslant_is_measured() {
    // The half-space `y ≥ 0.3` turned by 0.7 about `z`.
    let cap = common(&ball(), &block([-3.0, 0.3, -3.0], [3.0, 3.0, 3.0], 0.7));
    let areas = [
        4.39822971502571,
        5.813878792557767,
        33.022147467847745,
        328.2370025391704,
        2.4260265216966608,
        2.364485523333355,
    ];
    for (ratio, area) in RATIOS.into_iter().zip(areas) {
        let (volume, half, got) = measured("cap", &cap, ratio);
        let want = PI * 0.7 * 0.7 * (3.0 - 0.7) / 3.0 * ratio;
        assert!(
            (volume - want).abs() <= half + 1e-13 * want,
            "{ratio}: {volume} ± {half} against {want}"
        );
        let (sin, cos) = 0.7_f64.sin_cos();
        let flat = PI * 0.91 * (cos * cos + (ratio * sin).powi(2)).sqrt();
        let miss = (got - area - flat).abs() / (area + flat);
        assert!(miss <= 1e-11, "{ratio}: the area is {miss} off");
    }
}

/// **A dual measures the cut body, and its rates in the ratio**: the volume
/// goes with it, the area is the same oracle's as the certified measure's,
/// and its rate is as its own values' differences.
///
/// Mutant: a face with an edge aslant refused at a dual.
#[test]
fn a_dual_measures_a_spheroid_cut_aslant() {
    let half_disc = [(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)];
    let of = Dual64::constant;
    let half_disc = half_disc.map(|(x, y, bulge)| (Point2::new(of(x), of(y)), of(bulge)));
    let ball = revolved_about_y_at(half_disc.to_vec(), Revolution::Full, tol());
    let ball = finished("the ball", ball, tol());
    let block = brick::<Dual64>((-3.0, 3.0), (0.3, 3.0), (-3.0, 3.0), tol());
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), of(0.7));
    let block = topo::transform_rigid(&block, &geom_core::test_support::rigid(&turn, tol()));
    let block = finished("the box", block.unwrap(), tol());
    let cap = topo::intersect(&ball, &block, tol()).unwrap();
    let cap = Body::clone(&cap.body().unwrap().body);
    let read = |ratio: Dual64| {
        let along = (Point3::origin(), Vec3::unit_y());
        let body = ts::stretched_along(&cap, along, ratio, tol());
        // Raw door: the stretch certifies nothing, so the body is not at
        // rest, and its measure is the subject.
        let read = ts::measure_unvalidated_structural(&body, tol())
            .unwrap_or_else(|e| panic!("ratio {}: {e}", ratio.value));
        (read.closed.volume, read.closed.surface_area)
    };
    for (ratio, curved) in [
        (0.1, 2.4260265216966608),
        (1.5, 5.813878792557767),
        (10.0, 33.022147467847745),
    ] {
        let (volume, area) = read(Dual64::variable(ratio));
        let (sin, cos) = 0.7_f64.sin_cos();
        let whole = curved + PI * 0.91 * (cos * cos + (ratio * sin).powi(2)).sqrt();
        let miss = (area.value - whole).abs() / whole;
        assert!(miss <= 1e-11, "{ratio}: the area is {miss} off");
        let ball = PI * 0.7 * 0.7 * (3.0 - 0.7) / 3.0;
        let off = (volume.value - ball * ratio).abs() + (volume.deriv - ball).abs();
        assert!(off <= 1e-12 * ratio.max(1.0), "{ratio}: {volume:?}");
        let step = 1e-3 * ratio;
        let at = |m: f64| read(of(ratio + m * step)).1.value;
        let want = (8.0 * (at(1.0) - at(-1.0)) - (at(2.0) - at(-2.0))) / (12.0 * step);
        assert!(
            (area.deriv - want).abs() <= 1e-9,
            "{ratio}: {area:?} {want}"
        );
    }
}

/// **A ball with a quarter turn's notch between two parallels, stretched**:
/// the volume is the ball's less a quarter of the zone's, and the area the
/// whole's less a quarter of the zone's and with the notch's four walls'.
///
/// Mutant: the face's area over the poles read without the notch's
/// parallels, or with them the other way round.
#[test]
fn a_notched_spheroid_is_measured() {
    let (y0, y1) = (0.2_f64, 0.6_f64);
    let notched = less(&ball(), &block([0.0, y0, 0.0], [3.0, y1, 3.0], 0.0));
    let zone = |ratio: f64| PI * ratio * ((y1 - y0) - (y1.powi(3) - y0.powi(3)) / 3.0);
    // Half a chord's span of the unit disc from the axis, between the
    // heights, and `∫w` up to a sine, `w² = κ² + (1 − κ²)s²`.
    let half_disc = |y: f64| 0.5 * (y * (1.0 - y * y).sqrt() + y.asin());
    for ratio in RATIOS {
        let (volume, half, area) = measured("notched", &notched, ratio);
        let want = 4.0 / 3.0 * PI * ratio - zone(ratio) / 4.0;
        assert!(
            (volume - want).abs() <= half + 1e-13 * want,
            "{ratio}: {volume} ± {half} against {want}"
        );
        let e2 = 1.0 - ratio * ratio;
        let rise = |s: f64| {
            let e = e2.abs().sqrt();
            let w = (ratio * ratio + e2 * s * s).sqrt();
            let turn = if e2 > 0.0 {
                (e * s / ratio).asinh() / e
            } else if e2 < 0.0 {
                (e * s / ratio).asin() / e
            } else {
                s / ratio
            };
            0.5 * (s * w + ratio * ratio * turn)
        };
        let skin = 4.0 * PI * rise(1.0) - PI / 2.0 * (rise(y1) - rise(y0));
        let floors = PI / 4.0 * ((1.0 - y0 * y0) + (1.0 - y1 * y1));
        let walls = 2.0 * ratio * (half_disc(y1) - half_disc(y0));
        let want = skin + floors + walls;
        let miss = (area - want).abs() / want;
        assert!(miss <= 1e-12, "{ratio}: the area is {miss} off");
    }
}

/// **A bite with four corners and what it takes add up to the whole**: a
/// box leaning 0.4 pushed through a ball's side leaves it, and is cut by
/// it, along the same four arcs aslant, the two faces' shares of the one
/// spheroid. The volumes add to the whole's, and the areas to the whole's and
/// twice the walls', which both have. A wall is its ball's part of a plane,
/// stretched: with `n` that plane's normal, by `√(κ²(1 − n_y²) + n_y²)`.
///
/// Mutant: an edge's part of the area read without its direction.
#[test]
fn a_bite_and_what_it_takes_are_the_whole_spheroid() {
    let bite = block([0.2, -0.3, -0.25], [3.0, 0.35, 0.3], 0.4);
    let (left, taken) = (less(&ball(), &bite), common(&ball(), &bite));
    let whole = less(&ball(), &block([5.0, 5.0, 5.0], [6.0, 6.0, 6.0], 0.0));
    for ratio in RATIOS {
        let ((all, _, skin), (a, da, area_a), (b, db, area_b)) = (
            measured("whole", &whole, ratio),
            measured("left", &left, ratio),
            measured("taken", &taken, ratio),
        );
        assert!(
            (a + b - all).abs() <= da + db + 1e-13 * all,
            "{ratio}: {a} ± {da} and {b} ± {db} against {all}"
        );
        let stretch = |up: f64| (ratio * ratio * (1.0 - up * up) + up * up).sqrt();
        let (sin, cos) = 0.4_f64.sin_cos();
        // From the box's near side out to the ball, over a span of the plane
        // `c` from the centre.
        let to_the_ball = |c: f64, (lo, hi): (f64, f64)| {
            let sq = 1.0 - c * c;
            let disc = |x: f64| 0.5 * (x * (sq - x * x).sqrt() + sq * (x / sq.sqrt()).asin());
            disc(hi) - disc(lo) - 0.2 * (hi - lo)
        };
        let (across, along) = ((-0.3, 0.35), (-0.25, 0.3));
        let walls = 0.65 * 0.55 * stretch(sin)
            + (to_the_ball(across.0, along) + to_the_ball(across.1, along)) * stretch(cos)
            + (to_the_ball(along.0, across) + to_the_ball(along.1, across)) * stretch(0.0);
        let miss = (area_a + area_b - skin - 2.0 * walls).abs() / (area_a + area_b);
        assert!(miss <= 1e-11, "{ratio}: the areas are {miss} off");
    }
}
