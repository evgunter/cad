//! Review probes of the path and sweep authoring (PR 10516).
#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::common;
use common::session_insert;
use pncad::document::{Doc, RecipeNodeId, SlotId, StepArg};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{Step, Target};
use viewer::session::{DocSession, SessionOp};
use viewer::sketch;

fn pt(x: f64, y: f64) -> Target<f64> {
    Target::Point(Point2::new(x, y))
}

fn session() -> DocSession {
    let tol = Tol::witness();
    common::inline_without_door(Doc::empty_derived("review-10516", tol), tol)
}

fn path(session: &mut DocSession, steps: &[Step<f64>]) -> RecipeNodeId {
    let path = session_insert(
        session,
        SessionOp::AddPath {
            chain: common::shape(steps),
        },
    );
    session.pump();
    path
}

fn sweep(session: &mut DocSession, path: RecipeNodeId) -> RecipeNodeId {
    let profile = common::rectangle_in(session, 0.004, 0.004);
    let sweep = session_insert(
        session,
        SessionOp::AddSweep {
            profile,
            path,
            heading: common::ang(0.0),
        },
    );
    session.pump();
    sweep
}

/// A smooth racetrack typed back onto its own start.
#[test]
fn a_path_typed_back_onto_its_start() {
    let mut s = session();
    let p = path(
        &mut s,
        &[
            Step::At(Point2::new(0.0, 0.0)),
            Step::LineTo(pt(0.04, 0.0)),
            Step::Tangent,
            Step::TangentArcTo(pt(0.04, 0.02)),
            Step::ContinueTo(pt(0.0, 0.02)),
            Step::Tangent,
            Step::TangentArcTo(pt(0.0, 0.0)),
        ],
    );
    println!("path error: {:?}", s.evaluation().expect("run").node_error(p).map(|e| e.kind.to_string()));
    let sw = sweep(&mut s, p);
    let run = s.evaluation().expect("run");
    println!("sweep error: {:?}", run.node_error(sw).map(|e| e.kind.to_string()));
    println!("sweep built: {}", run.value(sw).is_some());
}

/// A path that crosses itself, swept.
#[test]
fn a_path_that_crosses_itself() {
    let mut s = session();
    let p = path(
        &mut s,
        &[
            Step::At(Point2::new(0.0, 0.0)),
            Step::LineTo(pt(0.04, 0.0)),
            Step::Tangent,
            Step::TangentArcTo(pt(0.04, 0.02)),
            Step::ContinueTo(pt(0.02, 0.02)),
            Step::Tangent,
            Step::TangentArcTo(pt(0.01, 0.01)),
            Step::Line(0.03),
        ],
    );
    println!("path error: {:?}", s.evaluation().expect("run").node_error(p).map(|e| e.kind.to_string()));
    let sw = sweep(&mut s, p);
    let run = s.evaluation().expect("run");
    println!("crossing error: {:?}", run.node_error(sw).map(|e| e.kind.to_string()));
    println!("crossing built: {}", run.value(sw).is_some());
}

