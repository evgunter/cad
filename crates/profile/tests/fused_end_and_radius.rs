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

/// The unit circle leaving the origin along `+x`, turning left for a
/// `turn` of 1 and right for −1: its point `angle` round from there.
fn round(angle: f64, turn: f64) -> Point2<f64> {
    pt(angle.sin(), turn * (1.0 - angle.cos()))
}

/// The six modes with a point of their own, that point `angle` round
/// [`round`]'s circle, each with the tip it leaves.
fn sides_ending_at(angle: f64, turn: f64) -> Vec<(Vec<Step<f64>>, ArcData<f64>)> {
    let (side, winding) = if turn > 0.0 {
        (ArcSide::Left, ArcSweep::Ccw)
    } else {
        (ArcSide::Right, ArcSweep::Cw)
    };
    let point = vec![Step::At(pt(0.0, 0.0))];
    let p = round(angle, turn);
    let target = Target::Point(p);
    vec![
        (authored(), end(p.x, p.y)),
        (inherited(), end(p.x, p.y)),
        (
            authored(),
            ArcData::Sweep {
                r: 1.0,
                side,
                angle,
            },
        ),
        (
            authored(),
            ArcData::ArcLen {
                r: 1.0,
                side,
                len: angle,
            },
        ),
        (
            point.clone(),
            ArcData::Bulge {
                target,
                b: turn * (angle / 4.0).tan(),
            },
        ),
        (
            point.clone(),
            ArcData::Via {
                q: round(angle / 2.0, turn),
                target,
            },
        ),
        (
            point,
            ArcData::Center {
                c: pt(0.0, turn),
                winding,
                target,
            },
        ),
    ]
}

/// `spec`'s side rounded onto a line heading in to the circle's centre
/// from the point `corner` round it, and anchored short of the centre, so
/// that the one crossing behind that anchor is the corner.
fn rounded_at(lead: &[Step<f64>], spec: ArcData<f64>, corner: f64, turn: f64) -> Vec<Step<f64>> {
    let c = round(corner, turn);
    let (dx, dy) = (-c.x, turn - c.y);
    let mut steps = lead.to_vec();
    steps.extend([
        Step::ArcFillet { spec, radius: 0.01 },
        Step::Toward { dx, dy },
        Step::FarEndTo(pt(c.x + 0.5 * dx, c.y + 0.5 * dy)),
        Step::LineTo(Target::Start),
    ]);
    steps
}

/// **The run reaches a side's own point before the trim, however far
/// round the point is**: a corner up to half a turn past the point is
/// rounded, and one on the leg before it refuses, more than half a turn
/// before it too, where it lies ahead of the point the short way round.
#[test]
fn a_run_passes_the_sides_point_however_far_round_it_is() {
    for turn in [1.0, -1.0] {
        for corner in [0.8, 2.5, 4.0, 5.5] {
            let before = [0.02, 0.5, 3.0].map(|d| (corner - d, true));
            let after = [0.02, 0.5, 3.0, 3.1, 3.2, 3.5, 5.0].map(|d| (corner + d, false));
            for (angle, draws) in before.into_iter().chain(after) {
                if !(0.05..6.2).contains(&angle) {
                    continue;
                }
                for (lead, spec) in sides_ending_at(angle, turn) {
                    let what = format!("{spec:?} ends at {angle}, the corner is at {corner}");
                    let steps = rounded_at(&lead, spec, corner, turn);
                    assert_eq!(
                        try_replay_at::<Interval>(&steps).is_ok(),
                        draws,
                        "{what}, Interval"
                    );
                    let replayed = try_replay_at::<f64>(&steps);
                    assert_eq!(replayed.is_ok(), draws, "{what}, f64");
                    let Ok(lp) = replayed else { continue };
                    let run = lead.len().saturating_sub(2);
                    let Segment::Arc(arc) = lp.into_loop().segments()[run] else {
                        panic!("{what}: the run is an arc");
                    };
                    assert!(
                        arc.sweep * turn > angle && arc.sweep * turn < corner,
                        "{what}: the run sweeps {}",
                        arc.sweep
                    );
                }
            }
        }
    }
}

/// A side whose point is three quarters round, onto a line that crosses
/// its circle in the first quarter: the run would stop there, a whole
/// half turn short of the point.
#[test]
fn a_corner_before_a_far_point_is_not_ahead_of_it() {
    for (lead, spec) in sides_ending_at(3.0 * FRAC_PI_2, 1.0) {
        let mut steps = lead;
        steps.extend([
            Step::ArcFillet { spec, radius: 0.1 },
            Step::Toward { dx: 0.0, dy: -1.0 },
            Step::FarEndTo(pt(0.7, -2.0)),
            Step::LineTo(Target::Start),
        ]);
        assert!(try_replay_at::<f64>(&steps).is_err(), "{steps:?}, f64");
        assert!(
            try_replay_at::<Interval>(&steps).is_err(),
            "{steps:?}, Interval"
        );
    }
}

/// Whether `steps` refuse one corner, for a run that would not hold its
/// side's own point.
fn leaves_the_point_out<T: profile::ArcCarrierScalar>(steps: &[Step<f64>]) -> bool {
    let Err(ReplayError {
        kind: ReplayErrorKind::Path(refusal),
        ..
    }) = try_replay_at::<T>(steps)
    else {
        return false;
    };
    matches!(
        corners(&refusal),
        [one] if matches!(one.reason, CornerReason::PointOffTrimmedRun)
    )
}

