//! Review probe of PR 11677: a hunt over the margins that can end a leaf, the
//! claim's answers against the rule written out, and the samples a decision
//! leaves. Run with `--features probe,test-support`, and `[tries] [seed]`.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::panic, missing_docs)]

use geom_core::k_stats::{self, Kept, Probe, SampleOutcome, decide, decide_bound, decide_past};
use geom_core::solved::Reach;
use geom_core::sym::{SymBudget, with_session};
use geom_core::test_support::{RawEnds, StandIn};
use geom_core::{
    ArmEnds, Band, Decide, Dual, Held, Indeterminate, Interval, Margin, MarginTerms, ParamSymbol,
    Real, Sign, Sym,
};
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn sign(&mut self) -> f64 {
        if self.next() & 1 == 0 { 1.0 } else { -1.0 }
    }
}

fn ulps(x: f64, n: i32) -> f64 {
    (0..n.abs()).fold(x, |x, _| if n < 0 { x.next_down() } else { x.next_up() })
}

/// A length about the band: on an edge, ulps off it, or anywhere to 3 K eps.
fn length(r: &mut Rng, band: Band) -> f64 {
    let (z, k) = (band.zero(), band.escalate());
    let edge = [z, k, 0.0, 2.0 * z, k - z][r.below(5)];
    let at = match r.below(4) {
        0 => edge,
        1 => ulps(edge, r.below(7) as i32 - 3),
        2 => edge * (1.0 + 1e-7 * (r.unit() - 0.5)),
        _ => 3.0 * k * r.unit(),
    };
    r.sign() * at
}

fn reach(r: &mut Rng, band: Band) -> f64 {
    match r.below(6) {
        0 => 0.0,
        1 => length(r, band).abs(),
        2 => 10f64.powf(-12.0 + 15.0 * r.unit()),
        3 => 1.0,
        _ => 3.0 * band.escalate() * r.unit(),
    }
}

/// The reach margins: name, and the refusal or the answer each question gives.
fn refusal(
    door: usize,
    asked: usize,
    x: Interval,
    room: f64,
    reach: Option<Reach>,
    band: Band,
    scalar: usize,
) -> Result<&'static str, Indeterminate> {
    match scalar {
        0 => at(door, asked, x, room, reach, band),
        1 => at(door, asked, Dual::constant(x), room, reach, band),
        2 => {
            let (lo, hi) = (x.lo(), x.hi());
            let budget = SymBudget {
                max_terms: 64,
                max_degree: 16,
            };
            with_session(budget, || {
                let s = Sym::<Interval>::param_over(ParamSymbol::new(1), x, lo, hi);
                at(door, asked, s, room, reach, band)
            })
            .0
        }
        _ => at(door, asked, x.lo(), room, reach, band),
    }
}

const DOORS: [&str; 8] = [
    "less_reach",
    "plus_reach",
    "floored",
    "less_in",
    "plus_in",
    "either_way",
    "within",
    "less",
];

fn at<T: Decide>(
    door: usize,
    asked: usize,
    x: T,
    room: f64,
    reach: Option<Reach>,
    band: Band,
) -> Result<&'static str, Indeterminate> {
    let m = Margin::of(x);
    let r = reach.unwrap_or(Reach::metres(0.0));
    match door {
        0 => ask(asked, m.less_reach(r), band),
        1 => ask(asked, m.plus_reach(r), band),
        2 => ask(asked, m.less_reach_floored(r), band),
        3 => ask(asked, m.less_reach_in(room, reach), band),
        4 => ask(asked, m.plus_reach_in(room, reach), band),
        5 => ask(asked, m.either_way(reach), band),
        6 => ask(asked, m.within(reach), band),
        _ => ask(asked, m.less(room), band),
    }
}

