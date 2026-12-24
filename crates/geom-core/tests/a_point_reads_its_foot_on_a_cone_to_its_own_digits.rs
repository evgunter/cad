//! **A point reads its foot on a cone to its own digits**
//! ([`Real::cone_foot`]). The point `at + by`'s offset from the axis of
//! the cone at `apex` along `k`, its height from the apex, and its
//! standing off the cone, `ρ·cos α − |h|·sin α`, are read from exact
//! expansions wherever every input is within `2^±100`, with `cos α`
//! carried past an `f64`'s digits. So an apex 200 km off, a `k` that is
//! not unit and a point standing within its rounding of the cone each
//! read to their own digits. The references are exact but for `sin²α`,
//! summed to 400 binary places.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_point_reads_its_foot_on_an_axis_to_its_own_digits::{big, ratio};
use geom_core::real::plain_cone_foot;
use geom_core::test_support::RawEnds;
use geom_core::{ConeFoot, Dual, Interval, Real, Sym};
use num_bigint::BigInt;

/// One cone-foot question: `at`, `by`, `apex`, `k`, `α`.
type Question = ([f64; 3], [f64; 3], [f64; 3], [f64; 3], f64);

/// The binary places `sin²α` is summed to.
const PLACES: usize = 400;

/// `sin²α · 2^PLACES`, within a few units: `sin α` by its series in fixed
/// point.
fn sine_squared(alpha: f64) -> BigInt {
    let a: BigInt = big(alpha) >> (1074 - PLACES);
    let square: BigInt = (&a * &a) >> PLACES;
    let (mut term, mut sum) = (a.clone(), a);
    for k in 1..80_u32 {
        term = -((term * &square) >> PLACES) / (2 * k * (2 * k + 1));
        sum += &term;
    }
    (&sum * &sum) >> PLACES
}

/// The foot in ℝ: `radial_i = N_i/D`, `h = L/√D` and
/// `ρ²cos²α − h²sin²α = (ΣN² − sin²α·(ΣN² + D·L²))/D²`, with `D = |k|²`,
/// `L = w·k` and `N_i = D·w_i − L·k_i`, in units of `2^-1074`.
struct Exact {
    n: [BigInt; 3],
    d: BigInt,
    along: BigInt,
    /// The standing's numerator times `2^PLACES`.
    stand: BigInt,
    alpha: f64,
}

impl Exact {
    fn of((at, by, apex, k, alpha): Question) -> Self {
        let w: [BigInt; 3] = core::array::from_fn(|i| big(at[i]) - big(apex[i]) + big(by[i]));
        let k: [BigInt; 3] = k.map(big);
        let d: BigInt = k.iter().map(|x| x * x).sum();
        let along: BigInt = (0..3).map(|i| &w[i] * &k[i]).sum();
        let n: [BigInt; 3] = core::array::from_fn(|i| &d * &w[i] - &along * &k[i]);
        let across: BigInt = n.iter().map(|x| x * x).sum();
        let both = &across + &d * &along * &along;
        let stand = (across << PLACES) - sine_squared(alpha) * both;
        Self {
            n,
            d,
            along,
            stand,
            alpha,
        }
    }

    /// The foot rounded.
    fn rounded(&self) -> ConeFoot<f64> {
        let radial: [f64; 3] = core::array::from_fn(|i| ratio(&self.n[i], &self.d, -1074));
        let rho = radial.iter().map(|x| x * x).sum::<f64>().sqrt();
        // `L/√D`, as `(L/D)·√D`.
        let height =
            ratio(&self.along, &self.d, 0) * ratio(&self.d, &BigInt::from(1), -2148).sqrt();
        let d2 = (&self.d * &self.d) << PLACES;
        let (s, c) = self.alpha.sin_cos();
        ConeFoot {
            radial,
            height,
            offset: ratio(&self.stand, &d2, -2148) / (rho * c + height.abs() * s),
        }
    }
}

