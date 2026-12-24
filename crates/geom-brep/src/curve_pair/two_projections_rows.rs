//! **Two lines projected on each of the two** (the pose's module docs, "The
//! router"): either line's gap holds them apart, and what is read on one line
//! is one number whether it is read from the first span or from the second.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Sign, UnitVec3, Vec3};
use test_utils::fuzz;

use super::meet_rows::band;
use super::pose::{EdgePairPose, pose};
use super::span::Span;

/// A segment's ends.
type Seg<T> = (Point3<T>, Point3<T>);

/// The router's answer to whether two segments stand apart, and how many
/// readings it left open.
fn stands_apart<T: geom::StoresFoot>(a: Seg<T>, b: Seg<T>) -> (Option<Sign>, usize) {
    let on = |(p, q): Seg<T>| {
        let run: Vec3<T> = q - p;
        (Curve3::line(p, UnitVec3::squared(run)), run.norm())
    };
    let ((ca, la), (cb, lb)) = (on(a), on(b));
    let bracket = Bracket::open();
    let _ = pose(
        &Span::new(&ca, (T::zero(), la)),
        &Span::new(&cb, (T::zero(), lb)),
        band(),
    );
    let log = bracket.finish();
    let apart = EdgePairPose::StandsApart.erased();
    let answer = log.verdicts.iter().find(|v| v.predicate == apart);
    (answer.map(|v| v.sign), log.escalations.len())
}

fn point(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn up(p: Point3<f64>) -> Point3<Interval> {
    p.map(<Interval as geom_core::Real>::from_f64)
}

/// `p` with its x moved by `±half`.
fn slid(p: Point3<f64>, half: f64) -> Point3<Interval> {
    let mut q = up(p);
    q.x = Interval::from_bounds(p.x - half, p.x + half);
    q
}

/// **Two square edges half a metre apart stand apart, as their neighbours
/// do.** The foot of a wall, from `(2 + t, 0)` to `(2, 1)`, and an edge on
/// `y = 1` that stops at `x = 1.5`. At `t = 0` the second projects to one
/// point on the first, its end. Red with the first line's gap read alone,
/// where `t = 0` answers no and every other `t` yes.
#[test]
fn a_line_square_to_anothers_end_and_short_of_it_stands_apart() {
    let b = (point(1.5, 1.0, 0.0), point(0.375, 1.0, 0.0));
    let foot = |t: f64| (point(2.0 + t, 0.0, 0.0), point(2.0, 1.0, 0.0));
    for t in [0.0, 1e-6, -1e-6, 1e-3, -1e-3] {
        for (x, y) in [(foot(t), b), (b, foot(t))] {
            assert_eq!(stands_apart(x, y), (Some(Sign::Positive), 0), "t = {t}");
        }
    }
    let boxed = (slid(point(2.0, 0.0, 0.0), 1e-3), up(point(2.0, 1.0, 0.0)));
    let b = (up(b.0), up(b.1));
    for (x, y) in [(boxed, b), (b, boxed)] {
        assert_eq!(stands_apart(x, y), (Some(Sign::Positive), 0), "the box");
    }
}

/// **An edge that stands on one whose end slides is not apart from it over
/// the box**, and nothing is left open. Red with the overlap and the point at
/// its middle read from the sliding end alone.
#[test]
fn an_edge_standing_on_one_that_slides_is_read_from_where_it_stands() {
    let post = (up(point(0.375, 0.0, 0.0)), up(point(0.375, 1.0, 0.0)));
    let rail = (slid(point(0.0, 0.0, 0.0), 1e-3), up(point(2.0, 0.0, 0.0)));
    for (x, y) in [(rail, post), (post, rail)] {
        assert_eq!(stands_apart(x, y), (Some(Sign::Zero), 0));
    }
}

/// A drawn segment pair: on a grid that lines up ends and right angles in
/// half the draws, and anywhere in the rest.
fn drawn(rng: &mut fuzz::Rng) -> (Seg<f64>, Seg<f64>) {
    let grid = rng.below(2) == 0;
    let mut end = || {
        let mut x = || {
            if grid {
                rng.below(5) as f64 * 0.5
            } else {
                rng.range(0.0, 2.0)
            }
        };
        point(x(), x(), x())
    };
    loop {
        let (a, b) = ((end(), end()), (end(), end()));
        let long = |(p, q): Seg<f64>| (q - p).norm() > 0.1;
        if long(a) && long(b) {
            return (a, b);
        }
    }
}

/// **The order of the two does not choose the answer** wherever a gap is what
/// holds them apart, and each yes is true: no point of one is within the
/// band of the other.
#[test]
fn either_order_gives_one_answer_where_a_gap_decides() {
    let mut rng = fuzz::start("two_projections_order");
    let (mut by_gap, mut parted) = (0, 0);
    for _ in 0..fuzz::scaled(20_000) {
        let (a, b) = drawn(&mut rng);
        let ((one, _), (other, _)) = (stands_apart(a, b), stands_apart(b, a));
        parted += usize::from(one != other);
        let gap = |(p, q): Seg<f64>, (r, s): Seg<f64>| {
            let u = (q - p).normalize();
            let len = (q - p).norm();
            let (r, s) = ((r - p).dot(u), (s - p).dot(u));
            (r.min(s) - len).max(-r.max(s))
        };
        if gap(a, b).max(gap(b, a)) > 1e-6 {
            by_gap += 1;
            assert_eq!(
                (one, other),
                (Some(Sign::Positive), Some(Sign::Positive)),
                "{a:?} {b:?}, {}",
                fuzz::replay()
            );
        }
    }
    println!("PARTED {parted} BY GAP {by_gap}");
    assert!(by_gap > 100, "pairs that a gap holds apart: {by_gap}");
}

/// **The two readings are one real however the lines lean**: drawn pairs
/// whose ends are boxes, up to 500 m out. The meet of two readings that no
/// member shares is a defect that debug builds panic on, and an answer over
/// a box is every drawn member's.
#[test]
fn the_two_anchors_read_one_number_on_leaning_pairs() {
    let mut rng = fuzz::start("two_projections_anchors");
    let mut answered = 0;
    for _ in 0..fuzz::scaled(5_000) {
        let (a, b) = drawn(&mut rng);
        let out = if rng.below(2) == 0 {
            0.0
        } else {
            rng.range(-500.0, 500.0)
        };
        let half = if rng.below(4) == 0 {
            0.0
        } else {
            rng.log_uniform(1e-9, 1e-2)
        };
        let shift = Vec3::new(out, -out, out * 0.5);
        let mut ends = [a.0, a.1, b.0, b.1].map(|p| p + shift);
        let mut wide = |x: f64| {
            let half = if rng.below(2) == 0 { half } else { 0.0 };
            Interval::from_bounds(x - half, x + half)
        };
        let boxed = ends.map(|p| Point3::new(wide(p.x), wide(p.y), wide(p.z)));
        let (over, open) = stands_apart((boxed[0], boxed[1]), (boxed[2], boxed[3]));
        if open > 0 {
            continue;
        }
        answered += 1;
        for _ in 0..4 {
            for (p, q) in ends.iter_mut().zip(&boxed) {
                let mut within = |x: Interval| rng.range(x.lo(), x.hi());
                *p = point(within(q.x), within(q.y), within(q.z));
            }
            let (one, _) = stands_apart((ends[0], ends[1]), (ends[2], ends[3]));
            assert_eq!(one, over, "{boxed:?}, member {ends:?}, {}", fuzz::replay());
        }
    }
    assert!(answered > 100, "boxes answered: {answered}");
}
