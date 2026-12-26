//! **A circle about an axis reads its standing off a torus about it to
//! its own digits** ([`Real::tube_stand`]): the difference of the two
//! lengths' squares is an exact expansion wherever every input is within
//! `2^±100`, so a circle standing within a rounding of a large tube, and
//! an axis that is not unit, each read to their own digits. The
//! references are exact rationals ([`Q`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::exact_q::Q;
use core::cmp::Ordering;
use geom_core::test_support::RawEnds;
use geom_core::{Dual, Interval, Real, Sym, plain_tube_stand};

/// One question: the circle's distance from the axis, the point at its
/// height, the axis' point and direction, and the torus' radii.
type Question = (f64, [f64; 3], [f64; 3], [f64; 3], f64, f64);

/// `s²`, `s` the circle's distance from the core circle.
fn square((rho, at, o, k, major, _): Question) -> Q {
    let zero = Q::from_f64(0.0);
    let q = Q::from_f64;
    let dot = |a: [Q; 3], b: [Q; 3]| (0..3).fold(zero.clone(), |s, i| s.add(&a[i].mul(&b[i])));
    let w: [Q; 3] = core::array::from_fn(|i| q(at[i]).sub(&q(o[i])));
    let along = dot(w, k.map(q));
    let out = q(rho).sub(&q(major));
    out.mul(&out)
        .add(&along.mul(&along).div(&dot(k.map(q), k.map(q))))
}

/// Whether the standing is at least `x`, exactly: `(x + r)² ≤ s²`.
fn at_least(q: Question, x: f64) -> bool {
    let reach = Q::from_f64(x).add(&Q::from_f64(q.5));
    reach.cmp_f64(0.0) != Ordering::Greater
        || reach.mul(&reach).sub(&square(q)).cmp_f64(0.0) != Ordering::Greater
}

