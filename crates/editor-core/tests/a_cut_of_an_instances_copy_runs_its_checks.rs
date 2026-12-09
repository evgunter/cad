//! A cut of a copy of an instance, and a cut of a pick of an instance's
//! piece, run their checks: the at-rest census rows the cut's value
//! carries are asked at the door against copies the document can name.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::{
    Bodies, CheckId, ChecksConfig, DocEdit, DocumentId, Node, Operand, ProfileDoc, RecipeNodeId,
    VarId, apply,
};
use fixture::{len, on_frame, run, square};
use geom_core::Tol;

/// A block of half-width `half` centred at `(x, y)`, from `0` to
/// `height`, a construction in a space of its own.
fn block(doc: ProfileDoc, [x, y]: [f64; 2], half: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(x, y, half)],
    );
    put(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
        },
    )
}

fn put(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (doc, minted) = fixture::step(
        doc,
        DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
    );
    (doc, minted.expect("the insert mints the node"))
}

fn doc(label: &str) -> ProfileDoc {
    ProfileDoc::empty(DocumentId::derive(label), Tol::witness())
}

fn set_product(doc: &ProfileDoc, product: RecipeNodeId) -> ProfileDoc {
    apply(
        doc,
        &DocEdit::SetProduct {
            product: Some(Operand::Node(product)),
        },
        Tol::witness(),
    )
    .expect("the slot takes a body in the world")
    .doc
}

fn assembled(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    put(
        doc,
        Node::Assemble {
            members: Bodies::spelled(
                members
                    .iter()
                    .map(|&r| editor_core::BodyRead::plain(Operand::Node(r)))
                    .collect(),
            ),
        },
    )
}

/// A part whose product is a seat: a bolt standing on a plate, `bolt ⊔
/// plate`, the two meeting on the plate's top face.
fn seat_part(label: &str) -> (fixture::resolver::PartStore, editor_core::DocRef) {
    let d = doc(label);
    let (d, plate) = block(d, [0.0; 2], 1.0, 0.2);
    let (d, plate) = put(d, fixture::stood(plate));
    let (d, bolt) = block(d, [0.0; 2], 0.2, 1.0);
    let (d, bolt) = fixture::slid(d, plate, bolt, [0.0, 0.0, 0.2]);
    let (d, seat) = assembled(d, &[bolt, plate]);
    let d = set_product(&d, seat);
    let mut store = fixture::resolver::PartStore::default();
    let r = store.insert(d, Tol::witness());
    (store, r)
}

fn instance(doc: ProfileDoc, r: editor_core::DocRef) -> (ProfileDoc, RecipeNodeId) {
    put(
        doc,
        Node::instantiate_part(r, Operand::Var(VarId::WORLD), editor_core::stand().bundle()),
    )
}

/// A small tool clear of the bolt, nicking the plate's corner.
fn tool(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, t) = block(doc, [0.8, 0.8], 0.1, 0.1);
    put(doc, fixture::stood(t))
}

/// The `unproven-coincidence` rows the checks report on `doc`.
fn unproven(doc: &ProfileDoc, opts: &editor_core::EvalOptions) -> Vec<editor_core::CheckFinding> {
    let ev = run(doc, opts);
    editor_core::run_checks(
        doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run")
    .findings
    .into_iter()
    .filter(|f| f.check == CheckId::UnprovenCoincidence)
    .collect()
}

#[test]
fn a_cut_of_a_placement_of_an_instance_runs_its_checks() {
    let (store, part) = seat_part("cut-of-a-placed-instance-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("cut-of-a-placed-instance-host"), part);
    let (host, t) = tool(host);
    let (host, placed) = put(host, fixture::stood(i));
    let (host, cut) = put(
        host,
        Node::Subtract {
            from: placed.into(),
            tool: t.into(),
        },
    );
    let host = set_product(&host, cut);
    let rows = unproven(&host, &opts);
    panic!("DEBUG {rows:#?}");
}

#[test]
fn a_cut_of_a_pick_of_an_instances_piece_runs_its_checks() {
    let (store, part) = seat_part("cut-of-a-picked-instance-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("cut-of-a-picked-instance-host"), part);
    let (host, t) = tool(host);
    let (host, c) = block(host, [5.0, 0.0], 0.5, 1.0);
    let (host, c) = put(host, fixture::stood(c));
    let (host, outer) = assembled(host, &[i, c]);
    let (host, placed) = put(host, fixture::stood(outer));
    let ivar = host.output(i, 0).unwrap();
    let (host, picked) = put(
        host,
        fixture::stood(editor_core::BodyRead::plain(Operand::pick(
            Operand::Node(placed),
            vec![ivar],
        ))),
    );
    let (host, cut) = put(
        host,
        Node::Subtract {
            from: picked.into(),
            tool: t.into(),
        },
    );
    let host = set_product(&host, cut);
    let rows = unproven(&host, &opts);
    panic!("DEBUG {rows:#?}");
}
