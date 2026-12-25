//! **Pass 5's edge pairs read a meeting as it is**: random segment
//! pairs read by each of its two readers ([`lines_meeting`]), the chain
//! ([`interiors_meet`]) and the curve-pair table
//! ([`curved::segments_meeting`]), at `f64` and at [`Interval`], in both
//! orders, at ε = 1e-6, 1e-9 and 1e-12 (K = 10), every reading
//! asserted at both scalars.
//!
//! Three families, each over every angle from far inside the parallel
//! zero to right:
//!
//! - **Crossings**: two segments through one point at least `3Kε` inside
//!   both spans. A definite no is a missed crossing.
//! - **Overlaps**: two segments along one line, overlapping by at least
//!   `3Kε`, every point of the overlap within `ε/3` of the other edge.
//!   A definite no is a missed overlap.
//! - **Crossings past an end**: two segments whose lines cross beyond
//!   one segment's start, that start standing at least `3Kε` off the
//!   other line. A definite yes is a meeting that is not there.
//!
//! An escalation is never wrong here; a definite wrong answer always
//! is. A crossing pair is built in rounded arithmetic, so its rounded
//! ends may cross somewhere other than where it was aimed: each is
//! measured exactly ([`Exact`]) and read only if the real segments
//! still stand `2Kε` inside (or off) their mark. Those dropped are
//! counted and logged, with the escalations.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the readings it checks, and the band and rounding charge
// they decide with.
test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census/curved.rs",
    "crates/geom-brep/src/curve_face/carrier_distance.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair/span.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-brep/src/implicit.rs",
];

use super::*;
use geom_core::Interval;
use num_bigint::BigInt;
use test_utils::fuzz::Rng;

const K: f64 = 10.0;
const EPS: [f64; 3] = [1e-6, 1e-9, 1e-12];

type V = [f64; 3];
/// A segment's two ends.
type Segment = (V, V);

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: V) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn add(a: V, b: V, s: f64) -> V {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

fn unit(r: &mut Rng) -> V {
    loop {
        let v = [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)];
        let n = norm(v);
        if n > 0.1 && n < 1.0 {
            return v.map(|x| x / n);
        }
    }
}

/// A direction at angle `phi` off `a`.
fn turned(r: &mut Rng, a: V, phi: f64) -> V {
    let mut w = cross(a, unit(r));
    while norm(w) < 0.1 {
        w = cross(a, unit(r));
    }
    let w = w.map(|x| x / norm(w));
    add(a.map(|x| x * phi.cos()), w, phi.sin())
}

/// Two segments' lines measured in exact arithmetic, every `f64` an
/// integer count of `2⁻¹⁰⁷⁴`.
struct Exact {
    /// `a`'s and `b`'s chord vectors, and `b`'s start from `a`'s.
    a: [BigInt; 3],
    b: [BigInt; 3],
    d: [BigInt; 3],
    /// `a × b`, and its squared norm.
    n: [BigInt; 3],
    nn: BigInt,
}

/// The exact value of a finite `f64`, in counts of `2⁻¹⁰⁷⁴`.
pub(super) fn big(x: f64) -> BigInt {
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as usize;
    let frac = bits & ((1u64 << 52) - 1);
    let (mant, shift) = if exp == 0 {
        (frac, 0)
    } else {
        (frac | (1u64 << 52), exp - 1)
    };
    let m = BigInt::from(mant) << shift;
    if bits >> 63 == 1 { -m } else { m }
}

fn big_sub(a: V, b: V) -> [BigInt; 3] {
    [0, 1, 2].map(|i| big(a[i]) - big(b[i]))
}

pub(super) fn big_cross(a: &[BigInt; 3], b: &[BigInt; 3]) -> [BigInt; 3] {
    [
        &a[1] * &b[2] - &a[2] * &b[1],
        &a[2] * &b[0] - &a[0] * &b[2],
        &a[0] * &b[1] - &a[1] * &b[0],
    ]
}

pub(super) fn big_dot(a: &[BigInt; 3], b: &[BigInt; 3]) -> BigInt {
    &a[0] * &b[0] + &a[1] * &b[1] + &a[2] * &b[2]
}

/// `n / d`, `d > 0`, to a few ulps.
pub(super) fn ratio(n: &BigInt, d: &BigInt) -> f64 {
    let head = |x: &BigInt| {
        let shift = x.bits().saturating_sub(62);
        (i64::try_from(x >> shift).unwrap() as f64, shift as i32)
    };
    let ((n, sn), (d, sd)) = (head(n), head(d));
    n / d * 2f64.powi(sn - sd)
}

impl Exact {
    fn of((a0, a1): (V, V), (b0, b1): (V, V)) -> Self {
        let (a, b, d) = (big_sub(a1, a0), big_sub(b1, b0), big_sub(b0, a0));
        let n = big_cross(&a, &b);
        let nn = big_dot(&n, &n);
        Self { a, b, d, n, nn }
    }

    /// Where the lines come closest, per segment the fraction of it
    /// `[from its start, to its end]`: `[a, b]`.
    fn fractions(&self) -> [[f64; 2]; 2] {
        let ta = big_dot(&big_cross(&self.d, &self.b), &self.n);
        let tb = big_dot(&big_cross(&self.d, &self.a), &self.n);
        [ta, tb].map(|t| [ratio(&t, &self.nn), ratio(&(&self.nn - &t), &self.nn)])
    }

    /// The lines' distance, in metres.
    fn gap(&self) -> f64 {
        let dn = big_dot(&self.d, &self.n);
        ratio(&(&dn * &dn), &(&self.nn << 2148)).sqrt()
    }

    /// The distance of `a`'s start from `b`'s line, in metres.
    fn start_off_b(&self) -> f64 {
        let c = big_cross(&self.d, &self.b);
        ratio(&big_dot(&c, &c), &(big_dot(&self.b, &self.b) << 2148)).sqrt()
    }
}

/// Both of pass 5's readers.
const BOTH: &[Reader] = &[Reader::Chain, Reader::Table];

/// Pass 5's two readers.
#[derive(Clone, Copy, Debug)]
enum Reader {
    Chain,
    Table,
}

fn meets<T: geom::StoresFoot>(
    reader: Reader,
    (a0, a1): (V, V),
    (b0, b1): (V, V),
    band: Band,
) -> Option<bool> {
    let p = |v: V| Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]));
    let (a, b) = (segment((p(a0), p(a1))), segment((p(b0), p(b1))));
    let mut errors = Vec::new();
    match reader {
        Reader::Chain => interiors_meet(&a, &b, band, &mut errors),
        Reader::Table => curved::segments_meeting(&Body::new(), &a, &b, band, &mut errors)
            .map(|met| met.is_some()),
    }
}

