//! **The form of a nearly round ellipse arc** (`round_leg::circle_for`):
//! a circle's arc where one stands in for it to within ε, its ends and
//! its joints included, and the ellipse arc everywhere else.
//!
//! An ellipse arc beside another segment refuses at validation until the
//! pairs of one are read, and that is asserted by name: the day they are
//! read, [`beside`] reds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::{ArcSweep, Dual, Ellipse2, Interval, Point2, Real, Sym, Tol, UnitVec2, Vec2};
use profile::lift::{LiftOutcome, lift_checked};
use profile::{
    CanonicalStructure, ClosedLoop, ConstructedLoop, ConstructedProfile, Decision, JointCarriers,
    Profile, ProfileError, ProfileLoop, RawLoop, Segment, SegmentKind, SegmentShape, SketchPlane,
    Start, Stretched, ValidatedProfile, ellipse, start,
};

fn tol() -> Tol {
    Tol::witness()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// The slider's distances from 1, in ε: through the circle's, the band's
/// and the ellipse's own, on both sides.
const STEPS: [f64; 19] = [
    -1e4, -40.0, -11.0, -6.0, -3.0, -1.0, -0.55, -0.45, -0.1, 0.0, 0.1, 0.45, 0.55, 1.0, 3.0, 6.0,
    11.0, 40.0, 1e4,
];

/// Whether a unit ellipse `step` ε from a circle, with no turn at its
/// joints, is stored as one: `2g` within ε.
fn round_at(step: f64) -> bool {
    step.abs() < 0.5
}

fn validated(lp: &ConstructedLoop<f64>) -> Result<ValidatedProfile<f64>, ProfileError> {
    ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()]).validate(tol())
}

/// Whether a validated profile holds an ellipse arc.
fn holds_an_ellipse(v: &ValidatedProfile<f64>) -> bool {
    let mut segments = v.loops().flat_map(|lp| lp.segments());
    segments.any(|s| matches!(s.kind, SegmentKind::Ellipse { .. }))
}

/// What validation makes of a loop with an ellipse leg beside another
/// segment: `Some` where every ellipse leg took a circle's arc, and
/// `None` where one stayed. A leg that stayed is read against the others,
/// and can be too near one to be told from it.
fn beside(
    got: Result<ValidatedProfile<f64>, ProfileError>,
    what: &str,
) -> Option<ValidatedProfile<f64>> {
    match got {
        Ok(v) => (!holds_an_ellipse(&v)).then_some(v),
        Err(ProfileError::MeetingUndecided { .. } | ProfileError::MeetingUnread { .. }) => None,
        Err(e) => panic!("{what}: {e}"),
    }
}

/// **A slider through 1 rebuilds a whole ellipse at each value**, along
/// either semi-axis: one piece with one name, one segment at the authored
/// vertex, a circle at the mean of the semi-axes within ε and the
/// authored ellipse past it.
#[test]
fn a_whole_ellipse_passes_through_a_circle() {
    let eps = tol().eps();
    let at = |step: f64, turned: bool| -> ClosedLoop<f64> {
        let stretched = 1.0 + step * eps;
        let (a, b) = if turned {
            (1.0, stretched)
        } else {
            (stretched, 1.0)
        };
        ellipse(p(0.5, -0.25), Vec2::new(3.0, 4.0), a, b, tol())
            .unwrap_or_else(|e| panic!("step {step}: {e}"))
    };
    let pieces = at(1e4, false).structure.pieces;
    for turned in [false, true] {
        for step in STEPS {
            let what = format!("step {step}, turned {turned}");
            let closed = at(step, turned);
            assert_eq!(closed.structure.pieces, pieces, "{what}");
            let v = validated(&closed.loop_).unwrap_or_else(|e| panic!("{what}: {e}"));
            let out = v.loops().next().unwrap();
            assert!(
                out.vertices()[0].same_bits(closed.loop_.vertices()[0]),
                "{what}"
            );
            match out.segments() {
                [s] if round_at(step) => {
                    let SegmentKind::Arc { arc, turn, .. } = s.kind else {
                        panic!("{what}: {s:?}");
                    };
                    assert_eq!((arc.sweep, turn), (TAU, ArcSweep::Ccw), "{what}");
                    let mean = 1.0 + 0.5 * step * eps;
                    assert!((arc.radius - mean).abs() < 1e-15, "{what}: {arc:?}");
                }
                [s] => assert!(matches!(s.kind, SegmentKind::Ellipse { .. }), "{what}"),
                other => panic!("{what}: {other:?}"),
            }
        }
    }
}

/// A half circle stretched across its chord by `1 + step·ε`, with its
/// chord; and a slot whose two ends are such halves, smooth all round.
fn half_and_slot(step: f64) -> [ClosedLoop<f64>; 2] {
    let factor = 1.0 + step * tol().eps();
    let end = |c, x| Stretched {
        c,
        along: Vec2::new(0.0, 1.0),
        factor,
        winding: ArcSweep::Ccw,
        p: p(x, c.y),
    };
    let half = start(p(1.0, 0.0))
        .ellipse_to(end(p(0.0, 0.0), -1.0), tol())
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("half at {step}: {e}"));
    let slot = start(p(-1.0, 0.0))
        .ellipse_to(end(p(0.0, 0.0), 1.0), tol())
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| t.tangent().ellipse_to(end(p(0.0, 5.0), -1.0), tol()))
        .and_then(|t| t.tangent().line_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("slot at {step}: {e}"));
    [half, slot]
}

