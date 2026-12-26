//! Review probes of PR 11730 (never merged). Run with `--nocapture`.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use super::*;
use geom_core::{Interval, Real, Tol};

type Boxed = geom_core::Sym<Interval>;
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn c<T: Real>(x: f64) -> T { T::from_f64(x) }
fn over<R>(at: f64, width: f64, f: impl FnOnce(Boxed) -> R) -> R {
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    let (lo, hi) = (at - width, at + width);
    geom_core::sym::with_session(budget, || {
        f(geom_core::Sym::param_over(geom_core::ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi))
    }).0
}
struct Above<T: Real>(Option<Lever<T>>);
impl<T: Real> crate::ReadAbove<T> for Above<T> { fn above(&self) -> Option<Lever<T>> { self.0 } }

#[derive(Clone, Copy, Debug)]
struct Case { size: f64, zero_form: bool, points: (f64, f64), arm: Option<(f64, f64)>, cover: Option<(f64, f64)>, below_only: bool }
#[derive(Debug, Clone, PartialEq)]
struct Got { answer: Result<Magnitude, Indeterminate>, verdicts: Vec<(String, Sign)>, esc: Vec<Indeterminate> }

/// `r` runs about 1; each length is `a + b (r - 1)`.
fn read<T: Decide>(k: &Case, r: T) -> Got {
    let lin = |(a, b): (f64, f64)| geom_core::test_support::fixture_lever(c::<T>(a) + c::<T>(b) * (r - c(1.0)));
    let cover = Above(k.cover.map(lin));
    let mut reach = if k.below_only { crate::ReachBounds::below_only(lin(k.points)) } else { crate::ReachBounds::lazy(lin(k.points), &cover) };
    if let Some(a) = k.arm { reach = reach.folded(lin(a)); }
    let form = || r * c(0.1) + r * c(0.2) - r * c(0.3);
    let zero = |free: &dyn Fn(T) -> T| free(c(0.5)) * form();
    let sine = if k.zero_form { form().abs() } else { (r * c(k.size)).abs() };
    let id = k.zero_form.then_some(&zero as Identity<'_, T>);
    let b = geom_core::k_stats::Bracket::open();
    let answer = touch(sine, id, reach, band());
    let log = b.finish();
    Got { answer, verdicts: log.verdicts.iter().map(|v| (v.predicate.name().to_owned(), v.sign)).collect(),
        esc: log.escalations.iter().map(|e| e.source).collect() }
}

#[test]
fn p1_what_a_refusal_leaves() {
    let e = band().zero();
    let base = Case { size: 0.5 * e, zero_form: false, points: (1.0, 0.0), arm: None, cover: Some((1e3, 0.0)), below_only: false };
    let cases = [
        ("straddle", base),
        ("no bound from above", Case { cover: None, ..base }),
        ("in band below", Case { size: 3.0 * e, ..base }),
        ("in band above", Case { cover: Some((5.0, 0.0)), ..base }),
        ("arm short", Case { arm: Some((0.5, 0.0)), ..base }),
        ("infinite cover", Case { cover: Some((f64::INFINITY, 0.0)), ..base }),
        ("infinite cover, zero form", Case { cover: Some((f64::INFINITY, 0.0)), zero_form: true, ..base }),
        ("zero cover+points", Case { points: (0.0, 0.0), cover: Some((0.0, 0.0)), ..base }),
        ("nan size", Case { size: f64::NAN, ..base }),
    ];
    for (name, k) in cases {
        let show = |lane: &str, g: Got| {
            println!("P1 {name} [{lane}]\n   answer {:?}\n   verdicts {:?}\n   log {:?}\n   returned==logged {:?}", g.answer, g.verdicts, g.esc,
                g.answer.err().map(|a| g.esc.len() == 1 && g.esc[0] == a));
        };
        show("f64", read::<f64>(&k, 1.0));
        show("box 0", over(1.0, 0.0, |r| read(&k, r)));
        show("box 1e-2", over(1.0, 1e-2, |r| read(&k, r)));
        show("box .9", over(1.0, 0.9, |r| read(&k, r)));
    }
}

#[test]
fn p2_a_zero_over_a_box_is_one_at_every_member() {
    let mut rng = test_utils::fuzz::start("r11730-p2");
    let n = 60_000;
    let (mut zeros, mut both, mut partrec, mut parted_ans, mut open_weigh, mut same_log) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let e = band().zero();
    for _ in 0..n {
        let width = 10f64.powf(rng.range(-11.0, -0.5));
        let points = rng.range(0.3, 3.0);
        let slope = |rng: &mut test_utils::fuzz::Rng| rng.range(-1.0, 1.0) * [0.0, 0.2, 1.0][rng.below(3)];
        // an arm about the points, so that the two cross within the box
        let arm = match rng.below(4) { 0 => None, 1 => Some(points + width * rng.range(-1.0, 1.0)), _ => Some(points * 10f64.powf(rng.range(-1.5, 1.5))) };
        let k = Case {
            size: e * 10f64.powf(rng.range(-2.5, 1.5)), zero_form: rng.below(2) == 0,
            points: (points, slope(&mut rng)), arm: arm.map(|a| (a, slope(&mut rng))),
            cover: if rng.below(4) == 0 { None } else { Some((points * 10f64.powf(rng.range(0.0, 1.6)) + width * 3.0, 0.0)) },
            below_only: false,
        };
        let boxed = over(1.0, width, |r| read(&k, r));
        for t in [-1.0, 1.0, rng.range(-1.0, 1.0)] {
            let r = 1.0 + width * t;
            let m = read::<f64>(&k, r);
            if boxed.answer == Ok(Magnitude::Zero) {
                zeros += 1;
                let at = |(a, b): (f64, f64)| a + b * (r - 1.0);
                // the longest the reach can be at this member
                let far = match (k.cover.map(at), k.arm.map(at)) { (Some(x), Some(y)) => x.min(y), (Some(x), None) | (None, Some(x)) => x, (None, None) => panic!("a zero with no bound from above {k:?}") };
                let s = if k.zero_form { 0.0 } else { (r * k.size).abs() };
                assert!(s * far <= e * (1.0 + 1e-9), "UNSOUND {k:?} width {width} t {t}: {s} * {far}");
                if k.arm.is_some_and(|a| (at(a) - at(k.points)).abs() <= width) { open_weigh += 1; }
            }
            match (&boxed.answer, &m.answer) {
                (Ok(a), Ok(b)) => {
                    both += 1;
                    if a != b { parted_ans += 1; println!("ANSWER {k:?} {width} {t}"); }
                    if boxed.verdicts != m.verdicts { partrec += 1; } else { same_log += 1; }
                    assert!(boxed.esc.is_empty() && m.esc.is_empty());
                }
                (Ok(a), Err(b)) => { // a decided box over a member left open
                    println!("BOX DECIDES {a:?}, MEMBER OPEN {b:?} {k:?} {width} {t}");
                }
                _ => {}
            }
        }
    }
    println!("P2 zeros {zeros} (arm within a width of the points {open_weigh}), both {both}, answers part {parted_ans}, records part {partrec}, alike {same_log}");
}
