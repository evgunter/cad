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
