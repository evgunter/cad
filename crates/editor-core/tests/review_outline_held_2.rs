//! What an outline called unfinished does not say yet, and what an edit
//! of a profile that reads a deleted variable may write.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, insert, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node,
    NodeErrorKind, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, UnitSym,
    ValuePayload, VarDecl, VarId, VarName, apply, load, save,
};
use geom_core::Tol;
use profile::ProfileError;

type Step = ProgramStep<Formula>;

fn to(x: f64, y: f64) -> Step {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()))
}

fn start(x: f64, y: f64) -> Step {
    ProgramStep::Start(len2([x, y]).into())
}
fn home() -> Step {
    ProgramStep::LineTo(ProgramTarget::Start)
}

fn of(loops: Vec<Vec<Step>>) -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: (loops.into_iter())
            .map(|steps| LoopProgram::Chain(steps).into())
            .collect(),
        ids: Vec::new(),
        on: None,
    })
}

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("review-outline-held-2", Tol::witness())
}

fn said(doc: &ProfileDoc, id: RecipeNodeId) -> String {
    let ev = eval::<f64>(doc);
    fixture::own_failure(&ev, id).map_or_else(|| "a value".to_owned(), |e| e.kind.to_string())
}

/// `loops` with the last left open is quiet, and with it closed is refused
/// for a crossing.
fn crossing_said_at_the_close(mut loops: Vec<Vec<Step>>) {
    let (doc, id) = insert(empty(), of(loops.clone()));
    assert!(eval::<f64>(&doc).unfinished(id), "{}", said(&doc, id));
    loops.last_mut().unwrap().push(home());
    let (doc, id) = insert(empty(), of(loops));
    let ev = eval::<f64>(&doc);
    let kind = fixture::own_failure(&ev, id).map(|e| &e.kind);
    let Some(NodeErrorKind::Profile(error)) = kind else {
        panic!("{kind:?}")
    };
    assert!(matches!(error, ProfileError::NonSimple { .. }), "{error:?}");
}

/// **An open chain whose sides already cross is unfinished, and refused
/// when it closes**: a crossing is asked of a whole loop.
#[test]
fn an_open_chain_that_crosses_itself_is_refused_at_its_close() {
    let crossed = vec![
        start(0.0, 0.0),
        to(4.0, 0.0),
        to(4.0, 2.0),
        to(2.0, 2.0),
        to(2.0, -2.0),
        to(-1.0, -2.0),
    ];
    crossing_said_at_the_close(vec![crossed]);
}

/// **So is one that crosses a closed loop beside it.**
#[test]
fn an_open_chain_that_crosses_a_closed_loop_is_refused_at_its_close() {
    let square = vec![
        start(0.0, 0.0),
        to(2.0, 0.0),
        to(2.0, 2.0),
        to(0.0, 2.0),
        home(),
    ];
    let through = vec![start(-3.0, 4.0), to(-3.0, 1.0), to(5.0, 1.0), to(5.0, 4.0)];
    crossing_said_at_the_close(vec![square, through]);
}

/// A profile whose second corner reads `w`, which is then deleted.
fn reads_a_deleted() -> (ProfileDoc, RecipeNodeId, VarId) {
    let (doc, _) = fixture::step(
        empty(),
        DocEdit::DeclareVar {
            name: VarName::from_static("w"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 2.0)),
        },
    );
    let w = doc.var_named("w").unwrap();
    let corner = ProgramStep::LineTo(ProgramTarget::Point(
        [Formula::var(w, Dimension::Length), len(0.0)].into(),
    ));
    let (doc, id) = insert(doc, of(vec![vec![start(0.0, 0.0), corner, to(2.0, 2.0)]]));
    let (doc, _) = fixture::step(doc, DocEdit::DeleteVar { var: w.into() });
    (doc, id, w)
}