fn ask<T: Decide, A: MarginTerms>(
    asked: usize,
    m: Margin<T, A>,
    band: Band,
) -> Result<&'static str, Indeterminate> {
    let row = StandIn::Reading;
    match asked {
        0 => decide(row, m, band)
            .map(|s| match s {
                Sign::Positive => "+",
                Sign::Zero => "0",
                Sign::Negative => "-",
            })
            .map_err(|e| e.erased()),
        1 => decide_bound(row, m, band)
            .map(|k| if k == Kept::Holds { "holds" } else { "fails" })
            .map_err(|e| e.erased()),
        _ => decide_past(row, m, band)
            .map(|_| "past or not")
            .map_err(|e| e.erased()),
    }
}

/// Claim 1 and what is left out of claim 2.
fn finality(r: &mut Rng, band: Band, tries: usize) {
    let mut wrong: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut finals: BTreeMap<(usize, usize, usize), usize> = BTreeMap::new();
    let mut lost: BTreeMap<(usize, usize, usize), (usize, f64)> = BTreeMap::new();
    for _ in 0..tries {
        let (a, w) = (length(r, band), length(r, band).abs());
        let (lo, hi) = match r.below(3) {
            0 => (a, a),
            1 => (a, ulps(a, r.below(4) as i32)),
            _ => (a, a + w),
        };
        let reaches = [reach(r, band), reach(r, band)];
        let whole = Reach::metres(reaches[0]);
        let room = length(r, band).abs();
        let whole = (r.below(9) > 0).then_some(whole);
        for scalar in 0..4 {
            if scalar == 3 && lo != hi {
                continue;
            }
            for door in 0..DOORS.len() {
                for asked in 0..3 {
                    // A length read for the band's far edge is a magnitude.
                    if asked == 2 && (lo < 0.0 || ![2, 6].contains(&door)) {
                        continue;
                    }
                    let x = Interval::from_bounds(lo, hi);
                    let Err(e) = refusal(door, asked, x, room, whole, band, scalar) else {
                        continue;
                    };
                    let (z, k) = (band.zero(), band.escalate());
                    if !e.terminal_sliver {
                        // Final by the rule, over the length alone.
                        let below = -k < lo && hi < -z;
                        let alone = below || (asked == 0 && z < lo && hi < k);
                        if [5, 6].contains(&door) && asked < 2 && alone && whole.is_some() {
                            let off = [lo.abs() - z, k - lo.abs(), hi.abs() - z, k - hi.abs()]
                                .into_iter()
                                .fold(f64::INFINITY, f64::min);
                            let at = lost.entry((scalar, door, asked)).or_insert((0, 0.0));
                            *at = (at.0 + 1, at.1.max(off / reaches[0].max(z)));
                        }
                        continue;
                    }
                    *finals.entry((scalar, door, asked)).or_default() += 1;
                    for _ in 0..12 {
                        let part = |r: &mut Rng| match r.below(4) {
                            0 => lo,
                            1 => hi,
                            _ => (lo + (hi - lo) * r.unit()).clamp(lo, hi),
                        };
                        let (p, q) = (part(r), part(r));
                        let (p, q) = if r.below(2) == 0 {
                            (p, p)
                        } else {
                            (p.min(q), p.max(q))
                        };
                        let less = whole.map(|_| {
                            Reach::metres(match r.below(4) {
                                0 => 0.0,
                                1 => reaches[0],
                                2 => reaches[0].min(reaches[1]),
                                _ => reaches[0] * r.unit(),
                            })
                        });
                        // A place with no other candidate on the part.
                        let less = if r.below(5) == 0 && [5, 6].contains(&door) {
                            None
                        } else {
                            less
                        };
                        let sub = Interval::from_bounds(p, q);
                        if let Ok(says) = refusal(door, asked, sub, room, less, band, scalar) {
                            let key = format!("scalar {scalar} {} asked {asked}", DOORS[door]);
                            let what = format!(
                                "[{lo:e}, {hi:e}] under {whole:?} room {room:e} is final; \
                                 [{p:e}, {q:e}] under {less:?} says {says}"
                            );
                            let at = wrong.entry(key).or_insert((0, what));
                            at.0 += 1;
                        }
                    }
                }
            }
        }
    }
    println!("finals (scalar, door, asked): {finals:?}");
    println!(
        "not final, though the length alone is a sliver (count, most off the edge over the reach): {lost:?}"
    );
    println!("final, and a part decides:");
    for (k, (n, what)) in &wrong {
        println!("  {k}: {n}, e.g. {what}");
    }
}

