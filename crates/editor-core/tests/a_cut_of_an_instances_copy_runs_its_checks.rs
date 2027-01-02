//! A cut of a copy of an instance, and a cut of a pick of an instance's
//! piece, run their checks: the cut censuses the part's pieces, and the
//! row it records between two of them is reported, left through the
//! part.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::{
    Bodies, CheckEvidence, ChecksConfig, DocEdit, DocumentId, FindingSubject, Node, Operand,
    ProfileDoc, RecipeNodeId, Unreplayed, VarId, apply,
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
            slide: editor_core::straight(),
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
    let (d, bolt, plate) = seat_edits(doc(label));
    let (d, seat) = assembled(d, &[bolt, plate]);
    let d = set_product(&d, seat);
    let mut store = fixture::resolver::PartStore::default();
    let r = store.insert(d, Tol::witness());
    (store, r)
}

/// The seat's pieces in `d`, before they are assembled: the plate, and
/// the bolt standing on it. Returns the bolt and the plate.
fn seat_edits(d: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (d, plate) = block(d, [0.0; 2], 1.0, 0.2);
    let (d, plate) = put(d, fixture::stood(plate));
    let (d, bolt) = block(d, [0.0; 2], 0.2, 1.0);
    let (d, bolt) = fixture::slid(d, plate, bolt, [0.0, 0.0, 0.2]);
    (d, bolt, plate)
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

/// The checks on `doc`, which run; and their `unproven-coincidence`
/// rows between two copies, each asserted to be the cut's census over
/// the part's pieces: two faces read one carrier, left through the part
/// with no assertion offered, and found at `cut`, the door that
/// censused it, its copies having entered through `instance`.
fn census_rows_between_copies(
    doc: &ProfileDoc,
    opts: &editor_core::EvalOptions,
    (cut, instance): (RecipeNodeId, RecipeNodeId),
) -> usize {
    let ev = run(doc, opts);
    let report = editor_core::run_checks(
        doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    let mut rows = 0;
    for f in &report.findings {
        let FindingSubject::Copies { a, b } = f.subject else {
            continue;
        };
        let CheckEvidence::UnprovenCoincidence {
            row,
            residual,
            quieting,
            ..
        } = &f.evidence
        else {
            panic!("a finding between copies is an unproven row: {f:?}")
        };
        assert_eq!(
            (row.site, row.relation),
            (DecisionSite::CensusAtRest, Relation::SameOpposite),
            "the bolt's foot on the plate's top, decided at rest: {f:?}"
        );
        assert_eq!(
            (residual.replay.clone(), quieting.is_none()),
            (Unreplayed::ThroughAPart, true),
            "the row's cells are the part's pieces: left through the part, offering no \
             assertion: {f:?}"
        );
        assert_eq!(
            [(a.node, a.through), (b.node, b.through)],
            [(cut, Some(instance)); 2],
            "each copy is found at the cut that censused it, entered through the instance"
        );
        rows += 1;
    }
    rows
}

/// A part whose product is [`seat_part`]'s seat, instanced in `host`
/// and cut, through a copy of the instance, by [`tool`]: the host's
/// product. Returns the host, its cut and the instance.
fn cut_of_a_copy(
    host: ProfileDoc,
    part: editor_core::DocRef,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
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
    (set_product(&host, cut), cut, i)
}

#[test]
fn a_cut_of_a_placement_of_an_instance_runs_its_checks() {
    let (store, part) = seat_part("cut-of-a-placed-instance-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, cut, i) = cut_of_a_copy(doc("cut-of-a-placed-instance-host"), part);
    assert_eq!(
        census_rows_between_copies(&host, &opts, (cut, i)),
        1,
        "the cut's census over the seat reports the one meeting"
    );
}

/// A host whose first edits are the part's own mints the part's var
/// ids, so the part's reads name the host's own bodies too: the row is
/// still the part's, as the gather found it, whatever the host's ids.
#[test]
fn a_cut_of_an_instance_in_a_host_sharing_the_parts_ids_runs_its_checks() {
    let (part, pbolt, pplate) = seat_edits(doc("cut-of-a-forked-instance-part"));
    let (part, seat) = assembled(part, &[pbolt, pplate]);
    let part = set_product(&part, seat);
    let (host, bolt, plate) = seat_edits(doc("cut-of-a-forked-instance-host"));
    assert_eq!(
        (host.output(bolt, 0), host.output(plate, 0)),
        (part.output(pbolt, 0), part.output(pplate, 0)),
        "premise: the same edits mint the same ids"
    );
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, cut, i) = cut_of_a_copy(host, part);
    assert_eq!(
        census_rows_between_copies(&host, &opts, (cut, i)),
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
        census_rows_between_copies(&host, &opts, (cut, i)),
        1,
        "the cut's census over the seat reports the one meeting"
    );
}

/// An instance inside a part inside the host: the outermost instance is
/// the one the seat's pieces entered the host through.
#[test]
fn a_cut_of_a_copy_of_an_instance_of_a_part_that_instances_the_seat() {
    let (mut store, seat) = seat_part("nested-seat");
    let (mid, inner) = instance(doc("nested-mid"), seat);
    let mid = set_product(&mid, inner);
    let mid = store.insert(mid, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, cut, i) = cut_of_a_copy(doc("nested-host"), mid);
    assert_eq!(census_rows_between_copies(&host, &opts, (cut, i)), 1);
}

/// An intersect over a copy of the instance takes the seat piece by
/// piece too.
#[test]
fn an_intersect_of_a_copy_of_an_instance_runs_its_checks() {
    let (store, part) = seat_part("meet-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("meet-host"), part);
    let (host, big) = block(host, [0.0; 2], 0.9, 5.0);
    let (host, big) = put(host, fixture::stood(big));
    let (host, placed) = put(host, fixture::stood(i));
    let (host, meet) = put(
        host,
        Node::Intersect {
            members: Bodies::spelled(vec![
                editor_core::BodyRead::plain(Operand::Node(placed)),
                editor_core::BodyRead::plain(Operand::Node(big)),
            ]),
        },
    );
    let host = set_product(&host, meet);
    assert_eq!(census_rows_between_copies(&host, &opts, (meet, i)), 1);
}

/// A cut by two tools folds its members, piece by piece.
#[test]
fn a_cut_of_a_copy_of_an_instance_by_two_tools_runs_its_checks() {
    let (store, part) = seat_part("two-tools-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("two-tools-host"), part);
    let (host, t1) = tool(host);
    let (host, t2) = block(host, [-0.8, -0.8], 0.1, 0.1);
    let (host, t2) = put(host, fixture::stood(t2));
    let (host, placed) = put(host, fixture::stood(i));
    let (host, cut) = put(
        host,
        Node::Subtract {
            from: placed.into(),
            tool: Bodies::spelled(vec![
                editor_core::BodyRead::plain(Operand::Node(t1)),
                editor_core::BodyRead::plain(Operand::Node(t2)),
            ]),
        },
    );
    let host = set_product(&host, cut);
    assert_eq!(census_rows_between_copies(&host, &opts, (cut, i)), 1);
}

/// The seat with the bolt sunk into the plate: the two overlap.
fn clash_edits(d: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (d, plate) = block(d, [0.0; 2], 1.0, 0.2);
    let (d, plate) = put(d, fixture::stood(plate));
    let (d, bolt) = block(d, [0.0; 2], 0.2, 1.0);
    let (d, bolt) = fixture::slid(d, plate, bolt, [0.0, 0.0, 0.1]);
    (d, bolt, plate)
}

/// The part whose seat clashes, `host` cutting a copy of its instance:
/// the interference findings between the part's pieces, each asserted
/// loud and offering no assertion, since none of the host's reads its
/// faces. Returns how many there are.
fn clash_under_a_cut(label: &str, host: ProfileDoc) -> usize {
    let (part, pbolt, pplate) = clash_edits(doc(label));
    let (part, seat) = assembled(part, &[pbolt, pplate]);
    let part = set_product(&part, seat);
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, _, i) = cut_of_a_copy(host, part);
    let ev = run(&host, &opts);
    let report = editor_core::run_checks(
        &host,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    let mut overlaps = 0;
    for f in &report.findings {
        let CheckEvidence::Interference { finding } = &f.evidence else {
            continue;
        };
        if editor_core::CopyRef::pair_through(finding.a, finding.b).is_none() {
            continue;
        }
        assert_eq!(
            (finding.a.through, finding.b.through),
            (Some(i), Some(i)),
            "both pieces entered through the instance: {f:?}"
        );
        assert!(
            finding.is_loud() && finding.quieting.is_none(),
            "an overlap of a part's pieces is loud and offers no assertion: {f:?}"
        );
        overlaps += 1;
    }
    overlaps
}

#[test]
fn an_overlap_of_a_parts_pieces_under_a_cut_offers_no_assertion() {
    assert!(
        clash_under_a_cut("clash-part", doc("clash-host")) > 0,
        "the bolt sunk into the plate overlaps it"
    );
}

/// The same in a host whose own first bodies share the part's ids.
#[test]
fn an_overlap_of_a_parts_pieces_in_a_host_sharing_its_ids_offers_no_assertion() {
    let (host, _, _) = clash_edits(doc("clash-fork-host"));
    assert!(
        clash_under_a_cut("clash-fork-part", host) > 0,
        "the bolt sunk into the plate overlaps it"
    );
}

/// A cut of a copy of this document's own seat: each at-rest row's
/// first copy is found at the operation its read is the output of,
/// entered through no instance.
#[test]
fn a_cut_of_a_copy_of_a_local_seat_finds_each_copy_at_its_operation() {
    let (d, bolt, plate) = seat_edits(doc("cut-of-a-local-seat"));
    let (d, seat) = assembled(d, &[bolt, plate]);
    let (d, t) = tool(d);
    let (d, placed) = put(d, fixture::stood(seat));
    let (d, cut) = put(
        d,
        Node::Subtract {
            from: placed.into(),
            tool: t.into(),
        },
    );
    let d = set_product(&d, cut);
    let ev = run(&d, &editor_core::EvalOptions::default());
    let product = editor_core::product_recorded(&d, &ev, Tol::witness())
        .unwrap_or_else(|e| panic!("the product gathers: {e}"));
    let rows: Vec<_> = product
        .coincidences
        .iter()
        .chain(
            product
                .assembles
                .iter()
                .filter_map(|g| g.gather.as_ref().ok())
                .flat_map(|g| g.coincidences.iter()),
        )
        .collect();
    assert!(
        !rows.is_empty(),
        "the cut's census meets the bolt on the plate"
    );
    for r in rows {
        let (a, b) = r.copies;
        assert_eq!(
            [(Some(a.node), a.through), (Some(b.node), b.through)],
            [(d.operation_of(a.var), None), (d.operation_of(b.var), None)],
            "a copy of this document is found at its read's operation: {r:?}"
        );
    }
}