/// **So does a leg between others**, at corners and at smooth joints: the
/// pieces and their names never change, the profile keeps every segment,
/// and a smooth joint stays smooth. The step at which the form changes is
/// the same with neighbours as without.
#[test]
fn a_leg_passes_through_a_circles_arc_beside_its_neighbours() {
    let names = half_and_slot(1e4).map(|c| c.structure.pieces);
    for step in STEPS {
        for (closed, names) in half_and_slot(step).iter().zip(&names) {
            let what = format!("step {step}, {} legs", closed.loop_.segments().len());
            assert_eq!(&closed.structure.pieces, names, "{what}");
            let joints = closed.loop_.constructed_joints();
            let got = beside(validated(&closed.loop_), &what);
            assert_eq!(got.is_some(), round_at(step), "{what}");
            let Some(v) = got else { continue };
            let out = v.loops().next().unwrap();
            assert_eq!(out.segments().len(), closed.loop_.segments().len());
            assert!(
                (out.segments().iter()).all(|s| !matches!(s.kind, SegmentKind::Ellipse { .. })),
                "{what}"
            );
            assert_eq!(out.tangent_joints(), joints, "{what}");
        }
    }
}

/// The unit ellipse `gap` longer along x, from anomaly 0 through `sweep`,
/// and home by two lines, the first leaving `turn` (in radians) past the
/// arc's own tangent.
fn left_at(gap: f64, sweep: f64, turn: f64, reversed: bool) -> ProfileLoop<f64> {
    let arc = Ellipse2 {
        centre: p(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0 + gap,
        semi_v: 1.0,
        sweep,
    };
    let on = |e: f64| arc.on_phase(UnitVec2::of_angle(e));
    let (from, to) = (on(0.0), on(sweep));
    let tangent = Vec2::new(-arc.semi_u * sweep.sin(), arc.semi_v * sweep.cos());
    let (s, c) = turn.sin_cos();
    let out = Vec2::new(tangent.x * c - tangent.y * s, tangent.x * s + tangent.y * c);
    let far = to + out * 3.0;
    if reversed {
        let back = Ellipse2 {
            sweep: -sweep,
            ..arc
        };
        RawLoop::new([
            (to, Segment::Ellipse(back)),
            (from, Segment::Line),
            (far, Segment::Line),
        ])
    } else {
        RawLoop::new([
            (from, Segment::Ellipse(arc)),
            (to, Segment::Line),
            (far, Segment::Line),
        ])
    }
}

fn table(lp: ProfileLoop<f64>) -> Result<ValidatedProfile<f64>, ProfileError> {
    Profile::new(SketchPlane::xy(), vec![lp]).validate(tol())
}

/// **What a circle's arc turns at a smooth joint counts with the turn that
/// was drawn there**: an eighth of a turn from the axes the arc's tangent
/// stands the whole of `g` off the ellipse's, which a drawn turn adds to one
/// way and takes from the other.
///
/// Red where the form is read off the leg alone, as `2g`, and where the
/// drawn turn is read and the arc's is not.
#[test]
fn a_turn_at_a_smooth_joint_keeps_the_ellipse() {
    let eps = tol().eps();
    for reversed in [false, true] {
        let round = |gap: f64, turn: f64| {
            let lp = left_at(gap * eps, FRAC_PI_4, turn * eps, reversed);
            let what = format!("gap {gap}, turn {turn}, reversed {reversed}");
            let got = beside(table(lp), &what);
            if let Some(v) = &got {
                assert_eq!(
                    v.loops().next().unwrap().tangent_joints().len(),
                    1,
                    "{what}"
                );
            }
            got.is_some()
        };
        for (gap, turn, want) in [
            (0.3, 0.0, true),
            (0.0, 0.8, true),
            (0.3, 0.8, false),
            (-0.3, -0.8, false),
            (0.3, -0.8, true),
            (-0.3, 0.8, true),
        ] {
            assert_eq!(round(gap, turn), want, "gap {gap}, turn {turn}");
        }
    }
}

/// The unit ellipse `gap` longer along x, from anomaly −0.6 to `to`, and
/// smooth on into an arc of radius `rho` that bends the same way or, for a
/// negative one, the other; then home through a point inside.
fn into_an_arc(gap: f64, to: f64, rho: f64) -> ProfileLoop<f64> {
    let from = -0.6;
    let leg = Ellipse2 {
        centre: p(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0 + gap,
        semi_v: 1.0,
        sweep: to - from,
    };
    let on = |e: f64| leg.on_phase(UnitVec2::of_angle(e));
    let end = on(to);
    let along = Vec2::new(-leg.semi_u * to.sin(), leg.semi_v * to.cos()).normalize();
    let centre = end + Vec2::new(-along.y, along.x) * rho;
    let sweep = 0.4 * rho.signum();
    let next = geom_core::Arc2 {
        centre,
        radius: rho.abs(),
        sweep,
    };
    RawLoop::new([
        (on(from), Segment::Ellipse(leg)),
        (end, Segment::Arc(next)),
        (next.landing(end), Segment::Line),
        (p(-0.3, 0.0), Segment::Line),
    ])
}

/// **Beside another arc the turn is read over where the two carriers touch**,
/// `r₁r₂/|r₁ − r₂|` along the legs for two that bend one way: so near the
/// leg's own radius that a small turn moves the touch past ε, the ellipse
/// arc stays. Bent apart, the touch moves by less than the radius does.
/// A leg that is a circle to begin with turns nothing, and is one beside
/// them all.
///
/// Red where the turn is read over the leg's radius alone, and where it is
/// read over the lesser of the two arms.
#[test]
fn a_turn_beside_an_arc_is_read_where_their_carriers_touch() {
    let eps = tol().eps();
    let round = |gap: f64, rho: f64| {
        beside(
            table(into_an_arc(gap * eps, FRAC_PI_4, rho)),
            &format!("gap {gap}, radius {rho}"),
        )
        .is_some()
    };
    for gap in [-0.45, -0.1, 0.0, 0.02, 0.1, 0.2, 0.45] {
        for rho in [
            0.3, 0.6, 0.69, 0.8, 0.9, 0.95, 1.05, 1.2, 1.5, 3.0, -0.3, -0.9, -1.1, -3.0,
        ] {
            let over = f64::max(1.0, rho / (1.0 - rho).abs());
            let want = f64::abs(gap) * over < 1.0;
            assert_eq!(round(gap, rho), want, "gap {gap}, radius {rho}");
        }
        // The leg's own circle, carried on: one carrier, and no touch.
        assert!(round(gap.clamp(-0.1, 0.1), 1.0));
    }
}

/// **The turn and the vertex's distance off the circle are read together**:
/// a line drawn off a leg's end by `turn`, a third of a radian from its
/// axis, where the circle is `0.4` of the gap off the vertex and turns by
/// half of it. Each is within ε, and an edge there reads both.
///
/// Red where the greater of the two is taken at either lever, and where the
/// share left for the readers' own bounds is not a sixteenth.
#[test]
fn a_turn_and_a_miss_at_one_joint_add() {
    let eps = tol().eps();
    let round = |gap: f64, turn: f64| {
        let lp = left_at(gap * eps, 0.31, turn * eps, false);
        beside(table(lp), &format!("gap {gap}, turn {turn}")).is_some()
    };
    assert!(round(0.45, 0.4));
    assert!(round(0.0, 0.9));
    // Within ε, and by less than the sixteenth left for the readers' own
    // bounds, or by more: a thirty-second and an eighth answer otherwise.
    assert!(!round(0.0, 0.95));
    assert!(round(0.0, 0.93));
    assert!(!round(0.45, 0.58));
    // Into an arc of radius 1.5, where the turn is read over three times the
    // leg's radius: alone it is within ε at both gaps.
    let on = |gap: f64| {
        let lp = into_an_arc(gap * eps, 0.31, 1.5);
        beside(table(lp), &format!("gap {gap}, into an arc")).is_some()
    };
    assert!(on(0.4) && !on(0.49));
    // Into a second round leg: 0.31 of a radian from both legs' axes, each
    // stands a fifth of an ε off the vertex and turns by a quarter.
    let two = |turn: f64| {
        let leg = |turn: f64, sweep: f64| Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::of_angle(turn),
            semi_u: 1.0 + 0.45 * eps,
            semi_v: 1.0,
            sweep,
        };
        let at = |leg: Ellipse2<f64>, e: f64| leg.on_phase(UnitVec2::of_angle(e));
        let (first, back) = (leg(0.0, 0.31), leg(turn * eps, -0.6));
        let shared = at(first, 0.31);
        let from = PI + 0.31;
        let next = Ellipse2 {
            centre: shared - (at(back, from) - back.centre),
            ..back
        };
        let lp = RawLoop::new([
            (at(first, 0.0), Segment::Ellipse(first)),
            (shared, Segment::Ellipse(next)),
            (at(next, from - 0.6), Segment::Line),
            (p(-1.0, 0.5), Segment::Line),
            (p(-1.0, 0.0), Segment::Line),
        ]);
        beside(table(lp), &format!("two legs, turn {turn}")).is_some()
    };
    assert!(two(0.0));
    assert!(two(0.3) && !two(0.4));
}

/// **At a cusp the second leg runs back**, so the two legs' bends count
/// against each other the other way round: an arc of nearly the leg's own
/// radius on the leg's other side touches it at one point, and one lying
/// along the leg touches it all along.
///
/// Red where a cusp's bend is read as a smooth joint's.
#[test]
fn a_cusp_reads_its_bend_against_the_way_back() {
    let eps = tol().eps();
    let read = |rho: f64| {
        let leg = Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 1.0 + 0.3 * eps,
            semi_v: 1.0,
            sweep: 1.2,
        };
        let on = |e: f64| leg.on_phase(UnitVec2::of_angle(e));
        let (from, to) = (FRAC_PI_4 - 1.2, FRAC_PI_4);
        let end = on(to);
        let back = Vec2::new(leg.semi_u * to.sin(), -leg.semi_v * to.cos()).normalize();
        let centre = end + Vec2::new(-back.y, back.x) * rho;
        let next = geom_core::Arc2 {
            centre,
            radius: rho.abs(),
            sweep: 0.4 * rho.signum(),
        };
        let lp = RawLoop::new([
            (on(from), Segment::Ellipse(leg)),
            (end, Segment::Arc(next)),
            (next.landing(end), Segment::Line),
            (p(if rho > 0.0 { 3.0 } else { 0.3 }, 0.0), Segment::Line),
        ]);
        beside(table(lp), &format!("a cusp onto radius {rho}")).is_some()
    };
    // Outside the leg, on the other side of the common tangent.
    assert!(read(0.9));
    // Along the leg, inside it: the two carriers all but one.
    assert!(!read(-0.9));
}

