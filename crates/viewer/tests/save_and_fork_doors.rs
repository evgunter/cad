//! **The save and the fork through the session's own doors**, measured
//! from the files on disk and the history's every state.

#![allow(clippy::expect_used, clippy::panic)]

use crate::common;
use crate::common::asm;
use pncad::document::{Doc, DocumentId};
use pncad::geom_core::Tol;
use pncad::workspace::{Workspace, WorkspaceError};
use viewer::docio;
use viewer::history::History;
use viewer::session::{DocSession, Refusal, SaveAct, SessionOp};

fn ids_in(history: &History) -> Vec<DocumentId> {
    let mut out = Vec::new();
    let mut stack = vec![history.root()];
    while let Some(at) = stack.pop() {
        let entry = history.entry(at);
        out.push(entry.node().id);
        stack.extend(entry.children().iter().copied());
    }
    assert_eq!(out.len(), history.len(), "the walk reaches every state");
    out
}

/// **The part `id`'s file in the bench, rewritten by hand** past its
/// store: what that file held is no longer its head.
fn rewrite_by_hand(bench: &asm::Bench, id: DocumentId, tol: Tol) {
    let file = Workspace::open(&bench.dir).expect("scans").documents()[&id].clone();
    let part =
        pncad::document::load(&std::fs::read_to_string(&file).expect("reads"), tol).expect("loads");
    let (edited, _) = common::square_profile(&part, 0.005, tol);
    std::fs::write(&file, pncad::document::save(&edited, tol).expect("saves"))
        .expect("the part rewrites");
}

/// Whether the store in `dir` serves exactly the version `doc_ref` pins.
fn serves(dir: &std::path::Path, doc_ref: &pncad::document::DocRef, tol: Tol) -> bool {
    Workspace::open(dir)
        .expect("scans")
        .resolve(doc_ref, tol)
        .is_ok_and(|doc| pncad::document::content_pin(&doc, tol).ok() == Some(doc_ref.pin))
}

fn file_id(path: &std::path::Path, tol: Tol) -> DocumentId {
    docio::open(path, tol).expect("the file opens").0.doc().id()
}

