//! **The router's questions at both edges of the band**: a box whose
//! members stand on both sides of a question's edge keeps an escalation,
//! and one whose members stand on one side records what they record
//! (ERROR-DESIGN E6; the pose's module docs, "What the router records").

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_pair::pose::EdgePairPose;
use core::f64::consts::TAU;
use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::{Interval, Point3, Predicate, Sign, Size, UnitVec3, Vec3};

use super::meet;
use super::meet_rows::{ZERO, band};
use super::pose::pose;
use super::span::Span;

/// The answers of the router's questions, in order, and the questions left
/// open.
type Asked = (Vec<(Predicate, Sign)>, Vec<Predicate>);

/// Whether the spans' own bounds read the pair apart between the router's
/// screens and its tilt (`EdgePairPose::SpanClear`), so that the questions
/// after them are not asked.
fn cleared(asked: &Asked) -> bool {
    asked
        .0
        .iter()
        .any(|v| v.0 == EdgePairPose::SpanClear.erased())
}

fn asked<T: geom::StoresFoot>(a: (&Curve3<T>, (f64, f64)), b: (&Curve3<T>, (f64, f64))) -> Asked {
    read_by(a, b, |a, b| {
        let _ = pose(a, b, band());
    })
}

/// What `read` leaves of the two spans.
fn read_by<T: geom::StoresFoot>(
    a: (&Curve3<T>, (f64, f64)),
    b: (&Curve3<T>, (f64, f64)),
    read: impl Fn(&Span<'_, T>, &Span<'_, T>),
) -> Asked {
    let at = |(t0, t1): (f64, f64)| (T::from_f64(t0), T::from_f64(t1));
    let questions = [
        EdgePairPose::StandsApart,
        EdgePairPose::EndToEnd,
        EdgePairPose::RunsLevel,
        EdgePairPose::StandsOff,
        EdgePairPose::SpanClear,
    ]
    .map(EdgePairPose::erased);
    let bracket = Bracket::open();
    read(&Span::new(a.0, at(a.1)), &Span::new(b.0, at(b.1)));
    let log = bracket.finish();
    let answers = log.verdicts.iter().map(|v| (v.predicate, v.sign));
    let open = log.escalations.iter().map(|e| e.predicate());
    (
        answers.filter(|v| questions.contains(&v.0)).collect(),
        open.filter(|p| questions.contains(p)).collect(),
    )
}

/// A circle of radius `r` about the origin in `z = 0`, whole.
fn circle<T: geom::StoresFoot>(r: f64) -> Curve3<T> {
    let (zero, one) = (T::zero(), T::one());
    let axis = Vec3::new(zero, zero, one);
    let at = Vec3::new(one, zero, zero);
    Curve3::circle(Point3::origin(), axis, Size::fixture(T::from_f64(r)), at)
}

/// A metre of line along a circle of radius 100 where it touches it, at sine
/// `sine` to its plane: the two meet, so nothing reads them apart. The tilt over the nearer span's reach, half a metre,
/// is `sine / 2`, and over the farther's is definite.
fn shallow_crossing<T: geom::StoresFoot>(sine: T) -> Asked {
    let (zero, one) = (T::zero(), T::one());
    let along = UnitVec3::along(Vec3::new(one, zero, sine));
    let rim = Point3::new(zero, T::from_f64(100.0), zero);
    let a = Curve3::line(rim, along);
    asked((&a, (-0.5, 0.5)), (&circle(100.0), (0.0, TAU)))
}

/// A two-metre line over the middle of a unit circle, at `height` above
/// its plane, leaning by nine tenths of the band's zero over its reach.
fn level_over_a_circle<T: geom::StoresFoot>(height: T) -> Asked {
    let (zero, one) = (T::zero(), T::one());
    let lean = T::from_f64(0.9 * ZERO);
    let a = Curve3::line(
        Point3::new(zero, zero, height),
        UnitVec3::along(Vec3::new(one, zero, lean)),
    );
    asked((&a, (-1.0, 1.0)), (&circle(1.0), (0.0, TAU)))
}

/// A tenth of a millimetre of line standing on the unit circle at the start of
/// its turn, up its axis but for `lean` across: its foot is on the circle at
/// every lean.
fn standing<T: geom::StoresFoot>(lean: T) -> Curve3<T> {
    let (zero, one) = (T::zero(), T::one());
    let up = UnitVec3::along(Vec3::new(lean, zero, one));
    Curve3::line(Point3::new(one, zero, zero), up)
}

/// The parameters of [`standing`]'s line.
const SHORT: (f64, f64) = (0.0, 1e-4);

/// [`standing`] on an arc that holds its foot, met: the ends find the meeting.
fn met_by_its_foot<T: geom::StoresFoot>(lean: T) -> Asked {
    let arc = (-1.0, 1.0);
    read_by((&standing(lean), SHORT), (&circle(1.0), arc), |a, b| {
        let met = meet(a, b, band()).unwrap();
        assert_eq!(met.points.len(), 1);
    })
}

