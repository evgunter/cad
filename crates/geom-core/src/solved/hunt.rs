//! REVIEW PROBE (PR 11211): a randomized hunt over the doors that read a value
//! over a reach, box against members and smaller boxes and reaches, at three
//! bands, and the hand spellings that they replaced at `f64`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use super::{Reach, decide_reaching_signed};
use crate::k_stats::{decide, decide_reported, decide_whether_negative, decide_whether_positive};
use crate::real::Real as _;
use crate::{Band, Decide, Decided, Indeterminate, Interval, Margin, Sign};

crate::decisions! {
    /// The hunt's row.
    enum Hunt { Row }
}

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
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    /// A length about the band: an edge, an ulp off one, or anywhere.
    fn length(&mut self, eps: f64) -> f64 {
        let edges = [0.0, eps, 10.0 * eps, 5.5 * eps, 0.5 * eps, 2.0 * eps, 9.0 * eps, 20.0 * eps];
        let s = if self.pick(2) == 0 { 1.0 } else { -1.0 };
        s * match self.pick(4) {
            0 => edges[self.pick(8)],
            1 => {
                let e = edges[self.pick(8)];
                if self.pick(2) == 0 { e.next_up() } else { e.next_down() }
            }
            2 => self.unit() * 12.0 * eps,
            _ => self.unit() * 60.0 * eps,
        }
    }
}

fn seed() -> u64 {
    let s = std::env::var("HUNT_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64
    });
    eprintln!("HUNT_SEED={s}");
    s
}

const EPS: [f64; 3] = [1e-9, 1e-6, 1.37e-12];

/// `(answer, final)` of a question: 0 the sign, 1 negative?, 2 positive?.
fn ask<T: Decide>(q: usize, v: T, r: Option<f64>, band: Band) -> Result<Sign, bool> {
    let r = r.map(Reach::metres);
    let yes = |s: Sign| move |b: bool| if b { s } else { Sign::Zero };
    match q {
        0 => decide_reaching_signed(Hunt::Row, v, r, band).map_err(|e| e.terminal_sliver),
        1 => decide_whether_negative(Hunt::Row, Margin::of(v), r, band)
            .map(yes(Sign::Negative)).map_err(|e| e.erased().terminal_sliver),
        _ => decide_whether_positive(Hunt::Row, Margin::of(v), r, band)
            .map(yes(Sign::Positive)).map_err(|e| e.erased().terminal_sliver),
    }
}

/// What one number answers: `None` where the band leaves the question open.
fn oracle(q: usize, x: f64, eps: f64) -> Option<Sign> {
    let k = 10.0 * eps;
    let s = if x.abs() <= eps { Some(Sign::Zero) }
        else if x >= k { Some(Sign::Positive) }
        else if x <= -k { Some(Sign::Negative) } else { None };
    match q {
        0 => s,
        1 => if x >= -eps { Some(Sign::Zero) } else if x <= -k { Some(Sign::Negative) } else { None },
        _ => if x <= eps { Some(Sign::Zero) } else if x >= k { Some(Sign::Positive) } else { None },
    }
}

