//! **Review of PR 10166**: a narrow window past the forms' first frame,
//! the side panel after an inner divider is dragged, and a drop that
//! comes while something else is going on.

#![cfg(feature = "app")]
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::path::{Path, PathBuf};

use eframe::egui;
use pncad::tolerance::witness;
use viewer::app::drive::{Driver, Landed};
use viewer::session::{DocSession, SessionOp};

use crate::common;
use crate::product_door_words::driven::long_named;

fn started(label: &str) -> Driver {
    let prefs = common::tempdir(label).join("prefs.toml");
    Driver::start(prefs, witness()).expect("the app starts")
}

/// The app on `doc`, wide enough that every step before the narrowing
/// finds its control.
fn opened(doc: &Path) -> Driver {
    let mut driver = started("rv-narrow");
    driver.open(doc).expect("opens");
    driver.resize(egui::vec2(1280.0, 900.0));
    driver.settle().expect("settles");
    driver
}

fn click(driver: &mut Driver, label: &str) {
    driver
        .click(label, 0)
        .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
    driver.settle().expect("settles");
}

/// Presses the first run that begins with `start`.
fn click_starting(driver: &mut Driver, start: &str) {
    let text = (driver.screen().iter())
        .find(|run| run.text.starts_with(start) && run.visible().is_some())
        .map(|run| run.text.clone())
        .unwrap_or_else(|| panic!("{start}: {}", driver.dump()));
    click(driver, &text);
}

fn cut_by(driver: &Driver, run: &Landed) -> f32 {
    run.allocated.right() - run.clip.right().min(driver.window().x)
}

/// How far each run that reads `text` goes past the edge, at each width.
fn cut(driver: &mut Driver, text: &str, widths: &[f32]) -> Vec<String> {
    let mut bad = Vec::new();
    for &width in widths {
        driver.resize(egui::vec2(width, 1700.0));
        driver.settle().expect("settles");
        let runs: Vec<&Landed> = (driver.screen().iter())
            .filter(|run| run.text == text)
            .collect();
        assert!(!runs.is_empty(), "{text} {width}: {}", driver.dump());
        for run in runs {
            let past = cut_by(driver, run);
            if past > 1.0 {
                bad.push(format!("{text:?} at {width}: {past} points past the edge"));
            }
        }
    }
    bad
}

