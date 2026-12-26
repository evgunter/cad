//! **A value claim's bound is a slot, at the dimension of the value it
//! bounds** (`SlotId::Bound`): the slot-write door rewrites it at every
//! dimension a value may have, holds it to the value's (E10), and
//! writes a lone `0` at it (VR6).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AssertionRelation, Claim, Dimension, Doc, DocEdit, DocumentId, EditError, Formula, FreeVar,
    Node, Operand, ProfileDoc, RecipeNodeId, SlotDimension, SlotId, SlotValue, VarDecl, VarId,
    VarName, apply, load, save,
};
use geom_core::Tol;

use crate::fixture::insert;

/// `value` declared free at `dim`, and an assertion that it is at least
/// a bound of the same dimension.
fn asserted(dim: Dimension) -> (ProfileDoc, RecipeNodeId) {
    let name = VarName::from_static("value");
    let free = if dim == Dimension::Count {
        FreeVar::Count { value: 4 }
    } else {
        FreeVar::continuous(dim, 4.0)
    };
    let doc = declared(
        &Doc::empty(DocumentId::derive("value-bound-slot"), Tol::witness()),
        "value",
        free,
    );
    insert(
        doc,
        Node::Assertion(Claim::Value {
            value: Formula::named(name, dim),
            bound: number(1, dim),
            relation: AssertionRelation::AtLeast,
        }),
    )
}

fn declared(doc: &ProfileDoc, name: &'static str, free: FreeVar) -> ProfileDoc {
    apply(
        doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(free),
        },
        Tol::witness(),
    )
    .expect("a fresh name declares")
    .doc
}

/// `n` written at `dim`.
fn number(n: i32, dim: Dimension) -> Formula {
    if dim == Dimension::Count {
        Formula::count(n.into())
    } else {
        Formula::literal(n.into(), dim).expect("finite")
    }
}

fn bounded(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    value: impl Into<SlotValue>,
) -> Result<ProfileDoc, EditError> {
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Bound,
        value: value.into(),
        fresh: Vec::new(),
    };
    apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

/// The bound as written, and the variable it reads.
fn bound(doc: &ProfileDoc, node: RecipeNodeId) -> (Formula, VarId) {
    let read = doc.slot(node, SlotId::Bound).expect("the bound is a slot");
    let written = doc
        .slot_expansion(node, SlotId::Bound)
        .expect("the bound is written");
    (written, read)
}

/// Red if the door refuses a bound at any dimension, or writes another
/// number than 3, or the file loses it.
#[test]
fn a_bound_is_rewritten_at_each_dimension_a_value_has() {
    for dim in Dimension::ALL {
        let (doc, node) = asserted(dim);
        assert_eq!(
            doc.slot_dimension(node, SlotId::Bound),
            SlotDimension::Is(dim)
        );
        let doc = bounded(&doc, node, number(3, dim))
            .unwrap_or_else(|e| panic!("a {dim} bound is rewritten: {e:?}"));
        assert_eq!(bound(&doc, node).0, number(3, dim), "at {dim}");
        let text = save(&doc, Tol::witness()).expect("saves");
        let loaded = load(&text, Tol::witness()).expect("loads");
        assert!(loaded.bit_eq(&doc), "the {dim} bound round-trips");
    }
}

/// Red if a named variable written there is not the one the bound
/// reads, by either spelling of the read.
#[test]
fn a_bound_reads_the_variable_written_there() {
    let (doc, node) = asserted(Dimension::Angle);
    let doc = declared(&doc, "limit", FreeVar::continuous(Dimension::Angle, 2.0));
    let limit = doc.var_named("limit").expect("declared");
    let named = Formula::named(VarName::from_static("limit"), Dimension::Angle);
    let by_name = bounded(&doc, node, named).expect("a formula reads it");
    let by_read =
        bounded(&doc, node, SlotValue::Read(Operand::Var(limit))).expect("a read reads it");
    assert_eq!(bound(&by_name, node).1, limit);
    assert_eq!(bound(&by_read, node).1, limit);
}

/// Red if a lone `0` is refused, or stands at another dimension than
/// the value's: `number(0, Angle)` is the constant at an angle.
#[test]
fn a_lone_zero_stands_at_the_values_dimension() {
    let (doc, node) = asserted(Dimension::Angle);
    let doc = bounded(&doc, node, Formula::zero(Dimension::Scalar)).expect("a lone 0");
    let (written, _) = bound(&doc, node);
    assert!(written.is_zero());
    assert_eq!(written.dim(), Dimension::Angle);
}

