//! **An ellipse's distance from below is never past the distance and
//! reads it** ([`Ellipse::distance_below`]), against the least of
//! `|p − q|` over the ellipse's points `q`, searched with no multiplier:
//! a scan of the whole turn and a golden-section search about its least
//! samples.

use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};

use super::{Conic, Ellipse, Frame};

/// The least of `f` over `[lo, hi]`: `samples` of it, and a
/// golden-section search about each one no greater than its neighbours.
fn least(f: impl Fn(f64) -> f64, (lo, hi): (f64, f64), samples: u32) -> f64 {
    let step = (hi - lo) / f64::from(samples);
    let at = |k: u32| lo + step * f64::from(k);
    let values: Vec<f64> = (0..=samples).map(|k| f(at(k))).collect();
    let golden = (5f64.sqrt() - 1.0) / 2.0;
    (0..=samples)
        .filter(|&k| {
            let v = values[k as usize];
            (k == 0 || v <= values[k as usize - 1]) && (k == samples || v <= values[k as usize + 1])
        })
        .map(|k| {
            let (mut a, mut b) = (at(k) - step, at(k) + step);
            for _ in 0..80 {
                let (c, d) = (b - golden * (b - a), a + golden * (b - a));
                if f(c) < f(d) {
                    b = d;
                } else {
                    a = c;
                }
            }
            f(0.5 * (a + b)).min(values[k as usize])
        })
        .fold(f64::INFINITY, f64::min)
}

fn at_interval(e: &Ellipse<f64>) -> Ellipse<Interval> {
    let crate::Curve3::Ellipse(lifted) =
        crate::Curve3::Ellipse(*e).fixture_at(geom_core::lift::Stated(Interval::from_f64))
    else {
        unreachable!("an ellipse lifts to an ellipse")
    };
    lifted
}

fn boxed(p: Point3<f64>, pad: f64) -> Point3<Interval> {
    let b = |x: f64| Interval::from_bounds(x - pad, x + pad);
    Point3::new(b(p.x), b(p.y), b(p.z))
}

/// **A steep cut of the unit cylinder, read from the middle of the arc
/// it leaves on the cylinder's rim.** The plane at `ψ` off the wall
/// meets it in `(cos t, sin t, (1 − cos t)/tan ψ)`, an ellipse `1/sin ψ`
/// long and 1 wide; `(1, 0, 1)` stands about `√(2ψ)` from it, off both
/// of its sides, with its tip's centre of curvature far behind. The
/// distance is read from the cylinder's own parameter. Held at the
/// ellipse's tip and at its centre, the bound is the distance, where its
/// gauge reads about `ψ`.
#[test]
fn a_point_between_a_long_ellipses_sides_reads_its_distance() {
    for psi in [1e-3_f64, 1e-4, 1e-5, 3e-6] {
        let tan = psi.tan();
        let truth = least(
            |t: f64| {
                let drop = 2.0 * (t / 2.0).sin().powi(2);
                (drop.powi(2) + t.sin().powi(2) + (1.0 - drop / tan).powi(2)).sqrt()
            },
            (-3.0 * (2.0 * psi).sqrt(), 3.0 * (2.0 * psi).sqrt()),
            2_000,
        );
        assert!((truth / (2.0 * psi).sqrt() - 1.0).abs() < 2.0 * psi.sqrt());
        // Down the long axis from the tip.
        let along = Vec3::new(-psi.sin(), 0.0, psi.cos());
        let normal = Vec3::new(psi.cos(), 0.0, psi.sin());
        let long = 1.0 / psi.sin();
        let semis = (Size::fixture(long), Size::fixture(1.0));
        let tip = Point3::new(1.0, 0.0, 0.0);
        let station = Point3::new(1.0, 0.0, 1.0);
        let anchored = Ellipse::anchored_at(Frame::new(tip, normal, -along), semis, (1.0, 0.0));
        let centred = Ellipse::new(
            Frame::new(tip + along * long, normal, -along),
            semis.0,
            semis.1,
        );
        for (held, e) in [("at its tip", anchored), ("at its centre", centred)] {
            // A centre a hundred thousand off carries its own rounding.
            let slack = 1e-15 * long / truth;
            let float = e.distance_below(station);
            assert!(
                float <= truth * (1.0 + slack) && float >= truth * (1.0 - 1e-6 - slack),
                "ψ {psi:e} held {held}: {float} against {truth}"
            );
            let interval = at_interval(&e).distance_below(boxed(station, 0.0));
            assert!(
                interval.is_certified()
                    && interval.lo() <= truth * (1.0 + slack)
                    && interval.lo() >= truth * (1.0 - 1e-5 - slack)
                    && interval.hi() <= truth * (1.0 + 1e-5 + slack),
                "ψ {psi:e} held {held}: {interval:?} against {truth}"
            );
            assert!(
                e.gauge_at(0.0).distance_below(station) < 0.1 * truth,
                "ψ {psi:e}: the gauge does not read this station"
            );
        }
    }
}

