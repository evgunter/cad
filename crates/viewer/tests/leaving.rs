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
        assert_eq!(session.kept(), kept, "from memory");
        session.look_at_the_file();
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

/// **A folder that lost the history takes the next change**: the states
/// this session never read are gone with it, and hold nothing up.
#[test]
fn a_folder_that_lost_the_history_keeps_the_next_change() {
    let dir = common::tempdir("leaving-history-lost");
    let (mut first, path, edit) = saved(&dir);
    first.perform(edit(0.02));
    first.perform(edit(0.03));
    let mut session =
        DocSession::inline(common::parametric_plate(Tol::witness()).0, Tol::witness());
    session.perform(SessionOp::Open(path.clone()));
    std::fs::remove_dir_all(dir.join(".pncad-store/history")).expect("removes");
    session.look_at_the_file();
    let outcome = session.perform(edit(0.04));
    assert!(outcome.history.is_none(), "{:?}", outcome.history);
    session.look_at_the_file();
    assert_eq!(session.kept(), Kept::Folder);
    assert!(comes_back(&session, &path));
}

/// **What the disk no longer holds is not kept**, though the session
/// wrote it: the folder's history lost, the file lost, or another
/// document or nothing readable in its place. Put back, it is kept again.
#[test]
fn what_was_lost_from_the_disk_is_not_kept() {
    let dir = common::tempdir("leaving-lost");
    let (mut session, path, edit) = saved(&dir);
    let file = std::fs::read(&path).expect("reads");
    session.perform(edit(0.02));
    let mut looked = |kept, said: &str| {
        session.look_at_the_file();
        assert_eq!(session.kept(), kept, "{said}");
    };
    looked(Kept::Folder, "as written");
    let away = dir.with_extension("away");
    std::fs::rename(&dir, &away).expect("renames");
    looked(Kept::Nowhere, "no folder");
    std::fs::rename(&away, &dir).expect("renames");
    looked(Kept::Folder, "the folder again");
    std::fs::remove_file(&path).expect("removes");
    looked(Kept::Nowhere, "no file");
    std::fs::write(&path, b"no").expect("writes");
    looked(Kept::Nowhere, "not a document");
    let other = common::tempdir("leaving-lost-other");
    let mut fork = DocSession::inline(common::parametric_plate(Tol::witness()).0, Tol::witness());
    let beside = other.join("fork.pncad");
    fork.perform(SessionOp::SaveAsNewDocument(beside.clone()));
    std::fs::copy(&beside, &path).expect("copies");
    looked(Kept::Nowhere, "another document");
    std::fs::write(&path, file).expect("writes");
    looked(Kept::Folder, "the file again");
}

