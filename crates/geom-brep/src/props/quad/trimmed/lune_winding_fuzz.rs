//! The counterexample search for [`super::ImagePiece::lune_winding`]:
//! trim images nobody chose, cut into pieces, and each piece's arc
//! closed by its chord wound about points in its hull, by counting. In a
//! file of its own so the per-file gate can skip the sweep without
//! skipping `trimmed`'s deterministic rows.

#![allow(clippy::unwrap_used)]

test_utils::gated_to![
    "crates/geom-brep/src/props/quad/trimmed.rs",
    "crates/geom-brep/src/props/quad/trimmed/",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/interval/",
    "crates/geom-core/src/spline/",
];

use super::{RPt2, TrimPiece, image_cuts, image_pieces};
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use test_utils::fuzz::Rng;

/// The signed times the closed polyline through `points` winds `(x, y)`:
/// its upward crossings of the ray to the right of the point less its
/// downward ones.
pub(super) fn winds(points: &[(f64, f64)], (x, y): (f64, f64)) -> i32 {
    let mut count = 0;
    for (k, &a) in points.iter().enumerate() {
        let b = points[(k + 1) % points.len()];
        if (a.1 > y) == (b.1 > y) {
            continue;
        }
        let side = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        if b.1 > a.1 && side > 0.0 {
            count += 1;
        } else if b.1 < a.1 && side < 0.0 {
            count -= 1;
        }
    }
    count
}

/// The B-spline's point at `t`, by de Boor's recursion.
pub(super) fn point_at(knots: &[f64], p: usize, control: &[(f64, f64)], t: f64) -> (f64, f64) {
    let last = control.len() - 1;
    let span = (p..=last).rev().find(|&i| knots[i] <= t).unwrap_or(p);
    let mut d: Vec<(f64, f64)> = control[span - p..=span].to_vec();
    for r in 1..=p {
        for j in (r..=p).rev() {
            let i = span - p + j;
            let (lo, hi) = (knots[i], knots[i + p + 1 - r]);
            let s = (t - lo) / (hi - lo);
            d[j] = (
                (1.0 - s) * d[j - 1].0 + s * d[j].0,
                (1.0 - s) * d[j - 1].1 + s * d[j].1,
            );
        }
    }
    d[p]
}

/// Control points of one of five kinds: anywhere in the unit square; on
/// a coarse lattice, so legs of no advance and repeated points are
/// common; back and forth along a line, so the runs are many; round a
/// centre, so the arc winds; and up and down across the middle of the
/// segment joining the ends, no leg advancing more than `fat`, the
/// brackets' width, so their signs are not certified.
fn control(rng: &mut Rng, n: usize, fat: f64) -> Vec<(f64, f64)> {
    let kind = rng.below(5);
    let turn = rng.range(0.5, 2.5) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    let mut points: Vec<(f64, f64)> = (0..n)
        .map(|i| match kind {
            0 => (rng.unit(), rng.unit()),
            1 => (rng.below(4) as f64 / 3.0, rng.below(4) as f64 / 3.0),
            2 => {
                let along = rng.unit();
                (along, 0.4 * along + 0.1 * rng.unit())
            }
            3 if i == 0 => (0.0, 0.0),
            3 if i == n - 1 => (1.0, 0.0),
            3 => (0.5 + 0.5 * fat * rng.range(-1.0, 1.0), rng.unit()),
            _ => {
                let angle = turn * i as f64;
                let r = rng.range(0.3, 0.6);
                (0.5 + r * angle.cos(), 0.5 + r * angle.sin())
            }
        })
        .collect();
    if rng.below(3) == 0 {
        points[n - 1] = points[0];
    }
    points
}