#[test]
fn hunt_box_against_members_and_smaller() {
    let mut rng = Rng(seed());
    let mut n = [[0usize; 3]; 3];
    for round in 0..400_000 {
        let eps = EPS[round % 3];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let a = rng.length(eps);
        let b = match rng.pick(3) { 0 => a, 1 => a + rng.unit() * 4.0 * eps, _ => rng.length(eps) };
        let (lo, hi) = (a.min(b), a.max(b));
        let r = match rng.pick(6) { 0 => None, 1 => Some(0.0), 2 => Some(rng.unit() * 1e3), _ => Some(rng.length(eps).abs()) };
        let far = r.unwrap_or(0.0);
        for q in 0..3 {
            let got = ask(q, Interval::from_bounds(lo, hi), r, band);
            n[q][match got { Ok(_) => 0, Err(true) => 1, Err(false) => 2 }] += 1;
            for i in 0..6 {
                let x = match i { 0 => lo, 1 => hi, _ => (lo + rng.unit() * (hi - lo)).clamp(lo, hi) };
                let y = match rng.pick(3) { 0 => x - far, 1 => x + far, _ => x + (2.0 * rng.unit() - 1.0) * far };
                // A candidate computed here rounds; one an ulp of the sum from
                // an edge says nothing.
                let slack = 4.0 * f64::EPSILON * (far + x.abs());
                let ctx = || format!("q{q} eps {eps:e} [{lo:e}, {hi:e}] r {r:?} x {x:e} y {y:e} got {got:?}");
                match got {
                    // P1 and P3.
                    Ok(s) => {
                        let near = [y - slack, y, y + slack].map(|y| oracle(q, y, eps));
                        assert!(near.contains(&Some(s)), "candidate: {}", ctx());
                        // An end an ulp of the sum from an edge may round over it.
                        let rounds = [x - far, x, x + far].iter().any(|e| {
                            [-10.0 * eps, -eps, eps, 10.0 * eps].iter().any(|g| (e - g).abs() <= slack.max(2.0 * f64::EPSILON * g.abs()))
                        });
                        if !rounds {
                            assert_eq!(ask(q, Interval::from_f64(x), r, band), Ok(s), "member: {}", ctx());
                            assert_eq!(ask(q, x, r, band), Ok(s), "f64 member: {}", ctx());
                        }
                    }
                    // P2, one way: nothing smaller decides.
                    Err(true) => {
                        for small in [None, Some(0.0), Some(far * rng.unit())].into_iter().filter(|s| r.is_some() || s.is_none()) {
                            assert!(ask(q, Interval::from_f64(x), small, band).is_err(), "final: {} {small:?}", ctx());
                        }
                    }
                    Err(false) => {}
                }
            }
            // P2, the other: what is not final has a member that decides.
            if got == Err(false) {
                let k = 10.0 * eps;
                let slack = 4.0 * f64::EPSILON * (far + lo.abs().max(hi.abs()));
                let decides = [lo, hi].iter().any(|&x| oracle(q, x, eps).is_some())
                    || (lo < -eps && hi > eps) || (lo < -k && hi > -k) || (lo < k && hi > k)
                    || [-k, -eps, eps, k].iter().any(|e| (lo - e).abs() <= slack || (hi - e).abs() <= slack);
                assert!(decides, "open, and no member decides: q{q} eps {eps:e} [{lo:e}, {hi:e}] r {r:?}");
            }
        }
    }
    eprintln!("answered/final/open by question: {n:?}");
}

/// Main's `decide_reaching_signed`: `Err(true)` its straddle, with the finality.
fn old_signed<T: Decide>(v: T, r: Option<Reach>, band: Band) -> Result<Sign, (bool, Indeterminate)> {
    let v = Margin::of(v);
    let Some(r) = r else {
        return decide(Hunt::Row, v, band).map_err(|e| (false, e.erased()));
    };
    let lower = decide_reported(Hunt::Row, v.less_reach(r), band).map_err(|e| e.erased());
    if matches!(lower, Ok(Decided { sign: Sign::Positive, .. })) { return Ok(Sign::Positive); }
    let upper = decide_reported(Hunt::Row, v.plus_reach(r), band).map_err(|e| e.erased());
    match (lower, upper) {
        (Ok(l), Ok(u)) if l.sign == u.sign => Ok(l.sign),
        (Ok(l), Ok(u)) => Err((true, crate::k_stats::straddle(Hunt::Row, l, u, band).erased())),
        (l, u) => {
            let m = |x: &Result<Decided, Indeterminate>| match x { Ok(d) => d.margin, Err(e) => e.margin };
            let hull = m(&l).hull(m(&u));
            let diag = match (l.err(), u.err()) {
                (Some(l), Some(u)) if u.terminal_sliver => if l.terminal_sliver { l } else { u },
                (Some(one), _) | (None, Some(one)) => one,
                (None, None) => unreachable!(),
            };
            Err((hull.is_some_and(|h| h.holds_zero()), diag))
        }
    }
}

