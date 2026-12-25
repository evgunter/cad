//! **Placing an instance: the assembly-authoring door, headless**
//! (GAUTH-3). A directory of part documents, a new assembly authored
//! into it through `SessionOp::AddInstance`, the two instances mated
//! with the shipped op, saved, reloaded and re-evaluated — plus every
//! refusal arm the door owns, and the status badges an authored
//! reference can end up wearing.
//!
//! The fixture is the gallery-shaped workspace the GUI-4 suites use
//! (`common::asm`): part documents beside the assembly that pins them.
//! What is new here is that the assembly under test is authored BY
//! this crate's operations rather than assembled by the fixture, which
//! is the whole subject.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use std::path::{Path, PathBuf};

use common::asm;
use pncad::document::{Doc, DocumentId, Node, NodeStanding, RecipeNodeId, SlotId};
use pncad::geom_core::Tol;
use pncad::workspace::Workspace;
use viewer::display::{AdmissionFault, DisplayFault};
use viewer::nodes::{self, RowStatus};
use viewer::parts::{PartChooser, PartEntry, Reach, Standing, StoreRead};
use viewer::recourse::Offer;
use viewer::session::{DocSession, Refusal, SessionOp};

/// A session over a NEW empty document, saved into the bench's
/// directory — which is what gives it a resolver, and therefore a
/// catalogue.
fn authored_session(bench: &asm::Bench, label: &str, tol: Tol) -> (DocSession, PathBuf) {
    let mut session = DocSession::inline(Doc::empty_derived(label, tol), tol);
    let path = bench.dir.join(format!("{label}.pncad"));
    let outcome = session.perform(SessionOp::Save(path.clone()));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    (session, path)
}

/// The instance's node, as the document holds it.
fn instance_of(session: &DocSession, node: RecipeNodeId) -> (pncad::document::DocRef, bool) {
    match session.doc().node(node) {
        Some(Node::InstantiatePart {
            doc_ref, interface, ..
        }) => (*doc_ref, interface.is_empty()),
        other => panic!("node {} should be an instance, got {other:?}", node.0),
    }
}

/// Whether the instance stands by the identity bundle the place
/// gesture writes (no mate, the constant `0` on every freedom) in the
/// space it is placed into: the insert door's own placement (A11 (2)).
fn at_origin(session: &DocSession, node: RecipeNodeId) -> bool {
    common::solve(session, session.doc(), Tol::witness())
        .relative(node)
        .is_some_and(|at| at.is_identity_bits())
}

/// **`instance` added to the product** through the one door
/// ([`SessionOp::AddToProduct`]), landed: the outcome's edits.
fn add_to_product(session: &mut DocSession, instance: RecipeNodeId) -> usize {
    let outcome = session.perform(SessionOp::AddToProduct {
        node: instance,
        body: None,
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    outcome.committed.len()
}

// --- the acceptance ------------------------------------------------

#[test]
fn an_assembly_authored_into_a_directory_of_parts_round_trips() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-author", tol);
    let (mut session, path) = authored_session(&bench, "gauth3-authored", tol);

    let post_i = common::instance_in(&mut session, bench.post.id);
    let shelf_i = common::instance_in(&mut session, bench.shelf.id);

    // What the door authored: the store's CURRENT version of each
    // part, an empty interface record (an authored instance crosses no
    // split seam), and the place gesture's mate and values at the
    // identity — A11 (2)'s insert at the origin.
    let (post_ref, post_interface) = instance_of(&session, post_i);
    assert_eq!(
        post_ref, bench.post,
        "the minted reference pins the store's current content"
    );
    assert!(post_interface, "an authored instance crosses no seam");
    let (shelf_ref, shelf_interface) = instance_of(&session, shelf_i);
    assert_eq!(shelf_ref, bench.shelf);
    assert!(shelf_interface);
    // And each lands in a space of its own by the same action: an
    // instance is a placement of its own, and nothing else copies it.
    let doc = session.committed_doc();
    assert_eq!(
        doc.placements(),
        [post_i, shelf_i],
        "both instances are drawn, each its own placement"
    );
    let spaces = [post_i, shelf_i].map(|i| doc.node_space(i));
    assert!(
        spaces[0] != spaces[1] && !spaces.contains(&Some(pncad::document::VarId::WORLD)),
        "each in a fresh space of its own: {spaces:?}"
    );
    assert!(
        [post_i, shelf_i].iter().all(|&i| at_origin(&session, i)),
        "AddInstance places each instance at the identity of its space"
    );

    // The instances evaluate: the references resolve through the
    // directory rule, with no faults on any row.
    assert!(
        !nodes::has_faults(&session.node_rows()),
        "the authored instances resolve: {:?}",
        session.node_rows()
    );

    // The three shipped GUI-4 tools this door exists to feed, on an
    // instance it authored: hide, the free-move probe, and the mate.
    let hidden = session.perform(SessionOp::SetBodyOn {
        node: post_i,
        on: false,
    });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    assert!(!session.toggles().body_on(post_i));
    let shown = session.perform(SessionOp::SetBodyOn {
        node: post_i,
        on: true,
    });
    assert!(shown.refusal.is_none(), "{:?}", shown.refusal);

    // Free-move: an authored instance is drawn in a space of its own,
    // which the probe moves (DI5).
    let begun = session.perform(SessionOp::BeginFreeMove { node: shelf_i });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    let cancelled = session.perform(SessionOp::CancelFreeMove);
    assert!(cancelled.refusal.is_none(), "{:?}", cancelled.refusal);

    // The shelf added to the product: nothing in its space reads its
    // copy, so the door re-targets it into the world, deletes the space
    // its insert minted and sets the product to it, in one action. The
    // probe, which moves another shown space, then refuses it typed.
    let minted = session.committed_doc().node_space(shelf_i);
    assert_eq!(
        add_to_product(&mut session, shelf_i),
        3,
        "the re-target, the minted space's delete, and the product slot"
    );
    let doc = session.committed_doc();
    assert_eq!(doc.node_space(shelf_i), Some(pncad::document::VarId::WORLD));
    assert!(
        minted.and_then(|space| doc.defined_by(space)).is_none(),
        "the space the insert minted is gone with the copy it held"
    );
    assert_eq!(viewer::world::product_reads(doc), doc.outputs(shelf_i));
    let probe = |session: &mut DocSession| {
        let outcome = session.perform(SessionOp::BeginFreeMove { node: shelf_i });
        assert!(
            matches!(
                &outcome.refusal,
                Some(Refusal::Display(DisplayFault::Admission(
                    AdmissionFault::InTheWorld { node: instance }
                ))) if instance.id() == shelf_i
            ),
            "an authored instance stands in the world: {:?}",
            outcome.refusal
        );
        assert!(crate::common::asm::frame_of(session, shelf_i).is_none());
    };
    probe(&mut session);

    // The shipped placement editor's op takes them from here. A fresh instance
    // stands by the identity bundle, values and no mate: the mate moves
    // the post into the shelf's space, drops the values it fixes, and
    // the seat's values set the ones it leaves. The shelf stands at the
    // world's identity, so the values are measured from it.
    let seat = || {
        asm::seat_op_under(
            &bench,
            post_i,
            shelf_i,
            asm::seat_values_at(asm::SHELF_LENGTH / 2.0, [0.0; 3]),
        )
    };
    let outcome = common::perform_in_one_change(&mut session, seat());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(
        outcome.committed.len(),
        2,
        "the move into the shelf's space, and the bundle written whole with the mate and its \
         values"
    );
    session.pump();
    assert!(!nodes::has_faults(&session.node_rows()));
    // The same mate again joins the post's bundle, which the seat
    // already fixes: the door refuses it typed, overconstrained,
    // measuring nothing, and the document is as it was. A mate beyond
    // the pin is never dropped silently.
    let beyond = session.perform(seat());
    match beyond.refusal.as_ref() {
        Some(Refusal::Edit(error)) => assert!(
            matches!(
                error.as_ref(),
                pncad::document::EditError::MateRefused { fault, .. }
                    if matches!(
                        fault.as_ref(),
                        pncad::document::MateFault::Overconstrained { placement, .. }
                            if *placement == post_i
                    )
            ),
            "the post's bundle refuses the mate beyond its pin: {error:?}"
        ),
        other => panic!("the door refuses the mate beyond the pin, got {other:?}"),
    }
    session.pump();
    probe(&mut session);
    assert!(!nodes::has_faults(&session.node_rows()));
    // What the assembly makes: its two copies — the post, mated into
    // the world, is a world copy now, and the door adds it to the slot.
    assert_eq!(
        add_to_product(&mut session, post_i),
        2,
        "a `⊔` and the slot"
    );

    // Save, reload, re-evaluate: the same document, from the file.
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    let mut reopened = DocSession::inline(Doc::empty_derived("gauth3-reboot", tol), tol);
    let opened = reopened.perform(SessionOp::Open(path));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    reopened.pump();

    assert!(
        !nodes::has_faults(&reopened.node_rows()),
        "the reloaded assembly evaluates: {:?}",
        reopened.node_rows()
    );
    assert!(
        reopened.product_fault().is_none(),
        "{:?}",
        reopened.product_fault()
    );
    assert_eq!(instance_of(&reopened, post_i).0, bench.post);
    assert_eq!(instance_of(&reopened, shelf_i).0, bench.shelf);
    assert!(
        matches!(
            reopened.at_rest(),
            Some(viewer::session::AtRestBadge { .. })
        ),
        "the authored mate certifies at rest: {:?}",
        reopened.at_rest()
    );
}

// --- the refusal arms ----------------------------------------------

#[test]
fn a_session_with_no_backing_file_refuses_and_names_the_recourse() {
    let tol = Tol::witness();
    let session = DocSession::inline(Doc::empty_derived("gauth3-unsaved", tol), tol);

    // The catalogue: there is no directory to list.
    match PartChooser::opened(session.part_census()).offered() {
        Err(refusal @ Refusal::NoDocumentDirectory(_)) => {
            let said = refusal.to_string();
            assert!(
                said.contains("save it first")
                    && said.contains("parts are added from the folder this document is saved in"),
                "the refusal names the recourse the directory rule gives: {said}"
            );
        }
        other => panic!("an unsaved session has no catalogue, got {other:?}"),
    }

    // The chooser, opened past its greyed door, shows that refusal
    // where the list would be.
    let chooser = PartChooser::opened(session.part_census());
    assert!(chooser.dir().is_none());
    match chooser.offered() {
        Err(Refusal::NoDocumentDirectory(_)) => {}
        other => panic!("the chooser shows the refusal, got {other:?}"),
    }

    // And the op itself refuses, committing nothing.
    let mut session = session;
    let before = session.doc().ids().len();
    let outcome = session.perform(SessionOp::AddInstance {
        id: DocumentId::derive("gauth3-anything"),
    });
    assert!(outcome.committed.is_empty(), "nothing was committed");
    match outcome.refusal {
        Some(refusal @ Refusal::NoDocumentDirectory(_)) => {
            assert!(refusal.to_string().contains("save it first"));
        }
        other => panic!("expected the no-directory refusal, got {other:?}"),
    }
    assert_eq!(session.doc().ids().len(), before);
}

#[test]
fn the_catalogue_lists_the_directory_without_the_open_document() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-catalogue", tol);
    let (session, _) = authored_session(&bench, "gauth3-listing", tol);

    let entries = PartChooser::opened(session.part_census())
        .offered()
        .expect("the directory scans");
    let ids: Vec<DocumentId> = entries.iter().map(|entry| entry.id).collect();
    assert!(
        ids.contains(&bench.post.id) && ids.contains(&bench.shelf.id),
        "both parts are on offer: {ids:?}"
    );
    let open = session.doc().id();
    assert!(
        !ids.contains(&open),
        "the open document is not listed, since nothing makes it its own part: {ids:?}"
    );
    let post = entries
        .iter()
        .find(|entry| entry.id == bench.post.id)
        .expect("the post is listed");
    assert!(post.refusal().is_none(), "the post has a product: {post:?}");
    assert!(
        post.file_name().ends_with(".pncad"),
        "the chooser labels an entry by its file: {}",
        post.file_name()
    );
    assert_eq!(post.path.parent(), Some(bench.dir.as_path()));
}

