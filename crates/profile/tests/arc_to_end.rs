//! **`arc_to(End { p })` from a directed tip** (PATHS-DESIGN §2
//! "Legs"): the one arc that leaves along the bound heading and ends at
//! `p`. Each program is replayed at `f64` and at `Interval` through the
//! driver, which calls the typed binders, so a row is a claim about both
//! surfaces at both scalars.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{tol, try_replay_at};
use geom_core::{Interval, Point2, Real};
use profile::{
    ArcData, ArcSweep, ConstructedLoop, ConstructedProfile, PathErrorKind, ReplayError,
    ReplayErrorKind, Segment, SketchPlane, Step, Target,
};

fn pt(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn end(target: Target<f64>) -> Step<f64> {
    Step::ArcTo(ArcData::End { target })
}

/// A tip at the origin heading `+x`, by the author's word.
fn authored() -> Vec<Step<f64>> {
    vec![Step::At(pt(0.0, 0.0)), Step::Toward { dx: 1.0, dy: 0.0 }]
}

/// A tip at `(2, 0)` heading `+x`, inherited from the leg there.
fn inherited() -> Vec<Step<f64>> {
    vec![
        Step::At(pt(0.0, 0.0)),
        Step::LineTo(Target::Point(pt(2.0, 0.0))),
        Step::Tangent,
    ]
}

/// A tip at `(0, 2)` heading `-x`, the last side of a stadium behind it,
/// so the arc back to the entry is the cap; its heading authored or
/// inherited.
fn cap(tangent: bool) -> Vec<Step<f64>> {
    let heading = if tangent {
        Step::Tangent
    } else {
        Step::Turn(0.5)
    };
    vec![
        Step::At(pt(0.0, 0.0)),
        Step::LineTo(Target::Point(pt(3.0, 0.0))),
        Step::LineTo(Target::Point(pt(3.0, 2.0))),
        Step::LineTo(Target::Point(pt(0.0, 2.0))),
        heading,
    ]
}

/// What a replay says, whole: the loop's bits, or the step refused at
/// and why.
fn answer<T: Real>(replayed: Result<ConstructedLoop<T>, ReplayError<T>>) -> String {
    match replayed {
        Ok(lp) => format!("{lp:?}"),
        Err(e) => format!("step {}: {:?}", e.step(), e.kind),
    }
}

/// **`tangent_arc_to(t)` is `arc_to(End { p: t })`**, bit for bit, from
/// an authored tip and an inherited one, to each target, where it draws
/// and where it refuses.
#[test]
fn end_is_tangent_arc_to_bit_for_bit() {
    let points = [
        (1.0, 1.0),
        (1.0, -0.3),
        (-1.0, 0.7),
        // On the heading's line: the tips, ahead of them and behind.
        (0.0, 0.0),
        (2.0, 0.0),
        (5.0, 0.0),
        (-5.0, 0.0),
    ];
    let mut cells: Vec<(Vec<Step<f64>>, Target<f64>)> = Vec::new();
    for (x, y) in points {
        cells.push((authored(), Target::Point(pt(x, y))));
        cells.push((inherited(), Target::Point(pt(x, y))));
    }
    for tangent in [false, true] {
        cells.push((cap(tangent), Target::Start));
        cells.push((cap(tangent), Target::StartArriving));
    }
    let (mut drew, mut refused) = (0, 0);
    for (lead, target) in cells {
        let with = |leg: Step<f64>| {
            let mut steps = lead.clone();
            steps.push(leg);
            if matches!(target, Target::Point(_)) {
                steps.push(Step::LineTo(Target::Point(pt(1.5, 4.0))));
                steps.push(Step::LineTo(Target::Start));
            }
            steps
        };
        let (old, new) = (with(Step::TangentArcTo(target)), with(end(target)));
        let f = try_replay_at::<f64>(&new);
        match f {
            Ok(_) => drew += 1,
            Err(_) => refused += 1,
        }
        assert_eq!(
            answer(try_replay_at::<f64>(&old)),
            answer(f),
            "{new:?}, f64"
        );
        assert_eq!(
            answer(try_replay_at::<Interval>(&old)),
            answer(try_replay_at::<Interval>(&new)),
            "{new:?}, Interval"
        );
    }
    assert!(drew >= 8 && refused >= 4, "{drew} drew, {refused} refused");
}

fn refuses(steps: &[Step<f64>], kind: PathErrorKind, what: &str) {
    fn read<T: Real>(
        replayed: Result<ConstructedLoop<T>, ReplayError<T>>,
    ) -> (usize, Option<PathErrorKind>) {
        match replayed {
            Err(e) => (
                e.step(),
                match &e.kind {
                    ReplayErrorKind::Path(p) => Some(p.kind()),
                    ReplayErrorKind::Transition { .. } => None,
                },
            ),
            Ok(_) => panic!("drew, and a refusal was expected"),
        }
    }
    let want = (steps.len() - 1, Some(kind));
    assert_eq!(read(try_replay_at::<f64>(steps)), want, "{what}, f64");
    assert_eq!(
        read(try_replay_at::<Interval>(steps)),
        want,
        "{what}, Interval"
    );
}

/// **`End`'s refusals**: a target at the tip and one straight behind it,
/// which only a full turn reaches; a close tangent at the seam that does
/// not say so, and one that says so and is not.
#[test]
fn end_refuses_what_no_arc_reaches_and_a_seam_said_wrong() {
    for (lead, x, what) in [
        (authored(), 0.0, "at an authored tip"),
        (inherited(), 2.0, "at an inherited tip"),
        (authored(), -5.0, "behind an authored tip"),
        (inherited(), -5.0, "behind an inherited tip"),
    ] {
        let steps = [lead, vec![end(Target::Point(pt(x, 0.0)))]].concat();
        refuses(&steps, PathErrorKind::DegenerateArcChord, what);
    }
    let smooth = [cap(true), vec![end(Target::Start)]].concat();
    refuses(
        &smooth,
        PathErrorKind::SeamTurnWithinTolerance,
        "a smooth seam, undeclared",
    );
    let sharp = [cap(false), vec![end(Target::StartArriving)]].concat();
    refuses(
        &sharp,
        PathErrorKind::SeamArrivalOffDirection,
        "a sharp seam, declared smooth",
    );
}

/// **A target ahead on the heading is the straight segment**, from
/// either tip, and off it the arc leaves along the heading and turns to
/// the target's side.
#[test]
fn end_ahead_is_a_segment_and_off_the_heading_an_arc() {
    for (lead, leg) in [(authored(), 0), (inherited(), 1)] {
        for (y, sense) in [
            (0.0, None),
            (1.0, Some(ArcSweep::Ccw)),
            (-1.0, Some(ArcSweep::Cw)),
        ] {
            let steps = [
                lead.clone(),
                vec![
                    end(Target::Point(pt(5.0, y))),
                    Step::LineTo(Target::Point(pt(1.5, 4.0))),
                    Step::LineTo(Target::Start),
                ],
            ]
            .concat();
            let lp = try_replay_at::<f64>(&steps).unwrap_or_else(|e| panic!("{steps:?}: {e}"));
            ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()])
                .validate(tol())
                .unwrap_or_else(|e| panic!("{steps:?}: {e}"));
            let lp = lp.into_loop();
            let at = lp.vertices()[leg];
            match (lp.segments()[leg], sense) {
                (Segment::Line, None) => {}
                (Segment::Arc(arc), Some(sense)) => {
                    // A centre straight beside the tip is a departure
                    // along the heading.
                    assert!((arc.centre.x - at.x).abs() < 1e-12, "{arc:?} from {at:?}");
                    assert_eq!(arc.sweep > 0.0, sense == ArcSweep::Ccw, "{arc:?}");
                }
                (other, _) => panic!("to y = {y}: {other:?}"),
            }
        }
    }
}
