//! **Linear chrome over tree-shaped state.**
//!
//! The plan's undo note is the specification these rows test: an edit
//! after an undo mints a SIBLING rather than truncating, nothing is
//! destroyed, v1 chrome walks only the current branch, and the tree is
//! the folder's: written per action, reached again after a reopen.
//!
//! The rows deliberately assert on the TREE (entry counts, children,
//! parents) and not only on what undo/redo show. A stack-shaped
//! implementation that truncates would satisfy every "undo shows the
//! old value" assertion and fail these.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use pncad::document::{Doc, DocEdit, ProfileProgram};
use pncad::geom_core::Tol;
use viewer::history::History;
use viewer::props::SlotValue;
use viewer::session::{DocSession, SessionOp};
use viewer::{docio, props};

/// A session over the parametric plate, plus the extrude node whose
/// profile-side square is edited by these rows.
fn session(tol: Tol) -> (DocSession, pncad::document::RecipeNodeId) {
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    (DocSession::inline(doc, tol), extrude)
}

/// The distance edit these rows use: the extrude carries a DRIVEN
/// distance, so the literal slot they move is the profile's — but the
/// simplest editable literal in this fixture is a new document
/// variable, which every row below shares.
fn set_thickness(session: &mut DocSession, metres: f64) -> Vec<DocEdit<ProfileProgram>> {
    session
        .perform(SessionOp::SetVariable {
            var: common::thickness_var(session.committed_doc()),
            value: SlotValue::Continuous(metres),
        })
        .committed
}

fn thickness_of(doc: &Doc<ProfileProgram>) -> f64 {
    match props::variable_rows(doc)
        .into_iter()
        .find(|row| row.label.name() == Some(&common::thickness_param()))
        .expect("the fixture declares the variable")
        .value
    {
        SlotValue::Continuous(v) => v,
        SlotValue::Count(_) => panic!("the fixture's variable is continuous"),
    }
}

#[test]
fn an_edit_after_an_undo_mints_a_sibling_and_destroys_nothing() {
    let tol = Tol::witness();
    let (mut session, _extrude) = session(tol);

    assert_eq!(set_thickness(&mut session, 0.010).len(), 1);
    assert_eq!(set_thickness(&mut session, 0.012).len(), 1);
    let after_two = session.history().len();
    assert_eq!(after_two, 3, "root plus two edits");

    // Step back onto the first edit, then edit again: the 0.012 state
    // must survive as a sibling of the new one.
    session.perform(SessionOp::Undo);
    let abandoned = session
        .history()
        .entry(session.history().current())
        .active_child()
        .expect("undo remembers the branch it left");
    assert_eq!(set_thickness(&mut session, 0.014).len(), 1);

    let history = session.history();
    assert_eq!(
        history.len(),
        4,
        "the sibling is minted, nothing is dropped"
    );
    let parent = history
        .entry(history.current())
        .parent()
        .expect("the sibling has a parent");
    assert_eq!(
        history.entry(parent).children().len(),
        2,
        "the branch point has both children"
    );
    assert!(
        history.entry(parent).children().contains(&abandoned),
        "the branch redo would have reached is still a child"
    );
    assert_eq!(
        thickness_of(history.doc_at(abandoned).expect("the state is held")),
        0.012,
        "the abandoned branch's document is intact"
    );
    assert_eq!(thickness_of(session.committed_doc()), 0.014);
}

#[test]
fn redo_follows_the_current_branch_not_the_abandoned_one() {
    let tol = Tol::witness();
    let (mut session, _extrude) = session(tol);
    set_thickness(&mut session, 0.010);
    set_thickness(&mut session, 0.012);
    session.perform(SessionOp::Undo);
    set_thickness(&mut session, 0.014);

    // Undo off the new branch, then redo: the chrome walks the branch
    // the cursor is on, which is the one the last edit minted.
    session.perform(SessionOp::Undo);
    assert_eq!(thickness_of(session.committed_doc()), 0.010);
    session.perform(SessionOp::Redo);
    assert_eq!(
        thickness_of(session.committed_doc()),
        0.014,
        "redo returns to the branch the cursor left, not to 0.012"
    );
}

#[test]
fn undo_at_the_root_and_redo_at_a_leaf_refuse_rather_than_wrap() {
    let tol = Tol::witness();
    let (mut session, _extrude) = session(tol);
    assert!(matches!(
        session.perform(SessionOp::Undo).refusal,
        Some(viewer::Refusal::NothingToDo {
            direction: viewer::session::Step::Undo
        })
    ));
    set_thickness(&mut session, 0.010);
    assert!(matches!(
        session.perform(SessionOp::Redo).refusal,
        Some(viewer::Refusal::NothingToDo {
            direction: viewer::session::Step::Redo
        })
    ));
    assert!(!session.history().can_redo());
    assert!(session.history().can_undo());
}

