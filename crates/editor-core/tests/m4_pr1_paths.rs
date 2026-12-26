//! ExprPath stability, RecipeNodeId permanence, and graph-validation
//! refusals (spec D5 + D8) — the contracts the naming layer (N1)
//! leans on.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{len, scl};
use editor_core::{
    Dimension, Doc, DocEdit, EditError, ExprPath, Formula, Node, RecipeNodeId, SlotId,
};
use geom_core::Tol;

/// The opaque profile payload for tests: this crate never looks
/// inside `P` (spec D1/D3 — PR 2 instantiates the real profile type).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct FakeProfile(&'static str);
// The v4 payload trait: fake payloads take the slot-free, check-free
// defaults (LIB-SWITCH §4c — exactly the retired opaque behavior).
impl editor_core::program::SlotPayload<editor_core::VarId> for FakeProfile {}
impl editor_core::program::SlotPayload<editor_core::Formula> for FakeProfile {}
impl editor_core::program::ProfilePayload for FakeProfile {
    type Authored = Self;
    fn lower<E>(
        authored: &Self,
        _: &mut dyn FnMut(&editor_core::Formula) -> Result<editor_core::VarId, E>,
        _: &mut dyn FnMut(
            editor_core::OperandSlot,
            &editor_core::Operand,
        ) -> Result<editor_core::VarId, E>,
    ) -> Result<Self, E> {
        Ok(authored.clone())
    }
    fn authored_with(
        &self,
        _: &mut dyn FnMut(editor_core::VarId, editor_core::Dimension) -> editor_core::Formula,
        _: &mut dyn FnMut(editor_core::VarId) -> editor_core::Operand,
    ) -> Self {
        self.clone()
    }
    fn partition(
        &self,
    ) -> Result<editor_core::program::ProfilePartition, editor_core::ProgramRefusal> {
        Ok(editor_core::program::ProfilePartition::default())
    }
}

type TDoc = Doc<FakeProfile>;
type TEdit = DocEdit<FakeProfile>;

/// profile + extrude(distance = a + b), returning (doc, profile id,
/// extrude id).
fn profile_and_extrude() -> (TDoc, RecipeNodeId, RecipeNodeId) {
    let doc = TDoc::empty_derived("m4_pr1_paths", Tol::witness());
    let a = doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Profile(FakeProfile("square"))),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let profile = a.record.minted.unwrap();
    let distance = Formula::add(len(0.010), len(0.005)).unwrap();
    let b = a
        .doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: profile.into(),
                    distance,
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    (b.doc, profile, b.record.minted.unwrap())
}

#[test]
fn expr_path_survives_edits_to_other_expressions() {
    let (doc, profile, extrude) = profile_and_extrude();
    // Address the second addend of the extrude distance.
    let path = ExprPath {
        node: extrude,
        slot: SlotId::Distance,
        path: vec![1],
    };
    let before = doc.expr_at(&path).unwrap().clone();

    // Insert an unrelated extrude and edit ITS expression: the
    // ExprPath's referent is untouched (spec D5).
    let c = doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: profile.into(),
                    distance: len(0.001),
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let other = c.record.minted.unwrap();
    let d = c
        .doc
        .apply(
            &TEdit::SetParam {
                node: other,
                slot: SlotId::Distance,
                value: len(0.042).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    assert_eq!(d.doc.expr_at(&path).unwrap(), before);
}

#[test]
fn expr_path_survives_edits_to_unrelated_subtrees() {
    let (doc, _profile, extrude) = profile_and_extrude();
    let second = ExprPath {
        node: extrude,
        slot: SlotId::Distance,
        path: vec![1],
    };
    let before = doc.expr_at(&second).unwrap().clone();

    // Replace the FIRST addend (sibling subtree) via SetExpression:
    // the second addend's referent is intact (spec D5).
    let first = ExprPath {
        node: extrude,
        slot: SlotId::Distance,
        path: vec![0],
    };
    let e = doc
        .apply(
            &TEdit::SetExpression {
                path: first.clone(),
                expr: len(0.020),
            },
            Tol::witness(),
        )
        .unwrap();
    assert_eq!(e.doc.expr_at(&second).unwrap(), before);
    assert_eq!(e.doc.expr_at(&first).unwrap(), len(0.020));
    // The whole-slot expression still type-checks as Length.
    assert_eq!(
        e.doc
            .expr_at(&ExprPath {
                node: extrude,
                slot: SlotId::Distance,
                path: vec![]
            })
            .unwrap()
            .dim(),
        Dimension::Length
    );
}

#[test]
fn recipe_node_ids_are_never_reused() {
    // Delete then insert: the freed id must NOT come back (spec D3 —
    // N1's substrate contract).
    let doc = TDoc::empty_derived("m4_pr1_paths", Tol::witness());
    let a = doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Profile(FakeProfile("p0"))),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let first = a.record.minted.unwrap();
    let b = a
        .doc
        .apply(&TEdit::DeleteNode { id: first }, Tol::witness())
        .unwrap();
    let c = b
        .doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Profile(FakeProfile("p1"))),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let second = c.record.minted.unwrap();
    assert_ne!(first, second);
    assert!(second.0 > first.0, "ids are monotone");
    assert!(c.doc.node(first).is_none());
}

