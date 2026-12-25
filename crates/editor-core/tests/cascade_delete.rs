//! **The delete door's companion query**: which nodes a delete must
//! take with it, and in what order.
//!
//! `DocEdit::DeleteNode` refuses to dangle a live reference, which in
//! a chain-shaped recipe means it can delete exactly one node. The
//! sequence [`cascade_delete_order`] hands back is the whole dependent
//! cone in an order the door accepts, so a caller can delete a feature
//! from the middle of a model without the primitive ever softening.
//!
//! What it does NOT do is reconnect the target's consumers to its
//! input — splice, open as issue #1324. These rows pin that: a node
//! whose only tie to the target is that it FED the target survives.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::len;
use editor_core::Formula;
use editor_core::{
    Doc, DocEdit, EditError, Node, RecipeNodeId, SpokenNode, apply, cascade_delete_order,
};
use geom_core::Tol;

/// The opaque profile payload: this suite never looks inside `P`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct FakeProfile(&'static str);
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

fn insert(doc: &TDoc, node: Node<FakeProfile, Formula>) -> (TDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &TEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap();
    let id = applied.record.minted.unwrap();
    (applied.doc, id)
}

fn extrude(doc: &TDoc, profile: RecipeNodeId) -> (TDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
            slide: editor_core::straight(),
        },
    )
}

/// profile → extrude → two independent fillets over the same extrude:
/// a fork, so the closure has to gather more than a path.
fn fork() -> (TDoc, [RecipeNodeId; 4]) {
    let doc = TDoc::empty_derived("cascade_delete", Tol::witness());
    let (doc, profile) = insert(&doc, Node::Profile(FakeProfile("square")));
    let (doc, body) = extrude(&doc, profile);
    // One edge-shaped name: an edge set holds at least one, and the
    // fork's shape is all these rows read.
    let fillet = |target| Node::Fillet {
        radius: len(0.001),
        selection: editor_core::Operand::select(
            target,
            vec![editor_core::StableName {
                kind: editor_core::EntityKind::Edge,
                node: target,
                path: Vec::new(),
            }],
        ),
    };
    let (doc, left) = insert(&doc, fillet(body));
    let (doc, right) = insert(&doc, fillet(body));
    (doc, [profile, body, left, right])
}

#[test]
fn the_order_is_consumers_first_and_the_target_last() {
    let (doc, [profile, body, left, right]) = fork();
    assert_eq!(
        cascade_delete_order(&doc, profile),
        vec![right, left, body, profile],
        "reverse document order, which is a topological order of the cone"
    );
}

/// The point of the order: every edit in it is accepted by the
/// unchanged primitive, one at a time.
#[test]
fn every_step_of_the_order_is_accepted_by_the_delete_door() {
    let (mut doc, [profile, ..]) = fork();
    let order = cascade_delete_order(&doc, profile);
    assert_eq!(order.len(), 4);
    for id in order {
        doc = apply(&doc, &TEdit::DeleteNode { id }, Tol::witness())
            .expect("the cone's order never dangles a reference")
            .doc;
    }
    assert!(doc.ids().is_empty(), "the whole cone is gone");
}

/// Deleting the fork's tip takes the tip and nothing else — the
/// sibling branch and the shared body are not downstream of it.
#[test]
fn a_leaf_is_its_own_whole_cascade() {
    let (doc, [_, _, left, _]) = fork();
    assert_eq!(cascade_delete_order(&doc, left), vec![left]);
}

/// A node's INPUTS are not in its cascade. That is the gap splice
/// (#1324) would close: deleting the body leaves the profile behind
/// rather than rejoining it to the body's consumers.
#[test]
fn inputs_of_the_target_survive_it() {
    let (doc, [profile, body, left, right]) = fork();
    let order = cascade_delete_order(&doc, body);
    assert_eq!(order, vec![right, left, body]);
    assert!(!order.contains(&profile));
}

/// An id the document does not hold has no cascade; the typed refusal
/// is the door's to give, not this query's.
#[test]
fn an_absent_node_has_an_empty_cascade() {
    let (doc, _) = fork();
    let absent = RecipeNodeId::new(0, 9_999);
    assert!(cascade_delete_order(&doc, absent).is_empty());
    assert_eq!(
        apply(&doc, &TEdit::DeleteNode { id: absent }, Tol::witness()).unwrap_err(),
        EditError::UnknownNode {
            id: SpokenNode::absent(absent)
        }
    );
}

/// **Deleting a read node is accepted, and says what it stranded**
/// (D10): the extrude still reads the deleted profile's output, typed
/// and unresolved, and the delete reports that read by its node and
/// operand; nothing is re-pointed. The cascade above is the
/// convenience that takes the readers too.
#[test]
fn deleting_a_read_node_strands_its_reader_and_reports_it() {
    let (doc, [profile, body, ..]) = fork();
    let read = doc.output(profile, 0).expect("the profile's output");
    let applied = apply(&doc, &TEdit::DeleteNode { id: profile }, Tol::witness())
        .expect("a read node deletes");
    assert_eq!(
        applied.maintenance,
        vec![editor_core::Maintenance::StrandedRead {
            node: doc.spoken(body),
            slot: editor_core::OperandSlot::Profile,
            var: doc.spoken_var(read),
        }],
        "the one reader of the profile's output is reported, by its operand"
    );
    assert_eq!(
        applied.doc.node(body).map(|n| n.operand_rows()),
        Some(vec![(editor_core::OperandSlot::Profile, read)]),
        "the extrude keeps the read it had, unresolved"
    );
    assert_eq!(applied.doc.operation_of(read), None);
    let sentence = applied.maintenance[0].to_string();
    assert!(
        sentence.contains(&format!(
            "{}'s profile reads",
            editor_core::test_support::node_text(&doc.spoken(body))
        )),
        "the reader and its operand are stated: {sentence}"
    );
}
