//! **The fused verbs' `End` and `Radius` at a directed tip**
//! (PATHS-DESIGN §2 "Fillet"): the arc leaves along the bound heading,
//! authored or inherited, and runs on to the fillet that trims it. `End`
//! may not be trimmed past its target; `Radius` is anchored at the tip.
//! Every program is replayed through the driver, which calls the typed
//! binders.
//!
//! One scene serves most rows: the tip at the origin heading `+x`, the
//! unit circle about `(0, 1)` leaving it, the target `(1, 1)` a quarter
//! round it, and an arrival along `y = 1.5` toward `-x`. A fillet of `r`
//! there is centred at height `1.5 - r`, so its run ends past the target
//! under `r = 0.5`, at it at `0.5`, and before it above.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::common;

use common::{corners, quarter_bulge, tol, try_replay_at};
use geom_core::{Interval, Point2, Real};
use profile::{
    ArcData, ArcSide, ArcSweep, ConstructedLoop, ConstructedProfile, CornerReason, OverrunLegs,
    PathError, PathErrorKind, ReplayError, ReplayErrorKind, Segment, SketchPlane, Step, Target,
};

fn pt(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn end(x: f64, y: f64) -> ArcData<f64> {
    ArcData::End {
        target: Target::Point(pt(x, y)),
    }
}

const UNIT_LEFT: ArcData<f64> = ArcData::Radius {
    r: 1.0,
    side: ArcSide::Left,
};

/// The tip at the origin heading `+x` by the author's word.
fn authored() -> Vec<Step<f64>> {
    vec![Step::At(pt(0.0, 0.0)), Step::Toward { dx: 1.0, dy: 0.0 }]
}

/// The same tip, its heading inherited from the leg there.
fn inherited() -> Vec<Step<f64>> {
    vec![
        Step::At(pt(-2.0, 0.0)),
        Step::LineTo(Target::Point(pt(0.0, 0.0))),
        Step::Tangent,
    ]
}

/// `lead`, then `spec`'s side rounded by `radius` onto the arrival along
/// `y = 1.5`, and the close.
fn onto_the_line(lead: &[Step<f64>], spec: ArcData<f64>, radius: f64) -> Vec<Step<f64>> {
    let mut steps = lead.to_vec();
    steps.extend([
        Step::ArcFillet { spec, radius },
        Step::Toward { dx: -1.0, dy: 0.0 },
        Step::FarEndTo(pt(-1.0, 1.5)),
        Step::LineTo(Target::Start),
    ]);
    steps
}

/// The same onto an ARC arrival, the circle of radius 2 about
/// `(-1, 0.5)`, which the unit circle meets heading up and left.
fn onto_the_circle(lead: &[Step<f64>], spec: ArcData<f64>, radius: f64) -> Vec<Step<f64>> {
    let mut steps = lead.to_vec();
    steps.extend([
        Step::ArcFilletArc {
            spec,
            radius,
            spec2: ArcData::Center {
                c: pt(-1.0, 0.5),
                winding: ArcSweep::Ccw,
                target: Target::Point(pt(-1.0, 2.5)),
            },
        },
        Step::LineTo(Target::Start),
    ]);
    steps
}

fn drawn<T: profile::ArcCarrierScalar>(steps: &[Step<f64>]) -> ConstructedLoop<T> {
    try_replay_at::<T>(steps).unwrap_or_else(|e| panic!("{steps:?}: {e}"))
}

fn validates(lp: &ConstructedLoop<f64>, what: &str) {
    ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()])
        .validate(tol())
        .unwrap_or_else(|e| panic!("{what}: {e}"));
}

fn near(a: Point2<f64>, x: f64, y: f64) -> bool {
    (a.x - x).hypot(a.y - y) <= 1e-12
}

/// The centre and radius segment `k` stores, to the bit.
fn carrier<T: Real>(lp: ConstructedLoop<T>, k: usize) -> String {
    match lp.into_loop().segments()[k] {
        Segment::Arc(arc) => format!("{:?} {:?}", arc.centre, arc.radius),
        ref other => panic!("segment {k} is {other:?}"),
    }
}

