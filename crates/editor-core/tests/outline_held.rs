//! **An outline is held as far as it is written, and is said in one of two
//! voices** (`[recipe.doors]`; `Evaluation::unfinished`). One that has
//! only not closed yet is unfinished, and is quiet while nothing reads it;
//! once something does, it is that node's failure. A step that cannot
//! follow the one before it is a failure at that step, at once.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, insert, len, len2};
use editor_core::{
    Dimension, DocEdit, EditError, Formula, FreeVar, LoopEntry, LoopProgram, Node, NodeErrorKind,
    NodeStanding, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, VarDecl,
    VarId, VarName, apply,
};
use geom_core::Tol;

fn to(x: f64, y: f64) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()))
}

/// Three sides of a square, its last left unwritten.
fn three_sides() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        to(2.0, 0.0),
        to(2.0, 2.0),
        to(0.0, 2.0),
    ])
}

/// A leg with a fillet opened at its start, which no leg has reached.
fn out_of_order() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([5.0, 0.0]).into()),
        ProgramStep::Fillet(len(0.1)),
        to(6.0, 0.0),
    ])
}

fn profile(loops: Vec<LoopEntry<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        ProfileDoc::empty_derived("outline-held", Tol::witness()),
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    )
}

fn extruded(doc: ProfileDoc, profile: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

/// **The same outline is quiet unread and a failure once read.** Red if
/// the status does not look at who reads it: the first assertion for one
/// that is always loud, the second for one that is always quiet.
#[test]
fn an_unfinished_outline_is_quiet_until_something_reads_it() {
    let (doc, id) = profile(vec![three_sides().into()]);
    let ev = eval::<f64>(&doc);
    assert!(ev.unfinished(id));
    let failure = fixture::own_failure(&ev, id).expect("it has no value");
    let said = failure.kind.to_string();
    assert_eq!(
        said,
        "profile loop 0 is not closed yet: it stops after step 3, \"line to\". \
         Recourse: end the last step at \"Start (close)\""
    );
    let (doc, reader) = extruded(doc, id);
    let ev = eval::<f64>(&doc);
    assert!(!ev.unfinished(id), "the extrude reads it");
    assert!(matches!(
        ev.usable(reader),
        Err(NodeStanding::Poisoned { .. })
    ));
}

/// **A profile with no loops yet is unfinished**, quiet unread, though it
/// has a value, the empty region; and what reads it refuses it.
#[test]
fn a_profile_with_no_loops_is_unfinished() {
    let (doc, id) = profile(Vec::new());
    let ev = eval::<f64>(&doc);
    assert!(ev.usable(id).is_ok(), "{:?}", ev.stand(id));
    assert!(ev.unfinished(id));
    let (doc, reader) = extruded(doc, id);
    let ev = eval::<f64>(&doc);
    assert!(!ev.unfinished(id), "the extrude reads it");
    assert!(
        fixture::own_failure(&ev, reader).is_some(),
        "{:?}",
        ev.stand(reader)
    );
}

/// **A block that draws no member is no unfinished outline**: its loop is
/// written, and a count of none is an answer. Red if the status asks how
/// many loops are drawn.
#[test]
fn a_block_of_no_members_is_finished() {
    let (doc, k) = fixture::index(
        ProfileDoc::empty_derived("outline-held", Tol::witness()),
        "k",
        0,
    );
    let (doc, id) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopEntry::Each {
                index: Formula::var(k, editor_core::Dimension::Count),
                body: LoopProgram::circle(0.0, 0.0, 1.0).unwrap(),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let ev = eval::<f64>(&doc);
    assert!(ev.usable(id).is_ok(), "{:?}", ev.stand(id));
    assert!(!ev.unfinished(id));
}

/// **A wrong loop is said before an unfinished one**, whichever is written
/// first: the profile is not quiet, and the loop named is the wrong one.
/// Red if evaluation says the first loop refused, whatever its refusal.
#[test]
fn a_wrong_loop_is_said_before_an_unfinished_one() {
    for (loops, wrong) in [
        (vec![three_sides().into(), out_of_order().into()], 1),
        (vec![out_of_order().into(), three_sides().into()], 0),
    ] {
        let (doc, id) = profile(loops);
        let ev = eval::<f64>(&doc);
        assert!(!ev.unfinished(id), "loop {wrong} is wrong");
        let kind = fixture::own_failure(&ev, id).map(|e| &e.kind);
        assert!(
            matches!(
                kind,
                Some(NodeErrorKind::ProfileReplay { loop_, error, .. })
                    if *loop_ == wrong && error.raised_at() == 1
            ),
            "loop {wrong}: {kind:?}"
        );
        let stops: Vec<_> = (ev.written(id).expect("what it wrote").named.iter())
            .map(|place| format!("{place:?}"))
            .collect();
        assert_eq!(
            stops,
            [format!("Stop({wrong})")],
            "the loop the drawing marks"
        );
    }
}

/// **An outline that is unfinished stops nothing beside it**: a body made
/// of another profile is the document's product still, and evaluates as it
/// does without it. Red if an unread unfinished profile refuses the
/// product.
#[test]
fn an_unread_unfinished_outline_stops_no_product() {
    let (doc, square) = fixture::on_frame(
        ProfileDoc::empty_derived("outline-held", Tol::witness()),
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    let (doc, body) = extruded(doc, square);
    let (doc, _) = insert(doc, fixture::stood(body));
    let product = |doc: &ProfileDoc| {
        let ev = eval::<f64>(doc);
        editor_core::product(doc, &ev, Tol::witness()).map(|_| ())
    };
    product(&doc).expect("the block is a product");
    let (doc, unfinished) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![three_sides().into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    assert!(eval::<f64>(&doc).unfinished(unfinished));
    product(&doc).expect("still a product");
}

/// **Each step is one edit, and the last one closes it**: a square written
/// a step at a time is unfinished after each step but the last, and a value
/// after that.
#[test]
fn an_outline_written_a_step_at_a_time_is_unfinished_until_it_closes() {
    let mut steps = Vec::new();
    let (mut doc, id) = profile(vec![LoopProgram::Chain(Vec::new()).into()]);
    for next in [
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        to(2.0, 0.0),
        to(2.0, 2.0),
        ProgramStep::LineTo(ProgramTarget::Start),
    ] {
        let ev = eval::<f64>(&doc);
        assert!(ev.unfinished(id), "after {} steps", steps.len());
        steps.push(next);
        let Some(Node::Profile(program)) = doc.node(id) else {
            panic!("the profile is a profile")
        };
        let mut ids = program.kept_in_place();
        ids[0].push(None);
        (doc, _) = fixture::step(
            doc,
            DocEdit::SetProgram {
                node: id,
                loops: vec![LoopProgram::Chain(steps.clone()).into()],
                ids,
                fresh: Vec::new(),
            },
        );
    }
    let ev = eval::<f64>(&doc);
    assert!(ev.usable(id).is_ok(), "{:?}", ev.stand(id));
    assert!(!ev.unfinished(id));
}

/// **A profile that reads a deleted variable is still written to**, by
/// itself or in a formula: the edit writes that read as it stood, and is
/// not refused for it. One that adds such a read is.
#[test]
fn a_deleted_variable_a_profile_reads_does_not_stop_its_other_steps() {
    let tol = Tol::witness();
    let reads = |x: Formula| {
        let mut steps = three_sides();
        let LoopProgram::Chain(chain) = &mut steps else {
            unreachable!("a chain")
        };
        chain[1] = ProgramStep::LineTo(ProgramTarget::Point([x, len(0.0)].into()));
        steps
    };
    let w = |var: VarId| Formula::var(var, Dimension::Length);
    let sum = |var: VarId| Formula::add(w(var), len(1.0)).expect("two lengths");
    let spellings: [&dyn Fn(VarId) -> Formula; 2] = [&w, &sum];
    for spelled in spellings {
        let (doc, _) = fixture::step(
            ProfileDoc::empty_derived("outline-held", tol),
            DocEdit::DeclareVar {
                name: VarName::from_static("w"),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 2.0)),
            },
        );
        let var = doc.var_named("w").expect("declared");
        let profile = |loops| {
            Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: None,
            })
        };
        let (doc, reader) = insert(doc, profile(vec![reads(spelled(var)).into()]));
        let (doc, other) = insert(doc, profile(vec![three_sides().into()]));
        let (doc, _) = fixture::step(doc, DocEdit::DeleteVar { var: var.into() });
        let write = |node| {
            let Some(Node::Profile(program)) = doc.node(node) else {
                panic!("the profile is a profile")
            };
            let mut ids = program.kept_in_place();
            ids[0].push(None);
            let mut steps = reads(spelled(var));
            if let LoopProgram::Chain(chain) = &mut steps {
                chain.push(to(0.0, 1.0));
            }
            let edit = DocEdit::SetProgram {
                node,
                loops: vec![steps.into()],
                ids,
                fresh: Vec::new(),
            };
            apply(&doc, &edit, tol)
        };
        let written = write(reader).expect("the read was there").doc;
        let ev = eval::<f64>(&written);
        let failure = fixture::own_failure(&ev, reader).expect("nothing gives it a value");
        assert!(
            matches!(failure.kind, NodeErrorKind::Expr { .. }),
            "{:?}",
            failure.kind
        );
        let refused = write(other).expect_err("the read is new here");
        assert!(
            matches!(refused, EditError::SlotUnresolvedVar { .. }),
            "{refused:?}"
        );
    }
}
