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
            (residual.replay, quieting.is_none()),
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

// ---- R2 review probes (not for the PR branch) ----

/// R2 probe 1: an instance inside a part inside the host.
#[test]
fn r2_a_cut_of_a_copy_of_an_instance_of_a_part_that_instances_the_seat() {
    let (mut store, seat) = seat_part("r2-nested-seat");
    let (mid, inner) = instance(doc("r2-nested-mid"), seat);
    let mid = set_product(&mid, inner);
    let mid = store.insert(mid, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, cut, i) = cut_of_a_copy(doc("r2-nested-host"), mid);
    assert_eq!(census_rows_between_copies(&host, &opts, (cut, i)), 1);
}

/// R2 probe 2: an intersect over a copy of the instance (`combine_members`).
#[test]
fn r2_an_intersect_of_a_copy_of_an_instance() {
    let (store, part) = seat_part("r2-meet-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("r2-meet-host"), part);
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

/// R2 probe 3: a cut by two tools (`combine_members`' subtract).
#[test]
fn r2_a_cut_of_a_copy_of_an_instance_by_two_tools() {
    let (store, part) = seat_part("r2-two-tools-part");
    let opts = fixture::resolver::with_resolver(store);
    let (host, i) = instance(doc("r2-two-tools-host"), part);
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

fn dump(doc: &ProfileDoc, opts: &editor_core::EvalOptions) -> String {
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
        .filter_map(|f| match &f.evidence {
            CheckEvidence::Interference { finding } => Some(format!(
                "INTERFERENCE quiet={:?} loud={} a.through={} quieting={:?}\n",
                f.quiet,
                finding.is_loud(),
                finding.a.through.is_some(),
                finding.quieting
            )),
            CheckEvidence::CarriedInterference { .. } => Some("CARRIED-INTERFERENCE\n".to_string()),
            _ => None,
        })
        .collect()
}

/// R2 probe 4: an interference between a part's pieces under a host cut:
/// do the checks run, and what do they say? Fails on purpose to print.
#[test]
fn r2_dump_an_interference_between_a_parts_pieces_under_a_cut() {
    let (part, pbolt, pplate) = clash_edits(doc("r2-clash-part"));
    let (part, seat) = assembled(part, &[pbolt, pplate]);
    let part = set_product(&part, seat);
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, cut, i) = cut_of_a_copy(doc("r2-clash-host"), part);
    panic!("R2DUMP plain cut={cut:?} instance={i:?}\n{}", dump(&host, &opts));
}

/// R2 probe 5: the same, in a host forked from the part (shared ids).
#[test]
fn r2_dump_an_interference_between_a_parts_pieces_in_a_forked_host() {
    let (part, pbolt, pplate) = clash_edits(doc("r2-clash-fork-part"));
    let (part, seat) = assembled(part, &[pbolt, pplate]);
    let part = set_product(&part, seat);
    let (host, _, _) = clash_edits(doc("r2-clash-fork-host"));
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (host, cut, i) = cut_of_a_copy(host, part);
    panic!("R2DUMP forked cut={cut:?} instance={i:?}\n{}", dump(&host, &opts));
}