/// **No piece's lune winds a point more often than its factor says.** An
/// image of degree 1 to 5 over up to 13 spans, some knots repeated,
/// closed in a third of the draws, half of them with brackets the true
/// control points lie anywhere in, is cut into one to four pieces
/// ([`image_pieces`]), so a piece spans several knots. The curve is
/// sampled on each piece's own range into an inscribed polyline, which
/// crosses no line more often than the arc does, closed by its chord, and
/// wound about points of its box and between its own, by counting ([`winds`]).
///
/// The factor is never past `⌈legs/2⌉`, the piece's control legs, and the
/// degree is no such cap: some piece over several spans winds a point
/// more than `⌈p/2⌉` times.
///
/// Red against the factor `1` for every piece, against `⌊R/2⌋` where the
/// piece has a chord, and against an advance of no certified sign
/// counted as none (which `the_winding_factor_is_attained` holds on a
/// fixed piece at every seed).
#[test]
fn no_piece_winds_a_point_more_than_its_factor() {
    let mut rng = test_utils::fuzz::start("trim_lune_winding");
    let mut past_the_degree = 0usize;
    for case in 0..test_utils::fuzz::scaled(1000) {
        let p = 1 + rng.below(5);
        let mut knots = vec![0.0; p + 1];
        let mut interior: Vec<f64> = Vec::new();
        for _ in 0..rng.below(13) {
            let at = rng.range(0.01, 0.99);
            let copies = if rng.below(4) == 0 {
                1 + rng.below(p)
            } else {
                1
            };
            interior.extend(core::iter::repeat_n(at, copies));
        }
        interior.sort_by(f64::total_cmp);
        knots.extend(interior);
        knots.extend(core::iter::repeat_n(1.0, p + 1));
        let kv = KnotVector::clamped(knots.clone(), p).unwrap();
        let n = kv.control_count();
        let fat = if rng.below(2) == 0 {
            0.0
        } else {
            rng.log_uniform(1e-12, 1e-2)
        };
        let truth = control(&mut rng, n, fat);
        let bracketed: Vec<RPt2> = truth
            .iter()
            .map(|q| {
                let mut around =
                    |x: f64| Interval::from_bounds(x - fat * rng.unit(), x + fat * rng.unit());
                (around(q.0), around(q.1))
            })
            .collect();
        let img = TrimPiece::new(kv.clone(), bracketed, vec![1.0; n]).unwrap();
        let m = 1 + rng.below(4);
        let mut ends = vec![0.0];
        ends.extend(image_cuts(&img, m));
        ends.push(1.0);
        for (piece, range) in image_pieces(&img, m).unwrap().iter().zip(ends.windows(2)) {
            let samples = 160;
            let arc: Vec<(f64, f64)> = (0..=samples)
                .map(|i| {
                    let t = range[0] + (range[1] - range[0]) * f64::from(i) / f64::from(samples);
                    point_at(&knots, p, &truth, t.min(range[1]))
                })
                .collect();
            let (lo, hi) = arc.iter().fold(
                ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)),
                |(lo, hi), q| {
                    (
                        (lo.0.min(q.0), lo.1.min(q.1)),
                        (hi.0.max(q.0), hi.1.max(q.1)),
                    )
                },
            );
            let factor = piece.lune_winding();
            let legs = piece.len() - 1;
            assert!(
                factor <= legs.div_ceil(2) as f64,
                "case {case}: {legs} legs, a factor of {factor}; {}",
                test_utils::fuzz::replay()
            );
            for draw in 0..40 {
                let at = if draw % 2 == 0 {
                    // Padded, so a flat arc's box has room off the arc.
                    (
                        rng.range(lo.0 - 0.01, hi.0 + 0.01),
                        rng.range(lo.1 - 0.01, hi.1 + 0.01),
                    )
                } else {
                    // Between two of the arc's points, where a stretch
                    // the box dwarfs winds, and moved off the arc itself.
                    let (a, b) = (arc[rng.below(arc.len())], arc[rng.below(arc.len())]);
                    let mut off = || 0.1 * fat.max(1e-6) * rng.range(-1.0, 1.0);
                    (0.5 * (a.0 + b.0) + off(), 0.5 * (a.1 + b.1) + off())
                };
                let wound = winds(&arc, at).abs();
                past_the_degree += usize::from(wound > p.div_ceil(2) as i32);
                assert!(
                    f64::from(wound) <= factor,
                    "case {case}: degree {p}, piece {range:?} of {m}: wound {wound} times about \
                     {at:?} against a factor of {factor}; {piece:?}; {}",
                    test_utils::fuzz::replay()
                );
            }
        }
    }
    assert!(
        past_the_degree > 0,
        "some piece over several spans winds past ⌈p/2⌉; {}",
        test_utils::fuzz::replay()
    );
}
