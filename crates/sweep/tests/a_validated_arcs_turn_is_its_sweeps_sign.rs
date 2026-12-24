//! **A validated arc's turn is its sweep's sign, and a blend arc is its
//! segment's arc**: over profiles holding counterclockwise arcs,
//! clockwise arcs (a concave arc of an outer loop, a hole, an outer
//! authored clockwise), full turns of either authored sense and a
//! constructed fillet. Per validated arc: its turn is the sign of its
//! stored sweep, and the angle read through the turn is positive and is
//! the sweep's magnitude to the bit; each blend arc is its segment's
//! arc, turn and radials included.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Arc2, ArcSweep, Point2, Tol, Vec2};
use profile::{
    ConstructedProfile, Open, Profile, ProfileLoop, RawLoop, Segment, SegmentKind, SketchPlane,
    Start, ValidatedProfile, test_support::bulge_loop,
};

/// One arc's stored reading: centre, radius, signed sweep, turn and
/// radials.
type ArcReading = (Point2<f64>, f64, f64, char, [Vec2<f64>; 2]);

/// The arc reading of a kind, `None` for a line.
fn arc_reading(kind: &SegmentKind<f64>) -> Option<ArcReading> {
    match *kind {
        SegmentKind::Line { .. } => None,
        SegmentKind::Arc { arc, turn, radials } => Some((
            arc.centre,
            arc.radius,
            arc.sweep,
            match turn {
                ArcSweep::Ccw => '+',
                ArcSweep::Cw => '-',
            },
            radials.map(|r| r.get()),
        )),
        SegmentKind::Ellipse { .. } => panic!("no fixture here holds an ellipse arc"),
    }
}

/// The blend arcs of a loop as (segment, reading).
fn blend_readings(lp: &profile::ValidatedLoop<f64>) -> Vec<(usize, ArcReading)> {
    lp.blend_arcs()
        .into_iter()
        .map(|b| {
            let kind = SegmentKind::Arc {
                arc: b.arc,
                turn: b.turn,
                radials: b.radials,
            };
            (b.segment, arc_reading(&kind).expect("an arc"))
        })
        .collect()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// tan(π/8): the bulge of a quarter arc.
fn quarter() -> f64 {
    (core::f64::consts::PI / 8.0).tan()
}

/// A rounded rectangle at `x0`, counterclockwise arcs.
fn rounded(x0: f64) -> ProfileLoop<f64> {
    let (w, h, r, b) = (4.0, 2.0, 0.5, quarter());
    bulge_loop(vec![
        (p(x0 + r, 0.0), 0.0),
        (p(x0 + w - r, 0.0), b),
        (p(x0 + w, r), 0.0),
        (p(x0 + w, h - r), b),
        (p(x0 + w - r, h), 0.0),
        (p(x0 + r, h), b),
        (p(x0, h - r), 0.0),
        (p(x0, r), b),
    ])
}

/// A rectangle at `x0` whose top side holds a concave (clockwise) arc.
fn notched(x0: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (p(x0, 0.0), 0.0),
        (p(x0 + 4.0, 0.0), 0.0),
        (p(x0 + 4.0, 2.0), 0.0),
        (p(x0 + 3.0, 2.0), -0.6),
        (p(x0 + 1.0, 2.0), 0.0),
        (p(x0, 2.0), 0.0),
    ])
}

/// A circle of two semicircles about `(cx, 1)`, authored with bulge `b`
/// (±1).
fn two_arc_circle(cx: f64, r: f64, b: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![(p(cx - r, 1.0), b), (p(cx + r, 1.0), b)])
}

/// A one-segment full turn about `(cx, 1)`.
fn full_turn(cx: f64, r: f64, sweep: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        p(cx + r, 1.0),
        Segment::Arc(Arc2 {
            centre: p(cx, 1.0),
            radius: r,
            sweep,
        }),
    )])
}

fn square(x0: f64) -> ProfileLoop<f64> {
    ProfileLoop::polygon([p(x0, 0.0), p(x0 + 4.0, 0.0), p(x0 + 4.0, 2.0), p(x0, 2.0)])
}