#[test]
fn the_listing_is_ordered_by_file_name_not_by_identity() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-order", tol);
    let (session, _) = authored_session(&bench, "gauth3-order-asm", tol);

    let entries = PartChooser::opened(session.part_census())
        .offered()
        .expect("the directory scans");
    let names: Vec<String> = entries.iter().map(PartEntry::file_name).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(
        names, sorted,
        "a chooser is read by name; identity order is hash order"
    );
    assert!(entries.len() >= 3, "the bench's parts and the assemblies");
}

#[test]
fn a_gesture_in_flight_refuses_the_door() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-gesture", tol);
    // A PART document, opened from the same directory: it carries the
    // extrude whose distance a gesture can take hold of.
    let post_path = post_file(&bench);
    let mut session = DocSession::inline(Doc::empty_derived("gauth3-gesture-boot", tol), tol);
    let opened = session.perform(SessionOp::Open(post_path));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    session.pump();
    let extrude = *session
        .doc()
        .ids()
        .iter()
        .find(|&&id| matches!(session.doc().node(id), Some(Node::Extrude { .. })))
        .expect("the part has an extrude");

    let begun = session.perform(SessionOp::BeginGesture {
        node: extrude,
        slot: SlotId::Distance,
    });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);

    let outcome = session.perform(SessionOp::AddInstance { id: bench.shelf.id });
    assert!(outcome.committed.is_empty(), "mid-gesture, nothing lands");
    assert!(
        matches!(outcome.refusal, Some(Refusal::GestureInFlight)),
        "{:?}",
        outcome.refusal
    );
}

/// **An unreadable sibling is its own greyed row, in the scan's own
/// words, and the parts beside it stay addable**: the strict scan
/// refuses the folder (a write door's posture), the chooser's read sets
/// the file aside, lists it with the scan's `Header` refusal, and the
/// post inserts.
#[test]
fn an_unreadable_sibling_is_its_own_row_in_the_scans_own_words() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-header", tol);
    let (mut session, _) = authored_session(&bench, "gauth3-header-asm", tol);

    std::fs::write(
        bench.dir.join("not-really.pncad"),
        "this is not a document\n",
    )
    .expect("the junk file writes");
    let expected = Workspace::open(&bench.dir).expect_err("the strict scan refuses");
    assert!(
        matches!(expected, pncad::workspace::WorkspaceError::Header { .. }),
        "{expected:?}"
    );

    let reread = session.perform(SessionOp::ReadFolder);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);
    let chooser = PartChooser::opened(session.part_census());
    let entries = chooser.offered().expect("the listing reads past the file");
    assert!(
        entries
            .iter()
            .any(|entry| entry.id == bench.post.id && entry.refusal().is_none()),
        "the post is addable: {entries:?}"
    );
    let unread = chooser.unread();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].file_name(), "not-really.pncad");
    assert_eq!(unread[0].refusal().to_string(), expected.to_string());

    let outcome = session.perform(SessionOp::AddInstance { id: bench.post.id });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert!(
        !nodes::has_faults(&session.node_rows()),
        "the instance resolves past the file: {:?}",
        session.node_rows()
    );
}

#[test]
fn two_instances_of_one_part_insert_and_evaluate() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-twice", tol);
    let (mut session, _) = authored_session(&bench, "gauth3-twice-asm", tol);

    let first = common::instance_in(&mut session, bench.post.id);
    let second = common::instance_in(&mut session, bench.post.id);
    assert_ne!(first, second, "each insert mints its own node");
    assert_eq!(instance_of(&session, first).0, bench.post);
    assert_eq!(
        instance_of(&session, second).0,
        bench.post,
        "one part, two instances, one reference value"
    );
    assert!(
        !nodes::has_faults(&session.node_rows()),
        "both resolve: {:?}",
        session.node_rows()
    );
}

#[test]
fn a_directory_that_lost_the_open_documents_own_file_lists_nothing() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-vanished-dir", tol);
    let (mut session, path) = authored_session(&bench, "gauth3-vanished-asm", tol);

    // The only state that reaches the chooser's empty arm: a scan that
    // succeeds and finds nothing, which needs even the open document's
    // own file to have gone.
    for entry in std::fs::read_dir(&bench.dir).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        if entry.path().extension().is_some_and(|ext| ext == "pncad") {
            std::fs::remove_file(entry.path()).expect("the document is removed");
        }
    }
    assert!(!path.exists(), "the session's own file is gone too");
    let reread = session.perform(SessionOp::Reevaluate);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);

    let entries = PartChooser::opened(session.part_census())
        .offered()
        .expect("an empty directory scans");
    assert!(
        entries.is_empty(),
        "nothing on offer, not even the open document: {entries:?}"
    );
    let chooser = PartChooser::opened(session.part_census());
    assert_eq!(chooser.offered().expect("the scan succeeds").len(), 0);
}