/// The Place form with a change that has not landed keeps its way out of
/// it whole: `Close` and `Discard pending changes` are one row, which
/// does not wrap.
#[test]
fn the_place_forms_discard_is_whole() {
    let (_, five) = long_named(&common::tempdir("rv-discard"));
    let mut driver = opened(&five);
    click_starting(&mut driver, "the copy of Bracket 4");
    click(&mut driver, "Assemble");
    click(&mut driver, "Place…");
    click(&mut driver, "axis");
    let bad = cut(
        &mut driver,
        "Discard pending changes",
        &[360.0, 480.0, 560.0],
    );
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A named body's `Re-point …` in the Variables pane is on screen whole:
/// its row does not wrap, and the name beside it takes the whole width.
#[test]
fn a_named_bodys_repoint_is_whole() {
    let (_, five) = long_named(&common::tempdir("rv-repoint"));
    let mut driver = opened(&five);
    click_starting(&mut driver, "Bracket 4");
    click(&mut driver, "Assemble");
    click(&mut driver, "Place…");
    click_starting(&mut driver, "Place Bracket 4");
    driver.type_text("clip").expect("typed");
    click(&mut driver, "Name and place");
    click(&mut driver, "Close");
    click_starting(&mut driver, "clip = ");
    let bad = cut(&mut driver, "Re-point clip…", &[360.0, 480.0, 760.0]);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The new profile's second unit choice is whole: a combo box is drawn in
/// a region of its own, which a wrapping row does not wrap.
#[test]
fn a_profiles_angle_unit_is_whole() {
    let (one, _) = long_named(&common::tempdir("rv-units"));
    let mut driver = opened(&one);
    click(&mut driver, "Add");
    click(&mut driver, "New profile");
    // The words' own box; the choice goes on to its arrow, 20 points on.
    let mut bad = Vec::new();
    for width in [360.0, 480.0] {
        driver.resize(egui::vec2(width, 1700.0));
        driver.settle().expect("settles");
        let run = (driver.screen().iter())
            .find(|run| run.text == "pi rad")
            .unwrap_or_else(|| panic!("{}", driver.dump()));
        let past = cut_by(&driver, run) + 20.0;
        if past > 1.0 {
            bad.push(format!("the angle unit's arrow at {width}: {past} points"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A ring tube's `…`, the one way to its value's unit, name and range, is
/// whole at the widths the pull request names.
#[test]
fn a_tubes_value_menu_is_whole() {
    let (one, _) = long_named(&common::tempdir("rv-tube"));
    let mut driver = opened(&one);
    click(&mut driver, "Add");
    click(&mut driver, "New ring tube");
    let bad = cut(&mut driver, "…", &[480.0]);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A side panel fitted to a narrow window goes back to its share of a
/// wide one, though the divider inside it has been dragged since.
#[test]
fn the_side_panel_fitted_narrow_is_not_kept_wide() {
    let (one, _) = long_named(&common::tempdir("rv-side"));
    let mut driver = opened(&one);
    let wide = driver.viewport().expect("a picture").width();
    driver.resize(egui::vec2(360.0, 800.0));
    driver.settle().expect("settles");
    let under = driver.find("select a feature", 0).expect("the inspector");
    let picture = driver.viewport().expect("a picture");
    // The divider between the graph and the inspector, above its words.
    let from = egui::pos2(picture.right() + 150.0, under.y - 8.5);
    driver
        .drag(
            from,
            from + egui::vec2(0.0, 60.0),
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            4,
        )
        .expect("drags");
    let moved = driver.find("select a feature", 0).expect("the inspector");
    assert!(moved.y > under.y + 30.0, "the premise: {under} {moved}");
    driver.resize(egui::vec2(1280.0, 900.0));
    driver.settle().expect("settles");
    let now = driver.viewport().expect("a picture").width();
    assert!((now - wide).abs() < 2.0, "the picture was {wide}, is {now}");
}

fn plate(dir: &Path, name: &str) -> PathBuf {
    // A folder of its own: two files in one folder may not hold one document.
    let dir = dir.join(name.trim_end_matches(".pncad"));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join(name);
    let mut session = DocSession::inline(common::parametric_plate(witness()).0, witness());
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    path
}

/// The middle of the first number the inspector shows.
fn value_in_the_pane(driver: &Driver) -> egui::Pos2 {
    (driver.screen().iter())
        .find(|run| {
            run.text.ends_with(" m") && run.allocated.left() > 850.0 && run.visible().is_some()
        })
        .map(|run| run.allocated.center())
        .unwrap_or_else(|| panic!("{}", driver.dump()))
}

fn is_plate(driver: &Driver) -> bool {
    driver.session().committed_doc() == &common::parametric_plate(witness()).0
}

/// A drop while the question about an earlier one stands asks about the
/// later one; one that does not open leaves the question.
#[test]
fn a_drop_over_the_leave_question() {
    let dir = common::tempdir("rv-drop-leave");
    let (a, b) = (plate(&dir, "a.pncad"), plate(&dir, "b.pncad"));
    let bad = dir.join("notes.txt");
    std::fs::write(&bad, "a note").expect("written");
    for in_page in [false, true] {
        let mut driver = started("rv-drop-leave-app");
        if in_page {
            let _ = driver.in_page();
        }
        click(&mut driver, "Add");
        click(&mut driver, "New profile");
        driver.drop_files(&[&a]).expect("settles");
        assert!(driver.dump().contains("Opening a.pncad"));
        for others in [vec![&*bad], vec![&*a, &*b], vec![&*dir]] {
            driver.drop_files(&others).expect("settles");
            assert!(driver.dump().contains("Opening a.pncad"), "{others:?}");
        }
        driver.drop_files(&[&b]).expect("settles");
        assert!(driver.dump().contains("Opening b.pncad"));
        assert!(!driver.dump().contains("Opening a.pncad"));
        click(&mut driver, "Cancel");
        assert!(!is_plate(&driver));
        assert!(!driver.dump().contains("Drop to open"));
    }
}

/// A drop while a button is held, on the picture or on a value, opens or
/// asks, and the release that follows does nothing to what opened.
#[test]
fn a_drop_during_a_drag() {
    let dir = common::tempdir("rv-drop-drag");
    let (a, b) = (plate(&dir, "a.pncad"), plate(&dir, "b.pncad"));
    let mut driver = started("rv-drop-drag-app");
    driver.open(&a).expect("opens");
    driver.settle().expect("settles");
    click_starting(&mut driver, "Extrude");
    let value = value_in_the_pane(&driver);
    let picture = driver.in_viewport(0.5, 0.5).expect("a picture");
    for from in [picture, value] {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        driver.move_to(from);
        driver.step(vec![button(from, true)]);
        let to = from + egui::vec2(20.0, 0.0);
        driver.step(vec![egui::Event::PointerMoved(to)]);
        driver.drop_files(&[&b]).expect("settles");
        driver.step(vec![button(to, false)]);
        driver.settle().expect("settles");
        let asks = driver.dump().contains("Opening b.pncad");
        assert!(asks || is_plate(&driver), "{from}: {}", driver.dump());
        if asks {
            click(&mut driver, "Open it");
        }
        assert!(is_plate(&driver), "{from}: {}", driver.dump());
        click_starting(&mut driver, "Extrude");
    }
}

/// Text typed into a value and not entered is work a drop asks about, as
/// it is where the window closes; a drop of the open file, with nothing
/// to lose, asks nothing.
#[test]
fn a_drop_over_typed_text_and_of_the_open_file() {
    let dir = common::tempdir("rv-drop-text");
    let a = plate(&dir, "a.pncad");
    let mut driver = started("rv-drop-text-app");
    driver.open(&a).expect("opens");
    driver.settle().expect("settles");
    driver.drop_files(&[&a]).expect("settles");
    assert!(
        !driver.dump().contains("Opening a.pncad"),
        "nothing to lose"
    );
    assert!(is_plate(&driver));
    click_starting(&mut driver, "Extrude");
    let value = value_in_the_pane(&driver);
    driver
        .click_at(
            value,
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            1,
        )
        .expect("clicked");
    driver
        .key(egui::Key::A, egui::Modifiers::COMMAND)
        .expect("all");
    driver.type_text("0.077 m").expect("typed");
    driver.drop_files(&[&a]).expect("settles");
    assert!(
        driver.dump().contains("Opening a.pncad"),
        "{}",
        driver.dump()
    );
}

/// Two presses on one number of a profile's row, the double click that
/// selects a word, write that number and not its neighbour's.
#[test]
fn a_second_press_on_a_width_does_not_write_the_height() {
    let (one, _) = long_named(&common::tempdir("rv-double"));
    let mut driver = opened(&one);
    click(&mut driver, "Add");
    click(&mut driver, "New profile");
    click(&mut driver, "Add rectangle loop");
    driver.resize(egui::vec2(360.0, 1500.0));
    driver.settle().expect("settles");
    let head = driver.find("width = ", 0).expect("the width");
    let at = (driver.screen().iter())
        .find(|run| run.text == "0.01 m" && (run.allocated.center().y - head.y).abs() < 2.0)
        .map(|run| run.allocated.center())
        .expect("its number");
    for _ in 0..2 {
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
    }
    driver
        .key(egui::Key::A, egui::Modifiers::COMMAND)
        .expect("all");
    driver.type_text("0.03 m").expect("typed");
    driver
        .key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("entered");
    driver.settle().expect("settles");
    let head = driver.find("height = ", 0).expect("the height");
    let height = (driver.screen().iter())
        .find(|run| {
            run.text.ends_with(" m")
                && (run.allocated.center().y - head.y).abs() < 2.0
                && run.allocated.left() > head.x
        })
        .map(|run| run.text.clone());
    assert_eq!(height.as_deref(), Some("0.01 m"), "{}", driver.dump());
}
