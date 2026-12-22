//! **Two spans of one net against a dense grid**: a counterexample search
//! over copies of one spline, lifted off each other by nothing, by less
//! than the zero, by a width in the band's gap and by more than the band,
//! over partial, nested, abutting and disjoint spans, half of them on a
//! cubic that crosses itself.

#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/walk.rs",
    "crates/geom-brep/src/curve_pair/polish.rs",
    "crates/geom-brep/src/curve_pair.rs",
];

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};
use test_utils::fuzz::{self, Rng};

use super::{MeetFault, Meeting, Span, meet};

type Run = (f64, f64);

fn copy(d: usize, control: Vec<Point3<f64>>, weights: Vec<f64>) -> Curve3<f64> {
    let inner = control.len() - d;
    let mut knots = vec![0.0; d + 1];
    knots.extend((1..inner).map(|i| i as f64 / inner as f64));
    knots.extend(vec![1.0; d + 1]);
    let knots = KnotVector::clamped(knots, d).unwrap();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()))
}

/// A net in `z = 0`: a cubic near one that crosses itself, or any of
/// degree 1 to 3.
fn net(rng: &mut Rng, looped: bool) -> (usize, Vec<Point3<f64>>) {
    if looped {
        let near = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]];
        let near = near.map(|[x, y]| {
            let (dx, dy) = (rng.range(-0.25, 0.25), rng.range(-0.25, 0.25));
            Point3::new(x + dx, y + dy, 0.0)
        });
        return (3, near.to_vec());
    }
    let d = 1 + rng.below(3);
    let n = d + 1 + rng.below(4);
    let point = |rng: &mut Rng| Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.0);
    (d, (0..n).map(|_| point(rng)).collect())
}

fn span(rng: &mut Rng) -> Run {
    let (x, y) = (rng.unit(), rng.unit());
    let (x, y) = (x.min(y), (x.max(y) + 0.02).min(1.0));
    [(0.0, y), (x, 1.0), (0.0, 1.0), (x, y)][rng.below(4)]
}

/// The pairs `(s, t)` more than `0.03` apart where `a` and `b` meet: each
/// node of a grid polished by Gauss–Newton held to the spans.
fn crossings((a, sa): (&Curve3<f64>, Run), (b, sb): (&Curve3<f64>, Run)) -> Vec<Run> {
    const N: usize = 60;
    let node = |(lo, hi): Run, i: usize| lo + (hi - lo) * i as f64 / N as f64;
    let mut out: Vec<Run> = Vec::new();
    for (i, j) in (0..=N).flat_map(|i| (0..=N).map(move |j| (i, j))) {
        let (mut s, mut t) = (node(sa, i), node(sb, j));
        if (s - t).abs() < 0.03 {
            continue;
        }
        for _ in 0..12 {
            let ((p, u), (q, v)) = (a.ders1(s), b.ders1(t));
            let (w, n) = (q - p, u.cross(v));
            let nn = n.dot(n);
            if nn < 1e-14 {
                break;
            }
            (s, t) = (
                (s + w.cross(v).dot(n) / nn).clamp(sa.0, sa.1),
                (t + w.cross(u).dot(n) / nn).clamp(sb.0, sb.1),
            );
        }
        let new = |&(x, y): &Run| (x - s).abs() + (y - t).abs() > 1e-6;
        if (s - t).abs() > 0.03 && (a.eval(s) - b.eval(t)).norm() < 8e-10 && out.iter().all(new) {
            out.push((s, t));
        }
    }
    out
}

/// **What is read of two spans of one net is what the grid finds.** Over
/// each pair, in both orders:
///
/// - a run is claimed only where the spans share parameters and the copies
///   lie within the zero of each other, and there it is always claimed, a
///   refusal carrying it;
/// - a settled answer holds every crossing of the grid's with a parameter
///   outside the run, and every meeting it reports beside a run is one;
/// - spans that share no parameters are never refused by their nets.
///
/// Red where the parts beside a run go unread, and where the nets are asked
/// before the common parameters.
#[test]
fn two_spans_of_one_net_are_read_as_the_grid_finds_them() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut rng = fuzz::start("one_spline_spans");
    let mut beside = 0;
    for draw in 0..fuzz::scaled(120) {
        let (d, control) = net(&mut rng, draw % 2 == 0);
        let weight = |rng: &mut Rng| {
            if draw % 3 == 0 {
                rng.range(0.5, 2.0)
            } else {
                1.0
            }
        };
        let weights: Vec<f64> = control.iter().map(|_| weight(&mut rng)).collect();
        let lift = [0.0, 5e-10, 5e-9, 1e-7][rng.below(4)];
        let lifted = control
            .iter()
            .map(|p| Point3::new(p.x, p.y, lift))
            .collect();
        let (a, b) = (copy(d, control, weights.clone()), copy(d, lifted, weights));
        let sa = span(&mut rng);
        let sb = if draw % 5 == 0 && sa.1 < 1.0 {
            (sa.1, 1.0)
        } else {
            span(&mut rng)
        };
        let (lo, hi) = (sa.0.max(sb.0), sa.1.min(sb.1));
        let truth = if lift < 1e-9 {
            crossings((&a, sa), (&b, sb))
        } else {
            Vec::new()
        };
        let on_the_run = |t: f64| lo - 1e-6 <= t && t <= hi + 1e-6;
        for swapped in [false, true] {
            let (x, y) = if swapped {
                ((&b, sb), (&a, sa))
            } else {
                ((&a, sa), (&b, sb))
            };
            let (x, y) = (Span::new(x.0, x.1), Span::new(y.0, y.1));
            let label = format!(
                "draw {draw} swapped {swapped}: {sa:?} against {sb:?}, lifted {lift:e} ({})",
                fuzz::replay()
            );
            let at = |m: &Meeting<f64>| {
                let (s, t) = (x.at(m.on_a), y.at(m.on_b));
                if swapped { (t, s) } else { (s, t) }
            };
            let met = meet(&x, &y, band);
            let shared = met
                .as_ref()
                .map_or_else(|r| r.shared, |m| m.shared)
                .is_some();
            if hi - lo > 1e-3 || hi < lo {
                assert_eq!(shared, hi > lo && lift < 1e-9, "{label}: the run");
            }
            let (points, claimed) = match &met {
                Ok(m) => (&m.points, &m.beside),
                Err(r) => (&r.found, &r.beside),
            };
            for (s, t) in claimed.iter().map(at) {
                let gap = (a.eval(s) - b.eval(t)).norm();
                let run = on_the_run(s) && on_the_run(t);
                assert!(
                    gap < 1e-8 && !run,
                    "{label}: beside at ({s}, {t}), gap {gap:e}"
                );
                beside += 1;
            }
            match &met {
                Ok(_) => {
                    let read: Vec<Run> = points.iter().chain(claimed.iter()).map(at).collect();
                    for &(s, t) in &truth {
                        let near = |&(x, y): &Run| (x - s).abs() < 1e-5 && (y - t).abs() < 1e-5;
                        assert!(
                            (shared && on_the_run(s) && on_the_run(t)) || read.iter().any(near),
                            "{label}: the crossing at ({s}, {t}) is not among {read:?}"
                        );
                    }
                }
                Err(r) => {
                    let by_net = matches!(&r.fault, MeetFault::Escalated(diag)
                        if diag.predicate == Some("curve_pair_walk_one_spline"));
                    assert!(!by_net || hi > lo, "{label}: refused by the nets");
                }
            }
        }
    }
    println!("{beside} meetings read beside a run");
}