/// The questions: a nearly cylindrical cone's apex 200 km off, along a
/// tilted axis that is not unit, and a point a metre off the axis; the
/// same with `α` nudged until the point stands within its rounding of the
/// cone; a point behind the apex, on the other nappe; a nearly flat cone;
/// a 45° one 12.5 km off; a point on the axis; and cones within `1e-8` of
/// flat and flat to the last bit, at points a kilometre and `2.4e9` from
/// the axis, on the cone but for their rounding and off it.
fn questions() -> Vec<Question> {
    let tilt = [0.6, 0.0, 0.8];
    let far = [-2e5 * 0.6 + 1.25, -7.5, -2e5 * 0.8 - 0.5];
    let (at, by) = ([2.0, -6.0, -1.0], [1e-3, -2e-3, 5e-4]);
    let foot = Exact::of((at, by, far, tilt, 0.1)).rounded();
    let rho = foot.radial.iter().map(|x| x * x).sum::<f64>().sqrt();
    let snug = (rho / foot.height).atan();
    let k = [1.0, 2.0, 3.0];
    let (up, right) = ([0.0, 0.0, 1.0], core::f64::consts::FRAC_PI_2);
    vec![
        (at, by, far, tilt, 5e-6),
        (at, by, far, tilt, snug),
        ([-3e5, -4.0, -4e5], by, far, tilt, 1e-5),
        ([900.0, -400.0, 31.0], by, [0.3, 0.1, -0.2], k, 1.5),
        (
            [1e4, 0.5, 7.5e3],
            by,
            [-1.0, 2.0, 0.25],
            [0.0, 0.0, 1.0],
            core::f64::consts::FRAC_PI_4,
        ),
        ([0.6, 0.0, 0.8], [0.0; 3], [0.0; 3], tilt, 0.5),
        ([600.0, 800.0, 1e-5], by, [0.0; 3], up, right - 1e-8),
        ([600.0, 800.0, 1e-5], [0.0; 3], [0.0; 3], up, right - 1e-8),
        ([600.0, 800.0, 6e-14], [0.0; 3], [0.0; 3], up, right),
        ([1.5e9, 1.9e9, -2e-7], [0.0; 3], [0.25, 0.0, 0.0], up, right),
    ]
}

fn call<T: Real>((at, by, apex, k, alpha): Question, lift: impl Fn(f64) -> T) -> ConeFoot<T> {
    let l = |v: [f64; 3]| v.map(&lift);
    T::cone_foot(l(at), l(by), l(apex), l(k), lift(alpha))
}

/// **At `f64` the foot reads to its own digits**: each radial component
/// within four ulps of the offset's length, the height within four of
/// itself and the standing within eight of itself plus what the carried
/// cosine leaves, `2⁻¹⁰⁰·(ρ + |h|·sin α)`, where the plain formulas lose
/// the apex's distance.
#[test]
fn an_f64_cone_foot_reads_to_its_own_digits() {
    for q in questions() {
        let want = Exact::of(q).rounded();
        let got = call::<f64>(q, |x| x);
        let rho = want.radial.iter().map(|x| x * x).sum::<f64>().sqrt();
        for (i, (g, x)) in got.radial.iter().zip(want.radial).enumerate() {
            assert!(
                (g - x).abs() <= 4.0 * f64::EPSILON * rho,
                "{q:?}: radial {i} {g:e} against {x:e}"
            );
        }
        let carried = 2f64.powi(-100) * (rho + want.height.abs() * q.4.sin());
        for (name, g, x, ulps, past) in [
            ("height", got.height, want.height, 4.0, 0.0),
            ("offset", got.offset, want.offset, 8.0, carried),
        ] {
            assert!(
                (g - x).abs() <= ulps * f64::EPSILON * x.abs() + past,
                "{q:?}: {name} {g:e} against {x:e}"
            );
        }
    }
    let q = questions()[1];
    let want = Exact::of(q).rounded().offset;
    let (at, by, apex, k, alpha) = q;
    let plain = plain_cone_foot(at, by, apex, k, alpha).offset;
    assert!(
        (plain - want).abs() > 0.1 * want.abs(),
        "the snug question must be one the plain formulas miss: {plain:e} against {want:e}"
    );
}

/// Whether `[lo, hi]` holds `num/den` (`den > 0`), in units of `2^-1074`.
fn holds(x: Interval, num: &BigInt, den: &BigInt) -> bool {
    big(x.lo()) * den <= *num && *num <= big(x.hi()) * den
}