/// The standing rounded down, found by halving `f64`'s own order on the
/// exact question alone ([`at_least`]), so it repeats no step of the
/// reading's.
fn rounded(q: Question) -> f64 {
    // `f64`'s order as an integer's, signed by its sign.
    let key = |x: f64| {
        let size = i128::from(x.abs().to_bits());
        if x < 0.0 { -size } else { size }
    };
    let of = |k: i128| {
        let size = f64::from_bits(u64::try_from(k.unsigned_abs()).unwrap());
        if k < 0 { -size } else { size }
    };
    let (mut lo, mut hi) = (key(-q.5), key(1.0));
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if at_least(q, of(mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    of(lo)
}

/// A circle built on a 12.5 km tube of a 200 km torus, on a tilted axis,
/// standing off it by its rounding; the same on an axis that is not unit;
/// one a micrometre off a 50 m tube; one built on a lemon's tube, its
/// major radius negative; one far inside its tube; and three by the core
/// circle, a nanometre, a micrometre and nothing off it.
fn questions() -> Vec<Question> {
    let on = |major: f64, minor: f64, v: f64, k: [f64; 3], o: [f64; 3], off: f64| {
        let (s, c) = v.sin_cos();
        let len = k.iter().map(|x| x * x).sum::<f64>().sqrt();
        let up = (minor + off) * s / len;
        let at = core::array::from_fn(|i| o[i] + k[i] * up);
        (major + (minor + off) * c, at, o, k, major, minor)
    };
    let tilt = [0.6, 0.0, 0.8];
    let o = [600.25, -7.5, 31.125];
    vec![
        on(2e5, 1.25e4, 0.7, tilt, o, 0.0),
        on(2e5, 1.25e4, 0.7, [1.0, 2.0, 3.0], o, 0.0),
        on(700.0, 50.0, 2.5, tilt, o, 1e-6),
        on(-0.5, 1.0, 0.4, tilt, o, 0.0),
        on(3.0, 1.0, 1.0, tilt, o, -0.75),
        (
            699.9999999990017,
            [0.0, 0.0, -9.92334125366182e-10],
            [0.0; 3],
            [0.0, 0.0, 1.0],
            700.0,
            50.0,
        ),
        on(700.0, 50.0, 0.9, tilt, o, 1e-6 - 50.0),
        (700.0, [0.0; 3], [0.0; 3], [0.0, 0.0, 1.0], 700.0, 50.0),
    ]
}

fn call<T: Real>(q: Question, lift: impl Fn(f64) -> T) -> T {
    let (rho, at, o, k, major, minor) = q;
    let l = |v: [f64; 3]| v.map(&lift);
    T::tube_stand(lift(rho), l(at), l(o), l(k), lift(major), lift(minor))
}

/// **At `f64` the standing reads within eight ulps of itself**, where
/// the plain formula keeps an ulp of the minor radius.
#[test]
fn an_f64_standing_reads_to_its_own_digits() {
    for q in questions() {
        let (got, want) = (call::<f64>(q, |x| x), rounded(q));
        assert!(
            (got - want).abs() <= 8.0 * f64::EPSILON * want.abs(),
            "{q:?}: {got:e} against {want:e}"
        );
    }
    let q = questions()[0];
    let (rho, at, o, k, major, minor) = q;
    let (plain, want) = (plain_tube_stand(rho, at, o, k, major, minor), rounded(q));
    assert!(
        (plain - want).abs() > 0.01 * want.abs(),
        "the first question must be one the plain formula misses: {plain:e} against {want:e}"
    );
}

/// **An enclosure holds the exact standing, at stated points and around
/// them**, and at stated points is a few ulps of it wide.
#[test]
fn an_interval_standing_holds_the_exact_one() {
    for q in questions() {
        for (name, widen) in [("stated", 0.0), ("widened", 1e-12)] {
            let got = call::<Interval>(q, |x| {
                let pad = widen * (1.0 + x.abs());
                Interval::from_bounds(x - pad, x + pad)
            });
            let (lo, hi) = (got.lo(), got.hi());
            assert!(
                at_least(q, lo) && !at_least(q, hi.next_up()),
                "{q:?}, {name}: [{lo:e}, {hi:e}] against {:e}",
                rounded(q)
            );
        }
        let got = call::<Interval>(q, Interval::from_f64);
        let width = got.hi() - got.lo();
        assert!(
            width <= 32.0 * f64::EPSILON * rounded(q).abs(),
            "{q:?}: the stated standing reads {width:e} wide"
        );
    }
}

/// **Past `2^±100` each scalar reads the plain formula.**
#[test]
fn past_two_to_the_hundred_the_plain_formula_reads() {
    let (_, at, o, k, major, minor) = questions()[0];
    let rho = 2f64.powi(101);
    let q = (rho, at, o, k, major, minor);
    let plain = plain_tube_stand(rho, at, o, k, major, minor);
    assert_eq!(call::<f64>(q, |x| x).to_bits(), plain.to_bits());
    let i = |v: [f64; 3]| v.map(Interval::from_f64);
    let f = Interval::from_f64;
    let (got, plain) = (
        call::<Interval>(q, f),
        plain_tube_stand(f(rho), i(at), i(o), i(k), f(major), f(minor)),
    );
    assert_eq!(
        (got.lo().to_bits(), got.hi().to_bits()),
        (plain.lo().to_bits(), plain.hi().to_bits())
    );
}

/// **The dual and the symbolic scalar read the `f64` standing's value**,
/// the dual's derivative off the plain formula's chain rule.
#[test]
fn the_dual_and_symbolic_standings_agree_with_f64() {
    for q in questions() {
        let want = call::<f64>(q, |x| x).to_bits();
        let (rho, at, o, k, major, minor) = q;
        let c = Dual::<f64>::constant;
        let args = (
            Dual::<f64>::variable(rho),
            at.map(c),
            o.map(c),
            k.map(c),
            c(major),
            c(minor),
        );
        let got = Dual::<f64>::tube_stand(args.0, args.1, args.2, args.3, args.4, args.5);
        let plain = plain_tube_stand(args.0, args.1, args.2, args.3, args.4, args.5);
        assert_eq!(got.value.to_bits(), want, "{q:?}: the dual's value");
        assert_eq!(
            got.deriv.to_bits(),
            plain.deriv.to_bits(),
            "{q:?}: the dual's derivative"
        );
        let sym = call::<Sym<f64>>(q, Sym::from_f64);
        assert_eq!(sym.value().to_bits(), want, "{q:?}: the symbolic value");
    }
}

/// **A box about the core circle has a standing**: it stands the minor
/// radius inside, whatever the signs in its box. Red if a square is read as
/// a product of two of its box, whose sum's root has a negative end.
#[test]
fn a_box_about_the_core_circle_stands_the_minor_radius_inside() {
    let (centre, major, minor, pad) = ([0.2, -0.3, 1.7], 2.0, 0.3, 1e-15);
    let about = |x: f64| Interval::from_bounds(x - pad, x + pad);
    let got = Interval::tube_stand(
        about(major),
        centre.map(about),
        centre.map(about),
        [0.0, 0.0, 1.0].map(Interval::from_f64),
        Interval::from_f64(major),
        Interval::from_f64(minor),
    );
    assert!(got.is_certified(), "the core circle's standing: {got:?}");
    assert!(
        got.lo() <= -minor && got.hi() >= -minor && got.hi() <= -minor + 16.0 * pad,
        "the core circle's standing: {got:?}"
    );
}