/// A leg with vertices off its ellipse, each within the tolerance: the arc
/// has to reach them as well, and its landing has to.
///
/// Red where the vertices' distances are not read, and where the landing's
/// is not.
#[test]
fn a_vertex_that_the_circle_misses_keeps_the_ellipse() {
    let eps = tol().eps();
    // `gap` longer along x, from anomaly `from` through `sweep`, each vertex
    // moved in by `inward`, and the second on by `onward`; home through a
    // point inside.
    let round = |gap: f64, (from, sweep): (f64, f64), inward: f64, onward: f64| {
        let leg = Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 1.0 + gap * eps,
            semi_v: 1.0,
            sweep,
        };
        let at = |e: f64, on: f64| {
            let out = Vec2::new(e.cos(), e.sin());
            leg.on_phase(UnitVec2::of_angle(e))
                + (Vec2::new(-out.y, out.x) * on - out * inward) * eps
        };
        let lp = RawLoop::new([
            (at(from, 0.0), Segment::Ellipse(leg)),
            (at(from + sweep, onward), Segment::Line),
            (p(-0.3, -0.3), Segment::Line),
        ]);
        beside(table(lp), &format!("{gap}, {inward}, {onward}")).is_some()
    };
    // Round the short end, where the circle runs 0.44 of the gap past it.
    let top = (FRAC_PI_2 - 0.25, 0.5);
    assert!(round(0.45, top, 0.7, 0.0));
    assert!(round(0.0, top, 0.9, 0.0));
    assert!(!round(0.45, top, 0.9, 0.0), "1.1 ε off, and lands on it");
    // From the long end to the short, whose circles land the gap apart.
    let quarter = (0.0, FRAC_PI_2);
    assert!(round(0.4, quarter, 0.0, 0.9));
    assert!(round(0.0, quarter, 0.0, 0.95));
    assert!(
        !round(0.4, quarter, 0.0, 0.95),
        "0.2 ε off, and lands 1.03 ε away"
    );
}

