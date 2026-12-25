//! **A file dropped on the window** is **Open…** by another door, on the
//! desktop and in a browser's page: asked about where work would be
//! lost, refused in the same words, and never nothing.

#![cfg(feature = "app")]
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::path::{Path, PathBuf};

use crate::common;
use pncad::tolerance::witness;
use viewer::app::drive::Driver;
use viewer::session::{DocSession, SessionOp};

/// The app on an empty document, as a desktop or as a page.
fn started(label: &str, in_page: bool) -> Driver {
    let prefs = common::tempdir(label).join("prefs.toml");
    let mut driver = Driver::start(prefs, witness()).expect("the app starts");
    if in_page {
        let _ = driver.in_page();
    }
    driver.settle().expect("settles");
    driver
}

/// A plate saved as `name` in `dir`.
fn plate(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    let mut session = DocSession::inline(common::parametric_plate(witness()).0, witness());
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    path
}

fn click(driver: &mut Driver, label: &str) {
    driver
        .click(label, 0)
        .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
    driver.settle().expect("settles");
}

/// Whether the document on screen is a plate.
fn is_plate(driver: &Driver) -> bool {
    driver.session().committed_doc() == &common::parametric_plate(witness()).0
}

/// **A dropped file opens, and work is asked about first.**
///
/// *Breaks if* a drop does nothing, or replaces the document unasked.
#[test]
fn a_dropped_file_opens_and_asks_before_it_loses_work() {
    let dir = common::tempdir("dropped-opens");
    let file = plate(&dir, "plate.pncad");
    for in_page in [false, true] {
        let mut driver = started("dropped-opens-app", in_page);
        driver.drop_files(&[&file]).expect("settles");
        assert!(is_plate(&driver), "page {in_page}: {}", driver.dump());

        let mut driver = started("dropped-asks-app", in_page);
        click(&mut driver, "Add");
        click(&mut driver, "New profile");
        driver.drop_files(&[&file]).expect("settles");
        assert!(
            driver.dump().contains("Opening plate.pncad closes"),
            "page {in_page}: {}",
            driver.dump()
        );
        assert!(!is_plate(&driver), "page {in_page}: not before the answer");
        click(&mut driver, "Open it");
        assert!(is_plate(&driver), "page {in_page}: {}", driver.dump());
    }
}

/// **What does not open says why, and the document stands**: a file that
/// is no document in the words Open… has for it, and several files in
/// words of their own, though each of them would open.
///
/// *Breaks if* either drop is silent, or one of several is opened.
#[test]
fn a_drop_that_opens_nothing_says_why() {
    let dir = common::tempdir("dropped-refused");
    let file = plate(&dir, "plate.pncad");
    let other = dir.join("other.pncad");
    std::fs::copy(&file, &other).expect("copied");
    let notes = dir.join("notes.txt");
    std::fs::write(&notes, "a note").expect("written");
    let line = |driver: &Driver| -> Vec<String> {
        let texts = driver.screen().iter().map(|run| run.text.clone());
        texts
            .filter(|text| text.contains("not") || text.contains("dropped"))
            .collect()
    };
    let mut by_dialog = started("dropped-refused-dialog", false);
    let quiet = line(&by_dialog);
    by_dialog.choose_to_open(notes.clone()).expect("settles");
    let refused = line(&by_dialog);
    assert_ne!(refused, quiet, "the premise: Open… refuses it");
    let mut desktop = started("dropped-refused-desktop", false);
    desktop.drop_files(&[&notes]).expect("settles");
    assert_eq!(line(&desktop), refused);
    let mut page = started("dropped-refused-page", true);
    page.drop_files(&[&notes]).expect("settles");
    assert!(
        page.dump().contains("notes.txt did not open: "),
        "{}",
        page.dump()
    );
    for in_page in [false, true] {
        let mut driver = started("dropped-two", in_page);
        let before = driver.session().committed_doc().clone();
        driver.drop_files(&[&file, &other]).expect("settles");
        assert_eq!(driver.session().committed_doc(), &before);
        assert!(
            driver.dump().contains("2 files were dropped"),
            "page {in_page}: {}",
            driver.dump()
        );
    }
}

/// The words on screen and where each stands, but for the hover's own.
fn all_but(driver: &Driver, says: &str) -> Vec<(String, eframe::egui::Rect)> {
    (driver.screen().iter())
        .filter(|run| says.is_empty() || !run.text.contains(says))
        .map(|run| (run.text.clone(), run.allocated))
        .collect()
}

/// **While something is held over the window the picture says what a drop
/// does**, inside the picture at any width, and nothing else moves. A page
/// is told neither a name nor how many files there are, so it says neither.
///
/// *Breaks if* the words are missing, stay, are laid out past the picture's
/// edge or move what is under them, or a page counts what is held.
#[test]
fn a_held_file_is_told_what_a_drop_does() {
    let file = Path::new("/parts/Bracket for the left hand rear suspension plate.pncad");
    let desktop = [
        (vec![Some(file)], "Drop to open Bracket for"),
        (vec![None], "Drop to open this file"),
        (vec![Some(file), None], "drop one file"),
    ];
    let page = [
        (vec![None], "Drop a document here to open it"),
        (vec![None, None], "Drop a document here to open it"),
    ];
    for (in_page, cases) in [(false, desktop.to_vec()), (true, page.to_vec())] {
        let mut driver = started("dropped-held", in_page);
        for width in [360.0, 1280.0] {
            driver.resize(eframe::egui::vec2(width, 800.0));
            driver.settle().expect("settles");
            let rest = all_but(&driver, "");
            for (held, says) in &cases {
                driver.hold_files(held).expect("settles");
                let said = (driver.screen().iter())
                    .find(|run| run.text.contains(says))
                    .unwrap_or_else(|| panic!("{width} {says}: {}", driver.dump()));
                let picture = driver.viewport().expect("a picture");
                assert!(
                    picture.contains_rect(said.allocated)
                        && said.clip.contains_rect(said.allocated),
                    "{width} {says}: {:?} in {picture:?}",
                    said.allocated
                );
                assert_eq!(all_but(&driver, says), rest, "{width} {says}: held");
            }
            driver.hold_files(&[]).expect("settles");
            assert_eq!(all_but(&driver, ""), rest, "{width}: taken away");
        }
    }
}
