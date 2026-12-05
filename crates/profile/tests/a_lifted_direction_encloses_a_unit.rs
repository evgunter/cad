//! **A recorded direction lifted from `f64` to `Interval` encloses the
//! unit it rounds**: the crossing is the enclosure of `v/|v|`, never the
//! `f64` numbers held as a point. A rounded unit's two numbers square to
//! one only to rounding, so as a point box they hold no unit vector,
//! and a frame turned onto them holds no rotation.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::exact::Expansion;
use geom_core::{Bounds, Interval, Point2, Tol};
use profile::{ConstructedProfile, Open, SegmentKind, SketchPlane, Start, ValidatedProfile};

/// The exact sign of `x² + y² − 1`.
fn gram_sign(x: f64, y: f64) -> f64 {
    let mut e = Expansion::product(x, x);
    e.add_expansion(&Expansion::product(y, y));
    e.add(-1.0);
    e.compressed().estimate()
}

/// Whether the box `[x] × [y]` holds a point at distance one from the
/// origin: its nearest point is within one and its farthest is not.
fn holds_a_unit(x: Interval, y: Interval) -> bool {
    let near = |i: Interval| {
        if i.lo() <= 0.0 && 0.0 <= i.hi() {
            0.0
        } else {
            i.lo().abs().min(i.hi().abs())
        }
    };
    let far = |i: Interval| i.lo().abs().max(i.hi().abs());
    gram_sign(near(x), near(y)) <= 0.0 && gram_sign(far(x), far(y)) >= 0.0
}

/// Two oblique hops with a tangent arc between them.
fn oblique() -> ValidatedProfile<f64> {
    let tol = Tol::witness();
    let lp = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(Point2::new(3.0, 1.0), tol)
        .unwrap()
        .tangent()
        .tangent_arc_to(Point2::new(2.0, 3.0), tol)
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
    let rounded = vp.loops()[0].segments().iter().any(|s| match s.kind {
        SegmentKind::Line { director } => gram_sign(director.get().x, director.get().y) != 0.0,
        SegmentKind::Arc { .. } => false,
    });
    assert!(
        rounded,
        "a director whose f64 numbers are a unit only to rounding (the row's premise)"
    );
    let lifted = vp
        .lift_onto(SketchPlane::<Interval>::xy())
        .expect("the lift");
    for (k, s) in lifted.loops()[0].segments().iter().enumerate() {
        let dirs = match s.kind {
            SegmentKind::Line { director } => vec![director.get()],
            SegmentKind::Arc { radials, .. } => radials.iter().map(|r| r.get()).collect(),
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
