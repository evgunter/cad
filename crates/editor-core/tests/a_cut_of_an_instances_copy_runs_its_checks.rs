//! A cut of a copy of an instance, and a cut of a pick of an instance's
//! piece, run their checks: the cut censuses the part's pieces, and the
//! row it records between two of them is reported, left through the
//! part.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::{
    Bodies, CheckEvidence, CheckId, ChecksConfig, DocEdit, DocumentId, FindingSubject, Node,
    Operand, ProfileDoc, RecipeNodeId, Unreplayed, VarId, apply,
};
use fixture::{len, on_frame, run, square};
use geom_core::Tol;
use topo::{DecisionSite, Relation};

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

/// The checks on `doc`, which run; and of their `unproven-coincidence`
/// rows, how many are census rows between two copies, each asserted to
/// be the cut's census over the part's pieces: two faces read one
/// carrier, left through the part, not replayed.
fn census_rows_between_copies(doc: &ProfileDoc, opts: &editor_core::EvalOptions) -> usize {
    let ev = run(doc, opts);
    let report = editor_core::run_checks(
        doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    report
        .findings
        .iter()
        .filter(|f| f.check == CheckId::UnprovenCoincidence)
        .filter(|f| matches!(f.subject, FindingSubject::Copies { .. }))
        .map(|f| {
            let CheckEvidence::UnprovenCoincidence { row, residual, .. } = &f.evidence else {
                panic!("an unproven row between copies is the door's own: {f:?}")
            };
            assert_eq!(
                (row.site, row.relation),
                (DecisionSite::CensusAtRest, Relation::SameOpposite),
                "the bolt's foot on the plate's top, decided at rest: {f:?}"
            );
            assert_eq!(
                residual.replay,
                Unreplayed::ThroughAPart,
                "the row's cells are the part's pieces, read through no replay: {f:?}"
            );
        })
        .count()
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
    assert_eq!(
        census_rows_between_copies(&host, &opts),
        1,
        "the cut's census over the seat reports the one meeting"
    );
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
    assert_eq!(
        census_rows_between_copies(&host, &opts),
        1,
        "the cut's census over the seat reports the one meeting"
    );
}

// ---- review/atrest-cutcopy-R1 probes ----

/// The seat's own edits, in `d`: what [`seat_part`] writes before it
/// assembles.
fn seat_edits(d: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (d, plate) = block(d, [0.0; 2], 1.0, 0.2);
    let (d, plate) = put(d, fixture::stood(plate));
    let (d, bolt) = block(d, [0.0; 2], 0.2, 1.0);
    let (d, bolt) = fixture::slid(d, plate, bolt, [0.0, 0.0, 0.2]);
    (d, bolt, plate)
}

/// Every `unproven-coincidence` finding between two copies: its first
/// copy's var, and why its row was left.
fn copies_rows(doc: &ProfileDoc, opts: &editor_core::EvalOptions) -> Vec<(VarId, VarId, Unreplayed)> {
    let ev = run(doc, opts);
    let report = editor_core::run_checks(
        doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    report
        .findings
        .iter()
        .filter(|f| f.check == CheckId::UnprovenCoincidence)
        .filter_map(|f| {
            let FindingSubject::Copies { a, b } = f.subject else {
                return None;
            };
            let CheckEvidence::UnprovenCoincidence { residual, .. } = &f.evidence else {
                panic!("{f:?}")
            };
            Some((a.var, b.var, residual.replay.clone()))
        })
        .collect()
}

/// R1 probe A: the viewer's `finding_node` reads a `Copies` subject by
/// `landed.operation_of(a.var)` and calls `None` unreachable
/// (`crates/viewer/src/frame.rs`). Red where the finding this PR now
/// returns names a var the host does not resolve.
#[test]
fn probe_a_copies_subject_resolves_in_the_host() {
    let (store, part) = seat_part("probe-a-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("probe-a-host"), part);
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
    let rows = copies_rows(&host, &opts);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (a, b, _) = &rows[0];
    assert!(
        host.operation_of(*a).is_some() && host.operation_of(*b).is_some(),
        "the Checks window's finding_node premise: a={:?} b={:?}",
        host.operation_of(*a),
        host.operation_of(*b)
    );
}

/// R1 probe B: a host whose first edits are the part's own (a fork of
/// it) mints the part's var ids, so the part's reads resolve in the
/// host, to the host's own unrelated bodies.
#[test]
fn probe_b_a_host_forked_from_the_part_shares_its_var_ids() {
    let part_doc = {
        let (d, bolt, plate) = seat_edits(doc("probe-b-part"));
        let (d, seat) = assembled(d, &[bolt, plate]);
        (set_product(&d, seat), bolt, plate)
    };
    let (host, hbolt, hplate) = seat_edits(doc("probe-b-host"));
    assert_eq!(
        (host.output(hbolt, 0), host.output(hplate, 0)),
        (part_doc.0.output(part_doc.1, 0), part_doc.0.output(part_doc.2, 0)),
        "premise: the same edits mint the same ids"
    );
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part_doc.0, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(host, part);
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
    let rows = copies_rows(&host, &opts);
    assert_eq!(
        rows.iter().map(|r| r.2.clone()).collect::<Vec<_>>(),
        vec![Unreplayed::ThroughAPart],
        "the cut's census row over the part's seat, in a host that shares the part's ids: {rows:?}"
    );
}