/// Main's `short_of_end` at an open end.
fn old_open_end<T: Decide>(v: T, r: Option<Reach>, band: Band) -> Option<bool> {
    if let Some(r) = r
        && matches!(decide(Hunt::Row, Margin::of(v).plus_reach(r), band), Ok(Sign::Zero | Sign::Negative)) {
        return Some(false);
    }
    old_signed(v, r, band).ok().map(|s| s == Sign::Positive)
}

/// Main's `within_eps_along`, past its reach-less arm.
fn old_past<T: Decide>(v: T, r: Reach, band: Band) -> Option<bool> {
    let far = decide(Hunt::Row, Margin::of(v).less_reach(r), band).ok()?;
    if far != Sign::Negative { return Some(false); }
    let near = decide(Hunt::Row, Margin::of(v).plus_reach(r), band).ok()?;
    (near == Sign::Negative).then_some(true)
}

fn against_main<T: Decide>(v: T, r: Option<f64>, band: Band, n: &mut [usize; 6], what: &dyn Fn() -> String, point: Option<f64>) {
    let reach = r.map(Reach::metres);
    let (new, old) = (decide_reaching_signed(Hunt::Row, v, reach, band), old_signed(v, reach, band));
    assert_eq!(new.ok(), old.ok(), "signed {}", what());
    if let (Err(new), Err((straddle, _))) = (new, old) {
        n[0] += 1;
        // Claim 7: is `encloses_a_zero` what `Unreached::Straddle` told?
        if new.encloses_a_zero() != straddle { n[1] += 1; if n[1] <= 3 { eprintln!("KIND main straddle={straddle} here={} {}", new.encloses_a_zero(), what()); } }
    }
    let new = decide_whether_positive(Hunt::Row, Margin::of(v), reach, band).ok();
    let old = old_open_end(v, reach, band);
    if new != old {
        n[2] += 1;
        // Only an undecided one is answered, and only off the leg.
        assert!(old.is_none() && new == Some(false), "open end {} old {old:?} new {new:?}", what());
        if let Some(x) = point {
            let far = x + r.unwrap_or(0.0);
            assert!(-10.0 * band.zero() < far && far < -band.zero(), "open end moved elsewhere {}", what());
        }
    }
    if let Some(reach) = reach {
        let new = decide_whether_negative(Hunt::Row, Margin::of(v), Some(reach), band).ok();
        let old = old_past(v, reach, band);
        // `ε − gap` is never past ε: main's site reads no more.
        if new != old {
            n[3] += 1;
            if n[3] <= 3 { eprintln!("PAST old {old:?} new {new:?} {}", what()); }
            assert!(old.is_none(), "past {} old {old:?} new {new:?}", what());
        }
    }
}

#[test]
fn hunt_against_main() {
    let mut rng = Rng(seed());
    let (mut points, mut boxes) = ([0; 6], [0; 6]);
    for round in 0..600_000 {
        let eps = EPS[round % 3];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let v = rng.length(eps);
        let r = match rng.pick(8) { 0 => None, 1 => Some(0.0), 2 => Some(rng.unit() * 1e3), 3 if rng.pick(20) == 0 => Some(f64::INFINITY), _ => Some(rng.length(eps).abs()) };
        against_main(v, r, band, &mut points, &|| format!("eps {eps:e} v {v:e} r {r:?}"), Some(v));
        let w = v + rng.unit() * 6.0 * eps;
        against_main(Interval::from_bounds(v, w), r, band, &mut boxes, &|| format!("eps {eps:e} [{v:e}, {w:e}] r {r:?}"), None);
    }
    eprintln!("refused, kind differs, open end moved, past moved: f64 {points:?} box {boxes:?}");
}

