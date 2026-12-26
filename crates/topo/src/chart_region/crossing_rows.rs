//! **Whether two outline segments cross is read from their ends' places**
//! ([`super::proper_crossings`]), wherever they stand and however small
//! their angle: random pairs, each read as two two-vertex outlines in both
//! orders, at `f64` and at [`Interval`], at ε = 1e-6, 1e-9 and 1e-12
//! (K = 10), every answer checked against the stored ends measured in exact
//! arithmetic.
//!
//! An escalation is never wrong here; a definite wrong answer always is.

// Gated to the reading it checks, and the band and rounding charge it
// decides with.
test_utils::gated_to![
    "crates/topo/src/chart_region.rs",
    "crates/geom-core/src/line2.rs",
    "crates/geom-core/src/ladder.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/k_stats.rs",
];

use geom_core::{Band, Decide, Interval, Point2};
use num_bigint::BigInt;
use test_utils::fuzz::Rng;

use super::{ChartRegionError, proper_crossings};

const K: f64 = 10.0;

type V = (f64, f64);
/// A segment's two ends.
type Segment = (V, V);

/// What the lane says of one pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Cross,
    Touch,
    Nowhere,
    Undecided,
    /// Some walks of the pair cross and some do not.
    Mixed,
}

/// The pair read as two outlines of two vertices each, so every edge pair
/// is the one pair, walked either way.
fn said<T: Decide>(a: Segment, b: Segment, band: Band) -> Said {
    let at = |(x, y): V| Point2::new(T::from_f64(x), T::from_f64(y));
    match proper_crossings(&[at(a.0), at(a.1)], &[at(b.0), at(b.1)], band) {
        Ok(c) if c.is_empty() => Said::Nowhere,
        Ok(c) if c.len() == 4 => Said::Cross,
        Ok(_) => Said::Mixed,
        Err(ChartRegionError::TouchingBoundary) => Said::Touch,
        Err(ChartRegionError::Escalated(_)) => Said::Undecided,
        Err(e) => panic!("{e:?}: a {a:?}, b {b:?}"),
    }
}

/// The exact value of a finite `f64`, in counts of `2⁻¹⁰⁷⁴`.
fn big(x: f64) -> BigInt {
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

/// `n / d`, `d > 0`, to a few ulps.
fn ratio(n: &BigInt, d: &BigInt) -> f64 {
    let head = |x: &BigInt| {
        let shift = x.bits().saturating_sub(62);
        (i64::try_from(x >> shift).unwrap() as f64, shift as i32)
    };
    let ((n, sn), (d, sd)) = (head(n), head(d));
    n / d * 2f64.powi(sn - sd)
}

/// Where one end stands to the other segment, in metres, exactly to a few
/// ulps: off its line (signed), and along it from its start.
fn placed(x: V, (q0, q1): Segment) -> (f64, f64) {
    let s = [big(q1.0) - big(q0.0), big(q1.1) - big(q0.1)];
    let w = [big(x.0) - big(q0.0), big(x.1) - big(q0.1)];
    let ss = &s[0] * &s[0] + &s[1] * &s[1];
    let metres = |n: BigInt| {
        let m = ratio(&(&n * &n), &(&ss << 2148)).sqrt();
        if n < BigInt::from(0) { -m } else { m }
    };
    let side = &s[0] * &w[1] - &s[1] * &w[0];
    let along = &s[0] * &w[0] + &s[1] * &w[1];
    (metres(side), metres(along))
}

/// The two segments as they stand, measured exactly.
struct Stands {
    /// Each end against the other segment, `(off its line, along it)`:
    /// `a`'s two ends, then `b`'s.
    ends: [[(f64, f64); 2]; 2],
    /// `b`'s length, then `a`'s: the segment each row's ends are placed on.
    len: [f64; 2],
}

impl Stands {
    fn of(a: Segment, b: Segment) -> Self {
        let len = |(p, q): Segment| {
            let d = placed(q, (p, q)).1;
            d.abs()
        };
        Self {
            ends: [
                [placed(a.0, b), placed(a.1, b)],
                [placed(b.0, a), placed(b.1, a)],
            ],
            len: [len(b), len(a)],
        }
    }

    /// Whether every end stands strictly off the other's line, on opposite
    /// sides both ways.
    fn crosses(&self) -> bool {
        self.ends.iter().all(|[(s0, _), (s1, _)]| s0 * s1 < 0.0)
    }

    /// The least distance from an end to the other segment.
    fn nearest_end(&self) -> f64 {
        let mut least = f64::INFINITY;
        for (row, len) in self.ends.iter().zip(self.len) {
            for &(side, along) in row {
                let past = (-along).max(along - len).max(0.0);
                least = least.min(side.hypot(past));
            }
        }
        least
    }

    /// Whether some end is within `zero` of the other's line, and between
    /// its ends to `zero`.
    fn an_end_on_the_other(&self, zero: f64) -> bool {
        self.ends.iter().zip(self.len).any(|(row, len)| {
            row.iter()
                .any(|&(side, along)| side.abs() <= zero && -zero <= along && along <= len + zero)
        })
    }

    /// The least distance of an end from the other's line.
    fn least_side(&self) -> f64 {
        self.ends
            .iter()
            .flatten()
            .map(|(side, _)| side.abs())
            .fold(f64::INFINITY, f64::min)
    }

    /// Why `said` cannot be what these segments say, to `slack` of
    /// rounding: a crossing with an end within the band of the other's line
    /// or none there, a touch with no end on the other, segments apart that
    /// meet or come within the band.
    fn refutes(&self, said: Said, eps: f64, slack: f64) -> Option<&'static str> {
        let band = K * eps - slack;
        match said {
            Said::Mixed => Some("some walks of the one pair cross and some do not"),
            Said::Cross if !self.crosses() => Some("a crossing where they do not cross"),
            Said::Cross if self.least_side() < band => {
                Some("a crossing with an end within the band of the other's line")
            }
            Said::Touch if !self.an_end_on_the_other(eps + slack) => {
                Some("a touch with no end on the other")
            }
            Said::Nowhere if self.crosses() => Some("apart where they cross"),
            Said::Nowhere if self.nearest_end() < band => Some("apart within the band"),
            _ => None,
        }
    }
}