/// **A point just inside a long ellipse's tip and off its axis reads its
/// distance**: the multiplier climbs to it from zero in steps that start
/// small, and too few of them read an eighth.
#[test]
fn a_point_just_inside_a_long_tip_reads_its_distance() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (b, x, y) in [
        (33.928_505, -0.062_723_7, 33.689_648_7),
        (197.627_367, -0.062_723_7, 196.236_073),
        (16_182.774_85, -0.062_723_7, 16_068.848_28),
    ] {
        let e = Ellipse::new(frame, Size::fixture(1.0), Size::fixture(b));
        let p = Point3::new(x, y, 0.0);
        let truth = least(|s| e.point_at(s).distance(p), (0.0, f64::tau()), 20_000);
        let read = e.distance_below(p);
        assert!(
            read > 0.99 * truth && read <= truth * (1.0 + 1e-9),
            "1 by {b}: {read} against {truth}"
        );
    }
}

/// **Never past the distance, never under the gauge, and within a tenth
/// of the distance at an ordinary width**: round, wide and thin ellipses,
/// each from points on, beside, inside, outside and far off it and off
/// its plane, at `f64`, at `Interval` and over a box of points, whose
/// low end is under every one of its corners' distances.
#[test]
fn the_bound_is_under_the_distance_everywhere_and_near_it() {
    let origin = Point3::new(0.4, -0.7, 0.2);
    let frame = Frame::new(
        origin,
        Vec3::new(0.3, -0.2, 0.93),
        Vec3::new(1.0, 0.5, -0.1),
    );
    let mut read = 0;
    for (a, b) in [(1.0, 1.0), (2.0, 1.9), (1.0, 3.0), (30.0, 1.0), (1.0, 1e3)] {
        let e = Ellipse::new(frame, Size::fixture(a), Size::fixture(b));
        let lifted = at_interval(&e);
        let (u, v) = e.plane_basis();
        let n = u.cross(v);
        for k in 0..13 {
            let t = 0.5 * f64::from(k) + [0.0, 1e-3][k as usize % 2];
            for scale in [0.0, 1e-4, 0.3, 0.9, 1.0 - 1e-6, 1.0, 1.0 + 1e-6, 1.4, 20.0] {
                let height = [0.0, 0.0, 0.05][(k as usize + read) % 3];
                let p = origin + u * (a * scale * t.cos()) + v * (b * scale * t.sin()) + n * height;
                let distance =
                    |p: Point3<f64>| least(|s| e.point_at(s).distance(p), (0.0, f64::tau()), 720);
                let truth = distance(p);
                let slack = 1e-14 * (a.max(b) + p.distance(origin)) * scale.max(1.0);
                let float = e.distance_below(p);
                let what = format!("({a}, {b}) at {scale} of {t}, {height} up");
                assert!(float <= truth + slack, "{what}: {float} past {truth}");
                assert!(
                    float >= e.gauge_at(0.0).distance_below(p),
                    "{what}: under the gauge"
                );
                assert!(
                    a.max(b) > 100.0 || float >= 0.9 * truth - slack,
                    "{what}: {float} is no near reading of {truth}"
                );
                let point = lifted.distance_below(boxed(p, 0.0));
                assert!(
                    point.is_certified() && point.lo() <= truth + slack,
                    "{what}: {point:?} past {truth}"
                );
                let pad = 0.01;
                let low = lifted.distance_below(boxed(p, pad)).lo();
                let corner = Point3::new(p.x - pad, p.y + pad, p.z - pad);
                assert!(
                    low <= truth.min(distance(corner)) + slack,
                    "{what}: a box reads {low} past one of its points"
                );
                read += 1;
            }
        }
    }
    assert_eq!(read, 5 * 13 * 9);
}
