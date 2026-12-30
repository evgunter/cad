//! **How far two faces beside one line run at one height, drawn against the exact
//! answer** ([`run_at_one_height`], [`geom_brep::extent::shared_run`]): the
//! outlines' corners say it by a line between two of them.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::wedge_run_rows::{Says, band, edges_say, plates};
use super::*;
use test_utils::fuzz;

test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/wedge_reach.rs",
    "crates/geom-brep/src/extent.rs",
];

/// How far an outline runs from the seam, at heights in order from its foot to
/// its top: a step has one height twice.
type Runs = Vec<(f64, f64)>;

/// The farthest that both run at one height, over what they share of the height
/// in stretches `taller` than that.
fn exact_shared(a: &Runs, b: &Runs, taller: f64) -> f64 {
    let mut most = 0.0_f64;
    for x in a.windows(2) {
        for y in b.windows(2) {
            let (from, to) = (x[0].0.max(y[0].0), x[1].0.min(y[1].0));
            if to - from <= taller {
                continue;
            }
            // No step is so tall: a stretch here rises.
            let at = |[p, q]: [(f64, f64); 2], h: f64| p.1 + (q.1 - p.1) * (h - p.0) / (q.0 - p.0);
            let (x, y) = ([x[0], x[1]], [y[0], y[1]]);
            let part = |h: f64| at(x, h) - at(y, h);
            let (first, last) = (part(from), part(to));
            let mut heights = vec![from, to];
            if first * last < 0.0 {
                heights.push(from + (to - from) * first / (first - last));
            }
            for h in heights {
                most = most.max(at(x, h).min(at(y, h)));
            }
        }
    }
    most
}

/// An outline 1 tall off the seam, stepped and slanted at the heights `cuts`.
fn drawn_runs(draws: &mut fuzz::Rng, cuts: &[f64]) -> Runs {
    let mut runs = Vec::new();
    let mut run = draws.log_uniform(0.02, 2.0);
    for (k, &height) in cuts.iter().enumerate() {
        runs.push((height, run));
        if 0 < k && k + 1 < cuts.len() && draws.below(2) == 0 {
            run = draws.log_uniform(0.02, 2.0);
            runs.push((height, run));
        }
        if draws.below(2) == 0 {
            run = draws.log_uniform(0.02, 2.0);
        }
    }
    runs
}

/// The outline of the face that runs so.
fn outline_of(runs: &Runs) -> Vec<(f64, f64)> {
    let mut outline = vec![(0.0, 0.0)];
    outline.extend(runs.iter().map(|&(height, run)| (run, height)));
    outline.push((0.0, 1.0));
    outline
}

/// Four heights of a seam 1 tall, its ends among them, no two nearer than a
/// tenth.
fn drawn_cuts(draws: &mut fuzz::Rng) -> [f64; 4] {
    let low = draws.range(0.1, 0.4);
    [0.0, low, draws.range(low + 0.1, 0.9), 1.0]
}

/// **Two plates of any stepped and slanted outlines are read by how deep they go
/// into each other where they lie on each other**: past the band there is a
/// crossing, no more than the zero is a rest, and between the two either
/// refuses. Their outlines step at the same heights in half of the draws.
#[test]
fn plates_of_any_outline_are_read_where_both_run() {
    let mut draws = fuzz::start("census::run_at_one_height");
    let wide = band().escalate() / band().zero();
    let mut seen = [0_usize; 3];
    for _ in 0..fuzz::scaled(400) {
        let cuts = drawn_cuts(&mut draws);
        let first = drawn_runs(&mut draws, &cuts);
        let same = draws.below(2) == 0;
        let cuts = if same { cuts } else { drawn_cuts(&mut draws) };
        let second = drawn_runs(&mut draws, &cuts);
        let shared = exact_shared(&first, &second, 0.0);
        let deep = draws.log_uniform(0.1, 100.0);
        let deep = if draws.below(4) == 0 { -deep } else { deep };
        let swapped = draws.below(2) == 0;
        let body = plates(
            &outline_of(&first),
            &outline_of(&second),
            deep / shared,
            swapped,
        );
        let says = edges_say(&body);
        let holds = match says {
            Says::Rest => deep < 1.01,
            Says::Crossing => deep > 0.99 * wide,
            Says::InBand => 0.99 < deep && deep < 1.01 * wide,
        };
        assert!(
            holds,
            "{deep} deep, {says:?}: {first:?} beside {second:?}; {}",
            fuzz::replay()
        );
        seen[says as usize] += 1;
    }
    assert!(
        seen.iter().all(|&n| n > 0),
        "each answer is drawn: {seen:?}"
    );
}

/// [`geom_brep::extent::shared_run`]'s two bounds over outlines at `T`.
fn shared_bounds<T: Decide>(a: &Runs, b: &Runs) -> (T, T) {
    use geom_brep::extent::{RunProfile, shared_run};
    let profile = |runs: &Runs| {
        let lift = |&(height, run): &(f64, f64)| (T::from_f64(height), T::from_f64(run));
        let stretches: Vec<_> = runs
            .windows(2)
            .map(|w| [lift(&w[0]), lift(&w[1])])
            .collect();
        RunProfile {
            below: stretches.clone(),
            above: stretches,
        }
    };
    let run = shared_run(&profile(a), &profile(b), band());
    (run.below().length(), run.above().length())
}

/// **The run that two faces share is held between its two bounds**, at `f64`
/// and at `Interval`, with steps of the two at one height, within the band of each
/// other, and past it. The lesser counts no stretch that the two do not share,
/// and the greater every one taller than the zero.
#[test]
fn the_shared_run_is_between_its_bounds() {
    let zero = band().zero();
    let mut draws = fuzz::start("wedge_reach::shared_run");
    for _ in 0..fuzz::scaled(4000) {
        let cuts = drawn_cuts(&mut draws);
        let first = drawn_runs(&mut draws, &cuts);
        let off = [0.0, draws.log_uniform(0.01, 100.0) * zero][draws.below(2)];
        let other = [cuts[0], cuts[1] + off, cuts[2] - off, cuts[3]];
        let second = drawn_runs(&mut draws, &other);
        let [any, taller] = [0.0, zero].map(|tall| exact_shared(&first, &second, tall));
        let (below, above) = shared_bounds::<f64>(&first, &second);
        let slack = 2.0 * zero;
        assert!(
            below <= any + slack && taller <= above + slack,
            "{below} to {above}, {taller} to {any}: {first:?} beside {second:?}; {}",
            fuzz::replay()
        );
        let (low, high) = shared_bounds::<geom_core::Interval>(&first, &second);
        assert!(
            low.ends().unwrap().lo() <= below && above <= high.ends().unwrap().hi(),
            "{low:?} to {high:?} hold {below} to {above}; {}",
            fuzz::replay()
        );
    }
}