fn rotated((x, y): V, phi: f64) -> V {
    let (s, c) = phi.sin_cos();
    (x * c - y * s, x * s + y * c)
}

fn add((x, y): V, (dx, dy): V, k: f64) -> V {
    (x + dx * k, y + dy * k)
}

/// Either way round.
fn either(r: &mut Rng, (p, q): Segment) -> Segment {
    if r.unit() < 0.5 { (p, q) } else { (q, p) }
}

/// A pair as [`the_ends_places_decide_a_crossing_across_the_box`] draws it:
/// `a` starts on `b`'s line, about the band of it, or anywhere along, at a
/// drawn share of `b`'s length, `b` moved off by a gap or not, at an angle
/// down to three bands over the shorter length, each up to `long`, every
/// end rounded where it lies, up to `far` out.
fn a_pair_far_out(r: &mut Rng, eps: f64, far: f64, long: f64) -> (Segment, Segment) {
    let x = (r.range(-far, far), r.range(-far, far));
    let a = rotated((1.0, 0.0), r.range(0.0, std::f64::consts::TAU));
    let la = r.log_uniform(1e-3, long);
    let lb = r.log_uniform(1e-3, long);
    let phi = r.log_uniform(3.0 * K * eps / la.min(lb), 1.0);
    let b = rotated(a, if r.unit() < 0.5 { phi } else { -phi });
    let sb = r.range(0.0, 1.0) * lb;
    let sa = match r.below(4) {
        0 => 0.0,
        1 => r.range(-3.0, 3.0) * K * eps / phi.sin(),
        2 => r.range(-3.0, 3.0) * K * eps,
        _ => r.range(-0.5, 1.5) * la,
    };
    let g = if r.unit() < 0.7 {
        0.0
    } else {
        r.log_uniform(1e-2, 1e2) * eps * if r.unit() < 0.5 { 1.0 } else { -1.0 }
    };
    let xb = add(x, rotated(b, std::f64::consts::FRAC_PI_2), g);
    let ea = either(r, (add(x, a, -sa), add(x, a, la - sa)));
    let eb = either(r, (add(xb, b, -sb), add(xb, b, lb - sb)));
    (ea, eb)
}

/// The four answers for a pair: at `f64` and Interval, in both orders.
fn four_say(a: Segment, b: Segment, band: Band) -> [Said; 4] {
    [
        said::<f64>(a, b, band),
        said::<Interval>(a, b, band),
        said::<f64>(b, a, band),
        said::<Interval>(b, a, band),
    ]
}

