//! **Leaving the open document**: Open…, New… and closing the window ask
//! first exactly where work would be lost for good, and the question
//! names it.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::path::{Path, PathBuf};

use crate::common;
use pncad::geom_core::Tol;
use viewer::props::SlotValue;
use viewer::session::{DocSession, Kept, SessionOp};

/// A plate saved in `dir`, its session, and an edit of it to `thickness`.
fn saved(dir: &Path) -> (DocSession, PathBuf, impl Fn(f64) -> SessionOp + use<>) {
    let tol = Tol::witness();
    let (doc, ..) = common::parametric_plate(tol);
    let var = common::thickness_var(&doc);
    let path = dir.join("plate.pncad");
    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::Save(path.clone()));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let edit = move |thickness| SessionOp::SetVariable {
        var,
        value: SlotValue::Continuous(thickness),
    };
    (session, path, edit)
}

/// Whether opening `path` again reaches the document `session` holds, by
/// Undo alone or Redo alone.
fn comes_back(session: &DocSession, path: &Path) -> bool {
    [SessionOp::Undo, SessionOp::Redo].into_iter().any(|step| {
        let mut again =
            DocSession::inline(common::parametric_plate(Tol::witness()).0, Tol::witness());
        assert!(
            again
                .perform(SessionOp::Open(path.to_path_buf()))
                .refusal
                .is_none()
        );
        loop {
            if again.committed_doc() == session.committed_doc() {
                return true;
            }
            if again.perform(step.clone()).refusal.is_some() {
                return false;
            }
        }
    })
}

/// **A saved document's changes are its folder's, up to a fork**: what
/// `kept` says is what opening the file again finds, after edits, after
/// an undo behind the save, and past a branch, which a reopened Redo
/// does not choose.
#[test]
fn a_folder_keeps_the_changes_a_reopened_file_reaches() {
    let dir = common::tempdir("leaving-folder");
    let (mut session, path, edit) = saved(&dir);
    let mut stands = |op: Option<SessionOp>, kept| {
        if let Some(op) = op {
            let outcome = session.perform(op);
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        }
        assert_eq!(session.kept(), kept);
        assert_eq!(
            comes_back(&session, &path),
            kept != Kept::Nowhere,
            "{kept:?}"
        );
    };
    stands(None, Kept::File);
    stands(Some(edit(0.02)), Kept::Folder);
    stands(Some(edit(0.03)), Kept::Folder);
    stands(Some(SessionOp::Save(path.clone())), Kept::File);
    // Behind the save.
    stands(Some(SessionOp::Undo), Kept::Folder);
    // On another branch than the file.
    stands(Some(edit(0.04)), Kept::Nowhere);
    stands(Some(SessionOp::Undo), Kept::Folder);
    stands(Some(SessionOp::Undo), Kept::Folder);
    // Past a fork, on the branch made first.
    stands(Some(SessionOp::Save(path.clone())), Kept::File);
    stands(Some(edit(0.02)), Kept::Folder);
    stands(Some(edit(0.03)), Kept::Nowhere);
}

/// **A version the history holds twice** is reached only where both
/// places reach the change, since the store says which of them a file
/// opened again stands on.
#[test]
fn a_file_at_two_places_of_the_history_keeps_what_both_reach() {
    let dir = common::tempdir("leaving-twice");
    let (mut session, _, edit) = saved(&dir);
    // One branch off the saved version, then back to it on another.
    session.perform(edit(0.04));
    session.perform(SessionOp::Undo);
    session.perform(edit(0.02));
    session.perform(edit(0.008));
    assert_eq!(session.kept(), Kept::File, "the saved version, again");
    session.perform(edit(0.03));
    assert_eq!(session.kept(), Kept::Nowhere);
}

/// **A change the folder refused to keep is nobody's.**
#[test]
fn a_change_the_folder_did_not_take_is_not_kept() {
    let dir = common::tempdir("leaving-unkept");
    let (mut session, _, edit) = saved(&dir);
    assert!(session.perform(edit(0.02)).history.is_none(), "written");
    assert_eq!(session.kept(), Kept::Folder);
    std::fs::remove_dir_all(&dir).expect("removes");
    std::fs::write(&dir, b"").expect("a file where the folder was");
    assert!(session.perform(edit(0.03)).history.is_some(), "refused");
    assert_eq!(session.kept(), Kept::Nowhere);
    std::fs::remove_file(&dir).expect("removes");
}