/// **An arc of nearly a full turn has no circle's arc**: a circle's span
/// needs the gap's square over the radius definite, where the ellipse's own
/// check reads the gap. So the leg stays as it was written, and at a
/// wider gap it is an arc.
#[test]
fn a_leg_that_all_but_closes_keeps_the_ellipse() {
    let round = |gap: f64| {
        let leg = Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 1.0,
            semi_v: 1.0,
            sweep: TAU - gap,
        };
        let lp = RawLoop::new([
            (p(1.0, 0.0), Segment::Ellipse(leg)),
            (p(gap.cos(), -gap.sin()), Segment::Line),
            (p(2.0, -1.0), Segment::Line),
            (p(2.0, 1.0), Segment::Line),
        ]);
        beside(table(lp), &format!("a gap of {gap}")).is_some()
    };
    let eps = tol().eps();
    assert!(!round(2.0 * eps.sqrt()), "a clearance of ε/4");
    assert!(!round(8.0 * eps.sqrt()), "in band");
    assert!(round(20.0 * eps.sqrt()));
}

/// **A corner near the band stays one**: it keeps the ellipse beside it
/// until what a circle's arc can take off its turn leaves it definite.
///
/// Red where the form is chosen with no regard to a corner.
#[test]
fn a_corner_near_the_band_keeps_the_ellipse() {
    let (eps, k) = (tol().eps(), tol().k());
    let round = |gap: f64, past: f64| {
        let lp = left_at(gap * eps, FRAC_PI_2, -(k + past) * eps, false);
        let got = beside(table(lp), &format!("gap {gap}, {past} past the band"));
        if let Some(v) = &got {
            assert!(v.loops().next().unwrap().tangent_joints().is_empty());
        }
        got.is_some()
    };
    assert!(round(0.4, 2.0));
    assert!(!round(0.4, 0.6));
    // 2g past the band, and not 3g.
    assert!(!round(0.4, 1.0));
    assert!(round(0.05, 0.6));
}