#[test]
fn a_document_refuses_to_instantiate_itself() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-self", tol);
    let (mut session, _) = authored_session(&bench, "gauth3-selfref", tol);
    let own = session.doc().id();
    let before = session.doc().ids().len();

    let outcome = session.perform(SessionOp::AddInstance { id: own });
    assert!(outcome.committed.is_empty());
    match outcome.refusal {
        Some(Refusal::SelfInstance { id }) => assert_eq!(id, own),
        other => panic!("expected the self-instance refusal, got {other:?}"),
    }
    assert_eq!(session.doc().ids().len(), before, "nothing was inserted");
}

#[test]
fn an_id_the_directory_does_not_hold_refuses_in_the_stores_own_words() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-unknown", tol);
    let (mut session, _) = authored_session(&bench, "gauth3-unknown-asm", tol);
    let absent = DocumentId::derive("gauth3-no-such-part");

    let outcome = session.perform(SessionOp::AddInstance { id: absent });
    assert!(outcome.committed.is_empty());
    match outcome.refusal {
        Some(Refusal::Workspace(error)) => {
            let expected = Workspace::open(&bench.dir)
                .expect("the directory scans")
                .head(absent, tol)
                .map(|(_, pin)| pin)
                .expect_err("no such document");
            assert_eq!(
                error.to_string(),
                expected.to_string(),
                "the store's own sentence, verbatim"
            );
        }
        other => panic!("expected the store's refusal, got {other:?}"),
    }
}

#[test]
fn a_duplicate_id_refuses_at_the_chooser_and_at_the_op() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-duplicate", tol);
    let (mut session, _) = authored_session(&bench, "gauth3-duplicate-asm", tol);

    // The #1117 shape: a COPY of a part beside the original, so two
    // files claim one identity and the store refuses the whole scan.
    let post_path = Workspace::open(&bench.dir)
        .expect("the directory scans")
        .documents()
        .get(&bench.post.id)
        .expect("the post is stored")
        .clone();
    std::fs::copy(&post_path, bench.dir.join("a-copy-of-the-post.pncad")).expect("the copy writes");
    let expected = Workspace::open(&bench.dir).expect_err("two files, one id");
    assert!(
        matches!(
            expected,
            pncad::workspace::WorkspaceError::DuplicateId { .. }
        ),
        "{expected:?}"
    );

    // At the chooser, once the folder is re-read: no list, the store's
    // sentence in its place.
    let reread = session.perform(SessionOp::Reevaluate);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);
    let chooser = PartChooser::opened(session.part_census());
    match chooser.offered() {
        Err(refusal @ Refusal::Workspace(_)) => {
            assert_eq!(refusal.to_string(), expected.to_string());
        }
        other => panic!("the chooser shows the scan's refusal, got {other:?}"),
    }

    // And at the op, which never reaches a pin.
    let outcome = session.perform(SessionOp::AddInstance { id: bench.shelf.id });
    assert!(outcome.committed.is_empty());
    match outcome.refusal {
        Some(refusal @ Refusal::Workspace(_)) => {
            assert_eq!(refusal.to_string(), expected.to_string());
        }
        other => panic!("expected the scan's refusal, got {other:?}"),
    }
}

/// **The chooser lists the session's read**: a part stored while it is
/// open is listed once the session re-reads its folder, and not before.
#[test]
fn the_chooser_lists_the_sessions_read_and_a_re_read_lists_the_folder_again() {
    let tol = Tol::witness();
    let bench = asm::bench("gauth3-snapshot", tol);
    let (mut session, _) = authored_session(&bench, "gauth3-snapshot-asm", tol);

    let mut chooser = PartChooser::opened(session.part_census());
    let before = chooser.offered().expect("the directory scans").len();
    assert_eq!(chooser.dir(), Some(bench.dir.as_path()));

    // A part arrives while the chooser is open.
    let extra = Doc::empty_derived("gauth3-latecomer", tol);
    let mut ws = Workspace::open(&bench.dir).expect("the directory scans");
    ws.create(&extra, &[], pncad::workspace::Missing::Refuse, tol)
        .expect("the latecomer stores");
    let open = session.committed_doc().id();
    chooser.follow(session.store_read(), open);
    assert_eq!(
        chooser.offered().expect("still the read").len(),
        before,
        "the listing is the session's read, taken before the part arrived"
    );

    let reread = session.perform(SessionOp::Reevaluate);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);
    chooser.follow(session.store_read(), open);
    let after = chooser.offered().expect("the directory scans");
    assert_eq!(after.len(), before + 1, "the re-read lists the latecomer");
    assert!(after.iter().any(|entry| entry.id == extra.id()));
}

// --- what an authored reference can end up badging -----------------
//
// The instantiate node's resolution refusals are the document layer's
// and render on the node rows GUI-3 built. These rows drive them
// from the AUTHORED path: an instance placed by the door above, whose
// part then moves, vanishes, or turns out to record another ε.

/// An assembly authored into the bench's directory holding one
/// instance of the post, saved.
fn one_instance(tag: &str, label: &str, tol: Tol) -> (asm::Bench, PathBuf, RecipeNodeId) {
    let bench = asm::bench(tag, tol);
    let (mut session, path) = authored_session(&bench, label, tol);
    let instance = common::instance_in(&mut session, bench.post.id);
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    (bench, path, instance)
}

/// The post document's save file inside the bench's directory.
fn post_file(bench: &asm::Bench) -> PathBuf {
    Workspace::open(&bench.dir)
        .expect("the directory scans")
        .documents()
        .get(&bench.post.id)
        .expect("the post is stored")
        .clone()
}

/// The referenced part gains a feature, written over its file past
/// every store door, in a folder whose store is gone, as a hand copy of
/// the documents alone would leave it: the version the assembly pins is
/// held nowhere, and A4's Cargo.lock semantics mean the assembly is NOT
/// retargeted.
fn move_the_posts_pin(bench: &asm::Bench, tol: Tol) {
    asm::drop_store(bench);
    let file = post_file(bench);
    let text = std::fs::read_to_string(&file).expect("the post reads");
    let loaded = pncad::document::load(&text, tol).expect("the post loads");
    let (edited, _) = common::square_profile(&loaded, 0.005, tol);
    let saved = pncad::document::save(&edited, tol).expect("the post serializes");
    std::fs::write(&file, saved).expect("the post rewrites");
}

/// The post document as a process at a different ε wrote it: one
/// process, one ε, so the seam refuses at resolution (A2).
fn record_another_epsilon(bench: &asm::Bench) {
    // Without its store, so the version the assembly pins is the
    // rewritten file's alone.
    asm::drop_store(bench);
    // **Editing the saved text is the only door, and this is why.** ε
    // is a process-global commitment: a document records the ε of the
    // process that authored it, `Tol` cannot be re-witnessed at a
    // second value inside one test binary, and neither the save door
    // nor the workspace's write side takes an ε to write. The kernel's
    // own ε-seam rows reach this state through a stub resolver, which
    // this suite cannot use — the resolver under test is the real one
    // over a real directory.
    //
    // The mechanism is `doc_io`'s: find the ε LINE by its field name
    // (not by a byte offset into the file), and assert there is
    // exactly one, so a format change fails the row loudly instead of
    // quietly editing the wrong number.
    let file = post_file(bench);
    let text = std::fs::read_to_string(&file).expect("the post reads");
    let is_epsilon = |line: &&str| line.trim_start().starts_with("\"epsilon\":");
    assert_eq!(
        text.lines().filter(is_epsilon).count(),
        1,
        "a saved document records exactly one ε"
    );
    let line = text.lines().find(is_epsilon).expect("checked above");
    let recorded: f64 = line
        .trim_start()
        .trim_start_matches("\"epsilon\":")
        .trim()
        .trim_end_matches(',')
        .parse()
        .expect("the ε field is a number");
    let doubled = format!("  \"epsilon\": {:e},", recorded * 2.0);
    let mut text: String = text
        .lines()
        .map(|l| if is_epsilon(&l) { doubled.as_str() } else { l })
        .collect::<Vec<&str>>()
        .join("\n");
    text.push('\n');
    std::fs::write(&file, &text).expect("the post rewrites");
}

