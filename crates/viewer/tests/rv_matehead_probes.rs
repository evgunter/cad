//! **The viewer's boundary between a pick and a mate side.**
//!
//! A pick reaches the placement editor as a selection whose `name` is a bare
//! `StableName` with every field public, so what a pick reads as is its
//! NAME's entity kind, whatever selection carried it, and a kind that
//! reads no such entity is refused typed (`KindDoesNotRead`), in every
//! build — the two rows below are that answer and its sentence.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::asm;
use pncad::document::{MateSide, VarKind};
use pncad::geom_core::Tol;
use pncad::select::EntityKind;
use viewer::placement::{PlacementEditor, PlacementError};

/// **An edge-named pick is read as an edge, and a plane refuses it.**
/// The tool's public door takes a selection by value, and nothing but
/// the picking door's rule keeps a face selection's `name` a face. A
/// face selection whose name names an edge is an edge to the tool —
/// so the seat's plane mate refuses it, naming the side, the kind and
/// the entity — where a kind reading edges would read it as one.
#[test]
fn an_edge_named_pick_is_refused_by_a_plane_mate() {
    let tol = Tol::witness();
    let bench = asm::bench("rv-matehead", tol);
    let session = asm::open_bench(&bench, tol);
    let (mut a, b) = asm::seat_picks(&session, &bench);
    assert_eq!(a.name.kind, EntityKind::Face);
    // The one field the picking door's rule lives in, and nothing but
    // that rule keeps it a face.
    a.name.kind = EntityKind::Edge;
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), a.clone());
    tool.pick(session.doc(), a);
    tool.pick(session.doc(), b);
    match common::proposed(&session, &tool, asm::seat_choice()) {
        Err(PlacementError::KindDoesNotRead {
            side, kind, entity, ..
        }) => {
            assert_eq!(side, MateSide::On);
            assert_eq!(kind, VarKind::Plane);
            assert_eq!(entity, EntityKind::Edge);
        }
        other => panic!("an edge-named pick must refuse as the kind, got {other:?}"),
    }
}

/// **The refusal says the entity and what the kind reads**, the
/// latter read off the kernel's seats (`MateReading::of`): a plane
/// reads a face, an axis a face or an edge. The door arm
/// (`NotAPlacement`) names a node and says nothing about what a
/// selection denoted, so it stays silent about the kind.
#[test]
fn the_kind_refusal_says_the_entity_and_what_the_kind_reads() {
    let said = |kind, entity| {
        PlacementError::KindDoesNotRead {
            row: viewer::placement::RowAt {
                row: 0,
                mate: 1,
                pair: None,
            },
            side: MateSide::To,
            kind,
            entity,
            carrier: None,
        }
        .to_string()
    };
    assert_eq!(
        said(VarKind::Plane, EntityKind::Edge),
        "mate 1's to pick is an edge, and a plane mate reads a face"
    );
    assert_eq!(
        said(VarKind::Axis, EntityKind::Vertex),
        "mate 1's to pick is a vertex, and an axis mate reads a face or an edge"
    );

    let operand = PlacementError::NotAPlacement {
        node: pncad::document::SpokenNode::absent(pncad::document::RecipeNodeId::new(0, 0)).into(),
    }
    .to_string();
    assert!(
        !operand.contains("face") && !operand.contains("edge"),
        "the operand arm must stay silent about the kind: {operand:?}"
    );
}

/// **A face name at an instance that its copy does not carry is the
/// placement's refusal, judged before it lands.** A hand-built selection
/// naming a face at the instance that its part's product holds no row
/// of proposes; the instance's copy holds only its part's rows, so the
/// mate's `on` does not evaluate. The door refuses `SideUnevaluated` on
/// the `on` side, and the bundle is not written — never a placement
/// that silently stands somewhere, and never one committed failing.
#[test]
fn a_face_name_at_an_instance_its_copy_does_not_carry_refuses_where_it_evaluates() {
    let tol = Tol::witness();
    let bench = asm::bench("rv-matehead-bare", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (mut a, b) = asm::seat_picks(&session, &bench);
    assert_eq!(
        a.name.copied().map(|(at, _)| at),
        Some(a.node),
        "pick a is its part's name under its instance's mark"
    );
    // The name with its role taken off: a bare face name the copy does
    // not carry.
    let mut bare = a.name.clone();
    bare.path = Vec::new();
    a.name = bare;
    asm::unpin(&mut session, bench.post_b);
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), a.clone());
    tool.pick(session.doc(), a);
    tool.pick(session.doc(), b);
    common::into_to_space(&session, &mut tool);
    let proposal = common::proposed(&session, &tool, asm::seat_choice())
        .expect("no pose is read before the commit");
    let states = session.history().len();
    let outcome = session.perform(proposal.op());
    match &outcome.refusal {
        Some(viewer::session::Refusal::PlacementFails { fault: Some(fault) })
            if matches!(
                fault.as_ref(),
                pncad::document::MateFault::SideUnevaluated {
                    side: MateSide::On,
                    ..
                }
            ) => {}
        other => {
            panic!("a face name its copy does not carry is refused at the door, got {other:?}")
        }
    }
    assert_eq!(session.history().len(), states, "nothing is recorded");
}
