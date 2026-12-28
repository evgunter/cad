//! **Two spans of one net against a dense grid**: a counterexample search
//! over copies of one spline, lifted off each other by nothing, by less
//! than the zero, by a width in the band's gap and by more than the band,
//! over partial, nested, abutting and disjoint spans, half of them on a
//! cubic that crosses itself, and half of those cut at or beside the
//! parameters it crosses itself at. At `f64`, and a slice of it at
//! `Interval`. Not over a box: one read of a pair at `Sym<Interval>` takes
//! tens of seconds and half of them refuse, so a boxed crossing has a row of
//! its own (`tests/spans_of_one_spline.rs`).

#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/walk.rs",
    "crates/geom-brep/src/curve_pair/polish.rs",
    "crates/geom-brep/src/curve_pair.rs",
];

use crate::curve_pair::MeetRead;
use crate::curve_pair::pose::EdgePairPose;
use crate::curve_pair::span::SpanRead;
use crate::curve_pair::walk::PairWalkRead;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3};
use test_utils::fuzz::{self, Rng};

use super::{MeetFault, Meeting, Span, meet};
use crate::roots::Unsettled;

type Run = (f64, f64);

/// The clamped spline of degree `d` over uniform knots.
fn flat(d: usize, control: Vec<Point3<f64>>, weights: Vec<f64>) -> NurbsCurve3<f64> {
    let inner = control.len() - d;
    let mut knots = vec![0.0; d + 1];
    knots.extend((1..inner).map(|i| i as f64 / inner as f64));
    knots.extend(vec![1.0; d + 1]);
    NurbsCurve3::new(KnotVector::clamped(knots, d).unwrap(), control, weights).unwrap()
}

/// `flat` at `T`, lifted `lift` along `z`.
fn copy<T: StoresFoot>(flat: &NurbsCurve3<f64>, lift: f64) -> Curve3<T> {
    let f = T::from_f64;
    let control = flat.control().iter();
    let control = control.map(|p| Point3::new(f(p.x), f(p.y), f(lift)));
    let weights = flat.weights().iter().map(|&w| f(w)).collect();
    let knots = flat.knot_values().fixture_at(f);
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, control.collect(), weights).unwrap(),
    ))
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

