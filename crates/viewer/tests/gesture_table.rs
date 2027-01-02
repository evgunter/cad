//! **The mid-gesture policy as one executable table**: what a value
//! gesture — a slot or document-variable drag — refuses, asserted per
//! operation.
//!
//! The policy used to be 23 copies of one guard spread through
//! `DocSession::perform`'s dispatch, and no row could execute it: a
//! reader answering "is X safe mid-drag" had to walk every arm, and a
//! new operation joined the enum without the question being put. It is
//! now [`SessionOp::permitted_during_value_gesture`], consulted once
//! before dispatch. The rows below do not all deliver the same thing,
//! and reading them as one story overstates each of them, so each one
//! says what it is worth.
//!
//! # What `expected` delivers
//!
//! [`expected`] is a SECOND, hand-written copy of the answers, so an
//! accidental edit to the predicate fails here rather than passing by
//! agreeing with itself. Its index half, checked against `OP_COUNT`,
//! is what makes a MISSING sample fail too — an unasserted variant is
//! the same silence in a different place.
//!
//! **This is the only row here that can catch a WRONG table entry**,
//! and it catches one by disagreeing with a second hand-written copy,
//! not by consulting behaviour. Both copies were written by one author
//! in one commit, so the honest scope is narrower than "the answers are
//! checked": reversing the whole table — every op permitted, in the
//! predicate and in `expected` together — turns eight tests red, five
//! of them outside this file.
//!
//! **Which refusals those five witness is a second census and has its
//! own rule**: an op is witnessed from outside when a test outside this
//! file asserts `Refusal::GestureInFlight` for it with a drag open —
//! the union of the ops in those five assertion sites. That union is 19
//! of the 24 refusals. The five with no external witness are
//! [`SessionOp::DeleteNode`], [`SessionOp::ProveRange`],
//! [`SessionOp::SetSlotUnit`], [`SessionOp::DeclareVar`] and
//! [`SessionOp::AddMate`]; for those, `expected` is the only place the
//! answer is written down rather than a check on a written answer.
//! That is strictly more than the dispatch recorded before the table
//! existed, and it is not the same as an independent confirmation.
//!
//! **What the census rule cannot see** is a test that witnesses a
//! refusal without naming it — one asserting that nothing was
//! committed, say — so 19 is a floor on the witnessed set and not a
//! measurement of it. The reversal count above is the measurement that
//! does not depend on the naming.
//!
//! # What the behavioural rows deliver
//!
//! The table is a claim about `DocSession::perform`, not about a bool,
//! so `every_op_behaves_as_the_table_says` opens a real gesture and
//! performs every operation against it. It compares `perform`'s fencing
//! against the very predicate `perform` reads, so it CANNOT catch a
//! wrong table entry — flip one answer in the predicate alone and this
//! row stays green while `the_table_answers_for_every_op` goes red.
//! What it does deliver is that `perform` consults the table AT ALL,
//! that the refusal it raises is [`Refusal::GestureInFlight`] and not
//! some other, that a fenced op commits nothing, and that no arm has
//! re-added a guard of its own — which is exactly what deleting 23
//! guards put at risk. A permitted op may still refuse for its own
//! reasons (an `Open` of a path that is not there, an `Undo` with no
//! history) — the assertion is about WHICH refusal, never about
//! success. `nothing_is_fenced_when_no_gesture_is_in_flight` is the
//! same shape with the gesture closed.
//!
//! # The other drag's table
//!
//! The session has TWO independent drags and they refuse different
//! sets, so there are two tables and this file checks both.
//! [`SessionOp::permitted_during_free_move`] has two refusals rather
//! than 26 and they have a name, so it is NOT restated here as a
//! second copy of 42 rows: [`SessionOp::replaces_the_document`] says
//! the property the table encodes — an operation that puts a different
//! document under the session — and
//! `the_free_move_table_refuses_exactly_the_replacement_doors` checks
//! the table against it over the same sample roster. That is a
//! different row from `expected`'s, and a stronger one, because the
//! two sides are not one statement written twice.
//!
//! `no_operation_dissolves_an_in_flight_free_move_in_silence` is the
//! behavioural half, and it asserts the INVARIANT over every operation
//! rather than two rows about the two doors that used to break it: a
//! probe ends because the user ended it, or because a prune reported
//! killing it, or the row fails.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::Formula;
use viewer::session::BooleanSpec;

use std::collections::BTreeSet;

use common::len;
use pncad::document::{
    Dimension, Doc, DocEdit, DocumentId, FreeVar, Node, ProfileProgram, RecipeNodeId, SlotId,
    VarId, VarName,
};
use pncad::geom_core::Tol;
use pncad::prelude::{EntityKind, MM, StableName};
use viewer::display::DisplayFault;
use viewer::props::SlotValue;
use viewer::session::{
    CancelDoor, DocSession, FaceSelection, FreeMoveName, GestureName, Hovered, NamingEntry,
    PartSelectSpec, PatternRuleSpec, RangeTarget, Refusal, SaveAct, Selection, SessionOp,
    ValueGestureName,
};

/// The number of answers `expected` hands out, which is also the
/// number of samples `every_op` owes: one per `SessionOp` variant, and
/// two for `SaveAnyway`, whose answer is the door it repeats. Not a free-standing claim: `expected`'s
/// exhaustive match hands out the indices `0..OP_COUNT`, and
/// `the_table_answers_for_every_op` checks the samples land on each
/// exactly once — so a variant added without a sample fails, and one
/// added without an answer does not compile.
const OP_COUNT: usize = 95;

/// A document with a literal-driven extrude — a slot a gesture can
/// actually open on, which the expression-driven fixture is not.
fn fixture(tol: Tol) -> (DocSession, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("view1b-gesture-table", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.005),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, _) = common::placed(&doc, extrude, tol);
    (DocSession::inline(doc, tol), extrude)
}

/// A well-formed face name. Nothing here resolves it: every op that
/// carries one is either refused before it looks or stores it as-is.
fn face(node: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![],
    }
}

/// A mate for the mate door — well-formed and never evaluated here: a
/// rest of `node`'s face on itself.
fn seat(node: RecipeNodeId) -> pncad::document::Mate<Formula> {
    crate::fixture::rest(common::head(face(node)), common::head(face(node)))
}