/// Open `path` fresh and answer the instance row's FAILED badge
/// message, having first checked it is the evaluation's own payload
/// rendering rather than a sentence the graph composed.
fn failed_badge(path: &Path, node: RecipeNodeId, tol: Tol) -> String {
    let mut session = DocSession::inline(Doc::empty_derived("gauth3-badge-boot", tol), tol);
    let opened = session.perform(SessionOp::Open(path.to_path_buf()));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    session.pump();
    let rows = session.node_rows();
    let row = common::row_of(&rows, node);
    let message = match &row.status {
        RowStatus::Failed { failure, .. } => failure.line.to_string(),
        other => panic!("expected the instance to fail, got {other:?}"),
    };
    assert_eq!(row.status.badge(), "FAILED");
    let evaluation = session.evaluation().expect("a result landed");
    let (Err(NodeStanding::Failed { .. }), Some(error)) =
        (evaluation.usable(node), evaluation.node_error(node))
    else {
        panic!("the evaluation should report the instance as failed");
    };
    assert_eq!(
        message,
        error.spoken(session.committed_doc(), evaluation),
        "the badge is the payload's own rendering"
    );
    message
}

#[test]
fn an_authored_instance_whose_pinned_version_is_not_held_badges_it() {
    let tol = Tol::witness();
    let (bench, path, instance) = one_instance("gauth3-pin", "gauth3-pin-asm", tol);
    move_the_posts_pin(&bench, tol);

    let message = failed_badge(&path, instance, tol);
    assert!(
        message.contains("the referenced version is not held"),
        "the fault is classified as a version not held: {message}"
    );
    assert!(
        message.contains(pncad::workspace::NOT_HELD_RECOURSE),
        "and the badge carries the store's recourse: {message}"
    );
}

#[test]
fn an_authored_instance_whose_part_vanished_badges_unresolved() {
    let tol = Tol::witness();
    let (bench, path, instance) = one_instance("gauth3-gone", "gauth3-gone-asm", tol);
    asm::drop_store(&bench);
    std::fs::remove_file(post_file(&bench)).expect("the post is removed");

    let message = failed_badge(&path, instance, tol);
    assert!(
        message.contains("the reference did not resolve"),
        "{message}"
    );
    assert!(
        message.contains(&bench.post.id.to_string()),
        "the store's sentence names the id it could not find: {message}"
    );
}

#[test]
fn an_authored_instance_whose_part_records_another_epsilon_badges_the_seam() {
    let tol = Tol::witness();
    let (bench, path, instance) = one_instance("gauth3-eps", "gauth3-eps-asm", tol);
    record_another_epsilon(&bench);

    let message = failed_badge(&path, instance, tol);
    assert!(
        message.contains("recorded tolerance disagrees with this process's"),
        "{message}"
    );
}