/// Claim 3: the claim over a reach against the rule written out.
fn claims(r: &mut Rng, band: Band, tries: usize) {
    let (z, k) = (band.zero(), band.escalate());
    let (mut n, mut holds, mut fails, mut open, mut wrong) = (0, 0, 0, 0, 0);
    let poison = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for i in 0..tries {
        let a = if i % 40 == 0 {
            poison[r.below(3)]
        } else {
            length(r, band)
        };
        let w = length(r, band).abs();
        let point = r.below(2) == 0 || !a.is_finite();
        let (lo, hi) = if point { (a, a) } else { (a, a + w) };
        let far = match r.below(12) {
            0 => None,
            1 => Some(f64::INFINITY),
            2 => Some(f64::NAN),
            _ => Some(reach(r, band)),
        };
        // The rule: at the nearest and the farthest candidate.
        let says = |lo: f64, hi: f64| {
            if lo.is_nan() || hi.is_nan() {
                None
            } else if lo >= -z {
                Some(Kept::Holds)
            } else if hi <= -k {
                Some(Kept::Fails)
            } else {
                None
            }
        };
        let reach = far.map(Reach::metres);
        let mut check = |what: &str, got: Option<Kept>, sign: Option<Sign>, want: Option<Kept>| {
            n += 1;
            match got {
                Some(Kept::Holds) => holds += 1,
                Some(Kept::Fails) => fails += 1,
                None => open += 1,
            }
            let logged = want.map(|k| {
                if k == Kept::Holds {
                    Sign::Zero
                } else {
                    Sign::Negative
                }
            });
            if got != want || sign != logged {
                wrong += 1;
                if wrong < 20 {
                    println!(
                        "  WRONG {what} [{lo:e}, {hi:e}] under {far:?}: {got:?} {sign:?}, not {want:?}"
                    );
                }
            }
        };
        if point {
            let want = match far {
                None => says(a, a),
                Some(d) if d.is_finite() => says(a - d, a + d),
                Some(_) => None,
            };
            let (got, sign) = logged(Margin::of(a).either_way(reach), band);
            check("f64", got, sign, want);
            // The two old doors' mirror: the claim of the negation.
            let want = match far {
                None => says(-a, -a),
                Some(d) if d.is_finite() => says(-(a + d), -(a - d)),
                Some(_) => None,
            };
            let (got, sign) = logged(Margin::of(-a).either_way(reach), band);
            check("f64 mirrored", got, sign, want);
        }
        if a.is_finite() {
            let x = Interval::from_bounds(lo, hi);
            let ends = |x: Interval| (x.lo(), x.hi());
            let want = match far {
                None => says(lo, hi),
                Some(d) if d.is_finite() => {
                    let d = Interval::from_f64(d);
                    says(ends(x - d).0, ends(x + d).1)
                }
                Some(_) => None,
            };
            let (got, sign) = logged(Margin::of(x).either_way(reach), band);
            check("interval", got, sign, want);
            let (got, sign) = logged(Margin::of(Dual::constant(x)).either_way(reach), band);
            check("dual", got, sign, want);
        }
    }
    println!("claims read: {n} (holds {holds}, fails {fails}, open {open}), wrong {wrong}");
}

fn logged<T: Decide, A: MarginTerms>(m: Margin<T, A>, band: Band) -> (Option<Kept>, Option<Sign>) {
    let (got, log) = k_stats::detached(|| decide_bound(StandIn::Reading, m, band).ok());
    let log = log.recorded();
    assert_eq!(log.verdicts.len() + log.escalations.len(), 1, "one record");
    (got, log.verdicts.first().map(|v| v.sign))
}

