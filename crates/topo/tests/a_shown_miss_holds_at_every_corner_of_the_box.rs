//! **`trace::plane_misses` against planes built to meet a carrier** at a
//! point `X` of the session box, so a shown miss is a wrong answer
//! whatever the reading.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};
use test_utils::fuzz::Rng;
use topo::boolean::trace::plane_misses;

const E: f64 = geom_core::tolerance::SESSION_BOX_EXTENT;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn misses_at<T: Decide>(s: &Surface<f64>, p: Point3<f64>, m: Vec3<f64>) -> bool {
    let l = T::from_f64;
    plane_misses(
        &s.fixture_at(geom_core::lift::Stated(l)),
        Point3::new(l(p.x), l(p.y), l(p.z)),
        Vec3::new(l(m.x), l(m.y), l(m.z)),
        band(),
    )
    .expect("a closed-form carrier is read")
}

fn between(rng: &mut Rng, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * rng.unit()
}

fn unit(rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            between(rng, -1.0, 1.0),
            between(rng, -1.0, 1.0),
            between(rng, -1.0, 1.0),
        );
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}

/// A corner of the box, a point of a face or edge of it, or any in it.
fn in_box(rng: &mut Rng) -> Point3<f64> {
    let corner = rng.unit() < 0.5;
    let mut c = || {
        let x = between(rng, -E, E);
        if corner { E.copysign(x) } else { x }
    };
    Point3::new(c(), c(), c())
}

/// A unit vector square to `v`.
fn square_to(rng: &mut Rng, v: Vec3<f64>) -> Vec3<f64> {
    let u = unit(rng);
    let w = u - v * (u.dot(v) / v.dot(v));
    if w.norm() < 1e-2 {
        return square_to(rng, v);
    }
    // Twice, so what is left along `v` is rounding's own.
    let w = w.normalize();
    (w - v * (w.dot(v) / v.dot(v))).normalize()
}

/// **No plane through a carrier's point of the box is shown to miss it**:
/// the sketch's point in the box, at a corner of it or as far out as the run admits a point, its
/// carrier's point `X` in the box, the lean from 1e-14 to square, the
/// carrier's origin slid far along it, the normal turned round.
///
/// *Breaks if* the box's far distance is read a tenth short, at `√2` of
/// its half side, or with half the sketch's point's own distance.
#[test]
fn a_plane_through_a_carriers_point_of_the_box_is_not_shown_to_miss_it() {
    let mut rng = test_utils::fuzz::start("plane_misses at the box's corners");
    let far = geom_core::tolerance::stored_extent_bound(band().zero(), band().k());
    // The sketch's point as far out as the run admits a stored point.
    let out = (far / E).clamp(1.0 + 1e-9, 1e3);
    let (mut wrong, mut tight) = (0_u32, 0_u32);
    for i in 0..test_utils::fuzz::scaled(4_000) {
        let x = in_box(&mut rng);
        let p = match i % 4 {
            0 => Point3::origin() - (x - Point3::origin()),
            1 => Point3::origin() - (x - Point3::origin()) * rng.log_uniform(1.0, out),
            _ => in_box(&mut rng),
        };
        let d = x - p;
        if d.norm() < 1e-3 {
            continue;
        }
        let along = d.normalize();
        // The sketch's plane holds `p` and `x`.
        let m = square_to(&mut rng, d);
        let lean = rng.log_uniform(1e-14, 1.5);
        let (s, c) = lean.sin_cos();
        let toward = if i % 3 == 0 {
            along
        } else {
            square_to(&mut rng, m)
        };
        let slid = between(&mut rng, -1.0, 1.0) * (far / 4.0).min(1e5);
        // A plane carrier through `x`, leant `lean` from the sketch's.
        let n = (m * c + toward * s).normalize();
        let v = n.cross(m.cross(toward).normalize()).normalize();
        let plane = Surface::Plane {
            frame: geom::Frame::new(x + v * slid, n, v),
        };
        // A cylinder through `x`, its axis leant `lean` off the plane, its
        // wall toward the sketch's plane at `x` or anywhere about it.
        let axis = (toward * c + m * s).normalize();
        let r = if i % 5 == 0 {
            far / 2.5
        } else {
            rng.log_uniform(1e-3, (far / 4.0).min(1e5))
        };
        let out = if i % 2 == 0 {
            (m - axis * m.dot(axis)).normalize()
        } else {
            square_to(&mut rng, axis)
        };
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(x - out * r + axis * slid, axis, out),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        for (what, s) in [("plane", &plane), ("cylinder", &cylinder)] {
            for m in [m, m * -1.0] {
                let (at_f64, at_box) = (misses_at::<f64>(s, p, m), misses_at::<Interval>(s, p, m));
                if at_f64 || at_box {
                    wrong += 1;
                    println!(
                        "WRONG {what} f64 {at_f64} box {at_box}: lean {lean:e} r {r:e} slid {slid:e} \
                         |p| {:e} X {x:?} p {p:?}",
                        (p - Point3::origin()).norm()
                    );
                }
                tight += 1;
            }
        }
    }
    println!("read {tight}");
    assert_eq!(wrong, 0, "shown misses of a carrier met in the box");
}