/// [`standing`] beside another arc of the circle, over a metre from it.
fn beside_another_arc<T: geom::StoresFoot>(lean: T) -> Asked {
    asked((&standing(lean), SHORT), (&circle(1.0), (2.0, 3.0)))
}

/// The box's reading beside its two ends', of a pair that every one of them
/// leaves to the router.
fn over(
    (lo, hi): (f64, f64),
    at: impl Fn(f64) -> Asked,
    boxed: impl Fn(Interval) -> Asked,
) -> (Asked, [Asked; 2]) {
    let read = (boxed(Interval::from_bounds(lo, hi)), [at(lo), at(hi)]);
    assert!(![&read.0, &read.1[0], &read.1[1]].into_iter().any(cleared));
    read
}

/// **A tilt in the band's gap at every member is answered "not level"**.
/// Red where a tilt in the gap is left undecided.
#[test]
fn a_box_whose_tilt_lies_in_the_gap_records_what_its_members_do() {
    let (boxed, members) = over(
        (4.0 * ZERO, 18.0 * ZERO),
        shallow_crossing::<f64>,
        shallow_crossing::<Interval>,
    );
    assert!(boxed.1.is_empty(), "{boxed:?}");
    assert_eq!(members, [boxed.clone(), boxed]);
}

/// **A box that holds a level pair and one that is not is undecided.**
/// Red where a tilt that straddles the zero's edge is answered.
#[test]
fn a_box_across_the_tilts_zero_is_left_undecided() {
    let (boxed, [level, not]) = over(
        (1.0 * ZERO, 8.0 * ZERO),
        shallow_crossing::<f64>,
        shallow_crossing::<Interval>,
    );
    let row = EdgePairPose::RunsLevel.erased();
    assert!(level.0.contains(&(row, Sign::Positive)), "{level:?}");
    assert!(not.0.contains(&(row, Sign::Zero)), "{not:?}");
    assert_eq!(boxed.1, [row], "{boxed:?}");
}

/// **A box whose tilt crosses the band's far edge holds no level pair**, so
/// it records what its members do. The question's edge is the zero, and the
/// far edge parts no pairs of it. Red where a tilt that reaches past the
/// gap is left undecided.
#[test]
fn a_box_across_the_tilts_far_edge_records_what_its_members_do() {
    let (boxed, members) = over(
        (10.0 * ZERO, 20.0 * ZERO),
        shallow_crossing::<f64>,
        shallow_crossing::<Interval>,
    );
    assert_eq!(members[0], members[1], "one answer at both ends");
    assert_eq!(boxed, members[0], "and over the box");
}

/// **A box that holds a line level in the plane and one off it is
/// undecided**, the parallel margin short of the far edge at both. Red where
/// a height that straddles the far edge is answered.
#[test]
fn a_box_across_the_heights_far_edge_is_left_undecided() {
    let (boxed, [on, off]) = over(
        (9.5 * ZERO, 10.4 * ZERO),
        level_over_a_circle::<f64>,
        level_over_a_circle::<Interval>,
    );
    let row = EdgePairPose::StandsOff.erased();
    assert!(on.0.contains(&(row, Sign::Zero)), "{on:?}");
    assert!(off.0.contains(&(row, Sign::Positive)), "{off:?}");
    assert_eq!(boxed.1, [row], "{boxed:?}");
}

/// A line of length `long` over a circle of radius `r`, its middle `shift`
/// from the centre and `lift` above the plane, at sine `sine` to it.
fn lifted_crossing<T: geom::StoresFoot>(
    (long, r): (f64, f64),
    [sine, lift, shift]: [T; 3],
) -> Asked {
    let (zero, one) = (T::zero(), T::one());
    let along = UnitVec3::along(Vec3::new(one, zero, sine));
    let a = Curve3::line(Point3::new(shift, zero, lift), along);
    let half = 0.5 * long;
    asked((&a, (-half, half)), (&circle(r), (0.0, TAU)))
}