/// **`arc_to(End { p })` rounded is an edit at the same call site**: the
/// fused side is the sharp arc's own circle, bit for bit, run on past
/// `p`. The heading's joint is read once, by its director: after
/// `.tangent()` a second reading would refuse the turn of nothing.
#[test]
fn a_fused_end_runs_on_along_the_sharp_arcs_circle() {
    for (lead, leg) in [(authored(), 0), (inherited(), 1)] {
        for (x, y) in [(1.0, 1.0), (1.2, 1.0)] {
            let sharp = [
                lead.clone(),
                vec![
                    Step::ArcTo(end(x, y)),
                    Step::LineTo(Target::Point(pt(-1.0, 1.5))),
                    Step::LineTo(Target::Start),
                ],
            ]
            .concat();
            for fused in [
                onto_the_line(&lead, end(x, y), 0.1),
                onto_the_circle(&lead, end(x, y), 0.1),
            ] {
                let what = format!("{fused:?}");
                assert_eq!(
                    carrier(drawn::<f64>(&fused), leg),
                    carrier(drawn::<f64>(&sharp), leg),
                    "{what}, f64"
                );
                assert_eq!(
                    carrier(drawn::<Interval>(&fused), leg),
                    carrier(drawn::<Interval>(&sharp), leg),
                    "{what}, Interval"
                );
                let lp = drawn::<f64>(&fused);
                validates(&lp, &what);
                let t1 = lp.into_loop().vertices()[leg + 1];
                assert!(
                    t1.y > y,
                    "{what}: the run ends at {t1:?}, before its target"
                );
            }
        }
    }
}

/// The anchor-fit refusal of `steps`' one corner that reached the
/// construction, on the incoming side.
fn passes_the_anchor(steps: &[Step<f64>]) -> bool {
    match try_replay_at::<f64>(steps) {
        Err(ReplayError {
            kind: ReplayErrorKind::Path(e),
            ..
        }) => corners(&e).iter().any(|c| {
            matches!(
                &c.reason,
                CornerReason::AnchorOutsideTrimmedExtent { overrun, .. }
                    if *overrun == OverrunLegs::One(profile::FilletLeg::Incoming)
            )
        }),
        _ => false,
    }
}

/// **A fused side's own point bounds the trim, in every mode that has
/// one**: a run that ends there is drawn to it, and one that would end
/// before it refuses.
#[test]
fn a_run_ends_at_the_sides_point_and_never_before_it() {
    let point = vec![Step::At(pt(0.0, 0.0))];
    let s = 0.5_f64.sqrt();
    let to = Target::Point(pt(1.0, 1.0));
    let cells = [
        (authored(), end(1.0, 1.0)),
        (inherited(), end(1.0, 1.0)),
        (
            authored(),
            ArcData::Sweep {
                r: 1.0,
                side: ArcSide::Left,
                angle: FRAC_PI_2,
            },
        ),
        (
            authored(),
            ArcData::ArcLen {
                r: 1.0,
                side: ArcSide::Left,
                len: FRAC_PI_2,
            },
        ),
        (
            point.clone(),
            ArcData::Bulge {
                target: to,
                b: quarter_bulge(),
            },
        ),
        (
            point.clone(),
            ArcData::Via {
                q: pt(s, 1.0 - s),
                target: to,
            },
        ),
        (
            point,
            ArcData::Center {
                c: pt(0.0, 1.0),
                winding: ArcSweep::Ccw,
                target: to,
            },
        ),
    ];
    for (lead, spec) in cells {
        let what = format!("{spec:?} after {lead:?}");
        let run = lead.len().saturating_sub(2);
        for (radius, x) in [(0.4, None), (0.5, Some(1.0))] {
            let lp = drawn::<f64>(&onto_the_line(&lead, spec, radius));
            validates(&lp, &what);
            let lp = lp.into_loop();
            let v = lp.vertices();
            assert_eq!(v.len(), run + 4, "{what}, r = {radius}: {v:?}");
            assert!(
                matches!(lp.segments()[run], Segment::Arc(_)),
                "{what}, r = {radius}: the run in is drawn"
            );
            if let Some(x) = x {
                assert!(
                    near(v[run + 1], x, 1.0) && near(v[run + 2], 0.5, 1.5),
                    "{what}: the fillet leaves the side's point: {v:?}"
                );
            }
        }
        assert!(
            passes_the_anchor(&onto_the_line(&lead, spec, 0.6)),
            "{what}: a trim past the side's point refuses"
        );
    }
}

