//! **Nothing a window or a pane says about what a press does is cut at
//! its edge**, in a window as wide as a phone, half a phone lying down
//! and half a desk's screen (`crates/viewer/README.md`, *Working in it*).

#![cfg(feature = "app")]
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::path::Path;

use eframe::egui;
use viewer::app::drive::{Driver, Landed};

use crate::common;
use crate::product_door_words::driven::long_named;

const WIDTHS: [f32; 3] = [360.0, 480.0, 760.0];

/// The app `width` points wide, on `doc` or on what it starts with.
fn opened(doc: Option<&Path>, width: f32) -> Driver {
    let prefs = common::tempdir("narrow").join("prefs.toml");
    let mut driver = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
    if let Some(doc) = doc {
        driver.open(doc).expect("opens");
    }
    driver.resize(egui::vec2(width, 800.0));
    driver.settle().expect("settles");
    driver
}

fn click(driver: &mut Driver, label: &str) {
    driver
        .click(label, 0)
        .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
    driver.settle().expect("settles");
}

/// A control of the toolbar's first row, or of the menu it folds into.
fn toolbar(driver: &mut Driver, label: &str) {
    if driver.click(label, 0).is_err() {
        click(driver, "…");
        click(driver, label);
    }
    driver.settle().expect("settles");
}

/// Whether `run` goes on past the side of what it is drawn in, or past
/// the window's.
fn is_cut(driver: &Driver, run: &Landed) -> bool {
    let shown = run
        .clip
        .intersect(egui::Rect::from_min_size(egui::Pos2::ZERO, driver.window()));
    let level = run.allocated.y_range().intersects(shown.y_range());
    let past = run.allocated.right() > shown.right() + 1.0;
    level && (past || run.allocated.left() < shown.left() - 1.0 || run.galley.elided)
}

/// **Each floating window's words are whole**: the Checks window's
/// findings and their buttons, the controls guide, the part chooser and
/// the question about unsaved work.
///
/// *Breaks if* a window's row lays its words out at a width the window
/// does not have.
#[test]
fn no_floating_window_cuts_its_words() {
    let (_, five) = long_named(&common::tempdir("narrow-windows"));
    let mut bad = Vec::new();
    for width in WIDTHS {
        for title in ["Checks", "Controls", "Add part", "Unsaved work"] {
            let unsaved = title == "Unsaved work";
            let mut driver = opened((!unsaved).then_some(&*five), width);
            if unsaved {
                click(&mut driver, "Add");
                click(&mut driver, "New profile");
            }
            let before: Vec<egui::Pos2> = driver
                .screen()
                .iter()
                .map(|run| run.allocated.min)
                .collect();
            match title {
                "Checks" => click(&mut driver, "checks: 4 notes"),
                "Controls" => toolbar(&mut driver, "Controls"),
                "Add part" => {
                    click(&mut driver, "Assemble");
                    click(&mut driver, "Add part…");
                }
                _ => {
                    toolbar(&mut driver, "New…");
                    driver.type_text("another").expect("typed");
                    click(&mut driver, "Create document");
                }
            }
            assert!(driver.shows(title), "{title} {width}: {}", driver.dump());
            // The windows stand under the toolbar's two lines.
            let words: Vec<&Landed> = driver
                .screen()
                .iter()
                .filter(|run| {
                    run.allocated.top() > 60.0
                        && !run.text.trim().is_empty()
                        && !before.contains(&run.allocated.min)
                })
                .collect();
            assert!(words.len() >= 4, "{title} {width}: {}", driver.dump());
            for run in words {
                if is_cut(&driver, run) {
                    let (at, text) = (run.allocated, &run.text);
                    bad.push(format!(
                        "{title} {width}: {at:?} in {:?} {text:?}",
                        run.clip
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// What the buttons and the choices of the tools and forms say: each is
/// drawn by some entry of the menus.
const PRESSED: [&str; 23] = [
    "Add circle loop",
    "Add path loop",
    "Add rectangle loop",
    "Cancel",
    "Clear picks",
    "Close",
    "Fit",
    "Around the selection",
    "a new space",
    "axis",
    "chamfer",
    "circular",
    "clearance",
    "fillet",
    "frame",
    "intersect",
    "linear",
    "pick a body",
    "plane",
    "subtract",
    "the world",
    "union",
    "written in",
];

/// **Each tool's buttons and choices are whole in its pane**, though its
/// values may be scrolled to.
///
/// *Breaks if* a row of buttons does not wrap, or wraps at the edge a
/// longer row above it carried the pane to.
#[test]
fn no_tool_cuts_a_button() {
    let (_, five) = long_named(&common::tempdir("narrow-tools"));
    let mut bad = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for width in WIDTHS {
        for (menu, entry) in [
            ("Add", "New profile"),
            ("Add", "New plane"),
            ("Add", "Loft tool…"),
            ("Combine", "Boolean tool…"),
            ("Combine", "Pattern tool…"),
            ("Reshape", "Blend tool…"),
            ("Assemble", "Place…"),
            ("Require", "Assertion tool…"),
        ] {
            let mut driver = opened(Some(&five), width);
            click(&mut driver, menu);
            click(&mut driver, entry);
            for run in driver.screen() {
                let Some(says) = PRESSED.iter().find(|says| **says == run.text) else {
                    continue;
                };
                seen.insert(*says);
                if is_cut(&driver, run) {
                    let at = run.allocated;
                    bad.push(format!(
                        "{entry} {width}: {at:?} in {:?} {says:?}",
                        run.clip
                    ));
                }
            }
        }
    }
    let unseen: Vec<_> = PRESSED
        .iter()
        .filter(|says| !seen.contains(*says))
        .collect();
    assert!(unseen.is_empty(), "never drawn: {unseen:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}