/// The filleted bracket, through the path lattice (a constructed
/// blend), validated by construction.
fn bracket(plane: SketchPlane<f64>) -> ValidatedProfile<f64> {
    let t = Tol::witness();
    let closed = Open
        .at(p(3.0, 0.0))
        .line_to(p(6.0, 0.0), t)
        .unwrap()
        .line_to(p(6.0, 1.0), t)
        .unwrap()
        .toward(-1.0, 0.0, t)
        .unwrap()
        .fillet(0.5, t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .to(p(4.0, 3.0), t)
        .unwrap()
        .line_to(p(3.0, 3.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    ConstructedProfile::new(plane, vec![closed.loop_])
        .validate(t)
        .expect("the bracket validates")
}

/// The corpus on `plane`, every loop in `x ≥ 3` (clear of the y axis).
fn corpus(plane: SketchPlane<f64>) -> Vec<(&'static str, ValidatedProfile<f64>)> {
    let table = |loops: Vec<ProfileLoop<f64>>| {
        Profile::new(plane, loops)
            .validate(Tol::witness())
            .expect("the table validates")
    };
    vec![
        ("rounded", table(vec![rounded(3.0)])),
        ("notched", table(vec![notched(3.0)])),
        ("circle_ccw", table(vec![two_arc_circle(5.0, 1.0, 1.0)])),
        ("circle_cw", table(vec![two_arc_circle(5.0, 1.0, -1.0)])),
        (
            "holed_ccw",
            table(vec![square(3.0), two_arc_circle(5.0, 0.5, 1.0)]),
        ),
        (
            "holed_cw",
            table(vec![square(3.0), two_arc_circle(5.0, 0.5, -1.0)]),
        ),
        ("turn_ccw", table(vec![full_turn(5.0, 1.0, TAU)])),
        ("turn_cw", table(vec![full_turn(5.0, 1.0, -TAU)])),
        (
            "holed_turn_ccw",
            table(vec![square(3.0), full_turn(5.0, 0.5, TAU)]),
        ),
        (
            "holed_turn_cw",
            table(vec![square(3.0), full_turn(5.0, 0.5, -TAU)]),
        ),
        ("bracket", bracket(plane)),
    ]
}

fn bits2(v: Point2<f64>) -> String {
    format!("{:016x},{:016x}", v.x.to_bits(), v.y.to_bits())
}

fn reading_text((c, r, sweep, turn, [rs, re]): ArcReading) -> String {
    format!(
        "A c={} r={:016x} sweep={:016x} turn={turn} radials={},{}|{},{}",
        bits2(c),
        r.to_bits(),
        sweep.to_bits(),
        format_args!("{:016x}", rs.x.to_bits()),
        format_args!("{:016x}", rs.y.to_bits()),
        format_args!("{:016x}", re.x.to_bits()),
        format_args!("{:016x}", re.y.to_bits()),
    )
}

#[test]
fn a_validated_arcs_turn_is_its_sweeps_sign() {
    let mut arcs = 0;
    let mut clockwise = 0;
    for (name, vp) in corpus(SketchPlane::xy()) {
        for lp in vp.loops() {
            for s in lp.segments() {
                let SegmentKind::Arc { arc, turn, .. } = s.kind else {
                    continue;
                };
                arcs += 1;
                let swept = arc.angle_swept(turn);
                assert!(swept > 0.0, "{name}: swept {swept}");
                assert!(swept <= TAU, "{name}: swept {swept} past a turn");
                assert_eq!(
                    swept.to_bits(),
                    arc.sweep.abs().to_bits(),
                    "{name}: the angle swept is the sweep's magnitude"
                );
                let positive = arc.sweep > 0.0;
                match turn {
                    ArcSweep::Ccw => assert!(positive, "{name}: a ccw arc's sweep"),
                    ArcSweep::Cw => {
                        clockwise += 1;
                        assert!(!positive, "{name}: a cw arc's sweep");
                    }
                }
            }
        }
    }
    // A blend arc is its segment's arc, turn and radials included.
    let mut blends = 0;
    for (name, vp) in corpus(SketchPlane::xy()) {
        for lp in vp.loops() {
            for (j, reading) in blend_readings(lp) {
                blends += 1;
                let of_segment = arc_reading(&lp.segments()[j].kind);
                assert_eq!(
                    of_segment.map(reading_text),
                    Some(reading_text(reading)),
                    "{name}: blend arc {j} is segment {j}'s arc"
                );
            }
        }
    }
    assert_eq!(blends, 13, "the corpus holds its blend arcs");
    assert_eq!(arcs, 18, "the corpus holds its arcs");
    assert_eq!(clockwise, 8, "and its clockwise ones");
}
