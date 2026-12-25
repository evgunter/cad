//! **A point reads its foot on a cone to its own digits**
//! ([`Real::cone_foot`]). The point `at + by`'s offset from the axis of
//! the cone at `apex` along `k`, its height from the apex, and its
//! standing off the cone, `(ρ − s·|h|)/√(1 + s²)` at the slope `s`, are
//! read from exact expansions wherever every input is within `2^±100`.
//! So an apex 200 km off, a `k` that is not unit and a point standing
//! within its rounding of the cone each read to their own digits. The
//! references are exact.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_point_reads_its_foot_on_an_axis_to_its_own_digits::{big, ratio};
use geom_core::real::plain_cone_foot;
use geom_core::test_support::RawEnds;
use geom_core::{ConeFoot, Dual, Interval, Real, Sym};
use num_bigint::BigInt;

/// One cone-foot question: `at`, `by`, `apex`, `k`, the slope `s`.
type Question = ([f64; 3], [f64; 3], [f64; 3], [f64; 3], f64);

/// The foot in ℝ: `radial_i = N_i/D`, `h = L/√D` and
/// `ρ² − s²·h² = (ΣN² − s²·D·L²)/D²`, with `D = |k|²`, `L = w·k` and
/// `N_i = D·w_i − L·k_i`, in units of `2^-1074`.
struct Exact {
    n: [BigInt; 3],
    d: BigInt,
    along: BigInt,
    /// The standing's numerator times `2^2148`.
    stand: BigInt,
    slope: f64,
}

impl Exact {
    fn of((at, by, apex, k, slope): Question) -> Self {
        let w: [BigInt; 3] = core::array::from_fn(|i| big(at[i]) - big(apex[i]) + big(by[i]));
        let k: [BigInt; 3] = k.map(big);
        let d: BigInt = k.iter().map(|x| x * x).sum();
        let along: BigInt = (0..3).map(|i| &w[i] * &k[i]).sum();
        let n: [BigInt; 3] = core::array::from_fn(|i| &d * &w[i] - &along * &k[i]);
        let across: BigInt = n.iter().map(|x| x * x).sum();
        let s = big(slope);
        let stand = (across << 2148) - &s * &s * (&d * &along * &along);
        Self {
            n,
            d,
            along,
            stand,
            slope,
        }
    }

    /// The foot rounded.
    fn rounded(&self) -> ConeFoot<f64> {
        let radial: [f64; 3] = core::array::from_fn(|i| ratio(&self.n[i], &self.d, -1074));
        let rho = radial.iter().map(|x| x * x).sum::<f64>().sqrt();
        // `L/√D`, as `(L/D)·√D`.
        let height =
            ratio(&self.along, &self.d, 0) * ratio(&self.d, &BigInt::from(1), -2148).sqrt();
        let d2 = (&self.d * &self.d) << 2148;
        let s = self.slope;
        ConeFoot {
            radial,
            height,
            offset: ratio(&self.stand, &d2, -2148) / ((rho + s * height.abs()) * s.hypot(1.0)),
        }
    }
}

/// The questions: a nearly cylindrical cone's apex 200 km off, along a
/// tilted axis that is not unit, and a point a metre off the axis; the
/// same with the slope nudged until the point stands within its rounding of the
/// cone; a point behind the apex, on the other nappe; a nearly flat cone;
/// a 45° one 12.5 km off; a point on the axis; cones of slope `1e8` and
/// `1.6e16`, at points a kilometre and `2.4e9` from the axis, on the cone
/// but for their rounding and off it; and a needle of slope `1e-20`.
fn questions() -> Vec<Question> {
    let tilt = [0.6, 0.0, 0.8];
    let far = [-2e5 * 0.6 + 1.25, -7.5, -2e5 * 0.8 - 0.5];
    let (at, by) = ([2.0, -6.0, -1.0], [1e-3, -2e-3, 5e-4]);
    let foot = Exact::of((at, by, far, tilt, 0.1)).rounded();
    let rho = foot.radial.iter().map(|x| x * x).sum::<f64>().sqrt();
    let snug = rho / foot.height;
    let k = [1.0, 2.0, 3.0];
    let up = [0.0, 0.0, 1.0];
    vec![
        (at, by, far, tilt, 5e-6),
        (at, by, far, tilt, snug),
        ([-3e5, -4.0, -4e5], by, far, tilt, 1e-5),
        ([900.0, -400.0, 31.0], by, [0.3, 0.1, -0.2], k, 14.1),
        (
            [1e4, 0.5, 7.5e3],
            by,
            [-1.0, 2.0, 0.25],
            [0.0, 0.0, 1.0],
            1.0,
        ),
        ([0.6, 0.0, 0.8], [0.0; 3], [0.0; 3], tilt, 0.5),
        ([600.0, 800.0, 1e-5], by, [0.0; 3], up, 1e8),
        ([600.0, 800.0, 1e-5], [0.0; 3], [0.0; 3], up, 1e8),
        ([600.0, 800.0, 6e-14], [0.0; 3], [0.0; 3], up, 1.6e16),
        (
            [1.5e9, 1.9e9, -2e-7],
            [0.0; 3],
            [0.25, 0.0, 0.0],
            up,
            1.6e16,
        ),
        ([1e-17, 0.0, 1e3], [0.0; 3], [0.0; 3], up, 1e-20),
    ]
}

