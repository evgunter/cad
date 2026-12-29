//! **A point reads its foot on an axis to its own digits**
//! ([`Real::axis_foot`]). The point `at + by`'s offset from the line
//! through `o` along `k`, and its standing off the cylinder of radius `r`
//! about it, are read from exact expansions wherever every input is
//! within `2^±100`, so an axis origin far along the axis, a `k` that is
//! not unit and a point standing within its rounding of the cylinder
//! each read to their own digits. The references here are exact: every
//! `f64` is an integer times `2^-1074`, so the offset is a ratio of
//! integers, compared to the bit with `num-bigint`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::real::plain_axis_foot;
use geom_core::test_support::RawEnds as _;
use geom_core::{AxisFoot, Dual, Interval, Real, Sym};
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

/// One axis-foot question: `at`, `by`, `o`, `k`, `r`.
type Question = ([f64; 3], [f64; 3], [f64; 3], [f64; 3], f64);

/// `x` as the integer `X` with `x = X · 2^-1074`.
pub(crate) fn big(x: f64) -> BigInt {
    if x == 0.0 {
        return BigInt::zero();
    }
    let bits = x.to_bits();
    let exp = i32::try_from((bits >> 52) & 0x7ff).unwrap();
    let frac = bits & ((1 << 52) - 1);
    let (m, e) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp - 1075)
    };
    let n = BigInt::from(m) << usize::try_from(e + 1074).unwrap();
    if bits >> 63 == 1 { -n } else { n }
}

/// `x · 2^k`, by steps that stay normal for the values here.
fn ldexp(mut x: f64, mut k: i64) -> f64 {
    while k > 500 {
        x *= 2f64.powi(500);
        k -= 500;
    }
    while k < -500 {
        x *= 2f64.powi(-500);
        k += 500;
    }
    x * 2f64.powi(i32::try_from(k).unwrap())
}

/// `n / d · 2^shift` to within an ulp (`d > 0`).
pub(crate) fn ratio(n: &BigInt, d: &BigInt, shift: i64) -> f64 {
    if n.is_zero() {
        return 0.0;
    }
    let s = 80 + i64::try_from(d.bits()).unwrap() - i64::try_from(n.bits()).unwrap();
    let q: BigInt = if s >= 0 {
        (n << usize::try_from(s).unwrap()) / d
    } else {
        n / (d << usize::try_from(-s).unwrap())
    };
    ldexp(q.to_f64().unwrap(), shift - s)
}

/// The exact foot: `radial_i = N_i / D · 2^-1074`, and `ρ² = ΣN_i² / D²
/// · 2^-2148`, with `D = |k|²` and `N_i = D·w_i − (w·k)·k_i`, all in
/// units of `2^-1074`.
struct Exact {
    n: [BigInt; 3],
    d: BigInt,
    r: BigInt,
}

impl Exact {
    fn of((at, by, o, k, r): Question) -> Self {
        let w: [BigInt; 3] = core::array::from_fn(|i| big(at[i]) - big(o[i]) + big(by[i]));
        let k: [BigInt; 3] = k.map(big);
        let d: BigInt = k.iter().map(|x| x * x).sum();
        let along: BigInt = (0..3).map(|i| &w[i] * &k[i]).sum();
        let n = core::array::from_fn(|i| &d * &w[i] - &along * &k[i]);
        Self { n, d, r: big(r) }
    }

    fn rho2_num(&self) -> BigInt {
        self.n.iter().map(|x| x * x).sum()
    }

    /// The foot rounded: its radial offset, and its standing
    /// `(ρ² − r²)/(ρ + r)` with the numerator exact.
    fn rounded(&self) -> ([f64; 3], f64) {
        let radial = core::array::from_fn(|i| ratio(&self.n[i], &self.d, -1074));
        let d2 = &self.d * &self.d;
        let rho = ratio(&self.rho2_num(), &d2, -2148).sqrt();
        let r = ratio(&self.r, &BigInt::from(1), -1074);
        let stand = ratio(&(self.rho2_num() - &self.r * &self.r * &d2), &d2, -2148);
        (radial, stand / (rho + r))
    }

    /// Whether `[lo, hi]` holds the `i`th radial component.
    fn holds_radial(&self, i: usize, lo: f64, hi: f64) -> bool {
        big(lo) * &self.d <= self.n[i] && self.n[i] <= big(hi) * &self.d
    }