/// **Every badge a part that does not resolve wears meets the refusal
/// standard** (`test_utils::refusal::problems`), on the store's own
/// sentences through this crate's resolver: the part's file gone, its
/// pin moved, its ε another process's, and the assembly held in memory
/// with no file, which `docio::NoFile` refuses. The ids and pins each prints are
/// admitted span by span, filed with their owner.
#[test]
fn every_unresolved_part_badge_meets_the_refusal_standard() {
    use test_utils::refusal::{Admission, problems_admitting};
    const HEX: &str = "work/doctail/part-refusals-name-documents-by-hex-id.md";
    let tol = Tol::witness();
    let mut rows: Vec<(&str, String, Vec<String>)> = Vec::new();

    // Each recourse a door can be seen to honour is followed: the
    // part's file put back, and the held assembly saved beside its
    // parts, each resolves.
    let (bench, path, instance) = one_instance("std-gone", "std-gone-asm", tol);
    asm::drop_store(&bench);
    let file = post_file(&bench);
    let kept = std::fs::read_to_string(&file).expect("the post reads");
    std::fs::remove_file(&file).expect("the post is removed");
    rows.push((
        "Part/Unresolved(Unresolved)",
        failed_badge(&path, instance, tol),
        vec![bench.post.id.to_string()],
    ));
    std::fs::write(&file, kept).expect("the post is put back");
    let mut back = DocSession::inline(Doc::empty_derived("std-gone-back", tol), tol);
    assert!(
        back.perform(SessionOp::Open(path.clone()))
            .refusal
            .is_none()
    );
    back.pump();
    assert_eq!(
        common::status_of(&back.node_rows(), instance),
        RowStatus::Ok,
        "the part's file put back in the store's directory resolves"
    );

    let (bench, path, instance) = one_instance("std-pin", "std-pin-asm", tol);
    move_the_posts_pin(&bench, tol);
    let moved = Workspace::open(&bench.dir)
        .expect("the directory scans")
        .head(bench.post.id, tol)
        .map(|(_, pin)| pin)
        .expect("the moved post pins");
    rows.push((
        "Part/Unresolved(NotHeld)",
        failed_badge(&path, instance, tol),
        vec![
            bench.post.id.to_string(),
            bench.post.pin.to_string(),
            moved.to_string(),
        ],
    ));

    let (bench, path, instance) = one_instance("std-eps", "std-eps-asm", tol);
    record_another_epsilon(&bench);
    rows.push((
        "Part/Unresolved(EpsilonSeam)",
        failed_badge(&path, instance, tol),
        vec![bench.post.id.to_string()],
    ));

    // Saved over its own file: a second file would claim the same id,
    // which the store's scan refuses.
    let (_bench, path, instance) = one_instance("std-none", "std-none-asm", tol);
    let held = viewer::docio::open(&path, tol)
        .expect("the assembly opens")
        .0;
    let mut session = DocSession::inline(held.doc().clone(), tol);
    session.pump();
    let none = match &common::status_of(&session.node_rows(), instance) {
        RowStatus::Failed { failure, .. } => failure.line.to_string(),
        other => panic!("an instance with no file fails, got {other:?}"),
    };
    assert!(
        none.contains("Recourse: save it beside its parts"),
        "the recourse followed below: {none}"
    );
    rows.push(("Part/Unresolved(NoFile)", none, Vec::new()));
    assert!(
        session
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_none()
    );
    session.pump();
    assert_eq!(
        common::status_of(&session.node_rows(), instance),
        RowStatus::Ok,
        "saved beside its parts, the assembly evaluates over their store"
    );

    let mut problems = Vec::new();
    for (name, text, spans) in &rows {
        eprintln!("MEASURE {} {name}: {text}", text.split_whitespace().count());
        let admissions: Vec<Admission<'_>> = spans
            .iter()
            .map(|span| Admission {
                row: name,
                span,
                filed: HEX,
            })
            .collect();
        problems.extend(problems_admitting(name, text, &[], false, &admissions));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// --- accepting a part's updated version ----------------------------
//
// The bench holds two instances of the post and one of the shelf, so
// moving the post's pin gives one part with two refusing sites beside
// one that still resolves. These sessions are opened AFTER the move, so
// the posts refuse; the in-session row below moves it under an open
// session, where the memo keeps drawing them.

/// The bench, its post moved on disk, opened fresh.
fn bench_with_the_post_moved(tag: &str, tol: Tol) -> (asm::Bench, DocSession) {
    let bench = asm::bench(tag, tol);
    move_the_posts_pin(&bench, tol);
    let session = asm::open_bench(&bench, tol);
    (bench, session)
}

/// The row `node` draws on.
fn row_of(session: &DocSession, node: RecipeNodeId) -> nodes::NodeRow {
    common::row_of(&session.node_rows(), node).clone()
}

/// **Offer → accept → one undo**, on the real session over the bench's
/// directory. Red if an instance whose version is not held offers nothing, or an
/// offer names another part or file; if the resolving shelf offers
/// anything; if accepting commits anything but `update_to_store`'s
/// edits, or as more than one history step; if the posts do not then
/// evaluate; or if one undo does not bring back the document, the
/// refusal and the offer.
#[test]
fn an_unheld_instance_offers_the_accept_and_accepting_is_one_undo() {
    let tol = Tol::witness();
    let (bench, mut session) = bench_with_the_post_moved("auth15-accept", tol);
    let post_file_name = post_file(&bench)
        .file_name()
        .expect("the post's file has a name")
        .to_string_lossy()
        .into_owned();

    let offered = |session: &DocSession| {
        [bench.post_a, bench.post_b].map(|post| {
            let row = row_of(session, post);
            assert_eq!(row.status.badge(), "FAILED", "the post refuses: {row:?}");
            let [viewer::recourse::Offer::Commit(offer)] = &row.offers[..] else {
                panic!("an instance whose version is not held offers the accept alone: {row:?}")
            };
            assert!(
                matches!(offer.op, SessionOp::AcceptPartVersion { id } if id == bench.post.id),
                "the accept names the post: {:?}",
                offer.op
            );
            (**offer).clone()
        })
    };
    let [offer, other] = offered(&session);
    assert_eq!(offer, other, "both sites of one part offer one accept");
    assert!(
        offer.label.contains(&post_file_name),
        "the control names the post's file: {}",
        offer.label
    );
    let shelf = row_of(&session, bench.shelf_i);
    assert_eq!(shelf.status, RowStatus::Ok, "the shelf still resolves");
    assert!(
        shelf.offers.is_empty(),
        "a resolving instance offers nothing"
    );

    let before = session.committed_doc().clone();
    let steps = session.history().len();
    let kernel = pncad::workspace::update_to_store(
        &before,
        bench.post.id,
        &Workspace::open(&bench.dir).expect("the directory scans"),
        tol,
    )
    .expect("the store holds a newer post");
    assert_eq!(kernel.len(), 2, "the premise: one edit per post instance");

    let outcome = session.perform(offer.op.clone());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(
        outcome.committed, kernel,
        "accepting commits the kernel's edits, in its order"
    );
    assert_eq!(session.history().len(), steps + 1, "as one action");
    // Until the accept's own run lands, the rows are the old run's, and
    // an offer read off them would be the edit just made, offered again.
    let unlanded = session.node_rows();
    assert_eq!(row_of(&session, bench.post_a).status.badge(), "FAILED");
    assert!(
        unlanded.iter().all(|row| row.offers.is_empty()),
        "no offer stands while the accept's run is outstanding: {unlanded:?}"
    );
    session.pump();
    let rows = session.node_rows();
    assert!(
        !nodes::has_faults(&rows),
        "the posts now evaluate: {rows:?}"
    );
    assert!(
        rows.iter().all(|row| row.offers.is_empty()),
        "and nothing offers any more"
    );

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(
        session.committed_doc().bit_eq(&before),
        "one undo restores the old pins"
    );
    session.pump();
    let [again, _] = offered(&session);
    assert_eq!(again, offer, "and with them the refusal and its offer");
}

/// **What the store answers is said as-is**: accepting when every
/// reference already holds the store's version, and after the part's
/// file has gone from under an offer. Red if either commits, or if the
/// status line says anything but the kernel's own refusal; and red if
/// an instance whose file is gone offers the accept.
#[test]
fn accepting_with_no_newer_version_or_no_file_says_the_kernels_refusal() {
    let tol = Tol::witness();
    let said = |session: &mut DocSession, bench: &asm::Bench| {
        let before = session.committed_doc().clone();
        let steps = session.history().len();
        let refusal = session
            .perform(SessionOp::AcceptPartVersion { id: bench.post.id })
            .refusal
            .expect("the accept refuses");
        assert!(session.committed_doc().bit_eq(&before), "commits nothing");
        assert_eq!(session.history().len(), steps, "and records no step");
        let kernel = pncad::workspace::update_to_store(
            &before,
            bench.post.id,
            &Workspace::open(&bench.dir).expect("the directory scans"),
            tol,
        )
        .expect_err("the kernel refuses too");
        assert_eq!(
            viewer::frame::refusal_message_untargeted(&refusal).text(),
            kernel.to_string(),
            "the status line is the kernel's sentence"
        );
        kernel
    };

    // Every reference already names the store's version.
    let bench = asm::bench("auth15-current", tol);
    let mut session = asm::open_bench(&bench, tol);
    assert!(
        session.node_rows().iter().all(|row| row.offers.is_empty()),
        "a resolving assembly offers nothing"
    );
    let kernel = said(&mut session, &bench);
    assert!(
        matches!(
            kernel,
            pncad::workspace::WorkspaceError::Update {
                error: pncad::document::UpdateError::AlreadyPinned { .. }
            }
        ),
        "{kernel:?}"
    );

    // An offer drawn, then its part's file removed: the accept reads
    // the folder, which holds no post now.
    let (bench, mut session) = bench_with_the_post_moved("auth15-gone", tol);
    assert!(!row_of(&session, bench.post_a).offers.is_empty());
    std::fs::remove_file(post_file(&bench)).expect("the post is removed");
    let kernel = said(&mut session, &bench);
    assert!(
        matches!(kernel, pncad::workspace::WorkspaceError::UnknownId { .. }),
        "{kernel:?}"
    );
    // Opened now, the instance does not resolve at all, and no version
    // of a part with no file is on offer.
    let reopened = asm::open_bench(&bench, tol);
    let gone = row_of(&reopened, bench.post_a);
    assert_eq!(gone.status.badge(), "FAILED");
    assert!(gone.offers.is_empty(), "a missing part offers nothing");
}

/// **The accept is computed against the committed document, not the
/// landed one.** One post instance is deleted and the accept performed
/// before either run lands: the landed run still holds both posts, the
/// committed document one. Red if the accept elaborates over the landed
/// document (two edits, one naming a deleted node); if the assembly
/// does not then evaluate; or if one undo takes back more than the
/// accept.
#[test]
fn the_accept_reads_the_committed_document_before_its_run_lands() {
    let tol = Tol::witness();
    let (bench, mut session) = bench_with_the_post_moved("auth15-committed", tol);
    let deleted = session.perform(SessionOp::DeleteNode { node: bench.post_b });
    assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
    let after_delete = session.committed_doc().clone();
    let steps = session.history().len();

    let outcome = session.perform(SessionOp::AcceptPartVersion { id: bench.post.id });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let kernel = pncad::workspace::update_to_store(
        &after_delete,
        bench.post.id,
        &Workspace::open(&bench.dir).expect("the directory scans"),
        tol,
    )
    .expect("the store holds a newer post");
    assert_eq!(
        outcome.committed.len(),
        1,
        "one post instance is left to move: {:?}",
        outcome.committed
    );
    assert_eq!(
        outcome.committed, kernel,
        "the kernel's edits, as committed"
    );
    assert_eq!(session.history().len(), steps + 1, "as one action");

    session.pump();
    let rows = session.node_rows();
    assert!(
        !nodes::has_faults(&rows),
        "the assembly evaluates: {rows:?}"
    );

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(
        session.committed_doc().bit_eq(&after_delete),
        "one undo takes back the accept and leaves the delete"
    );
}

/// **A part re-saved while its assembly is open is offered at the
/// re-read, and stays drawn** (`document-seam-no-in-session-change-detection`):
/// the post is re-saved through a second handle on the folder while the
/// bench is open. Red if anything is offered before the re-read; if after
/// `Reevaluate` a post stops drawing, is not marked behind, or does not
/// offer the accept of the post; if the shelf offers anything; if the
/// accept does not move both pins onto the head as one undoable step; or
/// if one undo does not bring the offer back.
#[test]
fn a_part_re_saved_while_open_is_offered_at_the_re_read_and_stays_drawn() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-heads-offer", tol);
    let mut session = asm::open_bench(&bench, tol);
    let posts = [bench.post_a, bench.post_b];
    let quiet = |session: &DocSession, when: &str| {
        let rows = session.node_rows();
        assert!(
            !nodes::has_faults(&rows),
            "{when}: every instance draws: {rows:?}"
        );
        for post in posts {
            let row = row_of(session, post);
            assert_eq!(
                row.standing,
                Some(Standing::Current),
                "{when}: the post is current: {row:?}"
            );
            assert!(row.offers.is_empty(), "{when}: nothing offered: {row:?}");
        }
    };
    quiet(&session, "opened");

    move_the_posts_pin(&bench, tol);
    quiet(&session, "re-saved, not yet re-read");

    let reread = session.perform(SessionOp::Reevaluate);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);
    session.pump();
    let head = Workspace::open(&bench.dir)
        .expect("the directory scans")
        .head(bench.post.id, tol)
        .map(|(_, pin)| pin)
        .expect("the post loads");
    assert_ne!(head, bench.post.pin, "the premise: the post's head moved");
    let mut offered = Vec::new();
    for post in posts {
        let row = row_of(&session, post);
        assert_eq!(row.status, RowStatus::Ok, "the post stays drawn: {row:?}");
        assert_eq!(row.standing, Some(Standing::Behind), "{row:?}");
        assert_eq!(
            row.standing.and_then(Standing::badge),
            Some(Standing::ANOTHER_VERSION),
            "the row says its file holds another version"
        );
        let [Offer::Commit(offer)] = &row.offers[..] else {
            panic!("a post behind its head offers the accept alone: {row:?}")
        };
        assert_eq!(offer.op, SessionOp::AcceptPartVersion { id: bench.post.id });
        offered.push((**offer).clone());
    }
    let shelf = row_of(&session, bench.shelf_i);
    assert_eq!(shelf.standing, Some(Standing::Current), "{shelf:?}");
    assert!(
        shelf.offers.is_empty(),
        "the shelf offers nothing: {shelf:?}"
    );

    let before = session.committed_doc().clone();
    let steps = session.history().len();
    let accepted = session.perform(offered[0].op.clone());
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    assert_eq!(session.history().len(), steps + 1, "as one action");
    session.pump();
    for post in posts {
        assert_eq!(instance_of(&session, post).0.pin, head, "the pin moved");
    }
    quiet(&session, "accepted");

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(
        session.committed_doc().bit_eq(&before),
        "one undo restores the old pins"
    );
    session.pump();
    for post in posts {
        let row = row_of(&session, post);
        assert_eq!(row.standing, Some(Standing::Behind), "{row:?}");
        assert!(
            matches!(&row.offers[..], [Offer::Commit(offer)] if offer.op == offered[0].op),
            "and the offer is back: {row:?}"
        );
    }
}

