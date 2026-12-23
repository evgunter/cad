//! **A third corner on the segment opposite is a touch whichever segment
//! the loop starts on.** Review row for PR 10043 at `eac59250b`: there
//! `validate::judge_opposite` read as `(0..1)` in place of `(0..3)`, the
//! first segment's opposite corner alone, leaves every row green.
//!
//! One arc of the unit circle and two arcs that leave its ends tangent to
//! it and meet at a corner beside its middle. The loop is stored from
//! each of its three corners in turn, so the long arc is segment 0, 2
//! and 1, and the corner beside it is read by each of the three
//! readings.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Interval, Point2, Tol};
use profile::{
    ContactKind, EscalationSite, Profile, ProfileError, ProfileLoop, RawLoop, Segment, SegmentRef,
    SketchPlane,
};

use crate::common;

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/profile/tests/common/",
];

type Circle = (Point2<f64>, f64);

fn rim((c, r): Circle, angle: f64) -> Point2<f64> {
    Point2::new(c.x + r * angle.cos(), c.y + r * angle.sin())
}

fn arc_between(circle: Circle, p: Point2<f64>, q: Point2<f64>) -> Segment<f64> {
    let (u, v) = (p - circle.0, q - circle.0);
    Segment::Arc(Arc2 {
        centre: circle.0,
        radius: circle.1,
        sweep: u.perp_dot(v).atan2(u.dot(v)),
    })
}

/// The loop, stored from its corner `first`: 0 is the long arc's start.
fn three_arcs(half: f64, gap: f64, first: usize) -> Profile<f64> {
    let one: Circle = (Point2::new(0.0, 0.0), 1.0);
    let corner = rim((one.0, 1.0 + gap), 0.0);
    // The circle through `corner` tangent to the unit circle at `q`.
    let along = |q: Point2<f64>| -> Circle {
        let v = corner - q;
        let radius = -v.dot(v) / (2.0 * v.dot(q - one.0));
        (
            Point2::new(q.x * (1.0 - radius), q.y * (1.0 - radius)),
            radius,
        )
    };
    let (start, end) = (rim(one, -half), rim(one, half));
    let mut chain = vec![
        (start, arc_between(one, start, end)),
        (end, arc_between(along(end), end, corner)),
        (corner, arc_between(along(start), corner, start)),
    ];
    chain.rotate_left(first);
    Profile::new(SketchPlane::xy(), vec![ProfileLoop::new(chain)])
}

#[test]
fn a_third_corner_on_the_arc_opposite_is_a_touch_from_any_start() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let half = (5e4 * eps).cbrt().clamp(0.02, 0.05);
    for first in 0..3 {
        // Where the long arc is stored, and the segment that leaves the
        // corner beside it.
        let long = (3 - first) % 3;
        let leaving = (long + 2) % 3;
        let pair = |i: usize, j: usize| {
            let at = |segment_index| SegmentRef {
                loop_index: 0,
                segment_index,
            };
            (at(i.min(j)), at(i.max(j)))
        };
        let (a, b) = pair(long, leaving);
        for gap in [0.2, -0.2] {
            let p = three_arcs(half, gap * eps, first);
            let touch = ProfileError::NonSimple {
                first: a,
                second: b,
                kind: ContactKind::Touch,
            };
            let what = format!("stored from corner {first}, the corner {gap}ε off the arc");
            assert_eq!(p.validate(tol).map(|_| ()), Err(touch.clone()), "{what}");
            let lifted = common::lift::<Interval>(&p).validate(tol).map(|_| ());
            assert_eq!(lifted, Err(touch), "at Interval, {what}");
        }
        for gap in [5.0, -5.0] {
            let p = three_arcs(half, gap * eps, first);
            match p.validate(tol).map(|_| ()) {
                Err(ProfileError::Escalated { site, source, .. }) => {
                    assert_eq!(site, EscalationSite::SegmentPair(a, b), "from {first}");
                    assert_eq!(source.predicate, Some("circle_side"), "from {first}");
                }
                other => panic!("stored from corner {first}, {gap}ε: {other:?}"),
            }
        }
        for gap in [12.0, -12.0] {
            let p = three_arcs(half, gap * eps, first);
            assert!(
                p.validate(tol).is_ok(),
                "stored from corner {first}, {gap}ε"
            );
        }
    }
}

/// **A hole is read across as the outer loop is.** At `eac59250b`,
/// `judge_opposite` asked of the first loop alone leaves every row green.
/// The holes: the three arcs with their corner on the long arc, and two
/// arcs within ε of each other beside a shallow crossing.
#[test]
fn a_hole_of_two_or_three_segments_is_read_across() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let half = (5e4 * eps).cbrt().clamp(0.02, 0.05);
    let outer = || {
        let at = |x: f64, y: f64| (Point2::new(x, y), Segment::Line);
        ProfileLoop::new([at(-5.0, -5.0), at(5.0, -5.0), at(5.0, 5.0), at(-5.0, 5.0)])
    };
    let hole_of = |p: Profile<f64>| {
        let hole = p.loops[0].clone();
        Profile::new(SketchPlane::xy(), vec![outer(), hole])
    };
    let refused = |p: &Profile<f64>, kind: ContactKind, what: &str| {
        for (lane, got) in [
            ("f64", p.validate(tol).map(|_| ())),
            (
                "Interval",
                common::lift::<Interval>(p).validate(tol).map(|_| ()),
            ),
        ] {
            match got {
                Err(ProfileError::NonSimple {
                    first,
                    second,
                    kind: got,
                }) if first.loop_index == 1 && second.loop_index == 1 && got == kind => {}
                other => panic!("{what} at {lane}: {other:?}"),
            }
        }
    };
    for first in 0..3 {
        let p = hole_of(three_arcs(half, 0.2 * eps, first));
        refused(&p, ContactKind::Touch, "three arcs as a hole");
    }
    let one: Circle = (Point2::new(0.0, 0.0), 1.0);
    let two: Circle = (Point2::new(20.0 * eps, 0.0), 1.0);
    let quarter = core::f64::consts::FRAC_PI_2;
    let (v, w) = (
        rim(one, quarter - (0.24f64 / 20.0).asin()),
        rim(one, quarter - (0.8f64 / 20.0).asin()),
    );
    let sliver = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new([
            (v, arc_between(one, v, w)),
            (w, arc_between(two, w, v)),
        ])],
    );
    refused(&hole_of(sliver), ContactKind::Overlap, "two arcs as a hole");
}