/// Two halves of one nearly round ellipse are two arcs of one circle, and
/// their joints say one carrier continues.
#[test]
fn two_round_halves_continue_one_circle() {
    let arc = Ellipse2 {
        centre: p(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0 + 0.4 * tol().eps(),
        semi_v: 1.0,
        sweep: PI,
    };
    let halves = [0.0, PI].map(|e| (arc.on_phase(UnitVec2::of_angle(e)), Segment::Ellipse(arc)));
    let v = table(RawLoop::new(halves)).expect("a circle in two halves");
    let out = v.loops().next().unwrap();
    assert_eq!(out.tangent_joints(), [0, 1]);
    assert!(
        (out.decided_joints().iter()).all(|j| j.carriers == JointCarriers::Same),
        "{:?}",
        out.decided_joints()
    );
}

/// A loop turned round by canonicalization keeps the form its leg took.
#[test]
fn a_clockwise_leg_takes_the_same_form() {
    let arc = |sweep| Ellipse2 {
        centre: p(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0,
        semi_v: 1.0,
        sweep,
    };
    let lp = RawLoop::new([
        (p(-1.0, 0.0), Segment::Ellipse(arc(-PI))),
        (p(1.0, 0.0), Segment::Line),
        (p(1.0, -2.0), Segment::Line),
        (p(-1.0, -2.0), Segment::Line),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp]);
    let (v, structure) = profile.validate_recording(tol()).expect("a round head");
    assert!(structure.loops[0].reversed);
    let turned = SegmentShape::Arc {
        turn: ArcSweep::Ccw,
    };
    assert_eq!(structure.loops[0].segments[3], turned);
    assert!(matches!(
        v.loops().next().unwrap().segments()[3].kind,
        SegmentKind::Arc { arc, .. } if arc.sweep == PI && arc.radius == 1.0
    ));
    let again = profile.validate_guided(tol(), &structure);
    assert!(again.is_ok(), "{:?}", again.err());
}

/// The whole ellipse `a` by 1, at any scalar, as a profile.
fn whole<T: geom_core::Decide>(a: T) -> ConstructedProfile<T> {
    let v = T::from_f64;
    let closed = ellipse(
        Point2::new(v(0.0), v(0.0)),
        Vec2::new(v(1.0), v(0.0)),
        a,
        v(1.0),
        tol(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    ConstructedProfile::new(SketchPlane::<T>::xy(), vec![closed.loop_])
}

fn recorded(a: f64) -> CanonicalStructure {
    whole(a).validate_recording(tol()).expect("records").1
}

fn is_circle<T: Real>(v: &ValidatedProfile<T>) -> bool {
    matches!(
        v.loops().next().unwrap().segments()[0].kind,
        SegmentKind::Arc { .. }
    )
}

/// **A replay takes the form its record names.** A recorded ellipse is
/// one over a range that holds a circle. A recorded circle is one where
/// every member is, and over a range that holds an ellipse it refuses at
/// the segment's shape rather than call one a circle.
#[test]
fn a_replay_keeps_the_recorded_form() {
    let (oval, circle) = (recorded(1.25), recorded(1.0));
    let wide = Interval::from_bounds(0.75, 1.5);
    let kept = whole(wide).validate_guided(tol(), &oval);
    assert!(kept.is_ok_and(|v| !is_circle(&v)));
    for a in [wide, Interval::from_bounds(1.25, 1.5)] {
        match whole(a).validate_guided(tol(), &circle) {
            Err(ProfileError::Structure(refused)) => assert_eq!(
                refused.decision,
                Decision::SegmentShape {
                    loop_: 0,
                    segment: 0
                }
            ),
            other => panic!("over {a:?}: {:?}", other.map(|_| ())),
        }
    }
    let point = whole(Interval::from_f64(1.0)).validate_guided(tol(), &circle);
    assert!(point.is_ok_and(|v| is_circle(&v)));
}

/// **The verdicts of `profile`'s choice of form**, less what guidance pins,
/// with what was validated, once a replay of the record is seen to log the
/// same and to leave as many questions open. `None` where it is refused.
fn logged_alike(
    profile: &Profile<f64>,
    what: &str,
) -> Option<(ValidatedProfile<f64>, Vec<geom_core::k_stats::Verdict>)> {
    use geom_core::k_stats::Bracket;
    let bracket = Bracket::open();
    let chosen = profile.validate_recording(tol());
    let choice = bracket.finish();
    let (v, structure) = chosen.ok()?;
    let bracket = Bracket::open();
    let replay = profile.validate_guided(tol(), &structure);
    let replayed = bracket.finish();
    assert!(replay.is_ok(), "{what}: {:?}", replay.err());
    let pinned = |p| profile::validate::PINNED_UNDER_GUIDANCE.contains(&p);
    let kept: Vec<_> = (choice.verdicts.iter().copied())
        .filter(|v| !pinned(v.predicate))
        .collect();
    assert_eq!(kept, replayed.verdicts, "{what}");
    assert_eq!(
        choice.escalations.len(),
        replayed.escalations.len(),
        "{what}: {:?}",
        choice.escalations
    );
    Some((v, kept))
}

/// **A whole ellipse's choice of form and its replay log alike**: at every
/// distance from a circle, in band included, what a replay of the record asks
/// at one point is what the choice left on the log, less what guidance pins.
/// The circle's readings are on both, and the ellipse's on neither.
#[test]
fn a_choice_and_its_replay_log_alike() {
    for gap in [0.0, 0.3, 0.8, 3.0, 30.0, 1e6] {
        let what = format!("{gap} from round");
        let profile = whole(1.0 + gap * tol().eps()).into_profile();
        let (v, kept) = logged_alike(&profile, &what).expect("validates");
        let round = profile::Gate::EllipseRound.erased();
        assert_eq!(kept.iter().any(|v| v.predicate == round), is_circle(&v));
    }
}

/// **So do a leg's between others**, where the joints beside it are asked
/// too: at a corner, smooth into a line, and smooth into an arc that bends
/// with it or against it. Red where the readings that kept an ellipse arc
/// stay on the log.
#[test]
fn a_choice_beside_neighbours_and_its_replay_log_alike() {
    let (mut ellipses, mut circles) = (0, 0);
    for step in STEPS {
        let gap = step * tol().eps();
        let near_a_corner = -(tol().k() + 0.6) * tol().eps();
        for (kind, lp) in [
            ("smooth into a line", left_at(gap, FRAC_PI_4, 0.0, false)),
            ("the same reversed", left_at(gap, FRAC_PI_4, 0.0, true)),
            ("a corner", left_at(gap, FRAC_PI_4, 0.4, false)),
            (
                "a corner near the band",
                left_at(gap, FRAC_PI_2, near_a_corner, false),
            ),
            ("into a wider arc", into_an_arc(gap, FRAC_PI_4, 1.05)),
            ("into an arc bent back", into_an_arc(gap, FRAC_PI_4, -0.9)),
        ] {
            let profile = Profile::new(SketchPlane::xy(), vec![lp]);
            let what = format!("{kind}, step {step}");
            match logged_alike(&profile, &what) {
                Some((v, _)) if holds_an_ellipse(&v) => ellipses += 1,
                Some(_) => circles += 1,
                None => {}
            }
        }
    }
    assert!(ellipses > 40 && circles > 20, "{ellipses}, {circles}");
}

/// **A derivative that parts the semi-axes has no circle to run along**: the
/// recorded form holds at a dual, whose value is a circle's, and the arc's
/// slopes along a parameter that stretches one semi-axis alone are unknown,
/// where half of that semi-axis's own would be a number that no one asked
/// for. Along one that moves both alike the radius moves with them.
///
/// Red where the arc takes the mean's slope.
#[test]
fn a_circles_slope_is_known_only_along_what_keeps_it_one() {
    let circle = recorded(1.0);
    let z = Dual::constant(0.0);
    let arc_at = |a: Dual<f64>, b: Dual<f64>| {
        let along = Vec2::new(Dual::constant(1.0), z);
        let closed = ellipse(Point2::new(z, z), along, a, b, tol()).unwrap();
        let start = closed.loop_.vertices()[0];
        let v = ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
            .validate_guided(tol(), &circle)
            .expect("a dual replays its value's form");
        let out = v.loops().next().unwrap();
        let SegmentKind::Arc { arc, .. } = out.segments()[0].kind else {
            panic!("a circle's arc");
        };
        let at = out.vertices()[0];
        assert_eq!((at.x.deriv, at.x.value), (start.x.deriv, start.x.value));
        assert_eq!((at.x.deriv, arc.radius.value), (a.deriv, 1.0));
        arc
    };
    let (moving, still) = (Dual::new(1.0, 1.0), Dual::constant(1.0));
    let both = arc_at(moving, moving);
    assert_eq!((both.radius.deriv, both.centre.x.deriv), (1.0, 0.0));
    let neither = arc_at(still, still);
    assert_eq!(neither.radius.deriv, 0.0);
    for (a, b) in [(moving, still), (still, moving)] {
        let one = arc_at(a, b);
        assert!(one.radius.deriv.is_nan() && one.centre.x.deriv.is_nan());
    }
}

/// **The arc names the Zero it was chosen on**: with the semi-axes two
/// numbers that agree, everything read off it rests on their agreement, and
/// with one number for both on nothing.
///
/// Red where the form is chosen and its Zero dropped.
#[test]
fn a_circles_arc_rests_on_its_semi_axes_being_one() {
    use geom_core::SymRetry;
    use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
    use geom_core::sym::resting::Rests;
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 128,
    };
    for (other, stands) in [("round leg b", false), ("round leg a", true)] {
        with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
            type S = Sym<f64>;
            let size = |name| S::param(ParamSymbol::new(test_utils::symbol_id(name)), 1.0);
            let (zero, one) = (S::from_f64(0.0), S::from_f64(1.0));
            let along = Vec2::new(one, zero);
            let (a, b) = (size("round leg a"), size(other));
            let closed = ellipse(Point2::new(zero, zero), along, a, b, tol()).unwrap();
            let v = ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
                .validate(tol())
                .unwrap();
            let SegmentKind::Arc { arc, .. } = v.loops().next().unwrap().segments()[0].kind else {
                panic!("a circle's arc");
            };
            let got = rests_or_why(Rests::of_all(&arc)).is_ok();
            assert_eq!(got, stands, "against {other}");
        });
    }
}

/// **A record is read by its own leg, whichever way the loop ran**: over a
/// clockwise loop a recorded ellipse arc that has become a circle's is kept,
/// and a recorded circle's arc that has become an ellipse's refuses with the
/// turns of the loop as it is stored.
#[test]
fn a_turned_loops_record_is_read_by_leg_and_turn() {
    let head = |stretch: f64| {
        let leg = Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 1.0,
            semi_v: stretch,
            sweep: -PI,
        };
        let lp = RawLoop::new([
            (p(-1.0, 0.0), Segment::Ellipse(leg)),
            (p(1.0, 0.0), Segment::Line),
            (p(1.0, -2.0), Segment::Line),
            (p(-1.0, -2.0), Segment::Line),
        ]);
        Profile::new(SketchPlane::xy(), vec![lp])
    };
    let (_, circle) = head(1.0).validate_recording(tol()).expect("a round head");
    let shape_of = |turn| SegmentShape::Ellipse { turn };
    match head(1.5).validate_guided(tol(), &circle) {
        Err(ProfileError::Structure(refused)) => assert_eq!(
            refused,
            profile::StructureRefusal {
                decision: Decision::SegmentShape {
                    loop_: 0,
                    segment: 3
                },
                kind: profile::StructureRefusalKind::Flipped {
                    recorded: profile::DecisionValue::Shape(SegmentShape::Arc {
                        turn: ArcSweep::Ccw
                    }),
                    found: profile::DecisionValue::Shape(shape_of(ArcSweep::Ccw)),
                },
            }
        ),
        other => panic!("{:?}", other.map(|_| ())),
    }
    let mut oval = circle.clone();
    oval.loops[0].segments[3] = shape_of(ArcSweep::Ccw);
    let kept = head(1.0).validate_guided(tol(), &oval);
    let kept = kept.unwrap_or_else(|e| panic!("kept as an ellipse arc: {e}"));
    assert!(holds_an_ellipse(&kept));
}

