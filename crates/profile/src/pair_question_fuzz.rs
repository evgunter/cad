//! **A box that answers a pair answers as every member does, and leaves
//! what each leaves, and either order of the two segments does alike**
//! (`validate::judge_pair`): a counterexample search. A
//! loop of a few corners and a segment beside it, lines and arcs, some
//! moving with one parameter, many of them drawn level with another, along
//! a coordinate axis or along another's line, or an edge of the band off
//! it: there a screen's sign turns, or a member refuses that a wide reading
//! could pass. Every pair the box answers with nothing left undecided is
//! read again at members across the box.
//!
//! In a file of its own so the per-file test gate can skip it without
//! skipping the pairs' deterministic rows.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-core/src/one_line.rs",
    "crates/geom-core/src/tolerance.rs",
];

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::test_support::RawEnds as _;
use geom_core::{Arc2, Band, Decide, Interval, Point2, Tol};
use test_utils::fuzz;

use crate::Segment;
use crate::seg::{Consistency, Seg, SegKind, build_seg};
use crate::validate::judge_pair;

/// A corner: where it stands at the nominal, how fast it moves with the
/// parameter, and the turn of the segment leaving it (0 for a line).
#[derive(Clone, Copy, Debug)]
struct Corner {
    at: (f64, f64),
    speed: (f64, f64),
    turn: f64,
}

/// The segments of one chain, closed or not, at the parameter `s`.
fn segs<T: Decide>(corners: &[Corner], closed: bool, s: T, band: Band) -> Option<Vec<Seg<T>>> {
    let point = |c: &Corner| {
        Point2::new(
            T::from_f64(c.at.0) + T::from_f64(c.speed.0) * s,
            T::from_f64(c.at.1) + T::from_f64(c.speed.1) * s,
        )
    };
    let n = corners.len();
    (0..if closed { n } else { n - 1 })
        .map(|i| {
            let (from, to) = (&corners[i], &corners[(i + 1) % n]);
            let (a, b) = (point(from), point(to));
            let kind = if from.turn == 0.0 {
                Segment::Line
            } else {
                // The centre stands off the chord's middle by half the
                // chord over the half turn's tangent.
                let off = T::from_f64(0.5 / (from.turn / 2.0).tan());
                let (chord, middle) = (b - a, a.mid(b));
                let centre = Point2::new(middle.x - chord.y * off, middle.y + chord.x * off);
                let reach = T::from_f64(0.5 / (from.turn / 2.0).sin().abs());
                Segment::Arc(Arc2 {
                    centre,
                    radius: chord.norm() * reach,
                    sweep: T::from_f64(from.turn),
                })
            };
            build_seg(a, b, kind, Consistency::ByConstruction, band).ok()
        })
        .collect()
}

/// The pair's answer in words, and its record.
fn read<T: geom::StoresFoot>(
    loops: &[Vec<Seg<T>>],
    (i, j): ((usize, usize), (usize, usize)),
    band: Band,
) -> (String, Recorded) {
    let bracket = Bracket::open();
    let got = judge_pair(loops, i, j, band);
    (format!("{got:?}"), bracket.finish())
}

