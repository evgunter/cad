//! **Two lines projected on each of the two** (the pose's module docs, "The
//! router"): either line's readings hold them apart, and an edge that slides
//! along itself leaves its touch decided.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair/lines_beside_rows.rs",
    "crates/geom-core/src/one_line.rs",
];

use geom_core::decision::Predicate;
use geom_core::k_stats::Bracket;
use geom_core::sym::{ParamSymbol, SymBudget, SymRetry, SymRules, with_session_retry};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Sign, Sym};
use test_utils::fuzz;

use super::lines_beside_rows::{Seg, at_points, draw, on_spans};
use super::meet_rows::{ZERO, band};
use super::pose::{EdgePairPose, pose, run_left_open};

/// A box, where a value keeps what it was written as.
type Boxed = Sym<Interval>;

/// Two segments' ends as points.
type Pair<T> = ((Point3<T>, Point3<T>), (Point3<T>, Point3<T>));

/// What the pose of two segments leaves on the record: its verdicts, and how
/// many readings it left open.
fn record<T: geom::StoresFoot>(pair: Pair<T>) -> (Vec<(Predicate, Sign)>, usize) {
    let bracket = Bracket::open();
    let _ = on_spans(pair, |a, b| pose(a, b, band()));
    let log = bracket.finish();
    let verdicts = log.verdicts.iter().map(|v| (v.predicate, v.sign));
    (verdicts.collect(), log.escalations.len())
}

/// The router's answers to whether two segments stand apart and, where they do
/// not, whether they lie end to end, and how many readings the pose left open.
fn answers<T: geom::StoresFoot>(pair: Pair<T>) -> ([Option<Sign>; 2], usize) {
    let (verdicts, open) = record(pair);
    let answer = |asked: EdgePairPose| {
        let of = verdicts.iter().find(|v| v.0 == asked.erased());
        of.map(|v| v.1)
    };
    let asked = [EdgePairPose::StandsApart, EdgePairPose::EndToEnd];
    (asked.map(answer), open)
}

/// `read` in a symbolic session of its own, as the driver runs a leaf.
fn in_session<R>(read: impl FnMut() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
}

fn swapped<T: geom_core::Real>((a, b): Pair<T>) -> Pair<T> {
    (b, a)
}

const APART: [Option<Sign>; 2] = [Some(Sign::Positive), None];
const END_TO_END: [Option<Sign>; 2] = [Some(Sign::Zero), Some(Sign::Positive)];
const NEITHER: [Option<Sign>; 2] = [Some(Sign::Zero), Some(Sign::Zero)];

/// `pair`'s `answers`, at `f64` and at `Interval`, in both orders.
fn reads(what: &str, pair: (Seg, Seg), want: [Option<Sign>; 2]) {
    for (order, pair) in [("as given", pair), ("swapped", (pair.1, pair.0))] {
        let at_f64 = answers(at_points::<f64>(pair));
        assert_eq!(at_f64, (want, 0), "{what}, {order}");
        let boxed = answers(at_points::<Interval>(pair));
        assert_eq!(boxed, (want, 0), "{what}, {order}, at Interval");
    }
}

/// **Either line's readings hold a pair apart**:
/// - the foot of a wall, from `(2 + t, 0)` to `(2, 1)`, and an edge on
///   `y = 1` that stops at `x = 1.5`. At `t = 0` the second projects to one
///   point on the first, its end, and only the edge's line tells them apart;
/// - a post that stops short of a rail's end by twice the band's far edge.
///   Neither parallel margin clears the band, and the rail's gap is zero.
#[test]
fn either_lines_readings_hold_a_pair_apart() {
    let edge = ([1.5, 1.0, 0.0], [0.375, 1.0, 0.0]);
    for t in [0.0, 1e-6, -1e-6, 1e-3, -1e-3] {
        let foot = ([2.0 + t, 0.0, 0.0], [2.0, 1.0, 0.0]);
        reads(&format!("a wall leaning by {t}"), (foot, edge), APART);
    }
    let (mut foot, edge) = at_points::<Interval>((([2.0, 0.0, 0.0], [2.0, 1.0, 0.0]), edge));
    foot.0.x = Interval::from_bounds(2.0 - 1e-3, 2.0 + 1e-3);
    for pair in [(foot, edge), (edge, foot)] {
        assert_eq!(answers(pair), (APART, 0), "over the lean's box");
    }
    let rail = ([0.0; 3], [1.0, 0.0, 0.0]);
    let post = ([1.0, 2e-8, 0.0], [1.0, 1.0, 0.0]);
    reads("a post short of a rail's end", (rail, post), APART);
}