/// Two spans apart that cross where a curve crosses itself, at `e < l`,
/// each holding its parameter there well inside.
fn spans_across(rng: &mut Rng, (e, l): Run) -> (Run, Run) {
    let part = |rng: &mut Rng, (lo, t, hi): (f64, f64, f64)| {
        let end = |rng: &mut Rng, far: f64| t + (far - t) * rng.range(0.3, 1.0);
        (end(rng, lo), end(rng, hi))
    };
    let middle = 0.5 * (e + l);
    let first = part(rng, (0.0, e, middle - 0.02));
    (first, part(rng, (middle + 0.02, l, 1.0)))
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
const IN_BAND: [geom_core::Predicate; 13] = [
    geom::CarrierRead::Gap.erased(),
    geom::CarrierRead::PieceClear.erased(),
    MeetRead::Stretch.erased(),
    MeetRead::Window.erased(),
    EdgePairPose::Closest.erased(),
    SpanRead::EndChord.erased(),
    SpanRead::EndSide.erased(),
    SpanRead::EndStraddle.erased(),
    PairWalkRead::FootClear.erased(),
    PairWalkRead::OneSpline.erased(),
    MeetRead::PairGap.erased(),
    PairWalkRead::Part.erased(),
    PairWalkRead::Return.erased(),
];

/// Two copies of one net over two spans, and what the grid finds of them.
struct Pair {
    /// The first copy, in `z = 0`.
    flat: NurbsCurve3<f64>,
    /// The second copy's height over the first.
    lift: f64,
    spans: (Run, Run),
    /// Whether the spans are cut at or beside a crossing of the curve with
    /// itself.
    aimed: bool,
    /// The grid's pairs in the band ([`crossings`]).
    truth: Vec<(Run, f64)>,
    label: String,
}

impl Pair {
    /// Draw `draw`: half on a cubic that crosses itself, and of those half
    /// aimed at its crossing and a quarter apart across it.
    fn draw(rng: &mut Rng, draw: usize) -> Self {
        let (degree, control) = net(rng, draw.is_multiple_of(2));
        let weight = |rng: &mut Rng| {
            if draw.is_multiple_of(3) {
                rng.range(0.5, 2.0)
            } else {
                1.0
            }
        };
        let weights = control.iter().map(|_| weight(rng)).collect();
        // Copies past the band spend the piece budget, so none is aimed.
        let lifts = if draw.is_multiple_of(4) {
            [0.0, 0.0, 5e-10, 5e-9]
        } else {
            [0.0, 5e-10, 5e-9, 1e-7]
        };
        let lift = lifts[rng.below(4)];
        let flat = flat(degree, control, weights);
        let one = copy::<f64>(&flat, 0.0);
        let across = draw % 8 == 2;
        let cut = if draw.is_multiple_of(4) || across {
            let whole = crossings((&one, (0.0, 1.0)), (&one, (0.0, 1.0)));
            whole.into_iter().map(|(c, _)| c).find(|(s, t)| s < t)
        } else {
            None
        };
        let spans = if let Some(cut) = cut {
            if across {
                spans_across(rng, cut)
            } else {
                spans_cut_at(rng, cut)
            }
        } else {
            let first = span(rng);
            let abuts = draw.is_multiple_of(5) && first.1 < 1.0;
            (first, if abuts { (first.1, 1.0) } else { span(rng) })
        };
        let mut pair = Self {
            flat,
            lift,
            spans,
            aimed: cut.is_some() && !across,
            truth: Vec::new(),
            label: format!(
                "draw {draw}: {:?} against {:?}, lifted {lift:e} ({})",
                spans.0,
                spans.1,
                fuzz::replay()
            ),
        };
        let (a, b) = pair.copies::<f64>();
        pair.truth = crossings((&a, spans.0), (&b, spans.1));
        pair
    }

    /// The two copies at `T`.
    fn copies<T: StoresFoot>(&self) -> (Curve3<T>, Curve3<T>) {
        (copy(&self.flat, 0.0), copy(&self.flat, self.lift))
    }

    /// The parameters the spans have in common, `lo > hi` where none.
    fn common(&self) -> Run {
        let (a, b) = self.spans;
        (a.0.max(b.0), a.1.min(b.1))
    }

    /// What the reader says of the pair at `T`, the second copy first where
    /// `swapped`; each parameter as `middle` reads it.
    fn read<T: StoresFoot>(&self, swapped: bool, middle: impl Fn(T) -> f64) -> Said {
        let (a, b) = self.copies::<T>();
        let on = |c, (lo, hi): Run| Span::new(c, (T::from_f64(lo), T::from_f64(hi)));
        let (a, b) = (on(&a, self.spans.0), on(&b, self.spans.1));
        let (x, y) = if swapped { (&b, &a) } else { (&a, &b) };
        let runs = |of: &[Meeting<T>]| -> Vec<Run> {
            let at = |m: &Meeting<T>| {
                let (s, t) = (middle(x.at(m.on_a)), middle(y.at(m.on_b)));
                if swapped { (t, s) } else { (s, t) }
            };
            of.iter().map(at).collect()
        };
        match meet(x, y, Band::new(1e-9, 1e-8).unwrap()) {
            Ok(met) => Said {
                shared: met.shared.is_some(),
                points: runs(&met.points),
                beside: runs(&met.beside),
                refused: None,
            },
            Err(why) => Said {
                shared: why.shared.is_some(),
                points: runs(&why.found),
                beside: runs(&why.beside),
                refused: Some(why.fault),
            },
        }
    }

    /// The kind the pair is counted in.
    fn class(&self) -> Class {
        let (lo, hi) = self.common();
        // The grid's pairs, each more than `10⁻³` inside both spans.
        let inside = |t: f64, (lo, hi): Run| lo + 1e-3 < t && t < hi - 1e-3;
        let well_inside =
            |&((s, t), _): &(Run, f64)| inside(s, self.spans.0) && inside(t, self.spans.1);
        if hi - lo > 1e-3 {
            match self.lift {
                5e-9 => Class::InTheGap,
                1e-7 => Class::Parallel,
                _ if self.aimed => Class::AimedRun,
                _ => Class::Run,
            }
        } else if hi < lo && !self.aimed && self.truth.is_empty() {
            Class::Clear
        } else if self.lift == 5e-9 {
            Class::InTheGap
        } else if hi >= lo {
            Class::Abutting
        } else if !self.aimed && self.truth.iter().all(well_inside) {
            Class::Crossing
        } else {
            Class::AimedApart
        }
    }

    /// Holds `said` to the grid (the row's docs).
    fn check(&self, said: &Said, label: &str) {
        let label = format!("{} {label}", self.label);
        let ((lo, hi), (sa, sb)) = (self.common(), self.spans);
        let (a, b) = self.copies::<f64>();
        let between = hi - lo > 1e-3 && self.lift == 5e-9;
        if hi - lo > 1e-3 || hi < lo {
            let one = hi > lo && self.lift < 1e-9;
            assert_eq!(said.shared, one, "{label}: the run");
        }
        let every = || said.points.iter().chain(&said.beside);
        for &(s, t) in every() {
            let gap = (a.eval(s) - b.eval(t)).norm();
            assert!(gap < 1e-8, "{label}: a meeting at ({s}, {t}), gap {gap:e}");
        }
        if let Some(fault) = &said.refused {
            let predicate = match fault {
                MeetFault::Escalated(diag) => Some(diag.predicate),
                MeetFault::Unsettled(Unsettled::Exhausted) => None,
                other => panic!("{label}: refused by {other:?}"),
            };
            assert!(
                predicate.is_none_or(|p| IN_BAND.contains(&p)),
                "{label}: refused on {predicate:?}"
            );
            assert!(
                predicate.is_none() || self.class() != Class::Clear,
                "{label}: spans clear of each other refused on {predicate:?}"
            );
            let by_net = predicate == Some(PairWalkRead::OneSpline.erased());
            assert!(by_net || !between, "{label}: refused on {predicate:?}");
            let gap = hi > lo && self.lift == 5e-9;
            assert!(!by_net || gap, "{label}: refused by the nets");
            return;
        }
        assert!(!between, "{label}: settled with copies in the band's gap");
        let inside = |t: f64, (lo, hi): Run| lo <= t && t <= hi;
        for &(s, t) in &said.beside {
            assert!(
                !(inside(s, (lo, hi)) && inside(t, (lo, hi))),
                "{label}: ({s}, {t}) is the run's, not beside it"
            );
        }
        let near = |&(s, t): &Run, &(x, y): &Run| (x - s).abs() < 1e-5 && (y - t).abs() < 1e-5;
        for m in every() {
            let named = inside(m.0, sa) && inside(m.1, sb);
            assert!(named || !said.shared, "{label}: {m:?} is off its spans");
            assert!(
                !named || (m.0 - m.1).abs() < 0.03 || self.truth.iter().any(|(t, _)| near(m, t)),
                "{label}: {m:?} is no crossing of {:?}",
                self.truth
            );
        }
        // A point nearer the run's end than the band's escalation width
        // cannot be decided distinct from the run (C5's ring).
        let on_the_run = |t: f64| {
            let past = (a.eval(t) - a.eval(t.clamp(lo, hi))).norm();
            lo - 1e-6 <= t && t <= hi + 1e-6 && past < 1e-8
        };
        // Where no run is shared a point is one meeting, whatever parameters
        // name it.
        let one_point = |m: &Run, c: &Run| {
            let (p, q) = (a.eval(m.0), a.eval(c.0));
            !said.shared && ((p - q).norm() < 1e-8 || (b.eval(m.1) - q).norm() < 1e-8)
        };
        for (c, _) in self.truth.iter().filter(|(_, gap)| *gap < 8e-10) {
            assert!(
                (said.shared && on_the_run(c.0) && on_the_run(c.1))
                    || every().any(|m| near(m, c) || one_point(m, c)),
                "{label}: the crossing at {c:?} is not among {said:?}"
            );
        }
    }
}

/// What the reader says of a pair, each meeting its two parameters, the
/// first copy's first.
#[derive(Debug)]
struct Said {
    shared: bool,
    points: Vec<Run>,
    beside: Vec<Run>,
    refused: Option<MeetFault>,
}

/// A kind of pair, by what it may refuse for ([`Pair::class`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    /// Copies within the zero of each other over common parameters.
    Run,
    /// A run, cut at or beside a crossing.
    AimedRun,
    /// No common parameters, and nothing of either in the other's band,
    /// whatever the lift: the walk's, to settle.
    Clear,
    /// No common parameters, and every crossing well inside both.
    Crossing,
    /// No common parameters, and cut at or beside a crossing: too few to
    /// hold to a share.
    AimedApart,
    /// End to end.
    Abutting,
    /// Copies in the band's gap of each other, and so wherever they meet: a
    /// refusal is their answer.
    InTheGap,
    /// Copies past the band over common parameters: most spend the budget.
    Parallel,
}

