//! **A node's failure is one value** (GUI-DESIGN G6): its headline in
//! the decision's lever, its account, its levers resolved to what they
//! edit, and its quantities told in the unit the author wrote
//! (geom-core README, "A number told to a person").

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, FailureLever, Formula,
    LoopProgram, Node, NodeError, NodeResult, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, SlotId, Speaker, apply, evaluate,
};
use geom_core::{Notation, Tol};

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn mint(doc: &ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("edit refused: {e}"));
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

fn mm(x: f64) -> Formula {
    Formula::length_in(x, quantity::MM).unwrap()
}

fn failed(ev: &Evaluation<f64>, node: RecipeNodeId) -> &NodeError {
    match ev.nodes.get(&node) {
        Some(NodeResult::Failed(e)) => e,
        other => panic!("expected a failure, got {other:?}"),
    }
}

/// An 80 × 50 × 10 mm plate, written in millimetres, one vertical edge
/// filleted at `radius` mm: the plate's first wall is 80 mm long and its
/// last 50 mm, and the edge between them is the one filleted.
fn plate(radius: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-one-value"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Rectangle {
                centre: [mm(40.0), mm(25.0)],
                width: mm(80.0),
                height: mm(50.0),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(10.0),
        },
    );
    let ev = eval(&doc);
    let lateral = editor_core::all_edges(&ev, extrude)
        .into_iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("the plate has a vertical edge");
    mint(&doc, Node::fillet(extrude, mm(radius), vec![lateral]))
}

/// **The oversized fillet reads in millimetres, in its radius's own
/// terms, with the size that fits stated on the radius lever** — not
/// "0.05 m apart", and not "reduce the blend size" with no size.
#[test]
fn an_oversized_fillet_says_its_setback_against_the_face_in_the_radius_unit() {
    let (doc, fillet) = plate(60.0);
    let ev = eval(&doc);
    let failure = failed(&ev, fillet).failure(&doc, Speaker::of(&doc));
    let notation = failure.notation(Notation::DEFAULT);
    assert_eq!(
        notation.length,
        quantity::MM,
        "the failure is told in the radius's written unit, not the working notation's metres"
    );
    assert_eq!(
        failure.headline(Notation::DEFAULT).to_string(),
        "the 60 mm setback does not fit across this face, 50 mm wide",
        "the headline compares the setback against the face in the radius's unit"
    );
    let account = failure
        .account(Notation::DEFAULT)
        .expect("the clearance decision writes its account");
    assert!(
        account.to_string().contains("are 50 mm apart") && !account.to_string().contains(" m "),
        "the account's numbers are told in mm too: {account}"
    );
    let Some(FailureLever::Slot {
        node,
        slot: SlotId::Radius,
        under: Some(under),
    }) = failure.levers.first()
    else {
        panic!(
            "the first lever is the fillet's radius with the size that fits: {:?}",
            failure.levers
        );
    };
    assert_eq!(*node, fillet, "the lever edits the fillet's own slot");
    assert_eq!(
        geom_core::Tell::told_in(under, notation).to_string(),
        "50 mm",
        "a radius under 50 mm clears the 50 mm face"
    );
    let (under_doc, under_fillet) = plate(49.0);
    assert!(
        matches!(
            eval(&under_doc).nodes.get(&under_fillet),
            Some(NodeResult::Ok(_))
        ),
        "the bound is one a radius under it passes: a 49 mm fillet on the plate builds"
    );
    assert_eq!(
        failure.line.to_string().matches("Extrude").count(),
        0,
        "the value spells no site address of its own; the site lines say it: {}",
        failure.line
    );
    let whole = failed(&ev, fillet).spoken(&doc, &ev).to_string();
    assert!(
        whole.contains("refused at "),
        "a text door, which draws no site lines, still says where: {whole}"
    );
}

/// **The working notation stands where nothing was written in a unit**:
/// a fillet whose values were all written in metres reads in metres,
/// and a reader who works in inches still reads the author's mm.
#[test]
fn the_unit_rule_reads_the_lever_slot_first_and_the_working_notation_last() {
    let (doc, fillet) = plate(60.0);
    let ev = eval(&doc);
    let inches = Notation {
        length: quantity::IN,
        ..Notation::DEFAULT
    };
    let failure = failed(&ev, fillet).failure(&doc, Speaker::of(&doc));
    let notation = failure.notation(inches);
    assert_eq!(
        notation.length,
        quantity::MM,
        "the radius's mm stands over the reader's inches"
    );
    assert_eq!(
        notation.angle, inches.angle,
        "no angle is written, so the working notation's angle unit stands"
    );
    let whole = failed(&ev, fillet).spoken(&doc, &ev);
    assert!(
        whole.to_string().contains("0.05 m apart"),
        "the flattened sentence, read by no one in particular, is canonical: {whole}"
    );
    assert!(
        whole.told_in(notation).to_string().contains("50 mm apart"),
        "the same sentence told in the failure's notation reads mm: {whole}"
    );
}

/// **A profile junction that turns straight back is offered the cusp it
/// would declare**, at the step the kernel names.
#[test]
fn a_reversing_junction_offers_to_declare_its_cusp() {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive("failure-cusp"), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::At([mm(0.0), mm(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([mm(10.0), mm(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([mm(5.0), mm(5.0)])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let ev = eval(&doc);
    let error = failed(&ev, profile);
    let failure = error.failure(&doc, Speaker::of(&doc));
    assert!(
        failure.account.is_some(),
        "the cusp decision writes its story apart: {failure:?} from {error:?}"
    );
    assert_eq!(
        failure.levers.first(),
        Some(&FailureLever::DeclareCusp {
            profile,
            loop_: 0,
            step: 2,
        }),
        "the cusp is declared before the step that reverses: {failure:?}"
    );
}
