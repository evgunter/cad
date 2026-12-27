//! **Whether two straight edges meet, and whether they share a run, drawn over
//! boxes and read at their members** ([`ee_meeting`], [`parallel_overlap`]).

#![allow(clippy::unwrap_used)]

// Gated to the readings it checks, and the band and enclosures they decide
// with.
test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/geom-core/src/one_line.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/k_stats.rs",
];

use geom_core::Tol;
use test_utils::fuzz;

use super::two_edges_asked_once_rows::{over_at, still};
use super::*;

/// The least length of an edge of the pair over `±half`.
fn shortest([from, to]: &[[(f64, f64); 3]; 2], half: f64) -> f64 {
    let chord = [0, 1, 2].map(|i| (to[i].0 - from[i].0, to[i].1 - from[i].1));
    let dot = |f: fn(&(f64, f64)) -> f64, g: fn(&(f64, f64)) -> f64| -> f64 {
        chord.iter().map(|c| f(c) * g(c)).sum()
    };
    let turn = dot(|c| c.1, |c| c.1);
    let at = if turn > 0.0 {
        (-dot(|c| c.0, |c| c.1) / turn).clamp(-half, half)
    } else {
        0.0
    };
    let square: f64 = chord.iter().map(|c| (c.0 + c.1 * at).powi(2)).sum();
    square.sqrt()
}

/// **Over a box each question is answered as at its members**: pairs
/// drawn crossing, beside each other, on one line and apart, any of their
/// coordinates moving, over boxes from a hundredth of the zero to the
/// edges' own lengths. In one draw of two an edge shortens over the box to
/// a length drawn over decades, so what is read off its direction is open
/// while no member's direction is in doubt.
///
/// That a box answers beside an open screen, by each of the ways it can, is
/// what the fixtures of [`two_edges_asked_once_rows`] hold.
#[test]
fn two_drawn_edges_are_read_over_a_box_as_at_its_members() {
    let mut rng = fuzz::start("census::two_edges_fuzz");
    let band = Band::linear(Tol::witness()).unwrap();
    let zero = band.zero();
    for k in 0..fuzz::scaled(4000) {
        let flat = rng.below(2) == 0;
        let mut pair = [[[(0.0, 0.0); 3]; 2]; 2];
        for c in pair.as_flattened_mut().as_flattened_mut() {
            c.0 = f64::from(u8::try_from(rng.below(5)).unwrap()) / 4.0;
            if rng.below(6) == 0 {
                c.1 = [1.0, -1.0, 0.5][rng.below(3)];
            }
        }
        if flat {
            for end in pair.as_flattened_mut() {
                end[2] = (0.0, 0.0);
            }
        }
        if rng.below(3) == 0 {
            // The second square to the first, or nearly on its line, its
            // two ends moving along it.
            let place = |k: usize| f64::from(u8::try_from(k).unwrap()) / 4.0 - 0.5;
            let (x, side) = (place(rng.below(8)), place(rng.below(5)));
            let end = |rng: &mut fuzz::Rng| {
                let speed = [1.0, -1.0, 0.0][rng.below(3)];
                let along = (place(rng.below(9)), speed);
                let up = (if flat { 0.0 } else { side }, 0.0);
                [(x, 0.0), along, up]
            };
            pair = [
                [still([0.0, 0.0, 0.0]), still([1.0, 0.0, 0.0])],
                [end(&mut rng), end(&mut rng)],
            ];
        }
        let mut half = 10f64.powf(rng.range(zero.log10() - 2.0, 0.3));
        if rng.below(2) == 0 {
            // The box in which an edge comes down to a drawn length.
            let left = 10f64.powf(rng.range(zero.log10() + 2.0, -0.5));
            let shrinks = |h: f64| pair.iter().any(|edge| shortest(edge, h) < left);
            if shrinks(2.0) {
                let (mut lo, mut hi) = (0.0, 2.0);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if shrinks(mid) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                half = lo;
            }
        }
        if pair.iter().any(|edge| shortest(edge, half) < 50.0 * zero) {
            continue;
        }
        let label = format!("draw {k}: {pair:?} over ±{half:e}");
        for pair in [pair, [pair[1], pair[0]]] {
            over_at(band, &pair, (0.0, half), &label);
        }
    }
}