/// **An enclosure holds the foot, at stated points and around them**: at
/// stated points the exact expansions enclosed, a few ulps of the
/// standing wide; widened by `1e-12` of each input, the plain enclosure.
#[test]
fn an_interval_cone_foot_holds_the_foot() {
    for q in questions() {
        let exact = Exact::of(q);
        let want = exact.rounded();
        for (name, widen) in [("stated", 0.0), ("widened", 1e-12)] {
            let foot = call::<Interval>(q, |x| {
                let pad = widen * (1.0 + x.abs());
                Interval::from_bounds(x - pad, x + pad)
            });
            for i in 0..3 {
                assert!(
                    holds(foot.radial[i], &exact.n[i], &exact.d),
                    "{q:?}, {name}: radial {i} {:?}",
                    foot.radial[i]
                );
            }
            // The rounded reference stands within a few ulps of the real.
            for (what, x, want) in [
                ("height", foot.height, want.height),
                ("offset", foot.offset, want.offset),
            ] {
                let slack = 8.0 * f64::EPSILON * want.abs();
                assert!(
                    x.lo() <= want + slack && want - slack <= x.hi(),
                    "{q:?}, {name}: {what} {x:?} against {want:e}"
                );
            }
        }
        let offset = call::<Interval>(q, Interval::from_f64).offset;
        let width = offset.hi() - offset.lo();
        let rho = want.radial.iter().map(|x| x * x).sum::<f64>().sqrt();
        let carried = 2f64.powi(-100) * (rho + want.height.abs() * q.4.sin());
        assert!(
            width <= 32.0 * f64::EPSILON * want.offset.abs() + carried,
            "{q:?}: the stated foot's offset reads {width:e} wide, {:e}",
            want.offset
        );
    }
}

/// **Past `2^±100`, and past a right angle, each scalar reads the plain
/// formulas**, to the bit.
#[test]
fn past_their_range_the_plain_cone_formulas_read() {
    let (tilt, at) = ([0.6, 0.0, 0.8], [2.0, 3.0, -1.0]);
    for q in [
        (at, [0.0; 3], [2f64.powi(101), 0.0, 0.0], tilt, 0.5),
        (at, [2f64.powi(-101), 0.0, 0.0], [1.0, 2.0, 3.0], tilt, 0.5),
        (at, [0.0; 3], [1.0, 2.0, 3.0], tilt, 1.6),
    ] {
        let (at, by, apex, k, alpha) = q;
        let bits = |f: ConeFoot<f64>| {
            [f.radial[0], f.radial[1], f.radial[2], f.height, f.offset].map(f64::to_bits)
        };
        assert_eq!(
            bits(call::<f64>(q, |x| x)),
            bits(plain_cone_foot(at, by, apex, k, alpha)),
            "{q:?} at f64"
        );
        let i = |v: [f64; 3]| v.map(Interval::from_f64);
        let ends = |f: ConeFoot<Interval>| {
            [f.radial[0], f.radial[1], f.radial[2], f.height, f.offset]
                .map(|x| (x.lo().to_bits(), x.hi().to_bits()))
        };
        assert_eq!(
            ends(call::<Interval>(q, Interval::from_f64)),
            ends(plain_cone_foot(
                i(at),
                i(by),
                i(apex),
                i(k),
                Interval::from_f64(alpha)
            )),
            "{q:?} at Interval"
        );
    }
}

/// **The dual and the symbolic scalar read the `f64` foot's value**, and
/// a dual its derivative off the plain formulas' chain rule, to the bit.
#[test]
fn the_dual_and_symbolic_cone_feet_agree_with_f64() {
    for q in questions() {
        let want = call::<f64>(q, |x| x);
        let (at, by, apex, k, alpha) = q;
        let c = Dual::<f64>::constant;
        let lift = |v: [f64; 3]| v.map(c);
        // Differentiate along the point's first coordinate.
        let mut at_d = lift(at);
        at_d[0] = Dual::variable(at[0]);
        let got = Dual::<f64>::cone_foot(at_d, lift(by), lift(apex), lift(k), c(alpha));
        let plain = plain_cone_foot(at_d, lift(by), lift(apex), lift(k), c(alpha));
        let sym = call::<Sym<f64>>(q, Sym::from_f64);
        fn parts<T: Copy>(f: ConeFoot<T>) -> [T; 5] {
            [f.radial[0], f.radial[1], f.radial[2], f.height, f.offset]
        }
        for (i, want) in parts(want).into_iter().enumerate() {
            let (g, p) = (parts(got)[i], parts(plain)[i]);
            assert_eq!(g.value.to_bits(), want.to_bits(), "{q:?}: dual part {i}");
            assert_eq!(
                g.deriv.to_bits(),
                p.deriv.to_bits(),
                "{q:?}: dual part {i}'s derivative"
            );
            assert_eq!(
                parts(sym)[i].value().to_bits(),
                want.to_bits(),
                "{q:?}: symbolic part {i}"
            );
        }
    }
}
