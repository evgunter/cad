//! **Where a prefix leaves the pen** ([`profile::path::program::pen`]): the
//! tip's position and the way it heads, read off the replay driver — what a
//! document step reading a face's trace runs from (`editor_core::trace`).
#![allow(clippy::expect_used, clippy::float_cmp)]

use geom_core::{Point2, Tol};
use profile::{Step, Target};

fn tol() -> Tol {
    Tol::witness()
}

#[test]
fn a_heading_is_the_direction_bound_or_the_tangent_a_leg_arrived_along() {
    let start = Step::Start(Point2::new(1.0, 2.0));
    let toward = Step::Toward { dx: 0.0, dy: 2.0 };
    let pen = profile::path::program::pen(&[start, toward], None, tol())
        .expect("the prefix replays")
        .expect("a positioned tip");
    assert_eq!((pen.at.x, pen.at.y), (1.0, 2.0));
    let h = pen.heading.expect("a director binds a heading").get();
    assert_eq!(
        (h.x, h.y, pen.state.pen()),
        (0.0, 1.0, profile::PenAt::Heading)
    );

    let line = Step::Line(3.0);
    let pen = profile::path::program::pen(&[start, toward, line], None, tol())
        .expect("the prefix replays")
        .expect("a positioned tip");
    assert_eq!((pen.at.x, pen.at.y), (1.0, 5.0));
    let h = pen.heading.expect("a leg end carries its tangent").get();
    assert_eq!(
        (h.x, h.y, pen.state.pen()),
        (0.0, 1.0, profile::PenAt::Unheaded),
        "which no leg departs along until it is bound"
    );

    let pen = profile::path::program::pen(&[start, toward, line, Step::Tangent], None, tol())
        .expect("the prefix replays")
        .expect("a positioned tip");
    let h = pen.heading.expect("`.tangent()` binds a heading").get();
    assert_eq!(
        (h.x, h.y, pen.state.pen()),
        (0.0, 1.0, profile::PenAt::Heading)
    );
}

#[test]
fn a_tip_with_no_position_or_a_closed_loop_has_no_pen() {
    let open = [
        Step::Start(Point2::new(0.0, 0.0)),
        Step::Angle(0.5),
        Step::Fillet { radius: 0.1 },
    ];
    assert!(
        profile::path::program::pen(&open, None, tol())
            .expect("the prefix replays")
            .is_none(),
        "a fillet's arrival has no position until its anchor is bound"
    );
    let square = [
        Step::Start(Point2::new(0.0, 0.0)),
        Step::LineTo(Target::Point(Point2::new(1.0, 0.0))),
        Step::LineTo(Target::Point(Point2::new(1.0, 1.0))),
        Step::LineTo(Target::Start),
    ];
    assert!(
        profile::path::program::pen(&square, None, tol())
            .expect("the program replays")
            .is_none(),
        "a closed loop has no pen"
    );
    assert!(
        profile::path::program::pen(&[Step::Line(1.0)], None, tol()).is_err(),
        "a prefix the driver refuses refuses here"
    );
}