/// `written` over failure, second failure, recovery and undo: what is
/// drawn is this run's and goes with the failure.
#[test]
fn what_a_failed_path_wrote_goes_with_its_failure() {
    let mut s = session();
    let p = path(
        &mut s,
        &[
            Step::At(Point2::new(0.0, 0.0)),
            Step::LineTo(pt(0.04, 0.0)),
            Step::Tangent,
            Step::Line(0.02),
        ],
    );
    let slot = |step, arg| SlotId::Profile { loop_: 0, step, arg };
    let mut set = |s: &mut DocSession, step, arg, v| {
        let out = s.perform(SessionOp::SetSlot {
            node: p,
            slot: slot(step, arg),
            value: viewer::props::SlotValue::Continuous(v),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.pump();
    };
    let ends = |s: &DocSession| {
        let (doc, run) = s.landed_pair().expect("landed");
        let drawn = sketch::committed(doc, run, 1.0e-4, None);
        let one = drawn.drawn.into_iter().find(|d| d.node == p).expect("drawn");
        (run.written(p).is_some(), run.value(p).is_some(), one.loops[0].points.last().copied())
    };
    println!("whole {:?}", ends(&s));
    set(&mut s, 3, StepArg::Length, -0.02);
    let bad = ends(&s);
    println!("bad {bad:?}");
    assert!(bad.0 && !bad.1);
    set(&mut s, 1, StepArg::TargetX, 0.05);
    let worse = ends(&s);
    println!("moved while bad {worse:?}");
    assert_eq!(worse.2, Some([0.05, 0.0]), "this run's prefix, not the last one's");
    set(&mut s, 3, StepArg::Length, 0.02);
    let well = ends(&s);
    assert!(!well.0 && well.1);
    s.perform(SessionOp::Undo);
    s.pump();
    assert_eq!(ends(&s), worse);
}

/// A chain whose last number divides by nothing, in a profile: what the
/// stand-in is, and what reads it.
#[test]
fn a_half_drawn_profile_is_never_a_whole_one() {
    use pncad::document::{Dimension, Formula, LoopProgram, ProgramStep};
    let bad = || {
        Formula::div(
            common::len(1.0),
            Formula::literal(0.0, Dimension::Scalar).expect("a number"),
        )
        .expect("a length over a number")
    };
    let at = |x: f64, y: f64| [common::len(x), common::len(y)];
    let to = |x: f64, y: f64| ProgramStep::LineTo(pncad::document::ProgramTarget::Point(at(x, y)));
    let square = |last: Vec<ProgramStep<Formula>>| {
        let mut steps = vec![
            ProgramStep::At(at(0.0, 0.0)),
            to(0.02, 0.0),
            to(0.02, 0.02),
            to(0.0, 0.02),
        ];
        steps.extend(last);
        LoopProgram::Chain(steps)
    };
    let close = || ProgramStep::LineTo(pncad::document::ProgramTarget::Start);
    for (what, loops) in [
        ("cut before its close", vec![square(vec![ProgramStep::LineTo(
            pncad::document::ProgramTarget::Point([bad(), common::len(0.01)]),
        ), close()])]),
        ("closed, then a bad step", vec![square(vec![close(), ProgramStep::Line(bad())])]),
        ("whole outer, bad hole", vec![square(vec![close()]), LoopProgram::Chain(vec![
            ProgramStep::At(at(0.005, 0.005)), to(0.01, 0.005),
            ProgramStep::LineTo(pncad::document::ProgramTarget::Point([bad(), common::len(0.01)])),
            close(),
        ])]),
    ] {
        let mut s = session();
        let out = s.perform(SessionOp::AddProfile { loops });
        if let Some(refusal) = out.refusal {
            println!("{what}: refused at the door: {refusal:?}");
            continue;
        }
        let profile = out.made.expect("made");
        s.pump();
        let extrude = session_insert(&mut s, SessionOp::AddExtrude { profile, distance: common::len(0.01) });
        s.pump();
        let (doc, run) = s.landed_pair().expect("landed");
        assert!(run.value(profile).is_none() && run.value(extrude).is_none(), "{what}");
        let drawn = sketch::committed(doc, run, 1.0e-4, None);
        let one = drawn.drawn.iter().find(|d| d.node == profile).expect("drawn");
        assert!(matches!(one.kind, sketch::OutlineDrawing::StandIn(_)), "{what}: {:?}", one.kind);
        let sketch::OutlineDrawing::StandIn(mark) = &one.kind else { unreachable!() };
        println!("{what}: loops {:?} lit {:?} said {}", one.loops.iter().map(|l| (l.vertices.len(), l.end.closes(), l.points.last().copied())).collect::<Vec<_>>(), mark.lit, run.node_error(profile).expect("fails").kind);
    }
}

/// Writes, where `REVIEW_LAYOUT_DIR` says, a document whose free profile
/// and path are free-moved, for another build to open.
#[test]
fn a_moved_outlines_layout_is_written_for_another_build() {
    let Some(dir) = std::env::var_os("REVIEW_LAYOUT_DIR") else {
        return;
    };
    let mut s = session();
    let p = path(
        &mut s,
        &[Step::At(Point2::new(0.0, 0.0)), Step::LineTo(pt(0.04, 0.0))],
    );
    let profile = common::rectangle_in(&mut s, 0.01, 0.01);
    s.pump();
    for (node, by) in [(p, [0.0, 0.03, 0.0]), (profile, [0.0, -0.03, 0.0])] {
        let frame = pncad::document::Frame::translation(by);
        for op in [
            SessionOp::BeginFreeMove { node },
            SessionOp::PreviewFreeMove { node, frame },
            SessionOp::CommitFreeMove { node },
        ] {
            let out = s.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
    }
    let to = std::path::PathBuf::from(dir).join("moved.pncad");
    let out = s.perform(SessionOp::Save(to.clone()));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    println!(
        "{}",
        std::fs::read_to_string(viewer::layout::path_of(&to)).expect("the layout reads")
    );
}
