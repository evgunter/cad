//! **Reviewer's rows on leaving the open document**: where a saved
//! document goes unasked though opening its file again does not bring its
//! changes back, what Cancel leaves as it was, and whether the question's
//! sentences are true.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::path::{Path, PathBuf};

use crate::common;
use pncad::geom_core::Tol;
use viewer::props::SlotValue;
use viewer::session::{DocSession, Kept, SessionOp};

fn session() -> DocSession {
    let tol = Tol::witness();
    DocSession::inline(common::parametric_plate(tol).0, tol)
}

fn run(session: &mut DocSession, op: SessionOp) {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

fn edit(session: &DocSession, thickness: f64) -> SessionOp {
    SessionOp::SetVariable {
        var: common::thickness_var(session.committed_doc()),
        value: SlotValue::Continuous(thickness),
    }
}

/// Two sessions on one saved plate in `dir`.
fn two(dir: &Path) -> (DocSession, DocSession, PathBuf) {
    let path = dir.join("plate.pncad");
    let (mut mine, mut theirs) = (session(), session());
    run(&mut mine, SessionOp::Save(path.clone()));
    run(&mut theirs, SessionOp::Open(path.clone()));
    (mine, theirs, path)
}

/// Whether opening `path` again reaches `session`'s document, by Undo
/// alone or Redo alone.
fn comes_back(session: &DocSession, path: &Path) -> bool {
    [SessionOp::Undo, SessionOp::Redo].into_iter().any(|step| {
        let mut again = self::session();
        run(&mut again, SessionOp::Open(path.to_path_buf()));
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

/// **Another writer's save is asked about before a save of one's own
/// finds it**: the person edits, never presses Save, and leaves. The
/// file came from another folder, so this one's history shows no sign of
/// it, and only the file's version tells.
#[test]
fn a_file_another_writer_saved_keeps_nothing_before_a_save_finds_out() {
    let dir = common::tempdir("leaving-review-unfound");
    let path = dir.join("plate.pncad");
    let mut mine = session();
    run(&mut mine, SessionOp::Save(path.clone()));
    let away = common::tempdir("leaving-review-unfound-away").join("plate.pncad");
    std::fs::copy(&path, &away).expect("copies");
    let mut theirs = session();
    run(&mut theirs, SessionOp::Open(away.clone()));
    let op = edit(&theirs, 0.05);
    run(&mut theirs, op);
    run(&mut theirs, SessionOp::Save(away.clone()));
    std::fs::copy(&away, &path).expect("copies");
    let op = edit(&mine, 0.02);
    run(&mut mine, op);
    assert!(!comes_back(&mine, &path), "the premise");
    mine.look_at_the_file();
    assert_eq!(mine.kept(), Kept::Nowhere);
}

/// **Two windows on one file, neither saving**: each one's edit forks the
/// folder's history, so a reopened Redo reaches neither.
#[test]
fn a_fork_another_window_made_keeps_nothing() {
    let dir = common::tempdir("leaving-review-two-windows");
    let (mut mine, mut theirs, path) = two(&dir);
    let op = edit(&theirs, 0.05);
    run(&mut theirs, op);
    let op = edit(&mine, 0.02);
    run(&mut mine, op);
    assert!(!comes_back(&mine, &path), "the premise");
    mine.look_at_the_file();
    assert_eq!(mine.kept(), Kept::Nowhere);
}

/// **After each kind of save, `kept` is what a reopen finds**: over
/// another writer's file, as a new document, and to another folder.
#[test]
fn a_change_after_each_kind_of_save_comes_back() {
    let dir = common::tempdir("leaving-review-saves");
    let (mut mine, mut theirs, path) = two(&dir);
    let op = edit(&theirs, 0.05);
    run(&mut theirs, op);
    run(&mut theirs, SessionOp::Save(path.clone()));
    let op = edit(&mine, 0.02);
    run(&mut mine, op);
    run(&mut mine, SessionOp::Overwrite(path.clone()));
    let fork = dir.join("fork.pncad");
    let far = common::tempdir("leaving-review-saves-far").join("plate.pncad");
    for (at, save) in [
        (path.clone(), None),
        (fork.clone(), Some(SessionOp::SaveAsNewDocument(fork))),
        (far.clone(), Some(SessionOp::Save(far))),
    ] {
        if let Some(save) = save {
            run(&mut mine, save);
            assert_eq!(mine.kept(), Kept::File, "{at:?}");
        }
        let before = mine.committed_doc().clone();
        for thickness in [0.03, 0.04] {
            let op = edit(&mine, thickness);
            run(&mut mine, op);
            mine.look_at_the_file();
            assert_eq!(mine.kept(), Kept::Folder, "{at:?}");
            assert!(comes_back(&mine, &at), "{at:?}");
        }
        while mine.committed_doc() != &before {
            run(&mut mine, SessionOp::Undo);
        }
    }
}

/// The files under `dir`, at any depth, that `named` picks.
fn files(dir: &Path, named: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("reads") {
        let path = entry.expect("reads").path();
        if path.is_dir() {
            found.extend(files(&path, named));
        } else if named(&path) {
            found.push(path);
        }
    }
    found
}

/// **A state the folder has lost is not kept**, though its node is still
/// there: Redo names the change and cannot read it.
#[test]
fn a_change_whose_state_the_folder_lost_is_not_kept() {
    let dir = common::tempdir("leaving-review-state-lost");
    let path = dir.join("plate.pncad");
    let mut mine = session();
    run(&mut mine, SessionOp::Save(path.clone()));
    let before = files(&dir, &|_| true);
    let op = edit(&mine, 0.02);
    run(&mut mine, op);
    let mut lost = 0;
    for made in files(&dir, &|path| !before.contains(&path.to_path_buf())) {
        let text = std::fs::read(&made).expect("reads");
        if !text.starts_with(b"pncad-history-node") {
            std::fs::remove_file(&made).expect("removes");
            lost += 1;
        }
    }
    assert_eq!(lost, 1, "the premise: the edit's state alone");
    assert!(!comes_back(&mine, &path), "the premise");
    mine.look_at_the_file();
    assert_eq!(mine.kept(), Kept::Nowhere);
}

#[cfg(feature = "app")]
mod driven {
    use super::{Path, SessionOp, Tol, common, edit, run, two};
    use viewer::app::drive::Driver;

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
        click(driver, "Add");
        click(driver, "New profile");
    }

    /// **Closing the window over a file another writer saved asks**, with
    /// no save pressed first.
    #[test]
    fn closing_over_another_writers_file_asks() {
        let dir = common::tempdir("leaving-review-close-unfound");
        let (_, mut theirs, path) = two(&dir);
        let mut driver = start(&dir);
        driver.choose_to_open(path.clone()).expect("settles");
        let op = edit(&theirs, 0.05);
        run(&mut theirs, op);
        run(&mut theirs, SessionOp::Save(path.clone()));
        draw(&mut driver);
        assert!(!super::comes_back(driver.session(), &path), "the premise");
        driver.close_window().expect("settles");
        assert!(!driver.closed(), "{}", driver.dump());
    }

    /// **The question offers only a way that keeps the work**: after
    /// another writer's save, Save is what has just been refused.
    #[test]
    fn the_question_does_not_offer_the_save_that_was_refused() {
        let dir = common::tempdir("leaving-review-save-keeps");
        let (_, mut theirs, path) = two(&dir);
        let mut driver = start(&dir);
        driver.choose_to_open(path.clone()).expect("settles");
        let op = edit(&theirs, 0.05);
        run(&mut theirs, op);
        run(&mut theirs, SessionOp::Save(path));
        draw(&mut driver);
        click(&mut driver, "Save");
        click(&mut driver, "Reopen plate.pncad");
        assert!(driver.shows("Unsaved work"), "{}", driver.dump());
        let offered = driver.dump().contains("Save keeps them.");
        click(&mut driver, "Save");
        let kept = driver.session().kept() == viewer::session::Kept::File;
        assert_eq!(offered, kept, "Save keeps them\n{}", driver.dump());
    }

    /// **Cancel gives back the form that asked**: the name typed for
    /// New….
    #[test]
    fn cancel_keeps_the_name_typed_for_a_new_document() {
        let mut driver = start(&common::tempdir("leaving-review-new-name"));
        draw(&mut driver);
        click(&mut driver, "New…");
        driver.type_text("bracket_mk2").expect("typed");
        click(&mut driver, "Create document");
        assert!(driver.shows("Unsaved work"), "{}", driver.dump());
        // The form's own Cancel is above the question's.
        let cancels = driver.screen().iter().filter(|l| l.text == "Cancel");
        assert_eq!(cancels.count(), 2, "{}", driver.dump());
        driver.click("Cancel", 1).expect("clicked");
        driver.settle().expect("settles");
        assert!(!driver.shows("Unsaved work"), "{}", driver.dump());
        assert!(driver.dump().contains("bracket_mk2"), "{}", driver.dump());
    }

    /// **Escape answers the question and nothing else**: a window open
    /// beside it stays.
    #[test]
    fn escape_at_the_question_leaves_the_other_windows() {
        let mut driver = start(&common::tempdir("leaving-review-escape"));
        draw(&mut driver);
        click(&mut driver, "Controls");
        let pages = |driver: &Driver| driver.dump().matches("Controls").count();
        let open = pages(&driver);
        assert!(open > 1, "the premise\n{}", driver.dump());
        driver.close_window().expect("settles");
        assert!(driver.shows("Unsaved work"), "{}", driver.dump());
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        driver.settle().expect("settles");
        assert!(!driver.shows("Unsaved work"), "{}", driver.dump());
        assert_eq!(pages(&driver), open, "{}", driver.dump());
    }

    /// **A file that does not open closes nothing, so it asks nothing**,
    /// as a browser's Open… does.
    #[test]
    fn a_damaged_file_is_refused_without_a_question() {
        let dir = common::tempdir("leaving-review-damaged");
        let bad = dir.join("bad.pncad");
        std::fs::write(&bad, b"no").expect("writes");
        let mut driver = start(&dir);
        draw(&mut driver);
        driver.choose_to_open(bad).expect("settles");
        assert!(!driver.shows("Unsaved work"), "{}", driver.dump());
        assert!(driver.dump().contains("header line"), "{}", driver.dump());
    }

    /// **The question stands over the document as it becomes**: undone
    /// to its start under the question, it closes without another word;
    /// and a second door takes the question over.
    #[test]
    fn the_question_follows_the_document_and_the_last_door() {
        let mut driver = start(&common::tempdir("leaving-review-follows"));
        draw(&mut driver);
        let work = driver.session().committed_doc().clone();
        driver.close_window().expect("settles");
        click(&mut driver, "New…");
        driver.type_text("second").expect("typed");
        click(&mut driver, "Create document");
        assert!(driver.shows("Create it"), "{}", driver.dump());
        assert!(!driver.shows("Close the window"), "{}", driver.dump());
        assert_eq!(driver.session().committed_doc(), &work);
        click(&mut driver, "Undo");
        assert!(
            !driver.dump().contains("no file holds"),
            "{}",
            driver.dump()
        );
        click(&mut driver, "Redo");
        assert!(driver.dump().contains("no file holds"), "{}", driver.dump());
        click(&mut driver, "Create it");
        assert!(driver.shows("second"), "{}", driver.dump());
        assert!(!driver.closed());
    }

    /// A plate opened from `path` with its edit past a fork.
    fn forked(dir: &Path, path: &Path) -> Driver {
        let mut driver = start(dir);
        driver.choose_to_open(path.to_path_buf()).expect("settles");
        draw(&mut driver);
        click(&mut driver, "Undo");
        click(&mut driver, "Add");
        click(&mut driver, "New ring tube");
        driver
    }

    /// **Save under the question keeps the work, and yes then opens the
    /// file that holds it**: the file asked for is the document's own,
    /// which Save has just written.
    #[test]
    fn saved_under_the_question_the_own_file_opens_as_saved() {
        let dir = common::tempdir("leaving-review-own-file");
        let (_, _, path) = two(&dir);
        let mut driver = forked(&dir, &path);
        let work = driver.session().committed_doc().clone();
        driver.choose_to_open(path).expect("settles");
        assert!(
            driver.dump().contains("Save keeps them."),
            "{}",
            driver.dump()
        );
        click(&mut driver, "Save");
        assert_eq!(driver.session().kept(), viewer::session::Kept::File);
        click(&mut driver, "Open it");
        assert_eq!(driver.session().committed_doc(), &work, "{}", driver.dump());
    }

    /// **Yes loses only what was asked about**: the question named a
    /// typed text, and another writer's save has since made the edit
    /// one that no reopen reaches.
    #[test]
    fn yes_does_not_lose_what_came_to_be_lost_since() {
        let dir = common::tempdir("leaving-review-since");
        let (_, mut theirs, path) = two(&dir);
        let mut driver = start(&dir);
        driver.choose_to_open(path.clone()).expect("settles");
        draw(&mut driver);
        click(&mut driver, "New variable…");
        driver.type_text("wall_gap").expect("typed");
        driver.close_window().expect("settles");
        assert!(driver.shows("Unsaved work"), "{}", driver.dump());
        assert!(!driver.dump().contains("no file holds"), "the premise");
        let op = edit(&theirs, 0.05);
        run(&mut theirs, op);
        run(&mut theirs, SessionOp::Save(path));
        click(&mut driver, "Close the window");
        driver.settle().expect("settles");
        assert!(!driver.closed(), "the edit was never named");
    }

    /// **The sentence after another writer's save, done as it says**: each
    /// of its two ways keeps the work, under the question.
    #[test]
    fn each_way_the_question_names_keeps_the_work() {
        for way in [
            "Overwrite plate.pncad",
            "Save as a new document, plate-new.pncad",
        ] {
            let dir = common::tempdir("leaving-review-ways");
            let (_, mut theirs, path) = two(&dir);
            let mut driver = start(&dir);
            driver.choose_to_open(path.clone()).expect("settles");
            driver.without_dialogs();
            let op = edit(&theirs, 0.05);
            run(&mut theirs, op);
            run(&mut theirs, SessionOp::Save(path));
            draw(&mut driver);
            driver.close_window().expect("settles");
            assert!(
                driver
                    .dump()
                    .contains(way.split(',').next().expect("a word"))
            );
            click(&mut driver, "Save");
            click(&mut driver, way);
            assert_eq!(driver.session().kept(), viewer::session::Kept::File);
            assert!(
                !driver.dump().contains("no file holds"),
                "{}",
                driver.dump()
            );
            click(&mut driver, "Close the window");
            driver.settle().expect("settles");
            assert!(driver.closed(), "{way}");
        }
    }

    /// **No leaves the screen as it was**, an open tool with it, by Cancel
    /// and by Escape.
    #[test]
    fn no_leaves_the_screen_as_it_was() {
        let mut driver = start(&common::tempdir("leaving-review-screen"));
        click(&mut driver, "Add");
        click(&mut driver, "New ring tube");
        click(&mut driver, "Combine");
        let menu = driver.dump();
        click(&mut driver, "Boolean tool…");
        assert_ne!(driver.dump(), menu, "the tool is open");
        let before = driver.dump();
        for cancel in [true, false] {
            driver.close_window().expect("settles");
            assert!(driver.shows("Unsaved work"), "{}", driver.dump());
            if cancel {
                // The tool's own Cancel is painted before the question's.
                driver.click("Cancel", 1).expect("clicked");
                driver.settle().expect("settles");
            } else {
                driver
                    .key(egui::Key::Escape, egui::Modifiers::NONE)
                    .expect("pressed");
                driver.settle().expect("settles");
            }
            assert!(!driver.shows("Unsaved work"), "{}", driver.dump());
            assert_eq!(driver.dump(), before, "cancel: {cancel}");
        }
    }
}