fn call<T: Real>((at, by, apex, k, slope): Question, lift: impl Fn(f64) -> T) -> ConeFoot<T> {
    let l = |v: [f64; 3]| v.map(&lift);
    T::cone_foot(l(at), l(by), l(apex), l(k), lift(slope))
}

/// **At `f64` the foot reads to its own digits**: each radial component
/// within four ulps of the offset's length, the height within four of
/// itself and the standing within eight of itself, where the plain
/// formulas lose the apex's distance.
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
        for (name, g, x, ulps) in [
            ("height", got.height, want.height, 4.0),
            ("offset", got.offset, want.offset, 8.0),
        ] {
            assert!(
                (g - x).abs() <= ulps * f64::EPSILON * x.abs(),
                "{q:?}: {name} {g:e} against {x:e}"
            );
        }
    }
    let q = questions()[1];
    let want = Exact::of(q).rounded().offset;
    let (at, by, apex, k, slope) = q;
    let plain = plain_cone_foot(at, by, apex, k, slope).offset;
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
        assert!(
            width <= 32.0 * f64::EPSILON * want.offset.abs(),
            "{q:?}: the stated foot's offset reads {width:e} wide, {:e}",
            want.offset
        );
    }
}

/// **A point on the cone stands exactly zero off it, its apex too**, at
/// every scalar: at the apex the standing is zero over zero as it is
/// written.
#[test]
fn a_point_of_the_cone_stands_zero_off_it() {
    let (apex, up) = ([0.25, -3.0, 7.0], [0.0, 0.0, 1.0]);
    for by in [[0.0; 3], [3.0, 4.0, 5.0], [-3.0, 4.0, -5.0]] {
        let q = (apex, by, apex, up, 1.0);
        let foot = call::<f64>(q, |x| x);
        assert_eq!(foot.offset, 0.0, "{by:?}: {foot:?}");
        let foot = call::<Interval>(q, Interval::from_f64);
        assert_eq!((foot.offset.lo(), foot.offset.hi()), (0.0, 0.0), "{by:?}");
        assert!(foot.offset.is_certified(), "{by:?}: {foot:?}");
    }
}

/// **Past `2^±100`, where a product falls below the normal range, and
/// at no slope, each scalar reads the plain
/// formulas**, to the bit.
#[test]
fn past_their_range_the_plain_cone_formulas_read() {
    let (tilt, at) = ([0.6, 0.0, 0.8], [2.0, 3.0, -1.0]);
    for q in [
        (at, [0.0; 3], [2f64.powi(101), 0.0, 0.0], tilt, 0.5),
        (at, [2f64.powi(-101), 0.0, 0.0], [1.0, 2.0, 3.0], tilt, 0.5),
        (at, [0.0; 3], [1.0, 2.0, 3.0], tilt, -0.5),
        (
            at,
            [2f64.powi(-90), 0.0, 0.0],
            [1.0, 2.0, 3.0],
            [2f64.powi(-90); 3],
            2f64.powi(-90),
        ),
    ] {
        let (at, by, apex, k, slope) = q;
        let bits = |f: ConeFoot<f64>| {
            [f.radial[0], f.radial[1], f.radial[2], f.height, f.offset].map(f64::to_bits)
        };
        assert_eq!(
            bits(call::<f64>(q, |x| x)),
            bits(plain_cone_foot(at, by, apex, k, slope)),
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
                Interval::from_f64(slope)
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
        let (at, by, apex, k, slope) = q;
        let c = Dual::<f64>::constant;
        let lift = |v: [f64; 3]| v.map(c);
        // Differentiate along the point's first coordinate.
        let mut at_d = lift(at);
        at_d[0] = Dual::variable(at[0]);
        let got = Dual::<f64>::cone_foot(at_d, lift(by), lift(apex), lift(k), c(slope));
        let plain = plain_cone_foot(at_d, lift(by), lift(apex), lift(k), c(slope));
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