/// **`End` ahead on the heading is the straight segment**, so the fused
/// side is the heading's ray, bounded by the target as an arc is by its
/// own: `fillet(r)`'s loop where the run ends past the target.
#[test]
fn a_fused_end_ahead_on_the_heading_rounds_the_ray() {
    let line = |lead: &[Step<f64>], opens: Step<f64>| {
        let mut steps = lead.to_vec();
        steps.extend([
            opens,
            Step::Toward { dx: 0.0, dy: 1.0 },
            Step::FarEndTo(pt(2.0, 1.5)),
            Step::LineTo(Target::Point(pt(-2.0, 1.5))),
            Step::LineTo(Target::Start),
        ]);
        steps
    };
    let circle = ArcData::Center {
        c: pt(0.0, 0.0),
        winding: ArcSweep::Ccw,
        target: Target::Point(pt(0.0, 2.0)),
    };
    let arc = |lead: &[Step<f64>], opens: Step<f64>| {
        let mut steps = lead.to_vec();
        steps.extend([opens, Step::LineTo(Target::Start)]);
        steps
    };
    let spec = end(1.0, 0.0);
    for (lead, run) in [(authored(), 0), (inherited(), 1)] {
        let on_line = |radius| line(&lead, Step::ArcFillet { spec, radius });
        let on_arc = |radius| {
            arc(
                &lead,
                Step::ArcFilletArc {
                    spec,
                    radius,
                    spec2: circle,
                },
            )
        };
        // (radius past the target, at it, before it)
        for (what, fused, plain, [past, at, before]) in [
            (
                "a line arrival",
                &on_line as &dyn Fn(f64) -> Vec<Step<f64>>,
                line(&lead, Step::Fillet { radius: 0.5 }),
                [0.5, 1.0, 1.25],
            ),
            (
                "an arc arrival",
                &on_arc,
                arc(
                    &lead,
                    Step::FilletArc {
                        radius: 0.5,
                        spec: circle,
                    },
                ),
                [0.5, 0.75, 0.875],
            ),
        ] {
            let lp = drawn::<f64>(&fused(past));
            validates(&lp, what);
            assert_eq!(
                format!("{lp:?}"),
                format!("{:?}", drawn::<f64>(&plain)),
                "{what}, f64"
            );
            assert_eq!(
                format!("{:?}", drawn::<Interval>(&fused(past))),
                format!("{:?}", drawn::<Interval>(&plain)),
                "{what}, Interval"
            );
            let lp = drawn::<f64>(&fused(at));
            validates(&lp, what);
            let v = lp.into_loop();
            assert!(
                near(v.vertices()[run + 1], 1.0, 0.0),
                "{what}: the run is drawn to the target: {:?}",
                v.vertices()
            );
            assert!(
                passes_the_anchor(&fused(before)),
                "{what}: a trim past the target refuses"
            );
        }
    }
}

/// **A side `End` authors is an arc side at every value of its target**:
/// a seam fillet may not retrim it, though the target lies on the
/// heading and the side is drawn straight.
#[test]
fn a_straight_fused_side_is_no_line_for_a_seam_fillet() {
    for y in [0.0, 0.25] {
        let steps = [
            authored(),
            vec![
                Step::ArcFillet {
                    spec: end(1.0, y),
                    radius: 0.1,
                },
                Step::Toward { dx: 0.0, dy: 1.0 },
                Step::FarEndTo(pt(2.0, 3.0)),
                Step::Toward { dx: -1.0, dy: -1.5 },
                Step::Fillet { radius: 0.1 },
                Step::CloseTo,
            ],
        ]
        .concat();
        let e = try_replay_at::<f64>(&steps).expect_err("an arc first side");
        assert!(
            matches!(&e.kind, ReplayErrorKind::Path(p) if p.kind() == PathErrorKind::SeamRetrimsArcFirstSide),
            "y = {y}: {e:?}"
        );
    }
}