/// The reads of each class, and those of them refused.
type Tally = std::collections::BTreeMap<Class, (u32, u32)>;

fn count(tally: &mut Tally, pair: &Pair, said: &Said) {
    let (read, refused) = tally.entry(pair.class()).or_default();
    *read += 1;
    *refused += u32::from(said.refused.is_some());
}

/// **What is read of two spans of one net is what the grid finds**, at
/// `f64`. Over each pair, in both orders ([`Pair::check`]):
///
/// - a run is claimed only where the spans share parameters and the copies
///   lie within the zero of each other, and there it is always claimed, a
///   refusal carrying it;
/// - a settled answer holds every crossing of the grid's with a parameter
///   outside the run by more than the band, and every meeting it reports is
///   one of the grid's, or the run's or the cut's of two abutting spans;
/// - beside a run a crossing is named by its two parameters; elsewhere a
///   point is one meeting, so a crossing at the cut of two abutting spans is
///   held by the meeting there;
/// - a refusal's meetings are pairs of points in the band of each other;
/// - a refusal is one of [`IN_BAND`]'s or the piece budget's, the nets' only
///   where the spans share parameters and the lift is in the band's gap,
///   where nothing else answers;
/// - each class refuses no more than its share ([`Class`]), so a listed
///   refusal that spreads to pairs it should settle shows;
/// - two spans clear of each other never refuse.
///
/// Red where the parts beside a run go unread, where a part that comes back
/// to its cut's point is read there as the cut alone, and where the nets are
/// asked before the common parameters.
///
/// **What it does not read.** Two spans whose ends lie within `10⁻³` of
/// abutting are asked nothing of the run; the grid finds no crossing whose
/// two parameters lie within `0.03`; and every net lies in a plane, its copy
/// lifted square to it. A meeting of two spans that share no parameters, cut
/// in the band's gap beside a crossing, may name a parameter outside its span
/// (`work/cpair/a-point-inside-a-span-is-reported-at-a-parameter-outside-it.md`):
/// that meeting's parameters are not compared, its point is.
#[test]
fn two_spans_of_one_net_are_read_as_the_grid_finds_them() {
    let mut rng = fuzz::start("one_spline_spans");
    let (mut tally, mut beside) = (Tally::new(), 0);
    for draw in 0..fuzz::scaled(200) {
        let pair = Pair::draw(&mut rng, draw);
        for swapped in [false, true] {
            let said = pair.read(swapped, |t: f64| t);
            pair.check(&said, if swapped { "swapped" } else { "" });
            beside += said.beside.len();
            count(&mut tally, &pair, &said);
        }
    }
    println!("{beside} meetings beside a run; read, refused: {tally:?}");
    let (read, refused) = tally[&Class::Clear];
    assert!(
        refused == 0,
        "{refused} of {read} clear pairs refused ({})",
        fuzz::replay()
    );
    // The most each class refused of a seed's reads, over 60 seeds: a run 18
    // in 100, one cut at a crossing 38, two across a crossing 13, two end to
    // end 33.
    for (class, most) in [
        (Class::Run, 0.25),
        (Class::AimedRun, 0.5),
        (Class::Crossing, 0.25),
        (Class::Abutting, 0.5),
    ] {
        let (read, refused) = tally[&class];
        assert!(
            f64::from(refused) <= most * f64::from(read),
            "{class:?}: {refused} of {read} refused ({})",
            fuzz::replay()
        );
    }
}