#[test]
fn a_box_answers_a_pair_as_every_member_does() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("pair-question");
    let (mut answered, mut clear) = (0, 0);
    for _ in 0..fuzz::scaled(1_500) {
        let mut corners: Vec<Corner> = Vec::new();
        // A loop of two shares both its corners, and one of its two is an arc.
        let loop_of = if rng.below(2) == 0 {
            2
        } else {
            3 + rng.below(3)
        };
        // Half the loops of two stand still: a box of one point is no wider than
        // its own rounding, so there it answers most often where a member
        // reads a second touch.
        let still = loop_of == 2 && rng.below(2) == 0;
        for i in 0..loop_of + 2 {
            let mut at = (rng.range(-2.0, 2.0), rng.range(-2.0, 2.0));
            let off = [0.0, 0.3, 1.0, 5.0, 10.0, 40.0][rng.below(6)]
                * eps
                * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            if i >= 2 && rng.below(2) == 0 {
                let (p, q) = (corners[rng.below(i)], corners[rng.below(i)]);
                match rng.below(4) {
                    0 => at.0 = p.at.0 + off,
                    1 => at.1 = p.at.1 + off,
                    2 => at = (p.at.0 + off, q.at.1),
                    _ => {
                        let d = (q.at.0 - p.at.0, q.at.1 - p.at.1);
                        let l = d.0.hypot(d.1);
                        if l > 0.0 {
                            let t = rng.range(-1.0, 2.0);
                            at = (
                                p.at.0 + d.0 * t - d.1 / l * off,
                                p.at.1 + d.1 * t + d.0 / l * off,
                            );
                        }
                    }
                }
            }
            let moves = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.6, -0.8)];
            let turn = if rng.below(3) == 0 || (i == 0 && loop_of == 2) {
                [
                    rng.range(0.1, 5.8),
                    core::f64::consts::TAU - rng.log_uniform(1e-5, 1.0),
                    rng.log_uniform(1e-3, 1.0),
                ][rng.below(3)]
                    * if rng.below(2) == 0 { 1.0 } else { -1.0 }
            } else {
                0.0
            };
            corners.push(Corner {
                at,
                speed: moves[if still { 0 } else { rng.below(4) }],
                turn,
            });
        }
        let half = [3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(4)];
        let (outline, beside) = corners.split_at(loop_of);
        fn both<T: geom::StoresFoot>(
            o: &[Corner],
            b: &[Corner],
            s: T,
            band: Band,
        ) -> Option<Vec<Vec<Seg<T>>>> {
            Some(vec![segs(o, true, s, band)?, segs(b, false, s, band)?])
        }
        let Some(over) = both(outline, beside, Interval::from_bounds(-half, half), band) else {
            continue;
        };
        // An arc of a centre far outside the session box can read a crossing
        // clear at `f64`, before any screen
        // (`work/profile/a-near-full-arc-of-a-far-centre-reads-a-crossing-clear-one-way-round.md`).
        let far = |s: &Seg<Interval>| match &s.kind {
            SegKind::Arc(g) => g.arc.radius.hi() > 3_000.0,
            SegKind::Line | SegKind::Ellipse(_) => false,
        };
        if over.iter().flatten().any(far) {
            continue;
        }
        let members: Vec<(f64, Vec<Vec<Seg<f64>>>)> = (-4..=4)
            .map(|k| half * f64::from(k) / 4.0)
            .filter_map(|s| Some((s, both(outline, beside, s, band)?)))
            .collect();
        let of_the_loop =
            (0..loop_of).flat_map(|i| (i + 1..loop_of).map(move |j| ((0, i), (0, j))));
        // Which segment is named first changes neither the answer nor the
        // record. At the band's very edge the two orders round apart, and one
        // may leave a reading undecided, which is no other answer.
        for (s, member) in &members {
            for i in 0..loop_of {
                let (one, left) = read(member, ((0, i), (1, 0)), band);
                let (other, right) = read(member, ((1, 0), (0, i)), band);
                assert!(
                    left.verdicts == right.verdicts
                        || !left.escalations.is_empty()
                        || !right.escalations.is_empty(),
                    "{corners:?} at {s:e}, segment {i} and the one beside: {one} with {left:?}, \
                     and the other way {other} with {right:?} — {}",
                    fuzz::replay()
                );
            }
        }
        for pair in of_the_loop.chain((0..loop_of).map(|i| ((0, i), (1, 0)))) {
            let (said, record) = read(&over, pair, band);
            if !record.escalations.is_empty() {
                continue;
            }
            answered += 1;
            clear += usize::from(said == "Ok(())");
            for (s, member) in &members {
                let (own, left) = read(member, pair, band);
                assert!(
                    own == said && left.verdicts == record.verdicts,
                    "{corners:?} pair {pair:?} over ±{half:e} says {said}, and at {s:e} {own}: \
                     {left:?} — {}",
                    fuzz::replay()
                );
            }
        }
    }
    eprintln!("pair-question: {answered} pairs answered over a box, {clear} of them clear");
}