/// **Two edges that touch leave nothing open where one slides along itself**,
/// and take the record of the `f64` pose at every one of its members: a right
/// corner, two in a row, and a post on a rail's middle, either of them
/// sliding, from its start or at its end, in either order. Nor is it left open
/// whether they share a run.
#[test]
fn an_edge_sliding_along_itself_is_read_from_where_it_touches() {
    let still = |x: f64, y: f64| [x, y, 0.0];
    // The still edge, and the sliding one's still end and its other end.
    let cases = [
        (
            "a corner",
            (still(0.0, 1.0), still(0.0, 0.0)),
            still(0.0, 0.0),
            still(1.5, 0.0),
        ),
        (
            "a row",
            (still(-1.0, 0.0), still(0.0, 0.0)),
            still(0.0, 0.0),
            still(1.5, 0.0),
        ),
        (
            "a sliding post",
            (still(0.0, -0.6), still(0.0, 0.4)),
            still(0.0, 0.0),
            still(1.5, 0.0),
        ),
        (
            "a sliding rail",
            (still(0.375, 0.0), still(0.375, 1.0)),
            still(2.0, 0.0),
            still(0.0, 0.0),
        ),
    ];
    let half = 1e-3;
    for (what, (p, q), fixed, moved) in cases {
        for (still_way, edge) in [("", (p, q)), (", the still one turned", (q, p))] {
            for (way, slider) in [("starts", (moved, fixed)), ("ends", (fixed, moved))] {
                let pair = (edge, slider);
                let what = format!("{what} that {way} at its sliding end{still_way}");
                let plain = at_points::<f64>(pair);
                let over_box = |order: fn(Pair<Boxed>) -> Pair<Boxed>| {
                    in_session(|| {
                        let mut pair = at_points::<Boxed>(pair);
                        let end = if way == "starts" {
                            &mut pair.1.0
                        } else {
                            &mut pair.1.1
                        };
                        let symbol = ParamSymbol::new(1);
                        end.x = end.x
                            + Sym::param_over(
                                symbol,
                                Interval::from_bounds(-half, half),
                                -half,
                                half,
                            );
                        let run = on_spans(order(pair), |a, b| run_left_open(a, b, band()));
                        assert!(run.is_none(), "{what}: a run left open, {run:?}");
                        record(order(pair))
                    })
                };
                assert_eq!(over_box(|pair| pair), record(plain), "{what}");
                assert_eq!(over_box(swapped), record(swapped(plain)), "{what}, swapped");
            }
        }
    }
}