/// Claim 6: every kind of margin at the recording scalar, every question.
fn samples(r: &mut Rng, band: Band, tries: usize) {
    let mut wrong: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut n = 0;
    for _ in 0..tries {
        let x = length(r, band);
        let (a, b) = (length(r, band), length(r, band));
        let (lo, hi) = (a.min(b), a.max(b));
        let d = Reach::metres(reach(r, band));
        let p = Probe::from_f64(x);
        let m = Margin::of(p);
        let arm = |x: f64| geom_core::test_support::fixture_lever(x);
        let arms = ArmEnds::new(
            arm(lo.abs().min(hi.abs()) * 1e9),
            arm(lo.abs().max(hi.abs()) * 1e9),
        );
        let mut row = |what: &str, asked: usize, got: (bool, Vec<SampleOutcome>)| {
            n += 1;
            let (answered, left) = got;
            let undecided = |s: &SampleOutcome| {
                matches!(s, SampleOutcome::Indeterminate | SampleOutcome::Invalid)
            };
            let ok = left.len() == 1 && left.iter().all(|s| undecided(s) != answered);
            if !ok {
                let text = format!("x {x:e} [{lo:e}, {hi:e}] {d:?}: answered {answered}, {left:?}");
                wrong
                    .entry(format!("{what} asked {asked}"))
                    .or_insert((0, text))
                    .0 += 1;
            }
        };
        for asked in 0..2 {
            row("of", asked, sampled(asked, m, band));
            row("less", asked, sampled(asked, m.less(lo), band));
            row("less_reach", asked, sampled(asked, m.less_reach(d), band));
            row(
                "floored",
                asked,
                sampled(asked, m.less_reach_floored(d), band),
            );
            row(
                "either_way",
                asked,
                sampled(asked, m.either_way(Some(d)), band),
            );
            row("within", asked, sampled(asked, m.within(Some(d)), band));
            row(
                "less_between",
                asked,
                sampled(asked, m.less_between(lo, hi), band),
            );
            row(
                "between",
                asked,
                sampled(asked, Margin::<Probe>::between(lo, hi), band),
            );
            row(
                "at_least",
                asked,
                sampled(asked, Margin::<Probe>::at_least(lo), band),
            );
            row(
                "levered_between",
                asked,
                sampled(asked, Margin::levered_between(p, arms), band),
            );
            let held = Margin::held(Held::read(p));
            row(
                "upper_bound",
                asked,
                sampled(asked, held.upper_bound(), band),
            );
            let bound = Margin::held(Held::<Probe>::bound(x));
            row(
                "lower_bound",
                asked,
                sampled(asked, bound.lower_bound(), band),
            );
        }
        let far = m.value().abs();
        row(
            "within",
            2,
            sampled(2, Margin::of(far).within(Some(d)), band),
        );
        row("of", 2, sampled(2, Margin::of(far), band));
        let (l, h) = (lo.abs().min(hi.abs()), lo.abs().max(hi.abs()));
        row(
            "between",
            2,
            sampled(2, Margin::<Probe>::between(l, h), band),
        );
    }
    println!("samples read: {n}; an answer beside an undecided sample, or the reverse:");
    for (k, (n, what)) in &wrong {
        println!("  {k}: {n}, e.g. {what}");
    }
}

fn sampled<A: MarginTerms>(
    asked: usize,
    m: Margin<Probe, A>,
    band: Band,
) -> (bool, Vec<SampleOutcome>) {
    // The far-edge question may run off a negative length; its callers owe that.
    let (got, run) = k_stats::detached(|| ask(asked, m, band).is_ok());
    (got, run.samples().iter().map(|s| s.outcome).collect())
}