    /// Whether `[lo, hi]` holds the standing `ρ − r`: `lo + r ≤ ρ ≤ hi + r`,
    /// squared where both sides are non-negative.
    fn holds_offset(&self, lo: f64, hi: f64) -> bool {
        let d2 = &self.d * &self.d;
        let (l, h) = (big(lo) + &self.r, big(hi) + &self.r);
        let below = !l.is_positive() || &l * &l * &d2 <= self.rho2_num();
        let above = !h.is_negative() && self.rho2_num() <= &h * &h * &d2;
        below && above
    }
}

/// The questions: an axis origin `1e8` along a `k` that is not unit,
/// with the point near the world origin; the same point standing within
/// its rounding of the cylinder (`r` its own `ρ` rounded); an axis origin
/// `2e5` along a tilted axis and a point a micrometre off the wall; and
/// a point on the axis.
fn questions() -> Vec<Question> {
    let k = [1.0, 2.0, 3.0];
    let o = [1e8 + 0.3, 2e8 - 0.1, 3e8 + 0.7];
    let (at, by) = ([0.4, 10.2, -3.1], [1e-3, -2e-3, 5e-4]);
    let snug = Exact::of((at, by, o, k, 1.0)).rounded();
    let rho = (snug.0.iter().map(|x| x * x).sum::<f64>()).sqrt();
    let tilt = [0.6, 0.0, 0.8];
    let far = [2e5 * 0.6 + 1.25, -7.5, 2e5 * 0.8 - 0.5];
    vec![
        (at, by, o, k, 1.0),
        (at, by, o, k, rho),
        ([2.0, 3.0, -1.0], [0.0; 3], far, tilt, 6.0),
        ([2.0, 3.0, -1.0], [1e-6, 0.0, 0.0], far, tilt, 6.0),
        ([0.6, 0.0, 0.8], [0.0; 3], [0.0; 3], tilt, 2.0),
    ]
}

fn call<T: Real>((at, by, o, k, r): Question, lift: impl Fn(f64) -> T) -> AxisFoot<T> {
    let l = |v: [f64; 3]| v.map(&lift);
    T::axis_foot(l(at), l(by), l(o), l(k), lift(r))
}

/// **At `f64` the foot reads to its own digits**: each radial component
/// within four ulps of the offset's length, and the standing within
/// eight ulps of itself, where the plain formulas lose the axis origin's
/// distance.
#[test]
fn an_f64_foot_reads_to_its_own_digits() {
    for q in questions() {
        let exact = Exact::of(q);
        let (radial, offset) = exact.rounded();
        let got = call::<f64>(q, |x| x);
        let rho = radial.iter().map(|x| x * x).sum::<f64>().sqrt();
        for (i, (g, x)) in got.radial.iter().zip(radial).enumerate() {
            assert!(
                (g - x).abs() <= 4.0 * f64::EPSILON * rho,
                "{q:?}: radial {i} {g:e} against {x:e}"
            );
        }
        assert!(
            (got.offset - offset).abs() <= 8.0 * f64::EPSILON * offset.abs(),
            "{q:?}: offset {:e} against {offset:e}",
            got.offset
        );
    }
    // The first question's plain reading misses: its point stands `1e8`
    // from the axis origin, so `w` rounds at that magnitude.
    let q = questions()[1];
    let (_, offset) = Exact::of(q).rounded();
    let (at, by, o, k, r) = q;
    let plain = plain_axis_foot(at, by, o, k, r);
    assert!(
        (plain.offset - offset).abs() > 1e6 * f64::EPSILON * offset.abs(),
        "the snug question must be one the plain formulas miss: {:e} against {offset:e}",
        plain.offset
    );
}

/// `x`'s neighbour `n` steps up or down.
fn stepped(x: f64, n: i32) -> f64 {
    (0..n.abs()).fold(x, |x, _| if n > 0 { x.next_up() } else { x.next_down() })
}

