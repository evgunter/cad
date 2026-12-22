//! **Two spans of one net against a dense grid**: a counterexample search
//! over copies of one spline, lifted off each other by nothing, by less
//! than the zero, by a width in the band's gap and by more than the band,
//! over partial, nested, abutting and disjoint spans, half of them on a
//! cubic that crosses itself, and half of those cut at or beside the
//! parameters it crosses itself at.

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
use crate::roots::Unsettled;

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

/// `t`, or a parameter beside it: off it by less than the band's zero, by
/// widths in its gap or by widths past it, either way.
fn beside(rng: &mut Rng, t: f64) -> f64 {
    const OFF: [f64; 10] = [0.0, 0.0, 0.0, 0.0, 1e-10, 1e-9, 3e-9, 1e-7, 1e-6, 1e-4];
    let side = if rng.below(2) == 0 { -1.0 } else { 1.0 };
    (t + side * OFF[rng.below(OFF.len())]).clamp(0.0, 1.0)
}

/// Two spans cut at or beside the parameters `e < l` a curve crosses itself
/// at. Half of them start there, or stop there, one at each: the part of the
/// longer beside their run closes on itself. The rest are cut there at any
/// of their ends.
fn spans_cut_at(rng: &mut Rng, (e, l): Run) -> (Run, Run) {
    let (at_e, at_l) = (beside(rng, e), beside(rng, l));
    match rng.below(4) {
        0 => {
            let past = |rng: &mut Rng| rng.range(l + 0.2 * (1.0 - l), 1.0);
            ((at_e, past(rng)), (at_l, past(rng)))
        }
        1 => {
            let before = |rng: &mut Rng| rng.range(0.0, 0.8 * e);
            ((before(rng), at_e), (before(rng), at_l))
        }
        _ => {
            let mut one = || loop {
                let mut end = || match rng.below(5) {
                    0 => 0.0,
                    1 => 1.0,
                    2 => rng.unit(),
                    3 => beside(rng, e),
                    _ => beside(rng, l),
                };
                let (x, y) = (end(), end());
                if (x - y).abs() > 0.02 {
                    return (x.min(y), x.max(y));
                }
            };
            (one(), one())
        }
    }
}

fn span(rng: &mut Rng) -> Run {
    let (x, y) = (rng.unit(), rng.unit());
    let (x, y) = (x.min(y), (x.max(y) + 0.02).min(1.0));
    [(0.0, y), (x, 1.0), (0.0, 1.0), (x, y)][rng.below(4)]
}

/// The pairs `(s, t)` more than `0.03` apart where `a` and `b` lie in the
/// band of each other, each with its gap: each node of a grid polished by
/// Gauss–Newton held to the spans.
fn crossings((a, sa): (&Curve3<f64>, Run), (b, sb): (&Curve3<f64>, Run)) -> Vec<(Run, f64)> {
    const N: usize = 60;
    let node = |(lo, hi): Run, i: usize| lo + (hi - lo) * i as f64 / N as f64;
    let mut out: Vec<(Run, f64)> = Vec::new();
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
        let gap = (a.eval(s) - b.eval(t)).norm();
        let new = |&((x, y), _): &(Run, f64)| (x - s).abs() + (y - t).abs() > 1e-6;
        if (s - t).abs() > 0.03 && gap < 1e-8 && out.iter().all(new) {
            out.push(((s, t), gap));
        }
    }
    out
}

/// The readings a pair of these spans may refuse on, each a point or an end
/// the band cannot place. A refusal on any other is a new one.
const IN_BAND: [&str; 10] = [
    "curve_carrier_gap",
    "curve_carrier_piece_clear",
    "curve_pair_meet_stretch",
    "curve_pair_meet_window",
    "curve_pair_pose_closest",
    "curve_pair_span_end_chord",
    "curve_pair_span_end_side",
    "curve_pair_span_end_straddle",
    "curve_pair_walk_one_spline",
    "curve_pair_walk_pair_gap",
];

