//! M5 PR 10 — the blinded review's Sweep-node reachability probe,
//! ADOPTED and EXTENDED into the PR (review MAJOR-1), re-cut for the
//! path a sweep reads.
//!
//! A `Node::Sweep`'s path is a `Node::Path`: one OPEN chain. A closed
//! loop is a profile's, and a path node holding one is refused at the
//! edit door, so no closed loop reaches the sweep; these rows pin that
//! door and the frontier a well-formed sweep reaches.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    CancelToken, EvalOptions, Formula, Node, NodeErrorKind, NodeResult, PathFault, ProfileDoc,
    ProgramRefusal, evaluate,
};
use fixture::{insert, len, on_frame};
use geom_core::Tol;

#[test]
fn review_a_closed_loop_is_no_path() {
    // The loops a profile closes are refused as a path's program, each
    // named by what makes it no path: a chain whose last step returns to
    // its start closes the loop, and a circle is a complete curve.
    let paths: Vec<(&str, editor_core::LoopProgram<Formula>, PathFault)> = vec![
        (
            "rectangle path",
            editor_core::LoopProgram::polygon([(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)])
                .unwrap(),
            PathFault::Closes,
        ),
        (
            "circle path",
            editor_core::LoopProgram::circle(1.5, 0.0, 1.5).unwrap(),
            PathFault::CompleteLoop,
        ),
    ];
    for (name, path_loop, want) in paths {
        let doc = ProfileDoc::empty_derived("review_m5_pr10_sweep_node", Tol::witness());
        let refusal = fixture::insert_refused(
            &doc,
            Node::Path(editor_core::ProfileProgram {
                loops: vec![path_loop],
                ids: Vec::new(),
                on: None,
            }),
        );
        match &refusal {
            editor_core::EditError::ProfileProgramRefused { refusal, .. } => {
                assert_eq!(**refusal, ProgramRefusal::NotAPath(want), "{name}")
            }
            other => panic!("{name}: expected the path door's refusal, got {other:?}"),
        }
    }
}

/// **The one frontier arm**: a sweep of a square along an open path
/// evaluates both of its reads and stops at the frontier naming the
/// build — never at a refusal about its inputs.
#[test]
fn review_a_well_formed_sweep_hits_the_one_frontier_arm() {
    let mut doc = ProfileDoc::empty_derived("review_m5_pr10_sweep_node", Tol::witness());
    let (d, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    doc = d;
    let (d, path) = insert(doc, editor_core::test_support::straight_path(3.0));
    doc = d;
    let (doc, sweep) = insert(
        doc,
        Node::Sweep {
            profile: profile.into(),
            path: path.into(),
            heading: fixture::ang(0.0),
        },
    );
    let out = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert!(
        matches!(
            out.nodes.get(&path).expect("the path's result"),
            NodeResult::Ok(v) if matches!(v.payload, editor_core::ValuePayload::Path(_))
        ),
        "the path evaluates to a path"
    );
    match out.nodes.get(&sweep).expect("result") {
        NodeResult::Failed(e) => match &e.kind {
            NodeErrorKind::CurvedSolidFrontier { what } => assert!(
                what.contains("next unit of work"),
                "expected the sweep frontier, got: {what}"
            ),
            other => panic!("NON-frontier refusal {other:?}"),
        },
        other => panic!("sweep unexpectedly produced {other:?}"),
    }
}

/// The RECIPE doors still run BEFORE the frontier: a Sweep whose path
/// is a point is a recipe error and reads as one — refused by kind at
/// the edit door — never as a frontier story about geometry it never
/// reached.
#[test]
fn review_recipe_doors_precede_the_sweep_frontier() {
    let mut doc = ProfileDoc::empty_derived("review_m5_pr10_sweep_node", Tol::witness());
    let (d, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    doc = d;
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
        },
    );
    // A point read off the block's start cap: a pose, not a path.
    let point = fixture::point_of(editor_core::Operand::select(
        block,
        vec![fixture::fname(
            block,
            editor_core::RoleSeg::Cap(editor_core::CapEnd::Start),
        )],
    ));
    let refusal = crate::fixture::insert_refused(
        &doc,
        Node::Sweep {
            profile: profile.into(),
            path: point,
            heading: fixture::ang(0.0),
        },
    );
    assert!(
        matches!(
            &refusal,
            editor_core::EditError::SlotVarKind {
                slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Path),
                found: editor_core::VarKind::Point,
                ..
            }
        ),
        "a point path is refused by kind: {refusal:?}"
    );
}