/// **A change to a file another writer saved since is nobody's**, once
/// the file is looked at, or a save has found that out: opening the file
/// reads the other writer's document. The file read again, or written
/// over, holds the session's.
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
    assert_eq!(session.kept(), Kept::Folder, "not looked at yet");
    session.look_at_the_file();
    assert_eq!(session.kept(), Kept::Nowhere);
    assert!(
        session
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_some()
    );
    assert_eq!(session.kept(), Kept::Nowhere);
    assert!(!comes_back(&session, &path));
    // The version the session read there is one Undo from the other
    // writer's.
    session.perform(SessionOp::Undo);
    assert_eq!(session.kept(), Kept::Folder);
    assert!(comes_back(&session, &path));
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
        // The form that asked stands too, its own Cancel above.
        driver.click("Cancel", 1).expect("clicked");
        driver.settle().expect("settles");
        quiet(&driver);
        click(&mut driver, "Cancel");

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

    /// **⌘Q on a Mac asks as the close button does**, since the app has no
    /// menu whose Quit would end it unasked; with nothing to lose it
    /// closes. ⌃⌘Q and ⌥⌘Q, Ctrl+Q elsewhere, and ⌘Q in a browser close
    /// nothing.
    ///
    /// Red where ⌘Q closes the window over unsaved work, or closes nothing
    /// with nothing to lose.
    #[test]
    fn quit_on_a_mac_asks_as_the_close_button_does() {
        use egui::{Key, Modifiers};
        // What a Mac's ⌘ arrives as.
        let cmd = Modifiers::MAC_CMD | Modifiers::COMMAND;
        let dir = common::tempdir("leaving-quit");
        let mut untouched = start(&dir);
        untouched.on_a_mac();
        untouched.key(Key::Q, cmd).expect("pressed");
        assert!(untouched.closed(), "nothing to lose");

        let mut driver = start(&dir);
        driver.on_a_mac();
        draw(&mut driver);
        driver.key(Key::Q, cmd).expect("pressed");
        assert!(!driver.closed());
        shown(&driver, "Closing the window closes untitled.");
        click(&mut driver, "Close the window");
        driver.settle().expect("settles");
        assert!(driver.closed());

        // ⌃⌘Q, a Mac's Lock Screen, and ⌥⌘Q are not Quit.
        let mut locked = start(&dir);
        locked.on_a_mac();
        draw(&mut locked);
        for other in [Modifiers::CTRL, Modifiers::ALT] {
            locked.key(Key::Q, cmd | other).expect("pressed");
            quiet(&locked);
            assert!(!locked.closed());
        }

        let mut elsewhere = start(&dir);
        draw(&mut elsewhere);
        elsewhere.key(Key::Q, Modifiers::COMMAND).expect("pressed");
        quiet(&elsewhere);
        assert!(!elsewhere.closed());

        let mut paged = start(&dir);
        paged.on_a_mac();
        paged.in_page();
        paged.key(Key::Q, cmd).expect("pressed");
        quiet(&paged);
        assert!(!paged.closed());
    }

    /// **A minimized window asks too**: it takes the close back, comes
    /// up, and asks once. With nothing to lose it closes as it is.
    #[test]
    fn closing_a_minimized_window_brings_it_up_to_ask() {
        let dir = common::tempdir("leaving-minimized");
        let mut untouched = start(&dir);
        assert!(!untouched.close_minimized().expect("settles"));
        assert!(untouched.closed(), "nothing to lose");

        let mut driver = start(&dir);
        draw(&mut driver);
        assert!(driver.close_minimized().expect("settles"), "brought up");
        assert!(!driver.closed());
        shown(&driver, "Closing the window closes untitled.");
        click(&mut driver, "Cancel");
        quiet(&driver);
        assert!(!driver.closed());
        assert!(driver.close_minimized().expect("settles"), "asked again");
        click(&mut driver, "Close the window");
        driver.settle().expect("settles");
        assert!(driver.closed());
    }

    /// **What a frame's own input makes counts for a close in the same
    /// frame**: an edit a click commits, and text typed in a field. The
    /// close is asked about once.
    #[test]
    fn a_close_in_the_frame_of_an_edit_asks() {
        let dir = common::tempdir("leaving-same-frame");
        let mut drawn = start(&dir);
        click(&mut drawn, "Add");
        let at = drawn.find("New profile", 0).expect("on screen");
        drawn.step(vec![egui::Event::PointerMoved(at)]);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        drawn.step(vec![button(true)]);
        assert_eq!(drawn.session().history().len(), 1, "not made yet");
        drawn.close_with_the_next_frame();
        drawn.step(vec![button(false)]);
        assert_eq!(drawn.session().history().len(), 2, "made in that frame");

        let mut typed = start(&dir);
        click(&mut typed, "New variable…");
        typed.close_with_the_next_frame();
        typed.type_text("wall_gap").expect("typed");

        for driver in [&mut drawn, &mut typed] {
            driver.settle().expect("settles");
            assert!(!driver.closed());
            shown(driver, "Closing the window closes untitled.");
            driver
                .key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("pressed");
            driver.settle().expect("settles");
            quiet(driver);
            assert!(!driver.closed());
        }
    }

    /// **A second close while the question stands is judged anew**: still
    /// asked about, and with nothing left to lose it closes.
    #[test]
    fn a_second_close_is_judged_anew() {
        let mut driver = start(&common::tempdir("leaving-close-anew"));
        draw(&mut driver);
        for _ in 0..2 {
            driver.close_window().expect("settles");
            assert!(!driver.closed());
            shown(&driver, LOST);
        }
        click(&mut driver, "Undo");
        driver.close_window().expect("settles");
        assert!(driver.closed(), "{}", driver.dump());
    }

    /// **What opens is what the file holds when it opens**, and a file
    /// that no longer reads by then is refused, the document standing.
    #[test]
    fn yes_reads_the_file_again() {
        let dir = common::tempdir("leaving-read-again");
        let (_, path, _) = saved(&dir);
        let read = std::fs::read(&path).expect("reads");
        let mut driver = start(&dir);
        draw(&mut driver);
        let work = driver.session().committed_doc().clone();
        for gone in [true, false] {
            driver.choose_to_open(path.clone()).expect("settles");
            shown(&driver, "Opening plate.pncad closes untitled.");
            if gone {
                std::fs::write(&path, b"no").expect("writes");
            }
            click(&mut driver, "Open it");
            quiet(&driver);
            assert_eq!(driver.session().committed_doc() == &work, gone);
            std::fs::write(&path, &read).expect("writes");
        }
        assert_eq!(driver.session().path(), Some(path.as_path()));
    }

    /// **An Escape at a menu open beside the question closes the menu**,
    /// and the question stands until the next one.
    #[test]
    fn escape_closes_a_menu_before_the_question() {
        let mut driver = start(&common::tempdir("leaving-menu-escape"));
        draw(&mut driver);
        driver.close_window().expect("settles");
        click(&mut driver, "Add");
        shown(&driver, "New profile");
        for menu in [true, false] {
            driver
                .key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("pressed");
            driver.settle().expect("settles");
            assert_eq!(driver.shows("Unsaved work"), menu, "{}", driver.dump());
            assert!(!driver.shows("New profile"), "{}", driver.dump());
        }
    }

    /// **Another writer's save is found at New…**, with no save pressed
    /// first, and by a Save pressed under the question, which stops
    /// saying that Save keeps the work.
    #[test]
    fn another_writers_save_is_found_at_the_door_and_by_save() {
        for under in [false, true] {
            let dir = common::tempdir("leaving-found");
            let (mut theirs, path, edit) = saved(&dir);
            let mut driver = start(&dir);
            driver.choose_to_open(path.clone()).expect("settles");
            draw(&mut driver);
            if under {
                // A fork, so that the question is asked before their save.
                click(&mut driver, "Undo");
                click(&mut driver, "Add");
                click(&mut driver, "New ring tube");
                driver.close_window().expect("settles");
                shown(&driver, "Save keeps them.");
            }
            theirs.perform(edit(0.05));
            let outcome = theirs.perform(super::SessionOp::Save(path));
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            if under {
                click(&mut driver, "Save");
            } else {
                create(&mut driver, "second");
            }
            shown(&driver, "Another writer has saved plate.pncad since");
            assert!(!driver.dump().contains("Save keeps them."));
        }
    }

    /// **An Escape held down at the question answers it alone**: its
    /// repeats close nothing behind it, and the next press does.
    #[test]
    fn a_held_escape_answers_the_question_alone() {
        let mut driver = start(&common::tempdir("leaving-held-escape"));
        draw(&mut driver);
        click(&mut driver, "Controls");
        let guide = |driver: &Driver| driver.dump().matches("Controls").count();
        let open = guide(&driver);
        driver.close_window().expect("settles");
        shown(&driver, LOST);
        let press = || egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for _ in 0..3 {
            driver.step(vec![press()]);
        }
        driver.step(vec![press(), press()]);
        quiet(&driver);
        assert_eq!(guide(&driver), open, "{}", driver.dump());
        // Released where the window did not hear it.
        driver.step(vec![egui::Event::WindowFocused(false)]);
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        assert_eq!(guide(&driver), open - 1, "{}", driver.dump());
    }

    /// **Where Save As… can put up no dialog, the question names no way
    /// to keep the work.**
    #[test]
    fn the_question_offers_no_save_the_machine_cannot_make() {
        let mut driver = start(&common::tempdir("leaving-no-dialog"));
        driver.without_dialogs();
        draw(&mut driver);
        create(&mut driver, "fresh");
        shown(&driver, LOST);
        assert!(
            !driver.dump().contains("Save As… keeps"),
            "{}",
            driver.dump()
        );
    }

    /// **Escape at the question leaves the field with the keyboard, and
    /// its text.**
    #[test]
    fn escape_at_the_question_keeps_a_fields_text() {
        let mut driver = start(&common::tempdir("leaving-escape-field"));
        click(&mut driver, "New variable…");
        driver.type_text("wall_gap").expect("typed");
        driver.close_window().expect("settles");
        shown(&driver, "“wall_gap”, typed in a field");
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        quiet(&driver);
        driver.type_text("s").expect("typed");
        shown(&driver, "wall_gaps");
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
        let ways = "Another writer has saved plate.pncad since: Save, then “Overwrite \
                    plate.pncad” or “Save as a new document, plate-new.pncad”, keeps them.";
        assert!(
            driver.dump().replace('⏎', " ").contains(ways),
            "{}",
            driver.dump()
        );
        assert!(
            driver.shows("Reopen plate.pncad"),
            "the choice still stands"
        );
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
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        quiet(&driver);
        // The chooser is as it was.
        click(&mut driver, "Open part.pncad");
        click(&mut driver, "Open it");
        assert!(!driver.shows("Rescan"), "{}", driver.dump());
        assert_eq!(
            driver.session().path(),
            Some(dir.join("part.pncad").as_path())
        );
    }
}
