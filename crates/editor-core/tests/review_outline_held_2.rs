//! Second review of PR 10160: what an outline called unfinished may still
//! hide, and what a write to a profile that reads a deleted variable may
//! still add.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, insert, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc,
    ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, UnitSym, VarDecl, VarId, VarName,
    apply, load, save,
};
use geom_core::Tol;

type Step = ProgramStep<Formula>;

fn to(x: f64, y: f64) -> Step {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y])))
}

fn at(x: f64, y: f64) -> Step {
    ProgramStep::At(len2([x, y]))
}

fn home() -> Step {
    ProgramStep::LineTo(ProgramTarget::Start)
}

fn of(loops: Vec<Vec<Step>>) -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(LoopProgram::Chain).collect(),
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

/// **An open chain whose sides already cross is not only unfinished**: the
/// third side crosses the first, and no step after it moves either, so no
/// close makes it a loop. The control closes it and is refused. Red where
/// the crossing is said only once the person has closed the outline.
#[test]
fn an_open_chain_that_crosses_itself_is_not_quiet() {
    let crossed = vec![
        at(0.0, 0.0),
        to(4.0, 0.0),
        to(4.0, 2.0),
        to(2.0, 2.0),
        to(2.0, -2.0),
        to(-1.0, -2.0),
    ];
    let mut closed = crossed.clone();
    closed.push(home());
    let (doc, whole) = insert(empty(), of(vec![closed]));
    let refused = said(&doc, whole);
    assert!(eval::<f64>(&doc).usable(whole).is_err(), "the control");
    let (doc, id) = insert(empty(), of(vec![crossed]));
    assert!(
        !eval::<f64>(&doc).unfinished(id),
        "closed, it says: {refused}\nopen, it says only: {}",
        said(&doc, id)
    );
}

/// **Nor is an open chain that crosses a closed loop beside it**: the
/// middle side runs through the square whatever is written next.
#[test]
fn an_open_chain_that_crosses_a_closed_loop_is_not_quiet() {
    let square = vec![
        at(0.0, 0.0),
        to(2.0, 0.0),
        to(2.0, 2.0),
        to(0.0, 2.0),
        home(),
    ];
    let through = vec![at(-3.0, 4.0), to(-3.0, 1.0), to(5.0, 1.0), to(5.0, 4.0)];
    let (doc, id) = insert(empty(), of(vec![square, through]));
    assert!(
        !eval::<f64>(&doc).unfinished(id),
        "it says only: {}",
        said(&doc, id)
    );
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
    let corner = ProgramStep::LineTo(ProgramTarget::Point([
        Formula::var(w, Dimension::Length),
        len(0.0),
    ]));
    let (doc, id) = insert(doc, of(vec![vec![at(0.0, 0.0), corner, to(2.0, 2.0)]]));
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
    let corner = ProgramStep::LineTo(ProgramTarget::Point([
        Formula::var(w, Dimension::Length),
        len(0.0),
    ]));
    let loops = vec![LoopProgram::Chain(vec![
        at(0.0, 0.0),
        corner,
        to(2.0, 2.0),
        step,
    ])];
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

/// **A write that adds a read of a deleted variable is refused, though the
/// profile reads that variable already at another step.** The control adds
/// a step with no read. Red where the reads a node may keep are held by
/// variable, and not by where they are.
#[test]
fn a_second_read_of_a_deleted_variable_is_refused() {
    let (doc, id, w) = reads_a_deleted();
    pushed(&doc, id, w, to(0.0, 2.0)).expect("the control");
    let again = ProgramStep::LineTo(ProgramTarget::Point([
        len(0.0),
        Formula::var(w, Dimension::Length),
    ]));
    let added = pushed(&doc, id, w, again);
    assert!(added.is_err(), "a new read of the deleted variable lands");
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
        ProgramStep::Line(Formula::var(w, Dimension::Length)),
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
    let block = |steps| LoopProgram::Each {
        index: Formula::var(k, Dimension::Count),
        body: Box::new(LoopProgram::Chain(steps)),
    };
    let steps = vec![at(0.0, 0.0), to(1.0, 0.0), to(1.0, 1.0)];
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
        at(0.0, 0.0),
        ProgramStep::Angle(fixture::ang(0.0)),
        ProgramStep::Line(side),
    ];
    let (beside, id) = insert(plain.clone(), of(vec![steps]));
    assert!(eval::<f64>(&beside).unfinished(id), "{}", said(&beside, id));
    assert_eq!(mc(&beside), mc(&plain));
    assert_eq!(drive(&beside), drive(&plain));
}

/// **The deeper fault is said first of a profile that has both**: a loop
/// at depth two beside a second outer loop. Main said the outer loops.
#[test]
fn nesting_too_deep_is_said_before_several_outer_loops() {
    let square = |x: f64, r: f64| {
        vec![
            at(x - r, -r),
            to(x + r, -r),
            to(x + r, r),
            to(x - r, r),
            home(),
        ]
    };
    let loops = vec![
        square(0.0, 3.0),
        square(0.0, 2.0),
        square(0.0, 1.0),
        square(9.0, 1.0),
    ];
    let (doc, id) = insert(empty(), of(loops));
    let text = said(&doc, id);
    assert!(text.contains("depth 2"), "{text}");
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
