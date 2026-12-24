//! **The coincidence door replays what its rows read**: the bodies each
//! asking row's cells were read off, the profile its heading names, the
//! node that decided it where it is not at rest, and what those read. A node beside them costs it
//! nothing and changes no answer.
//!
//! Counted in nodes evaluated ([`EvalCounters::nodes_run`]), so every
//! bound is exact and no row reads a clock.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, run};
use crate::fixture::{self, insert, len};
use editor_core::{
    EvalCounters, NamedCoincidence, Node, Operand, ProfileDoc, Proof, RecipeNodeId, TargetAxis,
    coincide,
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

/// Two blocks standing flush in the world, in `doc`: the first block and
/// the at-rest row between the two copies, under its first copy's
/// placement.
fn flush(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, NamedCoincidence) {
    let stand = |doc, x| {
        let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let at = editor_core::test_support::shift([x, 0.0, 0.0]);
        (fixture::in_world(doc, body, &at).0, body)
    };
    let (doc, body) = stand(doc, 0.0);
    let (doc, _) = stand(doc, 1.0);
    let ev = run(&doc);
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("a product");
    let row = product.coincidences.first().expect("a contact");
    let (node, row) = (row.copies.0.node, row.row.clone());
    (doc, body, node, row)
}

/// What [`flush`]'s row reads: two profiles, two extrudes and two
/// placements. The row stands under its first copy's placement, which
/// reads nothing of the second's.
const FLUSH: u64 = 6;

/// Asserts the row was read off both copies and left unproven: two
/// placements typed to touch are no identity.
fn read_and_no_identity(proofs: &[Proof]) {
    let [Proof::Unproven { residual, .. }] = proofs else {
        panic!("one row, unproven: {proofs:?}");
    };
    assert_eq!(residual.replay, coincide::Unreplayed::Numeric);
}

/// **A row costs the door both its copies and nothing beside them**: the
/// blocks alone, and with a fillet, a chamfer and a shell of the first
/// beside them. The door runs the same six nodes and answers the same.
///
/// Red where the door runs the node the row stands under alone (three
/// nodes, and a second face nothing asked for), or the whole document.
#[test]
fn a_row_costs_the_door_what_it_reads_and_nothing_beside_it() {
    let doc = ProfileDoc::empty_derived("door-reads-beside", Tol::witness());
    let (doc, body, node, row) = flush(doc);
    let rows = core::slice::from_ref(&row);
    let (alone, ran) = door(&doc, node, rows);
    read_and_no_identity(&alone);
    assert_eq!(ran, FLUSH, "both copies");

    let mut edges = fixture::prism_edges(&doc, body, 4);
    edges.sort();
    let (doc, _) = insert(
        doc,
        Node::Fillet {
            radius: len(0.05),
            selection: Operand::select(body, edges.clone()),
        },
    );
    let (doc, _) = insert(
        doc,
        Node::Chamfer {
            distance: len(0.05),
            selection: Operand::select(body, edges),
        },
    );
    let (doc, _) = insert(
        doc,
        Node::Shell {
            thickness: len(0.05),
            open: Operand::select(body, Vec::new()),
        },
    );
    let (beside, ran) = door(&doc, node, rows);
    assert_eq!(ran, FLUSH, "and not the fillet, the chamfer or the shell");
    assert_eq!(beside, alone, "the answer stands");
}

/// **A ring no row reads does not run the door out of its budget**: a
/// ring inserted before the blocks and recounted to `u32::MAX` copies
/// passes the member budget alone, and the door still answers.
///
/// Red where the door replays the whole document: it runs out at the
/// ring, and the row is left as over budget.
#[test]
fn a_ring_no_row_reads_does_not_exhaust_the_door() {
    let doc = ProfileDoc::empty_derived("door-reads-budget", Tol::witness());
    let (doc, far) = block(doc, (4.0, 5.0), (-0.5, 0.5), 1.0);
    let (doc, k, _) = fixture::ring(doc, far, ("k", 2), TargetAxis::Z);
    let (doc, _, node, row) = flush(doc);
    let doc = fixture::recount(doc, k, editor_core::Formula::count(i64::from(u32::MAX)));
    let (proofs, ran) = door(&doc, node, core::slice::from_ref(&row));
    read_and_no_identity(&proofs);
    assert_eq!(ran, FLUSH, "both copies");
}