/// **A change to a file another writer saved since is nobody's**, once a
/// save has found that out: opening the file reads the other writer's
/// document. The file read again, or written over, holds the session's.
#[test]
fn a_change_to_a_file_another_writer_saved_is_not_kept() {
    let dir = common::tempdir("leaving-moved");
    let (mut session, path, edit) = saved(&dir);
    let mut other = DocSession::inline(common::parametric_plate(Tol::witness()).0, Tol::witness());
    for op in [
        SessionOp::Open(path.clone()),
        edit(0.05),
        SessionOp::Save(path.clone()),
    ] {
        assert!(other.perform(op).refusal.is_none());
    }
    session.perform(edit(0.02));
    assert_eq!(session.kept(), Kept::Folder, "nothing says otherwise yet");
    assert!(
        session
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_some()
    );
    assert_eq!(session.kept(), Kept::Nowhere);
    assert!(!comes_back(&session, &path));
    // Nor is the version the session read there, which the file no
    // longer holds.
    session.perform(SessionOp::Undo);
    assert_eq!(session.kept(), Kept::Nowhere);
    session.perform(SessionOp::Redo);
    session.perform(SessionOp::Overwrite(path));
    assert_eq!(session.kept(), Kept::File);
    session.perform(edit(0.03));
    assert_eq!(session.kept(), Kept::Folder);
}

#[cfg(feature = "app")]
mod driven {
    use super::{Path, PathBuf, Tol, common, saved};
    use viewer::app::drive::Driver;

    const LOST: &str = "has changes that no file holds, and they are lost.";

    fn start(dir: &Path) -> Driver {
        Driver::start(dir.join("prefs.toml"), Tol::witness()).expect("the app starts")
    }

    fn click(driver: &mut Driver, label: &str) {
        driver
            .click(label, 0)
            .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
        driver.settle().expect("settles");
    }

    fn draw(driver: &mut Driver) {
        let before = driver.session().history().len();
        click(driver, "Add");
        click(driver, "New profile");
        assert_eq!(driver.session().history().len(), before + 1, "one edit");
    }

    /// New…, up to its Create document.
    fn create(driver: &mut Driver, name: &str) {
        click(driver, "New…");
        driver.type_text(name).expect("typed");
        click(driver, "Create document");
    }

    fn shown(driver: &Driver, said: &str) {
        assert!(driver.dump().contains(said), "{said}\n{}", driver.dump());
    }

    fn quiet(driver: &Driver) {
        assert!(!driver.shows("Unsaved work"), "{}", driver.dump());
    }

    /// A saved plate, for Open… to choose.
    fn plate(dir: &Path) -> PathBuf {
        saved(dir).1
    }

    /// **A document never saved is asked about** by New… and by Open…:
    /// Cancel keeps it with its history, and yes goes ahead with what was
    /// asked.
    #[test]
    fn new_and_open_ask_before_replacing_what_was_never_saved() {
        let dir = common::tempdir("leaving-never-saved");
        let path = plate(&dir);
        let mut driver = start(&dir);
        create(&mut driver, "first");
        quiet(&driver);
        assert!(driver.shows("first"), "{}", driver.dump());

        draw(&mut driver);
        let work = driver.session().committed_doc().clone();
        create(&mut driver, "second");
        shown(&driver, "Creating second closes first.");
        shown(&driver, LOST);
        shown(&driver, "Save As… keeps them in a file.");
        assert_eq!(driver.session().committed_doc(), &work, "asked, not done");
        click(&mut driver, "Cancel");
        quiet(&driver);

        driver.choose_to_open(path.clone()).expect("settles");
        shown(&driver, "Opening plate.pncad closes first.");
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        quiet(&driver);
        assert_eq!(driver.session().committed_doc(), &work, "kept");
        assert_eq!(driver.session().history().len(), 2, "with its history");

        create(&mut driver, "third");
        click(&mut driver, "Create it");
        quiet(&driver);
        assert!(driver.shows("third"), "{}", driver.dump());
        assert_eq!(driver.session().history().len(), 1);

        draw(&mut driver);
        driver.choose_to_open(path.clone()).expect("settles");
        click(&mut driver, "Open it");
        quiet(&driver);
        assert_eq!(driver.session().path(), Some(path.as_path()));
    }

    /// **A document with a file is left without a question**, by each
    /// door: its folder keeps its changes.
    #[test]
    fn a_saved_documents_changes_are_not_asked_about() {
        let dir = common::tempdir("leaving-saved");
        let path = plate(&dir);
        let mut driver = start(&dir);
        driver.choose_to_open(path.clone()).expect("settles");
        draw(&mut driver);
        create(&mut driver, "fresh");
        quiet(&driver);
        assert!(driver.session().path().is_none(), "replaced");

        driver.choose_to_open(path.clone()).expect("settles");
        quiet(&driver);
        assert_eq!(driver.session().path(), Some(path.as_path()));
        click(&mut driver, "Redo");
        driver.choose_to_open(path).expect("settles");
        quiet(&driver);
        assert!(!driver.closed());
        click(&mut driver, "Redo");
        driver.close_window().expect("settles");
        assert!(driver.closed());
    }