/// One sample of every `SessionOp` variant, in `expected`'s order.
///
/// The values are well-formed and otherwise arbitrary: a refused op
/// never reaches its own validation, and a permitted one is asserted
/// on WHICH refusal it gives, not on succeeding.
pub(crate) fn every_op(node: RecipeNodeId, save_to: &std::path::Path) -> Vec<SessionOp> {
    let param = VarName::from_static("thickness");
    // A variable no fixture holds: every op carrying it is refused
    // before it looks, or refused by the door for the absence.
    let var = VarId::new(0, 0x7468_6963_6b6e);
    vec![
        SessionOp::Select(Selection::Node(node)),
        SessionOp::Follow(Selection::Node(node)),
        SessionOp::Hover(Some(Hovered::Face(FaceSelection {
            name: face(node),
            node,
            body: 0,
        }))),
        SessionOp::DeleteNode { node },
        SessionOp::SetSlot {
            node,
            slot: SlotId::Distance,
            value: SlotValue::Continuous(0.02),
        },
        SessionOp::ProveRange {
            target: RangeTarget::Slot {
                node,
                slot: SlotId::Distance,
            },
        },
        SessionOp::SetSlotUnit {
            node,
            slots: vec![SlotId::Distance],
            unit: MM.def(),
        },
        SessionOp::SetSlotExpression {
            node,
            slot: SlotId::Distance,
            text: "1.0 m".to_owned(),
        },
        SessionOp::NegateSlot {
            node,
            slot: SlotId::Distance,
        },
        SessionOp::SetVariable {
            var,
            value: SlotValue::Continuous(0.02),
        },
        SessionOp::SetVariableUnit {
            var,
            unit: MM.def(),
        },
        SessionOp::SetVariableText {
            var,
            text: "5 mm".to_owned(),
        },
        SessionOp::DeclareVar {
            name: param.clone(),
            value: FreeVar::continuous(Dimension::Length, 0.005),
        },
        SessionOp::DeclareInto {
            name: param.clone(),
            value: FreeVar::continuous(Dimension::Length, 0.005),
            entry: NamingEntry::Slot {
                node,
                slot: SlotId::Distance,
                text: "2 * thickness".to_owned(),
            },
        },
        SessionOp::BeginGesture {
            node,
            slot: SlotId::Distance,
        },
        SessionOp::BeginVariableGesture { var },
        SessionOp::PreviewGesture {
            node,
            slot: SlotId::Distance,
            value: 0.01,
        },
        SessionOp::CommitGesture {
            node,
            slot: SlotId::Distance,
        },
        SessionOp::PreviewVariableGesture { var, value: 0.01 },
        SessionOp::CommitVariableGesture { var },
        SessionOp::CancelGesture,
        SessionOp::Undo,
        SessionOp::Redo,
        SessionOp::CancelEvaluation,
        SessionOp::StopRange,
        SessionOp::Reevaluate,
        SessionOp::ReadFolder,
        SessionOp::Open(save_to.with_file_name("no-such-document.pncad")),
        SessionOp::OpenHanded(viewer::docio::HandedDocument {
            name: "handed.pncad".to_owned(),
            doc: std::sync::Arc::new(Doc::empty_derived("handed", Tol::witness())),
        }),
        SessionOp::Save(save_to.to_path_buf()),
        SessionOp::Overwrite(save_to.to_path_buf()),
        SessionOp::SaveAsNewDocument(save_to.with_file_name("forked.pncad")),
        SessionOp::SaveAnyway(SaveAct::Save, save_to.to_path_buf()),
        SessionOp::SaveAnyway(
            SaveAct::NewDocument,
            save_to.with_file_name("forked-anyway.pncad"),
        ),
        SessionOp::SetBodyOn { node, on: false },
        SessionOp::ShowBefore {
            nodes: [node].into(),
        },
        SessionOp::SetSpaceHidden {
            space: VarId::WORLD,
            hidden: true,
        },
        SessionOp::BeginFreeMove { node },
        SessionOp::PreviewFreeMove {
            node,
            frame: editor_core::test_support::shift([0.0, 0.0, 0.02]).into(),
        },
        SessionOp::CommitFreeMove { node },
        SessionOp::CancelFreeMove,
        SessionOp::AddMate {
            placement: node,
            mate: Box::new(seat(node)),
            values: Vec::new(),
        },
        SessionOp::NewDocument {
            name: "view1b-fresh".to_owned(),
        },
        SessionOp::AddProfile { loops: vec![] },
        SessionOp::AddPath {
            chain: common::shape(&[pncad::profile::Step::Start(
                pncad::geom_core::Point2::origin(),
            )]),
        },
        SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        },
        SessionOp::AddExtrude {
            profile: node,
            distance: len(0.01),
        },
        SessionOp::AddRevolve {
            profile: node,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: common::ang(1.0),
        },
        SessionOp::AddTube {
            major_radius: len(0.02),
            window: pncad::document::TubeWindow::Full,
            minor_radius: len(0.005),
        },
        SessionOp::AddHollowTube {
            major_radius: len(0.02),
            window: pncad::document::TubeWindow::Full,
            minor_radius: len(0.005),
            wall: len(0.001),
        },
        SessionOp::AddLoft {
            first: node,
            then: vec![(
                node,
                vec![pncad::document::StationMove::Slide {
                    along: pncad::document::Axis3::Z,
                    by: len(0.01),
                }],
            )],
            matching: pncad::document::LoftMatch::InOrder,
            v_degree: Formula::count(1),
        },
        SessionOp::AddSweep {
            profile: node,
            path: node,
            heading: common::ang(0.0),
        },
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![node.into(), node.into()]),
            relates: Vec::new(),
        },
        SessionOp::AddSplit {
            target: node.into(),
            plane: viewer::session::ToolPlane::Face(FaceSelection {
                name: face(node),
                node,
                body: 0,
            }),
        },
        SessionOp::AddPattern {
            input: node.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
        SessionOp::AddFusedPattern {
            input: node.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
        SessionOp::AddFillet {
            target: node,
            radius: len(0.001),
            selection: vec![face(node)],
        },
        SessionOp::AddChamfer {
            target: node,
            distance: len(0.001),
            selection: vec![face(node)],
        },
        SessionOp::AddShell {
            target: node,
            thickness: len(0.001),
            open: crate::common::flat(vec![face(node)]),
        },
        SessionOp::AddDraft {
            target: node,
            walls: vec![face(node)],
            neutral: viewer::session::ToolPlane::Face(viewer::session::FaceSelection {
                name: face(node),
                node,
                body: 0,
            }),
            pull: viewer::session::PullSense::AlongTheNormal,
            angle: common::ang(0.03),
        },
        SessionOp::AddPart {
            of: node,
            select: PartSelectSpec::Instance(1),
        },
        SessionOp::AddInstance {
            id: DocumentId::derive("view1b-no-such-part"),
        },
        SessionOp::AcceptPartVersion {
            id: DocumentId::derive("view1b-no-such-part"),
        },
        SessionOp::EditSteps {
            node,
            base: pncad::document::ProfileProgram {
                loops: vec![],
                ids: Vec::new(),
                on: None,
            },
            loops: vec![],
            ids: vec![],
        },
        SessionOp::TakeFaceLoop {
            profile: node,
            edge: viewer::session::EdgeSelection {
                name: pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Edge,
                    node,
                    path: Vec::new(),
                },
                node,
                body: 0,
            },
        },
        SessionOp::SetLabel {
            node,
            label: Some(pncad::document::Label::new("renamed").expect("a label")),
        },
        SessionOp::SetBoundShape {
            node,
            shape: pncad::document::BoundShape::AtMost,
        },
        SessionOp::SetLoftMatch {
            node,
            matching: pncad::document::LoftMatch::InOrder,
        },
        SessionOp::DrawFree { node },
        SessionOp::SetOpeningMode {
            node,
            mode: pncad::topo::OpeningMode::Flat,
        },
        SessionOp::Repick {
            node,
            slot: pncad::document::OperandSlot::Target,
            pick: viewer::session::Repicked::Read(pncad::document::BodyRead::plain(
                pncad::document::Operand::from(node),
            )),
        },
        SessionOp::CreateLabelled {
            creation: viewer::session::Creation::of(SessionOp::AddProfile { loops: vec![] })
                .expect("adding a profile creates a node"),
            label: pncad::document::Label::new("Profile 1").expect("a label"),
        },
        SessionOp::RenameVar {
            var,
            name: Some(VarName::from_static("depth")),
        },
        SessionOp::DeleteVar { var },
        SessionOp::SetSlotVariable {
            node,
            slot: SlotId::Distance,
            var,
            name: None,
        },
        SessionOp::DeclineOffer {
            node,
            slot: SlotId::Distance,
        },
        SessionOp::RemoveConstraint {
            mate: pncad::document::MateRef::new(
                node,
                pncad::document::ConstraintId(pncad::document::MintId::new(0, 1)),
            ),
        },
        SessionOp::IntoOwnSpace { placement: node },
        SessionOp::Place {
            body: node.into(),
            target: pncad::document::Operand::Var(VarId::WORLD),
            name: None,
        },
        SessionOp::SetBundle {
            placement: node,
            base: viewer::session::PlacementBase {
                target: pncad::document::Operand::Var(VarId::WORLD),
                constraints: Vec::new(),
            },
            target: viewer::session::PlaceTarget::space(VarId::WORLD),
            constraints: pncad::document::stand().bundle(),
        },
        SessionOp::PlaceAndSetBundle {
            body: node.into(),
            into: VarId::WORLD,
            copy: node,
            placement: node,
            base: viewer::session::PlacementBase {
                target: pncad::document::Operand::Var(VarId::WORLD),
                constraints: Vec::new(),
            },
            target: viewer::session::PlaceTarget::space(VarId::WORLD),
            constraints: pncad::document::stand().bundle(),
        },
        SessionOp::DrawOnFace {
            face: FaceSelection {
                name: face(node),
                node,
                body: 0,
            },
            traced: Vec::new(),
            chains: Vec::new(),
        },
        SessionOp::DrawOnDatum { datum: node },
        SessionOp::SetProduct {
            bodies: vec![node.into()],
        },
        SessionOp::AddToProduct { node, body: None },
        SessionOp::ProductIntoWorld,
        SessionOp::TakeFromProduct { node, body: None },
        SessionOp::RepointPlacements {
            source: pncad::document::VarId::WORLD,
            onto: node.into(),
        },
        SessionOp::AddMirror {
            body: node.into(),
            plane: viewer::session::ToolPlane::Face(viewer::session::FaceSelection {
                name: pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Face,
                    node,
                    path: Vec::new(),
                },
                node,
                body: 0,
            }),
        },
        SessionOp::EachMember(viewer::session::EachMember::Mirror {
            body: node.into(),
            plane: viewer::session::ToolPlane::Read(node.into()),
        }),
        // A finding's assertion, as the kernel minted it: the touching
        // blocks' rest, in a document of its own.
        SessionOp::AssertQuieting {
            quieting: minted_rest(),
        },
        // A failing count's new number, as the kernel minted it.
        SessionOp::Recount {
            recount: minted_recount(),
        },
        // A value claim, the op's two-node arm: the measure and the
        // assertion over its output.
        SessionOp::AddAssertion {
            a: viewer::session::AssertedSeat::Body(node.into()),
            b: viewer::session::AssertedSeat::Body(node.into()),
            claim: viewer::session::AssertedClaim::Value {
                measure: pncad::document::PairMeasure::Gap,
                relation: pncad::document::AssertionRelation::Equal,
                bound: Formula::zero(Dimension::Length),
            },
        },
        // An existence claim: the solids measure over one body, and the
        // assertion over its count.
        SessionOp::AssertSolids {
            of: viewer::session::AssertedSeat::Body(node.into()),
            relation: pncad::document::AssertionRelation::AtLeast,
            bound: Formula::count(1),
        },
        // A claim about a mould, of a body and a pull off a face of it.
        SessionOp::AssertMould {
            of: node,
            pull: viewer::session::ToolPlane::Face(viewer::session::FaceSelection {
                name: face(node),
                node,
                body: 0,
            }),
            claim: viewer::session::MouldClaim::Releases { on: face(node) },
        },
    ]
}

/// **The assertion two touching blocks' rest carries**, as the kernel
/// minted it ([`crate::offers::blocks`]); checked once per process.
fn minted_rest() -> pncad::document::Quieting {
    static MINTED: std::sync::OnceLock<pncad::document::Quieting> = std::sync::OnceLock::new();
    MINTED
        .get_or_init(|| {
            let session =
                crate::offers::blocks(Tol::witness(), viewer::test_support::CLEARANCE_SIDE);
            session
                .checks()
                .expect("the registry ran")
                .findings
                .iter()
                .find_map(|f| match &f.evidence {
                    pncad::document::CheckEvidence::UnprovenCoincidence {
                        quieting: Some(quieting),
                        ..
                    } => Some(quieting.clone()),
                    _ => None,
                })
                .expect("the blocks' rest carries its claim")
        })
        .clone()
}

/// **The change a failing count of pieces carries**, as the kernel minted
/// it ([`crate::offers::miscounted`]); checked once per process.
fn minted_recount() -> pncad::document::Recount {
    static MINTED: std::sync::OnceLock<pncad::document::Recount> = std::sync::OnceLock::new();
    MINTED.get_or_init(|| crate::offers::miscounted().2).clone()
}

/// The answers, restated by hand: `(index, permitted mid-drag)`.
fn expected(op: &SessionOp) -> (usize, bool) {
    match op {
        // Layer-3 moves: neither the document nor the history is
        // touched, so a drag has nothing to protect from them.
        SessionOp::Select(_) => (0, true),
        // A link followed is a selection move, as `Select` is.
        SessionOp::Follow(_) => (72, true),
        SessionOp::Hover(_) => (1, true),
        SessionOp::DeleteNode { .. } => (2, false),
        SessionOp::SetSlot { .. } => (3, false),
        SessionOp::ProveRange { .. } => (4, false),
        SessionOp::SetSlotUnit { .. } => (5, false),
        SessionOp::SetSlotExpression { .. } => (6, false),
        SessionOp::NegateSlot { .. } => (87, false),
        SessionOp::SetVariable { .. } => (7, false),
        SessionOp::DeclareVar { .. } => (8, false),
        // A declaration and an entry, each fenced alone.
        SessionOp::DeclareInto { .. } => (86, false),
        // The two doors that OPEN a value gesture. Permitted by this
        // table and refused anyway, by `g1::Slot::begin` — rule 1,
        // held once for both gestures and off the very state this
        // table is consulted on. A `false` row here would raise the
        // same `GestureInFlight` one layer up and leave the door's own
        // arm unreachable, which is the argument
        // `permitted_during_free_move` already makes for
        // `BeginFreeMove`.
        SessionOp::BeginGesture { .. } => (9, true),
        SessionOp::BeginVariableGesture { .. } => (10, true),
        // The gesture's own driving doors: a guard here would leave a
        // drag with no way to end. Permitted BY THIS TABLE is the
        // whole of what these rows say — the four that name a target
        // are refused `WrongGesture` from inside their own arms when
        // the target is not the open gesture's, which is a question
        // about a payload and not about an operation.
        SessionOp::PreviewGesture { .. } => (11, true),
        SessionOp::CommitGesture { .. } => (12, true),
        SessionOp::PreviewVariableGesture { .. } => (13, true),
        SessionOp::CommitVariableGesture { .. } => (14, true),
        SessionOp::CancelGesture => (15, true),
        SessionOp::Undo => (16, false),
        SessionOp::Redo => (17, false),
        SessionOp::CancelEvaluation => (18, true),
        // Stops a `range?` run, which reads the document and moves
        // nothing a drag previews against.
        SessionOp::StopRange => (62, true),
        SessionOp::Reevaluate => (19, true),
        // Reads the folder: neither the document nor a preview moves.
        SessionOp::ReadFolder => (65, true),
        SessionOp::Open(_) => (20, false),
        // The same replacement, from a file with no path.
        SessionOp::OpenHanded(_) => (81, false),
        // Save writes the COMMITTED history, which a preview is not
        // in. Whether a save under an open drag should be permitted at
        // all is an open question; this row records today's answer and
        // makes a change to it visible.
        SessionOp::Save(_) => (21, true),
        // The same write naming no head, permitted as Save is.
        SessionOp::Overwrite(_) => (66, true),
        // Save anyway repeats the door it names, so it is permitted as
        // that door is: Save and Overwrite are, the fork is not.
        SessionOp::SaveAnyway(SaveAct::Save | SaveAct::Overwrite, _) => (67, true),
        SessionOp::SaveAnyway(SaveAct::NewDocument, _) => (68, false),
        SessionOp::SetBodyOn { .. } => (22, true),
        // The free-move gesture is a SECOND drag with its own state
        // and its own in-flight refusal; a value gesture says nothing
        // about it in either direction.
        SessionOp::BeginFreeMove { .. } => (23, true),
        SessionOp::PreviewFreeMove { .. } => (24, true),
        SessionOp::CommitFreeMove { .. } => (25, true),
        SessionOp::CancelFreeMove => (26, true),
        SessionOp::AddMate { .. } => (27, false),
        SessionOp::NewDocument { .. } => (28, false),
        SessionOp::AddProfile { .. } => (30, false),
        SessionOp::AddPath { .. } => (88, false),
        SessionOp::AddDatum { .. } => (63, false),
        SessionOp::AddExtrude { .. } => (31, false),
        SessionOp::AddRevolve { .. } => (32, false),
        SessionOp::AddTube { .. } => (69, false),
        SessionOp::AddHollowTube { .. } => (70, false),
        SessionOp::AddLoft { .. } => (71, false),
        SessionOp::AddSweep { .. } => (89, false),
        SessionOp::AddShell { .. } => (73, false),
        SessionOp::AddDraft { .. } => (91, false),
        SessionOp::AddBoolean { .. } => (33, false),
        SessionOp::AddSplit { .. } => (34, false),
        SessionOp::AddPattern { .. } => (36, false),
        SessionOp::AddFusedPattern { .. } => (37, false),
        SessionOp::AddFillet { .. } => (38, false),
        SessionOp::AddChamfer { .. } => (39, false),
        SessionOp::AddInstance { .. } => (40, false),
        SessionOp::EditSteps { .. } => (41, false),
        // The same document edit, formed from a click.
        SessionOp::TakeFaceLoop { .. } => (94, false),
        // The variable row's other two doors, both document edits
        // and both fenced for `SetVariable`'s reason.
        SessionOp::SetVariableUnit { .. } => (42, false),
        SessionOp::SetVariableText { .. } => (43, false),
        // One more insert door, fenced with every other one: it
        // commits to the history, which is what a drag has to be
        // protected from.
        SessionOp::AddPart { .. } => (44, false),
        // It commits an action to the history (every reference to the
        // part moves), which is what a drag has to be protected from.
        SessionOp::AcceptPartVersion { .. } => (46, false),
        // A rename is a document edit, fenced for `SetVariable`'s reason,
        // and a labelled creation is a creation.
        SessionOp::SetLabel { .. } => (47, false),
        // An assertion's shape written: a document edit, fenced for
        // `SetVariable`'s reason.
        SessionOp::SetBoundShape { .. } => (76, false),
        // A loft's match written: a document edit, fenced for
        // `SetVariable`'s reason.
        SessionOp::SetLoftMatch { .. } => (90, false),
        // A re-pick writes one slot: a document edit, fenced for
        // `SetVariable`'s reason.
        SessionOp::Repick { .. } => (77, false),
        // A display operation, as `SetBodyOn` is: the picture the
        // re-pick tool picks on.
        SessionOp::ShowBefore { .. } => (78, true),
        SessionOp::DrawFree { .. } => (79, false),
        // A mode written: a document edit, fenced for `SetVariable`'s
        // reason.
        SessionOp::SetOpeningMode { .. } => (92, false),
        SessionOp::CreateLabelled { .. } => (48, false),
        // A variable's rename and delete are document edits, fenced
        // for `SetVariable`'s reason.
        SessionOp::RenameVar { .. } => (49, false),
        SessionOp::DeleteVar { .. } => (50, false),
        // The slot-write gesture is a document edit, fenced for
        // `SetVariable`'s reason; declining an offer touches neither the
        // document nor the history.
        SessionOp::SetSlotVariable { .. } => (51, false),
        SessionOp::DeclineOffer { .. } => (52, true),
        // A bundle edit: a document edit, fenced with every other one.
        SessionOp::RemoveConstraint { .. } => (53, false),
        // A re-target and a bundle written: a document edit, fenced
        // with every other one.
        SessionOp::IntoOwnSpace { .. } => (54, false),
        // The placement editor's two Applies: an insert door and a
        // bundle written, each fenced with every other document edit.
        SessionOp::Place { .. } => (61, false),
        SessionOp::SetBundle { .. } => (35, false),
        // An insert and a bundle written: a document edit, fenced with
        // every other one.
        SessionOp::PlaceAndSetBundle { .. } => (82, false),
        // An insert door, fenced with every other one.
        SessionOp::AddMirror { .. } => (55, false),
        // An insert door, fenced with every other one.
        SessionOp::EachMember(_) => (75, false),
        // What the document makes: a document edit, fenced with every
        // other one.
        SessionOp::SetProduct { .. } => (56, false),
        // An insert door, fenced with every other one.
        SessionOp::DrawOnFace { .. } => (57, false),
        SessionOp::DrawOnDatum { .. } => (80, false),
        // The fork re-identifies every state of the history the drag
        // previews against.
        SessionOp::SaveAsNewDocument(_) => (58, false),
        // A display operation, as `SetBodyOn` is.
        SessionOp::SetSpaceHidden { .. } => (59, true),
        // What the document makes, as `SetProduct` is.
        SessionOp::AddToProduct { .. } => (60, false),
        SessionOp::ProductIntoWorld => (84, false),
        SessionOp::TakeFromProduct { .. } => (85, false),
        // What the placements place: a document edit, fenced with every
        // other one.
        SessionOp::RepointPlacements { .. } => (29, false),
        // An insert door, fenced with every other one.
        SessionOp::AddAssertion { .. } => (45, false),
        // The same insert door, from a finding's value.
        SessionOp::AssertQuieting { .. } => (64, false),
        // A failing assertion's number written: a document edit, fenced
        // for `SetVariable`'s reason.
        SessionOp::Recount { .. } => (83, false),
        // The same insert door, over one body's count.
        SessionOp::AssertSolids { .. } => (74, false),
        // The same insert door, over a body and a pull.
        SessionOp::AssertMould { .. } => (93, false),
    }
}

