//! **The coincidence door replays what its rows read**: each asking
//! row's own node, the bodies its cells were read off, the profile its
//! heading names, and what those read. A node beside them costs it
//! nothing and changes no answer.
//!
//! Counted in nodes evaluated ([`EvalCounters::nodes_run`]), so every
//! bound is exact and no row reads a clock.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, run};
use crate::fixture::{self, fname, insert, len};
use editor_core::{
    CapEnd, EvalCounters, NamedCoincidence, Node, Operand, ProfileDoc, Proof, RecipeNodeId,
    RoleSeg, TargetAxis, coincide,
};
use geom_core::Tol;

/// The door's proofs of `rows`, and the nodes it evaluated for them.
fn door(doc: &ProfileDoc, node: RecipeNodeId, rows: &[NamedCoincidence]) -> (Vec<Proof>, u64) {
    let before = EvalCounters::on_this_thread();
    let proofs = coincide::prove(
        doc,
        &[(node, rows)],
        None,
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door")
    .pop()
    .expect("one node asked");
    let ran = EvalCounters::on_this_thread().since(before).nodes_run;
    (proofs, ran)
}

/// The rows `node`'s own operation decided.
fn rows_of(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<NamedCoincidence> {
    let ev = run(doc);
    ev.value(node)
        .expect("the node evaluated")
        .coincidences
        .to_vec()
}

/// A block united with its mirror across its own end cap: the document,
/// the block and the union, whose rows ask the replay.
fn mirrored(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, source) = block(doc, (0.0, 2.0), (0.0, 1.0), 0.5);
    let across = Operand::select(
        Operand::output(source, 0),
        vec![fname(source, RoleSeg::Cap(CapEnd::End))],
    );
    let (doc, mirror) = insert(
        doc,
        Node::Mirror {
            body: Operand::output(source, 0).into(),
            plane: editor_core::pose::RoleRead::plain(fixture::plane(across)),
        },
    );
    let (doc, union) = fixture::union_over(doc, &[source, mirror]);
    (doc, source, union)
}

/// **A node no asking row reads is not replayed**: a block united with
/// its mirror across its own face, alone and with a fillet, a chamfer
/// and a shell of the same block beside it. The door runs the profile,
/// the extrude, the mirror and the union, four nodes, both times, and
/// answers the same.
///
/// Red where the door replays the whole document (the second count is
/// seven).
#[test]
fn a_node_no_asking_row_reads_costs_the_door_nothing() {
    let empty = || ProfileDoc::empty_derived("door-reads-mirror", Tol::witness());
    let (alone, _, union) = mirrored(empty());
    let rows = rows_of(&alone, union);
    let (proofs, ran) = door(&alone, union, &rows);
    let verdict = Proof::Structural(coincide::Rung::CarrierVerdict);
    assert_eq!(
        proofs.iter().filter(|p| **p == verdict).count(),
        4,
        "the four side walls are proven off the replayed carriers: {proofs:?}"
    );
    assert_eq!(ran, 4, "the union and what it reads");

    let (doc, source, union) = mirrored(empty());
    let mut edges = fixture::prism_edges(&doc, source, 4);
    edges.sort();
    let (doc, _) = insert(
        doc,
        Node::Fillet {
            radius: len(0.05),
            selection: Operand::select(source, edges.clone()),
        },
    );
    let (doc, _) = insert(
        doc,
        Node::Chamfer {
            distance: len(0.05),
            selection: Operand::select(source, edges),
        },
    );
    let (doc, _) = insert(
        doc,
        Node::Shell {
            thickness: len(0.05),
            open: Operand::select(source, Vec::new()),
        },
    );
    assert_eq!(doc.ids().len(), 7, "three nodes beside the union's four");
    assert_eq!(rows_of(&doc, union), rows, "the same rows");
    let (beside, ran) = door(&doc, union, &rows);
    assert_eq!(ran, 4, "the fillet, the chamfer and the shell are not run");
    assert_eq!(beside, proofs, "and every answer stands");
}

/// **An at-rest row reads both its copies**: two blocks standing flush
/// in the world, a third apart from them. The row stands under its first
/// copy's placement, which reads nothing of the second's, and the door
/// runs both blocks' three nodes and not the third's.
///
/// Red where the door runs the row's own node alone (three, and no
/// second face to read) or the whole document (ten).
#[test]
fn an_at_rest_row_reads_both_its_copies_and_no_third() {
    let mut doc = ProfileDoc::empty_derived("door-reads-at-rest", Tol::witness());
    for x in [0.0, 1.0, 5.0] {
        let (next, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let (next, _) =
            fixture::in_world(next, body, &editor_core::Frame::translation([x, 0.0, 0.0]));
        doc = next;
    }
    let ev = run(&doc);
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("a product");
    let flush = product
        .coincidences
        .first()
        .expect("the two blocks are in contact");
    let (proofs, ran) = door(&doc, flush.copies.0.node, core::slice::from_ref(&flush.row));
    assert_eq!(ran, 6, "two profiles, two extrudes, two placements");
    let [Proof::Unproven { residual, .. }] = proofs.as_slice() else {
        panic!("two placements typed to touch are no identity: {proofs:?}");
    };
    assert_eq!(
        residual.replay,
        coincide::Unreplayed::Numeric,
        "both faces were read, and their gap is no identity"
    );
}

/// **A ring no row reads does not run the door out of its budget**: a
/// ring of `u32::MAX` copies, inserted before the mirrored block, passes
/// the member budget alone, and the rows are answered as they are
/// without it.
///
/// Red where the door replays the whole document: it runs out at the
/// ring, and every row it reads is left as over budget.
#[test]
fn a_ring_no_row_reads_does_not_exhaust_the_door() {
    let (alone, _, union) = mirrored(ProfileDoc::empty_derived(
        "door-reads-budget",
        Tol::witness(),
    ));
    let rows = rows_of(&alone, union);
    let (without, _) = door(&alone, union, &rows);

    let doc = ProfileDoc::empty_derived("door-reads-budget", Tol::witness());
    let (doc, far) = block(doc, (4.0, 5.0), (-0.5, 0.5), 1.0);
    let (doc, _, _) = fixture::ring(doc, far, ("k", i64::from(u32::MAX)), TargetAxis::Z);
    let (doc, source, union) = mirrored(doc);
    let ev = editor_core::evaluate_reads::<f64>(
        &doc,
        &[union],
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions::default(),
        Tol::witness(),
    );
    let Some(editor_core::NodeResult::Ok(value)) = ev.result(union) else {
        panic!("the union of {source:?} evaluates beside the ring");
    };
    let rows = value.coincidences.to_vec();
    assert_eq!(rows.len(), without.len(), "the same union's rows");
    let (with, ran) = door(&doc, union, &rows);
    let replays = |proofs: &[Proof]| -> Vec<Option<coincide::Unreplayed>> {
        proofs
            .iter()
            .map(|p| match p {
                Proof::Structural(_) => None,
                Proof::Unproven { residual, .. } => Some(residual.replay),
            })
            .collect()
    };
    assert_eq!(replays(&with), replays(&without), "answered as without it");
    assert_eq!(ran, 4, "the union and what it reads");
}
