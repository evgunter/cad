//! Review probe of cuts: walls whose knots lie together, against the same
//! walls on no inner knots.
#![allow(clippy::pedantic, clippy::all, dead_code)]
use super::rv_arc_common::*;
use super::*;

fn seed() -> u64 { std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1) }

/// One plane of a twisted surface through the x axis, `rate` a metre about
/// `mid`, turned on by `off`, sliding by `slide`, on `inner` knots.
pub(super) fn twisted(inner: &[f64], (mid, rate): (f64, f64), off: f64, side: f64, slide: f64) -> Strip {
    let mut k = vec![0.0]; k.extend(inner); k.push(1.0);
    k.sort_by(f64::total_cmp); k.dedup();
    let mut w = Strip::along(&k, [0.0; 3]);
    let (s, co) = off.sin_cos();
    for (step, &u) in w.steps.iter_mut().zip(&k) {
        let z = rate * (u - mid);
        *step = [slide, side * (co - s * z), side * (s + co * z)];
    }
    w
}

pub(super) fn strips(pair: &[Strip; 2], ends: (f64, f64)) -> &'static str {
    name(&Some(read_strips::<f64>(pair, &line([0.0; 3], [1.0, 0.0, 0.0]), ends)))
}

pub(super) fn verdict(truth: &str, got: &str) -> &'static str {
    if got == truth { "same" } else if got == "undecided" { "none" } else if truth == "undecided" { "gained" } else { "WRONG" }
}

/// The exception alone: two knots of each wall, all within the band.
#[test]
fn rv_a_run_inside_the_edge() {
    let e = band().zero();
    for (what, a, b) in [
        ("equal", [0.0, 0.05], [0.0, 0.05]),
        ("wide apart", [0.0, 0.05], [0.9, 0.95]),
        ("half", [0.0, 0.3], [0.5, 0.95]),
        ("nested", [0.0, 0.95], [0.4, 0.5]),
    ] {
        for rate in [1.0, 10.0, 30.0, 100.0, 1000.0] {
            for off in [0.0, 1.2e-8, -1.2e-8, 5e-8, -5e-8] {
                let at = |k: [f64; 2]| k.map(|k| 0.5 + k * e);
                let mk = |x: &[f64], y: &[f64]| [twisted(x, (0.5, rate), 0.0, 1.0, 0.0), twisted(y, (0.5, rate), off, -1.0, 0.0)];
                let truth = strips(&mk(&[], &[]), (0.0, 1.0));
                let got = strips(&mk(&at(a), &at(b)), (0.0, 1.0));
                let v = verdict(truth, got);
                println!("RUN {what} rate {rate} off {off:e}: truth {truth} got {got} {v}");
            }
        }
    }
}

/// Knots drawn together, on lines.
#[test]
fn rv_line_cuts() {
    let mut rng = test_utils::fuzz::pinned("rv_line_cuts", seed());
    let e = band().zero();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for case in 0..6000 {
        let spread = [0.3, 0.9, 3.0, 20.0][rng.below(4)] * e;
        let place = [0.3, 0.5, 0.7][rng.below(3)];
        let mut cluster = |rng: &mut test_utils::fuzz::Rng| -> Vec<f64> {
            (0..rng.below(4)).map(|_| place + spread * rng.range(0.0, 1.0)).collect()
        };
        let (a, b) = (cluster(&mut rng), cluster(&mut rng));
        let mut end = |rng: &mut test_utils::fuzz::Rng, at: f64| at + if rng.below(2) == 0 { 0.0 } else { spread * rng.range(-1.0, 1.0) };
        let ends = match rng.below(3) { 0 => (0.0, 1.0), 1 => (end(&mut rng, 0.3), end(&mut rng, 0.7)), _ => (0.3, 0.7) };
        let rate = rng.log_uniform(1.0, 1000.0);
        let off = match rng.below(3) { 0 => 0.0, 1 => rng.range(1.2e-8, 1e-7), _ => -rng.range(1.2e-8, 1e-7) };
        let slides = [rng.range(-2.0, 2.0), rng.range(-2.0, 2.0)];
        let mk = |x: &[f64], y: &[f64]| [twisted(x, (place, rate), 0.0, 1.0, slides[0]), twisted(y, (place, rate), off, -1.0, slides[1])];
        let truth = strips(&mk(&[], &[]), ends);
        let got = strips(&mk(&a, &b), ends);
        let v = verdict(truth, got);
        let all: Vec<f64> = a.iter().chain(&b).copied().collect();
        let wide = all.iter().fold(f64::MIN, |m, &x| m.max(x)) - all.iter().fold(f64::MAX, |m, &x| m.min(x));
        let run = a.len() == b.len() && a.len() > 1 && wide <= e && (ends == (0.0, 1.0) || place == 0.5);
        *seen.entry(format!("{} {v}", if run { "run" } else { "cut" })).or_default() += 1;
        if v == "WRONG" && shown < 12 {
            shown += 1;
            println!("LINE {} case {case} truth {truth} got {got} rate {rate:.1} off {off:e} ends {ends:?} place {place} a {:?} b {:?}", if run { "run" } else { "cut" },
                a.iter().map(|x| (x - place) / e).collect::<Vec<_>>(), b.iter().map(|x| (x - place) / e).collect::<Vec<_>>());
        }
    }
    println!("LINES {seen:?}");
}