// --- the read, against everything that reads the folder later ------
//
// The session reads its folder once at a time; the evaluation resolves
// a reference whenever the memo cannot serve it, which can be later than
// the read. These rows move the post's file from outside the session
// and then reach a resolution by every route that re-resolves, and hold
// the session to one rule: what the rows say agrees with itself.

/// **The standing each of `posts` reads**, held to the one rule no
/// row may break: an instance that fails on its pin reads behind.
fn standings(session: &DocSession, posts: &[RecipeNodeId]) -> Vec<Option<Standing>> {
    let evaluation = session.evaluation().expect("a run landed");
    posts
        .iter()
        .map(|&post| {
            let row = row_of(session, post);
            if nodes::own_error(post, evaluation).is_some_and(|error| error.kind.fails_on_its_pin())
            {
                assert_eq!(
                    row.standing,
                    Some(Standing::Behind),
                    "a pin that does not hold reads behind: {row:?}"
                );
            }
            row.standing
        })
        .collect()
}

/// Whether `post`'s row offers the post's accept, and nothing else.
fn offers_the_accept(session: &DocSession, bench: &asm::Bench, post: RecipeNodeId) -> bool {
    matches!(
        &row_of(session, post).offers[..],
        [Offer::Commit(offer)] if offer.op == SessionOp::AcceptPartVersion { id: bench.post.id }
    )
}

/// The head the post's file holds now.
fn the_posts_head(bench: &asm::Bench, tol: Tol) -> pncad::document::ContentPin {
    Workspace::open(&bench.dir)
        .expect("the directory scans")
        .head(bench.post.id, tol)
        .map(|(_, pin)| pin)
        .expect("the post loads")
}

/// **An outside save under deleted instances is offered when their undo
/// lands**: both posts deleted, the post re-saved from outside, both
/// deletes undone. The restored posts stand on the version they pin, whose
/// build the session holds still. Red if they do not read behind the file
/// and offer the accept, or if accepting does not resolve them.
#[test]
fn an_outside_save_under_deleted_instances_is_offered_when_their_undo_lands() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-undo-delete", tol);
    let mut session = asm::open_bench(&bench, tol);
    let posts = [bench.post_a, bench.post_b];
    for post in [bench.post_b, bench.post_a] {
        let deleted = session.perform(SessionOp::DeleteNode { node: post });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
        session.pump();
    }
    move_the_posts_pin(&bench, tol);
    for _ in 0..2 {
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        session.pump();
    }
    for post in posts {
        assert_eq!(
            row_of(&session, post).status.badge(),
            "ok",
            "the version it pins is held"
        );
        assert!(
            offers_the_accept(&session, &bench, post),
            "the accept is offered"
        );
    }
    assert_eq!(standings(&session, &posts), [Some(Standing::Behind); 2]);
    let accepted = session.perform(SessionOp::AcceptPartVersion { id: bench.post.id });
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    session.pump();
    assert!(
        !nodes::has_faults(&session.node_rows()),
        "the posts resolve"
    );
    assert_eq!(standings(&session, &posts), [Some(Standing::Current); 2]);
}

/// **A part the read never looked at is read when its instances come
/// back**: both posts deleted, the folder read again while the post's
/// file is out of it (a read looks at every document its folder holds),
/// the file put back, both deletes undone. Red if the restored posts
/// read no standing, which is what the read taken without them says.
#[test]
fn instances_restored_after_a_read_without_them_are_read_again() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-unlooked", tol);
    let mut session = asm::open_bench(&bench, tol);
    let posts = [bench.post_a, bench.post_b];
    for post in [bench.post_b, bench.post_a] {
        let deleted = session.perform(SessionOp::DeleteNode { node: post });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
        session.pump();
    }
    let file = post_file(&bench);
    let aside = bench.dir.with_extension("post-aside");
    std::fs::rename(&file, &aside).expect("the post's file moves out");
    let reread = session.perform(SessionOp::ReadFolder);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);
    assert!(
        !session.store_read().looked_at(bench.post.id),
        "the premise: the read holds nothing of the post"
    );
    std::fs::rename(&aside, &file).expect("the post's file moves back");
    for _ in 0..2 {
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        session.pump();
    }
    assert_eq!(standings(&session, &posts), [Some(Standing::Current); 2]);
}

/// **An instance added after an outside save pins the file's version**:
/// adding reads the folder, so the new instance pins the head the file
/// holds, and the two placed before read behind it. Red if the new
/// instance pins anything else, if the three do not read behind, behind
/// and current, or if accepting does not move all three onto it.
#[test]
fn an_instance_added_after_an_outside_save_pins_the_files_version() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-add-after", tol);
    let mut session = asm::open_bench(&bench, tol);
    move_the_posts_pin(&bench, tol);
    let head = the_posts_head(&bench, tol);
    assert_ne!(head, bench.post.pin, "the premise");
    let third = common::instance_in(&mut session, bench.post.id);
    let posts = [bench.post_a, bench.post_b, third];
    assert_eq!(
        instance_of(&session, third).0.pin,
        head,
        "the file's version"
    );
    assert_eq!(
        standings(&session, &posts),
        [
            Some(Standing::Behind),
            Some(Standing::Behind),
            Some(Standing::Current)
        ]
    );

    let accepted = session.perform(SessionOp::AcceptPartVersion { id: bench.post.id });
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    session.pump();
    for post in posts {
        assert_eq!(
            instance_of(&session, post).0.pin,
            head,
            "onto the file's version"
        );
    }
    assert!(!nodes::has_faults(&session.node_rows()));
    assert_eq!(standings(&session, &posts), [Some(Standing::Current); 3]);
}

/// **An accept made after a second outside save moves onto the file's
/// version, in one step**: the read offered the first re-save, the file
/// has moved again, and the accept reads the folder before it acts.
/// Red if the accept moves anywhere but the file's version now, takes
/// more than one history step, or leaves a post unresolved or behind.
#[test]
fn an_accept_after_a_second_outside_save_moves_onto_the_files_version() {
    let tol = Tol::witness();
    let (bench, mut session) = bench_with_the_post_moved("versions-accept-twice", tol);
    let posts = [bench.post_a, bench.post_b];
    move_the_post_again(&bench, tol);
    let head = the_posts_head(&bench, tol);
    let steps = session.history().len();
    let accepted = session.perform(SessionOp::AcceptPartVersion { id: bench.post.id });
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    session.pump();
    assert_eq!(session.history().len(), steps + 1, "one step");
    for post in posts {
        assert_eq!(
            instance_of(&session, post).0.pin,
            head,
            "onto the file's version"
        );
    }
    assert!(
        !nodes::has_faults(&session.node_rows()),
        "the posts resolve"
    );
    assert_eq!(standings(&session, &posts), [Some(Standing::Current); 2]);
}

/// **A redo that re-lands an accept after an outside save is offered the
/// newer version**: accepted, undone, the post re-saved again, redone.
/// Red if the posts do not read behind.
#[test]
fn a_redone_accept_after_an_outside_save_reads_behind() {
    let tol = Tol::witness();
    let (bench, mut session) = bench_with_the_post_moved("versions-redo-accept", tol);
    let posts = [bench.post_a, bench.post_b];
    for op in [
        SessionOp::AcceptPartVersion { id: bench.post.id },
        SessionOp::Undo,
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
    }
    move_the_post_again(&bench, tol);
    let redone = session.perform(SessionOp::Redo);
    assert!(redone.refusal.is_none(), "{:?}", redone.refusal);
    session.pump();
    assert_eq!(standings(&session, &posts), [Some(Standing::Behind); 2]);
    for post in posts {
        assert!(
            offers_the_accept(&session, &bench, post),
            "the accept is offered"
        );
    }
}