/// **A box about the inputs holds the foot of every corner**: each input
/// widened by an ulp either way, by `1e-9` of itself, or by `1e-3`, alone
/// or with the others, the enclosure holds the exact foot of the box's
/// corners. Red with either derivative term of `Interval`'s foot dropped,
/// or with the axis's lever read a half (run by hand).
#[test]
fn an_interval_foot_holds_the_foot_of_every_corner() {
    for (n, q) in questions().into_iter().enumerate() {
        let (at, by, o, k, r) = q;
        let stated: Vec<f64> = [at, by, o, k].concat().into_iter().chain([r]).collect();
        let ends = |x: f64, how: usize| match how {
            0 => (stepped(x, -1), stepped(x, 1)),
            1 => (x - 1e-9 * x.abs(), x + 1e-9 * x.abs()),
            _ => (x - 1e-3 * (1.0 + x.abs()), x + 1e-3 * (1.0 + x.abs())),
        };
        // The inputs widened together, then each vector alone.
        for how in 0..3 {
            for wide in [0..13, 0..3, 3..6, 6..9, 9..12] {
                let boxes: Vec<(f64, f64)> = stated
                    .iter()
                    .enumerate()
                    .map(|(i, &x)| {
                        if wide.contains(&i) {
                            ends(x, how)
                        } else {
                            (x, x)
                        }
                    })
                    .collect();
                let v = |i: usize| {
                    core::array::from_fn(|j| Interval::from_bounds(boxes[i + j].0, boxes[i + j].1))
                };
                let foot = Interval::axis_foot(
                    v(0),
                    v(3),
                    v(6),
                    v(9),
                    Interval::from_bounds(boxes[12].0, boxes[12].1),
                );
                // Every hundred-and-first of the corners, so each input's two
                // ends meet each other's.
                for corner in (0..1usize << 13).step_by(101) {
                    let c = |i: usize| {
                        if corner >> i & 1 == 1 {
                            boxes[i].1
                        } else {
                            boxes[i].0
                        }
                    };
                    let p = |i: usize| [c(i), c(i + 1), c(i + 2)];
                    let exact = Exact::of((p(0), p(3), p(6), p(9), c(12)));
                    for (i, x) in foot.radial.iter().enumerate() {
                        assert!(
                            exact.holds_radial(i, x.lo(), x.hi()),
                            "question {n}, widened {how} over {wide:?}, corner {corner}: radial {i}"
                        );
                    }
                    assert!(
                        exact.holds_offset(foot.offset.lo(), foot.offset.hi()),
                        "question {n}, widened {how} over {wide:?}, corner {corner}: offset"
                    );
                }
            }
        }
    }
}

/// **A box nearer zero than `2^-100` holds its foot too**, where the
/// expansions keep no middle of it: boxes wholly inside `(0, 2^-100)`,
/// each input in turn, beside others of their own size, sampled at their
/// ends and inside. A middle taken at zero, which such a box does not
/// hold, reads the direction off the axis from outside the box: one of
/// these offsets is then certified clear of the exact one, and another's
/// two readings are disjoint.
#[test]
fn an_interval_foot_holds_a_box_nearer_zero_than_the_expansions_reach() {
    let a = 2f64.powi(-99);
    let one = [1.0, 0.0, 0.0];
    let check = |at: [(f64, f64); 3], by, o, k, r: (f64, f64)| {
        let point = |v: [f64; 3]| v.map(|x| (x, x));
        let boxes = [at, point(by), point(o), point(k)];
        let read = |v: [(f64, f64); 3]| v.map(|(lo, hi)| Interval::from_bounds(lo, hi));
        let [ia, ib, io, ik] = boxes.map(read);
        let foot = Interval::axis_foot(ia, ib, io, ik, Interval::from_bounds(r.0, r.1));
        for step in 0..=4 {
            let t = f64::from(step) / 4.0;
            let along = |(lo, hi): (f64, f64)| (lo + t * (hi - lo)).clamp(lo, hi);
            let exact = Exact::of((at.map(along), by, o, k, along(r)));
            for (i, x) in foot.radial.iter().enumerate() {
                assert!(
                    exact.holds_radial(i, x.lo(), x.hi()),
                    "{at:?}, {k:?}, r {r:?}, {t} across: radial {i}"
                );
            }
            assert!(
                exact.holds_offset(foot.offset.lo(), foot.offset.hi()),
                "{at:?}, {k:?}, r {r:?}, {t} across: offset"
            );
        }
    };
    let aside = |y| [(1.0, 1.0), y, (0.0, 0.0)];
    let by = [a, 0.0, 0.0];
    check(
        aside((4.0e-32, 5.5e-32)),
        by,
        one,
        [0.0, 0.0, 2.0],
        (0.0, 0.0),
    );
    check(aside((1.0e-31, 1.25e-31)), by, one, [0.0, 0.0, 1.0], (a, a));
    for lo in [1e-32, 3e-32, 1e-31, 3e-31] {
        for part in [0.01, 0.2, 0.9] {
            let small = (lo, lo * (1.0 + part));
            for r in [(0.0, 0.0), (a, a), small] {
                check(aside(small), by, one, [0.0, 0.0, 1.0], r);
                check(aside(small), by, one, [1.0, 2.0, 3.0], r);
                check([small; 3], [0.0; 3], [0.0; 3], [1.0, 2.0, 3.0], r);
            }
        }
    }
}