#[test]
fn the_table_answers_for_every_op() {
    let tol = Tol::witness();
    let (_, node) = fixture(tol);
    let dir = common::tempdir("view1b-gesture-table");
    let ops = every_op(node, &dir.join("saved.pncad"));
    let mut seen = [false; OP_COUNT];
    for op in &ops {
        let (index, want) = expected(op);
        assert!(!seen[index], "two samples for index {index}: {op:?}");
        seen[index] = true;
        assert_eq!(
            op.permitted_during_value_gesture(),
            want,
            "the table's answer for {op:?}"
        );
    }
    let missing: Vec<usize> = (0..OP_COUNT).filter(|i| !seen[*i]).collect();
    assert!(missing.is_empty(), "variants with no sample: {missing:?}");
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **That `perform` consults the table, not that the table is right.**
/// Every op runs against a real in-flight gesture and the fencing is
/// compared with the predicate `perform` itself reads, so a wrong entry
/// agrees with itself here; a re-added arm-level guard, or a `perform`
/// that stopped consulting the table, does not.
///
/// **The two begin doors are fenced and NOT by this table**, the way
/// `no_operation_dissolves_an_in_flight_free_move_in_silence` says the
/// same of `BeginFreeMove`: a second begin under an open drag is
/// refused by `g1::Slot::begin` itself, with the same
/// `GestureInFlight` one layer down. The expectation says so rather
/// than smoothing it over, because a table row would be a second
/// spelling of one answer.
#[test]
fn every_op_behaves_as_the_table_says() {
    let tol = Tol::witness();
    let dir = common::tempdir("view1b-gesture-behaviour");
    let (_, node) = fixture(tol);
    for op in every_op(node, &dir.join("saved.pncad")) {
        let (mut session, extrude) = fixture(tol);
        assert!(
            session
                .perform(SessionOp::BeginGesture {
                    node: extrude,
                    slot: SlotId::Distance,
                })
                .refusal
                .is_none(),
            "the fixture's gesture opens"
        );
        let outcome = session.perform(op.clone());
        let fenced = matches!(outcome.refusal, Some(Refusal::GestureInFlight));
        let begins_a_second_gesture = matches!(
            op,
            SessionOp::BeginGesture { .. } | SessionOp::BeginVariableGesture { .. }
        );
        assert_eq!(
            fenced,
            !op.permitted_during_value_gesture() || begins_a_second_gesture,
            "{op:?} refused {:?} with a gesture in flight",
            outcome.refusal
        );
        if fenced {
            assert!(
                outcome.committed.is_empty(),
                "{op:?} committed while fenced"
            );
        }
    }
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **A refused begin runs no target check** — rule 1 before the
/// target, at both value-gesture doors.
///
/// `g1::Slot::begin` validates only once the slot is known free, so a
/// begin arriving under an open drag is answered that a drag is still
/// open rather than told about a field it was never going to open.
/// That ordering is the whole of what moving the answer down had to
/// preserve: with the mid-gesture table's rows gone, the two doors'
/// own checks — a driven slot, a variable the document does not
/// declare — would otherwise run first and answer a question nobody
/// asked.
///
/// Both halves matter, so both are asserted: under an open drag the
/// refusal is `GestureInFlight`, and with no drag open the SAME two
/// begins still get their own refusals, so the check has not been
/// dropped on the way in.
///
/// Where it goes red: hoist `guard_driven` or the variable lookup out
/// of `DocSession::start`'s closure and the first half turns into
/// `DrivenByExpression` / `NoSuchVariable`; drop either check and the
/// second half stops refusing at all.
#[test]
fn a_begin_under_an_open_drag_refuses_before_it_checks_its_target() {
    let tol = Tol::witness();
    let (mut session, first, second, param) = two_fields(tol);
    let undeclared = VarId::new(0, 0x6e6f_7375_6368);

    // The second extrude's distance becomes a computed slot, which is
    // what `begin_gesture`'s own check refuses.
    assert!(
        session
            .perform(SessionOp::SetSlotExpression {
                node: second,
                slot: SlotId::Distance,
                text: param.as_str().to_owned(),
            })
            .refusal
            .is_none(),
        "the fixture's second slot is driven by the variable"
    );

    let driven = SessionOp::BeginGesture {
        node: second,
        slot: SlotId::Distance,
    };
    let missing = SessionOp::BeginVariableGesture { var: undeclared };

    // With nothing in flight, each door answers for its own target.
    assert!(
        matches!(
            session.perform(driven.clone()).refusal,
            Some(Refusal::DrivenByExpression { .. })
        ),
        "a drag on a computed slot is refused by the slot's driver"
    );
    assert!(
        matches!(
            session.perform(missing.clone()).refusal,
            Some(Refusal::NoSuchVariable(var)) if var == undeclared
        ),
        "a drag on an undeclared variable is refused by the lookup"
    );

    assert!(
        session
            .perform(SessionOp::BeginGesture {
                node: first,
                slot: SlotId::Distance,
            })
            .refusal
            .is_none(),
        "the fixture's drag opens"
    );

    // And under an open drag, rule 1 answers both before they do.
    let refused = session.perform(driven).refusal;
    assert!(
        matches!(refused, Some(Refusal::GestureInFlight)),
        "the driven slot's check answered for a gesture nothing was opening: {refused:?}"
    );
    let refused = session.perform(missing).refusal;
    assert!(
        matches!(refused, Some(Refusal::GestureInFlight)),
        "the variable lookup answered for a gesture nothing was opening: {refused:?}"
    );
}

/// The other half of "unchanged behaviour": with no gesture open, the
/// in-flight refusal is unreachable for every operation.
#[test]
fn nothing_is_fenced_when_no_gesture_is_in_flight() {
    let tol = Tol::witness();
    let dir = common::tempdir("view1b-gesture-absent");
    let (_, node) = fixture(tol);
    for op in every_op(node, &dir.join("saved.pncad")) {
        let (mut session, _) = fixture(tol);
        let outcome = session.perform(op.clone());
        assert!(
            !matches!(outcome.refusal, Some(Refusal::GestureInFlight)),
            "{op:?} claimed a gesture that is not in flight"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **The four `*FreeMove` rows, exercised rather than asserted.**
///
/// The table permits the free-move quartet during a value gesture, so
/// the two drags can be open at once. What makes that sound is one
/// identity: a value gesture's edits leave the recipe's NODE GRAPH
/// alone, and every display predicate is a function of that graph — so
/// the scratch document the view resolves against and the committed
/// one `free_move_check` admits against — for the op and for the panel
/// that draws the control — give the same answer, and the prune a
/// gesture's commit runs cannot discard what it is holding.
///
/// **The gesture here drags a node's slot.** A read of one member of
/// a row over the other post carries a structural index — the node
/// slot the identity is actually about. Dragging a document
/// variable instead would write only `doc.params`, which no display
/// predicate reads, and every assertion below would hold for any
/// implementation of them.
///
/// The row and the read stand in a space of their own, apart from the
/// probed instance's.
///
/// Where it goes red: give a value gesture an edit that changes the
/// node graph and the identity block fails outright (`free_move_check`
/// disagrees across the two documents); leave the identity and break
/// the prune instead and the last two blocks fail — the committed probe
/// vanishes, and the in-flight free-move is killed. That kill is
/// REPORTED, in `killed_gesture` and deliberately not in `superseded`,
/// which `review_gui4_r1.rs:823-855` holds in both directions. (This
/// sentence used to cite `:815-819` and to call the silence current
/// behaviour recorded rather than endorsed; the number named a
/// scene-stats assertion several blocks earlier and was already wrong
/// when it was written, and the silence it described was ended by the
/// third withdrawal kind.) Reversing the table's four rows fails the
/// first block, at `BeginFreeMove`.
/// A member read's index: the structural slot the gesture drags.
const INDEX: SlotId = SlotId::Index {
    seat: pncad::document::OperandSlot::Source,
    k: 0,
};

#[test]
fn a_value_gesture_and_a_free_move_probe_do_not_disturb_each_other() {
    let tol = Tol::witness();
    let bench = common::asm::bench("view7-two-gestures", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    let post = bench.post_a;
    // In a space of its own, post_a is a space, which the
    // probe moves; pinned at the identity, it is drawn where it stood.
    common::asm::unpin(&mut session, post);

    fn perform(session: &mut DocSession, op: SessionOp) -> viewer::session::OpOutcome {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
        outcome
    }

    // A row over the other post, and a read of one of its members: the
    // member's index is the node slot a value gesture can open on in an
    // assembly of bare instances. Both stand in a space of their own,
    // apart from the probed instance's. No
    // session door authors a member read that stays out of the world
    // (the part door places its read), so the two are written into the
    // bench's stored assembly and the bench reopened.
    use pncad::document::{BodyRead, Formula, Node, Operand, Placed, stand};
    let mut doc = session.committed_doc().clone();
    let room = common::insert_into(&mut doc, Node::Space, tol);
    let room = Operand::Var(doc.output(room, 0).expect("a new space defines its space"));
    let (doc, k) = crate::fixture::index(doc, "k", 4);
    let stepped = Placed::of(
        &doc,
        Vec::new(),
        crate::fixture::slides_along(k, [1.0, 0.0, 0.0], 0.03),
    );
    let (doc, family) = crate::fixture::insert(
        doc,
        Node::place(
            BodyRead::plain(Operand::Node(bench.post_b)),
            room.clone(),
            stepped.bundle(),
        ),
    );
    let doc = crate::fixture::yielded(doc, family);
    let (doc, pattern) = crate::fixture::insert(
        doc,
        Node::place(
            BodyRead::indexed(family, vec![Formula::count(0)]),
            room,
            stand().bundle(),
        ),
    );
    let mut ws = pncad::workspace::Workspace::open(&bench.dir).expect("the workspace opens");
    ws.resave(
        &doc,
        pncad::workspace::Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        tol,
    )
    .expect("the assembly stores");
    let mut session = common::asm::open_bench(&bench, tol);
    session.pump();
    assert!(
        viewer::world::is_drawn(session.doc(), &session.run_standing(), post),
        "the probed instance is drawn"
    );

    // The node-writing gesture door.
    {
        let slot = INDEX;
        // The spaces the probe's admission reads are a landing's, so
        // the last edit lands before the drags open.
        session.pump();
        let drag_to = 2.0;
        let probe = editor_core::test_support::shift([0.0, 0.0, 0.011]);

        perform(
            &mut session,
            SessionOp::BeginGesture {
                node: pattern,
                slot,
            },
        );
        perform(
            &mut session,
            SessionOp::PreviewGesture {
                node: pattern,
                slot,
                value: drag_to,
            },
        );
        // The gesture really is in flight and really is previewing a
        // DIFFERENT document: without that the identity below is a
        // comparison of one document with itself.
        assert_ne!(
            session.doc(),
            session.committed_doc(),
            "{slot:?}: a preview puts a scratch document on screen"
        );
        assert!(matches!(
            session.perform(SessionOp::Undo).refusal,
            Some(Refusal::GestureInFlight)
        ));

        // The identity, read off the two documents the display layer
        // actually consults — the shown one (the panel's admission
        // test and the view's resolution) and the committed one (the
        // op's admission test).
        // The spaces are read off the landed evaluation, which answers
        // the committed document while the scratch is on screen: a
        // value gesture leaves the graph the spaces follow alone.
        let spaces = session.space_evaluation();
        assert!(
            spaces.is_some(),
            "{slot:?}: mid-drag, the landing still answers the shown document's spaces"
        );
        assert_eq!(
            viewer::display::free_move_check(session.doc(), &session.run_standing(), spaces, post),
            viewer::display::free_move_check(
                session.committed_doc(),
                &session.run_standing(),
                spaces,
                post
            ),
            "{slot:?}: the shown and committed documents admit the same probes"
        );
        // The member the read takes is the dragged value, so the two
        // documents draw different members of the family; the spaces
        // they show, which the probe's admission and the prune read,
        // are the graph's.
        assert_eq!(
            viewer::world::shown_spaces(session.doc(), &session.run_standing()),
            viewer::world::shown_spaces(session.committed_doc(), &session.run_standing()),
            "{slot:?}: the two documents show the same spaces"
        );

        // And once the SCRATCH lands, its landing answers the committed
        // document's spaces too, so the probe still opens mid-drag.
        session.pump();
        assert_ne!(
            session.landed_pair().map(|(doc, _)| doc),
            Some(session.committed_doc()),
            "{slot:?}: the landing is the scratch's"
        );
        assert!(
            viewer::display::free_move_check(
                session.committed_doc(),
                &session.run_standing(),
                session.space_evaluation(),
                post
            )
            .is_ok(),
            "{slot:?}: a scratch landing answers the spaces of both documents"
        );

        // A whole free-move gesture, mid-value-gesture, through
        // `perform` — and the view, resolved against the SCRATCH
        // document, puts the previewed frame on the instance's copy.
        perform(&mut session, SessionOp::BeginFreeMove { node: post });
        perform(
            &mut session,
            SessionOp::PreviewFreeMove {
                node: post,
                frame: probe.into(),
            },
        );
        assert_eq!(
            viewer::test_support::held_frame(session.display_view().moved_nodes.get(&bench.post_a)),
            viewer::test_support::held_frame(Some(&probe)),
            "{slot:?}: the previewed probe reaches its drawn copy under a scratch document"
        );
        perform(&mut session, SessionOp::CommitFreeMove { node: post });
        assert_eq!(
            viewer::test_support::held_frame(crate::common::asm::frame_of(&session, post)),
            viewer::test_support::held_frame(Some(&probe))
        );

        // The value gesture lands its own value over a committed
        // probe: one edit, no supersession, probe intact.
        let outcome = perform(
            &mut session,
            SessionOp::CommitGesture {
                node: pattern,
                slot,
            },
        );
        assert_eq!(
            outcome.committed.len(),
            1,
            "{slot:?}: one edit for the whole drag"
        );
        // The door actually taken, so the claim above is executed
        // rather than described: a structural slot's drag writes the
        // node's slot (`DocEdit::SetStructuralParam`).
        assert!(
            matches!(&outcome.committed[0], DocEdit::SetStructuralParam { .. }),
            "{slot:?} took an unexpected door: {:?}",
            outcome.committed[0]
        );
        assert!(
            outcome.withdrawn.superseded.is_empty(),
            "{slot:?}: a slot drag supersedes no probe: {:?}",
            outcome.withdrawn.superseded
        );
        assert_eq!(
            viewer::test_support::held_frame(crate::common::asm::frame_of(&session, post)),
            viewer::test_support::held_frame(Some(&probe))
        );

        // And the same over an IN-FLIGHT free-move, which the prune
        // kills outright rather than reporting. The committed value
        // lands first: admission reads a landing's spaces.
        session.pump();
        perform(&mut session, SessionOp::BeginFreeMove { node: post });
        perform(
            &mut session,
            SessionOp::BeginGesture {
                node: pattern,
                slot,
            },
        );
        perform(
            &mut session,
            SessionOp::PreviewGesture {
                node: pattern,
                slot,
                value: drag_to + 1.0,
            },
        );
        perform(
            &mut session,
            SessionOp::CommitGesture {
                node: pattern,
                slot,
            },
        );
        assert_eq!(
            session.display().probing(),
            Some(post),
            "{slot:?}: committing a slot drag left the free-move gesture in flight"
        );
        perform(&mut session, SessionOp::CancelFreeMove);
    }
}

// --- the cancel doors -----------------------------------------------

/// **Which operations cancel a GESTURE.**
///
/// The rule ranges over what an operation cancels, NOT over what it is
/// called. [`SessionOp::CancelEvaluation`] is spelled `Cancel` and
/// cancels a RUN: its control is the one beside the spinner that
/// reports the run, and it is available exactly while a run is
/// outstanding rather than while a gesture is. A name-shaped sweep —
/// every variant whose identifier starts `Cancel` — would hand it a
/// gesture door, and would keep agreeing with itself while the door
/// was wrong.
fn cancels_a_gesture(op: &SessionOp) -> bool {
    match op {
        SessionOp::CancelGesture | SessionOp::CancelFreeMove => true,
        SessionOp::Select(_)
        | SessionOp::Follow(_)
        | SessionOp::Hover(_)
        | SessionOp::DeleteNode { .. }
        | SessionOp::RemoveConstraint { .. }
        | SessionOp::Place { .. }
        | SessionOp::SetBundle { .. }
        | SessionOp::PlaceAndSetBundle { .. }
        | SessionOp::IntoOwnSpace { .. }
        | SessionOp::SetSlot { .. }
        | SessionOp::SetSlotVariable { .. }
        | SessionOp::DeclineOffer { .. }
        | SessionOp::ProveRange { .. }
        | SessionOp::SetSlotUnit { .. }
        | SessionOp::SetSlotExpression { .. }
        | SessionOp::NegateSlot { .. }
        | SessionOp::SetVariable { .. }
        | SessionOp::Recount { .. }
        | SessionOp::SetVariableUnit { .. }
        | SessionOp::SetVariableText { .. }
        | SessionOp::DeclareVar { .. }
        | SessionOp::DeclareInto { .. }
        | SessionOp::RenameVar { .. }
        | SessionOp::DeleteVar { .. }
        | SessionOp::BeginGesture { .. }
        | SessionOp::BeginVariableGesture { .. }
        | SessionOp::PreviewGesture { .. }
        | SessionOp::CommitGesture { .. }
        | SessionOp::PreviewVariableGesture { .. }
        | SessionOp::CommitVariableGesture { .. }
        | SessionOp::Undo
        | SessionOp::Redo
        | SessionOp::CancelEvaluation
        | SessionOp::StopRange
        | SessionOp::Reevaluate
        | SessionOp::ReadFolder
        | SessionOp::Open(_)
        | SessionOp::OpenHanded(_)
        | SessionOp::Save(_)
        | SessionOp::Overwrite(_)
        | SessionOp::SaveAsNewDocument(_)
        | SessionOp::SaveAnyway(..)
        | SessionOp::SetBodyOn { .. }
        | SessionOp::ShowBefore { .. }
        | SessionOp::SetSpaceHidden { .. }
        | SessionOp::BeginFreeMove { .. }
        | SessionOp::PreviewFreeMove { .. }
        | SessionOp::CommitFreeMove { .. }
        | SessionOp::AddMate { .. }
        | SessionOp::NewDocument { .. }
        | SessionOp::DrawOnFace { .. }
        | SessionOp::DrawOnDatum { .. }
        | SessionOp::AddProfile { .. }
        | SessionOp::AddPath { .. }
        | SessionOp::AddDatum { .. }
        | SessionOp::EditSteps { .. }
        | SessionOp::TakeFaceLoop { .. }
        | SessionOp::AddExtrude { .. }
        | SessionOp::AddRevolve { .. }
        | SessionOp::AddTube { .. }
        | SessionOp::AddHollowTube { .. }
        | SessionOp::AddLoft { .. }
        | SessionOp::AddSweep { .. }
        | SessionOp::AddBoolean { .. }
        | SessionOp::AddSplit { .. }
        | SessionOp::AddMirror { .. }
        | SessionOp::EachMember(_)
        | SessionOp::AddAssertion { .. }
        | SessionOp::AssertQuieting { .. }
        | SessionOp::AssertSolids { .. }
        | SessionOp::AssertMould { .. }
        | SessionOp::AddPattern { .. }
        | SessionOp::AddFusedPattern { .. }
        | SessionOp::AddFillet { .. }
        | SessionOp::AddChamfer { .. }
        | SessionOp::AddShell { .. }
        | SessionOp::AddDraft { .. }
        | SessionOp::AddPart { .. }
        | SessionOp::AddInstance { .. }
        | SessionOp::AcceptPartVersion { .. }
        | SessionOp::SetLabel { .. }
        | SessionOp::SetBoundShape { .. }
        | SessionOp::SetLoftMatch { .. }
        | SessionOp::DrawFree { .. }
        | SessionOp::SetOpeningMode { .. }
        | SessionOp::Repick { .. }
        | SessionOp::SetProduct { .. }
        | SessionOp::AddToProduct { .. }
        | SessionOp::ProductIntoWorld
        | SessionOp::TakeFromProduct { .. }
        | SessionOp::RepointPlacements { .. }
        | SessionOp::CreateLabelled { .. } => false,
    }
}

/// Same variant, without asking [`SessionOp`] for an equality it does
/// not have: a door's operation carries no payload, so the
/// discriminant is the whole of its identity.
fn same_variant(a: &SessionOp, b: &SessionOp) -> bool {
    core::mem::discriminant(a) == core::mem::discriminant(b)
}

/// **Every gesture cancel has a chrome door, and nothing else does.**
///
/// The population is [`cancels_a_gesture`]'s — a match over `SessionOp`
/// the compiler completes — asked of `every_op`'s samples, which
/// `the_table_answers_for_every_op` holds to one per variant. So this
/// row ranges over the whole enum and not over the two variants its
/// author had in mind: adding a third gesture with a cancel and no
/// door reds here, and so does a door for an operation that cancels no
/// gesture.
///
/// It is also the row that fails if `cancel_doors` loses a door. The
/// stranded-drag row below exercises one door; this one is what says
/// there are exactly as many as there are operations behind them.
#[test]
fn every_gesture_cancel_has_a_chrome_door() {
    let tol = Tol::witness();
    let dir = common::tempdir("view-cancel-door-census");
    let (session, node) = fixture(tol);
    let doors = session.cancel_doors();
    let mut cancels = 0;
    for op in every_op(node, &dir.join("saved.pncad")) {
        let wanted = usize::from(cancels_a_gesture(&op));
        let found = doors
            .iter()
            .filter(|door| same_variant(&door.op, &op))
            .count();
        assert_eq!(found, wanted, "chrome doors for {op:?}");
        cancels += wanted;
    }
    assert_eq!(
        doors.len(),
        cancels,
        "a door with no cancelling operation behind it"
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **One name per family**, and the witness that the list is complete.
///
/// `family` is an exhaustive match, so a third kind of gesture does not
/// compile until it is sampled here; the rows below then range over
/// every family rather than over the two their author had in mind.
fn family(name: &GestureName) -> usize {
    match name {
        GestureName::Value(ValueGestureName::Slot { .. }) => 0,
        GestureName::Value(ValueGestureName::Variable(_)) => 1,
        GestureName::FreeMove(_) => 2,
    }
}

/// Two distinct names per family, which is what an injectivity check
/// needs: the pairs differ in the payload and in nothing else.
fn sample_names() -> Vec<GestureName> {
    let names = vec![
        GestureName::Value(ValueGestureName::Slot {
            node: RecipeNodeId::new(0, 3),
            slot: SlotId::Distance,
        }),
        GestureName::Value(ValueGestureName::Slot {
            node: RecipeNodeId::new(0, 4),
            slot: SlotId::Distance,
        }),
        GestureName::Value(ValueGestureName::Variable(VarId::new(0, 0x68))),
        GestureName::Value(ValueGestureName::Variable(VarId::new(0, 0x77))),
        GestureName::FreeMove(FreeMoveName {
            node: RecipeNodeId::new(0, 3),
        }),
        GestureName::FreeMove(FreeMoveName {
            node: RecipeNodeId::new(0, 4),
        }),
    ];
    let covered: BTreeSet<usize> = names.iter().map(family).collect();
    assert_eq!(
        covered,
        BTreeSet::from([0, 1, 2]),
        "a gesture family with no sample name"
    );
    names
}

/// The three operations a gesture name mints, which is the other
/// direction of [`SessionOp::names_gesture`].
///
/// The begin and the commit are asked of [`GestureName`] itself, which
/// is the door a chrome builds a vocabulary through
/// (`widgets::value_gesture`, `widgets::free_move_gesture`); only the
/// preview goes to the half, because its value kind is the half's.
fn minted(name: &GestureName) -> [SessionOp; 3] {
    let preview = match name {
        GestureName::Value(value) => value.preview(1.0),
        GestureName::FreeMove(probe) => {
            probe.preview(editor_core::test_support::shift([1.0, 0.0, 0.0]))
        }
    };
    [name.begin(), preview, name.commit()]
}

/// **The three spellings are one concept, and the tree says so
/// mechanically.**
///
/// Six driving operations name their gesture three ways — a node and
/// a slot, a variable name, an instance — and
/// [`SessionOp::names_gesture`] is where they become one
/// [`GestureName`]. Asserted over `every_op`'s samples, which
/// `the_table_answers_for_every_op` holds to one per variant, so the
/// population is the whole enum:
///
/// - an operation names a gesture exactly when its VARIANT is one a
///   gesture name mints. The population that answers comes from
///   [`sample_names`] through [`minted`] rather than from a second
///   hand-written list of the enum: this file's own rule is that a
///   second copy catches a wrong entry, and a copy in the same order
///   and grouping as the original catches a typist, not an author.
/// - reading a name off an operation and minting the operations back
///   from that name land on the same VARIANT.
/// - every operation a name mints reads back as that same name.
///
/// **What the last two are together, and what they are not.** Each
/// alone is weak: the variant check ignores the payload, and the
/// round trip is a FIXED-POINT check, which any idempotent wrong
/// answer satisfies — `names_gesture` returning `RecipeNodeId(0)` for
/// every slot drag passes both, and passed the whole viewer suite.
/// `a_name_is_the_payload_it_was_read_off` is the row that closes it,
/// by anchoring the round trip at a name this file wrote rather than
/// at one `names_gesture` produced.
#[test]
fn every_driving_operation_names_one_gesture() {
    let tol = Tol::witness();
    let dir = common::tempdir("view-gesture-name-census");
    let (_, node) = fixture(tol);
    let mintable: Vec<SessionOp> = sample_names().iter().flat_map(minted).collect();
    for op in every_op(node, &dir.join("saved.pncad")) {
        let named = op.names_gesture();
        assert_eq!(
            named.is_some(),
            mintable.iter().any(|minted| same_variant(minted, &op)),
            "whether {op:?} names a gesture"
        );
        let Some(name) = named else { continue };
        let vocabulary = minted(&name);
        assert!(
            vocabulary.iter().any(|minted| same_variant(minted, &op)),
            "{op:?} names a gesture whose own operations are not of its variant"
        );
        for minted in vocabulary {
            assert_eq!(
                minted.names_gesture().as_ref(),
                Some(&name),
                "{minted:?} was minted by a name it does not answer with"
            );
        }
    }
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **A name carries the payload it was read off.**
///
/// `every_driving_operation_names_one_gesture` structurally cannot see
/// this. Its containment arm compares VARIANTS, and its round trip is
/// a FIXED POINT — it reads a name off an operation and checks that
/// minting from THAT name reads back the same — so any wrong answer
/// that is idempotent satisfies it. A `names_gesture` whose slot arm
/// answered `RecipeNodeId(0)` for every slot drag, discarding the node
/// the operation exists to carry, passes that row and passed the whole
/// viewer suite.
///
/// **The anchor is what closes it**: [`sample_names`] is hand-written
/// and owes nothing to `names_gesture`, so minting from one of those
/// and reading it back is an IDENTITY check rather than a fixed-point
/// one. That mutation reds here on the first name.
///
/// The second arm is injectivity — two operations that drive different
/// gestures must not read back as one name, or a chrome that spells
/// its target once would steer whichever drag collided with it. It is
/// the weaker of the two and kept because it fails differently: the
/// identity arm names the payload that was dropped, this one names the
/// two gestures that became one.
///
/// Both range over the sampled targets and not over all of them: two
/// nodes, two variables and two instances, one pair per family, with
/// [`sample_names`]'s own exhaustive witness that no family is missing.
#[test]
fn a_name_is_the_payload_it_was_read_off() {
    let names = sample_names();
    for name in &names {
        for op in minted(name) {
            let read = op
                .names_gesture()
                .expect("a minted operation names its gesture");
            assert_eq!(
                &read, name,
                "{op:?} was minted by this name and reads back as another"
            );
        }
    }
    for (i, name) in names.iter().enumerate() {
        for other in names.iter().skip(i + 1) {
            assert_ne!(name, other, "two sample names are one name");
            for op in minted(name) {
                let read = op
                    .names_gesture()
                    .expect("a minted operation names its gesture");
                assert_ne!(
                    &read, other,
                    "{op:?} reads back as another gesture's name, so two drags became one"
                );
            }
        }
    }
}

/// **A gesture's cancel is its DRAG's**, and the name is what decides
/// which of the two.
///
/// The two cancels are one per drag rather than one per gesture, so
/// [`GestureName::cancel`] is the only place the choice is made: a
/// control that emitted the other drag's cancel would abandon a
/// gesture nobody let go of, or refuse while the pointer still holds
/// one. `widgets`' own escape rows drive both through a real widget;
/// this is the mapping those two rest on, over both names of each
/// drag.
#[test]
fn a_names_cancel_is_its_own_drags() {
    for name in [
        GestureName::Value(ValueGestureName::Slot {
            node: RecipeNodeId::new(0, 3),
            slot: SlotId::Distance,
        }),
        GestureName::Value(ValueGestureName::Variable(VarId::new(0, 0x68))),
    ] {
        assert!(
            matches!(name.cancel(), SessionOp::CancelGesture),
            "a value drag's cancel"
        );
    }
    assert!(
        matches!(
            GestureName::FreeMove(FreeMoveName {
                node: RecipeNodeId::new(0, 3)
            })
            .cancel(),
            SessionOp::CancelFreeMove
        ),
        "a probe's cancel"
    );
}

/// **A door is closed exactly when its OWN operation refuses.**
///
/// The toolbar draws a door while `CancelDoor::blocked` is `None`, so
/// what decides whether the door is on screen is the refusal the
/// operation answers with, not a test written beside the button — the
/// two cannot come to disagree, and a door is never drawn where its
/// click would be refused. Both doors, with no gesture of either kind
/// open: each is closed, on its operation's own refusal.
#[test]
fn a_door_is_closed_exactly_when_its_own_operation_refuses() {
    let tol = Tol::witness();
    for door in fixture(tol).0.cancel_doors() {
        let CancelDoor { label, op, blocked } = door;
        let blocked = blocked.expect("a fresh session holds no gesture of either kind");
        let (mut session, _) = fixture(tol);
        let refusal = session
            .perform(op)
            .refusal
            .expect("a cancel with no gesture behind it refuses");
        assert_eq!(
            blocked.to_string(),
            refusal.to_string(),
            "{label}: the door's closing reason is its operation's refusal"
        );
        assert_eq!(
            format!("{blocked:?}"),
            format!("{refusal:?}"),
            "{label}: and the same refusal, not merely the same sentence"
        );
    }
}

/// **Strand the fixture's distance drag**, and assert the strand: the
/// drag's own preview takes the extrude to zero height, the picked
/// face stops resolving, and the panel is handed no row — so the
/// release event that is the drag's only ordinary exit has no field to
/// fire on.
///
/// Two rows continue from here and they ask different things of it:
/// one closes the stranded drag through the chrome's door, the other
/// drags a second field while it is open.
fn strand_the_distance_drag(session: &mut DocSession, extrude: RecipeNodeId) {
    session.pump();
    let index = common::asm::index_of(session);
    let face = index
        .face_at(
            session.evaluation().expect("the inline seam landed"),
            &common::asm::down_at(0.02, 0.02),
        )
        .expect("the pick is not refused")
        .expect("the plate is under a ray straight down at its middle");
    session.perform(SessionOp::Select(Selection::Face(face)));
    assert!(session.standing().live(), "the picked face resolves");
    assert_eq!(
        session.slot_rows().first().map(|row| row.slot),
        Some(SlotId::Distance),
        "and the extrude's distance row — the field the drag opens on — is drawn"
    );

    // The drag opens, and its first preview takes the distance to zero.
    assert!(
        session
            .perform(SessionOp::BeginGesture {
                node: extrude,
                slot: SlotId::Distance,
            })
            .refusal
            .is_none(),
        "the drag opens on a literal slot"
    );
    assert!(
        session
            .perform(SessionOp::PreviewGesture {
                node: extrude,
                slot: SlotId::Distance,
                value: 0.0,
            })
            .refusal
            .is_none(),
        "a drag through zero is an ordinary drag"
    );
    session.pump();

    assert!(
        !session.standing().live(),
        "a zero-height extrude has no face for the picked name"
    );
    assert!(
        session.slot_rows().is_empty(),
        "the panel is handed no row. THIS ROW ASSERTS ONLY THAT: that a \
         group absent from the list is not drawn, and so reports no \
         release, is `properties_ui`'s `for group in &groups` and is \
         read rather than executed here"
    );
    assert!(
        matches!(
            session.perform(SessionOp::Undo).refusal,
            Some(Refusal::GestureInFlight)
        ),
        "while the drag is still open: every document move now refuses, \
         naming a remedy the release event can no longer deliver"
    );
}

/// **A slot drag can lose its only exit under the pointer still
/// holding it — traced, not supposed — and the door is what is left.**
///
/// The drag's exit is the release event on the field that opened it, so
/// the exit exists only on a frame the field is drawn. `slot_rows`
/// answers NOTHING for a selection whose standing is not live
/// (`Standing::live`: a face whose name did not resolve is not live),
/// and `pane::properties` draws one row per group it is handed — so on
/// such a frame the field is not there to report the release.
///
/// The drag itself is what kills the standing: every frame it moves
/// submits its scratch document, and a preview that takes the extrude's
/// distance to zero lands an evaluation the picked face does not
/// survive. No second pointer, no relayout and no other operation is
/// involved; `Select` and the feature rows are click-driven and cannot
/// fire under a held pointer, which is why the item that filed this
/// could not trace it through them.
///
/// **What this row establishes and what it does not.** It establishes
/// that the state the release would have to be reported in is a state
/// with no row to report it — the session half, end to end, through the
/// ops the widget emits. The last link, *a group that is not in the
/// list is not drawn and so reports no release*, is
/// `pane::properties_ui`'s `for group in &groups`, which is a
/// `ViewerBehavior` METHOD: it borrows the whole application, so no
/// headless drive reaches it (`panel_display.rs` says the same of the
/// field's own wiring, and `viewer::pane::headless` says what a drive
/// can reach instead). It is read, not run.
///
/// Where it goes red: give `CancelGesture` back to the no-op it would
/// be if `perform` stopped taking the gesture, or take the door out of
/// `cancel_doors`, and the recovery half fails; make a dead standing
/// keep its rows and the first half fails.
#[test]
fn a_drags_own_preview_can_strand_it_and_the_door_closes_it() {
    let tol = Tol::witness();
    let (mut session, extrude) = fixture(tol);
    strand_the_distance_drag(&mut session, extrude);

    // The door, which is drawn whatever the panel is showing.
    let door = session
        .cancel_doors()
        .into_iter()
        .find(|door| same_variant(&door.op, &SessionOp::CancelGesture))
        .expect("the drag's door");
    assert!(
        door.blocked.is_none(),
        "the door is live exactly while there is a gesture to close: {:?}",
        door.blocked
    );
    assert!(
        session.perform(door.op).refusal.is_none(),
        "and it closes the stranded drag"
    );
    session.pump();
    assert!(
        session.standing().live(),
        "after which the cancelled preview is off the screen and the \
         picked face is back"
    );
    assert!(
        session
            .perform(SessionOp::SetSlot {
                node: extrude,
                slot: SlotId::Distance,
                value: SlotValue::of(Dimension::Length, 0.006).expect("a finite length is a value"),
            })
            .refusal
            .is_none(),
        "and the document moves again — this fixture's history is empty, \
         so the op that shows the fence is gone is an edit and not an undo"
    );
}

/// **The free-move door is live exactly while the probe is**, and
/// closing it through the door takes the preview away.
///
/// The value drag's stranding trace above does not carry over to this
/// gesture and this row does not claim it does: the probe's field is
/// drawn off the shown document (`display::drawing_check` and
/// `display::free_move_check`), not off the landed evaluation, and a
/// document change while a probe is in flight is pruned rather than
/// stranded. What holds here is the other half of the item — the
/// operation had no emitter at all, so the refusal that tells a reader
/// to *finish the free-move first* named a remedy the chrome did not
/// offer.
#[test]
fn the_free_move_door_is_live_exactly_while_the_probe_is() {
    let tol = Tol::witness();
    let bench = common::asm::bench("view-cancel-door-free-move", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    let post = bench.post_a;
    // In a space of its own, post_a is a space the probe moves.
    common::asm::unpin(&mut session, post);

    let door = |session: &DocSession| {
        session
            .cancel_doors()
            .into_iter()
            .find(|door| same_variant(&door.op, &SessionOp::CancelFreeMove))
            .expect("the probe's door")
    };
    assert!(
        door(&session).blocked.is_some(),
        "no probe, no door to open"
    );

    assert!(
        session
            .perform(SessionOp::BeginFreeMove { node: post })
            .refusal
            .is_none()
    );
    let probe = editor_core::test_support::shift([0.0, 0.0, 0.011]);
    assert!(
        session
            .perform(SessionOp::PreviewFreeMove {
                node: post,
                frame: probe.into(),
            })
            .refusal
            .is_none()
    );
    let open = door(&session);
    assert!(
        open.blocked.is_none(),
        "a probe in flight opens the door: {:?}",
        open.blocked
    );
    assert!(session.perform(open.op).refusal.is_none(), "and it closes");
    assert_eq!(session.display().probing(), None, "the probe is gone");
    assert_eq!(
        viewer::test_support::held_frame(crate::common::asm::frame_of(&session, post)),
        None,
        "and it left no committed placement behind — a cancel is not a commit"
    );
    assert!(
        door(&session).blocked.is_some(),
        "the door is shut again, with the reason the operation gives"
    );
}

/// **The doors reach a user, which is the whole of what this item was
/// filed about**: both operations had zero emitters in the crate, so
/// `perform` held two arms no chrome could reach.
///
/// **The population is reads of `DocSession::cancel_doors` under
/// `crates/viewer/src`, outside the module that declares it**, and that
/// is the rule rather than a search for the operations' own names: the
/// chrome pushes `door.op` and never spells `SessionOp::CancelGesture`,
/// so a name-shaped sweep finds only `perform`'s arms and reports the
/// defect as still open. One read, in the toolbar.
///
/// What it cannot see is whether that read is REACHED — the toolbar
/// draws inside a `ViewerBehavior` method, which borrows the whole
/// application and so is out of a headless drive's reach.
/// This row holds the emitter count against going back to zero, which
/// is the state the item describes; the call site being three lines of
/// a panel drawn on every frame is the rest of it.
#[test]
fn the_cancel_doors_have_a_reader_in_the_chrome() {
    let dir = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR"));
    let app = test_utils::source::code_only(
        &std::fs::read_to_string(dir.join("src/app.rs")).expect("src/app.rs"),
    );
    assert_eq!(
        app.matches("cancel_doors()").count(),
        1,
        "the toolbar's read of the cancel doors"
    );
    let session = test_utils::source::code_only(
        &std::fs::read_to_string(dir.join("src/session.rs")).expect("src/session.rs"),
    );
    assert_eq!(
        session.matches("fn cancel_doors").count(),
        1,
        "declared once, so the read above is a read of this door"
    );
}

/// The free-move table is exactly the replacement doors, on the same
/// sample roster the value table is checked on.
#[test]
fn the_free_move_table_refuses_exactly_the_replacement_doors() {
    let tol = Tol::witness();
    let (_, node) = fixture(tol);
    let dir = common::tempdir("view-free-move-table");
    for op in every_op(node, &dir.join("saved.pncad")) {
        assert_eq!(
            op.permitted_during_free_move(),
            !op.replaces_the_document(),
            "the free-move table's answer for {op:?}"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **No operation dissolves an in-flight free move in silence** — the
/// invariant, over every operation, rather than two rows about the two
/// doors that used to break it.
///
/// A free-move drag can end in exactly three ways and the third is the
/// defect this row closes: the user ends it (`CommitFreeMove`,
/// `CancelFreeMove`); the document stops admitting the instance under
/// it, and the prune says so (`killed_gesture`, on the edit's outcome or
/// on the report its landing leaves); or it vanishes with
/// nothing said. `Open` and `NewDocument` were the third, through
/// `clear_for_new_document`, and a report could not have been the fix
/// — a `Withdrawn` names an instance of the OUTGOING document and the
/// only document left to ask about it is the incoming one
/// (`DisplayState::clear` carries that argument). So they refuse.
///
/// **The refusal is `FreeMoveInFlight` and not `GestureInFlight`.** The
/// two drags are different values with different vocabularies, and
/// *"finish the free-move first"* names a door the user has
/// (`CancelFreeMove`, in the toolbar) where the other sentence names a
/// drag they are not holding.
///
/// `BeginFreeMove` is fenced too and NOT by this table: a second begin
/// under an open drag is refused by `DisplayState::begin_free_move`
/// itself, with the same refusal one layer down. The expectation below
/// says so rather than smoothing it over, because a table row added
/// there would be a second spelling of one answer.
///
/// Where it goes red: delete either `perform` check (the two doors stop
/// refusing AND the drag disappears, failing both halves); return the
/// wrong refusal (the first half); or make a permitted operation clear
/// the display state without reporting (the second half, for whichever
/// operation did it).
#[test]
fn no_operation_dissolves_an_in_flight_free_move_in_silence() {
    let tol = Tol::witness();
    let bench = common::asm::bench("view-free-move-doors", tol);
    let dir = common::tempdir("view-free-move-doors-ops");
    let instance = bench.post_a;
    for op in every_op(instance, &dir.join("saved.pncad")) {
        let mut session = common::asm::open_bench(&bench, tol);
        // In a space of its own, post_a is a space the probe moves.
        common::asm::unpin(&mut session, instance);
        assert!(
            session
                .perform(SessionOp::BeginFreeMove { node: instance })
                .refusal
                .is_none(),
            "the fixture's probe opens"
        );
        assert!(
            session.display().probing().is_some(),
            "and is in flight before {op:?} runs"
        );

        let outcome = session.perform(op.clone());
        let fenced = matches!(
            outcome.refusal,
            Some(Refusal::Display(DisplayFault::FreeMoveInFlight))
        );
        let begins_a_second_probe = matches!(op, SessionOp::BeginFreeMove { .. });
        assert_eq!(
            fenced,
            op.replaces_the_document() || begins_a_second_probe,
            "{op:?} refused {:?} with a probe in flight",
            outcome.refusal
        );
        if op.replaces_the_document() {
            assert!(
                outcome.committed.is_empty(),
                "{op:?} committed while fenced"
            );
            assert!(
                session.display().probing().is_some(),
                "{op:?} was refused, so the drag it refused FOR is still there \
                 — a refusal that dissolved the gesture anyway would be the \
                 defect with a sentence in front of it"
            );
        }

        // The invariant, over the whole roster: the drag is still in
        // flight, or something said where it went — the edit, or its
        // landing, which is where a space is known.
        session.pump();
        let landed = session.take_landed_withdrawals();
        let ends_the_drag = matches!(
            op,
            SessionOp::CommitFreeMove { .. } | SessionOp::CancelFreeMove
        );
        assert!(
            session.display().probing().is_some()
                || ends_the_drag
                || outcome.withdrawn.killed_gesture.is_some()
                || landed.iter().any(|report| report.killed_gesture.is_some()),
            "{op:?} ended the drag under the pointer and said nothing: {outcome:?} {landed:?}"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// The fixture with a SECOND literal-driven extrude and a document
/// variable beside the first: the two shapes a field that is not the
/// one being dragged can have, and the two doors a value gesture opens
/// through.
fn two_fields(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, VarName) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("view-gesture-identity", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, first) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.005),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, second) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.003),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    let param = VarName::from_static("thickness");
    assert!(
        session
            .perform(SessionOp::DeclareVar {
                name: param.clone(),
                value: FreeVar::continuous(Dimension::Length, 0.004),
            })
            .refusal
            .is_none(),
        "the fixture's variable is declared"
    );
    (session, first, second, param)
}

/// One node's committed `Distance`, read the way the panel reads it.
fn committed_distance(
    session: &DocSession,
    node: RecipeNodeId,
) -> Result<SlotValue, viewer::props::SlotFault> {
    viewer::props::slot_rows(session.committed_doc(), node)
        .into_iter()
        .find(|row| row.slot == SlotId::Distance)
        .expect("the extrude's distance row")
        .value
        .map(|reading| reading.one().expect("one value"))
}

/// **A drag that could not open cannot steer the one that did**, at
/// both value-gesture doors.
///
/// The chrome emits a drag as a triple — begin, previews, commit
/// (`widgets::drag_gesture_ops`) — and only the begin is refused while
/// another drag is open (`g1::Slot::begin`'s first rule; the
/// mid-gesture table permits all three). The preview and the commit
/// have to be permitted or a drag could never end, so what keeps the
/// second field's numbers out of the first field's slot is that they
/// NAME their field and the open gesture answers for the name.
///
/// The second field is taken twice, because a value gesture has two
/// doors and they are addressed differently: another node's literal
/// slot, and a document variable.
///
/// Where it goes red: drop the name check in `preview_gesture` and the
/// refused rows turn into previews against the open gesture's slot;
/// drop it in `commit_gesture` and the second field's release commits
/// the first field's edit.
#[test]
fn a_drag_on_another_field_cannot_steer_the_open_one() {
    let tol = Tol::witness();
    let (mut session, first, second, param) = two_fields(tol);
    let var = common::var_of(session.committed_doc(), param.as_str());

    // The drag that is open, moved once so it has a value to land.
    assert!(
        session
            .perform(SessionOp::BeginGesture {
                node: first,
                slot: SlotId::Distance,
            })
            .refusal
            .is_none()
    );
    assert_eq!(
        session
            .perform(SessionOp::PreviewGesture {
                node: first,
                slot: SlotId::Distance,
                value: 0.011,
            })
            .previewed
            .len(),
        1,
        "the open drag previews its own value"
    );

    // The other node's slot: the whole triple, as the widget emits it.
    assert!(
        matches!(
            session
                .perform(SessionOp::BeginGesture {
                    node: second,
                    slot: SlotId::Distance,
                })
                .refusal,
            Some(Refusal::GestureInFlight)
        ),
        "the second field cannot open a drag of its own"
    );
    let previewed = session.perform(SessionOp::PreviewGesture {
        node: second,
        slot: SlotId::Distance,
        value: 0.012,
    });
    assert!(
        matches!(previewed.refusal, Some(Refusal::WrongGesture)),
        "and its preview names a drag that is not in flight: {:?}",
        previewed.refusal
    );
    assert!(previewed.previewed.is_empty(), "so it previews nothing");
    let committed = session.perform(SessionOp::CommitGesture {
        node: second,
        slot: SlotId::Distance,
    });
    assert!(
        matches!(committed.refusal, Some(Refusal::WrongGesture)),
        "and its release lands nothing: {:?}",
        committed.refusal
    );
    assert!(committed.committed.is_empty());

    // The variable door, the same three ops in the other spelling.
    assert!(matches!(
        session
            .perform(SessionOp::BeginVariableGesture { var })
            .refusal,
        Some(Refusal::GestureInFlight)
    ));
    assert!(matches!(
        session
            .perform(SessionOp::PreviewVariableGesture { var, value: 0.012 })
            .refusal,
        Some(Refusal::WrongGesture)
    ));
    assert!(matches!(
        session
            .perform(SessionOp::CommitVariableGesture { var })
            .refusal,
        Some(Refusal::WrongGesture)
    ));

    // A refused commit is not a release: the drag nobody let go of is
    // still open, still on its own slot, and still carrying its own
    // value.
    let landed = session.perform(SessionOp::CommitGesture {
        node: first,
        slot: SlotId::Distance,
    });
    assert!(landed.refusal.is_none());
    assert_eq!(landed.committed.len(), 1, "one edit for the whole drag");
    // A value gesture writes the slot's own variable (Q6): the
    // variable the open drag's slot reads.
    let dragged = session
        .committed_doc()
        .slot(first, SlotId::Distance)
        .expect("the extrude reads its distance");
    assert!(
        matches!(
            landed.committed.first(),
            Some(DocEdit::SetVarValue { var, .. })
                if *var == pncad::document::VarRef::Id(dragged)
        ),
        "and it is the open drag's own slot that moved: {:?}",
        landed.committed.first()
    );
    assert_eq!(
        committed_distance(&session, first),
        Ok(SlotValue::Continuous(0.011)),
        "carrying the value that field was dragged to"
    );
    assert_eq!(
        committed_distance(&session, second),
        Ok(SlotValue::Continuous(0.003)),
        "and the field the user dragged second is where the document left it"
    );
}

/// **The same field dragged again IS the open drag**, which is the
/// difference between naming a gesture by its target and minting a
/// token for it.
///
/// A drag stranded by `strand_the_distance_drag` leaves its field
/// undrawn; when the panel comes back, the natural thing a reader does
/// is drag that field. Its begin is refused — one gesture at a time —
/// and its previews and its release go to the drag that is already
/// open, which is the same slot, against the same base document,
/// because nothing that moves the document is permitted mid-drag. So
/// the field lands the number the user dragged it to and the drag
/// ends.
#[test]
fn the_open_drags_own_field_dragged_again_lands_its_number() {
    let tol = Tol::witness();
    let (mut session, first, _, _) = two_fields(tol);
    assert!(
        session
            .perform(SessionOp::BeginGesture {
                node: first,
                slot: SlotId::Distance,
            })
            .refusal
            .is_none()
    );

    assert!(matches!(
        session
            .perform(SessionOp::BeginGesture {
                node: first,
                slot: SlotId::Distance,
            })
            .refusal,
        Some(Refusal::GestureInFlight)
    ));
    assert!(
        session
            .perform(SessionOp::PreviewGesture {
                node: first,
                slot: SlotId::Distance,
                value: 0.009,
            })
            .refusal
            .is_none(),
        "the second drag's preview names the drag that is open"
    );
    let landed = session.perform(SessionOp::CommitGesture {
        node: first,
        slot: SlotId::Distance,
    });
    assert!(landed.refusal.is_none());
    assert_eq!(landed.committed.len(), 1);
    assert_eq!(
        committed_distance(&session, first),
        Ok(SlotValue::Continuous(0.009)),
    );
    assert!(session.cancel_doors().iter().all(|door| {
        !same_variant(&door.op, &SessionOp::CancelGesture) || door.blocked.is_some()
    }));
}

/// **The free-move quartet's half of the same rule**: a probe
/// operation names the instance it is probing.
///
/// The identity is one node rather than a target, so there is one door
/// rather than two, and the refusal is the display layer's own
/// (`DisplayFault::WrongFreeMove`) because the state it is about is
/// `DisplayState`'s.
///
/// **Reached here through the operation vocabulary and not through the
/// chrome.** The probe's three fields are drawn off the shown document
/// rather than the landed evaluation, so the strand that reaches the
/// value gesture's copy of this defect does not carry over, and no
/// other route to a second probe under an open one has been traced.
/// The rule is owed anyway: `SessionOp` is the
/// crate's API and every driver of it — this suite included — emits
/// these ops directly.
#[test]
fn a_probe_on_another_instance_cannot_steer_the_open_one() {
    let tol = Tol::witness();
    let bench = common::asm::bench("view-free-move-identity", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    let (open, other) = (bench.post_a, bench.post_b);
    // Each post in a space of its own, which the
    // probe moves.
    common::asm::unpin(&mut session, open);
    common::asm::unpin(&mut session, other);

    assert!(
        session
            .perform(SessionOp::BeginFreeMove { node: open })
            .refusal
            .is_none()
    );
    let held = editor_core::test_support::shift([0.0, 0.0, 0.011]);
    assert!(
        session
            .perform(SessionOp::PreviewFreeMove {
                node: open,
                frame: held.into(),
            })
            .refusal
            .is_none()
    );

    assert!(
        matches!(
            session
                .perform(SessionOp::BeginFreeMove { node: other })
                .refusal,
            Some(Refusal::Display(DisplayFault::FreeMoveInFlight))
        ),
        "the second instance cannot open a probe of its own"
    );
    assert!(
        matches!(
            session
                .perform(SessionOp::PreviewFreeMove {
                    node: other,
                    frame: editor_core::test_support::shift([0.02, 0.0, 0.0]).into(),
                })
                .refusal,
            Some(Refusal::Display(DisplayFault::WrongFreeMove))
        ),
        "and its preview names a probe that is not in flight"
    );
    assert_eq!(
        viewer::test_support::held_frame(
            session.display_view().moved.get(
                &session
                    .committed_doc()
                    .node_space(open)
                    .expect("placed")
                    .into()
            )
        ),
        viewer::test_support::held_frame(Some(&held)),
        "so the open probe still shows its own frame"
    );
    assert!(matches!(
        session
            .perform(SessionOp::CommitFreeMove { node: other })
            .refusal,
        Some(Refusal::Display(DisplayFault::WrongFreeMove))
    ));
    assert_eq!(
        session.display().probing(),
        Some(open),
        "a refused commit leaves the probe it does not name in flight"
    );
    assert_eq!(
        viewer::test_support::held_frame(crate::common::asm::frame_of(&session, other)),
        None,
        "and nothing landed on the instance that was dragged"
    );
}

/// **The open probe's own instance, driven again, lands its frame** —
/// the probe's half of
/// `the_open_drags_own_field_dragged_again_lands_its_number`, and the
/// reason a probe is named by the instance it is on rather than by a
/// token its begin mints.
///
/// The probe has the stranded-field state the value drag has, reached
/// by a different door: `SessionOp::Select` is permitted mid-probe
/// (`permitted_during_free_move`) and `pane::properties`' `instance_ui`
/// draws the probe row for `selection().node()` alone, so a selection
/// change under an open probe takes the field away with the drag still
/// live. It is the hole
/// `free-move-in-flight-refusal-has-no-reachable-producer` named and
/// left open, and the hand that reaches it is the one that row closed
/// on: every `Select` producer in the chrome is a `clicked()`, and
/// egui answers `clicked()` for a focused widget's Space/Enter and for
/// an AccessKit `Action::Click` with no pointer anywhere.
///
/// The reader's recovery is to select the instance again and drag a
/// box, which is a whole begin/preview/commit batch on a probe that is
/// already open. Its begin is refused — one probe at a time — and its
/// preview and its commit name the instance the open probe is on, so
/// they land the frame the user dragged it to and the probe ends. A
/// token minted per begin would refuse them and strand the reader a
/// second time; an instance accepts them, which is what *one probe per
/// instance, driven by whoever names it* buys.
///
/// Where it goes red: make `begin_free_move` permit a second begin and
/// the recovery opens a fresh probe over the held frame instead of
/// continuing it; make `preview_free_move` or `commit_free_move` refuse
/// a name that matches the open probe and the reader can no longer end
/// the drag from the panel at all.
#[test]
fn the_open_probes_own_instance_driven_again_lands_its_frame() {
    let tol = Tol::witness();
    let bench = common::asm::bench("view-probe-driven-again", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    let (probed, other) = (bench.post_a, bench.post_b);
    // Each post in a space of its own, which the
    // probe moves.
    common::asm::unpin(&mut session, probed);
    common::asm::unpin(&mut session, other);

    assert!(
        session
            .perform(SessionOp::BeginFreeMove { node: probed })
            .refusal
            .is_none()
    );
    let held = editor_core::test_support::shift([0.0, 0.0, 0.011]);
    assert!(
        session
            .perform(SessionOp::PreviewFreeMove {
                node: probed,
                frame: held.into(),
            })
            .refusal
            .is_none()
    );

    // The strand: the selection moves off the probed instance, so the
    // panel stops drawing the row the probe is being driven from.
    assert!(
        session
            .perform(SessionOp::Select(Selection::Node(other)))
            .refusal
            .is_none(),
        "a selection change is permitted under a probe"
    );
    assert_eq!(
        session.display().probing(),
        Some(probed),
        "and it leaves the probe live with its field no longer drawn"
    );
    assert_eq!(
        viewer::test_support::held_frame(
            session.display_view().moved.get(
                &session
                    .committed_doc()
                    .node_space(probed)
                    .expect("placed")
                    .into()
            )
        ),
        viewer::test_support::held_frame(Some(&held)),
        "still showing the frame it was dragged to"
    );

    // The recovery: select it again and drive the row a second time.
    assert!(
        session
            .perform(SessionOp::Select(Selection::Node(probed)))
            .refusal
            .is_none()
    );
    assert!(
        matches!(
            session
                .perform(SessionOp::BeginFreeMove { node: probed })
                .refusal,
            Some(Refusal::Display(DisplayFault::FreeMoveInFlight))
        ),
        "the second batch's begin is refused — one probe at a time"
    );
    let again = editor_core::test_support::shift([0.0, 0.0, 0.017]);
    assert!(
        session
            .perform(SessionOp::PreviewFreeMove {
                node: probed,
                frame: again.into(),
            })
            .refusal
            .is_none(),
        "and its preview names the probe that is open"
    );
    let landed = session.perform(SessionOp::CommitFreeMove { node: probed });
    assert!(landed.refusal.is_none());
    assert!(
        landed.committed.is_empty(),
        "a probe reaches no document edit"
    );
    assert_eq!(
        viewer::test_support::held_frame(crate::common::asm::frame_of(&session, probed)),
        viewer::test_support::held_frame(Some(&again)),
        "the instance keeps the frame the second drive left it at"
    );
    assert_eq!(
        session.display().probing(),
        None,
        "and the probe the first drive opened is the one that ended"
    );
    assert_eq!(
        viewer::test_support::held_frame(crate::common::asm::frame_of(&session, other)),
        None,
        "nothing landed on the instance the selection passed through"
    );
}

/// **The route the two halves meet on**: the drag that stranded
/// itself, and the field a reader drags when the panel comes back.
///
/// `strand_the_distance_drag` leaves a drag open with no pointer
/// behind it and its own field undrawn. Every document move then
/// refuses with *a drag is still open*, naming the toolbar's cancel
/// door, which the panel does not offer — so the reader's other move
/// is to drag something else. That drag's begin is refused and its
/// preview and its release are refused with it, which is the whole of
/// what this row adds to the two above: the state they assert the rule
/// in is a state the chrome can actually be in.
#[test]
fn the_field_dragged_after_a_strand_does_not_land_in_the_stranded_slot() {
    let tol = Tol::witness();
    let (mut session, extrude) = fixture(tol);
    let param = VarName::from_static("thickness");
    assert!(
        session
            .perform(SessionOp::DeclareVar {
                name: param.clone(),
                value: FreeVar::continuous(Dimension::Length, 0.004),
            })
            .refusal
            .is_none()
    );
    let var = common::var_of(session.committed_doc(), param.as_str());
    strand_the_distance_drag(&mut session, extrude);

    // The variable row is drawn whatever the selection's standing is
    // — it is the document's, not the selected node's — so it is a
    // field the reader can still reach.
    assert!(
        viewer::props::variable_rows(session.doc())
            .iter()
            .any(|row| row.var == var),
        "the variable the reader drags next is on the panel"
    );
    assert!(matches!(
        session
            .perform(SessionOp::BeginVariableGesture { var })
            .refusal,
        Some(Refusal::GestureInFlight)
    ));
    assert!(matches!(
        session
            .perform(SessionOp::PreviewVariableGesture { var, value: 0.012 })
            .refusal,
        Some(Refusal::WrongGesture)
    ));
    assert!(matches!(
        session
            .perform(SessionOp::CommitVariableGesture { var })
            .refusal,
        Some(Refusal::WrongGesture)
    ));
    assert_eq!(
        committed_distance(&session, extrude),
        Ok(SlotValue::Continuous(0.005)),
        "the stranded drag's slot is where the document left it"
    );
    assert_eq!(
        session.history().len(),
        2,
        "and the variable's declaration is the only edit in the history"
    );
}

/// Which of a gesture's two subjects a step names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Subject {
    /// The subject the script opens its gesture on.
    Open,
    /// A second subject of the same kind, which never opens one.
    Other,
}

/// One move in the shared script.
#[derive(Debug, Clone, Copy)]
enum Step {
    Begin(Subject),
    /// Preview `µm` into the gesture `Subject` names.
    Preview(Subject, i64),
    Commit(Subject),
    Cancel,
}

/// What a machine says back: the step's refusal read in neither
/// gesture's words, and what stands committed for [`Subject::Open`].
#[derive(Debug, PartialEq, Eq)]
enum Answer {
    /// Nothing refused; the payload is what is committed, in
    /// micrometres, or `None` when the machine holds nothing for that
    /// subject.
    Ok(Option<i64>),
    /// `Refusal::NoGesture` / `DisplayFault::NoFreeMove`.
    Nothing,
    /// `Refusal::GestureInFlight` / `DisplayFault::FreeMoveInFlight`.
    InFlight,
    /// `Refusal::WrongGesture` / `DisplayFault::WrongFreeMove`.
    Wrong,
}

/// **One script, two vocabularies**: the three rules
/// `viewer::g1::Slot` holds, asserted against both gestures.
///
/// The value drag and the free-move probe were two hand-written copies
/// of one state machine; they are now one machine with the words
/// handed in, so the rules are asserted ONCE and driven twice rather
/// than written out per gesture. [`Step`] is the script and [`Answer`]
/// is what a machine says back — the three shared refusals as one
/// vocabulary-free reading, plus what the machine has committed for
/// the subject, in micrometres.
///
/// **All three rules are `g1::Slot`'s for both halves**, so a mutation
/// in that module reds both together, which is the property the shared
/// machine buys. Rule 1 used to be the exception: it was answered for
/// the probe by `g1::Slot::begin` and for the drag by
/// `SessionOp::permitted_during_value_gesture` one layer up, which
/// refused `BeginGesture` before the door ran, so the drag's `InFlight`
/// step witnessed the table rather than the slot. The two begin rows
/// are `true` now and the step reaches the door.
///
/// Where it goes red: drop the name check in `g1::Slot::preview` or in
/// `commit` and the `Wrong` steps stop refusing, in both halves; drop
/// the `value.map` from `commit` and a gesture that never previewed
/// lands something, in both halves; make `preview` compose instead of
/// replacing and the last step lands the wrong number.
///
/// The script, run once per gesture. `base` is what the machine holds
/// for [`Subject::Open`] before anything is dragged.
fn the_three_shared_rules(gesture: &str, base: Option<i64>, drive: &mut dyn FnMut(Step) -> Answer) {
    use Step::{Begin, Cancel, Commit, Preview};
    use Subject::{Open, Other};

    // Rules 2 and 3 refuse with nothing in flight.
    assert_eq!(drive(Preview(Open, 1000)), Answer::Nothing, "{gesture}");
    assert_eq!(drive(Commit(Open)), Answer::Nothing, "{gesture}");
    assert_eq!(drive(Cancel), Answer::Nothing, "{gesture}");

    // Rule 1: one gesture at a time.
    assert_eq!(drive(Begin(Open)), Answer::Ok(base), "{gesture}");
    assert_eq!(drive(Begin(Other)), Answer::InFlight, "{gesture}");

    // Rules 2 and 3 answer for the gesture in flight and no other, and
    // a refused one leaves it open.
    assert_eq!(drive(Preview(Other, 9000)), Answer::Wrong, "{gesture}");
    assert_eq!(drive(Commit(Other)), Answer::Wrong, "{gesture}");

    // Rule 3's no-move half: a gesture that never previewed lands
    // nothing, and ends.
    assert_eq!(drive(Commit(Open)), Answer::Ok(base), "{gesture}");
    assert_eq!(drive(Commit(Open)), Answer::Nothing, "{gesture}");

    // Rule 2's replacement half: the commit lands the LAST preview,
    // never a composition of them.
    assert_eq!(drive(Begin(Open)), Answer::Ok(base), "{gesture}");
    assert_eq!(drive(Preview(Open, 1000)), Answer::Ok(base), "{gesture}");
    assert_eq!(drive(Preview(Open, 2000)), Answer::Ok(base), "{gesture}");
    assert_eq!(drive(Commit(Open)), Answer::Ok(Some(2000)), "{gesture}");

    // And an abandoned gesture lands nothing at all.
    assert_eq!(drive(Begin(Open)), Answer::Ok(Some(2000)), "{gesture}");
    assert_eq!(
        drive(Preview(Open, 3000)),
        Answer::Ok(Some(2000)),
        "{gesture}"
    );
    assert_eq!(drive(Cancel), Answer::Ok(Some(2000)), "{gesture}");
}

/// Micrometres from a canonical (metre) length.
fn micrometres(metres: f64) -> i64 {
    (metres * 1.0e6).round() as i64
}

/// The three shared refusals, read out of whichever vocabulary
/// answered. Any other refusal fails the row rather than being folded
/// into one of the three.
fn shared_word(refusal: Option<Refusal>, gesture: &str) -> Option<Answer> {
    match refusal {
        None => None,
        Some(Refusal::NoGesture | Refusal::Display(DisplayFault::NoFreeMove)) => {
            Some(Answer::Nothing)
        }
        Some(Refusal::GestureInFlight | Refusal::Display(DisplayFault::FreeMoveInFlight)) => {
            Some(Answer::InFlight)
        }
        Some(Refusal::WrongGesture | Refusal::Display(DisplayFault::WrongFreeMove)) => {
            Some(Answer::Wrong)
        }
        Some(other) => panic!("{gesture}: {other:?} is not one of the three shared refusals"),
    }
}

#[test]
fn the_value_drag_answers_the_three_shared_rules() {
    let tol = Tol::witness();
    let (mut session, open, other, _param) = two_fields(tol);
    let base = micrometres(0.005);
    let slot_of = |subject: Subject| match subject {
        Subject::Open => open,
        Subject::Other => other,
    };
    the_three_shared_rules("the value drag", Some(base), &mut |step| {
        let op = match step {
            Step::Begin(subject) => SessionOp::BeginGesture {
                node: slot_of(subject),
                slot: SlotId::Distance,
            },
            Step::Preview(subject, um) => SessionOp::PreviewGesture {
                node: slot_of(subject),
                slot: SlotId::Distance,
                value: um as f64 * 1.0e-6,
            },
            Step::Commit(subject) => SessionOp::CommitGesture {
                node: slot_of(subject),
                slot: SlotId::Distance,
            },
            Step::Cancel => SessionOp::CancelGesture,
        };
        let refusal = session.perform(op).refusal;
        shared_word(refusal, "the value drag").unwrap_or_else(|| {
            let SlotValue::Continuous(metres) =
                committed_distance(&session, open).expect("the open field's slot reads back")
            else {
                panic!("a distance is continuous");
            };
            Answer::Ok(Some(micrometres(metres)))
        })
    });
}

#[test]
fn the_free_move_probe_answers_the_three_shared_rules() {
    let tol = Tol::witness();
    let bench = common::asm::bench("view-g1-shared-rules", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    let (open, other) = (bench.post_a, bench.post_b);
    // Each post in a space of its own, which the
    // probe moves.
    common::asm::unpin(&mut session, open);
    common::asm::unpin(&mut session, other);
    let instance_of = |subject: Subject| match subject {
        Subject::Open => open,
        Subject::Other => other,
    };
    the_three_shared_rules("the free-move probe", None, &mut |step| {
        let op = match step {
            Step::Begin(subject) => SessionOp::BeginFreeMove {
                node: instance_of(subject),
            },
            Step::Preview(subject, um) => SessionOp::PreviewFreeMove {
                node: instance_of(subject),
                frame: editor_core::test_support::shift([0.0, 0.0, um as f64 * 1.0e-6]).into(),
            },
            Step::Commit(subject) => SessionOp::CommitFreeMove {
                node: instance_of(subject),
            },
            Step::Cancel => SessionOp::CancelFreeMove,
        };
        let refusal = session.perform(op).refusal;
        shared_word(refusal, "the free-move probe").unwrap_or_else(|| {
            Answer::Ok(
                crate::common::asm::frame_of(&session, open)
                    .map(|frame| micrometres(frame.origin().to_array()[2])),
            )
        })
    });
}
