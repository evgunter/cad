//! **An ellipse's distance from below is never past the distance and
//! reads it** ([`Ellipse::distance_below`]), against the least of
//! `|p − q|` over the ellipse's points `q`, searched with no multiplier
//! ([`least_of`]).

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real, Size, Vec3};

use super::{Conic, Ellipse, Frame};
use crate::cover::tests::gauge_rows::least_of;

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
        let truth = least_of(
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
/// distance**, whichever axis is the long one: the multiplier's root is
/// far from where either term alone is 1, and the steps from there are
/// too few.
#[test]
fn a_point_just_inside_a_long_tip_reads_its_distance() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (b, x, y) in [
        (33.928_505, -0.062_723_7, 33.689_648_7),
        (180.593_229_118, 0.003_238_513_85, 180.586_997_38),
        (1_905.103_322_98, -8.698_969_83e-5, 1_905.102_206_1),
        (16_182.774_85, -0.062_723_7, 16_068.848_28),
    ] {
        for ((a, b), (x, y)) in [((1.0, b), (x, y)), ((b, 1.0), (y, x))] {
            let e = Ellipse::new(frame, Size::fixture(a), Size::fixture(b));
            let p = Point3::new(x, y, 0.0);
            let truth = least_of(|s| e.point_at(s).distance(p), (0.0, f64::tau()), 20_000);
            let read = e.distance_below(p);
            assert!(
                read > 0.99 * truth && read <= truth * (1.0 + 1e-9),
                "{a} by {b}: {read} against {truth}"
            );
        }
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
    let mut read = 0_usize;
    for (a, b) in [(1.0, 1.0), (2.0, 1.9), (1.0, 3.0), (30.0, 1.0), (1.0, 1e3)] {
        let e = Ellipse::new(frame, Size::fixture(a), Size::fixture(b));
        let lifted = at_interval(&e);
        let (u, v) = e.plane_basis();
        let n = u.cross(v);
        for k in 0..7 {
            let t = 0.9 * f64::from(k) + [0.0, 1e-3][k as usize % 2];
            for scale in [0.0, 1e-4, 0.3, 0.9, 1.0 - 1e-6, 1.0, 1.0 + 1e-6, 1.4, 20.0] {
                let height = [0.0, 0.0, 0.05][(k as usize + read) % 3];
                let p = origin + u * (a * scale * t.cos()) + v * (b * scale * t.sin()) + n * height;
                let distance = |p: Point3<f64>| {
                    least_of(|s| e.point_at(s).distance(p), (0.0, f64::tau()), 256)
                };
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
}

/// **Far from an ellipse the reading is over the distance by no more than
/// ulps of it**, however thin the ellipse and however many times its
/// width away the point: a reading posed on the level cancels squares
/// there, and is over by ulps of the distance over the width.
#[test]
fn a_far_point_reads_its_distance_to_its_last_digits() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for width in [1.0, 1e-3] {
        for aspect in [1.0, 1.7, 1e2, 1e4, 1e7] {
            for far in [1e4, 1.36e5, 1e6, 1e8] {
                let long = width * aspect;
                let e = Ellipse::new(frame, Size::fixture(long), Size::fixture(width));
                for k in 0..7 {
                    let (s, c) = (0.03 + 0.25 * f64::from(k)).sin_cos();
                    let d = 2.0 * long + width * far;
                    let p = Point3::new(d * c, d * s, 0.0);
                    let truth = least_of(|t| e.point_at(t).distance(p), (0.0, f64::tau()), 64);
                    let read = e.distance_below(p);
                    assert!(
                        (read - truth).abs() <= 8.0 * f64::EPSILON * truth,
                        "{long} by {width} from {p:?}: {read} against {truth}, {} ulps",
                        (read - truth) / truth / f64::EPSILON
                    );
                }
            }
        }
    }
}

/// **A point held as a box of a few roundings reads its distance from
/// below at `Interval` too**: beside an ellipse, off a long one's tip and
/// far from a thin one, about a centre and about an anchor.
#[test]
fn a_box_of_a_few_roundings_reads_nearly_the_distance() {
    let origin = Point3::new(0.4, -0.7, 0.2);
    let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
    for (a, b) in [(1.0, 1.0), (2.0, 1.9), (1.0, 3.0), (30.0, 1.0), (1.0, 1e3)] {
        let semis = (Size::fixture(a), Size::fixture(b));
        let centred = Ellipse::new(frame, semis.0, semis.1);
        let anchored = Ellipse::anchored_at(frame, semis, (0.6, 0.8));
        for (held, e) in [("its centre", centred), ("its arc", anchored)] {
            let lifted = at_interval(&e);
            for k in 0..7 {
                let (s, c) = (0.05 + 0.9 * f64::from(k)).sin_cos();
                for (scale, height) in [
                    (0.3, 0.0),
                    (0.99, 0.0),
                    (1.0, 0.05),
                    (1.01, 0.0),
                    (1.4, 0.05),
                    (1e6, 0.0),
                ] {
                    let p = e.center() + Vec3::new(a * scale * c, b * scale * s, height);
                    let pad = 4.0 * f64::EPSILON * p.distance(Point3::origin()).max(a.max(b));
                    let truth = least_of(|t| e.point_at(t).distance(p), (0.0, f64::tau()), 256);
                    let read = lifted.distance_below(boxed(p, pad));
                    assert!(
                        read.is_certified()
                            && read.lo() <= truth * (1.0 + 1e-12)
                            && read.lo() >= 0.98 * truth,
                        "({a}, {b}) held at {held}, {scale} out at {s}, {height} up: {read:?} \
                         against {truth}"
                    );
                }
            }
        }
    }
}

/// **Outside a thin ellipse a box of a ten-thousandth of its offset
/// reads the distance to a few of its own widths**: where the multiplier
/// starts from a term alone, and not from zero, a box's width is not
/// multiplied by the aspect on the way to the root.
#[test]
fn a_box_outside_a_thin_ellipse_reads_the_distance_to_its_own_width() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (a, b) in [(1.0, 1e3), (1e3, 1.0)] {
        let e = Ellipse::new(frame, Size::fixture(a), Size::fixture(b));
        for k in 0..6 {
            let (s, c) = (0.05 + 0.29 * f64::from(k)).sin_cos();
            let p = Point3::new(1.4e3 * c, 1.4e3 * s, 0.0);
            let truth = least_of(|t| e.point_at(t).distance(p), (0.0, f64::tau()), 720);
            let read = at_interval(&e).distance_below(boxed(p, 0.14));
            assert!(
                read.is_certified() && read.lo() <= truth && read.lo() >= 0.997 * truth,
                "({a}, {b}) from {p:?}: {read:?} against {truth}"
            );
        }
    }
}

/// **Semi-axes held as wide boxes leave the reading certified, over the
/// gauge and under the distance** from each ellipse in them, inside,
/// beside and outside: the multiplier stays short of its pole whatever
/// the width.
#[test]
fn wide_semi_axes_leave_the_reading_certified() {
    let origin = Point3::origin();
    for (a, b) in [(1.0, 1.0), (1.0, 3.0), (30.0, 1.0)] {
        for wide in [3e-7, 1e-6, 0.3] {
            let size =
                |x: f64| Size::fixture(Interval::from_bounds(x * (1.0 - wide), x * (1.0 + wide)));
            let lifted = Ellipse::new(
                Frame::new(Point3::<Interval>::origin(), Vec3::unit_z(), Vec3::unit_x()),
                size(a),
                size(b),
            );
            for (x, y) in [
                (0.0, 0.0),
                (0.0, 0.9),
                (0.9, 0.0),
                (0.7, 0.7),
                (1.5, 0.2),
                (0.0, 40.0),
            ] {
                let p = origin + Vec3::new(a * x, b * y, 0.0);
                let read = lifted.distance_below(boxed(p, 0.0));
                let gauge = lifted
                    .gauge_at(Interval::zero())
                    .distance_below(boxed(p, 0.0));
                let what = format!("({a}, {b}) within {wide} from {p:?}: {read:?}");
                assert!(
                    read.is_certified() && read.hi().is_finite() && read.lo() >= gauge.lo(),
                    "{what}, over the gauge's {gauge:?}"
                );
                for (da, db) in [(-wide, -wide), (-wide, wide), (wide, -wide), (wide, wide)] {
                    let (a, b) = (a * (1.0 + da), b * (1.0 + db));
                    let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
                    let e = Ellipse::new(frame, Size::fixture(a), Size::fixture(b));
                    let truth = least_of(|t| e.point_at(t).distance(p), (0.0, f64::tau()), 256);
                    assert!(
                        read.lo() <= truth + 1e-14 * a.max(b),
                        "{what}, past {truth} from the ellipse ({a}, {b})"
                    );
                }
            }
        }
    }
}
