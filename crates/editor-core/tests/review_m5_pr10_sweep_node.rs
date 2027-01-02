//! M5 PR 10 — the blinded review's Sweep-node reachability probe,
//! ADOPTED and EXTENDED into the PR (review MAJOR-1), re-cut for the
//! path a sweep reads.
//!
//! A `Node::Sweep`'s path is a `Node::Path`: one OPEN chain. A closed
//! loop is a profile's: a complete curve is refused as a path at the
//! edit door, and a chain that closes gives a path node no value, so no
//! closed loop reaches the sweep. These rows pin both, and the body a
//! well-formed sweep builds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Formula, Node, PathFault, ProfileDoc, ProgramRefusal};
use fixture::{insert, len, on_frame};
use geom_core::Tol;

#[test]
fn review_a_closed_loop_is_no_path() {
    // A circle is a complete curve, which the door refuses as a path's
    // program.
    let paths: Vec<(&str, editor_core::LoopProgram<Formula>, PathFault)> = vec![(
        "circle path",
        editor_core::LoopProgram::circle(1.5, 0.0, 1.5).unwrap(),
        PathFault::CompleteLoop,
    )];
    for (name, path_loop, want) in paths {
        let doc = ProfileDoc::empty_derived("review_m5_pr10_sweep_node", Tol::witness());
        let refusal = fixture::insert_refused(
            &doc,
            Node::Path(editor_core::ProfileProgram {
                loops: vec![path_loop.into()],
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

/// **A chain that closes reaches no sweep**: its path node has no value,
/// and the sweep reading it is poisoned by it. Red if the closed chain
/// evaluates to a path.
#[test]
fn review_a_closed_chain_gives_a_sweep_no_path() {
    let doc = ProfileDoc::empty_derived("review_m5_pr10_sweep_node", Tol::witness());
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    let rectangle =
        editor_core::LoopProgram::polygon([(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)])
            .unwrap();
    let (doc, path) = insert(
        doc,
        Node::Path(editor_core::ProfileProgram {
            loops: vec![rectangle.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, sweep) = insert(
        doc,
        Node::Sweep {
            section: profile.into(),
            motion: editor_core::SweepMotion::Path {
                path: path.into(),
                heading: fixture::ang(0.0),
            },
        },
    );
    let ev = crate::corpus::eval::<f64>(&doc);
    assert!(
        matches!(
            fixture::own_failure(&ev, path).map(|e| &e.kind),
            Some(editor_core::NodeErrorKind::ProfileReplay { error, .. }) if !error.is_unfinished()
        ),
        "{:?}",
        ev.stand(path)
    );
    assert!(
        matches!(
            ev.usable(sweep),
            Err(editor_core::NodeStanding::Poisoned { .. })
        ),
        "{:?}",
        ev.stand(sweep)
    );
}

/// **A well-formed sweep builds**: a sweep of a square along an open
/// path evaluates both of its reads and then the body.
#[test]
fn review_a_well_formed_sweep_builds_a_body() {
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
            section: profile.into(),
            motion: editor_core::SweepMotion::Path {
                path: path.into(),
                heading: fixture::ang(0.0),
            },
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
            out.usable(path),
            Ok(v) if matches!(v.payload, editor_core::ValuePayload::Path(_))
        ),
        "the path evaluates to a path"
    );
    match out.usable(sweep) {
        Ok(v) => assert!(
            matches!(v.payload, editor_core::ValuePayload::Body(_)),
            "the sweep is a body, not a {}",
            v.payload.kind_name()
        ),
        other => panic!("the sweep did not build: {other:?}"),
    }
}

/// A Sweep whose path is a point is a recipe error and reads as one:
/// refused by kind at the edit door.
#[test]
fn review_a_point_path_is_refused_by_kind() {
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
            slide: editor_core::straight(),
        },
    );
    // A point read off the block's start cap: a pose, not a path.
    let point = fixture::point_of(editor_core::Operand::select(
        block,
        vec![fixture::fname(
            block,
            editor_core::test_support::cap_role(
                &doc,
                block,
                editor_core::CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    ));
    let refusal = crate::fixture::insert_refused(
        &doc,
        Node::Sweep {
            section: profile.into(),
            motion: editor_core::SweepMotion::Path {
                path: point,
                heading: fixture::ang(0.0),
            },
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