/// **The walk the review was asked for**: new document, edit, Save
/// (the dialog's answer), Save As beside, the refusal's fork, undo,
/// save again, open the original, open the fork.
#[test]
fn new_save_beside_fork_undo_resave_and_reopen_both() {
    let tol = Tol::witness();
    let mut session = DocSession::inline(Doc::empty_derived("save-fork-start", tol), tol);
    assert!(
        session
            .perform(SessionOp::NewDocument {
                name: "bracket".to_owned()
            })
            .refusal
            .is_none()
    );
    let original_id = session.committed_doc().id();
    common::box_in(&mut session, [0.04, 0.02, 0.01]);
    let dir = common::tempdir("save-fork-walk");
    let original = dir.join("bracket.pncad");
    let copy = dir.join("bracket-copy.pncad");

    assert!(
        session
            .perform(SessionOp::Save(original.clone()))
            .refusal
            .is_none()
    );
    let original_bytes = std::fs::read_to_string(&original).expect("reads");

    let refusal = session
        .perform(SessionOp::Save(copy.clone()))
        .refusal
        .expect("beside the original, the save refuses");
    let commits = viewer::test_support::refusal_commits(&refusal);
    let [_, fork] = &commits[..] else {
        panic!("and offers its two saves: {commits:?}")
    };
    assert!(!copy.exists());

    assert!(session.perform(fork.op.clone()).refusal.is_none());
    let fork_id = session.committed_doc().id();
    assert_ne!(fork_id, original_id);
    assert!(
        ids_in(session.history()).iter().all(|id| *id == fork_id),
        "every state re-identified: {:?}",
        ids_in(session.history())
    );
    assert_eq!(
        std::fs::read_to_string(&original).expect("reads"),
        original_bytes
    );
    assert_eq!(file_id(&copy, tol), fork_id);

    // Undo to the root and redo to the tip: never the original's id.
    let mut steps = 0;
    while session.perform(SessionOp::Undo).refusal.is_none() {
        steps += 1;
        assert_eq!(session.committed_doc().id(), fork_id);
    }
    assert!(steps > 0, "the session's undo survives the fork");
    assert!(
        session.committed_doc().is_empty(),
        "the root is the empty new document"
    );
    assert_eq!(session.committed_doc().id(), fork_id, "even the root");
    for _ in 0..steps {
        assert!(session.perform(SessionOp::Redo).refusal.is_none());
    }

    // An undo, then a plain Save: a resave of the fork in place.
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    let resaved = session.perform(SessionOp::Save(
        session.path().expect("the fork's path").to_path_buf(),
    ));
    assert!(resaved.refusal.is_none(), "{:?}", resaved.refusal);
    assert_eq!(file_id(&copy, tol), fork_id);
    assert_eq!(
        std::fs::read_to_string(&original).expect("reads"),
        original_bytes
    );
    assert_eq!(
        Workspace::open(&dir)
            .expect("the folder scans")
            .documents()
            .len(),
        2
    );

    for (path, id) in [(&original, original_id), (&copy, fork_id)] {
        assert!(
            session
                .perform(SessionOp::Open(path.clone()))
                .refusal
                .is_none()
        );
        assert_eq!(session.committed_doc().id(), id);
        assert!(
            session.history().can_undo(),
            "the folder's history reaches past the open"
        );
        while session.perform(SessionOp::Undo).refusal.is_none() {
            assert_eq!(session.committed_doc().id(), id, "each under its own id");
        }
        assert!(
            session.committed_doc().is_empty(),
            "back to the empty new document"
        );
    }
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **A fork of a fork**, and a branch the cursor is not on: every
/// state of the history, the abandoned branch's included, carries the
/// latest id.
#[test]
fn a_fork_of_a_fork_reidentifies_the_abandoned_branch_too() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    let var = common::thickness_var(session.committed_doc());
    for value in [0.02, 0.03] {
        assert!(
            session
                .perform(SessionOp::SetVariable {
                    var,
                    value: viewer::props::SlotValue::Continuous(value),
                })
                .refusal
                .is_none()
        );
    }
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(
        session
            .perform(SessionOp::SetVariable {
                var,
                value: viewer::props::SlotValue::Continuous(0.05),
            })
            .refusal
            .is_none()
    );
    let dir = common::tempdir("save-fork-fork2");
    let a = dir.join("a.pncad");
    assert!(
        session
            .perform(SessionOp::SaveAsNewDocument(a.clone()))
            .refusal
            .is_none()
    );
    let first = session.committed_doc().id();
    let b = dir.join("b.pncad");
    assert!(
        session
            .perform(SessionOp::SaveAsNewDocument(b.clone()))
            .refusal
            .is_none()
    );
    let second = session.committed_doc().id();
    assert_ne!(first, second);
    assert!(ids_in(session.history()).iter().all(|id| *id == second));
    assert_eq!(file_id(&a, tol), first, "the first fork's file stays");
    assert_eq!(file_id(&b, tol), second);
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **The window after a fork**: the landed run still answers the old
/// identity until the next landing.
#[test]
fn just_after_a_fork_the_landed_run_is_the_old_identity_until_it_lands() {
    let tol = Tol::witness();
    let bench = asm::bench("save-fork-window", tol);
    let mut session = asm::open_bench(&bench, tol);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    let before = session.committed_doc().id();
    let fork = bench.dir.join("fork.pncad");
    assert!(
        session
            .perform(SessionOp::SaveAsNewDocument(fork))
            .refusal
            .is_none()
    );
    let (landed, _) = session.landed_pair().expect("a run is on screen");
    assert_eq!(
        landed.id(),
        before,
        "the window: the landed run is the old id"
    );
    assert!(session.busy(), "and the session reads busy");
    let early = session.perform(SessionOp::BeginFreeMove { node: bench.post_b });
    assert!(
        matches!(
            early.refusal,
            Some(Refusal::Display(viewer::display::DisplayFault::Admission(
                viewer::display::AdmissionFault::NotEvaluated { .. }
            )))
        ),
        "in the window a free move waits for the landing, as after any edit: {:?}",
        early.refusal
    );
    session.pump();
    assert_eq!(
        session.landed_pair().expect("landed").0.id(),
        session.committed_doc().id()
    );
    let later = session.perform(SessionOp::BeginFreeMove { node: bench.post_b });
    assert!(later.refusal.is_none(), "{:?}", later.refusal);
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A fork during a free move**: permitted, and the move commits onto
/// the forked document.
#[test]
fn a_fork_during_a_free_move_keeps_the_move_and_the_new_identity() {
    let tol = Tol::witness();
    let bench = asm::bench("save-fork-freemove", tol);
    let mut session = asm::open_bench(&bench, tol);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    assert!(
        session
            .perform(SessionOp::BeginFreeMove { node: bench.post_b })
            .refusal
            .is_none()
    );
    let fork = bench.dir.join("fork.pncad");
    let forked = session.perform(SessionOp::SaveAsNewDocument(fork));
    assert!(forked.refusal.is_none(), "{:?}", forked.refusal);
    let id = session.committed_doc().id();
    let committed = session.perform(SessionOp::CommitFreeMove { node: bench.post_b });
    assert!(committed.refusal.is_none(), "{:?}", committed.refusal);
    session.pump();
    assert_eq!(session.committed_doc().id(), id);
    assert!(ids_in(session.history()).iter().all(|i| *i == id));
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A fork during a value gesture is refused**, and writes nothing.
#[test]
fn a_fork_during_a_value_gesture_refuses_and_writes_nothing() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    let var = common::thickness_var(session.committed_doc());
    let begun = session.perform(SessionOp::BeginVariableGesture { var });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    let dir = common::tempdir("save-fork-gesture");
    let fork = dir.join("fork.pncad");
    let before = session.committed_doc().id();
    let refused = session.perform(SessionOp::SaveAsNewDocument(fork.clone()));
    assert!(
        matches!(refused.refusal, Some(Refusal::GestureInFlight)),
        "the fork refuses mid-drag: {:?}",
        refused.refusal
    );
    assert!(!fork.exists());
    assert_eq!(session.committed_doc().id(), before);
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **A fork aimed at the original's own file**, through the op (the
/// toolbar never aims it there), refuses and leaves the original's
/// document in its folder.
#[test]
fn a_fork_aimed_at_the_originals_own_file_keeps_the_original() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    let dir = common::tempdir("save-fork-onto-self");
    let file = dir.join("plate.pncad");
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );
    let original_id = session.committed_doc().id();
    let refused = session.perform(SessionOp::SaveAsNewDocument(file.clone()));
    assert!(
        matches!(
            refused.refusal,
            Some(Refusal::Workspace(ref error))
                if matches!(**error, WorkspaceError::SaveWouldReplaceDocument { id, .. } if id == original_id)
        ),
        "the fork would replace the original: {:?}",
        refused.refusal
    );
    assert_eq!(
        session.committed_doc().id(),
        original_id,
        "the session keeps its identity"
    );
    assert_eq!(
        file_id(&file, tol),
        original_id,
        "the original survives the fork"
    );
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **A save at a name holding a third document** refuses that it would
/// replace it, before the duplicate-id check, so the toolbar is offered
/// no choice whose fork the store would refuse, and the third document
/// survives.
#[test]
fn a_save_over_a_file_holding_a_third_document_refuses_and_offers_no_fork() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    let dir = common::tempdir("save-fork-third");
    let file = dir.join("plate.pncad");
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );
    // A third document at other.pncad.
    let third = Doc::empty_derived("save-fork-third-doc", tol);
    let other = dir.join("other.pncad");
    Workspace::open(&dir)
        .expect("scans")
        .save_at(
            &third,
            &other,
            pncad::workspace::Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            tol,
        )
        .expect("the third document stores");
    let refusal = session
        .perform(SessionOp::Save(other.clone()))
        .refusal
        .expect("refuses: other.pncad holds another document");
    assert!(
        matches!(
            refusal,
            Refusal::Workspace(ref error)
                if matches!(**error, WorkspaceError::SaveWouldReplaceDocument { id, .. } if id == third.id())
        ),
        "{refusal:?}"
    );
    assert!(
        viewer::test_support::refusal_commits(&refusal).is_empty(),
        "no choice to offer"
    );
    assert_eq!(
        file_id(&other, tol),
        third.id(),
        "the third document survives"
    );
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **A session whose Save another writer pre-empted**: the session
/// saved `plate.pncad`, a second session opened it and saved over it,
/// and the first session, edited since, has just been refused
/// `HeadMoved`.
struct Moved {
    ours: DocSession,
    dir: std::path::PathBuf,
    file: std::path::PathBuf,
    /// The head the session read: its own first save.
    read: pncad::document::ContentPin,
    /// The head the second session wrote.
    theirs: pncad::document::ContentPin,
    /// The file as the second session left it.
    their_text: String,
    refusal: Refusal,
}

impl Moved {
    fn new(tag: &str, tol: Tol) -> Self {
        let (doc, _profile, _extrude) = common::parametric_plate(tol);
        let mut ours = DocSession::inline(doc, tol);
        let dir = common::tempdir(tag);
        let file = dir.join("plate.pncad");
        assert!(
            ours.perform(SessionOp::Save(file.clone()))
                .refusal
                .is_none()
        );
        let read = pncad::document::content_pin(ours.committed_doc(), tol).expect("pins");
        let mut other = DocSession::inline(Doc::empty_derived(&format!("{tag}-boot"), tol), tol);
        assert!(
            other
                .perform(SessionOp::Open(file.clone()))
                .refusal
                .is_none()
        );
        common::box_in(&mut other, [0.01, 0.01, 0.01]);
        assert!(
            other
                .perform(SessionOp::Save(file.clone()))
                .refusal
                .is_none()
        );
        let theirs = pncad::document::content_pin(other.committed_doc(), tol).expect("pins");
        let their_text = std::fs::read_to_string(&file).expect("reads");
        common::box_in(&mut ours, [0.02, 0.02, 0.02]);
        let refusal = ours
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .expect("refuses: the file was saved since this session read it");
        Self {
            ours,
            dir,
            file,
            read,
            theirs,
            their_text,
            refusal,
        }
    }

    /// The ways on the refusal offers, in order.
    fn ops(&self) -> Vec<SessionOp> {
        viewer::test_support::refusal_commits(&self.refusal)
            .into_iter()
            .map(|commit| commit.op)
            .collect()
    }
}

/// **A Save names the head the session last read**: a second session
/// on the same file saves first, so the first session's Save refuses
/// `HeadMoved`, writes nothing, and offers the three ways on: overwrite
/// the file, save as a new document beside it, or reopen it. The
/// overwrite then lands, and every version the file held stays held.
#[test]
fn a_second_handles_save_makes_the_sessions_save_refuse_with_three_ways_on() {
    let tol = Tol::witness();
    let mut moved = Moved::new("save-head-moved", tol);
    let (file, dir) = (moved.file.clone(), moved.dir.clone());
    match &moved.refusal {
        Refusal::Workspace(error) => match &**error {
            WorkspaceError::HeadMoved {
                path,
                expected,
                found,
                ..
            } => {
                assert_eq!(path, &file);
                assert_eq!(*expected, moved.read, "the head this session read");
                assert_eq!(*found, Some(moved.theirs), "the head the other saved");
            }
            other => panic!("a moved head refuses HeadMoved, got {other:?}"),
        },
        other => panic!("a moved head refuses HeadMoved, got {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&file).expect("reads"),
        moved.their_text,
        "nothing was written"
    );
    let ops = moved.ops();
    assert_eq!(
        ops,
        vec![
            SessionOp::Overwrite(file.clone()),
            SessionOp::SaveAsNewDocument(dir.join("plate-new.pncad")),
            SessionOp::Open(file.clone()),
        ],
        "overwrite, save as a new document, reopen"
    );

    assert!(moved.ours.perform(ops[0].clone()).refusal.is_none());
    let ours_pin = pncad::document::content_pin(moved.ours.committed_doc(), tol).expect("pins");
    let store = Workspace::open(&dir).expect("scans");
    let id = moved.ours.committed_doc().id();
    assert_eq!(store.head(id, tol).expect("reads").1, ours_pin);
    for pin in [moved.read, moved.theirs, ours_pin] {
        store
            .resolve(&pncad::document::DocRef { id, pin }, tol)
            .unwrap_or_else(|e| panic!("every version the file held stays held: {e}"));
    }
    // The session read the head it wrote, so its next Save goes through.
    assert!(
        moved
            .ours
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **The fork the refusal offers, taken**: the session's document lands
/// as a new document beside the file, under a fresh id, the file
/// another writer saved is left as it is, and the session is now the
/// new document, whose next Save goes through.
#[test]
fn the_head_moved_fork_saves_a_new_document_beside_the_file() {
    let tol = Tol::witness();
    let mut moved = Moved::new("save-head-moved-fork", tol);
    let original = moved.ours.committed_doc().id();
    let fork = moved.ops()[1].clone();
    let out = moved.ours.perform(fork);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let beside = moved.dir.join("plate-new.pncad");
    let id = moved.ours.committed_doc().id();
    assert_ne!(id, original, "a new document, a fresh id");
    assert_eq!(file_id(&beside, tol), id, "the new file holds the fork");
    assert_eq!(
        std::fs::read_to_string(&moved.file).expect("reads"),
        moved.their_text,
        "the file another writer saved is left as it is"
    );
    assert_eq!(moved.ours.path(), Some(beside.as_path()));
    common::box_in(&mut moved.ours, [0.03, 0.03, 0.03]);
    assert!(
        moved
            .ours
            .perform(SessionOp::Save(beside.clone()))
            .refusal
            .is_none(),
        "the fork's next Save replaces the head it wrote"
    );
    std::fs::remove_dir_all(&moved.dir).expect("removable");
}

/// **The fork offered where its file is taken refuses with a way on**:
/// a file at the fork's name holding another document is not
/// replaced; the fork refuses `SaveWouldReplaceDocument`, whose
/// recourse is another name, and nothing is written.
#[test]
fn the_head_moved_fork_refuses_where_its_name_is_taken() {
    let tol = Tol::witness();
    let mut moved = Moved::new("save-head-moved-taken", tol);
    let beside = moved.dir.join("plate-new.pncad");
    let squatter = Doc::empty_derived("save-head-moved-squatter", tol);
    let text = pncad::document::save(&squatter, tol).expect("saves");
    std::fs::write(&beside, &text).expect("writes");
    let fork = moved.ops()[1].clone();
    let refusal = moved
        .ours
        .perform(fork)
        .refusal
        .expect("refuses: the fork's name holds another document");
    match &refusal {
        Refusal::Workspace(error) => match &**error {
            WorkspaceError::SaveWouldReplaceDocument { id, path } => {
                assert_eq!((*id, path), (squatter.id(), &beside));
            }
            other => panic!("a taken name refuses SaveWouldReplaceDocument, got {other:?}"),
        },
        other => panic!("a taken name refuses SaveWouldReplaceDocument, got {other:?}"),
    }
    assert!(
        refusal
            .to_string()
            .contains(pncad::workspace::SAVE_WOULD_REPLACE_RECOURSE),
        "{refusal}"
    );
    assert_eq!(std::fs::read_to_string(&beside).expect("reads"), text);
    assert_eq!(
        std::fs::read_to_string(&moved.file).expect("reads"),
        moved.their_text
    );
    std::fs::remove_dir_all(&moved.dir).expect("removable");
}

/// **The reopen the refusal offers, taken**: the session drops its own
/// edits and holds what the file holds now, and having read that head
/// its next Save goes through.
#[test]
fn the_head_moved_reopen_reads_the_file_as_it_stands() {
    let tol = Tol::witness();
    let mut moved = Moved::new("save-head-moved-reopen", tol);
    let reopen = moved.ops()[2].clone();
    let out = moved.ours.perform(reopen);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(
        pncad::document::content_pin(moved.ours.committed_doc(), tol).expect("pins"),
        moved.theirs,
        "the session holds the other writer's version"
    );
    common::box_in(&mut moved.ours, [0.03, 0.03, 0.03]);
    assert!(
        moved
            .ours
            .perform(SessionOp::Save(moved.file.clone()))
            .refusal
            .is_none(),
        "the reopened head is the one the next Save replaces"
    );
    std::fs::remove_dir_all(&moved.dir).expect("removable");
}

/// **A document pinning a version no store holds is saved only when the
/// person says so**: Save, Overwrite and Save as a new document each
/// refuse `NotHeld`, naming the three ways out, write nothing, and
/// offer to save anyway by the same door. Taken, save anyway lands:
/// every pin something holds still resolves, and the one nothing held
/// still refuses `NotHeld`, as it did before the save. The bench's post
/// is rewritten by hand with its store gone before the assembly opens,
/// so the version the assembly pins is held nowhere, its evaluation
/// included.
#[test]
fn a_document_pinning_a_version_nothing_holds_refuses_then_saves_anyway() {
    let tol = Tol::witness();
    let bench = asm::bench("save-unheld", tol);
    asm::drop_store(&bench);
    let post_file = Workspace::open(&bench.dir).expect("scans").documents()[&bench.post.id].clone();
    let post = pncad::document::load(&std::fs::read_to_string(&post_file).expect("reads"), tol)
        .expect("loads");
    let (edited, _) = common::square_profile(&post, 0.005, tol);
    std::fs::write(
        &post_file,
        pncad::document::save(&edited, tol).expect("saves"),
    )
    .expect("the post rewrites");
    let mut session = asm::open_bench(&bench, tol);
    let before = std::fs::read_to_string(&bench.asm_path).expect("reads");
    let beside = bench.dir.join("assembly-new.pncad");
    let mut anyway = Vec::new();
    for (op, act, path) in [
        (
            SessionOp::Save(bench.asm_path.clone()),
            SaveAct::Save,
            bench.asm_path.clone(),
        ),
        (
            SessionOp::Overwrite(bench.asm_path.clone()),
            SaveAct::Overwrite,
            bench.asm_path.clone(),
        ),
        (
            SessionOp::SaveAsNewDocument(beside.clone()),
            SaveAct::NewDocument,
            beside.clone(),
        ),
    ] {
        let refusal = session
            .perform(op.clone())
            .refusal
            .unwrap_or_else(|| panic!("{op:?} refuses"));
        match &refusal {
            Refusal::SaveNotHeld { error, .. } => match &**error {
                WorkspaceError::NotHeld { id, wanted, .. } => {
                    assert_eq!((*id, *wanted), (bench.post.id, bench.post.pin), "{op:?}");
                }
                other => panic!("{op:?}: refuses NotHeld, got {other:?}"),
            },
            other => panic!("{op:?}: refuses NotHeld at the save, got {other:?}"),
        }
        assert!(
            refusal
                .to_string()
                .contains(pncad::workspace::SAVE_NOT_HELD_RECOURSE),
            "{op:?}: {refusal}"
        );
        assert_eq!(
            std::fs::read_to_string(&bench.asm_path).expect("reads"),
            before,
            "{op:?}: nothing was written"
        );
        assert!(!beside.exists(), "{op:?}: nothing was written");
        let ops: Vec<SessionOp> = viewer::test_support::refusal_commits(&refusal)
            .into_iter()
            .map(|commit| commit.op)
            .collect();
        assert_eq!(
            ops,
            vec![SessionOp::SaveAnyway(act, path)],
            "{op:?}: one offer, the same door saving anyway"
        );
        anyway.push(ops[0].clone());
    }

    let out = session.perform(anyway[0].clone());
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let store = Workspace::open(&bench.dir).expect("scans");
    let asm_ref = pncad::document::DocRef {
        id: session.committed_doc().id(),
        pin: pncad::document::content_pin(session.committed_doc(), tol).expect("pins"),
    };
    for held in [asm_ref, bench.shelf] {
        store
            .resolve(&held, tol)
            .unwrap_or_else(|e| panic!("every held pin still resolves: {e}"));
    }
    assert!(
        matches!(
            store.resolve(&bench.post, tol),
            Err(WorkspaceError::NotHeld { .. })
        ),
        "the pin nothing held is still not held"
    );
    // Saving anyway is never the default: the next plain Save refuses
    // again.
    assert!(matches!(
        session
            .perform(SessionOp::Save(bench.asm_path.clone()))
            .refusal,
        Some(Refusal::SaveNotHeld { .. })
    ));
    let out = session.perform(anyway[2].clone());
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(beside.exists(), "the fork saved anyway");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **Save writes back a version only the evaluation holds**: the
/// bench's post is rewritten by hand, its store gone, after the
/// assembly opened and evaluated, so no store holds the version the
/// assembly pins and the evaluation does. Reevaluate still serves it
/// from the memo; Save then writes it back from the evaluation, and the
/// folder's store resolves it, as a fresh open shows. Red if Save
/// refuses `NotHeld` with the version in hand, or writes it short.
#[test]
fn a_save_writes_back_a_version_only_the_evaluation_holds() {
    let tol = Tol::witness();
    let bench = asm::bench("save-writes-back", tol);
    let mut session = asm::open_bench(&bench, tol);
    asm::drop_store(&bench);
    rewrite_by_hand(&bench, bench.post.id, tol);
    assert!(
        !serves(&bench.dir, &bench.post, tol),
        "no store holds the pinned post"
    );
    session.perform(SessionOp::Reevaluate);
    session.pump();
    assert_eq!(
        session.evaluation().expect("landed").part_evaluations,
        0,
        "the memo serves the pinned post"
    );

    let out = session.perform(SessionOp::Save(bench.asm_path.clone()));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let store = Workspace::open(&bench.dir).expect("scans");
    let served = store
        .resolve(&bench.post, tol)
        .unwrap_or_else(|e| panic!("the post's pinned version is held again: {e}"));
    assert_eq!(
        pncad::document::content_pin(&served, tol).expect("pins"),
        bench.post.pin,
        "and it is that version"
    );
    let fresh = asm::open_bench(&bench, tol);
    for row in asm::instance_rows(&fresh) {
        assert_eq!(
            row.status,
            viewer::nodes::RowStatus::Ok,
            "a fresh open resolves every instance: {row:?}"
        );
    }
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **Save writes back a version the evaluation holds beneath a
/// sub-assembly**: an outer assembly places the bench's, whose post is
/// then rewritten by hand with the store gone, so the version the
/// sub-assembly pins is held only in the outer evaluation's build of
/// the sub-assembly. Save writes it back from there. Red if the
/// evaluation is read for its top parts only.
#[test]
fn a_save_writes_back_a_version_held_beneath_a_sub_assembly() {
    let tol = Tol::witness();
    let bench = asm::bench("save-writes-back-nested", tol);
    let mut outer = DocSession::inline(Doc::empty_derived("save-nested-outer", tol), tol);
    let outer_path = bench.dir.join("save-nested-outer.pncad");
    let saved = outer.perform(SessionOp::Save(outer_path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    outer.pump();
    common::instance_in(&mut outer, file_id(&bench.asm_path, tol));
    for row in asm::instance_rows(&outer) {
        assert_eq!(
            row.status,
            viewer::nodes::RowStatus::Ok,
            "the sub-assembly builds: {row:?}"
        );
    }
    asm::drop_store(&bench);
    rewrite_by_hand(&bench, bench.post.id, tol);
    assert!(
        !serves(&bench.dir, &bench.post, tol),
        "no store holds the post"
    );

    let out = outer.perform(SessionOp::Save(outer_path));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        serves(&bench.dir, &bench.post, tol),
        "the post's pinned version, two levels down, is held again"
    );
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A session folder that stops scanning is read for nothing, and the
/// evaluation is still read**: two sessions over one bench, the first
/// opened while every part was held and the second after the shelf was
/// rewritten by hand with the store gone, so its evaluation holds the
/// posts and not the shelf; then the folder stops scanning (two files
/// claim the post's id). The first saves into an empty folder from its
/// evaluation alone, every pin held there. The second refuses with the
/// scan's `DuplicateId`, the reason the shelf could not be looked for,
/// and writes nothing. Red if a folder that does not scan blocks a save
/// the evaluation completes, or is read as a folder holding nothing.
#[test]
fn a_folder_that_stops_scanning_leaves_the_evaluation_as_the_source() {
    let tol = Tol::witness();
    let bench = asm::bench("save-unscanned-mixed", tol);
    let mut whole = asm::open_bench(&bench, tol);
    asm::drop_store(&bench);
    rewrite_by_hand(&bench, bench.shelf.id, tol);
    let mut partial = asm::open_bench(&bench, tol);
    let failed: Vec<bool> = asm::instance_rows(&partial)
        .iter()
        .map(|row| matches!(row.status, viewer::nodes::RowStatus::Failed { .. }))
        .collect();
    assert_eq!(
        failed.iter().filter(|f| **f).count(),
        1,
        "the second session holds the posts and not the shelf: {failed:?}"
    );
    let post_file = Workspace::open(&bench.dir).expect("scans").documents()[&bench.post.id].clone();
    std::fs::copy(&post_file, bench.dir.join("post-copy.pncad")).expect("copies");

    let elsewhere = common::tempdir("save-unscanned-mixed-whole");
    let out = whole.perform(SessionOp::Save(elsewhere.join("assembly.pncad")));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    for held in [bench.post, bench.shelf] {
        assert!(
            serves(&elsewhere, &held, tol),
            "every pinned version is held where it saved: {held:?}"
        );
    }

    let beside = common::tempdir("save-unscanned-mixed-partial");
    let target = beside.join("assembly.pncad");
    let refusal = partial
        .perform(SessionOp::Save(target.clone()))
        .refusal
        .expect("refuses: the shelf is held by nothing it can read");
    match &refusal {
        Refusal::Workspace(error) => assert!(
            matches!(&**error, WorkspaceError::DuplicateId { id, .. } if *id == bench.post.id),
            "{error:?}"
        ),
        other => panic!("the scan's refusal, got {other:?}"),
    }
    assert!(!target.exists(), "nothing was written");
    for dir in [elsewhere, beside, bench.dir] {
        std::fs::remove_dir_all(&dir).expect("removable");
    }
}

/// **A Save As into an empty folder carries the closure**: the
/// assembly saved where none of its parts' files are still resolves
/// every instance there, because the save copied each version it pins
/// into the new folder's store.
#[test]
fn a_save_as_into_an_empty_folder_carries_the_closure() {
    let tol = Tol::witness();
    let bench = asm::bench("save-as-closure", tol);
    let mut session = asm::open_bench(&bench, tol);
    let elsewhere = common::tempdir("save-as-closure-empty");
    let target = elsewhere.join("assembly.pncad");
    let saved = session.perform(SessionOp::Save(target.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);

    let store = Workspace::open(&elsewhere).expect("scans");
    assert_eq!(
        store.documents().len(),
        1,
        "the folder holds the assembly's file alone"
    );
    for part in [&bench.post, &bench.shelf] {
        store
            .resolve(part, tol)
            .unwrap_or_else(|e| panic!("the pinned part is carried: {e}"));
    }
    session.pump();
    let rows = session.node_rows();
    assert!(
        !viewer::nodes::has_faults(&rows),
        "every instance resolves in the new folder: {rows:?}"
    );
    std::fs::remove_dir_all(&elsewhere).expect("removable");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **Two documents created under one name are two parts**: each
/// `NewDocument` mints its own id, so the second, saved at the first's
/// file, refuses that it would replace another document instead of
/// resaving over it.
#[test]
fn a_second_new_document_of_one_name_refuses_to_save_over_the_first() {
    let tol = Tol::witness();
    let new_bracket = || {
        let mut session = DocSession::inline(Doc::empty_derived("save-fork-name-start", tol), tol);
        let created = session.perform(SessionOp::NewDocument {
            name: "bracket".to_owned(),
        });
        assert!(created.refusal.is_none(), "{:?}", created.refusal);
        session
    };
    let mut first = new_bracket();
    let mut second = new_bracket();
    let first_id = first.committed_doc().id();
    assert_ne!(
        first_id,
        second.committed_doc().id(),
        "one name, two identities"
    );

    let dir = common::tempdir("save-fork-one-name");
    let file = dir.join("bracket.pncad");
    let saved = first.perform(SessionOp::Save(file.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    common::box_in(&mut second, [0.04, 0.02, 0.01]);
    let refusal = second
        .perform(SessionOp::Save(file.clone()))
        .refusal
        .expect("refuses: bracket.pncad holds the first document");
    assert!(
        matches!(
            refusal,
            Refusal::Workspace(ref error)
                if matches!(**error, WorkspaceError::SaveWouldReplaceDocument { id, .. } if id == first_id)
        ),
        "{refusal:?}"
    );
    assert_eq!(file_id(&file, tol), first_id, "the first document survives");
    assert!(
        docio::open(&file, tol)
            .expect("the file opens")
            .0
            .doc()
            .is_empty(),
        "and its content is the first's, not the second's box"
    );
    std::fs::remove_dir_all(&dir).expect("removable");
}

/// **A relative path with a folder** goes through `file_dir` and the
/// store's `root` comparison as spelled, and the file spelled absolute
/// is still the session's own, whose head it last read.
#[test]
fn a_save_at_a_relative_path_with_a_folder() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    let dir = common::tempdir("save-fork-rel");
    let cwd = std::env::current_dir().expect("cwd");
    let rel = pathdiff(&dir, &cwd);
    let out = session.perform(SessionOp::Save(rel.join("plate.pncad")));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(dir.join("plate.pncad").exists());

    // The same file spelled absolute names the head the session read:
    // another writer's save there makes this Save refuse, where an
    // overwrite would have gone through.
    let mut other = DocSession::inline(Doc::empty_derived("save-fork-rel-boot", tol), tol);
    assert!(
        other
            .perform(SessionOp::Open(dir.join("plate.pncad")))
            .refusal
            .is_none()
    );
    common::box_in(&mut other, [0.01, 0.01, 0.01]);
    assert!(
        other
            .perform(SessionOp::Save(dir.join("plate.pncad")))
            .refusal
            .is_none()
    );
    common::box_in(&mut session, [0.02, 0.02, 0.02]);
    match session
        .perform(SessionOp::Save(dir.join("plate.pncad")))
        .refusal
    {
        Some(Refusal::Workspace(error)) => assert!(
            matches!(&*error, WorkspaceError::HeadMoved { .. }),
            "{error:?}"
        ),
        other => panic!("the session's own file, spelled absolute, is its head: {other:?}"),
    }
    std::fs::remove_dir_all(&dir).expect("removable");
}

fn pathdiff(target: &std::path::Path, base: &std::path::Path) -> std::path::PathBuf {
    let mut up = std::path::PathBuf::new();
    for _ in base.components().skip(1) {
        up.push("..");
    }
    up.join(target.strip_prefix("/").expect("absolute"))
}

/// **A session folder that does not scan is not read as one holding
/// nothing**: two files there claiming one id since before the assembly
/// opened, so its evaluation holds no part either, the assembly saved
/// into an empty folder refuses with that scan's `DuplicateId`, the
/// reason its parts could not be copied, rather than `NotHeld`.
#[test]
fn a_save_as_from_a_folder_that_does_not_scan_says_why() {
    let tol = Tol::witness();
    let bench = asm::bench("save-as-unscanned", tol);
    let post_file = Workspace::open(&bench.dir).expect("scans").documents()[&bench.post.id].clone();
    std::fs::copy(&post_file, bench.dir.join("post-copy.pncad")).expect("copies");
    let mut session = asm::open_bench(&bench, tol);
    let elsewhere = common::tempdir("save-as-unscanned-empty");
    let refusal = session
        .perform(SessionOp::Save(elsewhere.join("assembly.pncad")))
        .refusal
        .expect("refuses: the parts' folder does not scan");
    match &refusal {
        Refusal::Workspace(error) => assert!(
            matches!(&**error, WorkspaceError::DuplicateId { id, .. } if *id == bench.post.id),
            "{error:?}"
        ),
        other => panic!("the scan's refusal, got {other:?}"),
    }
    assert!(
        !elsewhere.join("assembly.pncad").exists(),
        "nothing was written"
    );
    std::fs::remove_dir_all(&elsewhere).expect("removable");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}
