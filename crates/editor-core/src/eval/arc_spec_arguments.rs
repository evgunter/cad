//! **Every argument of every arc mode is read** by what tells two
//! programs apart: the content key's `f64` stream and its lane stream,
//! the program's equality, and the walk over the targets a step writes.

#![allow(clippy::expect_used, clippy::panic)]

use super::{KeyHasher, feed_lane_step, feed_step};
use crate::program::{
    LoopProgram, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, TraceCrossing,
    TracePassage,
};
use geom_core::Point2;
use profile::{ArcData, ArcMode, ArcSide, ArcSweep, Step, Target};

/// What a respelling of a spec moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moves {
    /// A number, which a lane holds too.
    Number,
    /// A form, which only the `f64` stream says.
    Form,
}

/// A spec of `mode`, and one respelling of it per argument.
fn spellings(mode: ArcMode) -> (ArcData<f64>, Vec<(Moves, ArcData<f64>)>) {
    use Moves::{Form, Number};
    let point = |x, y| Target::Point(Point2::new(x, y));
    let (left, right) = (ArcSide::Left, ArcSide::Right);
    // A target's own three respellings, each put in its spec by `with`.
    let targets = |with: &dyn Fn(Target<f64>) -> ArcData<f64>| {
        [
            (Number, with(point(3.0, 1.0))),
            (Number, with(point(2.0, 4.0))),
            (Form, with(Target::Start)),
        ]
    };
    let at = point(2.0, 1.0);
    match mode {
        ArcMode::Radius => {
            let spec = |r, side| ArcData::Radius { r, side };
            let moved = vec![(Number, spec(6.0, left)), (Form, spec(5.0, right))];
            (spec(5.0, left), moved)
        }
        ArcMode::Bulge => {
            let spec = |target, b| ArcData::Bulge { target, b };
            let mut moved = targets(&|target| spec(target, 0.5)).to_vec();
            moved.push((Number, spec(at, 0.25)));
            (spec(at, 0.5), moved)
        }
        ArcMode::Via => {
            let spec = |x, y, target| ArcData::Via {
                q: Point2::new(x, y),
                target,
            };
            let mut moved = targets(&|target| spec(7.0, 8.0, target)).to_vec();
            moved.extend([(Number, spec(9.0, 8.0, at)), (Number, spec(7.0, 9.0, at))]);
            (spec(7.0, 8.0, at), moved)
        }
        ArcMode::Center => {
            let spec = |x, y, winding, target| ArcData::Center {
                c: Point2::new(x, y),
                winding,
                target,
            };
            let ccw = ArcSweep::Ccw;
            let mut moved = targets(&|target| spec(7.0, 8.0, ccw, target)).to_vec();
            moved.extend([
                (Number, spec(9.0, 8.0, ccw, at)),
                (Number, spec(7.0, 9.0, ccw, at)),
                (Form, spec(7.0, 8.0, ArcSweep::Cw, at)),
            ]);
            (spec(7.0, 8.0, ccw, at), moved)
        }
        ArcMode::Sweep => {
            let spec = |r, side, angle| ArcData::Sweep { r, side, angle };
            let moved = vec![
                (Number, spec(6.0, left, 0.5)),
                (Form, spec(5.0, right, 0.5)),
                (Number, spec(5.0, left, 0.25)),
            ];
            (spec(5.0, left, 0.5), moved)
        }
        ArcMode::ArcLen => {
            let spec = |r, side, len| ArcData::ArcLen { r, side, len };
            let moved = vec![
                (Number, spec(6.0, left, 0.5)),
                (Form, spec(5.0, right, 0.5)),
                (Number, spec(5.0, left, 0.25)),
            ];
            (spec(5.0, left, 0.5), moved)
        }
        ArcMode::End => {
            let spec = |target| ArcData::End { target };
            (spec(at), targets(&spec).to_vec())
        }
    }
}