/// `decide_bound` takes any margin: the claim that a quantity between two
/// bounds is not negative, where every member keeps it.
fn every_margin_holds_a_claim(band: Band) {
    let (z, k) = (band.zero(), band.escalate());
    let x = Interval::from_f64(1.0);
    let arm = |x: f64| geom_core::test_support::fixture_lever(x);
    let arms = |a: f64, b: f64| ArmEnds::new(arm(a), arm(b));
    let show = |what: &str, got: Result<&'static str, Indeterminate>| {
        println!(
            "  {what}: {}",
            got.map_or_else(|e| format!("REFUSED ({e})"), str::to_owned)
        );
    };
    println!("the claim that a length is not negative, of one that no member breaks:");
    show(
        "of [0, 1]",
        ask(1, Margin::of(Interval::from_bounds(0.0, 1.0)), band),
    );
    show(
        "either_way 1 within 1",
        ask(1, Margin::of(x).either_way(Some(Reach::metres(1.0))), band),
    );
    show(
        "less_between 1 - [0, 1]",
        ask(1, Margin::of(x).less_between(0.0, 1.0), band),
    );
    show(
        "at_least(0)",
        ask(1, Margin::<Interval>::at_least(0.0), band),
    );
    show(
        "at_least(3 eps)",
        ask(1, Margin::<Interval>::at_least(3.0 * z), band),
    );
    show(
        "at_least(0) at f64",
        ask(1, Margin::<f64>::at_least(0.0), band),
    );
    show("at_most(1)", ask(1, Margin::<Interval>::at_most(1.0), band));
    show(
        "between(0, 1)",
        ask(1, Margin::<Interval>::between(0.0, 1.0), band),
    );
    show(
        "between(3 eps, 2 K eps)",
        ask(1, Margin::<Interval>::between(3.0 * z, 2.0 * k), band),
    );
    show(
        "levered_between 1 at [0, 1]",
        ask(1, Margin::levered_between(x, arms(0.0, 1.0)), band),
    );
    let held = Held::read(x);
    show(
        "upper_bound of 1",
        ask(1, Margin::held(held).upper_bound(), band),
    );
    let low = Held::<Interval>::bound(0.0);
    show(
        "lower_bound of 0",
        ask(1, Margin::held(low).lower_bound(), band),
    );
}

/// One sign against the rest, by a floor: one answer, and what it leaves.
fn a_floor_that_shows_no_miss(band: Band) {
    println!("a floor that shows no miss:");
    for by in [-20.0, -3.0, -0.5, 0.0, 0.5, 3.0, 20.0] {
        let (got, log) = k_stats::detached(|| {
            k_stats::decide_miss(
                StandIn::Reading,
                Margin::<Interval>::floor(by * band.zero()),
                band,
            )
            .map(|m| matches!(m, k_stats::Miss::Shown(_)))
            .map_err(|_| "refused")
        });
        let signs: Vec<_> = log.recorded().verdicts.iter().map(|v| v.sign).collect();
        println!("  {by} eps: shown {got:?}, on the record {signs:?}");
    }
}

/// A final refusal at `f64`, where a reach that shrinks decides.
fn rounding(band: Band) {
    let z = band.zero();
    let (mut n, mut worst) = (0, 0.0_f64);
    for i in 0..100_000 {
        let x = z * (1.0 - 1e-12 * f64::from(i));
        for d in [1.0, 100.0] {
            let got = ask(0, Margin::of(x).either_way(Some(Reach::metres(d))), band);
            if matches!(got, Err(e) if e.terminal_sliver)
                && ask(0, Margin::of(x).either_way(None), band).is_ok()
            {
                n += 1;
                worst = worst.max((z - x) / z);
            }
        }
    }
    println!(
        "f64: final under 1 m or 100 m, decided with none: {n}, as far as {worst:e} eps inside"
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let tries = args.next().map_or(200_000, |s| s.parse().unwrap());
    let seed = args.next().map_or(1, |s| s.parse().unwrap());
    for eps in [1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        println!("== eps {eps:e}, seed {seed}");
        let mut r = Rng(seed);
        every_margin_holds_a_claim(band);
        a_floor_that_shows_no_miss(band);
        rounding(band);
        claims(&mut r, band, tries);
        samples(&mut r, band, tries / 4);
        finality(&mut r, band, tries / 8);
    }
}