/// **`Radius` after `.tangent()` is the bare leg-end `Radius`**, bit for
/// bit, off a straight leg and an arc one, to a line arrival and an arc
/// one, where it draws and where it refuses.
#[test]
fn radius_after_tangent_is_the_leg_ends_own_extension() {
    fn told<T: Real>(r: Result<ConstructedLoop<T>, ReplayError<T>>) -> Result<String, String> {
        r.map(|lp| format!("{lp:?}")).map_err(|e| match e.kind {
            ReplayErrorKind::Path(p) => format!("{:?}", p.refusal()),
            other => format!("{other:?}"),
        })
    }
    let straight = inherited()[..2].to_vec();
    let bent = vec![
        Step::At(pt(-1.5, -0.25)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::ArcTo(ArcData::Sweep {
            r: 2.0,
            side: ArcSide::Left,
            angle: 0.6,
        }),
    ];
    let (mut drew, mut refused) = (0, 0);
    for leg_end in [straight, bent] {
        let tangent = [leg_end.clone(), vec![Step::Tangent]].concat();
        for spec in [
            UNIT_LEFT,
            ArcData::Radius {
                r: 1.375,
                side: ArcSide::Left,
            },
            ArcData::Radius {
                r: 1.0,
                side: ArcSide::Right,
            },
            ArcData::Radius {
                r: 0.0,
                side: ArcSide::Left,
            },
        ] {
            for radius in [0.0, 0.1, 0.3] {
                for onto in [onto_the_line, onto_the_circle] {
                    let (bare, after) =
                        (onto(&leg_end, spec, radius), onto(&tangent, spec, radius));
                    let f = told(try_replay_at::<f64>(&after));
                    match &f {
                        Ok(_) => drew += 1,
                        Err(_) => refused += 1,
                    }
                    assert_eq!(told(try_replay_at::<f64>(&bare)), f, "{after:?}, f64");
                    assert_eq!(
                        told(try_replay_at::<Interval>(&bare)),
                        told(try_replay_at::<Interval>(&after)),
                        "{after:?}, Interval"
                    );
                }
            }
        }
    }
    assert!(drew >= 8 && refused >= 8, "{drew} drew, {refused} refused");
}

/// **`Radius` after an authored direction** is the circle tangent to that
/// ray at the tip, on the authored side, run forward to the trim. The
/// joint at the tip is the corner the author turned there, and no
/// tangency is constructed at it.
#[test]
fn radius_after_an_angle_is_tangent_to_that_ray() {
    let theta = 0.5_f64;
    let lead = vec![
        Step::At(pt(-2.0, 0.0)),
        Step::LineTo(Target::Point(pt(0.0, 0.0))),
        Step::Angle(theta),
    ];
    let lp = drawn::<f64>(&onto_the_line(&lead, UNIT_LEFT, 0.1));
    validates(&lp, "the rounded corner");
    assert!(
        !lp.constructed_joints().contains(&1) && lp.constructed_joints().contains(&2),
        "{:?}",
        lp.constructed_joints()
    );
    let lp = lp.into_loop();
    let Segment::Arc(arc) = lp.segments()[1] else {
        panic!("{:?}", lp.segments());
    };
    assert!(
        near(arc.centre, -theta.sin(), theta.cos()) && arc.radius.to_bits() == 1.0_f64.to_bits(),
        "{arc:?}"
    );
    assert!(
        arc.sweep > 0.0 && arc.sweep < PI,
        "forward to the trim: {arc:?}"
    );
}

/// A target the heading reaches by no arc refuses as `arc_to`'s does, at
/// the fused step.
#[test]
fn a_fused_end_refuses_what_no_arc_reaches() {
    for (x, y) in [(0.0, 0.0), (-3.0, 0.0)] {
        let steps = onto_the_line(&authored(), end(x, y), 0.1);
        let e = try_replay_at::<f64>(&steps).expect_err("no arc");
        assert!(
            e.step() == 2
                && matches!(
                    &e.kind,
                    ReplayErrorKind::Path(PathError::DegenerateArcChord { .. })
                ),
            "({x}, {y}): {e:?}"
        );
    }
}
