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

/// The router's answers to whether two segments stand apart and, where they do
/// not, whether they lie end to end, and how many readings it left open.
fn answers<T: geom::StoresFoot>(a: Seg<T>, b: Seg<T>) -> ([Option<Sign>; 2], usize) {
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
    let answer = [EdgePairPose::StandsApart, EdgePairPose::EndToEnd].map(|asked| {
        let mut verdicts = log.verdicts.iter();
        let of = verdicts.find(|v| v.predicate == asked.erased());
        of.map(|v| v.sign)
    });
    (answer, log.escalations.len())
}

/// The first of the [`answers`] alone.
fn stands_apart<T: geom::StoresFoot>(a: Seg<T>, b: Seg<T>) -> (Option<Sign>, usize) {
    let ([apart, _], open) = answers(a, b);
    (apart, open)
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

/// **A post that ends on a rail's middle is not end to end with it**, in
/// either order, though the rail projects on the post's end. Where the post's
/// foot is boxed the gap along the post is open at zero, and the one along
/// the rail, which is far below it, settles the question: nothing is left
/// open. Red with any zero gap a yes, and with the open gap kept.
#[test]
fn an_edge_that_ends_on_anothers_middle_is_not_end_to_end_with_it() {
    let no = [Some(Sign::Zero); 2];
    let (rail, post) = (
        (point(0.0, 0.0, 0.0), point(2.0, 0.0, 0.0)),
        (point(1.0, 0.0, 0.0), point(1.0, 1.0, 0.0)),
    );
    let mut foot = up(post.0);
    foot.y = Interval::from_bounds(-5e-9, 5e-9);
    let boxed = ((up(rail.0), up(rail.1)), (foot, up(post.1)));
    assert_eq!(answers(rail, post), (no, 0));
    assert_eq!(answers(post, rail), (no, 0));
    assert_eq!(answers(boxed.0, boxed.1), (no, 0));
    assert_eq!(answers(boxed.1, boxed.0), (no, 0));
    let next = (point(2.0, 0.0, 0.0), point(3.0, 0.0, 0.0));
    let yes = [Some(Sign::Zero), Some(Sign::Positive)];
    assert_eq!(answers(rail, next), (yes, 0), "two in a row");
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

/// **The order of the two does not choose the answer**, at `f64` and over a
/// box. Red with either line's readings asked alone, and with any zero gap an
/// end to end.
#[test]
fn either_order_gives_one_answer() {
    let mut rng = fuzz::start("two_projections_order");
    let mut apart = 0;
    for _ in 0..fuzz::scaled(20_000) {
        let (a, b) = drawn(&mut rng);
        let (one, other) = (answers(a, b).0, answers(b, a).0);
        assert_eq!(one, other, "{a:?} {b:?}, {}", fuzz::replay());
        apart += usize::from(one[0] == Some(Sign::Positive));
        let half = rng.log_uniform(1e-9, 1e-2);
        let (a, b) = ((slid(a.0, half), up(a.1)), (slid(b.0, half), up(b.1)));
        let (one, other) = (answers(a, b).0, answers(b, a).0);
        assert_eq!(one, other, "{a:?} {b:?}, {}", fuzz::replay());
    }
    assert!(apart > 1000, "pairs apart: {apart}");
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

/// Review row of PR 10873. **A post that stops short of a rail's end by a few
/// escalations is apart by the gap along the post alone**: the rail's gap is
/// zero, and neither parallel margin clears the band. Red with the second
/// line's gap not asked, which `either_order_gives_one_answer` sees at one
/// seed in many.
#[test]
fn a_post_just_short_of_a_rails_end_is_apart_by_its_own_gap() {
    let rail = (point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0));
    let post = (point(1.0, 2e-8, 0.0), point(1.0, 1.0, 0.0));
    for (x, y) in [(rail, post), (post, rail)] {
        assert_eq!(stands_apart(x, y), (Some(Sign::Positive), 0));
    }
}

/// Review row of PR 10873. **A right corner whose one leg starts at its
/// sliding end leaves nothing open**, the still leg first. Main holds it in
/// this order.
#[test]
fn a_corner_whose_leg_starts_at_its_sliding_end_leaves_nothing_open() {
    let still = (up(point(-1.0, 0.0, 0.0)), up(point(0.0, 0.0, 0.0)));
    let mut far = up(point(0.0, -1.0, 0.0));
    far.y = Interval::from_bounds(-1.001, -0.999);
    let leg = (far, up(point(0.0, 0.0, 0.0)));
    let yes = [Some(Sign::Zero), Some(Sign::Positive)];
    assert_eq!(answers(still, leg), (yes, 0));
}