/// **What a run has to hold is the side's point, and not that its corner
/// be on it**: a corner just past the tip, trimmed back past it, is
/// rounded. The point is 4.5 rad round the unit circle, and the arrival is the line `x = c` going down, across the tip. The fillet's
/// circle is outside the unit one, its centre `r` before the line, so
/// the run ends where the spoke through that centre does, a forward
/// angle from the tip in closed form: short of the tip while `c < r`.
#[test]
fn a_run_trimmed_back_past_the_tip_holds_the_sides_point() {
    let r = 0.2;
    let slides = [
        -0.1, -1e-3, -2e-8, -5e-9, 0.0, 5e-9, 2e-8, 1e-3, 0.1, 0.15, 0.21, 0.3,
    ];
    for (lead, spec) in sides_ending_at(4.5, 1.0) {
        let run = lead.len().saturating_sub(2);
        for c in slides {
            let what = format!("{spec:?}, the arrival at x = {c}");
            let mut steps = lead.clone();
            steps.extend([
                Step::ArcFillet { spec, radius: r },
                Step::Toward { dx: 0.0, dy: -1.0 },
                Step::FarEndTo(pt(c, -1.0)),
                Step::LineTo(Target::Point(pt(3.0, -1.0))),
                Step::LineTo(Target::Point(pt(3.0, -0.03))),
                Step::LineTo(Target::Start),
            ]);
            let past_the_tip = ((c - r) / (1.0 + r)).asin();
            if past_the_tip > 0.0 {
                assert!(leaves_the_point_out::<f64>(&steps), "{what}, f64");
                assert!(leaves_the_point_out::<Interval>(&steps), "{what}, Interval");
                continue;
            }
            assert!(
                try_replay_at::<Interval>(&steps).is_ok(),
                "{what}, Interval"
            );
            let lp = drawn::<f64>(&steps);
            // A leg before the tip lies along the fillet's way out.
            if run == 0 {
                validates(&lp, &what);
            }
            let Segment::Arc(arc) = lp.into_loop().segments()[run] else {
                panic!("{what}: the run is an arc");
            };
            assert!(
                (arc.sweep - (2.0 * PI + past_the_tip)).abs() < 1e-12,
                "{what}: the run sweeps {}",
                arc.sweep
            );
        }
    }
}

/// **A straight side's vertex is the target as written**, off the
/// heading's line by less than the tolerance or not, and its run is the
/// segment `arc_to` stores there.
#[test]
fn a_straight_sides_vertex_is_the_written_target() {
    let off = 0.5 * tol().eps();
    for lead in [authored(), inherited()] {
        let run = lead.len().saturating_sub(2);
        let mut steps = lead.clone();
        steps.extend([
            Step::ArcFillet {
                spec: end(1.0, off),
                radius: 1.0,
            },
            Step::Toward { dx: 0.0, dy: 1.0 },
            Step::FarEndTo(pt(2.0, 1.5)),
            Step::LineTo(Target::Point(pt(-2.0, 1.5))),
            Step::LineTo(Target::Start),
        ]);
        let lp = drawn::<f64>(&steps);
        validates(&lp, "the run ends at the target");
        let v = lp.clone().into_loop().vertices()[run + 1];
        assert_eq!(
            (v.x.to_bits(), v.y.to_bits()),
            (1.0_f64.to_bits(), off.to_bits())
        );
        let mut sharp = lead.clone();
        sharp.extend([
            Step::ArcTo(end(1.0, off)),
            Step::LineTo(Target::Point(pt(-2.0, 1.5))),
            Step::LineTo(Target::Start),
        ]);
        assert_eq!(
            format!("{:?}", lp.segments()[run]),
            format!("{:?}", drawn::<f64>(&sharp).segments()[run]),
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
    let onto_a_line = |spec| {
        vec![
            Step::ArcFillet { spec, radius: 0.1 },
            Step::Toward { dx: 0.0, dy: 1.0 },
            Step::FarEndTo(pt(2.0, 3.0)),
            Step::Toward { dx: -1.0, dy: -1.5 },
        ]
    };
    let onto_an_arc = |spec| {
        vec![
            Step::ArcFilletArc {
                spec,
                radius: 0.25,
                spec2: ArcData::Center {
                    c: pt(0.0, 0.0),
                    winding: ArcSweep::Ccw,
                    target: Target::Point(pt(0.0, 2.0)),
                },
            },
            Step::Toward { dx: -1.0, dy: -2.0 },
        ]
    };
    for y in [0.0, 0.25] {
        for side in [onto_a_line(end(1.0, y)), onto_an_arc(end(1.0, y))] {
            let steps = [
                authored(),
                side,
                vec![Step::Fillet { radius: 0.1 }, Step::CloseTo],
            ]
            .concat();
            let e = try_replay_at::<f64>(&steps).expect_err("an arc first side");
            assert!(
                matches!(&e.kind, ReplayErrorKind::Path(p) if p.kind() == PathErrorKind::SeamRetrimsArcFirstSide),
                "{steps:?}: {e:?}"
            );
        }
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
