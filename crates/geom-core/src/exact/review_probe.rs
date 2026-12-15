//! Reviewer scratch probes (PR 9329). Not for the suite as written.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic)]

use core::cmp::Ordering;

use num_bigint::BigInt;

use super::{Dyadic, ExactRing, Expansion, det3, exponent, line_side, triple_product};
use crate::pow2;

fn of(x: f64) -> Dyadic {
    Dyadic::of(x).unwrap()
}

fn big(k: u64) -> BigInt {
    BigInt::from(1) << k
}

static NORMAL2: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static NORMAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static UNDER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn steps(lo: f64, hi: f64) -> u32 {
    let mut x = lo;
    let mut n = 0;
    while x < hi && n < 10 {
        x = x.next_up();
        n += 1;
    }
    n
}

/// Checks every promise of `bounds()`'s doc on one value; returns the
/// width in steps.
fn check_bounds(v: &Dyadic) -> u32 {
    let (lo, hi) = v.bounds();
    let (m, e) = v.parts();
    let what = format!("{m}·2^{e}: [{lo:e}, {hi:e}]");
    assert!(!lo.is_nan() && !hi.is_nan(), "{what}");
    assert!(lo <= hi, "{what}");
    let below = lo == f64::NEG_INFINITY || of(lo) <= *v;
    let above = hi == f64::INFINITY || *v <= of(hi);
    assert!(below && above, "outward: {what}");
    if v.is_zero() {
        assert_eq!((lo, hi), (0.0, 0.0));
        return 0;
    }
    let a = v.abs();
    let (alo, ahi) = if v.sign() == Ordering::Less { (-hi, -lo) } else { (lo, hi) };
    let least = of(f64::from_bits(1));
    let most = of(f64::MAX);
    if a > most {
        assert_eq!((alo, ahi), (f64::MAX, f64::INFINITY), "past the range: {what}");
        return 0;
    }
    if a < least {
        assert_eq!(alo, 0.0, "under the range: {what}");
        if ahi != f64::from_bits(1) {
            UNDER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            assert_eq!(ahi, f64::from_bits(2), "under the range: {what}");
            assert!(a > Dyadic::from_parts(BigInt::from(1), -1075), "{what}");
        }
        return 0;
    }
    // In range: both ends finite.
    assert!(alo.is_finite() && ahi.is_finite(), "in range, an infinite end: {what}");
    // The value itself where it is a double.
    let is_double = of(alo) == a || of(ahi) == a;
    if is_double {
        assert_eq!(alo, ahi, "a double is a point: {what}");
        return 0;
    }
    assert!(alo < ahi, "{what}");
    // could the value be a double strictly between? then bounds are not "the value itself"
    let mid = alo.next_up();
    if mid < ahi {
        assert!(of(mid) != a, "a double strictly inside its bounds: {what}");
        let mid2 = mid.next_up();
        if mid2 < ahi {
            assert!(of(mid2) != a, "a double strictly inside its bounds: {what}");
        }
    }
    let w = steps(alo, ahi);
    if alo >= f64::MIN_POSITIVE && w >= 2 { NORMAL2.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    if alo >= f64::MIN_POSITIVE { NORMAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    let allowed = if alo >= f64::MIN_POSITIVE { 2 } else { 3 };
    assert!(w <= allowed, "{w} steps wide, {allowed} promised: {what}");
    w
}

#[test]
fn probe_bounds_structured() {
    let mut mantissas: Vec<BigInt> = Vec::new();
    for k in 0..200u64 {
        mantissas.push(big(k));
        mantissas.push(big(k) + 1);
        if k > 0 {
            mantissas.push(big(k) - 1);
        }
        if k > 66 {
            mantissas.push(big(k) + big(k - 53));
            mantissas.push(big(k) + big(k - 53) + 1);
            mantissas.push(big(k) + big(k - 54));
            mantissas.push(big(k) - big(k - 53));
            mantissas.push(big(k) - big(k - 54) - 1);
            mantissas.push(big(k) + big(k - 64));
            mantissas.push(big(k) + big(k - 65));
        }
    }
    let mut widest = [0u32; 4];
    let mut n = 0u64;
    for m in &mantissas {
        let bits = i64::try_from(m.bits()).unwrap();
        // the top bit lands at 2^top
        let tops = (-1085..=-1015).chain(-5..=5).chain(1015..=1030).chain([-3000, 3000]);
        for top in tops {
            let e = top - (bits - 1);
            for neg in [false, true] {
                let v = Dyadic::from_parts(if neg { -m.clone() } else { m.clone() }, e);
                let w = check_bounds(&v);
                widest[w as usize] += 1;
                n += 1;
            }
        }
    }
    eprintln!("structured: {n} values, widths {widest:?}, under-range two-step {UNDER:?}, normal inexact {NORMAL:?} of them two-step {NORMAL2:?}");
}

#[test]
fn probe_bounds_random() {
    let mut rng = test_utils::fuzz::start("review-bounds");
    let mut widest = [0u32; 4];
    for _ in 0..test_utils::fuzz::scaled(20_000) {
        let limbs = 1 + rng.below(4);
        let mut m = BigInt::from(0);
        for _ in 0..limbs {
            m = (m << 64) + BigInt::from(rng.next_u64());
        }
        m >>= rng.below(64);
        if rng.below(2) == 0 {
            m = -m;
        }
        let bits = i64::try_from(m.bits()).unwrap();
        let top = match rng.below(4) {
            0 => -1090 + i64::try_from(rng.below(80)).unwrap(),
            1 => 1000 + i64::try_from(rng.below(40)).unwrap(),
            _ => -1200 + i64::try_from(rng.below(2400)).unwrap(),
        };
        let v = Dyadic::from_parts(m, top - bits + 1);
        let w = check_bounds(&v);
        widest[w as usize] += 1;
    }
    eprintln!("random widths {widest:?}, under-range two-step {UNDER:?}, normal inexact {NORMAL:?} of them two-step {NORMAL2:?}; {}", test_utils::fuzz::replay());
}

/// Every f64 is its own point bound, and `exponent` brackets it.
#[test]
fn probe_doubles_are_points_and_exponent_brackets() {
    let mut rng = test_utils::fuzz::start("review-doubles");
    for _ in 0..test_utils::fuzz::scaled(200_000) {
        let x = match rng.below(3) {
            0 => f64::from_bits(rng.next_u64() >> 12 | (rng.next_u64() & (1 << 63))),
            _ => f64::from_bits(rng.next_u64()),
        };
        if !x.is_finite() {
            assert!(Dyadic::of(x).is_none());
            assert!(exponent(x).is_none());
            continue;
        }
        assert_eq!(of(x).bounds(), (x, x), "{x:e}");
        if x == 0.0 {
            assert!(exponent(x).is_none());
            continue;
        }
        let e = exponent(x).unwrap();
        let a = x.abs();
        assert!(pow2(e) <= a && (e == 1023 || a < pow2(e + 1)), "{x:e}: {e}");
        assert_eq!(e, libm::frexp(a).1 - 1, "{x:e} against frexp");
    }
}

#[test]
fn probe_ratio_bounds() {
    let mut rng = test_utils::fuzz::start("review-ratio");
    let mut widths = [0u32; 11];
    for _ in 0..test_utils::fuzz::scaled(20_000) {
        let draw = |rng: &mut test_utils::fuzz::Rng| -> BigInt {
            let limbs = 1 + rng.below(3);
            let mut m = BigInt::from(0);
            for _ in 0..limbs {
                m = (m << 64) + BigInt::from(rng.next_u64());
            }
            m >>= rng.below(64);
            m + 1
        };
        let (a, b) = (draw(&mut rng), draw(&mut rng));
        let a = if rng.below(2) == 0 { -a } else { a };
        let ea = i64::try_from(rng.below(2400)).unwrap() - 1200;
        let eb = match rng.below(3) {
            0 => ea + i64::try_from(rng.below(160)).unwrap() - 80 + 1074,
            1 => ea + i64::try_from(rng.below(160)).unwrap() - 80 - 1024,
            _ => i64::try_from(rng.below(2400)).unwrap() - 1200,
        };
        let (num, den) = (Dyadic::from_parts(a, ea), Dyadic::from_parts(b, eb));
        let (lo, hi) = Dyadic::ratio_bounds(&num, &den).unwrap();
        let below = lo == f64::NEG_INFINITY || of(lo).times(&den) <= num;
        let above = hi == f64::INFINITY || num <= of(hi).times(&den);
        assert!(lo <= hi && below && above, "{num:?}/{den:?}: [{lo:e},{hi:e}]");
        if lo.is_finite() && hi.is_finite() {
            widths[steps(lo, hi) as usize] += 1;
        }
        assert!(Dyadic::ratio_bounds(&num, &den.negated()).is_none());
    }
    assert!(Dyadic::ratio_bounds(&of(1.0), &Dyadic::zero()).is_none());
    eprintln!("ratio widths {widths:?}");
}

/// The exact sign of `dir · ((p − o) × (q − o))`, the six-term way.
fn side(dir: [f64; 3], o: [f64; 3], p: [f64; 3], q: [f64; 3]) -> Ordering {
    let u = [0, 1, 2].map(|i| of(p[i]).minus(&of(o[i])));
    let v = [0, 1, 2].map(|i| of(q[i]).minus(&of(o[i])));
    let mut sum = Dyadic::zero();
    for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        sum = sum.plus(&of(dir[i]).times(&u[j]).times(&v[k]));
        sum = sum.minus(&of(dir[i]).times(&u[k]).times(&v[j]));
    }
    sum.sign()
}

/// `line_side` at delicate configurations: nearly collinear, mixed
/// scales, at and beside the 2^±300 gate, subnormals, near overflow.
#[test]
fn probe_line_side_delicate() {
    let mut rng = test_utils::fuzz::start("review-line-side");
    let mut counts = [0u32; 3];
    let mut gate = [0u32; 2];
    for _ in 0..test_utils::fuzz::scaled(40_000) {
        let class = rng.below(6);
        let (lo_e, span) = match class {
            0 => (-300, 600),  // the whole held range
            1 => (-300, 3),    // at the low gate
            2 => (297, 4),     // at the high gate
            3 => (-1074, 60),  // subnormal
            4 => (960, 64),    // near overflow
            _ => (-20, 40),
        };
        let mut c = |rng: &mut test_utils::fuzz::Rng| {
            if rng.below(8) == 0 {
                return 0.0;
            }
            let e = lo_e + i32::try_from(rng.below(span)).unwrap();
            let f = match rng.below(3) {
                0 => 1.0,
                1 => 1.0 + f64::EPSILON * (rng.below(4) as f64),
                _ => rng.range(1.0, 2.0),
            };
            let x = f * pow2(e.min(1023));
            let x = if x.is_finite() { x } else { f64::MAX };
            if rng.below(2) == 0 { -x } else { x }
        };
        let mut v = |rng: &mut test_utils::fuzz::Rng| [c(rng), c(rng), c(rng)];
        let (dir, o, p) = (v(&mut rng), v(&mut rng), v(&mut rng));
        // q: free, or nearly on the plane through o, p along dir.
        let q = match rng.below(3) {
            0 => v(&mut rng),
            _ => {
                let (s, t) = (rng.range(-2.0, 2.0), rng.range(-2.0, 2.0));
                let mut q = [0, 1, 2].map(|i| o[i] + s * (p[i] - o[i]) + t * dir[i]);
                if rng.below(2) == 0 {
                    let i = rng.below(3);
                    q[i] = if rng.below(2) == 0 { q[i].next_up() } else { q[i].next_down() };
                }
                q
            }
        };
        if ![dir, o, p, q].iter().flatten().all(|c| c.is_finite()) {
            assert_eq!(line_side(dir, o, p, q), None);
            continue;
        }
        let want = side(dir, o, p, q);
        let got = line_side(dir, o, p, q);
        assert_eq!(got, Some(want), "{dir:?} {o:?} {p:?} {q:?}; {}", test_utils::fuzz::replay());
        assert_eq!(line_side(dir, o, q, p), Some(want.reverse()));
        match want {
            Ordering::Less => counts[0] += 1,
            Ordering::Equal => counts[1] += 1,
            Ordering::Greater => counts[2] += 1,
        }
        let held = [dir, o, p, q].iter().flatten().all(|c| {
            *c == 0.0 || (0.5_f64.powi(300)..=2.0_f64.powi(300)).contains(&c.abs())
        });
        gate[usize::from(held)] += 1;
    }
    eprintln!("line_side: signs {counts:?}, [past gate, held] {gate:?}");
}

fn value(e: &Expansion) -> Dyadic {
    e.components().iter().fold(Dyadic::zero(), |acc, c| acc.plus(&of(*c)))
}

/// Outside 2^±300: how often do `det3` at `Expansion` and
/// `triple_product` disagree in value, both finite?
#[test]
fn probe_two_forms_outside_the_range() {
    let mut rng = test_utils::fuzz::start("review-two-forms");
    let (mut both_finite, mut differ, mut one_finite, mut six_wrong, mut det_wrong) = (0, 0, 0, 0, 0);
    let mut first = None;
    for _ in 0..test_utils::fuzz::scaled(20_000) {
        let mut v = || {
            [0; 3].map(|_| {
                rng.range(-1.0, 1.0) * pow2(i32::try_from(rng.below(1400)).unwrap() - 700)
            })
        };
        let (p, q, r) = (v(), v(), v());
        let ours = det3(&p.map(Expansion::coord), &q.map(Expansion::coord), &r.map(Expansion::coord));
        let six = triple_product(p, q, r);
        let exact = det3(&p.map(Dyadic::coord), &q.map(Dyadic::coord), &r.map(Dyadic::coord));
        match (ours.is_finite(), six.is_finite()) {
            (true, true) => {
                both_finite += 1;
                if value(&ours) != value(&six) {
                    differ += 1;
                    first.get_or_insert((p, q, r));
                }
                if value(&six) != exact {
                    six_wrong += 1;
                }
                if value(&ours) != exact {
                    det_wrong += 1;
                }
            }
            (false, false) => {}
            _ => one_finite += 1,
        }
    }
    eprintln!(
        "two forms: both finite {both_finite}, values differ {differ}, one finite {one_finite}, six-term inexact {six_wrong}, det3 inexact {det_wrong}; first {first:?}"
    );
}

#[test]
fn probe_under_range_minimal() {
    for (m, e) in [(3, -1076), (5, -1077), (1, -1075), (-3, -1076), (1, -1076)] {
        let v = Dyadic::from_parts(BigInt::from(m), e);
        eprintln!("{m}·2^{e}: {:?} (bits {:?})", v.bounds(), (v.bounds().0.to_bits() & !(1 << 63), v.bounds().1.to_bits() & !(1 << 63)));
    }
    let (n, d) = (Dyadic::from_parts(BigInt::from(3), -1076), Dyadic::int(1));
    eprintln!("ratio 3·2^-1076 / 1: {:?}", Dyadic::ratio_bounds(&n, &d));
}