/// One built pair, or none.
enum Built {
    /// Two segments, the readers whose answer the draw settles, and what
    /// built them.
    Pair((V, V), (V, V), &'static [Reader], String),
    /// The draw was empty, or its rounded ends missed their mark.
    Dropped,
}

/// Each pair built by `pair` at every ε, read by each reader in both
/// orders at Interval and at `f64`: the readings that said `wrong`.
fn falsify(label: &str, count: usize, wrong: bool, mut pair: impl FnMut(&mut Rng, f64) -> Built) {
    let mut r = test_utils::fuzz::start(label);
    let mut bad = Vec::new();
    for eps in EPS {
        let band = Band::new(eps, K * eps).unwrap();
        let mut dropped = 0usize;
        // Per reader: the readings, and those escalated at `f64` and at
        // Interval.
        let mut held = [[0usize; 3]; 2];
        for _ in 0..test_utils::fuzz::scaled(count) {
            let Built::Pair(a, b, readers, what) = pair(&mut r, eps) else {
                dropped += 1;
                continue;
            };
            for (p, q) in [(a, b), (b, a)] {
                for &reader in readers {
                    let iv = meets::<Interval>(reader, p, q, band);
                    let f = meets::<f64>(reader, p, q, band);
                    let held = &mut held[reader as usize];
                    held[0] += 1;
                    held[1] += usize::from(f.is_none());
                    held[2] += usize::from(iv.is_none());
                    if iv == Some(wrong) || f == Some(wrong) {
                        bad.push(format!(
                            "{reader:?} ε {eps:e} {what}: f64 {f:?}, Interval {iv:?}, \
                             a {p:?}, b {q:?}"
                        ));
                    }
                }
            }
        }
        println!(
            "[fuzz] {label} at ε {eps:e}: [readings, escalated at f64, at Interval] by the \
             chain and the table: {held:?}; {dropped} draws dropped"
        );
        let settled = held.iter().all(|h| h[0] > 2 * h[1].max(h[2]));
        assert!(settled, "{label} at ε {eps:e}: too few settled: {held:?}");
    }
    assert!(
        bad.is_empty(),
        "{label}: {} readings said {wrong}; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **Two segments crossing strictly inside both spans never read
/// apart**, where no end rests within the zero of the other line. An end that
/// does takes the crossing with it: the two are one meeting, and it is the
/// end's (C5).
#[test]
fn crossings_strictly_inside_both_spans_never_read_apart() {
    falsify("census_segment_crossings", 500, false, |r, eps| {
        let x = [r.range(-2.0, 2.0), r.range(-2.0, 2.0), r.range(-2.0, 2.0)];
        let a = unit(r);
        let phi = r.log_uniform(1e-14, 10f64.powf(0.2));
        let b = turned(r, a, phi);
        let m = 3.0 * K * eps;
        let la = r.log_uniform(7.0 * m, 10f64.powf(0.5));
        let lb = r.log_uniform(7.0 * m, 10f64.powf(0.5));
        let sa = r.range(m, la - m);
        let sb = r.range(m, lb - m);
        let ea = (add(x, a, -sa), add(x, a, la - sa));
        let eb = (add(x, b, -sb), add(x, b, lb - sb));
        let exact = Exact::of(ea, eb);
        let [ta, tb] = exact.fractions();
        let inside = |[from, to]: [f64; 2], len: f64| from.min(to) * len >= 2.0 * K * eps;
        if !(inside(ta, la) && inside(tb, lb) && exact.gap() <= eps / 2.0) {
            return Built::Dropped;
        }
        // How far the nearest end stands off the other line, at least.
        let off = [(ta, la), (tb, lb)]
            .map(|([from, to], len)| from.min(to) * len * phi.sin())
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        if off <= 2.0 * eps {
            return Built::Dropped;
        }
        Built::Pair(
            ea,
            eb,
            BOTH,
            format!("φ {phi:e} la {la:e} lb {lb:e} sa {sa:e} sb {sb:e}"),
        )
    });
}

/// **Two segments overlapping within the zero never read apart.**
#[test]
fn overlaps_within_the_zero_never_read_apart() {
    falsify("census_segment_overlaps", 500, false, |r, eps| {
        let x = [r.range(-2.0, 2.0), r.range(-2.0, 2.0), r.range(-2.0, 2.0)];
        let a = unit(r);
        let m = 3.0 * K * eps;
        let la = r.log_uniform(3.0 * m, 10f64.powf(0.5));
        let lb = r.log_uniform(3.0 * m, 10f64.powf(0.5));
        // `b` starts before `a`'s far end by at least `m`.
        let s = r.range(-lb + m, la - m);
        if la.min(s + lb) - s.max(0.0) < m {
            return Built::Dropped;
        }
        // Its turn and offset keep the overlap within ε/3 of `a`.
        let psi = r.unit() * (eps / 6.0) / la.max(lb);
        let b = turned(r, a, psi);
        let off = cross(a, unit(r));
        let off = off.map(|v| v / norm(off) * (r.unit() * eps / 6.0));
        let b0 = add(add(x, a, s), off, 1.0);
        Built::Pair(
            (x, add(x, a, la)),
            (b0, add(b0, b, lb)),
            BOTH,
            format!("ψ {psi:e} la {la:e} lb {lb:e} s {s:e}"),
        )
    });
}

/// **Two segments whose lines cross past one's start, that start
/// standing off the other line, never read as meeting.** Every point
/// of `a` then stands at least as far off `b`'s line as its start.
#[test]
fn crossings_past_an_end_never_read_as_meeting() {
    falsify("census_segment_past_an_end", 500, true, |r, eps| {
        let x = [r.range(-2.0, 2.0), r.range(-2.0, 2.0), r.range(-2.0, 2.0)];
        let a = unit(r);
        let phi = r.log_uniform(1e-14, 10f64.powf(0.2));
        let b = turned(r, a, phi);
        let m = 3.0 * K * eps;
        // `a` starts `o` past the crossing, `o·sin φ ≥ m` off `b`'s line.
        let far = 10f64.powf(0.5);
        let near = m / phi.sin();
        if near >= far {
            return Built::Dropped;
        }
        let o = r.log_uniform(near, far);
        let la = r.log_uniform(7.0 * m, far);
        let lb = r.log_uniform(7.0 * m, far);
        let sb = r.range(m, lb - m);
        let ea = (add(x, a, o), add(x, a, o + la));
        let eb = (add(x, b, -sb), add(x, b, lb - sb));
        let exact = Exact::of(ea, eb);
        if !(exact.fractions()[0][0] <= 0.0 && exact.start_off_b() >= 2.0 * K * eps) {
            return Built::Dropped;
        }
        Built::Pair(
            ea,
            eb,
            BOTH,
            format!("φ {phi:e} o {o:e} la {la:e} lb {lb:e} sb {sb:e}"),
        )
    });
}

/// What a reader says of two segments' interiors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Cross,
    Run,
    Apart,
    Undecided,
}

/// [`meets`], a crossing told from a run.
fn says<T: geom::StoresFoot>(
    reader: Reader,
    (a0, a1): (V, V),
    (b0, b1): (V, V),
    band: Band,
) -> Said {
    let p = |v: V| Point3::new(v[0], v[1], v[2]).map(T::from_f64);
    let (a, b) = (segment((p(a0), p(a1))), segment((p(b0), p(b1))));
    let mut errors = Vec::new();
    let run = match reader {
        Reader::Chain => ee_meeting(&a, &b, band, &mut errors)
            .map(|met| met.map(|met| matches!(met, Meeting::Overlap(..)))),
        Reader::Table => curved::segments_meeting(&Body::new(), &a, &b, band, &mut errors)
            .map(|met| met.map(|met| met.overlap)),
    };
    match run {
        Some(Some(false)) => Said::Cross,
        Some(Some(true)) => Said::Run,
        Some(None) => Said::Apart,
        None => Said::Undecided,
    }
}

/// The chain at `f64` and at [`Interval`], and the table at each.
fn four_say(a: (V, V), b: (V, V), band: Band) -> [Said; 4] {
    [
        says::<f64>(Reader::Chain, a, b, band),
        says::<Interval>(Reader::Chain, a, b, band),
        says::<f64>(Reader::Table, a, b, band),
        says::<Interval>(Reader::Table, a, b, band),
    ]
}

/// **Where two segments stand, in exact arithmetic**: how far each end lies
/// from the other segment, how far apart the two pass, both in metres, and
/// whether their lines come closest inside both.
struct Stands {
    ends: [f64; 4],
    apart: f64,
    inside: bool,
}

impl Stands {
    fn of(a: (V, V), b: (V, V)) -> Self {
        let zero = BigInt::from(0);
        let len = |sq: &BigInt, d: &BigInt| ratio(sq, &(d << 2148)).sqrt();
        let off = |p: V, (q0, q1): (V, V)| {
            let (d, e) = (big_sub(q1, q0), big_sub(p, q0));
            let (along, dd) = (big_dot(&e, &d), big_dot(&d, &d));
            if along <= zero {
                len(&big_dot(&e, &e), &BigInt::from(1))
            } else if along >= dd {
                let e = big_sub(p, q1);
                len(&big_dot(&e, &e), &BigInt::from(1))
            } else {
                let c = big_cross(&e, &d);
                len(&big_dot(&c, &c), &dd)
            }
        };
        let ends = [off(a.0, b), off(a.1, b), off(b.0, a), off(b.1, a)];
        let exact = Exact::of(a, b);
        let inside = exact.nn > zero && exact.fractions().iter().flatten().all(|&t| t > 0.0);
        let least = ends.into_iter().fold(f64::INFINITY, f64::min);
        Self {
            ends,
            apart: if inside {
                least.min(exact.gap())
            } else {
                least
            },
            inside,
        }
    }

    fn nearest_end(&self) -> f64 {
        self.ends.into_iter().fold(f64::INFINITY, f64::min)
    }

    /// Why `read` is wrong of these two segments, or not: a crossing with an
    /// end within `ε` of the other segment, whose touch it is, or of two that
    /// pass past `ε`; none where they cross with every end past `Kε`; or a
    /// run with no two ends to bound it. `slack` is how near an edge of the
    /// band a distance settles nothing.
    fn refutes(&self, read: &Said, eps: f64, slack: f64) -> Option<&'static str> {
        let near = self.nearest_end();
        match read {
            Said::Cross if near < eps - slack => Some("a crossing at an end"),
            Said::Cross if !self.inside || self.apart > eps + slack => {
                Some("a crossing of two apart")
            }
            Said::Apart if self.inside && self.apart < eps - slack && near > K * eps + slack => {
                Some("no crossing where they cross")
            }
            Said::Run if self.ends.iter().filter(|&&d| d < eps + slack).count() < 2 => {
                Some("a run with no two ends to bound it")
            }
            _ => None,
        }
    }

    /// Whether a distance between the two is in the band's gap or beside it,
    /// so that an undecided reading of them says something.
    fn in_the_gap(&self, eps: f64) -> bool {
        self.ends
            .into_iter()
            .chain([self.apart])
            .any(|d| d > 0.99 * eps && d < 1.5 * K * eps)
    }
}

/// One pair as [`the_ends_places_decide_a_crossing_across_the_box`] draws it:
/// `b` starts a drawn share along it off `a`, square to both or in their
/// plane, at an angle down to three bands over the shorter length, every end
/// rounded where it lies, up to `far` out.
fn a_pair_far_out(r: &mut Rng, eps: f64, far: f64) -> ((V, V), (V, V)) {
    let x = [0, 1, 2].map(|_| r.range(-far, far));
    let a = unit(r);
    let la = r.log_uniform(1e-3, 1.0);
    let lb = r.log_uniform(1e-3, 1.0);
    let phi = r.log_uniform(3.0 * K * eps / la.min(lb), 1.0);
    let b = turned(r, a, phi);
    let up = cross(a, b).map(|v| v / phi.sin());
    let sb = r.range(0.0, 1.0) * lb;
    // `a`'s start against `b`'s line: on it, about the band, or anywhere.
    let sa = match (r.unit() * 4.0) as u32 {
        0 => 0.0,
        1 => r.range(-3.0, 3.0) * K * eps / phi.sin(),
        2 => r.range(-3.0, 3.0) * K * eps,
        _ => r.range(-0.5, 1.5) * la,
    };
    let g = if r.unit() < 0.7 {
        0.0
    } else {
        r.log_uniform(1e-2, 1e2) * eps
    };
    let xb = add(x, up, g);
    (
        (add(x, a, -sa), add(x, a, la - sa)),
        (add(xb, b, -sb), add(xb, b, lb - sb)),
    )
}

/// Whether the closed form's place says that the two cross: every reach past
/// `Kε`, and the gap in the zero, off [`ee_lines_closest`]'s enclosures.
fn place_says(a: (V, V), b: (V, V), eps: f64) -> bool {
    let p = |v: V| Point3::new(v[0], v[1], v[2]);
    let seg = |(from, to): (V, V)| segment((p(from), p(to)));
    let read = ee_lines_closest(&seg(a), &seg(b));
    let inside = read.reach.iter().flatten().all(|&[lo, _]| lo > K * eps);
    inside && read.gap[1] <= eps
}

/// **Whether two edges cross is decided from their ends' places, wherever
/// they stand and however small their angle.** Pairs up to 900 m out and down
/// to three bands of tilt over the shorter one, touching at an end, near one,
/// or neither, against the distances of the stored ends in exact arithmetic
/// ([`Stands`]). Neither reader calls a touch a crossing, nor misses one, at
/// either scalar; and the chain leaves a pair undecided only where a distance
/// between the two is in the band.
#[test]
fn the_ends_places_decide_a_crossing_across_the_box() {
    let label = "census_segment_places";
    let mut r = test_utils::fuzz::start(label);
    let mut bad = Vec::new();
    for (eps, far) in [
        (1e-6, 900.0),
        (1e-9, 30.0),
        (1e-9, 900.0),
        (1e-12, 1.0),
        (1e-12, 30.0),
        (1e-12, 900.0),
    ] {
        let band = Band::new(eps, K * eps).unwrap();
        // The rounding of a point read off a carrier `far` out.
        let slack = 1e-2 * eps + 8.0 * f64::EPSILON * far;
        // Per reader and scalar: crossings, runs, none, undecided.
        let mut said = [[0usize; 4]; 4];
        for _ in 0..test_utils::fuzz::scaled(150) {
            let (ea, eb) = a_pair_far_out(&mut r, eps, far);
            let stands = Stands::of(ea, eb);
            for (p, q) in [(ea, eb), (eb, ea)] {
                for (k, read) in four_say(p, q, band).into_iter().enumerate() {
                    said[k][read as usize] += 1;
                    let idle = k < 2 && read == Said::Undecided && !stands.in_the_gap(eps);
                    let why = stands
                        .refutes(&read, eps, slack)
                        .or(idle.then_some("undecided with nothing in the band"));
                    if let Some(why) = why {
                        bad.push(format!("{k} ε {eps:e} far {far}: {why}: a {p:?}, b {q:?}"));
                    }
                }
            }
        }
        println!(
            "[fuzz] {label} at ε {eps:e}, {far} m out: [cross, run, none, undecided] by the \
             chain at f64 and Interval, and the table: {said:?}"
        );
        for chain in &said[..2] {
            let [cross, _, none, undecided] = *chain;
            assert!(
                cross > 0 && none > 0 && undecided < cross + none,
                "{label} at ε {eps:e}, {far} m out: too few settled: {said:?}"
            );
        }
    }
    assert!(
        bad.is_empty(),
        "{label}: {} wrong; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **A T contact is no crossing**: `a` starts on `b`'s interior, to its
/// coordinates' rounding, which over the sine of their angle puts the lines'
/// closest point past `Kε` inside `a`. By [`ee_lines_closest`] in the first
/// five, asserted, and by the table's candidate in the others. Red where the
/// place of the closest point answers, and at the others where the run from
/// it to the end is read on a plane through both lines.
#[test]
fn a_t_contact_at_a_small_angle_is_no_crossing() {
    #[rustfmt::skip]
    let pairs: [(f64, Segment, Segment); 7] = [
        (1e-9, ([503.87739484656026, -658.5847163455471, 743.7376405381068], [503.31210238371966, -659.0453430677045, 743.3475265873207]), ([504.1684239279191, -658.347571873152, 743.9384826824482], [503.8043016522087, -658.6442761906637, 743.6871981774266])),
        (1e-9, ([581.6650681761931, 655.5905459352433, 459.84864145567764], [581.7727207508267, 656.112203148739, 459.4885914772115]), ([581.6551591674107, 655.5425303951631, 459.88178205808634], [581.6726243188109, 655.6271603208683, 459.8233699957627])),
        (1e-12, ([0.9384660867529598, 0.8583265678575037, 0.7627570708659155], [0.9367466918686981, 0.859087119092452, 0.7620379190738504]), ([0.9391270586274053, 0.8580341943706422, 0.7630335287574317], [0.9369656616602854, 0.8589902640495507, 0.7621295035313044])),
        (1e-12, ([50.79653221341053, -51.28663446475872, 89.85538698969565], [50.82262619496438, -51.266375092905946, 89.86825101134217]), ([50.79542659387614, -51.28749284382987, 89.85484190425343], [50.79763018413882, -51.285782024055045, 89.8559283041726])),
        (1e-12, ([-750.0802423532859, 867.4925420673285, 458.59018844539463], [-750.4460774655633, 867.4416220406558, 458.1023575771398]), ([-750.0645406252765, 867.4947288339532, 458.6111289187191], [-750.0910008219596, 867.4910437443277, 458.5758405069933])),
        (1e-12, ([-0.09967849437455624, -0.6342883415717596, 0.40891919485891765], [-0.12829037106237706, -0.6439432571384256, 0.39900179859899876]), ([-0.08990795455761214, -0.6309913282911912, 0.412305841421294], [-0.10279082512490736, -0.63533857994238, 0.407840404491739])),
        (1e-12, ([-0.9878331027553754, 0.6974973155081073, -0.23272243709604276], [-0.9905902650328327, 0.6958052716965684, -0.2312241955731448]), ([-0.9853260970852921, 0.699035840723172, -0.23408474361297796], [-0.9917589797033014, 0.6950880426661259, -0.23058911613284463])),
    ];
    for (i, (eps, a, b)) in pairs.into_iter().enumerate() {
        let band = Band::new(eps, K * eps).unwrap();
        let stands = Stands::of(a, b);
        assert!(stands.nearest_end() < 0.7 * eps, "pair {i}: an end touches");
        if i < 5 {
            assert!(place_says(a, b, eps), "pair {i}: the place says a crossing");
        }
        for (p, q) in [(a, b), (b, a)] {
            let [chain, chain_boxed, table, table_boxed] = four_say(p, q, band);
            assert_eq!([chain, chain_boxed, table], [Said::Apart; 3], "pair {i}");
            assert_ne!(table_boxed, Said::Cross, "pair {i}");
        }
    }
}

/// **The closed form's enclosures hold the real values**: for two
/// segments sharing no point key, at any angle, offset and gap, each
/// reach and the gap [`ee_lines_closest`] reads at `f64` encloses the
/// value measured exactly (to its own few ulps).
#[test]
fn the_closed_forms_enclosures_hold_the_exact_values() {
    let mut r = test_utils::fuzz::start("census_lines_closest_enclosures");
    let mut bad = Vec::new();
    let count = test_utils::fuzz::scaled(1500);
    for _ in 0..count {
        let x = [r.range(-2.0, 2.0), r.range(-2.0, 2.0), r.range(-2.0, 2.0)];
        let a = unit(&mut r);
        let phi = r.log_uniform(1e-12, 10f64.powf(0.2));
        let b = turned(&mut r, a, phi);
        let off = cross(a, b);
        let g = if r.unit() < 0.5 {
            0.0
        } else {
            r.log_uniform(1e-15, 1.0)
        };
        let x_b = add(x, off, g / norm(off));
        let la = r.log_uniform(1e-9, 10f64.powf(0.5));
        let lb = r.log_uniform(1e-9, 10f64.powf(0.5));
        let sa = r.range(-la, 2.0 * la);
        let sb = r.range(-lb, 2.0 * lb);
        let ea = (add(x, a, -sa), add(x, a, la - sa));
        let eb = (add(x_b, b, -sb), add(x_b, b, lb - sb));
        let exact = Exact::of(ea, eb);
        let [ta, tb] = exact.fractions();
        let p = |v: V| Point3::new(v[0], v[1], v[2]);
        let (ga, gb) = (segment((p(ea.0), p(ea.1))), segment((p(eb.0), p(eb.1))));
        let read = ee_lines_closest(&ga, &gb);
        let truth = [
            ("gap", exact.gap(), read.gap),
            ("a from its start", ta[0] * ga.len, read.reach[0][0]),
            ("a to its end", ta[1] * ga.len, read.reach[0][1]),
            ("b from its start", tb[0] * gb.len, read.reach[1][0]),
            ("b to its end", tb[1] * gb.len, read.reach[1][1]),
        ];
        for (what, real, [lo, hi]) in truth {
            let slack = 8.0 * f64::EPSILON * real.abs();
            if !(lo - slack <= real && real <= hi + slack) {
                bad.push(format!(
                    "{what} {real:e} outside [{lo:e}, {hi:e}]: φ {phi:e} gap {g:e}, a {ea:?}, b {eb:?}"
                ));
            }
        }
    }
    println!("[fuzz] census_lines_closest_enclosures: {count} pairs");
    assert!(
        bad.is_empty(),
        "{} readings outside their enclosure; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **Each single reading's error stays inside half its charge**, the
/// margin [`ee_lines_closest`] claims, over regimes the enclosure test
/// does not sample: coordinates near 1e4, edges up to 1e3 long, ends up
/// to 1e3 lengths off the crossing, φ down to 1e-14. Each reading is the
/// census's own ([`gap_from_ends`], [`reach_from_end`]). Prints the worst
/// ratio of error to charge per regime.
#[test]
fn each_readings_error_stays_inside_its_charge_far_from_the_unit_box() {
    const HALF: f64 = 0.5;
    let mut r = test_utils::fuzz::start("census_lines_closest_charge_ratio");
    let count = test_utils::fuzz::scaled(800);
    for (regime, scale, lmax, far, gmax) in [
        ("unit", 2.0, 3.0, 2.0, 1.0),
        ("coords1e4", 1e4, 3.0, 2.0, 1.0),
        ("coords1e4_long", 1e4, 1e3, 2.0, 1e2),
        ("ends_far", 2.0, 3.0, 100.0, 1.0),
        ("coords1e4_ends_far", 1e4, 30.0, 1000.0, 1e3),
    ] {
        let mut worst = [(0.0f64, String::new()), (0.0, String::new())];
        let mut over = 0usize;
        for _ in 0..count {
            let x = [0, 1, 2].map(|_| r.range(-scale, scale));
            let a = unit(&mut r);
            let phi = r.log_uniform(1e-14, 1.0);
            let b = turned(&mut r, a, phi);
            let off = cross(a, b);
            let g = if r.unit() < 0.3 {
                0.0
            } else {
                r.log_uniform(1e-15, gmax)
            };
            let x_b = add(x, off, g / norm(off));
            let la = r.log_uniform(1e-6, lmax);
            let lb = r.log_uniform(1e-6, lmax);
            let sa = r.range(-far * la, far * la);
            let sb = r.range(-far * lb, far * lb);
            let ea = (add(x, a, -sa), add(x, a, la - sa));
            let eb = (add(x_b, b, -sb), add(x_b, b, lb - sb));
            let exact = Exact::of(ea, eb);
            if exact.nn == BigInt::from(0) {
                continue;
            }
            let [ta, tb] = exact.fractions();
            let real_gap = exact.gap();
            let p = |v: V| Point3::new(v[0], v[1], v[2]);
            let (ga, gb) = (segment((p(ea.0), p(ea.1))), segment((p(eb.0), p(eb.1))));
            let (n, nn, s) = lines_frame(&ga, &gb);
            // A reading's error over its charge, the real value's own few
            // ulps aside: past 1, the enclosure misses it.
            let ratio = |[lo, hi]: [f64; 2], real: f64| {
                let miss = ((lo + hi) / 2.0 - real).abs() - 4.0 * f64::EPSILON * real.abs();
                miss.max(0.0) / ((hi - lo) / 2.0)
            };
            let mut hi = f64::INFINITY;
            for (pp, qq) in [
                (ga.p0, gb.p0),
                (ga.p0, gb.p1),
                (ga.p1, gb.p0),
                (ga.p1, gb.p1),
            ] {
                let read = gap_from_ends(qq - pp, n, s);
                hi = hi.min(read[1]);
                let ratio = ratio(read, real_gap);
                if ratio > worst[0].0 {
                    worst[0] = (ratio, format!("phi {phi:e} g {g:e} la {la:e} sa {sa:e}"));
                }
                over += usize::from(ratio > HALF);
            }
            for (side, (xx, yy, t)) in [(&ga, &gb, ta), (&gb, &ga, tb)].into_iter().enumerate() {
                let w = reach_axis(xx, yy, nn);
                for (k, pp) in [xx.p0, xx.p1].into_iter().enumerate() {
                    let real = t[k] * xx.len;
                    for qq in [yy.p0, yy.p1] {
                        let ratio = ratio(reach_from_end(qq - pp, w, k == 1, hi, s), real);
                        if ratio > worst[1].0 {
                            worst[1] = (
                                ratio,
                                format!(
                                    "side {side} k {k} phi {phi:e} g {g:e} la {la:e} lb {lb:e} sa {sa:e} sb {sb:e}"
                                ),
                            );
                        }
                        over += usize::from(ratio > HALF);
                    }
                }
            }
        }
        println!(
            "[fuzz] census_lines_closest_charge_ratio {regime}: worst gap ratio {:.3} ({}), worst reach ratio {:.3} ({}), over {over}",
            worst[0].0, worst[0].1, worst[1].0, worst[1].1
        );
        assert_eq!(
            over, 0,
            "{regime}: a reading's error exceeded half its charge"
        );
    }
}

/// **An end within the zero of the other's line takes the crossing**, on
/// whichever side of it the lines cross and however far along: two segments
/// at a small angle whose lines cross `2Kε` before `a`'s start, or `2Kε`
/// inside it, each a place along `a` that the start's own cannot tell from
/// the start. Red where the place is what answers.
#[test]
fn a_crossing_beside_an_end_in_the_zero_is_the_ends() {
    let eps = 1e-12;
    let band = Band::new(eps, K * eps).unwrap();
    let x = [0.3, 0.2, 0.1];
    let a = [1.0, 0.0, 0.0];
    for phi in [1e-5, 2e-5, 4e-5] {
        for o in [2.0 * K * eps, -2.0 * K * eps] {
            let b = [phi.cos(), phi.sin(), 0.0];
            let ea = (add(x, a, o), add(x, a, o + 1.0));
            let eb = (add(x, b, -0.5), add(x, b, o + 1.0));
            let inside = Exact::of(ea, eb).fractions()[0][0] > 0.0;
            assert_eq!(inside, o < 0.0, "φ {phi:e} o {o:e}: which side it crosses");
            for (p, q) in [(ea, eb), (eb, ea)] {
                let read = (
                    meets::<f64>(Reader::Chain, p, q, band),
                    meets::<Interval>(Reader::Chain, p, q, band),
                );
                assert_eq!(read, (Some(false), Some(false)), "φ {phi:e} o {o:e}");
            }
        }
    }
}

/// **A crossing beside two near ends is decided from them**: two
/// segments at φ crossing `t` before both their ends, `a` starting a
/// metre back and `b` a centimetre back. Each near end stands `t·φ` off the
/// other's line, twenty bands at the least φ here. The place of the crossing,
/// read off the far starts, carries a rounding over `sin φ` that the band
/// does not hold at every φ. Red where it is what answers.
#[test]
fn a_crossing_beside_two_near_ends_is_decided_from_them() {
    let eps = 1e-12;
    let band = Band::new(eps, K * eps).unwrap();
    let x = [0.3, 0.2, 0.1];
    let a = [1.0, 0.0, 0.0];
    let t = 1e-6;
    let mut undecided = Vec::new();
    for phi in [2e-4, 5e-4, 1e-3] {
        let b = [phi.cos(), phi.sin(), 0.0];
        let ea = (add(x, a, -1.0), add(x, a, t));
        let eb = (add(x, b, -0.01), add(x, b, t));
        let exact = Exact::of(ea, eb);
        let lens = [1.0 + t, 0.01 + t];
        let inside = exact
            .fractions()
            .iter()
            .zip(lens)
            .all(|([from, to], len)| from.min(*to) * len >= 2.0 * K * eps);
        assert!(
            inside && exact.gap() <= eps / 2.0,
            "φ {phi:e}: the real segments cross inside both spans"
        );
        for (p, q) in [(ea, eb), (eb, ea)] {
            let (f, iv) = (
                meets::<f64>(Reader::Chain, p, q, band),
                meets::<Interval>(Reader::Chain, p, q, band),
            );
            if (f, iv) != (Some(true), Some(true)) {
                undecided.push(format!("φ {phi:e}: f64 {f:?}, Interval {iv:?}"));
            }
        }
    }
    assert!(
        undecided.is_empty(),
        "each scalar decides the crossing from the near ends:\n{}",
        undecided.join("\n")
    );
}

/// **Lines two bands apart are read apart at a small angle**: two nearly
/// parallel segments crossing in plan inside both spans, their lines `2Kε`
/// apart, every end at least half a metre from every other. Red where the
/// gap is read as a quotient by the angle's sine, whose rounding is over
/// `2Kε` here.
#[test]
fn lines_two_bands_apart_are_read_apart_at_a_small_angle() {
    let eps = 1e-12;
    let band = Band::new(eps, K * eps).unwrap();
    let x = [0.3, 0.2, 0.1];
    let a = [1.0, 0.0, 0.0];
    let up = [0.0, 0.0, 2.0 * K * eps];
    for phi in [1e-5, 2e-5, 4e-5] {
        let b = [phi.cos(), phi.sin(), 0.0];
        let xb = add(x, up, 1.0);
        let ea = (add(x, a, -1.0), add(x, a, 0.5));
        let eb = (add(xb, b, -0.5), add(xb, b, 1.0));
        let exact = Exact::of(ea, eb);
        let inside = exact
            .fractions()
            .iter()
            .all(|[from, to]| from.min(*to) * 1.5 >= 0.4);
        assert!(
            inside && exact.gap() >= 1.5 * K * eps,
            "φ {phi:e}: the real lines pass over Kε apart inside both spans"
        );
        for (p, q) in [(ea, eb), (eb, ea)] {
            let (f, iv) = (
                meets::<f64>(Reader::Chain, p, q, band),
                meets::<Interval>(Reader::Chain, p, q, band),
            );
            assert_eq!(
                (f, iv),
                (Some(false), Some(false)),
                "φ {phi:e}: apart at both scalars"
            );
        }
    }
}

fn point(v: V) -> Point3<f64> {
    Point3::new(v[0], v[1], v[2])
}

/// Whether two segments no one plane record holds overlap along a length
/// ([`edges_overlap`]).
fn overlap(a: &EdgeGeo<f64>, b: &EdgeGeo<f64>, band: Band) -> Result<bool, Indeterminate> {
    edges_overlap(&Body::new(), a, b, band).map(|span| span.is_some())
}

/// Where the overlap of two segments and the run in their meeting part, in
/// either order: what each answered.
fn part<T: geom::StoresFoot>(ends: [(V, V); 2], band: Band) -> Option<String> {
    let at = |v: V| Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]));
    let [p, q] = ends.map(|(from, to)| segment((at(from), at(to))));
    [(&p, &q), (&q, &p)].into_iter().find_map(|(p, q)| {
        let met = curved::segments_meeting(&Body::new(), p, q, band, &mut Vec::new())
            .map(|met| met.is_some_and(|m| m.overlap));
        let run = edges_overlap(&Body::new(), p, q, band).map(|span| span.is_some());
        let agree = match met {
            Some(met) => run == Ok(met),
            None => run != Ok(true),
        };
        (!agree).then(|| format!("overlap {run:?}, meeting a run {met:?}"))
    })
}

/// **Two edges overlap exactly where their meeting is a run**, in both
/// directions, over segments drawn about every edge of the band: how long
/// they lie beside each other, how far they stand apart and how far one
/// turns from the other, at `f64` and at [`Interval`]. Where the meeting is undecided the overlap may be
/// decided, and is then none.
#[test]
fn two_segments_overlap_exactly_where_their_meeting_is_a_run() {
    let mut r = test_utils::fuzz::start("census_overlap_is_the_run");
    let mut bad = Vec::new();
    for eps in EPS {
        let band = Band::new(eps, K * eps).unwrap();
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let la = r.log_uniform(3.0 * eps, 1e8 * eps);
            let lb = r.log_uniform(3.0 * eps, 1e8 * eps);
            let over = if r.unit() < 0.7 {
                r.log_uniform(0.1 * eps, 1e6 * eps).min(la).min(lb)
            } else {
                r.range(-12.0 * eps, 0.0)
            };
            let phi = (eps / over.max(eps) * r.log_uniform(1e-2, 1e2)).min(0.5);
            let (a, up) = (unit(&mut r), unit(&mut r));
            let x = [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)];
            let b = turned(&mut r, a, phi);
            let b0 = add(
                add(x, a, la - over),
                up,
                r.range(-1.0, 1.0) * r.log_uniform(0.1, 12.0) * eps,
            );
            let ends = [(x, add(x, a, la)), (b0, add(b0, b, lb))];
            let wrong = [part::<f64>(ends, band), part::<Interval>(ends, band)];
            for wrong in wrong.into_iter().flatten() {
                bad.push(format!(
                    "ε {eps:e} la {la:e} lb {lb:e} over {over:e} φ {phi:e}: {wrong}"
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} pairs; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **An end in the band's gap off the other edge leaves a meeting
/// undecided, and no overlap**: an edge standing on another, its foot three
/// zeros off it, square or leaning by four zeros. Leaning, its length along
/// the other is in the gap too, so the chain's overlap is undecided, and the
/// pose of the two lines is what answers. Red where the overlap is read off
/// the meeting.
#[test]
fn an_end_in_the_gap_leaves_no_overlap_undecided() {
    for eps in EPS {
        let band = Band::new(eps, K * eps).unwrap();
        let along = segment((point([0.0; 3]), point([1.0, 0.0, 0.0])));
        for lean in [0.0, 4.0 * eps] {
            let foot = point([0.5, 3.0 * eps, 0.0]);
            let up = segment((foot, point([0.5 + lean, 1.0, 0.0])));
            let met = curved::segments_meeting(&Body::new(), &along, &up, band, &mut Vec::new());
            assert!(met.is_none(), "ε {eps:e}: the meeting is undecided");
            assert_eq!(overlap(&along, &up, band), Ok(false), "ε {eps:e}");
        }
    }
}

/// **Where the table refuses, the chain's overlap can still say that there is
/// none**: two edges, neither longer than a body holds, that meet end to end
/// within the zero, one's end in the band of the other. Red where the
/// table's refusal stands alone.
#[test]
fn a_pair_the_table_refuses_can_still_not_overlap() {
    let mut r = Rng::from_seed(5); // A fixture: which ends stand in the band, fixed.
    for eps in EPS {
        let band = Band::new(eps, K * eps).unwrap();
        let mut settled = 0;
        for _ in 0..40_000 {
            let [la, lb] = [(); 2].map(|()| r.log_uniform(3.0 * eps, 1e8 * eps));
            let turn = (eps / la.min(lb) * r.log_uniform(1e-2, 1e2)).min(1.5);
            let from = [la + r.range(-1.0, 1.0) * eps, r.range(-1.0, 1.0) * eps, 0.0];
            let to = add(from, [turn.cos(), turn.sin(), 0.0], lb);
            let a = segment((point([0.0; 3]), point([la, 0.0, 0.0])));
            let b = segment((point(from), point(to)));
            if curved::segments_share_a_run(&a, &b, band).is_err() {
                settled += usize::from(overlap(&a, &b, band) == Ok(false));
            }
        }
        assert!(
            settled > 0,
            "ε {eps:e}: no pair the table refused read none"
        );
    }
}

/// Two segments that move together: each end's place, and how far it goes
/// as the parameter runs from 0 to 1. `shared`, the first's stop is the
/// second's start, one stored point.
struct Moving {
    ends: [[(V, V); 2]; 2],
    shared: bool,
}

impl Moving {
    fn at<T: Real>(&self, t: T) -> [EdgeGeo<T>; 2] {
        let f = T::from_f64;
        let place = |&(v, go): &(V, V)| {
            Point3::new(
                f(v[0]) + f(go[0]) * t,
                f(v[1]) + f(go[1]) * t,
                f(v[2]) + f(go[2]) * t,
            )
        };
        let mut keys = slotmap::SlotMap::<PointKey, ()>::with_key();
        let [p, q, u, v] = [(); 4].map(|()| keys.insert(()));
        let of = |ends: &[(V, V); 2], points| EdgeGeo {
            points,
            ..segment((place(&ends[0]), place(&ends[1])))
        };
        [
            of(&self.ends[0], [Some(p), Some(q)]),
            of(
                &self.ends[1],
                [Some(if self.shared { q } else { u }), Some(v)],
            ),
        ]
    }

    /// Where the box and one of its members answer differently, in either
    /// order.
    fn part(&self, band: Band) -> Option<String> {
        let read = |over: &dyn Fn(bool) -> Result<bool, Indeterminate>| [over(false), over(true)];
        let [a, b] = self.at(Interval::from_bounds(0.0, 1.0));
        let boxed = read(&|flip| {
            let (a, b) = if flip { (&b, &a) } else { (&a, &b) };
            edges_overlap(&Body::new(), a, b, band).map(|span| span.is_some())
        });
        [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().find_map(|t| {
            let [a, b] = self.at(t);
            let member = read(&|flip| {
                let (a, b) = if flip { (&b, &a) } else { (&a, &b) };
                overlap(a, b, band)
            });
            let differ = |(on_box, on_member): (&Result<bool, _>, &Result<bool, _>)| {
                matches!((on_box, on_member), (Ok(x), Ok(y)) if x != y)
            };
            (boxed.iter().zip(&member))
                .any(differ)
                .then(|| format!("at {t}: the box {boxed:?}, the member {member:?}"))
        })
    }
}

/// A drawn [`Moving`] pair: two segments about every edge of the band, the
/// second's ends moving by up to a few zeros each.
fn moving(r: &mut Rng, eps: f64) -> Moving {
    let la = r.log_uniform(3.0 * eps, 1e8 * eps);
    let lb = r.log_uniform(3.0 * eps, 1e8 * eps);
    let shared = r.unit() < 0.3;
    let over = if shared {
        0.0
    } else {
        r.log_uniform(0.1 * eps, 1e6 * eps).min(la).min(lb)
    };
    let (a, up) = (unit(r), unit(r));
    let x = [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)];
    let near = if shared { la.min(lb) } else { over.max(eps) };
    let phi = (eps / near * r.log_uniform(1e-2, 1e2)).min(0.5);
    // One in two of the pairs that share an end folds back along the first.
    let along = if shared && r.unit() < 0.5 {
        a.map(|v| -v)
    } else {
        a
    };
    let b = turned(r, along, phi);
    let lift = if shared {
        0.0
    } else {
        r.range(-3.0, 3.0) * eps
    };
    let start = add(add(x, a, la - over), up, lift);
    let mut go = || {
        let far = r.log_uniform(1e-3, 3.0) * eps;
        unit(r).map(|v| v * far)
    };
    let (first, stop) = (go(), go());
    let still = [0.0; 3];
    let joint = if shared { first } else { still };
    Moving {
        ends: [
            [(x, still), (add(x, a, la), joint)],
            [(start, first), (add(start, b, lb), stop)],
        ],
        shared,
    }
}

/// **An overlap read over a box is every member's**: where the box answers,
/// no member of it answers otherwise, in either order. Red where a pose
/// that passes an open offset over answers for the box.
#[test]
fn a_box_and_its_members_read_one_overlap() {
    let mut r = test_utils::fuzz::start("census_overlap_over_a_box");
    let mut bad = Vec::new();
    let mut settled = 0;
    for eps in EPS {
        let band = Band::new(eps, K * eps).unwrap();
        for _ in 0..test_utils::fuzz::scaled(3000) {
            let pair = moving(&mut r, eps);
            let [a, b] = pair.at(Interval::from_bounds(0.0, 1.0));
            settled += usize::from(edges_overlap(&Body::new(), &a, &b, band).is_ok());
            if let Some(wrong) = pair.part(band) {
                bad.push(format!(
                    "ε {eps:e} {:?} {}: {wrong}",
                    pair.ends, pair.shared
                ));
            }
        }
    }
    assert!(settled > 500, "the boxes answer: {settled}");
    assert!(
        bad.is_empty(),
        "{} boxes; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **A box that holds a run and a crossing answers neither, and says why on
/// the log**: an edge that starts from half a zero to one and a half off
/// another, over an overlap of a tenth of a millimetre. The pose is a
/// crossing at every member, by the tilt, but where the run is.
#[test]
fn a_box_that_holds_a_run_and_a_crossing_reads_undecided() {
    let eps = 1e-9;
    let band = Band::new(eps, K * eps).unwrap();
    let pair = Moving {
        ends: [
            [([0.0; 3], [0.0; 3]), ([1.0, 0.0, 0.0], [0.0; 3])],
            [
                ([1.0 - 1e-4, 0.5 * eps, 0.0], [0.0, eps, 0.0]),
                ([2.0, 0.5 * eps - 1e-6, 0.0], [0.0, eps, 0.0]),
            ],
        ],
        shared: false,
    };
    for (t, run) in [(0.0, true), (0.25, true), (0.75, false), (1.0, false)] {
        let [a, b] = pair.at(t);
        assert_eq!(overlap(&a, &b, band), Ok(run), "{t}");
    }
    let [a, b] = pair.at(Interval::from_bounds(0.0, 1.0));
    let (read, log) =
        k_stats::detached(|| edges_overlap(&Body::new(), &a, &b, band).map(|s| s.is_some()));
    assert!(read.is_err(), "{read:?}");
    assert!(!log.recorded().escalations.is_empty());
}

/// **What the overlap's reading leaves on the log** (ledger row F54): no
/// verdict, whatever it answers, and where it refuses the escalations it
/// refuses on. Red where the scope is gone, and where it drops the
/// escalations too.
#[test]
fn an_overlaps_reading_logs_its_escalation_and_no_verdict() {
    let eps = 1e-9;
    let band = Band::new(eps, K * eps).unwrap();
    let along = segment((point([0.0; 3]), point([1.0, 0.0, 0.0])));
    // On the line, from `from` to 2 m along it.
    for (from, answer) in [
        (0.5, Some(true)),
        (1.5, Some(false)),
        (1.0 - 5.0 * eps, None),
    ] {
        let next = segment((point([from, 0.0, 0.0]), point([2.0, 0.0, 0.0])));
        let (read, log) = k_stats::detached(|| overlap(&along, &next, band));
        assert_eq!(read.ok(), answer, "{from}");
        let left = log.recorded();
        assert!(left.verdicts.is_empty(), "{from}: {:?}", left.verdicts);
        assert_eq!(left.escalations.is_empty(), answer.is_some(), "{from}");
    }
}

// ===== review lane b probes =====

fn rb_env(name: &str, default: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// A wider draw than `a_pair_far_out`: lengths up to `lmax`, either end of
/// either edge at the crossing, in the band of it, or far past it.
fn rb_pair(r: &mut Rng, eps: f64, far: f64, lmin: f64, lmax: f64) -> ((V, V), (V, V), String) {
    let x = [0, 1, 2].map(|_| r.range(-far, far));
    let a = unit(r);
    let la = r.log_uniform(lmin, lmax);
    let lb = r.log_uniform(lmin, lmax);
    let phi = r.log_uniform(1.02 * K * eps / la.min(lb), 1.5);
    let b = turned(r, a, phi);
    let up = cross(a, b).map(|v| v / phi.sin());
    let mut place = |r: &mut Rng, l: f64| -> (f64, u32) {
        let mode = (r.unit() * 8.0) as u32;
        let s = match mode {
            0 => 0.0,
            1 => l,
            2 => r.range(-3.0, 3.0) * K * eps / phi.sin(),
            3 => l + r.range(-3.0, 3.0) * K * eps / phi.sin(),
            4 => r.range(-3.0, 3.0) * K * eps,
            5 => r.range(-4.0, 5.0) * l,
            _ => r.range(0.0, 1.0) * l,
        };
        (s, mode)
    };
    let (sa, ma) = place(r, la);
    let (sb, mb) = place(r, lb);
    let g = match (r.unit() * 4.0) as u32 {
        0 | 1 => 0.0,
        2 => r.log_uniform(1e-2, 1e2) * eps,
        _ => r.range(0.5, 1.5) * eps,
    };
    let xb = add(x, up, g);
    (
        (add(x, a, -sa), add(x, a, la - sa)),
        (add(xb, b, -sb), add(xb, b, lb - sb)),
        format!("phi {phi:e} la {la:e} lb {lb:e} sa {sa:e}/{ma} sb {sb:e}/{mb} g {g:e}"),
    )
}

/// Each end's exact distance from the other's LINE.
fn rb_line_offs(a: (V, V), b: (V, V)) -> [f64; 4] {
    let off = |p: V, (q0, q1): (V, V)| {
        let (d, e) = (big_sub(q1, q0), big_sub(p, q0));
        let c = big_cross(&e, &d);
        ratio(&big_dot(&c, &c), &(big_dot(&d, &d) << 2148)).sqrt()
    };
    [off(a.0, b), off(a.1, b), off(b.0, a), off(b.1, a)]
}

/// Passes 1 and 2 alone over the four ends: Some(true) a touch found,
/// Some(false) every reading definitely none, None one undecided.
fn rb_ends<T: geom::StoresFoot>(a: (V, V), b: (V, V), band: Band) -> Option<bool> {
    let p = |v: V| Point3::new(v[0], v[1], v[2]).map(T::from_f64);
    let a = (p(a.0), p(a.1));
    let b = (p(b.0), p(b.1));
    let (ea, eb) = (segment(a), segment(b));
    let mut errors = Vec::new();
    let mut undecided = false;
    for (p, q) in [(a.0, b.0), (a.0, b.1), (a.1, b.0), (a.1, b.1)] {
        match gap_zero_reading(
            CensusRead::VertexVertex,
            Margin::norm3(p - q),
            band,
            &mut errors,
        ) {
            Some(Some(_)) => return Some(true),
            Some(None) => {}
            None => undecided = true,
        }
    }
    for (q, e) in [(a.0, &eb), (a.1, &eb), (b.0, &ea), (b.1, &ea)] {
        match on_edge_interior_reading(q, e, band, &mut errors) {
            Some(Some(_)) => return Some(true),
            Some(None) => {}
            None => undecided = true,
        }
    }
    if undecided { None } else { Some(false) }
}

fn rb_whole<T: geom::StoresFoot>(a: (V, V), b: (V, V), band: Band) -> Option<bool> {
    let p = |v: V| Point3::new(v[0], v[1], v[2]).map(T::from_f64);
    line_segments_meet::<T>((p(a.0), p(a.1)), (p(b.0), p(b.1)), band).ok()
}

#[test]
fn rb_probe_wide() {
    let label = "rb_probe_wide";
    let mut r = test_utils::fuzz::start(label);
    let n = rb_env("RB_N", 300.0) as usize;
    let lmin = rb_env("RB_LMIN", 1e-4);
    let lmax = rb_env("RB_LMAX", 100.0);
    let tight = rb_env("RB_TIGHT", 4.0);
    let mut total_bad = 0usize;
    for (eps, far) in [
        (1e-6, 0.0),
        (1e-6, 900.0),
        (1e-9, 1.0),
        (1e-9, 900.0),
        (1e-12, 0.0),
        (1e-12, 1.0),
        (1e-12, 30.0),
        (1e-12, 900.0),
    ] {
        let band = Band::new(eps, K * eps).unwrap();
        let mut said = [[0usize; 4]; 4];
        // refuted (tight slack), refuted (PR slack), order/direction definite flips,
        // order/direction decided-vs-undecided
        let mut bad = [[0usize; 4]; 4];
        let mut whole_bad = [[0usize; 2]; 2];
        let mut whole_said = [[0usize; 3]; 2];
        let mut shown = 0usize;
        let mut shown_lone = 0usize;
        // per scalar: chain undecided; of those passes 1-2 all no; of those at the screen; lost meeting
        let mut lone = [[0usize; 4]; 2];
        let mut idle = [0usize; 2];
        for _ in 0..n {
            let (ea, eb, what) = rb_pair(&mut r, eps, far, lmin, lmax);
            let stands = Stands::of(ea, eb);
            let lines = rb_line_offs(ea, eb);
            let reach = far * 1.8 + 6.0 * lmax;
            let slack_t = 1e-3 * eps + tight * f64::EPSILON * reach;
            let slack_pr = 1e-2 * eps + 8.0 * f64::EPSILON * far;
            let rev = |(p, q): (V, V)| (q, p);
            let orders = [
                (ea, eb),
                (eb, ea),
                (rev(ea), eb),
                (ea, rev(eb)),
                (rev(eb), rev(ea)),
            ];
            let reads: Vec<[Said; 4]> = orders.iter().map(|&(p, q)| four_say(p, q, band)).collect();
            for k in 0..4 {
                for (o, read) in reads.iter().enumerate() {
                    let read = read[k];
                    said[k][read as usize] += 1;
                    // The chain's own contract: Cross needs every end's line
                    // distance past eps, Apart is wrong only where every end's
                    // SEGMENT distance is past K eps and they cross.
                    let mut why = stands.refutes(&read, eps, slack_t);
                    if why.is_none()
                        && read == Said::Cross
                        && lines.iter().any(|&d| d < eps - slack_t)
                    {
                        why = Some("a crossing with an end in the zero of the other's line");
                    }
                    if let Some(why) = why {
                        bad[k][0] += 1;
                        if stands.refutes(&read, eps, slack_pr).is_some() {
                            bad[k][1] += 1;
                        }
                        if shown < 6 {
                            shown += 1;
                            println!(
                                "[rb] BAD reader {k} order {o} eps {eps:e} far {far}: {why}: {what}\n   a {:?}\n   b {:?}\n   ends(seg) {:?} lines {:?} apart {:e} inside {}",
                                orders[o].0,
                                orders[o].1,
                                stands.ends,
                                lines,
                                stands.apart,
                                stands.inside
                            );
                        }
                    }
                }
                let first = reads[0][k];
                let definite = |s: Said| s != Said::Undecided;
                if reads
                    .iter()
                    .any(|x| definite(x[k]) && definite(first) && x[k] != first)
                {
                    bad[k][2] += 1;
                    if shown < 12 {
                        shown += 1;
                        println!(
                            "[rb] FLIP reader {k} eps {eps:e} far {far}: {:?}: {what}\n   a {ea:?}\n   b {eb:?}\n   ends(seg) {:?} lines {:?} apart {:e} inside {}",
                            reads.iter().map(|x| x[k]).collect::<Vec<_>>(),
                            stands.ends,
                            lines,
                            stands.apart,
                            stands.inside
                        );
                    }
                } else if reads.iter().any(|x| x[k] != first) {
                    bad[k][3] += 1;
                }
            }
            // Chain says nothing (undecided or none) while passes 1-2 are all a definite no.
            for (s, (chain, ends)) in [
                (reads[0][0], rb_ends::<f64>(ea, eb, band)),
                (reads[0][1], rb_ends::<Interval>(ea, eb, band)),
            ]
            .into_iter()
            .enumerate()
            {
                if chain == Said::Undecided {
                    lone[s][0] += 1;
                    if ends == Some(false) {
                        lone[s][1] += 1;
                        let screen = {
                            let p = |v: V| Point3::new(v[0], v[1], v[2]);
                            let (sa, sb) =
                                (segment((p(ea.0), p(ea.1))), segment((p(eb.0), p(eb.1))));
                            parallel_reading(&sa, &sb, band, &mut Vec::new()).is_none()
                        };
                        if screen {
                            lone[s][2] += 1;
                        } else if shown_lone < 4 {
                            shown_lone += 1;
                            println!(
                                "[rb] LONE scalar {s} eps {eps:e} far {far}: chain undecided, passes 1-2 all no: {what}\n   a {ea:?}\n   b {eb:?}\n   ends(seg) {:?} lines {:?} apart {:e} inside {}",
                                stands.ends, lines, stands.apart, stands.inside
                            );
                        }
                    }
                }
                if chain == Said::Undecided
                    && !stands.in_the_gap(eps)
                    && !lines.iter().any(|&d| d > 0.99 * eps && d < 1.5 * K * eps)
                {
                    idle[s] += 1;
                    if shown_lone < 8 {
                        shown_lone += 1;
                        println!(
                            "[rb] IDLE scalar {s} eps {eps:e} far {far}: {what}\n   a {ea:?}\n   b {eb:?}\n   ends(seg) {:?} lines {:?} apart {:e} inside {}",
                            stands.ends, lines, stands.apart, stands.inside
                        );
                    }
                }
                if chain == Said::Apart && ends == Some(false) && stands.apart < eps - slack_t {
                    lone[s][3] += 1;
                }
            }
            // The whole reading: passes 1 and 2 beside the chain.
            for (s, got) in [
                rb_whole::<f64>(ea, eb, band),
                rb_whole::<Interval>(ea, eb, band),
            ]
            .into_iter()
            .enumerate()
            {
                match got {
                    Some(true) => {
                        whole_said[s][0] += 1;
                        if stands.apart > K * eps + slack_t {
                            whole_bad[s][0] += 1;
                            if shown < 16 {
                                shown += 1;
                                println!(
                                    "[rb] WHOLE scalar {s} eps {eps:e} far {far}: meets, apart {:e}: {what}\n   a {ea:?}\n   b {eb:?}",
                                    stands.apart
                                );
                            }
                        }
                    }
                    Some(false) => {
                        whole_said[s][1] += 1;
                        if stands.apart < eps - slack_t {
                            whole_bad[s][1] += 1;
                            if shown < 16 {
                                shown += 1;
                                println!(
                                    "[rb] WHOLE scalar {s} eps {eps:e} far {far}: apart, but {:e}: {what}\n   a {ea:?}\n   b {eb:?}\n   ends(seg) {:?} lines {:?} inside {}",
                                    stands.apart, stands.ends, lines, stands.inside
                                );
                            }
                        }
                    }
                    None => whole_said[s][2] += 1,
                }
            }
        }
        println!(
            "[rb] eps {eps:e} far {far} lmax {lmax}: said[cross,run,none,undec] {said:?}\n     bad[tight,pr-slack,flip,decided-vs-undecided] {bad:?}\n     whole said[meet,apart,undec] {whole_said:?} bad[meet-apart, apart-meet] {whole_bad:?}\n     lone[chain-undec, ..and passes1-2 all no, ..of those at screen, LOST] {lone:?} idle(undecided, nothing in band, screen included) {idle:?}"
        );
        total_bad += bad.iter().map(|b| b[0] + b[2]).sum::<usize>()
            + whole_bad.iter().flatten().sum::<usize>();
    }
    assert_eq!(total_bad, 0, "{label}: {}", test_utils::fuzz::replay());
}

/// The PR's T contact (a starts on b's interior, or ends there), lengths
/// up to RB_LMAX: crossings decided, per reader and scalar.
#[test]
fn rb_probe_t() {
    let mut r = test_utils::fuzz::start("rb_probe_t");
    let n = rb_env("RB_N", 2000.0) as usize;
    for lmax in [1.0, 10.0, 100.0] {
        for (eps, far) in [
            (1e-6, 1.0),
            (1e-9, 1.0),
            (1e-9, 900.0),
            (1e-12, 1.0),
            (1e-12, 100.0),
        ] {
            let band = Band::new(eps, K * eps).unwrap();
            let mut cross = [[0usize; 4]; 2];
            let mut shown = 0;
            for _ in 0..n {
                let x = [0, 1, 2].map(|_| r.range(-far, far));
                let a = unit(&mut r);
                let la = r.log_uniform(1e-3, lmax);
                let lb = r.log_uniform(1e-3, lmax);
                let phi = r.log_uniform(3.0 * K * eps / la.min(lb), 1.0);
                let b = turned(&mut r, a, phi);
                let sb = r.range(0.1, 0.9) * lb;
                let eb = (add(x, b, -sb), add(x, b, lb - sb));
                for (which, ea) in [(x, add(x, a, la)), (add(x, a, -la), x)]
                    .into_iter()
                    .enumerate()
                {
                    let stands = Stands::of(ea, eb);
                    if stands.nearest_end() > 0.5 * eps {
                        continue;
                    }
                    for (k, read) in four_say(ea, eb, band).into_iter().enumerate() {
                        if read == Said::Cross {
                            cross[which][k] += 1;
                            if shown < 2 && k == 2 {
                                shown += 1;
                                println!(
                                    "[rbt] table cross at a T: eps {eps:e} far {far} phi {phi:e} la {la:e} lb {lb:e}\n   a {ea:?}\n   b {eb:?}"
                                );
                            }
                        }
                    }
                }
            }
            println!(
                "[rbt] lmax {lmax} eps {eps:e} far {far}: of {n}, crossings read at a T [chain f64, chain iv, table f64, table iv], a's start on b: {:?}, a's far end on b: {:?}",
                cross[0], cross[1]
            );
        }
    }
}
