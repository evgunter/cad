//! **A document holds a path** (`[variables.kinds]`, the path sweep's
//! ruling): a `Node::Path` holds one OPEN chain of line and arc legs in
//! the PATHS steps, evaluates to a `ValuePayload::Path` at every lane,
//! and is refused at the edit door when its program is not one chain. The
//! chain's own steps are evaluation's to judge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, DocEdit, EditError, EvalOptions, LoopEntry, LoopProgram, Node, PathFault,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramRefusal, ProgramStep, ProgramTarget,
    RecipeNodeId, ValuePayload, apply,
};
use fixture::{ang, insert, len, len2};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};

/// A line two long along x, a quarter tangent arc up onto (4, 2), and
/// a line one long tangent out of it: the path ends at (4, 3).
fn bent_steps() -> Vec<ProgramStep<editor_core::Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(ang(0.0)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(len2([4.0, 2.0]).into()),
        }),
        ProgramStep::Tangent,
        ProgramStep::Line(len(1.0)),
    ]
}

fn path_of(loops: Vec<LoopEntry<editor_core::Formula>>) -> editor_core::AuthoredNode {
    Node::Path(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

fn bent() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a_path_node", Tol::witness());
    insert(doc, path_of(vec![LoopProgram::Chain(bent_steps()).into()]))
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
    let Ok(v) = ev.usable(path) else {
        panic!("the path evaluates: {:?}", ev.stand(path));
    };
    let ValuePayload::Path(path) = &v.payload else {
        panic!("a path's value is a path, not {}", v.payload.kind_name());
    };
    assert_eq!(v.payload.kind_name(), "path");
    let legs: Vec<_> = path.chain.legs().collect();
    assert_eq!(legs.len(), 3, "a line, an arc and a line");
    let end = legs[2].to;
    assert!(
        (end.x - 4.0).abs() < 1e-12 && (end.y - 3.0).abs() < 1e-12,
        "the path ends at (4, 3): {end:?}"
    );
    let length: f64 = (legs.iter())
        .map(|leg| leg.length().expect("a line or an arc"))
        .sum();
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
    let Ok(v) = ev.usable(path) else {
        panic!("the path evaluates at the lane: {:?}", ev.stand(path));
    };
    let ValuePayload::Path(path) = &v.payload else {
        panic!("a path's value is a path, not {}", v.payload.kind_name());
    };
    let legs: Vec<_> = path.chain.legs().collect();
    assert_eq!(legs.len(), 3, "the lane replays the f64 record");
    let holds = |x: Interval, want: f64| x.lo() <= want + 1e-12 && want - 1e-12 <= x.hi();
    let end = legs[2].to;
    assert!(
        holds(end.x, 4.0) && holds(end.y, 3.0),
        "the lane's end holds (4, 3): {end:?}"
    );
}

/// What the edit door refuses a path's program with.
fn refused_as(loops: Vec<LoopEntry<editor_core::Formula>>) -> ProgramRefusal {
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
            LoopProgram::Chain(bent_steps()).into(),
            LoopProgram::Chain(bent_steps()).into(),
        ]),
        ProgramRefusal::NotAPath(PathFault::LoopCount { loops: 2 })
    );
    assert_eq!(
        refused_as(vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap().into()]),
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
            loops: vec![LoopProgram::Chain(longer).into()],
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
            loops: vec![circle.into()],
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

/// The refusal evaluation gives `path`, and what it says.
fn refused_when_evaluated(
    doc: &ProfileDoc,
    path: RecipeNodeId,
) -> (profile::ReplayError<f64>, String) {
    let ev = crate::corpus::eval::<f64>(doc);
    let kind = fixture::own_failure(&ev, path).map(|e| &e.kind);
    let Some(kind @ editor_core::NodeErrorKind::ProfileReplay { error, .. }) = kind else {
        panic!("the path's replay refuses it, got {kind:?}");
    };
    assert_eq!(
        ev.unfinished(path),
        error.is_unfinished(),
        "nothing reads the path, so it is unfinished exactly where its steps are"
    );
    (error.clone(), kind.to_string())
}

