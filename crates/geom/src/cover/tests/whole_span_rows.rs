//! **A whole conic's support** ([`CoverSpan::Whole`]): never below its
//! centre's over a box of directions, holding every member's, and past
//! none by more than its own rounding at `f64`.

use core::f64::consts::{PI, TAU};

use geom_core::{Bounds, Interval, Point3, Vec3};
use test_utils::fuzz;

use super::super::{Cover, CoverSpan, ParamWindow, Site};
use super::{ipt, iv, ivec, unit};
use crate::curves::boxes::ArcWindow;
use crate::{Curve3, Frame};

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
/// - The `f64` support of a member is within `4` ulps of the conic's
///   scale of that member's enclosure: `1e-15·scale`, against the
///   `12·ε` a reader pads each side by, `1.2e-11` at the smallest ε.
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
                let slack = 4.0 * f64::EPSILON * scale;
                assert!(
                    at_f64 >= exact.hi() - slack && at_f64 <= exact.lo() + slack,
                    "#{case} tilt {tilt:e}: f64 reads {at_f64}, the member {exact:?}; {}",
                    fuzz::replay()
                );
                // Every point of the conic is at most the box's support.
                let t = rng.range(0.0, TAU);
                let p = c + u_ref * (a * t.cos()) + v_ref * (b * t.sin());
                let height = (p - Point3::origin()).dot(m);
                assert!(
                    height <= over.hi() + slack,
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
    assert_eq!(ArcWindow::whole().extent(0.0, 3.0, 4.0), (-5.0, 5.0));
}