/// Joints drawn together, on arcs, and the edge's ends beside them; the
/// class against the sampled sine, one constant all along.
#[test]
fn rv_arc_cuts() {
    let mut rng = test_utils::fuzz::pinned("rv_arc_cuts", seed());
    let e = band().zero();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for case in 0..3000 {
        let base = rng.range(-3.1, 3.1);
        let near = |rng: &mut test_utils::fuzz::Rng| if rng.below(3) == 0 { 0.0 } else { [0.5, 1.0, 5.0][rng.below(3)] * rng.range(-1.0, 1.0) * e };
        let mut one = draw(&mut rng, 1.0, base, 2, 0.0);
        let shift = near(&mut rng);
        let long = rng.below(2) == 0;
        let mut two = if long { draw(&mut rng, 1.5 + 3.0 * shift, base, 3, 0.0) } else { draw(&mut rng, 1.0, base, 4, 0.0) };
        one.leave[1] = rng.range(-2.0, 2.0);
        two.leave[1] = rng.range(-2.0, 2.0);
        let off = match rng.below(3) { 0 => 0.0, 1 => rng.range(1.2e-8, 1e-7), _ => -rng.range(1.2e-8, 1e-7) };
        let fold = if rng.below(2) == 0 { std::f64::consts::PI } else { 0.0 };
        two.turn = [base + fold + off; 2];
        let ends = match rng.below(4) {
            0 => (0.0, 1.0),
            1 => (0.5 + near(&mut rng), 1.0),
            2 => (0.0, 0.5 + near(&mut rng)),
            _ => (0.1, 0.9),
        };
        let s = [one.at::<f64>(1.0, 0.0), two.at(1.0, 0.0)];
        let (Some(h0), Some(h1)) = (rv_held(&one, &s[0], ends), rv_held(&two, &s[1], ends)) else {
            *seen.entry("unheld".into()).or_default() += 1; continue
        };
        let got = name(&contact_over([(&s[0], Some(&h0)), (&s[1], Some(&h1))], &unit_arc(1.0), ends, unit_arms(), band()));
        let y = sines([&one, &two], &s, 0.5 * (ends.0 + ends.1) + 0.01)[1];
        let truth = if off == 0.0 { "touch" } else if y > 0.0 { "pos" } else { "neg" };
        let v = verdict(truth, got);
        *seen.entry(format!("{} {v}", if off == 0.0 { "touch" } else { "cross" })).or_default() += 1;
        if v != "same" && shown < 12 {
            shown += 1;
            println!("ARC case {case} {v} truth {truth} ({y:e}) got {got} shift {:.2} long {long} ends {ends:?} slides {:?} {:?} weights {:?} {:?}", shift / e, one.leave, two.leave, one.ends, two.ends);
        }
    }
    println!("ARCS {seen:?}");
}