/// **Over random boxes that leave the router nothing undecided, every member
/// records what the box does.** The sine, the lift and the shift run at the
/// band's own size as often as past it. A member or a box that the spans' own
/// bounds read apart is not the router's, and is passed over. Red where a question answers a box
/// that straddles its edge (the tilt's zero, the margins' far edge).
#[test]
fn a_box_the_router_answers_records_what_its_members_do() {
    let mut rng = test_utils::fuzz::start("curve_pair::router_question_rows");
    let mut decided = 0;
    for _ in 0..test_utils::fuzz::scaled(120) {
        // Long enough to pass over the rim, where the two come near.
        let long = rng.range(0.01, 2.0);
        let spans = (long, long * rng.range(0.05, 0.49));
        let reach = 0.5 * long;
        let lo = [2.0 / reach, 14.0, 14.0].map(|k| rng.range(0.0, k) * ZERO);
        let hi = lo.map(|x| x + rng.range(0.0, 1.0).powi(3) * 10.0 * ZERO);
        let boxed: [Interval; 3] = core::array::from_fn(|i| Interval::from_bounds(lo[i], hi[i]));
        let over = lifted_crossing(spans, boxed);
        if !over.1.is_empty() || cleared(&over) {
            continue;
        }
        for corner in 0..8u8 {
            let at = core::array::from_fn(|i| if corner >> i & 1 == 0 { lo[i] } else { hi[i] });
            let member = lifted_crossing::<f64>(spans, at);
            if cleared(&member) {
                continue;
            }
            decided += 1;
            assert_eq!(
                member,
                over,
                "{spans:?}, {lo:?} to {hi:?}, at {at:?}; {}",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(
        decided >= test_utils::fuzz::scaled(120),
        "{decided} members were the router's"
    );
}

/// **A pair whose ends found a meeting is not asked whether it stands apart.**
/// A line's lean moves the circle's place along it by the lean at a radius,
/// where the line's own points, a ten thousandth as far off, hardly move. So a
/// box of leans past the far edge leaves the router's margins open, though
/// every member stands on the circle by its foot. Red where the question is
/// asked beside a found meeting.
#[test]
fn a_box_that_leans_a_short_line_on_a_circle_records_what_its_members_do() {
    let (boxed, members) = over(
        (-100.0 * ZERO, 100.0 * ZERO),
        met_by_its_foot::<f64>,
        met_by_its_foot::<Interval>,
    );
    assert!(boxed.1.is_empty(), "{boxed:?}");
    assert_eq!(members, [boxed.clone(), boxed]);
}

/// **Two spans apart from where each can lie leave no margin open**: the same
/// line, where the circle's arc stops short of its foot. A member reads the
/// spans apart by the gap or by their own bounds, and the record says neither
/// which nor what the box's lean left open. Red where the bounds answer beside
/// the router's question and not to it.
#[test]
fn a_box_that_leans_a_short_line_beside_an_arc_records_what_its_members_do() {
    let (boxed, members) = over(
        (-100.0 * ZERO, 100.0 * ZERO),
        beside_another_arc::<f64>,
        beside_another_arc::<Interval>,
    );
    assert_eq!(
        boxed,
        (
            vec![(EdgePairPose::StandsApart.erased(), Sign::Positive)],
            vec![]
        )
    );
    assert_eq!(members, [boxed.clone(), boxed]);
}

/// **A line and a conic are not asked whether they lie end to end**, which
/// is of two lines and which nobody acts on here. Red where the answer, or
/// the question left open, is on their record.
#[test]
fn a_line_and_a_conic_are_not_asked_whether_they_lie_end_to_end() {
    let row = EdgePairPose::EndToEnd.erased();
    for sine in [0.1 * ZERO, 100.0 * ZERO, 0.5] {
        let read = [
            shallow_crossing::<f64>(sine),
            shallow_crossing::<Interval>(Interval::from_bounds(sine, sine)),
        ];
        for (answers, open) in read {
            assert!(!open.contains(&row), "{open:?}");
            assert!(answers.iter().all(|v| v.0 != row), "{answers:?}");
            assert!(!answers.is_empty(), "the pair is asked the others");
        }
    }
    // Its projections' gap stands on both sides of the zero over the box, and
    // short of the far edge.
    let line = standing(Interval::from_bounds(-ZERO, ZERO));
    let (answers, open) = asked((&line, SHORT), (&circle(1.0), (-1.0, 1.0)));
    assert!(open.is_empty(), "{open:?}");
    assert!(answers.iter().all(|v| v.0 != row), "{answers:?}");
}

/// **An end that meets at some members alone is no found meeting of the box**: a
/// short line up from the circle at the middle of the box, and thirty times the
/// zero over it at one edge. The members part, so the box may not answer with
/// nothing open. Red where a meeting that the box did not decide says no for it.
#[test]
fn a_box_whose_ends_meet_at_the_middle_alone_leaves_the_pair_open() {
    fn lifted<T: geom::StoresFoot>(up: T) -> (Option<usize>, usize) {
        let (zero, one) = (T::zero(), T::one());
        let foot = Point3::new(one, zero, up);
        let line = Curve3::line(foot, UnitVec3::along(Vec3::new(zero, zero, one)));
        let bracket = Bracket::open();
        let at = |(t0, t1): (f64, f64)| (T::from_f64(t0), T::from_f64(t1));
        let circle = circle::<T>(1.0);
        let (a, b) = (
            Span::new(&line, at(SHORT)),
            Span::new(&circle, at((-1.0, 1.0))),
        );
        let met = meet(&a, &b, band()).ok().map(|met| met.points.len());
        (met, bracket.finish().escalations.len())
    }
    let far = 30.0 * ZERO;
    assert_eq!(lifted(0.0_f64), (Some(1), 0), "at the middle");
    assert_eq!(lifted(far), (Some(0), 0), "at the edge");
    let (met, open) = lifted(Interval::from_bounds(-far, far));
    assert!(met.is_none() || open > 0, "{met:?} with nothing open");
}