/// **A path whose chain returns to its start is held, and refused when
/// evaluated**: it is no path, and it is not on the way to one, so it is
/// not said as unfinished.
#[test]
fn a_path_chain_that_closes_is_held_and_refused_when_evaluated() {
    let (doc, path) = bent();
    let mut closing = bent_steps();
    closing.push(ProgramStep::LineTo(ProgramTarget::Start));
    let ends = closing.len();
    let mut ids = match doc.node(path) {
        Some(Node::Path(p)) => p.kept_in_place(),
        other => panic!("the path is a path: {other:?}"),
    };
    ids[0].push(None);
    let applied = apply(
        &doc,
        &DocEdit::SetProgram {
            node: path,
            loops: vec![LoopProgram::Chain(closing).into()],
            ids,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the door does not judge the chain's steps");
    let (error, said) = refused_when_evaluated(&applied.doc, path);
    assert_eq!(error.raised_at(), ends);
    assert!(
        matches!(
            error.kind,
            profile::ReplayErrorKind::Transition {
                state: profile::TipState::Closed,
                verb: None
            }
        ),
        "{error:?}"
    );
    assert!(!error.is_unfinished(), "{said}");
}

/// **A path ends at a leg end, and one that does not yet says so in a
/// path's words**: a chain ending at a bare director, or at a fillet's
/// open arrival side, is held as unfinished, naming the tip it ends at
/// and never offering to close a loop, which a path does not.
#[test]
fn a_path_ending_where_no_leg_ends_is_unfinished_in_path_words() {
    let director = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(ang(0.0)),
    ];
    let fillet = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(ang(0.0)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Tangent,
        ProgramStep::Fillet(len(0.5)),
    ];
    for (name, steps) in [
        ("nothing yet", Vec::new()),
        ("a bare director", director),
        ("a fillet arrival", fillet),
    ] {
        let ends = steps.len();
        let doc = ProfileDoc::empty_derived("a_path_node", Tol::witness());
        let (doc, path) = insert(doc, path_of(vec![LoopProgram::Chain(steps).into()]));
        let (error, said) = refused_when_evaluated(&doc, path);
        assert!(error.is_unfinished(), "{name}: {error:?}");
        assert_eq!(error.raised_at(), ends, "{name}: refused at its end");
        let stops = match ends {
            0 => "the path has no steps yet".to_owned(),
            _ => format!(
                "the path does not end yet: it stops after step {}, ",
                ends - 1
            ),
        };
        assert!(said.starts_with(&stops), "{name}: {said}");
        assert!(!said.contains("close"), "{name}: {said}");
    }
}

/// A path drawn on a frame is refused: its numbers are read only
/// against each other.
#[test]
fn a_path_drawn_on_a_frame_refuses() {
    let doc = ProfileDoc::empty_derived("a_path_node", Tol::witness());
    let (doc, profile) = fixture::on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let frame = editor_core::test_support::frame_on(
        &doc,
        &block.into(),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let drawn = Node::Path(ProfileProgram {
        loops: vec![LoopProgram::Chain(bent_steps()).into()],
        ids: Vec::new(),
        on: Some(editor_core::DrawnOn {
            frame,
            faces: Vec::new(),
        }),
    });
    match fixture::insert_refused(&doc, drawn) {
        EditError::ProfileProgramRefused { refusal, .. } => {
            assert_eq!(*refusal, ProgramRefusal::NotAPath(PathFault::DrawnOn));
        }
        other => panic!("expected the path door's refusal, got {other:?}"),
    }
}

/// **A path that fails keeps the legs before the step that fails**
/// (`Evaluation::written`), whether that step's number does not resolve
/// or its replay refuses, and a path that evaluates keeps none.
///
/// Red if either refusal drops what the steps before it draw, or if an
/// unresolved one draws a leg of a step it did not reach.
#[test]
fn a_failed_path_keeps_the_legs_before_the_step_that_fails() {
    use editor_core::{Dimension, Formula, WrittenLoop, WrittenPlace};
    let (doc, whole) = bent();
    let with_last = |last: ProgramStep<Formula>| {
        let mut steps = bent_steps();
        steps[6] = last;
        steps
    };
    let zero_over = Formula::div(
        len(1.0),
        Formula::literal(0.0, Dimension::Scalar).expect("a number"),
    )
    .expect("a length over a number");
    let (doc, unresolved) = insert(
        doc,
        path_of(vec![
            LoopProgram::Chain(with_last(ProgramStep::Line(zero_over))).into(),
        ]),
    );
    let (doc, refused) = insert(
        doc,
        path_of(vec![
            LoopProgram::Chain(with_last(ProgramStep::Line(len(-1.0)))).into(),
        ]),
    );
    let ev = crate::corpus::eval::<f64>(&doc);
    assert!(ev.written(whole).is_none(), "its value is what is drawn");
    for (node, by_replay) in [(unresolved, false), (refused, true)] {
        let kind = &fixture::own_failure(&ev, node).expect("it fails").kind;
        assert_eq!(
            matches!(kind, editor_core::NodeErrorKind::ProfileReplay { .. }),
            by_replay,
            "the premise: {kind:?}"
        );
        let written = ev.written(node).expect("what it wrote is kept");
        assert!(written.frame.is_none(), "a path stands on no frame");
        assert_eq!(written.named, [WrittenPlace::Stop(0)]);
        let drawn = match &written.loops[..] {
            [WrittenLoop::Unresolved { drawn, .. }] if !by_replay => drawn,
            [WrittenLoop::Cut { drawn, .. }] if by_replay => drawn,
            other => panic!("one chain, cut short: {other:?}"),
        };
        let drawn = &drawn.as_ref().expect("two legs draw").drawn;
        let ends: Vec<_> = drawn.vertices().iter().map(|p| [p.x, p.y]).collect();
        assert_eq!(ends, [[0.0, 0.0], [2.0, 0.0], [4.0, 2.0]], "{kind:?}");
        assert!(drawn.arcs()[1].is_some(), "the second leg is the arc");
    }
}