/// **What is read of two spans of one net is what the grid finds.** Over
/// each pair, in both orders:
///
/// - a run is claimed only where the spans share parameters and the copies
///   lie within the zero of each other, and there it is always claimed, a
///   refusal carrying it;
/// - a settled answer holds every crossing of the grid's with a parameter
///   outside the run by more than the band, and every meeting it reports is one of the grid's, or
///   the run's or the cut's of two abutting spans;
/// - beside a run a crossing is named by its two parameters; elsewhere a
///   point is one meeting, so a crossing at the cut of two abutting spans is
///   held by the meeting there;
/// - a refusal's meetings are pairs of points in the band of each other;
/// - a refusal is one of [`IN_BAND`]'s or the piece budget's, the nets' only
///   where the spans share parameters and the lift is in the band's gap,
///   where nothing else answers;
/// - of the pairs that share a run, and of those that share no parameters
///   and whose copies are not in the band's gap, over half settle. Of the
///   first, up to a quarter of a run's draws refuse, most of them cut in the
///   band's gap beside a crossing; a refusal on a listed reading that spreads
///   to a class shows here.
///
/// Red where the parts beside a run go unread, where a part that comes back
/// to its cut's point is read there as the cut alone, and where the nets are
/// asked before the common parameters.
///
/// **What it does not read.** Two spans whose ends lie within `10⁻³` of
/// abutting are asked nothing of the run; the grid finds no crossing whose
/// two parameters lie within `0.03`; and every net lies in a plane, its copy
/// lifted square to it. A settled answer of two spans that share no
/// parameters, cut in the band's gap beside a crossing, may name a parameter
/// outside its span
/// (`work/cpair/a-point-inside-a-span-is-reported-at-a-parameter-outside-it.md`),
/// and is not compared.
#[test]
fn two_spans_of_one_net_are_read_as_the_grid_finds_them() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut rng = fuzz::start("one_spline_spans");
    let mut besides = 0;
    // The reads of each class, and those refused: a run, and apart.
    let mut classes = [(0, 0); 2];
    for draw in 0..fuzz::scaled(200) {
        let (d, control) = net(&mut rng, draw % 2 == 0);
        let weight = |rng: &mut Rng| {
            if draw % 3 == 0 {
                rng.range(0.5, 2.0)
            } else {
                1.0
            }
        };
        let weights: Vec<f64> = control.iter().map(|_| weight(&mut rng)).collect();
        let aimed = draw % 4 == 0;
        // Copies past the band spend the piece budget, so none is aimed.
        let lifts = if aimed {
            [0.0, 0.0, 5e-10, 5e-9]
        } else {
            [0.0, 5e-10, 5e-9, 1e-7]
        };
        let lift = lifts[rng.below(4)];
        let lifted = control
            .iter()
            .map(|p| Point3::new(p.x, p.y, lift))
            .collect();
        let (a, b) = (copy(d, control, weights.clone()), copy(d, lifted, weights));
        let cut = if aimed {
            let whole = crossings((&a, (0.0, 1.0)), (&a, (0.0, 1.0)));
            whole.into_iter().map(|(c, _)| c).find(|(s, t)| s < t)
        } else {
            None
        };
        let (sa, sb) = if let Some(cut) = cut {
            spans_cut_at(&mut rng, cut)
        } else {
            let sa = span(&mut rng);
            let abuts = draw % 5 == 0 && sa.1 < 1.0;
            (sa, if abuts { (sa.1, 1.0) } else { span(&mut rng) })
        };
        let (lo, hi) = (sa.0.max(sb.0), sa.1.min(sb.1));
        let truth = if lift < 1e-9 {
            crossings((&a, sa), (&b, sb))
        } else {
            Vec::new()
        };
        // A point nearer the run's end than the band's escalation width
        // cannot be decided distinct from the run (C5's ring).
        let on_the_run = |t: f64| {
            let past = (a.eval(t) - a.eval(t.clamp(lo, hi))).norm();
            lo - 1e-6 <= t && t <= hi + 1e-6 && past < 1e-8
        };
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
            let read: Vec<Run> = points.iter().chain(claimed.iter()).map(at).collect();
            for &(s, t) in &read {
                let gap = (a.eval(s) - b.eval(t)).norm();
                assert!(gap < 1e-8, "{label}: a meeting at ({s}, {t}), gap {gap:e}");
            }
            besides += claimed.len();
            let class = match (shared, hi < lo && lift != 5e-9) {
                (true, _) => Some(0),
                (false, true) => Some(1),
                (false, false) => None,
            };
            if let Some(class) = class {
                classes[class].0 += 1;
                classes[class].1 += usize::from(met.is_err());
            }
            let between = hi - lo > 1e-3 && lift == 5e-9;
            let near = |&(s, t): &Run, &(x, y): &Run| (x - s).abs() < 1e-5 && (y - t).abs() < 1e-5;
            let one_point = |m: &Run, c: &Run| (a.eval(m.0) - a.eval(c.0)).norm() < 1e-8;
            match &met {
                Ok(_) => {
                    assert!(!between, "{label}: settled with copies in the band's gap");
                    let inside = |t: f64, (lo, hi): Run| lo <= t && t <= hi;
                    if !shared && read.iter().any(|&(s, t)| !inside(s, sa) || !inside(t, sb)) {
                        continue;
                    }
                    for (s, t) in claimed.iter().map(at) {
                        assert!(
                            !(inside(s, (lo, hi)) && inside(t, (lo, hi))),
                            "{label}: ({s}, {t}) is the run's, not beside it"
                        );
                    }
                    for m in &read {
                        assert!(
                            (m.0 - m.1).abs() < 0.03 || truth.iter().any(|(t, _)| near(m, t)),
                            "{label}: {m:?} is no crossing of {truth:?}"
                        );
                    }
                    for (c, _) in truth.iter().filter(|(_, gap)| *gap < 8e-10) {
                        assert!(
                            (shared && on_the_run(c.0) && on_the_run(c.1))
                                || read
                                    .iter()
                                    .any(|m| near(m, c) || (!shared && one_point(m, c))),
                            "{label}: the crossing at {c:?} is not among {read:?}"
                        );
                    }
                }
                Err(r) => {
                    let predicate = match &r.fault {
                        MeetFault::Escalated(diag) => diag.predicate,
                        MeetFault::Unsettled(Unsettled::Exhausted) => None,
                        other => panic!("{label}: refused by {other:?}"),
                    };
                    assert!(
                        predicate.is_none_or(|p| IN_BAND.contains(&p)),
                        "{label}: refused on {predicate:?}"
                    );
                    let by_net = predicate == Some("curve_pair_walk_one_spline");
                    assert!(by_net || !between, "{label}: refused on {predicate:?}");
                    assert!(
                        !by_net || (hi > lo && lift == 5e-9),
                        "{label}: refused by the nets"
                    );
                }
            }
        }
    }
    println!("{besides} meetings beside a run; read, refused: {classes:?}");
    for (read, refused) in classes {
        assert!(
            refused * 2 < read,
            "{refused} of {read} refused: {classes:?}"
        );
    }
}