/// **The same of the same pairs at `Interval`**, whose parameters are exact
/// and whose every reading is an enclosure: a piece's ends and middle are no
/// longer compared exactly, and a foot is a place no search may have proved.
/// Red where two adjacent pieces are joined by comparing their shared end.
#[test]
fn two_spans_of_one_net_are_read_alike_over_enclosures() {
    let mut rng = fuzz::start("one_spline_enclosures");
    let mut tally = Tally::new();
    for draw in 0..fuzz::scaled(60) {
        let pair = Pair::draw(&mut rng, draw);
        if pair.class() == Class::Parallel {
            continue;
        }
        let said = pair.read(draw.is_multiple_of(3), |t: Interval| {
            0.5 * (t.lo() + t.hi())
        });
        pair.check(&said, "at Interval");
        count(&mut tally, &pair, &said);
    }
    println!("read, refused: {tally:?}");
    // Of the pairs the band does not hold undecided, 16 in 100 refused over
    // 28 seeds.
    let (read, refused) = tally
        .iter()
        .filter(|(class, _)| **class != Class::InTheGap)
        .fold((0, 0), |(n, k), (_, (read, refused))| {
            (n + read, k + refused)
        });
    assert!(
        refused * 2 < read,
        "{refused} of {read} refused ({}): {tally:?}",
        fuzz::replay()
    );
}

/// **Pieces cut finer are shown what whole ones are not** (`walk::strayed`): one
/// draw of the row above, two spans of one net that abut, their copies half the
/// zero apart. Over enclosures its polished pair stands for its pieces by no
/// proof at the size the walk first stops at. Red where the pair of spans refuses
/// there, which this row's kind may not.
#[test]
fn two_abutting_spans_are_read_at_pieces_under_the_first_stop() {
    let mut rng = fuzz::pinned("one_spline_abutting", 0xbf9b_8161_4888_29a8);
    for draw in 0..6 {
        let pair = Pair::draw(&mut rng, draw);
        let said = pair.read(draw.is_multiple_of(3), |t: Interval| {
            0.5 * (t.lo() + t.hi())
        });
        pair.check(&said, "at Interval");
    }
}