#[test]
fn dangling_ref_rejected() {
    let doc = TDoc::empty_derived("m4_pr1_paths", Tol::witness());
    let ghost = RecipeNodeId::new(0, 99);
    let err = doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: ghost.into(),
                    distance: len(0.01),
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert_eq!(
        err,
        EditError::UnresolvedInput {
            input: editor_core::SpokenNode::absent(ghost)
        }
    );
}

#[test]
fn self_reference_cannot_forge_the_next_id() {
    // Guessing the about-to-mint id is still an unresolved ref: refs
    // must resolve among EXISTING nodes, so insertion cannot cycle.
    let doc = TDoc::empty_derived("m4_pr1_paths", Tol::witness());
    // No node holds it: ordinal 1 is the next draw, under a digest the
    // mint does not produce (ordinal 0 is the world's).
    let guessed = RecipeNodeId::new(1, 0);
    let err = doc
        .apply(
            &TEdit::InsertNode {
                node: Box::new(Node::Extrude {
                    profile: guessed.into(),
                    distance: len(0.01),
                    slide: editor_core::straight(),
                }),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert_eq!(
        err,
        EditError::UnresolvedInput {
            input: editor_core::SpokenNode::absent(guessed)
        }
    );
}

/// A delete of a read node is accepted (D10): the reader keeps its
/// read, unresolved, and the delete reports it.
#[test]
fn delete_of_referenced_node_strands_its_reader() {
    let (doc, profile, extrude) = profile_and_extrude();
    let read = doc.output(profile, 0).expect("the profile's output");
    let applied = doc
        .apply(&TEdit::DeleteNode { id: profile }, Tol::witness())
        .expect("a read node deletes");
    assert_eq!(
        applied.maintenance,
        vec![editor_core::Maintenance::StrandedRead {
            node: doc.spoken(extrude),
            slot: editor_core::OperandSlot::Profile,
            var: doc.spoken_var(read),
        }]
    );
}

#[test]
fn structural_and_continuous_edit_arms_are_disjoint() {
    let (doc, _profile, extrude) = profile_and_extrude();
    // SetStructuralParam on a continuous slot: typed refusal.
    let err = doc
        .apply(
            &TEdit::SetStructuralParam {
                node: extrude,
                slot: SlotId::Distance,
                expr: len(0.01),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert_eq!(
        err,
        EditError::NotStructuralSlot {
            slot: SlotId::Distance,
            read: profile::ReadAs::Loops
        }
    );
    // Slot dimension is enforced on SetParam.
    let err = doc
        .apply(
            &TEdit::SetParam {
                node: extrude,
                slot: SlotId::Distance,
                value: scl(1.0).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert_eq!(
        err,
        EditError::SlotDimensionMismatch {
            slot: SlotId::Distance,
            expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
            found: Dimension::Scalar,
            read: profile::ReadAs::Loops
        }
    );
}

#[test]
fn set_expression_path_off_tree_rejected() {
    let (doc, _profile, extrude) = profile_and_extrude();
    let bad = ExprPath {
        node: extrude,
        slot: SlotId::Distance,
        path: vec![7],
    };
    let err = doc
        .apply(
            &TEdit::SetExpression {
                path: bad.clone(),
                expr: len(0.01),
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert_eq!(
        err,
        EditError::PathOffTree {
            node: doc.spoken(extrude),
            slot: bad.slot,
            path: bad.path
        }
    );
}

/// **The last position a `usize` holds is said, not wrapped**: a
/// structural edit aimed at member `usize::MAX` is refused, and the
/// refusal names member `usize::MAX + 1`. Broken by a label that adds
/// one in the position's own width, which overflows there (a panic in
/// a debug build, "member 0" in release).
#[test]
fn a_refusal_at_the_last_position_says_it() {
    let (doc, _profile, extrude) = profile_and_extrude();
    let slot = SlotId::Operand(editor_core::OperandSlot::Member(usize::MAX));
    let err = doc
        .apply(
            &TEdit::SetStructuralParam {
                node: extrude,
                slot,
                expr: editor_core::Formula::count(1),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert_eq!(
        err,
        EditError::NotStructuralSlot {
            slot,
            read: profile::ReadAs::Loops
        }
    );
    let last = u128::try_from(usize::MAX).unwrap() + 1;
    let said = err.to_string();
    assert!(said.contains(&format!("member {last}")), "{said}");
}
