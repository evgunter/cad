//! **A whole conic's support** ([`CoverSpan::Whole`]): never below its
//! centre's over a box of directions, holding every member's, and past
//! none by more than its own rounding at `f64`.

use core::f64::consts::{PI, TAU};

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Size, Vec3};
use test_utils::fuzz::{self, Rng};

use super::super::{Cover, CoverSpan, ParamWindow, Site};
use super::{ipt, iv, ivec, unit};
use crate::curves::boxes::ArcWindow;
use crate::{Curve3, Ellipse, Frame};

/// The box of directions `(−a..a, −1, 0)`, tilted along `x`.
fn tilted(a: f64) -> Vec3<Interval> {
    Vec3::new(Interval::from_bounds(-a, a), iv(-1.0), iv(0.0))
}

/// **Over a box of tilts toward the seam, the support stays at or above
/// the centre's, and within `r·a` of it.** A circle of radius `1/2` at
/// height `1` about `ŷ` with its seam along `x̂`: read along `(δ, −1, 0)`
/// its support is `−1 + |δ|/2`, so over `|δ| ≤ a` it is
/// `[−1, −1 + a/2]`. Red where the whole turn is the window `[0, τ]`,
/// whose crest stands at the seam: the lower end reads `−1 − a/2`.
#[test]
fn a_whole_conics_support_is_never_below_its_centres() {
    let frame = Frame::new(
        Point3::new(iv(0.0), iv(1.0), iv(0.0)),
        ivec(Vec3::unit_y()),
        ivec(Vec3::unit_x()),
    );
    for a in [0.0, 6.7e-6, 1e-3] {
        for (what, cover) in [
            (
                "the arc",
                Cover::arc(&frame, (iv(0.5), iv(0.5)), CoverSpan::Whole).unwrap(),
            ),
            (
                "the carrier",
                Curve3::Circle(crate::Circle::new(
                    Frame::new(Point3::new(0.0, 1.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
                    geom_core::Size::fixture(0.5),
                ))
                .fixture_at(geom_core::lift::Stated(iv))
                .cover()
                .unwrap(),
            ),
        ] {
            let s = cover.support(tilted(a));
            assert!(
                s.lo() >= -1.0 - 1e-15 && s.lo() <= -1.0,
                "{what}, a = {a:e}: the least support reads {}",
                s.lo()
            );
            assert!(
                s.hi() >= -1.0 + a / 2.0 && s.hi() <= -1.0 + a / 2.0 + 1e-15,
                "{what}, a = {a:e}: the greatest support reads {}",
                s.hi()
            );
        }
    }
}

/// **A box of directions holds each member's support, and at `f64` the
/// support falls short of the conic by no more than its rounding**: for
/// circles and ellipses in random poses and seams, a direction tilted off
/// the plane's normal by nothing, by `1e-12` to `1e-3`, or by a wide
/// angle, and a box about it.
///
/// - The `Interval` support over the box holds the support at each
///   sampled member, and the box's own is at most the box's width times
///   the conic's reach past the members' greatest.
/// - The `f64` support of a member lies in that member's enclosure, which
///   is at most `16` ulps of the conic's scale wide. So it is
///   `4e-15·scale` off at most, against the `12·ε` a reader pads each
///   side by, `1.2e-11` at the smallest ε.
#[test]
fn a_whole_conics_support_holds_every_member() {
    let mut rng = fuzz::start("cover::a_whole_conics_support_holds_every_member");
    for case in 0..fuzz::scaled(300) {
        let axis = unit(&mut rng);
        let (u_ref, v_ref) = {
            let (u, v) = axis.orthonormal_basis();
            let t = rng.range(0.0, TAU);
            let u = (u * t.cos() + v * t.sin()).normalize();
            (u, axis.cross(u))
        };
        let c = super::point(&mut rng, 3.0);
        let (a, b) = if case % 2 == 0 {
            let r = rng.range(0.1, 2.0);
            (r, r)
        } else {
            (rng.range(0.1, 2.0), rng.range(0.1, 2.0))
        };
        let frame = Frame::new(c, axis, u_ref);
        let iframe = Frame::new(ipt(c), ivec(axis), ivec(u_ref));
        let whole = Cover::arc(&frame, (a, b), CoverSpan::Whole).unwrap();
        let iwhole = Cover::arc(&iframe, (iv(a), iv(b)), CoverSpan::Whole).unwrap();
        let scale = c.x.abs() + c.y.abs() + c.z.abs() + a + b;
        for tilt in [0.0, 1e-12, 1e-9, 1e-6, 1e-3, rng.range(0.1, PI)] {
            // Along the seam half the time, where a window's crest test
            // cannot tell.
            let towards = if rng.unit() < 0.5 {
                u_ref
            } else {
                let t = rng.range(0.0, TAU);
                u_ref * t.cos() + v_ref * t.sin()
            };
            let d = axis * tilt.cos() + towards * tilt.sin();
            let w = [0.0, 1e-9, 1e-6][case % 3];
            let boxed = Vec3::new(
                Interval::from_bounds(d.x - w, d.x + w),
                Interval::from_bounds(d.y - w, d.y + w),
                Interval::from_bounds(d.z - w, d.z + w),
            );
            let over = iwhole.support(boxed);
            let mut most = f64::NEG_INFINITY;
            for _ in 0..8 {
                let mut off = |x: f64| x + w * rng.range(-1.0, 1.0);
                let m = Vec3::new(off(d.x), off(d.y), off(d.z));
                let exact = iwhole.support(ivec(m));
                assert!(
                    over.lo() <= exact.hi() && exact.lo() <= over.hi(),
                    "#{case} tilt {tilt:e}: the box reads {over:?}, a member {exact:?}; {}",
                    fuzz::replay()
                );
                most = most.max(exact.hi());
                let at_f64 = whole.support(m);
                assert!(
                    exact.lo() <= at_f64 && at_f64 <= exact.hi(),
                    "#{case} tilt {tilt:e}: f64 reads {at_f64}, the member {exact:?}; {}",
                    fuzz::replay()
                );
                let width = exact.hi() - exact.lo();
                assert!(
                    width <= 16.0 * f64::EPSILON * scale,
                    "#{case} tilt {tilt:e}: the member {exact:?} is {width:e} wide; {}",
                    fuzz::replay()
                );
                // Every point of the conic is at most the box's support.
                let t = rng.range(0.0, TAU);
                let p = c + u_ref * (a * t.cos()) + v_ref * (b * t.sin());
                let height = (p - Point3::origin()).dot(m);
                assert!(
                    height <= over.hi() + 4.0 * f64::EPSILON * scale,
                    "#{case} tilt {tilt:e}: a point stands {height} past {over:?}; {}",
                    fuzz::replay()
                );
            }
            let loose = 8.0 * w * scale + 64.0 * f64::EPSILON * scale;
            assert!(
                over.hi() <= most + loose,
                "#{case} tilt {tilt:e}: the box reads {over:?}, its members at most {most}; {}",
                fuzz::replay()
            );
        }
    }
}

/// **The whole conic's distances are its own, wherever the site's
/// azimuth stands against the seam**: from a point at the seam's azimuth
/// the nearest and the farthest are `|ρ − r|` and `ρ + r`, tight at
/// `Interval`. Red where the crest test is asked of `[0, τ]`: an
/// enclosure cannot tell there, and takes the seam's end too.
#[test]
fn a_whole_circles_distances_ask_nothing_at_its_seam() {
    let frame = Frame::new(
        ipt(Point3::origin()),
        ivec(Vec3::unit_z()),
        ivec(Vec3::unit_x()),
    );
    let circle = Cover::arc(&frame, (iv(1.0), iv(1.0)), CoverSpan::Whole).unwrap();
    for x in [3.0, -3.0] {
        let (near, far) = circle.distance_range(&Site::Point(ipt(Point3::new(x, 0.0, 0.0))));
        assert!(
            near.lo() <= 2.0 && near.hi() >= 2.0 && near.hi() - near.lo() < 1e-14,
            "x = {x}: the nearest reads {near:?}"
        );
        assert!(
            far.lo() <= 4.0 && far.hi() >= 4.0 && far.hi() - far.lo() < 1e-14,
            "x = {x}: the farthest reads {far:?}"
        );
    }
}

/// **A window stays a window**: an arc short of a turn by `1e-3` whose
/// crest stands in the gap reads its end, below the whole conic's crest,
/// and the whole turn's window reads the crest.
#[test]
fn a_window_short_of_a_turn_is_not_the_whole() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let gap = 1e-3;
    let arc = Cover::arc(&frame, (1.0, 1.0), ParamWindow::new(gap, TAU - gap)).unwrap();
    let whole = Cover::arc(&frame, (1.0, 1.0), CoverSpan::Whole).unwrap();
    assert!((arc.support(Vec3::unit_x()) - gap.cos()).abs() < 1e-15);
    assert_eq!(whole.support(Vec3::unit_x()), 1.0);
    assert_eq!(
        ArcWindow::of(CoverSpan::Whole).extent(0.0, 3.0, 4.0),
        (-5.0, 5.0)
    );
}

/// **Poison stays poison over the whole turn**, which asks no question
/// that would carry it: in the harmonic, and in a site.
#[test]
fn a_whole_turns_poison_is_not_dropped() {
    for (p, q) in [(f64::NAN, 1.0), (1.0, f64::NAN)] {
        let (lo, hi) = ArcWindow::of(CoverSpan::Whole).extent(0.0, p, q);
        assert!(lo.is_nan() && hi.is_nan());
    }
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let c = Cover::arc(&frame, (1.0, 1.0), CoverSpan::Whole).unwrap();
    for bad in [
        Point3::new(f64::NAN, 1.0, 0.0),
        Point3::new(0.0, 1.0, f64::NAN),
    ] {
        let (n, f) = c.distance_range(&Site::Point(bad));
        assert!(n.is_nan() && f.is_nan());
    }
}

/// One conic: its carrier at both scalars, and its scale.
fn conic(rng: &mut Rng, kind: usize) -> (Curve3<f64>, Curve3<Interval>, f64, Point3<f64>) {
    let s = rng.log_uniform(1e-6, 1e3);
    let (a, b) = match kind {
        0 => (s, s),
        _ => (s, s * [0.05, 0.3, 0.7, 1.0, 1.4, 5.0][rng.below(6)]),
    };
    let (axis, toward) = (unit(rng), unit(rng));
    let at = Point3::origin() + unit(rng) * (s * rng.range(0.0, 3.0));
    let size = Size::fixture;
    let k = match kind {
        2 => Curve3::Ellipse(Ellipse::anchored(at, axis, toward, size(a), size(b))),
        0 => Curve3::Circle(crate::Circle::new(
            Frame::new(at, axis, axis.cross(toward).normalize()),
            size(a),
        )),
        _ => Curve3::Ellipse(Ellipse::new(
            Frame::new(at, axis, axis.cross(toward).normalize()),
            size(a),
            size(b),
        )),
    };
    let ik = k.fixture_at(geom_core::lift::Stated(iv));
    (k, ik, a.max(b), at)
}

/// Every point of the conic lies in its whole cover's support and
/// distances, at `f64` to rounding and over a box at `Interval`.
#[test]
fn a_whole_conics_readings_hold_its_points() {
    let mut rng = fuzz::start("cover::a_whole_conics_readings_hold_its_points");
    for case in 0..fuzz::scaled(300) {
        let (k, ik, s, at) = conic(&mut rng, case % 3);
        let (c, ic) = (
            k.cover_over(CoverSpan::Whole).unwrap(),
            ik.cover_over(CoverSpan::Whole).unwrap(),
        );
        let q = at + unit(&mut rng) * (s * rng.range(0.0, 4.0));
        let w = s * [0.0, 1e-9, 1e-4][rng.below(3)];
        let boxed = |x: f64| Interval::from_bounds(x - w, x + w);
        let iq = Point3::new(boxed(q.x), boxed(q.y), boxed(q.z));
        let e = unit(&mut rng);
        let line = crate::Line {
            origin: q,
            dir: geom_core::UnitVec3::squared(e),
        };
        let (n, f) = c.distance_range(&Site::Point(q));
        let (ln, lf) = c.distance_range(&Site::Line(line));
        let (inn, iff) = ic.distance_range(&Site::Point(iq));
        let (h, ih) = (c.support(e), ic.support(ivec(e)));
        let (bc, br) = c.ball();
        for j in 0..64 {
            let p = k.eval(TAU * f64::from(j) / 64.0 + 0.013);
            let d = p.distance(q);
            let along = (p - q).dot(e);
            let dl = ((p - q) - e * along).norm();
            let slack = 64.0 * f64::EPSILON * (s + at.distance(Point3::origin()) + d);
            assert!(
                n <= d + slack && d <= f + slack,
                "#{case} point: {n} {d} {f} slack {slack:e}"
            );
            assert!(
                ln <= dl + slack && dl <= lf + slack,
                "#{case} line: {ln} {dl} {lf}"
            );
            assert!(
                (p - Point3::origin()).dot(e) <= h + slack,
                "#{case} support"
            );
            assert!(
                (p - Point3::origin()).dot(e) <= ih.hi() + slack,
                "#{case} isupport"
            );
            assert!(p.distance(bc) <= br + slack, "#{case} ball");
            assert!(
                inn.lo() <= d + slack && d <= iff.hi() + slack,
                "#{case} box"
            );
        }
    }
}

/// A torus patch, each angle whole or a window, holds its points.
#[test]
fn a_whole_patch_holds_its_points() {
    let mut rng = fuzz::start("cover::a_whole_patch_holds_its_points");
    for case in 0..fuzz::scaled(300) {
        let s = rng.log_uniform(1e-6, 1e3);
        let (big, r) = (s * [0.0, 0.4, 1.0, 3.0][case % 4], s);
        let (axis, toward) = (unit(&mut rng), unit(&mut rng));
        let frame = Frame::new(
            Point3::origin() + unit(&mut rng) * s,
            axis,
            axis.cross(toward).normalize(),
        );
        let (u0, v0) = (rng.range(-7.0, 7.0), rng.range(-7.0, 7.0));
        let (du, dv) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
        let which = rng.below(4);
        let u: CoverSpan<f64> = if which & 1 == 0 {
            CoverSpan::Whole
        } else {
            ParamWindow::new(u0, u0 + du).into()
        };
        let v: CoverSpan<f64> = if which & 2 == 0 {
            CoverSpan::Whole
        } else {
            ParamWindow::new(v0, v0 + dv).into()
        };
        let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let c = Cover::patch(&frame, (big, sign * r), u, v).unwrap();
        let e = unit(&mut rng);
        let (h, q) = (c.support(e), frame.origin() + unit(&mut rng) * (3.0 * s));
        let (n, f) = c.distance_range(&Site::Point(q));
        for _ in 0..64 {
            let (a, b) = (
                if which & 1 == 0 {
                    rng.range(0.0, TAU)
                } else {
                    u0 + du * rng.unit()
                },
                if which & 2 == 0 {
                    rng.range(0.0, TAU)
                } else {
                    v0 + dv * rng.unit()
                },
            );
            let rho = frame.u_ref() * a.cos() + frame.v_ref() * a.sin();
            let p = frame.origin() + rho * (big + sign * r * b.cos()) + axis * (sign * r * b.sin());
            let slack = 1e-14 * (big + s);
            assert!(
                (p - Point3::origin()).dot(e) <= h + slack,
                "#{case} {which} support"
            );
            let d = p.distance(q);
            assert!(
                n <= d + slack && d <= f + slack,
                "#{case} {which}: {n} {d} {f}"
            );
        }
    }
}