/// Semi-axes that are one form over a box are a circle at every member of
/// it, and so is their record's.
#[test]
fn one_form_for_both_semi_axes_is_a_circle_over_a_box() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let r = Sym::<Interval>::param(
            ParamSymbol::new(test_utils::symbol_id("round leg r")),
            Interval::from_bounds(0.75, 1.5),
        );
        let zero = Sym::<Interval>::from_f64(0.0);
        let one = Sym::<Interval>::from_f64(1.0);
        let closed = ellipse(Point2::new(zero, zero), Vec2::new(one, zero), r, r, tol())
            .unwrap_or_else(|e| panic!("{e}"));
        let profile = ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_]);
        let free = profile.validate(tol());
        assert!(free.is_ok_and(|v| is_circle(&v)));
        let held = profile.validate_guided(tol(), &recorded(1.0));
        assert!(held.is_ok_and(|v| is_circle(&v)), "a recorded circle");
    });
}

/// **A leg that validation stores as a circle's arc lifts to what drew
/// it**: a loop holds what was written, so its table lifts to
/// `ellipse_to` or `ellipse`, which draw it again and validate to the
/// same circle.
#[test]
fn a_round_leg_lifts_to_the_step_that_drew_it() {
    let [half, slot] = half_and_slot(0.0);
    let round = ellipse(p(0.0, 0.0), Vec2::new(1.0, 0.0), 1.0, 1.0, tol()).unwrap();
    for closed in [half, slot, round] {
        let table_of = closed.loop_.clone().into_loop();
        let LiftOutcome::Lifted { program, .. } = lift_checked(&table_of, tol()) else {
            panic!("lifts: {:?}", closed.program);
        };
        let again = profile::replay(&program, tol()).unwrap_or_else(|e| panic!("{e}"));
        let forms = |c: &[profile::Step<f64>]| {
            (c.iter())
                .filter(|s| {
                    matches!(
                        s,
                        profile::Step::EllipseTo { .. } | profile::Step::Ellipse { .. }
                    )
                })
                .count()
        };
        assert_eq!(forms(&program), forms(&closed.program), "{program:?}");
        let (one, two) = (validated(&closed.loop_), validated(&again));
        let (one, two) = (one.unwrap(), two.unwrap());
        for (s, t) in one
            .loops()
            .next()
            .unwrap()
            .segments()
            .iter()
            .zip(two.loops().next().unwrap().segments())
        {
            let same = match (&s.kind, &t.kind) {
                (SegmentKind::Arc { arc: a, .. }, SegmentKind::Arc { arc: b, .. }) => {
                    a.centre.distance(b.centre) < 1e-15
                        && (a.radius - b.radius).abs() < 1e-15
                        && (a.sweep - b.sweep).abs() < 1e-15
                }
                (SegmentKind::Line { .. }, SegmentKind::Line { .. }) => true,
                _ => false,
            };
            assert!(same, "{s:?} against {t:?}");
        }
    }
}