/// **An enclosure's foot is as wide as its inputs, and charges the axis
/// origin's distance for the axis's direction alone.** An axis along
/// `(1, 2, 3)` whose origin stands 1 km down it, each component of its
/// direction known to an ulp either way as a lifted frame's is, read at
/// stated points: the foot is within that ulp times the kilometre of the
/// exact one, where the plain formulas are over five times as wide. The
/// point widened by `1e-9` adds its own width and nothing of the
/// kilometre's.
#[test]
fn an_interval_foot_charges_the_origins_distance_to_the_direction_alone() {
    let n = 14f64.sqrt();
    let k = [1.0 / n, 2.0 / n, 3.0 / n];
    let far = 1000.0;
    let o = [0.5 - far * k[0], 0.1 - far * k[1], -0.2 - far * k[2]];
    let at = [0.6, 0.05, 0.3];
    let r = 0.25;
    let at_pt = |v: [f64; 3]| v.map(Interval::from_f64);
    let direction = k.map(|x| Interval::from_bounds(x.next_down(), x.next_up()));
    let zero = [Interval::from_f64(0.0); 3];
    let width = |x: Interval| x.hi() - x.lo();
    let read = |at: [Interval; 3]| {
        let foot = Interval::axis_foot(at, zero, at_pt(o), direction, Interval::from_f64(r));
        let plain = plain_axis_foot(at, zero, at_pt(o), direction, Interval::from_f64(r));
        let widest = |f: &AxisFoot<Interval>| {
            f.radial
                .iter()
                .map(|&x| width(x))
                .fold(width(f.offset), f64::max)
        };
        (widest(&foot), widest(&plain))
    };
    // The direction's widest box, two ulps of a component over a half.
    let lever = 2.0 * f64::EPSILON * far;
    let (foot, plain) = read(at_pt(at));
    assert!(
        foot <= 1.5 * lever,
        "the foot reads {foot:e} wide, the lever {lever:e}"
    );
    assert!(
        plain > 5.0 * foot,
        "the plain foot {plain:e} against {foot:e}"
    );
    // A point on the axis has no direction from it, and reads as narrow.
    let (on, _) = read(at_pt([0.5, 0.1, -0.2]).map(|x| x + Interval::from_bounds(-1e-16, 1e-16)));
    assert!(
        on <= 3.0 * lever,
        "a point on the axis reads its foot {on:e} wide"
    );
    let by = 1e-9;
    let (wide, _) = read(at.map(|x| Interval::from_bounds(x - by, x + by)));
    assert!(
        wide <= 2.0 * by * 3f64.sqrt() + 2.0 * lever,
        "a point {by:e} either way reads its foot {wide:e} wide"
    );
}

/// **An enclosure holds the foot, at stated points and around them**:
/// at stated points it reads the exact expansions enclosed; widened by
/// `1e-12` of each input, it holds the foot of the stated values too.
#[test]
fn an_interval_foot_holds_the_exact_foot() {
    for q in questions() {
        let exact = Exact::of(q);
        for (name, widen) in [("stated", 0.0), ("widened", 1e-12)] {
            let foot = call::<Interval>(q, |x| {
                let pad = widen * (1.0 + x.abs());
                Interval::from_bounds(x - pad, x + pad)
            });
            for i in 0..3 {
                let (lo, hi) = (foot.radial[i].lo(), foot.radial[i].hi());
                assert!(
                    exact.holds_radial(i, lo, hi),
                    "{q:?}, {name}: radial {i} [{lo:e}, {hi:e}]"
                );
            }
            let (lo, hi) = (foot.offset.lo(), foot.offset.hi());
            assert!(
                exact.holds_offset(lo, hi),
                "{q:?}, {name}: offset [{lo:e}, {hi:e}]"
            );
        }
        // At stated points the enclosure is the exact foot's, a few ulps
        // of the standing wide.
        let foot = call::<Interval>(q, Interval::from_f64);
        let (_, offset) = exact.rounded();
        let width = foot.offset.hi() - foot.offset.lo();
        assert!(
            width <= 16.0 * f64::EPSILON * offset.abs(),
            "{q:?}: the stated foot's offset reads {width:e} wide"
        );
    }
}