/// The verbs that write an arc spec, `spec` in each place one is written.
fn steps(spec: ArcData<f64>) -> [Step<f64>; 5] {
    let radius = 0.5;
    let other = ArcData::Radius {
        r: 11.0,
        side: ArcSide::Left,
    };
    [
        Step::ArcTo(spec),
        Step::FilletArc { radius, spec },
        Step::ArcFillet { spec, radius },
        Step::ArcFilletArc {
            spec,
            radius,
            spec2: other,
        },
        Step::ArcFilletArc {
            spec: other,
            radius,
            spec2: spec,
        },
    ]
}

fn written(step: Step<f64>) -> LoopProgram<crate::Formula> {
    LoopProgram::from_recorded(&[step]).expect("a finite step")
}

fn program(step: Step<f64>) -> ProfileProgram<crate::Formula> {
    ProfileProgram {
        loops: vec![written(step).into()],
        ids: Vec::new(),
        on: None,
    }
}

/// Every step that writes a spec, beside the same step with one argument
/// of that spec respelled, in every mode.
fn respelled() -> impl Iterator<Item = (Moves, Step<f64>, Step<f64>)> {
    ArcMode::ALL.iter().flat_map(|&mode| {
        let (spec, moved) = spellings(mode);
        assert_eq!(spec.mode(), mode);
        moved.into_iter().flat_map(move |(moves, moved)| {
            (steps(spec).into_iter().zip(steps(moved))).map(move |(was, now)| (moves, was, now))
        })
    })
}

/// The hash one feed gives a step.
fn key(feed: fn(&mut KeyHasher, &Step<f64>), step: &Step<f64>) -> super::ContentKey {
    let mut h = KeyHasher::new();
    feed(&mut h, step);
    h.finish()
}

/// **A spec that differs in one argument has another key.**
#[test]
fn an_arc_specs_every_argument_moves_its_key() {
    for (_, was, now) in respelled() {
        assert_ne!(
            key(feed_step, &was),
            key(feed_step, &now),
            "{was:?} and {now:?}"
        );
    }
}

/// **A spec that differs in one number has another lane key.** A form is
/// no lane's to say.
#[test]
fn an_arc_specs_every_number_moves_its_lane_key() {
    for (_, was, now) in respelled().filter(|(moves, ..)| *moves == Moves::Number) {
        assert_ne!(
            key(feed_lane_step, &was),
            key(feed_lane_step, &now),
            "{was:?} and {now:?}"
        );
    }
}

/// **A spec that differs in one argument is another program**, and one
/// that does not is the same.
#[test]
fn an_arc_specs_every_argument_moves_its_programs_equality() {
    for (_, was, now) in respelled() {
        assert!(program(was) == program(was), "{was:?} is itself");
        assert!(program(was) != program(now), "{was:?} and {now:?}");
    }
}

/// **An arc that ends on a trace is found to read its face**, in every
/// mode that writes an end.
#[test]
fn an_arc_specs_target_on_a_trace_is_found() {
    for &mode in ArcMode::ALL {
        let (spec, _) = spellings(mode);
        let LoopProgram::Chain(mut chain) = written(Step::ArcTo(spec)) else {
            panic!("an arc is a chain's step");
        };
        let [ProgramStep::ArcTo(held)] = chain.as_mut_slice() else {
            panic!("one arc");
        };
        let faces = match held {
            ProgramArcData::Bulge { target, .. }
            | ProgramArcData::Via { target, .. }
            | ProgramArcData::Center { target, .. }
            | ProgramArcData::End { target } => {
                *target = ProgramTarget::OnTrace {
                    face: 3,
                    crossing: TraceCrossing::first(TracePassage::Leave),
                };
                vec![3]
            }
            ProgramArcData::Radius { .. }
            | ProgramArcData::Sweep { .. }
            | ProgramArcData::ArcLen { .. } => Vec::new(),
        };
        assert_eq!(crate::trace::crossed_faces(&chain[0]), faces, "{mode:?}");
        assert_eq!(
            crate::trace::step_reads_a_trace(&chain[0]),
            !faces.is_empty(),
            "{mode:?}"
        );
    }
}