/// **A redo that re-lands an added instance after an outside save keeps
/// its pin, and reads one standing with the rest**: a third post placed,
/// undone, the post re-saved, redone, then the folder read. Red if the
/// redone instance pins anything but the version it was added at; if
/// the three read different standings; or if after the read they do not
/// all read behind.
#[test]
fn a_redone_instance_after_an_outside_save_keeps_its_pin() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-redo-add", tol);
    let mut session = asm::open_bench(&bench, tol);
    let third = common::instance_in(&mut session, bench.post.id);
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    move_the_posts_pin(&bench, tol);
    let redone = session.perform(SessionOp::Redo);
    assert!(redone.refusal.is_none(), "{:?}", redone.refusal);
    session.pump();
    let posts = [bench.post_a, bench.post_b, third];
    for post in posts {
        assert_eq!(
            instance_of(&session, post).0.pin,
            bench.post.pin,
            "the version it was added at"
        );
    }
    let read = standings(&session, &posts);
    assert!(read.iter().all(|standing| *standing == read[0]), "{read:?}");
    let reread = session.perform(SessionOp::ReadFolder);
    assert!(reread.refusal.is_none(), "{:?}", reread.refusal);
    assert_eq!(standings(&session, &posts), [Some(Standing::Behind); 3]);
}

/// The post re-saved once more, at another size than
/// [`move_the_posts_pin`]'s.
fn move_the_post_again(bench: &asm::Bench, tol: Tol) {
    resave_the_post_in(&bench.dir, bench.post.id, 0.007, tol);
}

/// The post document `id` in the folder `dir`, given a square profile
/// of side `size` and written over its file past every store door, as
/// [`move_the_posts_pin`] writes it: no store keeps the version the
/// file held.
fn resave_the_post_in(dir: &Path, id: DocumentId, size: f64, tol: Tol) {
    let ws = Workspace::open(dir).expect("the directory scans");
    let file = ws.documents().get(&id).expect("the post is stored").clone();
    let text = std::fs::read_to_string(&file).expect("the post reads");
    let loaded = pncad::document::load(&text, tol).expect("the post loads");
    let (edited, _) = common::square_profile(&loaded, size, tol);
    let saved = pncad::document::save(&edited, tol).expect("the post serializes");
    std::fs::write(&file, saved).expect("the post rewrites");
}

/// **A save into another folder reads that folder**: the bench's files
/// copied into a second folder whose post has moved on, and the open
/// assembly saved there, by Save and by Save as a new document. Red if
/// either leaves the posts reading the first folder (current, nothing
/// offered) rather than behind the second folder's post with the accept.
#[test]
fn a_save_into_a_folder_holding_another_version_reads_that_folder() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-save-elsewhere", tol);
    let posts = [bench.post_a, bench.post_b];
    for (tag, fork) in [("save", false), ("fork", true)] {
        let other = common::tempdir(&format!("versions-save-elsewhere-{tag}"));
        for entry in std::fs::read_dir(&bench.dir).expect("the bench reads") {
            let path = entry.expect("the entry reads").path();
            if path.extension().is_some_and(|ext| ext == "pncad") {
                let to = other.join(path.file_name().expect("a file"));
                std::fs::copy(&path, to).expect("the file copies");
            }
        }
        resave_the_post_in(&other, bench.post.id, 0.005, tol);
        let mut session = asm::open_bench(&bench, tol);
        assert_eq!(standings(&session, &posts), [Some(Standing::Current); 2]);
        let to = other.join(
            bench
                .asm_path
                .file_name()
                .expect("the assembly's file has a name"),
        );
        let op = if fork {
            SessionOp::SaveAsNewDocument(other.join("forked.pncad"))
        } else {
            SessionOp::Save(to)
        };
        let saved = session.perform(op);
        assert!(saved.refusal.is_none(), "{tag}: {:?}", saved.refusal);
        session.pump();
        assert_eq!(
            standings(&session, &posts),
            [Some(Standing::Behind); 2],
            "{tag}: the posts read the second folder's post"
        );
    }
}

/// **What one read of a folder holds** (`StoreRead::taken`): the head
/// of each part the open document references and, through a nested
/// assembly, each part that one references; the head of a document no
/// reference names where the read reaches the folder (the chooser's),
/// refused as a part where its product is empty, and none where it
/// reaches only the references (every other read's); and never the open document's own, even where
/// a part refers back to it. Red if any of those is otherwise, or if a
/// part that refers back loops the read.
#[test]
fn a_read_holds_the_heads_of_the_folder_through_nesting_and_not_its_own() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-read-heads", tol);
    let assembly = asm::open_bench(&bench, tol).committed_doc().clone();
    let resolver = viewer::docio::DirResolver::new(bench.dir.clone());

    // A document no reference names.
    let loose = Doc::empty_derived("versions-read-loose", tol);
    Workspace::open(&bench.dir)
        .expect("the directory scans")
        .create(&loose, &[], pncad::workspace::Missing::Refuse, tol)
        .expect("the loose document stores");
    let read = StoreRead::taken(&resolver, &assembly, None, Reach::Folder, tol);
    assert_eq!(
        read.head(bench.post.id),
        Some(bench.post.pin),
        "the post's head"
    );
    assert_eq!(
        read.head(bench.shelf.id),
        Some(bench.shelf.pin),
        "the shelf's head"
    );
    assert!(
        read.head(loose.id()).is_some(),
        "a head for a document no reference names"
    );
    match read.pin_of(loose.id()) {
        Err(refusal @ Refusal::PartHasNoProduct { .. }) => assert!(
            refusal
                .to_string()
                .ends_with(".pncad has no product: open it and add a body to its product"),
            "{refusal}"
        ),
        other => panic!("an empty product is no part: {other:?}"),
    }
    // A read for the references alone (a save's, an add's) loads no
    // document no reference names: the chooser's reach is its own.
    let referenced = StoreRead::taken(&resolver, &assembly, None, Reach::Referenced, tol);
    assert!(
        !referenced.looked_at(loose.id()) && !referenced.reaches_the_folder(),
        "a referenced read reaches no unreferenced document"
    );
    assert_eq!(referenced.head(bench.post.id), Some(bench.post.pin));

    // An outer assembly placing the bench's: the posts and the shelf are
    // read through it.
    let (mut outer, _) = authored_session(&bench, "versions-read-outer", tol);
    common::instance_in(&mut outer, assembly.id());
    let read = StoreRead::taken(&resolver, outer.committed_doc(), None, Reach::Folder, tol);
    assert!(
        read.head(assembly.id()).is_some(),
        "the nested assembly's head"
    );
    assert_eq!(
        read.head(bench.post.id),
        Some(bench.post.pin),
        "a part through it"
    );
    assert_eq!(read.head(bench.shelf.id), Some(bench.shelf.pin));

    // The post comes to place the bench's assembly: reading for that
    // assembly reaches the post, whose reference names the assembly
    // back, and stops there.
    let mut post = DocSession::inline(Doc::empty_derived("versions-read-boot", tol), tol);
    let opened = post.perform(SessionOp::Open(post_file(&bench)));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    post.pump();
    common::instance_in(&mut post, assembly.id());
    let saved = post.perform(SessionOp::Save(post_file(&bench)));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    let read = StoreRead::taken(&resolver, &assembly, None, Reach::Folder, tol);
    assert!(read.head(bench.post.id).is_some(), "the post is read");
    assert!(
        !read.looked_at(assembly.id()),
        "the open document is never read as its own part"
    );
}