/// **What reads the loop as written draws within ε of what was built**:
/// the preview evaluates the ellipse from its start vertex, and the solid's
/// edge is the circle's arc from the same vertex.
#[test]
fn the_written_leg_stands_within_the_tolerance_of_its_circle() {
    let eps = tol().eps();
    for gap in [-0.49, 0.2, 0.49] {
        for sweep in [FRAC_PI_4, FRAC_PI_2, PI] {
            let lp = left_at(gap * eps, sweep, 0.0, false);
            let v = table(lp.clone()).unwrap_or_else(|e| panic!("gap {gap}: {e}"));
            let k = usize::from(
                v.loops().next().unwrap().vertices()[0].distance(lp.vertices()[0]) > 0.0,
            );
            let SegmentKind::Arc { arc, .. } = v.loops().next().unwrap().segments()[k].kind else {
                panic!("gap {gap}: a circle's arc");
            };
            let Segment::Ellipse(ellipse) = lp.segments()[0] else {
                panic!("gap {gap}: an ellipse arc as written");
            };
            for i in 0..=16 {
                let s = f64::from(i) / 16.0;
                let a = lp.vertices()[0];
                let off = ellipse.point_from(a, s).distance(arc.point_from(a, s));
                assert!(off <= eps, "gap {gap}, sweep {sweep}, at {s}: {off:e}");
            }
        }
    }
}

/// **An open chain's leg takes the same form**, by the same choice: a path
/// is not validated as a loop, and what sweeps along it asks for the legs in
/// form. The chain itself holds what was written.
#[test]
fn a_paths_round_leg_is_a_circles_arc_to_what_sweeps_along_it() {
    let band = geom_core::Band::linear(tol()).expect("a band");
    for step in STEPS {
        let factor = 1.0 + step * tol().eps();
        // Along x, a quarter turn up, and on along y.
        let path = start(p(0.0, 0.0))
            .toward(1.0, 0.0, tol())
            .and_then(|t| t.line(1.0, tol()))
            .and_then(|t| {
                t.tangent().ellipse_to(
                    Stretched {
                        c: p(1.0, 1.0),
                        along: Vec2::new(1.0, 0.0),
                        factor,
                        winding: ArcSweep::Ccw,
                        p: p(1.0 + factor, 1.0),
                    },
                    tol(),
                )
            })
            .and_then(|t| t.tangent().line(1.0, tol()))
            .and_then(|t| t.end(tol()))
            .unwrap_or_else(|e| panic!("step {step}: {e}"));
        let ellipses = |legs: &[profile::Leg<f64>]| {
            (legs.iter())
                .filter(|l| matches!(l.segment, profile::ConstructedSegment::Ellipse { .. }))
                .count()
        };
        let written: Vec<_> = path.chain.legs().collect();
        assert_eq!(ellipses(&written), 1, "step {step}");
        let formed = path.chain.legs_in_form(1.0, band);
        assert_eq!(formed.len(), 3, "step {step}");
        assert_eq!(ellipses(&formed) == 0, round_at(step), "step {step}");
        for (a, b) in written.iter().zip(&formed) {
            assert!(a.from.same_bits(b.from) && a.to.same_bits(b.to));
        }
    }
}

/// **On a path the rest of the path is a lever too**: a sweep lays each leg
/// from the frame that the last one left, so an arc that ends an eighth of a
/// turn from the axes, its tangent `g` off, moves the end of a run after it
/// by `g` for each metre. Past ε the ellipse arc stays; and so it does where
/// the section reaches that far from the path.
///
/// Red where a path's leg is chosen as a loop's is.
#[test]
fn a_path_is_swept_where_it_was_drawn() {
    let band = geom_core::Band::linear(tol()).expect("a band");
    let round = |gap: f64, run: f64, reach: f64| {
        let factor = 1.0 + gap * tol().eps();
        let (s, c) = (-FRAC_PI_4).sin_cos();
        let path = start(p(0.0, 0.0))
            .toward(1.0, 0.0, tol())
            .and_then(|t| t.line(1.0, tol()))
            .and_then(|t| {
                let bend = Stretched {
                    c: p(1.0, 1.0),
                    along: Vec2::new(1.0, 0.0),
                    factor,
                    winding: ArcSweep::Ccw,
                    p: p(1.0 + factor * c, 1.0 + s),
                };
                t.tangent().ellipse_to(bend, tol())
            })
            .and_then(|t| t.tangent().line(run, tol()))
            .and_then(|t| t.end(tol()))
            .unwrap_or_else(|e| panic!("gap {gap}, run {run}: {e}"));
        let legs = path.chain.legs_in_form(reach, band);
        assert_eq!(legs.len(), 3);
        !matches!(legs[1].segment, profile::ConstructedSegment::Ellipse { .. })
    };
    for gap in [-0.45, 0.45] {
        assert!(round(gap, 1.0, 0.5));
        assert!(!round(gap, 10.0, 0.5));
        assert!(!round(gap, 1.0, 10.0));
        assert!(round(gap / 100.0, 100.0, 0.5));
    }
    for (run, reach) in [(1.0, 0.5), (1000.0, 0.5), (1.0, 1000.0)] {
        assert!(round(0.0, run, reach));
    }
}