/// **A post that ends on a rail's middle is not end to end with it**, though
/// the rail projects on the post's end. Where the post's foot is boxed the gap
/// along the post is open at zero, and the one along the rail, which is far
/// below it, settles the question: nothing is left open.
#[test]
fn an_edge_that_ends_on_anothers_middle_is_not_end_to_end_with_it() {
    let rail = ([0.0; 3], [2.0, 0.0, 0.0]);
    let post = ([1.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
    reads("a post on a rail", (rail, post), NEITHER);
    reads(
        "two in a row",
        (rail, ([2.0, 0.0, 0.0], [3.0, 0.0, 0.0])),
        END_TO_END,
    );
    let mut boxed = at_points::<Interval>((rail, post));
    boxed.1.0.y = Interval::from_bounds(-5.0 * ZERO, 5.0 * ZERO);
    assert_eq!(answers(boxed), (NEITHER, 0));
    assert_eq!(answers(swapped(boxed)), (NEITHER, 0));
}

/// A drawn segment pair: near the band of each other ([`draw`]), or on a grid
/// that lines up ends and right angles.
fn drawn(rng: &mut fuzz::Rng) -> (Seg, Seg) {
    if rng.below(2) == 0 {
        let (_, a, b) = draw(rng, ZERO);
        return (a, b);
    }
    let mut end = || [0; 3].map(|_| rng.below(5) as f64 * 0.5);
    let mut segment = || loop {
        let (p, q) = (end(), end());
        if p != q {
            return (p, q);
        }
    };
    (segment(), segment())
}

/// `pair` moved by `shift`, each coordinate of its ends boxed or not.
fn boxed(rng: &mut fuzz::Rng, pair: (Seg, Seg), shift: [f64; 3]) -> Pair<Interval> {
    let half = rng.log_uniform(1e-13, 1e-2);
    let ((a0, a1), (b0, b1)) = pair;
    let [a0, a1, b0, b1] = [a0, a1, b0, b1].map(|p| {
        let [x, y, z] = [0, 1, 2].map(|i| {
            let (at, half) = (p[i] + shift[i], if rng.below(3) == 0 { half } else { 0.0 });
            Interval::from_bounds(at - half, at + half)
        });
        Point3::new(x, y, z)
    });
    ((a0, a1), (b0, b1))
}

/// **The order of the two does not choose an answer**, at `f64` and over a
/// box.
#[test]
fn either_order_gives_one_answer() {
    let mut rng = fuzz::start("two_projections_order");
    for _ in 0..fuzz::scaled(20_000) {
        let pair = drawn(&mut rng);
        let plain = at_points::<f64>(pair);
        let (one, other) = (answers(plain).0, answers(swapped(plain)).0);
        assert_eq!(one, other, "{pair:?}, {}", fuzz::replay());
        let boxed = boxed(&mut rng, pair, [0.0; 3]);
        let (one, other) = (answers(boxed).0, answers(swapped(boxed)).0);
        assert_eq!(one, other, "{boxed:?}, {}", fuzz::replay());
    }
}

/// **A look for a run that no member shares leaves nothing on the record**: two
/// segments a metre apart, their ends boxed by a millimetre. The box does not
/// answer beside them, and so looks for a run that some member may share; its
/// middle has no need to. Red where that look's verdicts stay.
#[test]
fn a_look_for_a_run_that_is_not_there_leaves_no_verdict() {
    let read = |half: f64| {
        let wide = |x: f64| Interval::from_bounds(x - half, x + half);
        let at = |x: f64| Interval::from_bounds(x, x);
        let pair = (
            (
                Point3::new(at(0.0), at(0.0), at(0.0)),
                Point3::new(at(0.5), wide(2.0), at(0.0)),
            ),
            (
                Point3::new(at(1.0), wide(2.0), at(1.0)),
                Point3::new(at(0.0), at(1.0), wide(0.0)),
            ),
        );
        let (verdicts, open) = record(pair);
        let overlap = EdgePairPose::Overlap.erased();
        let asked = verdicts.iter().filter(|v| v.0 == overlap).count();
        (asked, open)
    };
    assert_eq!(read(1.336_976_969e-3), read(0.0));
}

/// **An answer over a box is every drawn member's**: drawn pairs whose ends
/// are boxes, up to 500 m out. Whether they overlap is one of the answers
/// where the box records it. A question that asks a bare reading and a charged
/// one records what it answers, and neither of the two.
#[test]
fn an_answer_over_a_box_is_every_members() {
    let mut rng = fuzz::start("two_projections_members");
    for _ in 0..fuzz::scaled(5_000) {
        let pair = drawn(&mut rng);
        let out = [0.0, rng.range(-500.0, 500.0)][rng.below(2)];
        let boxed = boxed(&mut rng, pair, [out, -out, out * 0.5]);
        let overlap = |record: &[(Predicate, Sign)]| {
            let asked = EdgePairPose::Overlap.erased();
            let mut signs = record.iter().filter(|v| v.0 == asked).map(|v| v.1);
            (signs.next(), signs.next())
        };
        let ((over, open), overlaps) = (answers(boxed), overlap(&record(boxed).0));
        if open > 0 {
            continue;
        }
        for _ in 0..4 {
            let mut within = |p: Point3<Interval>| {
                Point3::from_array(p.to_array().map(|x| rng.range(x.lo(), x.hi())))
            };
            let ((a0, a1), (b0, b1)) = boxed;
            let member = ((within(a0), within(a1)), (within(b0), within(b1)));
            let why = || format!("{boxed:?}, member {member:?}, {}", fuzz::replay());
            assert_eq!(answers(member).0, over, "{}", why());
            if overlaps.0.is_some() {
                assert_eq!(overlap(&record(member).0), overlaps, "{}", why());
            }
        }
    }
}