/// The gap site's own argument at `f64`: `ε − gap`, `gap ≥ 0`.
#[test]
fn hunt_gap_site_at_f64_moves_nothing() {
    let mut rng = Rng(seed());
    for round in 0..600_000 {
        let eps = EPS[round % 3];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let (gap, r) = (rng.length(eps).abs(), Reach::metres(rng.length(eps).abs()));
        let v = eps - gap;
        assert_eq!(decide_whether_negative(Hunt::Row, Margin::of(v), Some(r), band).ok(), old_past(v, r, band), "eps {eps:e} gap {gap:e} {r:?}");
    }
}

/// Reaches and values that are no plain number.
#[test]
fn edges() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let inf = f64::INFINITY;
    for q in 0..3 {
        for r in [f64::NAN, inf, -1.0, f64::MAX] {
            eprintln!("q{q} reach {r:e}: f64 {:?} box {:?}", ask(q, 1.0, Some(r), band), ask(q, Interval::from_f64(1.0), Some(r), band));
        }
        for (lo, hi) in [(-inf, inf), (0.0, inf), (1.0, inf), (-inf, -1.0), (-inf, 0.0), (inf, -inf)] {
            let v = Interval::from_bounds(lo, hi);
            eprintln!("q{q} [{lo:e}, {hi:e}]: None {:?} 0 {:?} 1e-9 {:?}", ask(q, v, None, band), ask(q, v, Some(0.0), band), ask(q, v, Some(1e-9), band));
        }
        for v in [inf, -inf, f64::NAN] {
            eprintln!("q{q} f64 {v}: None {:?} 1e-9 {:?}", ask(q, v, None, band), ask(q, v, Some(1e-9), band));
        }
    }
    let empty = Interval::from_f64(-1.0).sqrt();
    let budget = crate::sym::SymBudget { max_terms: 512, max_degree: 32 };
    for q in 0..3 {
        eprintln!("q{q} empty: {:?} {:?}", ask(q, empty, None, band), ask(q, empty, Some(1e-9), band));
        let (told, _) = crate::sym::with_session(budget, || {
            let x = crate::Sym::<Interval>::param_over(
                crate::sym::ParamSymbol::new(test_utils::symbol_id("hunt_box")), Interval::from_bounds(0.0, 1.0), 0.0, 1.0);
            // Identically zero, and wide as an interval; then a value that
            // shares its parameter with its reach.
            let zero = x - x;
            let half = x * crate::Sym::from_f64(0.5);
            let r = half.reach_over();
            let sharing = |v| match q {
                0 => decide_reaching_signed(Hunt::Row, v, Some(r), band).map_err(|e| e.terminal_sliver),
                1 => decide_whether_negative(Hunt::Row, Margin::of(v), Some(r), band).map(|b| if b { Sign::Negative } else { Sign::Zero }).map_err(|e| e.erased().terminal_sliver),
                _ => decide_whether_positive(Hunt::Row, Margin::of(v), Some(r), band).map(|b| if b { Sign::Positive } else { Sign::Zero }).map_err(|e| e.erased().terminal_sliver),
            };
            (ask(q, zero, None, band), ask(q, zero, Some(0.0), band), ask(q, zero, Some(5e-9), band), sharing(x), sharing(x + crate::Sym::from_f64(1.0)))
        });
        eprintln!("q{q} zero by form: None {:?} 0 {:?} 5e-9 {:?}; shared x {:?}, x+1 {:?}", told.0, told.1, told.2, told.3, told.4);
    }
}

/// What the K sink holds of a question that answered.
#[cfg(feature = "probe")]
#[test]
fn samples_of_an_answered_question() {
    use crate::k_stats::{Probe, start_recording, take_samples};
    let band = Band::new(1e-9, 1e-8).unwrap();
    for r in [None, Some(1e-10)] {
        for (what, v) in [("in the band on the other side", -5e-9), ("past it on the other side", -5e-8)] {
            start_recording();
            let got = ask(2, Probe::from_f64(v), r, band);
            eprintln!("reach {r:?}, {what}: answer {got:?}, samples {:?}", take_samples());
        }
    }
}