    /// **A change past a fork is asked about**, and Save is what keeps
    /// it.
    #[test]
    fn a_saved_documents_other_branch_is_asked_about() {
        let dir = common::tempdir("leaving-fork");
        let path = plate(&dir);
        let mut driver = start(&dir);
        driver.choose_to_open(path).expect("settles");
        draw(&mut driver);
        click(&mut driver, "Undo");
        click(&mut driver, "Add");
        click(&mut driver, "New ring tube");
        create(&mut driver, "fresh");
        shown(&driver, "Creating fresh closes plate.");
        shown(&driver, LOST);
        shown(&driver, "Save keeps them.");
        click(&mut driver, "Save");
        assert!(!driver.dump().contains(LOST), "{}", driver.dump());
        click(&mut driver, "Create it");
        assert!(driver.shows("fresh"), "{}", driver.dump());
    }

    /// **Closing the window asks**: Cancel leaves it open, asking again
    /// asks again, and yes closes it. With nothing to lose it closes.
    #[test]
    fn closing_the_window_asks_exactly_while_something_would_be_lost() {
        let dir = common::tempdir("leaving-close");
        let mut untouched = start(&dir);
        untouched.close_window().expect("settles");
        assert!(untouched.closed(), "nothing to lose");

        let mut driver = start(&dir);
        draw(&mut driver);
        for _ in 0..2 {
            driver.close_window().expect("settles");
            assert!(!driver.closed());
            shown(&driver, "Closing the window closes untitled.");
            shown(&driver, LOST);
            click(&mut driver, "Cancel");
            quiet(&driver);
            assert!(!driver.closed());
        }
        driver.close_window().expect("settles");
        click(&mut driver, "Close the window");
        driver.settle().expect("settles");
        assert!(driver.closed());
    }

    /// **The window takes a create form's text with it**, which New…
    /// keeps for the next document: only closing asks.
    #[test]
    fn closing_the_window_asks_over_what_a_create_form_holds() {
        let mut driver = start(&common::tempdir("leaving-form"));
        click(&mut driver, "New variable…");
        driver.type_text("wall_gap").expect("typed");
        driver.settle().expect("settles");
        create(&mut driver, "fresh");
        quiet(&driver);
        assert!(driver.shows("fresh"), "{}", driver.dump());
        driver.close_window().expect("settles");
        assert!(!driver.closed(), "{}", driver.dump());
        shown(&driver, "Closing the window closes fresh.");
        shown(&driver, "“wall_gap”, typed in a field");
    }

    /// **The browser's New… asks too**, in the browser's words.
    #[test]
    fn the_browsers_new_asks() {
        let dir = common::tempdir("leaving-browser-new");
        let mut driver = start(&dir);
        let page = driver.in_page();
        driver.settle().expect("settles");
        draw(&mut driver);
        create(&mut driver, "fresh");
        shown(&driver, "Creating fresh closes untitled.");
        shown(&driver, "Save As… downloads untitled first.");
        click(&mut driver, "Save As…");
        assert_eq!(page.downloads().len(), 1);
        shown(&driver, "untitled.pncad was handed to the browser.");
        click(&mut driver, "Create it");
        assert!(driver.shows("fresh"), "{}", driver.dump());
        quiet(&driver);
    }

    /// **The other doors that open a file ask too**: Reopen after a
    /// refused save, over the changes it would drop, and the part
    /// chooser's button that opens a listed document.
    #[test]
    fn reopen_and_the_part_chooser_ask() {
        let dir = common::tempdir("leaving-reopen");
        let path = plate(&dir);
        let mut driver = start(&dir);
        driver.choose_to_open(path.clone()).expect("settles");
        let mut other = viewer::session::DocSession::inline(
            common::parametric_plate(Tol::witness()).0,
            Tol::witness(),
        );
        let var = common::thickness_var(other.committed_doc());
        use viewer::session::SessionOp;
        for op in [
            SessionOp::Open(path.clone()),
            SessionOp::SetVariable {
                var,
                value: viewer::props::SlotValue::Continuous(0.05),
            },
            SessionOp::Save(path.clone()),
        ] {
            assert!(other.perform(op).refusal.is_none());
        }
        draw(&mut driver);
        let work = driver.session().committed_doc().clone();
        click(&mut driver, "Save");
        click(&mut driver, "Reopen plate.pncad");
        shown(&driver, "Opening plate.pncad closes plate.");
        shown(&driver, LOST);
        assert_eq!(driver.session().committed_doc(), &work, "asked, not done");
        click(&mut driver, "Open it");
        assert_eq!(driver.session().committed_doc(), other.committed_doc());

        // A document with no product, for the chooser to offer to open.
        let mut part = start(&dir);
        part.save(&dir.join("part.pncad")).expect("saves");
        draw(&mut driver);
        // Past a fork, so the folder does not bring it back.
        click(&mut driver, "Undo");
        click(&mut driver, "Add");
        click(&mut driver, "New ring tube");
        click(&mut driver, "Assemble");
        click(&mut driver, "Add part…");
        click(&mut driver, "Open part.pncad");
        shown(&driver, "Opening part.pncad closes plate.");
        click(&mut driver, "Open it");
        assert_eq!(
            driver.session().path(),
            Some(dir.join("part.pncad").as_path())
        );
    }
}