/// `doc`'s profile `id` with `steps` pushed on its chain, whose second
/// corner still reads `w`.
fn pushed(
    doc: &ProfileDoc,
    id: RecipeNodeId,
    w: VarId,
    step: Step,
) -> Result<editor_core::Applied<ProfileProgram>, editor_core::EditError> {
    let Some(Node::Profile(held)) = doc.node(id) else {
        panic!("a profile")
    };
    let mut ids = held.kept_in_place();
    ids[0].push(None);
    let corner = ProgramStep::LineTo(ProgramTarget::Point(
        [Formula::var(w, Dimension::Length), len(0.0)].into(),
    ));
    let loops = vec![LoopProgram::Chain(vec![start(0.0, 0.0), corner, to(2.0, 2.0), step]).into()];
    apply(
        doc,
        &DocEdit::SetProgram {
            node: id,
            loops,
            ids,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
}

/// **A profile that reads a deleted variable may read it again at another
/// step**: what a write is refused for is a deleted variable that the
/// profile did not read already.
#[test]
fn a_second_read_of_a_deleted_variable_lands() {
    let (doc, id, w) = reads_a_deleted();
    pushed(&doc, id, w, to(0.0, 2.0)).expect("the control");
    let again = ProgramStep::LineTo(ProgramTarget::Point(
        [len(0.0), Formula::var(w, Dimension::Length)].into(),
    ));
    pushed(&doc, id, w, again).expect("the profile reads it already");
}

/// **Whatever a write to such a profile leaves, loads**, one that reads the
/// deleted length as an angle among them.
#[test]
fn a_write_beside_a_deleted_read_loads() {
    let (doc, id, w) = reads_a_deleted();
    let tol = Tol::witness();
    for step in [
        to(0.0, 2.0),
        ProgramStep::Angle(Formula::var(w, Dimension::Angle)),
        ProgramStep::LineTo(ProgramTarget::Point(
            [len(0.0), Formula::var(w, Dimension::Length)].into(),
        )),
    ] {
        let Ok(applied) = pushed(&doc, id, w, step) else {
            continue;
        };
        let text = save(&applied.doc, tol).expect("it saves");
        let loaded = load(&text, tol).expect("it loads");
        assert_eq!(said(&loaded, id), said(&applied.doc, id));
    }
}

/// **A block whose index was deleted is still written to**, as any profile
/// that reads a deleted variable is.
#[test]
fn a_block_of_a_deleted_index_is_still_written_to() {
    let (doc, k) = fixture::index(empty(), "k", 2);
    let block = |steps| LoopEntry::Each {
        index: Formula::var(k, Dimension::Count),
        body: LoopProgram::Chain(steps),
    };
    let steps = vec![start(0.0, 0.0), to(1.0, 0.0), to(1.0, 1.0)];
    let program = ProfileProgram {
        loops: vec![block(steps.clone())],
        ids: Vec::new(),
        on: None,
    };
    let (doc, id) = insert(doc, Node::Profile(program));
    let (doc, _) = fixture::step(doc, DocEdit::DeleteVar { var: k.into() });
    let tol = Tol::witness();
    load(&save(&doc, tol).expect("it saves"), tol).expect("it loads");
    let Some(Node::Profile(held)) = doc.node(id) else {
        panic!("a profile")
    };
    let mut ids = held.kept_in_place();
    ids[0].push(None);
    let mut longer = steps;
    longer.push(home());
    let edit = DocEdit::SetProgram {
        node: id,
        loops: vec![block(longer)],
        ids,
        fresh: Vec::new(),
    };
    if let Err(refused) = apply(&doc, &edit, tol) {
        panic!("{refused}");
    }
}

/// A document with one toleranced length and a measure that reads it.
fn measured() -> ProfileDoc {
    let mut r = fixture::Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("x"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.25,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -0.001,
                hi: 0.001,
            }),
        }),
    });
    r.measure_of_translation("x");
    r.doc
}

/// **An outline unfinished at the nominal and wrong at some samples stops
/// neither analysis, and changes no reading.** Its last side is `x - c`
/// long: positive at the nominal, and at an end of the box negative, which
/// is wrong whatever comes next.
#[test]
fn an_outline_wrong_at_a_sample_changes_no_answer() {
    let tol = Tol::witness();
    let stop = editor_core::Stop::default();
    let mc = |doc: &ProfileDoc| {
        let config = editor_core::mc::McConfig {
            samples: 40,
            parallel: false,
            ..Default::default()
        };
        let range = analyzed_box(doc, &AnalysisPolicy::default());
        let report = editor_core::mc::monte_carlo(doc, &range, &config, &stop, tol)
            .unwrap_or_else(|e| panic!("{e:?}"));
        let m = &report.measures[0];
        (m.measured, m.mean.to_bits(), m.sigma.to_bits())
    };
    let drive = |doc: &ProfileDoc| {
        let config = editor_core::drive::DriveConfig {
            max_leaves: 8,
            parallel: false,
            ..Default::default()
        };
        let range = analyzed_box(doc, &AnalysisPolicy::default());
        let report = editor_core::drive::drive(doc, &range, &config, &stop, tol)
            .unwrap_or_else(|e| panic!("{e:?}"));
        (report.certified().len(), report.refused().len())
    };
    let plain = measured();
    let side = Formula::sub(
        Formula::named(VarName::from_static("x"), Dimension::Length),
        len(1.2495),
    )
    .unwrap();
    let steps = vec![
        start(0.0, 0.0),
        ProgramStep::Angle(fixture::ang(0.0)),
        ProgramStep::Line(side),
    ];
    let (beside, id) = insert(plain.clone(), of(vec![steps]));
    assert!(eval::<f64>(&beside).unfinished(id), "{}", said(&beside, id));
    assert_eq!(mc(&beside), mc(&plain));
    assert_eq!(drive(&beside), drive(&plain));
}

/// **An island in a hole and an outline standing apart are regions**,
/// and stay no fault beside an outline still being drawn, which is all
/// that is said then. Red where either is refused.
#[test]
fn regions_apart_and_in_a_hole_stand_beside_an_unfinished_outline() {
    let square = |x: f64, r: f64| {
        vec![
            start(x - r, -r),
            to(x + r, -r),
            to(x + r, r),
            to(x - r, r),
            home(),
        ]
    };
    let mut loops = vec![
        square(0.0, 3.0),
        square(0.0, 2.0),
        square(0.0, 1.0),
        square(9.0, 1.0),
    ];
    let (doc, id) = insert(empty(), of(loops.clone()));
    let ev = eval::<f64>(&doc);
    let Some(ValuePayload::Profile(drawn)) = ev.value(id).map(|v| &v.payload) else {
        panic!("the profile evaluates: {:?}", ev.node_error(id));
    };
    assert_eq!(drawn.validated.regions().len(), 3);

    loops.push(vec![start(20.0, 0.0), to(21.0, 0.0)]);
    let (doc, id) = insert(empty(), of(loops));
    assert!(eval::<f64>(&doc).unfinished(id), "{}", said(&doc, id));
}

/// **A profile that reads a deleted variable can be drawn on another
/// frame**, as its steps can be written. Red where only `SetProgram`
/// keeps the read.
#[test]
fn a_profile_with_a_deleted_read_is_still_redrawn() {
    let (doc, id, _) = reads_a_deleted();
    let edit = DocEdit::SetDrawnOn { node: id, on: None };
    if let Err(refused) = apply(&doc, &edit, Tol::witness()) {
        panic!("{refused}");
    }
}
