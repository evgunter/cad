//! **The interface record on the wire** (ASM-R2b D-4, discharging the
//! obligation ASM-4 wrote at `InterfaceCrossing`).
//!
//! While `InterfaceCrossing` was uninhabited the instantiate node's
//! `interface` key could not appear on the wire at all: every record
//! was provably empty, `skip_serializing_if` dropped it, and it fed no
//! content key. Now a split that a mate crosses writes a populated
//! record, and that record is file data — so it must round-trip, and
//! an empty record must still cost no bytes. (The format carries no
//! schema version — the persist module docs say why — so there is no
//! version pin here and no older golden to refuse.)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use crate::wire::{doctored, wire_body};
use editor_core::{
    CapEnd, ContentPin, DocEdit, DocRef, DocumentId, EntityKind, FaceName, InterfaceCrossing,
    InterfaceRecord, Node, PersistError, ProfileDoc, RecipeNodeId, RoleSeg, SitedFace, StableName,
    apply, load, save,
};
use geom_core::Tol;

/// A document carrying an INHABITED record, built by hand so the row
/// does not depend on the split that normally mints one.
fn doc_with_a_crossing() -> ProfileDoc {
    let doc_ref = DocRef {
        id: DocumentId::derive("asm-r2b-schema-part"),
        pin: ContentPin([9u8; 32]),
    };
    let face = |node, cap| {
        FaceName::new(StableName {
            kind: EntityKind::Face,
            node,
            path: vec![editor_core::test_support::synthetic_cap(cap)],
        })
        .expect("a crossing's references are face names")
    };
    // The crossing's one reference INTO this document — its `outer` —
    // is a payload name the insert door checks is live, so the record
    // rides a LAST instance, behind the two mate ends; the mate is the
    // second end's constraint, placing it on the first. That is the
    // shape a split leaves behind.
    let mut host = ProfileDoc::empty(DocumentId::derive("asm-r2b-schema"), Tol::witness());
    // Inserts and constraint adds alone, so the reach is never asked
    // and the refusing one serves.
    let push = |doc: &ProfileDoc, node| {
        apply(
            doc,
            &DocEdit::InsertNode {
                node,
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the fixture's nodes insert")
        .doc
    };
    host = push(&host, Box::new(fixture::mated_instance(doc_ref)));
    host = push(&host, Box::new(fixture::mated_instance(doc_ref)));
    let (first, second) = (host.ids()[0], host.ids()[1]);
    let sited = |node, cap| SitedFace::new(node, face(node, cap));
    let (host, _) = fixture::constrain_at(
        host,
        second,
        fixture::rest(sited(second, CapEnd::Start), sited(first, CapEnd::End)),
    );
    let record = InterfaceRecord {
        crossings: vec![InterfaceCrossing::Mate {
            outer: face(first, CapEnd::End),
            // The `inner` is spelled in the PART's id space, and the
            // value is chosen to make that visible: `RecipeNodeId(7)`
            // is not a live node of this document at all, so a wire
            // that round-trips it round-trips a reference NO door
            // here resolves — which is the distinction the record
            // exists to carry across the seam.
            inner: face(RecipeNodeId::new(0, 7), CapEnd::Start),
        }],
    };
    // Related to the world by a mate, as a split's instance is: its
    // start cap rests on the world's xy plane.
    push(
        &host,
        Box::new(Node::instantiate_part_with(
            doc_ref,
            record,
            editor_core::Operand::Var(editor_core::VarId::WORLD),
            editor_core::stand().bundle(),
        )),
    )
}

/// The record is ON THE WIRE (it was unspellable while the enum was
/// uninhabited), and it round-trips bit for bit.
#[test]
fn an_inhabited_interface_record_round_trips() {
    let doc = doc_with_a_crossing();
    let text = save(&doc, Tol::witness()).expect("saves");
    assert!(
        text.contains("crossings"),
        "the record is on the wire: {text}"
    );
    let back = load(&text, Tol::witness()).expect("loads");
    assert!(back.bit_eq(&doc), "the record round-trips bit for bit");
}

/// INVARIANT: an EMPTY record still costs no bytes and moves no pin —
/// inhabiting the enum did not make every instance pay for the
/// feature (`skip_serializing_if` on the empty state, unchanged).
#[test]
fn an_empty_record_stays_absent_from_the_wire() {
    let doc_ref = DocRef {
        id: DocumentId::derive("asm-r2b-schema-part"),
        pin: ContentPin([9u8; 32]),
    };
    let doc = apply(
        &ProfileDoc::empty(DocumentId::derive("asm-r2b-schema-empty"), Tol::witness()),
        &DocEdit::InsertNode {
            node: Box::new(crate::fixture::mated_instance(doc_ref)),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("an instance inserts")
    .doc;
    let text = save(&doc, Tol::witness()).expect("saves");
    assert!(
        !text.contains("crossings"),
        "an authored instance crosses nothing, and says nothing: {text}"
    );
}

/// The saved fixture's one crossing, as the wire object it is — the
/// path the two rows below read and corrupt.
///
/// BY PATH, not by search: the instance carrying the record is the
/// document's LAST node, so a fixture change breaks the surgery loudly
/// instead of landing it on a neighbour.
fn crossing_of(wire: &mut serde_json::Value, instance: RecipeNodeId) -> &mut serde_json::Value {
    &mut wire["snapshot"]["nodes"][instance.0.to_string()]["InstantiatePart"]["interface"]["crossings"]
        [0]["Mate"]
}

/// The fixture, saved, with the id of the instance carrying its
/// record.
fn saved_crossing() -> (String, RecipeNodeId) {
    let doc = doc_with_a_crossing();
    let instance = *doc.ids().last().expect("the fixture has nodes");
    let text = save(&doc, Tol::witness()).expect("saves");
    (text, instance)
}

/// **A crossing is TWO fields on the wire** — its two references, and
/// nothing else.
///
/// A crossing carries no provenance — `InterfaceCrossing::Mate`'s own
/// doc argues why — and this is that absence as BYTES: a field no door
/// reads is a cost every file with a record would pay. Read off the
/// SAVED document rather than a serialized value, because a file is
/// what the row below corrupts and what a stale writer produces.
#[test]
fn a_crossing_is_two_fields_on_the_wire() {
    let (text, instance) = saved_crossing();
    let mut wire = wire_body(&text);
    let mut keys: Vec<String> = crossing_of(&mut wire, instance)
        .as_object()
        .expect("a crossing is an object")
        .keys()
        .cloned()
        .collect();
    keys.sort();
    assert_eq!(
        keys,
        ["inner", "outer"],
        "the crossing's wire form is its two references"
    );
}

/// **A file whose crossing carries a THIRD field refuses at the load
/// door**, in the door's own `Unreadable` class.
///
/// `InterfaceCrossing` is `deny_unknown_fields`, so its shape is
/// CLOSED on the wire: a file carrying a field this build does not
/// know is refused rather than read with the field dropped. The
/// refusal is TYPED BY THE DOOR — serde_json classifies the failure
/// `Data`, and `persist`'s one seam maps that class to
/// `PersistError::Unreadable` — while the sentence inside it is
/// serde's own.
#[test]
fn a_file_whose_crossing_carries_a_fourth_field_refuses_at_the_load_door() {
    let (text, instance) = saved_crossing();
    let corrupt = doctored(&text, |wire| {
        let crossing = crossing_of(wire, instance);
        assert!(
            crossing.get("mate").is_none(),
            "the surgery adds a field the format does not have: {crossing}"
        );
        crossing["mate"] = serde_json::json!(2);
    });
    match load(&corrupt, Tol::witness()) {
        Err(PersistError::Unreadable { detail, .. }) => assert!(
            detail.contains("mate"),
            "the refusal names the field the file carried: {detail:?}"
        ),
        other => panic!("a crossing carrying a fourth field must refuse at load, got {other:?}"),
    }
}

// The content-key half of ASM-4's obligation is pinned in
// `asm_r2b_assembly` (`row6_a_crossing_record_edit_moves_the_content_key`),
// where a resolver exists so both documents' instantiate nodes actually
// evaluate and their keys are observable.

/// **A record's `outer` is held level by level where an instance is**:
/// a never-minted level of it is the part's and is let through, but
/// the host's levels around it are this document's and answer to its
/// mint log. The `outer` here is a seam of the host's own face, spelled
/// on step 777 that the log never minted, and a face at node 99999 the
/// document never minted. The load door refuses the step: letting the
/// whole name through for its one never-minted level would hide it.
#[test]
fn a_records_outer_is_held_to_the_log_at_its_host_levels() {
    let doc = doc_with_a_crossing();
    let first = doc.ids()[0];
    let stray = editor_core::StepId::new(0, 777);
    let face = |node, path| StableName {
        kind: EntityKind::Face,
        node,
        path,
    };
    let outer = face(
        first,
        vec![RoleSeg::Seam {
            a: face(
                first,
                vec![RoleSeg::Lateral(
                    editor_core::ProfileEdgeRef::Piece {
                        step: stray,
                        role: editor_core::PieceRole::Leg,
                        member: Vec::new(),
                    }
                    .into(),
                )],
            )
            .into(),
            b: face(
                RecipeNodeId::new(0, 99999),
                vec![editor_core::test_support::cap_role(
                    &doc,
                    RecipeNodeId::new(0, 99999),
                    CapEnd::End,
                )],
            )
            .into(),
        }],
    );
    let (text, instance) = saved_crossing();
    let corrupt = doctored(&text, |wire| {
        crossing_of(wire, instance)["outer"] = serde_json::to_value(&outer).expect("a name");
    });
    match load(&corrupt, Tol::witness()) {
        Err(PersistError::Snapshot(editor_core::SnapshotError::NameStepNotMinted {
            step, ..
        })) => {
            assert_eq!(step, stray);
        }
        other => panic!("the host level's step refuses, got {other:?}"),
    }
}