/// **A section's far corner is off by the path's end and the frame's turn
/// together**: a quarter bend after a run carries both one way, so a
/// section within ε by each alone is not by the two. And **the turns of two
/// round legs compose**, each within ε over a reach where the two are not.
///
/// Red where the greater of the two is read, and where the last round leg's
/// turn stands for them all.
#[test]
fn a_paths_strays_add() {
    let (band, eps) = (geom_core::Band::linear(tol()).expect("a band"), tol().eps());
    let is_round = |path: &profile::OpenPath<f64>, reach: f64| {
        let legs = path.chain.legs_in_form(reach, band);
        (legs.iter()).all(|l| !matches!(l.segment, profile::ConstructedSegment::Ellipse { .. }))
    };
    let start = || {
        start(p(0.0, 0.0))
            .toward(1.0, 0.0, tol())
            .and_then(|t| t.line(1.0, tol()))
            .expect("the first run")
    };
    // An eighth of a turn from `from`, on the ellipse `gap` longer along the
    // way in, and the way out.
    let bend = |gap: f64, from: Point2<f64>, along: Vec2<f64>| {
        let (s, c) = FRAC_PI_4.sin_cos();
        let left = Vec2::new(-along.y, along.x);
        let factor = 1.0 + gap * eps;
        let end = from + along * (factor * s) + left * (1.0 - c);
        let bend = Stretched {
            c: from + left,
            along,
            factor,
            winding: ArcSweep::Ccw,
            p: end,
        };
        (bend, end, (along * (factor * c) + left * s).normalize())
    };
    for gap in [-0.45, 0.45] {
        let (first, end, out) = bend(gap, p(1.0, 0.0), Vec2::new(1.0, 0.0));
        let run = 2.0;
        let quarter = end + out * run + (out + Vec2::new(-out.y, out.x)) * 0.6;
        let turned = start()
            .tangent()
            .ellipse_to(first, tol())
            .and_then(|t| t.tangent().line(run, tol()))
            .and_then(|t| t.tangent().arc_to(profile::End { p: quarter }, tol()))
            .and_then(|t| t.end(tol()))
            .unwrap_or_else(|e| panic!("gap {gap}: {e}"));
        assert!(is_round(&turned, 0.2), "gap {gap}");
        assert!(!is_round(&turned, 3.5), "gap {gap}, a wide section");

        let run = 0.5;
        let (second, _, _) = bend(gap, end + out * run, out);
        let twice = start()
            .tangent()
            .ellipse_to(first, tol())
            .and_then(|t| t.tangent().line(run, tol()))
            .and_then(|t| t.tangent().ellipse_to(second, tol()))
            .and_then(|t| t.end(tol()))
            .unwrap_or_else(|e| panic!("gap {gap}, twice: {e}"));
        assert!(is_round(&twice, 0.2), "gap {gap}, twice");
        assert!(!is_round(&twice, 0.7), "gap {gap}, twice, a wide section");
    }
}

/// **A path's leg reads its joints as a loop's does**: a corner whose turn
/// is just past the band keeps the ellipse beside it, and a joint that runs
/// on into an arc of nearly the leg's radius does.
///
/// Red where a path's joints are not read, or its corners read as smooth.
#[test]
fn a_paths_joints_keep_the_ellipse_as_a_loops_do() {
    let (band, eps) = (geom_core::Band::linear(tol()).expect("a band"), tol().eps());
    let bend = |gap: f64, to: f64| {
        let factor = 1.0 + gap * eps;
        Stretched {
            c: p(0.0, 1.0),
            along: Vec2::new(1.0, 0.0),
            factor,
            winding: ArcSweep::Ccw,
            p: p(factor * to.cos(), 1.0 + to.sin()),
        }
    };
    let is_round = |path: &profile::OpenPath<f64>| {
        let legs = path.chain.legs_in_form(0.5, band);
        (legs.iter()).all(|l| !matches!(l.segment, profile::ConstructedSegment::Ellipse { .. }))
    };
    // From a line along x into a quarter turn, off it by a corner.
    let corner = |gap: f64, past: f64| {
        let turn = (tol().k() + past) * eps;
        let path = start(p(-turn.cos(), turn.sin()))
            .line_to(p(0.0, 0.0), tol())
            .and_then(|t| t.ellipse_to(bend(gap, 0.0), tol()))
            .and_then(|t| t.end(tol()))
            .unwrap_or_else(|e| panic!("corner {gap}, {past}: {e}"));
        is_round(&path)
    };
    assert!(corner(0.4, 2.0));
    assert!(!corner(0.4, 0.6));
    assert!(corner(0.05, 0.6));
    // An eighth of a turn, and on along an arc of radius `rho`.
    let onto = |gap: f64, rho: f64| {
        let leg = bend(gap, -FRAC_PI_4);
        let along = Vec2::new(leg.factor, 1.0).normalize();
        let centre = leg.p + Vec2::new(-along.y, along.x) * rho;
        let next = geom_core::Arc2 {
            centre,
            radius: rho,
            sweep: 0.4,
        };
        let path = start(p(-1.0, 0.0))
            .toward(1.0, 0.0, tol())
            .and_then(|t| t.line(1.0, tol()))
            .and_then(|t| t.tangent().ellipse_to(leg, tol()))
            .and_then(|t| {
                t.tangent().arc_to(
                    profile::End {
                        p: next.landing(leg.p),
                    },
                    tol(),
                )
            })
            .and_then(|t| t.end(tol()))
            .unwrap_or_else(|e| panic!("onto {gap}, {rho}: {e}"));
        is_round(&path)
    };
    assert!(onto(0.45, 0.5));
    assert!(!onto(0.45, 0.9));
    assert!(onto(0.0, 0.9));
}