#[test]
fn a_save_writes_the_document_the_cursor_is_on() {
    let tol = Tol::witness();
    let (mut session, _extrude) = session(tol);
    set_thickness(&mut session, 0.010);
    set_thickness(&mut session, 0.012);
    session.perform(SessionOp::Undo);
    set_thickness(&mut session, 0.014);
    assert_eq!(session.history().len(), 4);

    let dir = common::tempdir("gui3-save-path");
    let file = dir.join("doc.pncad");
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );

    let mut reopened = docio::open(&file, tol).expect("the saved file opens");
    assert_eq!(thickness_of(reopened.doc()), 0.014);
    assert_eq!(reopened.len(), 4, "the first save wrote every state");
    let parent = reopened
        .entry(reopened.current())
        .parent()
        .expect("the head has a parent");
    assert!(
        reopened.entry(parent).doc().is_none(),
        "a reopen loads only the head's state"
    );
    reopened.undo().expect("the parent is held");
    assert_eq!(
        thickness_of(reopened.doc()),
        0.010,
        "undo reaches past the open"
    );
    reopened.redo().expect("the head is held");
    assert_eq!(
        thickness_of(reopened.doc()),
        0.014,
        "redo walks back to the head, not to the branch it left"
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **Every action is in the folder before any save**: an edit after a
/// save is written as it is taken, so a session that ends without
/// saving (a crash) leaves it in the store; the reopen attaches at the
/// head's node, the saved state, and redo reaches the unsaved one.
#[test]
fn an_unsaved_action_survives_the_session_and_redo_reaches_it() {
    let tol = Tol::witness();
    let (mut session, _extrude) = session(tol);
    let dir = common::tempdir("undo-unsaved");
    let file = dir.join("doc.pncad");
    set_thickness(&mut session, 0.010);
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );
    set_thickness(&mut session, 0.016);
    drop(session);

    let mut reopened = docio::open(&file, tol).expect("the saved file opens");
    assert_eq!(
        thickness_of(reopened.doc()),
        0.010,
        "the head is the saved state"
    );
    assert_eq!(reopened.len(), 3);
    reopened.redo().expect("the unsaved state is held");
    assert_eq!(
        thickness_of(reopened.doc()),
        0.016,
        "redo reaches the action taken after the save"
    );

    // A cursor that is gone attaches at the one node holding the head.
    std::fs::remove_dir_all(dir.join(pncad::workspace::STORE_DIR).join("cursors"))
        .expect("the cursors are on disk");
    let again = docio::open(&file, tol).expect("the saved file opens");
    assert_eq!(thickness_of(again.doc()), 0.010);
    assert!(again.can_undo(), "the head's node, found by its version");

    // A head the store has never seen starts a new root.
    let mut other = DocSession::inline(again.doc().clone(), tol);
    set_thickness(&mut other, 0.020);
    std::fs::write(
        &file,
        pncad::document::save(other.committed_doc(), tol).expect("saves"),
    )
    .expect("the file is writable");
    let fresh = docio::open(&file, tol).expect("the edited file opens");
    assert!(!fresh.can_undo(), "a new root");
    assert_eq!(fresh.len(), 4, "beside every node the store holds");
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **An action the store cannot keep is refused**, and the session is
/// as it was: the history area's directory replaced by a file, so no
/// state or node can be written.
#[test]
fn an_action_the_store_cannot_keep_is_refused() {
    let tol = Tol::witness();
    let (mut session, _extrude) = session(tol);
    let dir = common::tempdir("undo-unkept");
    let file = dir.join("doc.pncad");
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );
    let area = dir.join(pncad::workspace::STORE_DIR).join("history");
    std::fs::remove_dir_all(&area).expect("the history area is on disk");
    std::fs::write(&area, b"not a directory").expect("writes");
    let before = session.history().len();
    let outcome = session.perform(SessionOp::SetVariable {
        var: common::thickness_var(session.committed_doc()),
        value: SlotValue::Continuous(0.018),
    });
    assert!(
        matches!(outcome.refusal, Some(viewer::Refusal::Workspace(_))),
        "the store's refusal: {:?}",
        outcome.refusal
    );
    assert!(outcome.committed.is_empty(), "nothing is committed");
    assert_eq!(session.history().len(), before, "nothing is recorded");
    assert!(
        !session.history().can_redo(),
        "and no branch is left behind"
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **Undo restores a reader a delete stranded** (D10; review A's
/// MINOR-3): deleting the plate's profile is accepted and leaves its
/// extrude reading a variable no operation defines, refused
/// `UnresolvedRead`; undoing the delete returns the document it started
/// from, bit for bit, and the extrude reads its profile and builds again.
#[test]
fn undo_restores_a_reader_a_delete_stranded() {
    let tol = Tol::witness();
    let (doc, profile, extrude) = common::parametric_plate(tol);
    let error_of = |doc: &Doc<ProfileProgram>| {
        let evaluation: pncad::document::Evaluation<f64> = pncad::document::evaluate(
            doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            tol,
        );
        evaluation
            .node_error(extrude)
            .map(|e| format!("{:?}", e.kind))
    };
    assert_eq!(error_of(&doc), None, "the plate builds");
    let mut history = History::new(doc.clone(), tol).expect("the plate saves");
    let edit = DocEdit::DeleteNode { id: profile };
    let deleted =
        pncad::document::apply(&doc, &edit, tol).expect("a delete with a reader is accepted");
    history
        .commit(deleted.doc)
        .expect("a history with no store keeps it");
    let stranded = error_of(history.doc()).unwrap_or_default();
    assert!(
        stranded.starts_with("UnresolvedRead"),
        "the stranded extrude refuses typed: {stranded}"
    );
    assert!(
        history.doc().upstream(extrude).is_empty(),
        "and reads nothing live"
    );

    history.undo().expect("the delete undoes");
    assert!(
        history.doc().bit_eq(&doc),
        "undo restores the document bit for bit"
    );
    assert_eq!(
        history.doc().upstream(extrude),
        vec![profile],
        "the read is back"
    );
    assert_eq!(
        error_of(history.doc()),
        None,
        "and the extrude builds again"
    );
}

/// The bytes under a folder's store.
fn store_bytes(dir: &std::path::Path) -> u64 {
    fn walk(path: &std::path::Path) -> u64 {
        match std::fs::read_dir(path) {
            Ok(entries) => entries
                .map(|entry| walk(&entry.expect("lists").path()))
                .sum(),
            Err(_) => std::fs::metadata(path).map_or(0, |m| m.len()),
        }
    }
    walk(&dir.join(pncad::workspace::STORE_DIR))
}

/// **What one action costs the folder's store**, on the tour's die
/// document and the gallery ring: the time a commit takes (the state
/// serialised and hashed, then its state and node written whole and
/// flushed) beside the serialisation alone, and the bytes each action
/// writes. A measurement, not a gate:
/// `cargo nextest run -p viewer --test all --run-ignored only per_action_history_cost --no-capture`.
#[test]
#[ignore = "a measurement: run it with --run-ignored only and --no-capture"]
fn per_action_history_cost() {
    use pncad::workspace::{HistoryArea, Version};
    let tol = Tol::witness();
    let corpus = |name: &str| {
        format!(
            "{}/../editor-core/tests/corpus/{name}",
            env!("CARGO_MANIFEST_DIR")
        )
    };
    let documents = [
        ("die_composed_tour", corpus("tour/die_composed_tour.pncad")),
        ("die_tool", corpus("die_tool.pncad")),
        (
            "gallery_ring",
            format!("{}/tests/gallery_ring.pncad", env!("CARGO_MANIFEST_DIR")),
        ),
    ];
    const ACTIONS: u32 = 40;
    for (label, path) in documents {
        let text = std::fs::read_to_string(&path).expect("the document reads");
        let mut doc =
            pncad::document::load(&editor_core::test_support::restamped_at(&text, tol), tol)
                .expect("the document loads");
        let dir = common::tempdir(&format!("history-cost-{label}"));
        let area = HistoryArea::open(dir.clone()).expect("an empty folder");
        let mut history = History::open(area, doc.clone(), tol).expect("opens");
        let node = doc.ids()[0];
        let (mut serialised, mut committed) =
            (std::time::Duration::ZERO, std::time::Duration::ZERO);
        let mut before = 0;
        for i in 0..=ACTIONS {
            doc = pncad::document::apply(
                &doc,
                &DocEdit::SetLabel {
                    node,
                    label: Some(
                        pncad::document::Label::new(format!("action {i}")).expect("a label"),
                    ),
                },
                tol,
            )
            .expect("a label applies")
            .doc;
            let start = std::time::Instant::now();
            Version::of(&doc, tol).expect("pins");
            let serialise = start.elapsed();
            let start = std::time::Instant::now();
            history.commit(doc.clone()).expect("the store keeps it");
            let commit = start.elapsed();
            // The first action also writes the root and the format file.
            if i == 0 {
                before = store_bytes(&dir);
                continue;
            }
            serialised += serialise;
            committed += commit;
        }
        let written = store_bytes(&dir) - before;
        println!(
            "{label}: {} bytes canonical; per action {:.2} ms commit \
             ({:.2} ms of it serialising and hashing), {} bytes written",
            Version::of(&doc, tol).expect("pins").bytes().len(),
            committed.as_secs_f64() * 1e3 / f64::from(ACTIONS),
            serialised.as_secs_f64() * 1e3 / f64::from(ACTIONS),
            written / u64::from(ACTIONS),
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }
}
