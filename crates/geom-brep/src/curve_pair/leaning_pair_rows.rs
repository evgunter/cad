//! **Two conics whose planes lean apart, one of them small, meet as often as
//! they cross, whichever comes first** (`pose`'s `coplanar_circles` and
//! `coplanar_ellipses`). A small conic whose lean keeps it within the band of
//! a large one's plane is read with it in one plane. The large one is not in
//! the small one's plane: over the metre between their centres the lean comes
//! to thousands of the band.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to!["crates/geom-brep/src/curve_pair/pose.rs"];

use core::f64::consts::TAU;

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz;

use super::{Span, meet};

const Z: f64 = 1e-9;
const E: f64 = 1e-8;

/// A conic of semi-axes `half` about `at`, its axis leaning by `lean` toward
/// the azimuth `to`, its angle from the way it leans.
struct Conic {
    at: [f64; 2],
    half: (f64, f64),
    lean: f64,
    to: f64,
}

impl Conic {
    fn axes(&self) -> [Vec3<f64>; 2] {
        let out = Vec3::new(self.to.cos(), self.to.sin(), 0.0);
        let up = Vec3::new(0.0, 0.0, 1.0);
        let (s, c) = self.lean.sin_cos();
        [out * s + up * c, out * c - up * s]
    }

    fn curve<T: Real>(&self) -> Curve3<T> {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let [axis, x] = self.axes().map(v);
        let at = Point3::new(k(self.at[0]), k(self.at[1]), k(0.0));
        let frame = Frame::new(at, axis, x);
        let (a, b) = self.half;
        if a == b {
            Curve3::Circle(Circle::new(frame, Size::fixture(k(a))))
        } else {
            Curve3::Ellipse(Ellipse::new(
                frame,
                Size::fixture(k(a)),
                Size::fixture(k(b)),
            ))
        }
    }
}

/// What each order of the two closed conics lists, the large one first and
/// then the small, `None` where it refuses.
fn counts<T: StoresFoot>(large: &Conic, small: &Conic) -> [Option<usize>; 2] {
    let (a, b) = (large.curve::<T>(), small.curve::<T>());
    let whole = (T::zero(), T::from_f64(TAU));
    let (a, b) = (Span::new(&a, whole), Span::new(&b, whole));
    let band = Band::new(Z, E).unwrap();
    [(&a, &b), (&b, &a)].map(|(a, b)| meet(a, b, band).ok().map(|m| m.points.len()))
}

/// The unit circle about the origin in `z = 0`.
const UNIT: Conic = Conic {
    at: [0.0, 0.0],
    half: (1.0, 1.0),
    lean: 0.0,
    to: 0.0,
};

/// **A small closed circle that crosses a large one twice is read so in either
/// order**, at `f64` and at `Interval`: `5 µm` of radius on the rim of `1 m`,
/// leaning toward its centre or away by up to `0.18 mrad`, so within `0.9 ε` of
/// its plane. Red where the centres' offset along the first circle's axis is
/// left out of their distance: that shortens the metre by up to `16 ε`, and the
/// small one first reads no meeting.
#[test]
fn a_small_leaning_circles_two_crossings_are_said_in_either_order() {
    for lean in [0.0, 5e-5, 1e-4, 1.8e-4, -1.8e-4] {
        let small = Conic {
            at: [1.0, 0.0],
            half: (5e-6, 5e-6),
            lean,
            to: 0.0,
        };
        assert_eq!(counts::<f64>(&UNIT, &small), [Some(2); 2], "{lean}");
        assert_eq!(counts::<Interval>(&UNIT, &small), [Some(2); 2], "{lean}");
    }
}

/// How often the small conic crosses the large one's rim, `large` lying in
/// `z = 0`: two where the small one passes `1.5 E` to both sides of it, none
/// where it stays that far to one side, on a turn of points. A pair between is
/// not judged.
fn crossings(large: &Conic, small: &Conic) -> Option<usize> {
    const N: u32 = 720;
    let [axis, x] = small.axes();
    let y = axis.cross(x);
    let at = Point3::new(small.at[0], small.at[1], 0.0);
    let off = |i: u32| {
        let t = f64::from(i) * TAU / f64::from(N);
        let q = at + x * (small.half.0 * t.cos()) + y * (small.half.1 * t.sin());
        // The level over its slope: the distance to first order, its sign the
        // side.
        let (a, b) = large.half;
        let (x, y) = (q.x / a, q.y / b);
        0.5 * (x.hypot(y) - 1.0) * (x.hypot(y) + 1.0) / (x / a).hypot(y / b)
    };
    let far: Vec<_> = (0..=N).map(off).collect();
    let most = far.iter().fold(f64::MIN, |m, &x| m.max(x));
    let least = far.iter().fold(f64::MAX, |m, &x| m.min(x));
    if most > 1.5 * E && least < -1.5 * E {
        Some(2)
    } else if least > 1.5 * E || most < -1.5 * E {
        Some(0)
    } else {
        None
    }
}

/// **A search over leaning pairs of unequal sizes**, each a circle or an
/// ellipse, closed, the small one about a point near the large one's rim and
/// leaning as far as the band lets it be read in one plane, toward any side. No
/// order answers with fewer meetings than there are.
#[test]
fn no_order_answers_with_fewer_meetings_than_a_leaning_pair_has() {
    let mut rng = fuzz::start("no_order_answers_with_fewer_meetings_than_a_leaning_pair_has");
    let (mut judged, mut read) = (0, 0);
    for draw in 0..fuzz::scaled(400) {
        let r = 10f64.powf(rng.range(-1.0, 1.0));
        let q = 10f64.powf(rng.range(-6.5, -1.0)) * r;
        let mut half = |a: f64| match rng.below(2) {
            0 => (a, a),
            _ => (a, a * rng.range(0.3, 0.99)),
        };
        let (large, half) = (half(r), half(q));
        let small = Conic {
            at: [r + rng.range(-1.2, 1.2) * q, 0.0],
            half,
            lean: (rng.range(-0.95, 0.95) * Z / q).clamp(-0.1, 0.1),
            to: rng.range(0.0, TAU),
        };
        let large = Conic {
            half: large,
            ..UNIT
        };
        let Some(truth) = crossings(&large, &small) else {
            continue;
        };
        judged += 1;
        for (got, first) in counts::<f64>(&large, &small).iter().zip(["large", "small"]) {
            read += usize::from(got.is_some());
            assert!(
                got.is_none_or(|n| n >= truth),
                "draw {draw}: the {first} first reads {got:?} of {truth}: {:?} at {:?} half {half:?} lean {:e} to {}; {}",
                large.half,
                small.at,
                small.lean,
                small.to,
                fuzz::replay()
            );
        }
    }
    println!("{read} answers over {judged} pairs");
}