/// **Whether two segments cross is decided from their ends' places,
/// wherever they stand and however small their angle.** Pairs up to 900 m
/// out and down to three bands of tilt over the shorter one, touching at an
/// end, near one, or neither, against the stored ends in exact arithmetic:
/// no answer is one the segments refute ([`Stands::refutes`]), at either
/// scalar, in either order.
#[test]
fn the_ends_places_decide_a_crossing_across_the_box() {
    let label = "chart_region_segment_places";
    let mut r = test_utils::fuzz::start(label);
    let mut bad = Vec::new();
    for (eps, far, long) in [
        (1e-6, 900.0, 1.0),
        (1e-9, 30.0, 1.0),
        (1e-9, 900.0, 1.0),
        (1e-12, 1.0, 1.0),
        (1e-12, 100.0, 1.0),
    ] {
        let band = Band::new(eps, K * eps).unwrap();
        let slack = 1e-2 * eps + 8.0 * f64::EPSILON * far;
        // [cross, touch, apart, undecided], all four readings together.
        let mut counts = [0usize; 5];
        for _ in 0..test_utils::fuzz::scaled(60) {
            let (a, b) = a_pair_far_out(&mut r, eps, far, long);
            let stands = Stands::of(a, b);
            for read in four_say(a, b, band) {
                counts[read as usize] += 1;
                if let Some(why) = stands.refutes(read, eps, slack) {
                    bad.push(format!(
                        "ε {eps:e} far {far}: {why}: {read:?}: a {a:?}, b {b:?}"
                    ));
                }
            }
        }
        println!(
            "[fuzz] {label} at ε {eps:e}, {far} m out: [cross, touch, apart, undecided, mixed] {counts:?}"
        );
        let [cross, touch, apart, undecided, _] = counts;
        assert!(
            cross > 0 && touch > 0 && apart > 0 && undecided < cross + touch + apart,
            "{label} at ε {eps:e}, {far} m out: too few settled: {counts:?}"
        );
    }
    assert!(
        bad.is_empty(),
        "{label}: {} wrong; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// **A T contact at a small angle is a touch**, the row's table redrawn
/// through the lane: `a` starts on `b`'s interior, to its coordinates'
/// rounding, at an angle down to thirty bands over the shorter length,
/// segments of 1 mm to 1 m, up to the table's distance out. Neither a
/// crossing nor apart, at either scalar, in either order.
#[test]
fn a_t_contact_at_a_small_angle_is_a_touch() {
    let label = "chart_region_t_contacts";
    let mut r = test_utils::fuzz::start(label);
    let mut bad = Vec::new();
    for (eps, far) in [
        (1e-6, 900.0),
        (1e-9, 30.0),
        (1e-9, 900.0),
        (1e-12, 1.0),
        (1e-12, 100.0),
    ] {
        let band = Band::new(eps, K * eps).unwrap();
        let mut counts = [0usize; 5];
        let mut dropped = 0usize;
        for _ in 0..test_utils::fuzz::scaled(60) {
            let x = (r.range(-far, far), r.range(-far, far));
            let a = rotated((1.0, 0.0), r.range(0.0, std::f64::consts::TAU));
            let (la, lb) = (r.log_uniform(1e-3, 1.0), r.log_uniform(1e-3, 1.0));
            let phi = r.log_uniform(30.0 * K * eps / la.min(lb), 1.0);
            let b = rotated(a, if r.unit() < 0.5 { phi } else { -phi });
            let sb = r.range(0.0, 1.0) * lb;
            let ea = either(&mut r, (x, add(x, a, la)));
            let eb = either(&mut r, (add(x, b, -sb), add(x, b, lb - sb)));
            let stands = Stands::of(ea, eb);
            if !stands.an_end_on_the_other(eps / 2.0) {
                dropped += 1;
                continue;
            }
            for read in four_say(ea, eb, band) {
                counts[read as usize] += 1;
                if matches!(read, Said::Cross | Said::Nowhere | Said::Mixed) {
                    bad.push(format!("ε {eps:e} far {far}: {read:?}: a {ea:?}, b {eb:?}"));
                }
            }
        }
        println!(
            "[fuzz] {label} at ε {eps:e}, {far} m out: [cross, touch, apart, undecided, \
             mixed] {counts:?}; {dropped} dropped"
        );
    }
    assert!(
        bad.is_empty(),
        "{label}: {} wrong; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
}

/// Each segment either way round, in both orders ([`four_say`] reads both).
fn every_way(a: Segment, b: Segment) -> [(Segment, Segment); 4] {
    let back = |(p, q): Segment| (q, p);
    [(a, b), (back(a), b), (a, back(b)), (back(a), back(b))]
}

/// **A T contact that a quotient by the sine read across or apart is a
/// touch**, written down: the first nine drawn as in
/// [`a_t_contact_at_a_small_angle_is_a_touch`], `a` starting on `b`'s
/// interior, where the crossing's place, a quotient by the sine of their
/// angle that the ends' rounding moves, was read at `f64` as a crossing or
/// apart. The last starts half a zero off a hundred-metre `b`, at an angle
/// whose sine is a number under `Kε`, and crosses it a tenth of a metre
/// along, which that place read as a crossing at any scalar. Red where a
/// crossing's place answers.
#[test]
fn a_t_contact_a_quotient_misread_is_a_touch() {
    #[rustfmt::skip]
    let pairs: [(f64, Segment, Segment); 10] = [
        (1e-9, ((870.8389828835825, 254.3003230904626), (870.8868852968038, 254.8735868842156)), ((870.7991798658647, 253.82398395955292), (870.8710194600226, 254.68371801511458))),
        (1e-9, ((-558.0190298777965, 43.51178231358483), (-558.0165523628135, 42.57311686474389)), ((-558.0192042708171, 43.5778976369831), (-558.0185828168409, 43.342293996017005))),
        (1e-9, ((760.5285712587602, 839.58323090003), (759.6969426338112, 839.4787665982906)), ((760.611680547516, 839.5936704826998), (760.3250159065394, 839.5576617613788))),
        (1e-12, ((-0.9852586231168332, 0.8397917608840588), (-0.9865843290497861, 0.8277662639508966)), ((-0.9839015724456613, 0.8521014490962964), (-0.9860097050587251, 0.8329787621339477))),
        (1e-12, ((-0.6641732858051173, 0.9498544244575775), (-0.6652559180860695, 0.950100634800239)), ((-0.6430872617024328, 0.9450590652265154), (-0.6840589959551823, 0.954376809676809))),
        (1e-12, ((0.2510024077932891, -0.9959061518057166), (0.2533845886293663, -0.9946448960179732)), ((0.25043978444313447, -0.9962040354990654), (0.25146059019894096, -0.9956635648828924))),
        (1e-12, ((-35.60076439583926, -3.034709484070291), (-35.518309895808855, -2.989918043494018)), ((-35.95472534565153, -3.226989911450036), (-35.47879155992012, -2.968450793580022))),
        (1e-12, ((-29.902720254281817, -95.00842731088103), (-29.4884770793801, -94.28715901309283)), ((-29.90326646160937, -95.00937835352077), (-29.90250041137022, -95.00804452586071))),
        (1e-12, ((76.3117457638526, 81.8409778025906), (76.32178475893481, 81.84318012344126)), ((76.25545725866579, 81.82862941262377), (76.36617245861608, 81.85291775461658))),
        (1e-6, ((0.0, -5e-7), (100.0, 5e-4)), ((-50.0, 0.0), (50.0, 0.0))),
    ];
    for (i, (eps, a, b)) in pairs.into_iter().enumerate() {
        let band = Band::new(eps, K * eps).unwrap();
        assert!(
            Stands::of(a, b).an_end_on_the_other(eps / 2.0),
            "pair {i}: an end touches"
        );
        for (p, q) in every_way(a, b) {
            assert_eq!(
                four_say(p, q, band),
                [Said::Touch; 4],
                "pair {i}: a {p:?}, b {q:?}"
            );
        }
    }
}

/// **A touch reads past an end in the band**: `a` starts on `b`'s interior
/// and leaves it at an angle of `10ε`, so `b`'s nearer end stands `5ε` off
/// `a`'s line. That end's side is in the band, and the touch answers all
/// the same. Red where every end's side must be decided before an end on
/// the other answers.
#[test]
fn a_touch_reads_past_an_end_in_the_band() {
    for eps in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(eps, K * eps).unwrap();
        let phi = 10.0 * eps;
        let a = ((0.5, 0.0), (0.5 + 2.0 * phi.cos(), 2.0 * phi.sin()));
        let b = ((-1.0, 0.0), (1.0, 0.0));
        for (p, q) in every_way(a, b) {
            assert_eq!(
                four_say(p, q, band),
                [Said::Touch; 4],
                "ε {eps:e}: a {p:?}, b {q:?}"
            );
        }
    }
}