/// **A free-move gesture whose space's root comes to refuse dies at the
/// landing, through its own copy** (`a-gesture-under-a-refused-root-is-unchecked`).
/// post_b is seated onto the shelf in a space of its own, which post_b joins.
/// The shelf's file is then rewritten past the store, so the version the
/// saved reference pins is held nowhere and the shelf refuses; accepting the new version resolves it, a
/// gesture opens on post_b, and undoing the accept puts the old pin,
/// and the refusal, back under the gesture. The copy mated onto a
/// refused root refuses too — its mate reads the root's pose — so the
/// gesture's own-copy check answers, and the root needs no question of
/// its own.
#[test]
fn a_gesture_under_a_root_that_comes_to_refuse_dies_at_the_landing() {
    let tol = Tol::witness();
    let bench = asm::bench("fmrefusedroot", tol);
    {
        let mut session = asm::open_bench(&bench, tol);
        asm::unpin(&mut session, bench.post_b);
        asm::unpin(&mut session, bench.shelf_i);
        common::commit_mate_in_one_change(
            &mut session,
            asm::seat_op(&bench, bench.post_b, asm::own_space_seat_values()),
        );
        session.pump();
        let saved = session.perform(SessionOp::Save(bench.asm_path.clone()));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    }
    // The shelf's file moves on past the store, in a folder whose store
    // is gone: the version the saved reference pins is held nowhere.
    asm::drop_store(&bench);
    let shelf_file = Workspace::open(&bench.dir)
        .expect("the directory scans")
        .documents()
        .get(&bench.shelf.id)
        .expect("the shelf is stored")
        .clone();
    let text = std::fs::read_to_string(&shelf_file).expect("the shelf reads");
    let loaded = pncad::document::load(&text, tol).expect("the shelf loads");
    let (edited, _) = common::square_profile(&loaded, 0.005, tol);
    let saved = pncad::document::save(&edited, tol).expect("the shelf serializes");
    std::fs::write(&shelf_file, saved).expect("the shelf rewrites");

    let mut session = asm::open_bench(&bench, tol);
    assert!(
        matches!(
            row_of(&session, bench.shelf_i).status,
            RowStatus::Failed { .. }
        ),
        "the shelf whose version is not held refuses"
    );
    let accepted = session.perform(SessionOp::AcceptPartVersion { id: bench.shelf.id });
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    session.pump();
    let space = viewer::display::free_move_check(
        session.doc(),
        &session.run_standing(),
        session.space_evaluation(),
        bench.post_b,
    )
    .expect("the seated post is in the resolved shelf's space")
    .space();
    assert_eq!(
        space,
        session.doc().node_space(bench.shelf_i),
        "the post is placed into the shelf's space"
    );
    let outcome = session.perform(SessionOp::BeginFreeMove { node: bench.post_b });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);

    // The accept undone: the root refuses again, under the gesture.
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(
        undone.withdrawn.killed_gesture.is_none(),
        "the edit alone does not know"
    );
    session.pump();
    let (_, eval) = session.landed_pair().expect("landed");
    assert!(eval.value(bench.shelf_i).is_none(), "the root refuses");
    assert!(
        eval.value(bench.post_b).is_none(),
        "and so does the copy mated onto it"
    );
    let killed: Vec<_> = session
        .take_landed_withdrawals()
        .into_iter()
        .filter_map(|report| report.killed_gesture)
        .collect();
    let [killed] = &killed[..] else {
        panic!("the landing kills the gesture: {killed:?}")
    };
    assert!(
        matches!(
            &killed.cause,
            AdmissionFault::NoSpace { node: instance } if instance.id() == bench.post_b
        ),
        "{}",
        killed.cause
    );
    assert!(session.display().probing().is_none());
}

/// **An instance's part row names the file and selects nothing**: the
/// part is another document, so there is no node here to select.
///
/// *Breaks if* the row is dropped, says no file, or links.
#[test]
fn an_instances_part_row_names_its_file_and_is_no_link() {
    let tol = Tol::witness();
    let bench = asm::bench("offer-part-row", tol);
    let (mut session, _) = authored_session(&bench, "offer-part-row", tol);
    let instance = common::instance_in(&mut session, bench.post.id);
    let files = session.part_files();
    let doc = session.committed_doc();
    let reads = viewer::relations::relations(doc, doc.read_index(), instance, files).reads;
    let part = reads
        .iter()
        .find(|row| row.seat == viewer::relations::Seat::Part)
        .expect("an instance has a part row");
    let [entry] = &part.entries[..] else {
        panic!("one file: {part:?}")
    };
    assert_eq!(
        entry.said().to_string(),
        files.name(bench.post.id),
        "the part's file"
    );
    assert!(
        entry.said().to_string().ends_with(".pncad"),
        "a file name: {entry:?}"
    );
    assert_eq!(
        entry.selects(),
        None,
        "the part is no node of this document"
    );
}

/// **An instance's constraint reading its own copy links nowhere, both
/// ways**: the seat mate's instance reads its own copy on its `on`
/// side, which is no other node, so its reads say so in words and its
/// read-by holds no row of itself.
///
/// *Breaks if* either direction drops the own-copy rule: the reads row
/// links the instance to itself, or the instance reads itself in its
/// read-by.
#[test]
fn an_instances_own_copy_side_links_nowhere_either_way() {
    use viewer::relations::{OWN_COPY, relations};
    use viewer::session::Selection;
    let tol = Tol::witness();
    let bench = asm::bench("offer-own-copy", tol);
    let mut session = asm::open_bench(&bench, tol);
    common::commit_mate(
        &mut session,
        asm::seat_op(&bench, bench.post_b, asm::middle_seat_values()),
    );
    let doc = session.committed_doc();
    let index = doc.read_index();
    let owners: Vec<_> = doc
        .ids()
        .into_iter()
        .filter(|&id| doc.operand_reads(id).iter().any(|read| read.own_copy))
        .collect();
    let [shelf] = owners[..] else {
        panic!("one instance reads its own copy: {owners:?}")
    };
    let related = relations(doc, index, shelf, session.part_files());
    assert!(
        related.reads.iter().any(|row| row
            .entries
            .iter()
            .any(|entry| *entry.said() == *OWN_COPY && entry.selects().is_none())),
        "the own-copy side reads as words: {:?}",
        related.reads
    );
    assert!(
        !related.reads.iter().any(|row| row
            .entries
            .iter()
            .any(|entry| entry.selects() == Some(Selection::Node(shelf)))),
        "no read links the instance to itself: {:?}",
        related.reads
    );
    // A constraint's seats are said by its position, never its minted id.
    let labels: Vec<String> = related.reads.iter().map(|row| row.seat.label()).collect();
    assert!(
        labels
            .iter()
            .any(|label| label.starts_with("constraint 1 side ")),
        "a mate's sides by the constraint's position: {labels:?}"
    );
    assert!(
        labels.iter().all(|label| !label.contains('#')),
        "no seat spells an arena key: {labels:?}"
    );
    assert!(
        index
            .read_by(shelf)
            .iter()
            .all(|&(reader, _)| reader != shelf),
        "the instance is no reader of itself: {:?}",
        index.read_by(shelf)
    );
}

/// **Only the chooser's read reaches every document of the folder**: a
/// save reads the referenced parts alone, and `ReadFolder` (the
/// chooser's opening and Rescan) reads the rest. Red if a save loads the
/// whole folder again.
#[test]
fn a_save_reads_only_the_referenced_parts_and_the_chooser_reads_the_folder() {
    let tol = Tol::witness();
    let bench = asm::bench("versions-reach", tol);
    let (mut session, path) = authored_session(&bench, "versions-reach-host", tol);
    assert!(
        !session.store_read().reaches_the_folder(),
        "the save's read reaches the references alone"
    );
    assert!(!session.store_read().looked_at(bench.post.id));
    let read = session.perform(SessionOp::ReadFolder);
    assert!(read.refusal.is_none(), "{:?}", read.refusal);
    assert!(session.store_read().reaches_the_folder());
    assert_eq!(
        session.store_read().head(bench.post.id),
        Some(bench.post.pin)
    );
    let saved = session.perform(SessionOp::Save(path));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    assert!(
        !session.store_read().reaches_the_folder(),
        "a save after it reaches the references alone again"
    );
}

mod fxpart {
    use super::*;
    use crate::pattern_of_a_pattern::fxprobe::{act, patterned};
    #[test]
    fn fx_of_a_part() {
        let tol = Tol::witness();
        let bench = asm::bench("fxpart", tol);
        let (mut s, _) = authored_session(&bench, "fxpart-asm", tol);
        let post = common::instance_in(&mut s, bench.post.id);
        add_to_product(&mut s, post);
        let f = act(&mut s, SessionOp::AddPattern { input: post.into(), count: 3, rule: viewer::session::PatternRuleSpec::Linear {
            direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X), spacing: common::len(0.3) } }, "row of posts").expect("row");
        let t = common::xy_box_in(&mut s, [1.0, 0.004, 0.004]);
        let r = common::placed_by(&mut s, SessionOp::Place { body: t.into(), target: pncad::document::Operand::Var(pncad::document::VarId::WORLD), name: None });
        let cut = viewer::session::EachMember::Subtract { from: f.into(), tool: vec![pncad::document::BodyRead::plain(pncad::document::Operand::from(r))], relates: Vec::new() };
        let m = act(&mut s, SessionOp::EachMember(cut), "each cut").expect("cut");
        patterned(s, m.into());
    }
}
