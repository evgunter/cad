//! **A recorded direction lifted from `f64` to `Interval` encloses the
//! unit it rounds**: the crossing is the enclosure of `v/|v|`, never the
//! `f64` numbers held as a point. A rounded unit's two numbers square to
//! one only to rounding, so as a point box they hold no unit vector,
//! and a frame turned onto them holds no rotation.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::{box_holds_a_unit as holds_a_unit, unit_gram_sign as gram_sign};
use geom_core::{Interval, Point2, Tol};
use profile::{ConstructedProfile, End, Open, SegmentKind, SketchPlane, Start, ValidatedProfile};

/// Two oblique hops with a tangent arc between them.
fn oblique() -> ValidatedProfile<f64> {
    let tol = Tol::witness();
    let lp = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(Point2::new(3.0, 1.0), tol)
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(2.0, 3.0),
            },
            tol,
        )
        .unwrap()
        .line_to(Start, tol)
        .unwrap();
    ConstructedProfile::new(SketchPlane::xy(), vec![lp.into()])
        .validate(tol)
        .expect("the profile validates")
}

/// **Every lifted direction is a box that holds a unit**: the two
/// oblique hops' directors (whose `f64` numbers square to one only to
/// rounding, checked here exactly) and the tangent arc's radials.
#[test]
fn a_lifted_direction_holds_a_unit_vector() {
    let vp = oblique();
    let rounded = vp.regions()[0]
        .outer()
        .segments()
        .iter()
        .any(|s| match s.kind {
            SegmentKind::Line { stride } => {
                let d = stride.director().get();
                gram_sign(d.x, d.y) != 0.0
            }
            SegmentKind::Arc { .. } => false,
            SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
        });
    assert!(
        rounded,
        "a director whose f64 numbers are a unit only to rounding (the row's premise)"
    );
    let lifted = vp
        .lift_onto(SketchPlane::<Interval>::xy())
        .expect("the lift");
    for (k, s) in lifted.regions()[0].outer().segments().iter().enumerate() {
        let dirs = match s.kind {
            SegmentKind::Line { stride } => vec![stride.director().get()],
            SegmentKind::Arc { radials, .. } => radials.iter().map(|r| r.get()).collect(),
            SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
        };
        for d in dirs {
            assert!(
                holds_a_unit(d.x, d.y),
                "segment {k}: the lifted direction [{}, {}] × [{}, {}] holds no unit vector",
                d.x.lo(),
                d.x.hi(),
                d.y.lo(),
                d.y.hi()
            );
        }
    }
}
