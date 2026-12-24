//! **The form of a nearly round ellipse arc** (`round_leg::circle_for`):
//! a circle's arc where one stands in for it to within ε, its ends and
//! its joints included, and the ellipse arc everywhere else. No arc
//! refuses for being nearly round.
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
    Open, Profile, ProfileError, ProfileLoop, RawLoop, Segment, SegmentKind, SegmentShape,
    SketchPlane, Start, Stretched, ValidatedProfile, ellipse,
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

/// What validation makes of a loop with an ellipse leg beside another
/// segment: `Some` where every ellipse leg took a circle's arc, and
/// `None` where one stayed and its pair is not read yet.
fn beside<T: core::fmt::Debug>(got: Result<T, ProfileError>, what: &str) -> Option<T> {
    match got {
        Ok(v) => Some(v),
        Err(ProfileError::EllipsePairUnbuilt { .. }) => None,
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
            let out = &v.loops()[0];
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
    let half = Open
        .at(p(1.0, 0.0))
        .ellipse_to(end(p(0.0, 0.0), -1.0), tol())
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("half at {step}: {e}"));
    let slot = Open
        .at(p(-1.0, 0.0))
        .ellipse_to(end(p(0.0, 0.0), 1.0), tol())
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| t.tangent().ellipse_to(end(p(0.0, 5.0), -1.0), tol()))
        .and_then(|t| t.continue_to(Start.arrives_tangent(), tol()))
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
            let out = &v.loops()[0];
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

/// **A smooth joint's turn counts against the circle**, at the radius of
/// the leg: a leg that a circle's arc would stand in for alone keeps its
/// ellipse where its joint has already used the tolerance.
///
/// Red where the form is read off the leg alone, as `2g`.
#[test]
fn a_turn_at_a_smooth_joint_keeps_the_ellipse() {
    let eps = tol().eps();
    for reversed in [false, true] {
        let round = |gap: f64, turn: f64| {
            let lp = left_at(gap * eps, FRAC_PI_4, turn * eps, reversed);
            let what = format!("gap {gap}, turn {turn}, reversed {reversed}");
            let got = beside(table(lp), &what);
            if let Some(v) = &got {
                assert_eq!(v.loops()[0].tangent_joints().len(), 1, "{what}");
            }
            got.is_some()
        };
        assert!(round(0.3, 0.0));
        assert!(round(0.0, 0.8));
        assert!(!round(0.3, 0.8));
        assert!(!round(0.3, -0.8));
    }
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
            assert!(v.loops()[0].tangent_joints().is_empty());
        }
        got.is_some()
    };
    assert!(round(0.4, 2.0));
    assert!(!round(0.4, 0.6));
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
    let out = &v.loops()[0];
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
        v.loops()[0].segments()[3].kind,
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
    matches!(v.loops()[0].segments()[0].kind, SegmentKind::Arc { .. })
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
    let slope = whole(Dual::new(1.0, 1.0)).validate_guided(tol(), &circle);
    assert!(slope.is_ok_and(|v| is_circle(&v)));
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
        for (s, t) in one.loops()[0]
            .segments()
            .iter()
            .zip(two.loops()[0].segments())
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
            let k = usize::from(v.loops()[0].vertices()[0].distance(lp.vertices()[0]) > 0.0);
            let SegmentKind::Arc { arc, .. } = v.loops()[0].segments()[k].kind else {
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
        let path = Open
            .at(p(0.0, 0.0))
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
        let formed = path.chain.legs_in_form(band);
        assert_eq!(formed.len(), 3, "step {step}");
        assert_eq!(ellipses(&formed) == 0, round_at(step), "step {step}");
        for (a, b) in written.iter().zip(&formed) {
            assert!(a.from.same_bits(b.from) && a.to.same_bits(b.to));
        }
    }
}
