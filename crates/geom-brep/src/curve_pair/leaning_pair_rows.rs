//! **Two conics whose planes lean apart, one of them small, meet as often as
//! they cross, whichever comes first** (`pose`'s `coplanar_circles` and
//! `coplanar_ellipses`). A small conic whose lean keeps it within the band of
//! a large one's plane is read with it in one plane. The large one is not in
//! the small one's plane: laid there, the metre between their centres is short by
//! up to `16 ε`.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to!["crates/geom-brep/src/curve_pair/pose.rs"];

use core::f64::consts::TAU;

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Dual, Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, SymRules, Vec3,
};
use test_utils::fuzz;

use super::{Hit, Span, meet};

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

/// **The extremes count the offset as the roots do**: a circle of radius
/// `0.17 µm` on the rim of one of `0.16 m`, leaning `4.9 mrad`, a draw of the
/// search below. Red where the offset along the first's axis is in the roots and
/// not in the extremes: the small one first reads no meeting.
#[test]
fn a_leaning_circles_extremes_count_the_offset_too() {
    let r = 0.159_162_683_781_498_25;
    let q = 1.662_589_982_149_301_6e-7;
    let large = Conic {
        half: (r, r),
        ..UNIT
    };
    let small = Conic {
        at: [0.159_162_664_026_237_5, 0.0],
        half: (q, q),
        lean: -4.947_012_661_586_978_5e-3,
        to: 0.917_093_737_144_046,
    };
    assert_eq!(counts::<f64>(&large, &small), [Some(2); 2]);
}

/// Two circles in the plane, each through the other's centre: of radius
/// `0.5 + p[0]` about the origin, its axis leaning by `lean` toward `+x`, and of
/// `0.5 + p[1]` about `(0.5 + p[2], p[3])`. In both orders, each meeting's place
/// and its angle on the first.
fn through_centres<T: StoresFoot>(p: [T; 4], lean: f64) -> [Vec<[T; 3]>; 2] {
    let k = T::from_f64;
    let circle = |x: T, y: T, r: T, lean: f64| {
        let (s, c) = (k(lean.sin()), k(lean.cos()));
        let axis = Vec3::new(s, k(0.0), c);
        let frame = Frame::new(
            Point3::new(x, y, k(0.0)),
            axis,
            Vec3::new(c, k(0.0), k(0.0) - s),
        );
        Curve3::Circle(Circle::new(frame, Size::fixture(r)))
    };
    let half = k(0.5);
    let a = circle(k(0.0), k(0.0), half + p[0], lean);
    let b = circle(half + p[2], p[3], half + p[1], 0.0);
    let whole = (T::zero(), k(TAU));
    let (a, b) = (Span::new(&a, whole), Span::new(&b, whole));
    [(&a, &b), (&b, &a)].map(|(a, b)| {
        let met = meet(a, b, Band::new(Z, E).unwrap()).unwrap();
        let read = met.points.iter().map(|m| {
            let Hit::On { t, .. } = m.on_a else {
                panic!("a closed circle has no end: {m:?}")
            };
            [m.point.x, m.point.y, t]
        });
        read.collect()
    })
}

/// **Two circles through each other's centres move as they do at `f64`**: the
/// first's least distance from the second's centre is zero there, where a root
/// has no derivative. Each meeting's tangent against a difference quotient, by
/// each radius and either way of the centre, in one plane and leaning. Red where
/// the roots are taken through that root and a meeting's tangent through them;
/// today it is read from the equations that the meeting solves, whatever the
/// roots carry (`super::tangent`).
#[test]
fn circles_through_each_others_centres_carry_their_tangents() {
    let h = 1e-6;
    for lean in [0.0, 1.5e-9] {
        for by in 0..4 {
            let at = |x: f64| {
                let mut p = [0.0; 4];
                p[by] = x;
                through_centres(p, lean)
            };
            let mut p = [0.0; 4].map(Dual::<f64>::from_f64);
            p[by] = Dual::variable(0.0);
            let (read, less, more) = (through_centres(p, lean), at(-h), at(h));
            for ((read, less), more) in read.iter().zip(&less).zip(&more) {
                assert_eq!((read.len(), less.len(), more.len()), (2, 2, 2));
                for ((read, less), more) in read.iter().zip(less).zip(more) {
                    for i in 0..3 {
                        let quotient = (more[i] - less[i]) / (2.0 * h);
                        let off = (read[i].deriv - quotient).abs();
                        assert!(off < 1e-4, "by {by}, {i}: {read:?} against {quotient}");
                    }
                }
            }
        }
    }
}

/// **And over a narrow box** of the first's radius they meet twice, in both
/// orders.
#[test]
fn circles_through_each_others_centres_meet_twice_over_a_box() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for h in [1e-13, 1e-11, 3e-10] {
        let ((), _) = with_session_rules(budget, SymRules::shipped(), || {
            let r = Interval::from_bounds(-h, h);
            let r = Sym::param_over(ParamSymbol::new(1), r, -h, h);
            let o = Sym::<Interval>::zero();
            for met in through_centres([r, o, o, o], 0.0) {
                assert_eq!(met.len(), 2, "± {h:e}");
            }
        });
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
/// ellipse, closed, the small one about a point near the large one's rim,
/// anywhere round it, and leaning as far as the band lets it be read in one plane, toward any side. No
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
        // Off the large one's rim along its normal, anywhere round it.
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let slope = (cos / large.0).hypot(sin / large.1);
        let off = rng.range(-1.2, 1.2) * q / slope;
        let small = Conic {
            at: [
                cos * (large.0 + off / large.0),
                sin * (large.1 + off / large.1),
            ],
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