/// **Past `2^±100` each scalar reads the plain formulas**: an axis
/// origin at `2^101`, or a point displaced by `2^-101`, reads at `f64`
/// and at `Interval` exactly what the plain formulas read.
#[test]
fn past_two_to_the_hundred_the_plain_formulas_read() {
    let tilt = [0.6, 0.0, 0.8];
    for q in [
        (
            [2.0, 3.0, -1.0],
            [0.0; 3],
            [2f64.powi(101), 0.0, 0.0],
            tilt,
            6.0,
        ),
        (
            [2.0, 3.0, -1.0],
            [2f64.powi(-101), 0.0, 0.0],
            [1.0, 2.0, 3.0],
            tilt,
            6.0,
        ),
    ] {
        let (at, by, o, k, r) = q;
        let got = call::<f64>(q, |x| x);
        let plain = plain_axis_foot(at, by, o, k, r);
        assert_eq!(
            (got.radial.map(f64::to_bits), got.offset.to_bits()),
            (plain.radial.map(f64::to_bits), plain.offset.to_bits()),
            "{q:?} at f64"
        );
        let i = |v: [f64; 3]| v.map(Interval::from_f64);
        let got = call::<Interval>(q, Interval::from_f64);
        let plain = plain_axis_foot(i(at), i(by), i(o), i(k), Interval::from_f64(r));
        let ends = |x: Interval| (x.lo().to_bits(), x.hi().to_bits());
        assert_eq!(
            (got.radial.map(ends), ends(got.offset)),
            (plain.radial.map(ends), ends(plain.offset)),
            "{q:?} at Interval"
        );
    }
}

/// **The dual and the symbolic scalar read the `f64` foot's value**:
/// a dual reads its value as `f64` does and its derivative off the
/// plain formulas' chain rule, and a symbolic reading's value is the
/// `f64` one, to the bit.
#[test]
fn the_dual_and_symbolic_feet_agree_with_f64() {
    for q in questions() {
        let want = call::<f64>(q, |x| x);
        let (at, by, o, k, r) = q;
        // Differentiate along the point's first coordinate.
        let c = Dual::<f64>::constant;
        let lift = |v: [f64; 3]| v.map(c);
        let mut at_d = lift(at);
        at_d[0] = Dual::variable(at[0]);
        let got = Dual::<f64>::axis_foot(at_d, lift(by), lift(o), lift(k), c(r));
        let plain = plain_axis_foot(at_d, lift(by), lift(o), lift(k), c(r));
        for i in 0..3 {
            assert_eq!(
                got.radial[i].value.to_bits(),
                want.radial[i].to_bits(),
                "{q:?}: dual radial {i}"
            );
            assert_eq!(
                got.radial[i].deriv.to_bits(),
                plain.radial[i].deriv.to_bits(),
                "{q:?}: dual radial {i}'s derivative"
            );
        }
        assert_eq!(
            got.offset.value.to_bits(),
            want.offset.to_bits(),
            "{q:?}: dual offset"
        );
        assert_eq!(
            got.offset.deriv.to_bits(),
            plain.offset.deriv.to_bits(),
            "{q:?}: dual offset's derivative"
        );
        let sym = call::<Sym<f64>>(q, Sym::from_f64);
        for i in 0..3 {
            assert_eq!(
                sym.radial[i].value().to_bits(),
                want.radial[i].to_bits(),
                "{q:?}: symbolic radial {i}"
            );
        }
        assert_eq!(
            sym.offset.value().to_bits(),
            want.offset.to_bits(),
            "{q:?}: symbolic offset"
        );
    }
}