/// Red if the edit admits radians compared with metres, or refuses it
/// in other words than the insert does.
#[test]
fn a_bound_of_another_dimension_refuses_as_the_insert_does() {
    let (doc, node) = asserted(Dimension::Length);
    let refused = bounded(&doc, node, number(1, Dimension::Angle));
    assert!(
        matches!(
            refused,
            Err(EditError::AssertionDimension {
                measured: Dimension::Length,
                bound: Dimension::Angle,
                ..
            })
        ),
        "{refused:?}"
    );
    // A variable of another kind, written as a read.
    let doc = declared(&doc, "tilt", FreeVar::continuous(Dimension::Angle, 2.0));
    let tilt = doc.var_named("tilt").expect("declared");
    let refused = bounded(&doc, node, SlotValue::Read(Operand::Var(tilt)));
    assert!(
        matches!(
            refused,
            Err(EditError::AssertionDimension {
                measured: Dimension::Length,
                bound: Dimension::Angle,
                ..
            })
        ),
        "a read is refused as a formula is: {refused:?}"
    );
}

/// Red if a claim about a count takes the structural door: a bound
/// shapes nothing, whatever it counts.
#[test]
fn a_counts_bound_is_not_structural() {
    let (doc, node) = asserted(Dimension::Count);
    let edit = DocEdit::SetStructuralParam {
        node,
        slot: SlotId::Bound,
        expr: Formula::count(2),
        fresh: Vec::new(),
    };
    let refused = apply(&doc, &edit, Tol::witness()).map(|applied| applied.doc);
    assert!(
        matches!(
            refused,
            Err(EditError::NotStructuralSlot {
                slot: SlotId::Bound,
                read: profile::ReadAs::Loops
            })
        ),
        "{refused:?}"
    );
}

/// Red if an assertion's address answers on a node that has no bound.
#[test]
fn a_node_with_no_bound_has_no_such_slot() {
    let (doc, node) = asserted(Dimension::Length);
    assert_eq!(
        doc.slot_dimension(node, SlotId::Distance),
        SlotDimension::Absent
    );
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Distance,
        value: number(1, Dimension::Length).into(),
        fresh: Vec::new(),
    };
    let refused = apply(&doc, &edit, Tol::witness()).map(|applied| applied.doc);
    assert!(
        matches!(
            refused,
            Err(EditError::UnknownSlot {
                slot: SlotId::Distance,
                ..
            })
        ),
        "{refused:?}"
    );
}

/// `value` at least `limit`, both declared lengths, and then both
/// deleted: the claim's two reads are dead, which the delete door
/// allows (D10) and a file may hold.
fn both_reads_deleted() -> (ProfileDoc, RecipeNodeId) {
    let (doc, node) = asserted(Dimension::Length);
    let doc = declared(&doc, "limit", FreeVar::continuous(Dimension::Length, 2.0));
    let named = Formula::named(VarName::from_static("limit"), Dimension::Length);
    let mut doc = bounded(&doc, node, named).expect("a formula reads it");
    for name in ["value", "limit"] {
        let edit = DocEdit::DeleteVar {
            var: VarName::from_static(name).into(),
        };
        doc = apply(&doc, &edit, Tol::witness())
            .expect("a named variable is deleted, its readers left dead")
            .doc;
    }
    (doc, node)
}

/// Red if a door the bound is written through panics where nothing says
/// the bound's dimension any more: it owes a typed refusal, or the
/// write.
#[test]
fn a_bound_whose_claim_reads_nothing_live_is_answered_and_not_a_panic() {
    let (doc, node) = both_reads_deleted();
    let written = bounded(&doc, node, number(3, Dimension::Length));
    if let Ok(doc) = written {
        assert_eq!(bound(&doc, node).0, number(3, Dimension::Length));
    }
}

/// Red if a bound written where nothing fixes its dimension is not taken
/// in its own, or leaves a document that the next write, or the load
/// door, reads at another.
#[test]
fn a_bound_whose_claim_reads_nothing_live_fixes_its_own_dimension() {
    let (doc, node) = both_reads_deleted();
    assert_eq!(
        doc.slot_dimension(node, SlotId::Bound),
        SlotDimension::Unfixed
    );
    let doc = bounded(&doc, node, number(3, Dimension::Angle)).expect("any number is taken");
    assert_eq!(bound(&doc, node).0, number(3, Dimension::Angle));
    assert_eq!(
        doc.slot_dimension(node, SlotId::Bound),
        SlotDimension::Is(Dimension::Angle)
    );
    let refused = bounded(&doc, node, number(3, Dimension::Length));
    assert!(
        matches!(refused, Err(EditError::AssertionDimension { .. })),
        "{refused:?}"
    );
    let text = save(&doc, Tol::witness()).expect("saves");
    assert!(load(&text, Tol::witness()).expect("loads").bit_eq(&doc));
}

/// The same by a read, which is how Python hands a `Var`.
#[test]
fn a_read_written_to_a_bound_whose_claim_reads_nothing_live_is_answered() {
    let (doc, node) = both_reads_deleted();
    let doc = declared(&doc, "other", FreeVar::continuous(Dimension::Length, 2.0));
    let other = doc.var_named("other").expect("declared");
    if let Ok(doc) = bounded(&doc, node, SlotValue::Read(Operand::Var(other))) {
        assert_eq!(bound(&doc, node).1, other);
    }
}
