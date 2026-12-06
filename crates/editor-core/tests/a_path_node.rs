//! **A document holds a path** (`[variables.kinds]`, the path sweep's
//! ruling): a `Node::Path` holds one OPEN chain of line and arc legs in
//! the PATHS steps, evaluates to a `ValuePayload::Path` at every lane,
//! and is refused at the edit door when its program is anything else.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    CancelToken, DocEdit, EditError, EvalOptions, LoopProgram, Node, NodeResult, PathFault,
    ProfileDoc, ProfileProgram, ProgramRefusal, ProgramStep, ProgramTarget, RecipeNodeId,
    ValuePayload, apply, evaluate,
};
use fixture::{ang, insert, len, len2};
use geom_core::{Bounds, Interval, Tol};

/// A line two long along x, a quarter tangent arc up onto (4, 2), and
/// a line one long tangent out of it: the path ends at (4, 3).
fn bent_steps() -> Vec<ProgramStep<editor_core::Formula>> {
    vec![
        ProgramStep::At(len2([0.0, 0.0])),
        ProgramStep::Angle(ang(0.0)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Tangent,
        ProgramStep::TangentArcTo(ProgramTarget::Point(len2([4.0, 2.0]))),
        ProgramStep::Tangent,
        ProgramStep::Line(len(1.0)),
    ]
}

fn path_of(loops: Vec<LoopProgram<editor_core::Formula>>) -> editor_core::AuthoredNode {
    Node::Path(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

fn bent() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a_path_node", Tol::witness());
    insert(doc, path_of(vec![LoopProgram::Chain(bent_steps())]))
}

#[test]
fn a_path_evaluates_to_its_chain_at_f64() {
    let (doc, path) = bent();
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let Some(NodeResult::Ok(v)) = ev.result(path) else {
        panic!("the path evaluates: {:?}", ev.result(path));
    };
    let ValuePayload::Path(chain) = &v.payload else {
        panic!("a path's value is a path, not {}", v.payload.kind_name());
    };
    assert_eq!(v.payload.kind_name(), "path");
    let legs: Vec<_> = chain.legs().collect();
    assert_eq!(legs.len(), 3, "a line, an arc and a line");
    let end = legs[2].to;
    assert!(
        (end.x - 4.0).abs() < 1e-12 && (end.y - 3.0).abs() < 1e-12,
        "the path ends at (4, 3): {end:?}"
    );
    let length: f64 = legs.iter().map(|leg| leg.length()).sum();
    assert!(
        (length - (3.0 + core::f64::consts::PI)).abs() < 1e-12,
        "two lines and a quarter of a radius-2 circle: {length}"
    );
}

#[test]
fn a_path_evaluates_at_the_interval_lane_holding_the_f64_chain() {
    let (doc, path) = bent();
    let ev = evaluate::<Interval>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let Some(NodeResult::Ok(v)) = ev.result(path) else {
        panic!("the path evaluates at the lane: {:?}", ev.result(path));
    };
    let ValuePayload::Path(chain) = &v.payload else {
        panic!("a path's value is a path, not {}", v.payload.kind_name());
    };
    let legs: Vec<_> = chain.legs().collect();
    assert_eq!(legs.len(), 3, "the lane replays the f64 record");
    let holds = |x: Interval, want: f64| x.lo() <= want + 1e-12 && want - 1e-12 <= x.hi();
    let end = legs[2].to;
    assert!(
        holds(end.x, 4.0) && holds(end.y, 3.0),
        "the lane's end holds (4, 3): {end:?}"
    );
}

/// What the edit door refuses a path's program with.
fn refused_as(loops: Vec<LoopProgram<editor_core::Formula>>) -> ProgramRefusal {
    let doc = ProfileDoc::empty_derived("a_path_node", Tol::witness());
    match fixture::insert_refused(&doc, path_of(loops)) {
        EditError::ProfileProgramRefused { refusal, .. } => *refusal,
        other => panic!("expected the path door's refusal, got {other:?}"),
    }
}

#[test]
fn a_path_is_exactly_one_open_chain_at_the_edit_door() {
    assert_eq!(
        refused_as(Vec::new()),
        ProgramRefusal::NotAPath(PathFault::LoopCount { loops: 0 })
    );
    assert_eq!(
        refused_as(vec![
            LoopProgram::Chain(bent_steps()),
            LoopProgram::Chain(bent_steps()),
        ]),
        ProgramRefusal::NotAPath(PathFault::LoopCount { loops: 2 })
    );
    assert_eq!(
        refused_as(vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap()]),
        ProgramRefusal::NotAPath(PathFault::CompleteLoop)
    );
}

/// `SetProgram` re-authors a path as it does a profile, and asks the
/// same question of the new program: a chain is taken, a closed loop is
/// refused as no path.
#[test]
fn set_program_re_authors_a_path_and_keeps_it_a_path() {
    let (doc, path) = bent();
    let longer = {
        let mut steps = bent_steps();
        steps[6] = ProgramStep::Line(len(2.5));
        steps
    };
    let ids = match doc.node(path) {
        Some(Node::Path(p)) => p.kept_in_place(),
        other => panic!("the path is a path: {other:?}"),
    };
    let applied = apply(
        &doc,
        &DocEdit::SetProgram {
            node: path,
            loops: vec![LoopProgram::Chain(longer)],
            ids,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("a path re-authored as a chain is taken");
    assert!(matches!(applied.doc.node(path), Some(Node::Path(_))));

    let circle = LoopProgram::circle(0.0, 0.0, 1.0).unwrap();
    let fresh_ids = vec![vec![None; circle.authored_steps()]];
    let refusal = apply(
        &doc,
        &DocEdit::SetProgram {
            node: path,
            loops: vec![circle],
            ids: fresh_ids,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("a closed loop is no path");
    match refusal {
        EditError::ProfileProgramRefused { refusal, .. } => {
            assert_eq!(*refusal, ProgramRefusal::NotAPath(PathFault::CompleteLoop))
        }
        other => panic!("expected the path door's refusal, got {other:?}"),
    }
}
