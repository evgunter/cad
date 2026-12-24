//! **Nothing a window or a pane says about what a press does is cut at
//! its edge**, in a window as wide as a phone, half a phone lying down
//! and half a desk's screen (`crates/viewer/README.md`, *Working in it*).

#![cfg(feature = "app")]
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;
use std::path::Path;

use eframe::egui;
use eframe::egui::accesskit::Role;
use viewer::app::drive::{Control, Driver, Landed};
use viewer::session::Hovered;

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

/// What a press acts on, where it is one of the panes', a menu's or a
/// window's: not the toolbar, which scrolls as one line, nor the graph's
/// boxes, which pan. A number, an entry and a text that can be selected are
/// values, which a pane may cut.
fn pressables(driver: &mut Driver) -> Vec<Control> {
    let controls = driver.controls();
    let rect_of = |name: &str| controls.iter().find(|c| c.name == name).map(|c| c.rect);
    let bar = rect_of("Add").expect("the menu bar");
    let canvas = rect_of("Recipe graph").unwrap_or(egui::Rect::NOTHING);
    let mut controls = controls.clone();
    controls.retain(|control| {
        let unnamed = control.role == Role::Unknown;
        // What is dragged, not pressed: a pane, a divider and a scroll.
        let handle = unnamed && control.name.is_empty();
        let value = matches!(
            control.role,
            Role::SpinButton | Role::TextInput | Role::Label
        );
        let level = control.shown.height() > 0.0;
        let above = control.rect.bottom() < bar.top();
        let in_canvas = control.shown == control.shown.intersect(canvas);
        !(handle || value || above || in_canvas) && level
    });
    controls
}

/// Each control that `driver` draws cut: its frame goes on past the side
/// of what it is drawn in, or its words end in an ellipsis. And each that
/// lies over a number, or under one, of its own pane.
fn cut_controls(driver: &mut Driver, pressed: &mut BTreeSet<String>) -> Vec<String> {
    let mut bad = Vec::new();
    let mut numbers = driver.controls();
    numbers.retain(|control| control.role == Role::SpinButton);
    for control in pressables(driver) {
        let (rect, shown) = (control.rect, control.shown);
        pressed.insert(control.name.clone());
        let elided = driver.screen().iter().any(|run| {
            run.galley.elided && control.name == run.text && rect.contains(run.allocated.center())
        });
        for number in &numbers {
            let over = shown.intersect(number.shown);
            if over.width() > 1.0 && over.height() > 1.0 {
                let (name, on) = (&control.name, &number.name);
                bad.push(format!("{name:?} lies over {on:?} by {over:?}"));
            }
        }
        let past = (rect.right() - shown.right()).max(shown.left() - rect.left());
        if past > 1.0 || elided {
            bad.push(format!(
                "{:?} {:?} {past} past, {rect:?}",
                control.role, control.name
            ));
        }
    }
    bad
}

/// What `driver` draws cut at each width, and where it stood.
fn cut_at_each_width(
    driver: &mut Driver,
    state: &str,
    pressed: &mut BTreeSet<String>,
) -> Vec<String> {
    let mut bad = Vec::new();
    for width in WIDTHS {
        driver.resize(egui::vec2(width, 2400.0));
        driver.settle().expect("settles");
        let cut = cut_controls(driver, pressed);
        bad.extend(cut.into_iter().map(|cut| format!("{state} {width}: {cut}")));
    }
    bad
}

/// The words on screen.
fn words(driver: &Driver) -> Vec<String> {
    (driver.screen().iter())
        .filter(|run| run.visible().is_some())
        .map(|run| run.text.clone())
        .collect()
}

/// The menus that open the tools and the forms.
const MENUS: [&str; 5] = ["Add", "Combine", "Reshape", "Assemble", "Require"];

/// The entries of each menu, read off the screen with it open.
fn entries(driver: &mut Driver) -> Vec<(&'static str, String)> {
    let mut entries = Vec::new();
    for menu in MENUS {
        let closed = words(driver);
        click(driver, menu);
        let open = words(driver).into_iter();
        entries.extend(
            open.filter(|run| !closed.contains(run))
                .map(|run| (menu, run)),
        );
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("closes");
        driver.settle().expect("settles");
    }
    entries
}

/// Selects the graph's row that begins with `start`.
fn select(driver: &mut Driver, start: &str) {
    let named = (words(driver).into_iter())
        .find(|run| run.starts_with(start))
        .unwrap_or_else(|| panic!("{start}: {}", driver.dump()));
    click(driver, &named);
}

/// **Each tool and form is whole in its pane**, as it opens and with a
/// body held, and so is each menu: every button, choice and picker, its
/// arrow and its padding with it, though a value may be cut.
///
/// The tools are the menus' own entries, and what is pressable is what
/// egui presses, so a tool or a control that is added is walked too.
///
/// *Breaks if* a row that holds a control does not wrap, or something egui
/// does not wrap is drawn in one without asking whether it fits.
#[test]
fn no_tool_cuts_a_control() {
    let (_, five) = long_named(&common::tempdir("narrow-tools"));
    let (mut bad, mut pressed) = (Vec::new(), BTreeSet::new());
    let mut first = opened(Some(&five), 1280.0);
    let walked = entries(&mut first);
    for menu in MENUS {
        assert!(walked.iter().any(|(of, _)| *of == menu), "{walked:?}");
        for width in WIDTHS {
            first.resize(egui::vec2(width, 2400.0));
            first.settle().expect("settles");
            click(&mut first, menu);
            let cut = cut_controls(&mut first, &mut pressed);
            bad.extend(cut.into_iter().map(|cut| format!("{menu} {width}: {cut}")));
            first
                .key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("closes");
            first.settle().expect("settles");
        }
    }
    let mut opens = 0;
    for (menu, entry) in &walked {
        for held in [None, Some("Bracket 4"), Some("the copy of Bracket 4")] {
            let mut driver = opened(Some(&five), 1280.0);
            if let Some(held) = held {
                select(&mut driver, held);
            }
            click(&mut driver, menu);
            // One that waits for a pick is greyed.
            if driver.click(entry, 0).is_err() {
                continue;
            }
            driver.settle().expect("settles");
            opens += 1;
            let state = format!("{entry} on {held:?}");
            bad.extend(cut_at_each_width(&mut driver, &state, &mut pressed));
        }
    }
    assert!(opens > walked.len(), "{opens} of {walked:?}");
    // Then each choice each of them offers, made.
    let mut chose = 0;
    for (menu, entry) in &walked {
        let mut driver = opened(Some(&five), 1280.0);
        select(&mut driver, "the copy of Bracket 4");
        click(&mut driver, menu);
        if driver.click(entry, 0).is_err() {
            continue;
        }
        driver.settle().expect("settles");
        driver.resize(egui::vec2(1280.0, 2400.0));
        driver.settle().expect("settles");
        let mut offered = pressables(&mut driver);
        offered.retain(|control| control.chosen == Some(false));
        let mut names: BTreeSet<String> = offered.into_iter().map(|control| control.name).collect();
        // The other tab, which covers the tool.
        assert!(names.remove("View"), "{names:?}");
        for name in names {
            driver.resize(egui::vec2(1280.0, 2400.0));
            driver.settle().expect("settles");
            // A choice may take another away.
            if driver.click(&name, 0).is_err() {
                continue;
            }
            driver.settle().expect("settles");
            chose += 1;
            let state = format!("{entry}, {name}");
            bad.extend(cut_at_each_width(&mut driver, &state, &mut pressed));
        }
    }
    assert!(chose > 20, "{chose} choices");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **What is selected is whole in its pane**, whichever kind of node it
/// is, and so is the View pane over it.
///
/// *Breaks if* a row of a node's form cuts a control, or a fold's heading
/// goes on past the edge.
#[test]
fn no_nodes_form_cuts_a_control() {
    let dir = common::tempdir("narrow-forms");
    let (_, five) = long_named(&dir);
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let corpus = here.join("../editor-core/tests/corpus");
    let (mut bad, mut pressed) = (Vec::new(), BTreeSet::new());
    for (i, doc) in [
        five,
        here.join("tests/gallery_ring.pncad"),
        corpus.join("die_tool.pncad"),
        corpus.join("tour/die_composed_tour.pncad"),
    ]
    .iter()
    .enumerate()
    {
        // A copy: what is opened may be written beside.
        let copy = dir.join(format!("walked-{i}")).join("walked.pncad");
        std::fs::create_dir_all(copy.parent().expect("a folder")).expect("made");
        std::fs::copy(doc, &copy).expect("copied");
        let mut driver = opened(Some(&copy), 1280.0);
        click(&mut driver, "View");
        let state = format!("View of {i}");
        bad.extend(cut_at_each_width(&mut driver, &state, &mut pressed));
        driver.resize(egui::vec2(1280.0, 800.0));
        driver.settle().expect("settles");
        click(&mut driver, "Model");
        // One node of each kind a document has.
        let mut kinds = Vec::new();
        for row in driver.session().node_rows() {
            let document = driver.session().committed_doc();
            let kind = core::mem::discriminant(document.node(row.id).expect("held"));
            if kinds.contains(&kind) {
                continue;
            }
            kinds.push(kind);
            driver.select(row.id).expect("settles");
            let state = format!("{:?} of {i}", row.id);
            bad.extend(cut_at_each_width(&mut driver, &state, &mut pressed));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Types `text` over the first number of the row that starts with `label`.
fn write(driver: &mut Driver, label: &str, text: &str) {
    let label = driver.find(label, 0).expect("its row");
    let field = (driver.controls().into_iter())
        .filter(|control| control.role == Role::SpinButton)
        .filter(|control| control.shown.y_range().contains(label.y))
        .min_by(|a, b| a.rect.left().total_cmp(&b.rect.left()))
        .expect("its number");
    let at = field.shown.center();
    driver
        .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
        .expect("clicked");
    driver
        .key(egui::Key::A, egui::Modifiers::COMMAND)
        .expect("all");
    driver.type_text(text).expect("typed");
    driver
        .key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("entered");
    driver.settle().expect("settles");
}

/// Runs the range of each value on show, from its `…`, and answers how
/// many there are and what is cut while each one's reading stands.
fn cut_by_a_reading(driver: &mut Driver, state: &str) -> (usize, Vec<String>) {
    let (mut read, mut bad) = (0, Vec::new());
    for nth in 0.. {
        driver.resize(egui::vec2(1280.0, 2400.0));
        driver.settle().expect("settles");
        if driver.click("…", nth).is_err() {
            break;
        }
        driver.settle().expect("settles");
        // One that no run can be made for is greyed, and a value of three
        // numbers has one for each.
        if !(0..3).any(|one| driver.click("range…", one).is_ok()) {
            driver
                .key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("closes");
            continue;
        }
        driver.settle().expect("settles");
        read += 1;
        let state = format!("{state}, range {nth}");
        bad.extend(cut_at_each_width(driver, &state, &mut BTreeSet::new()));
    }
    (read, bad)
}

/// **A value's range reading and its offer are whole beside it, or under
/// it**: with each in turn, no control goes past the pane on either side
/// or lies over a number.
///
/// *Breaks if* what stands beside a `…` is drawn without asking whether
/// its row has the room.
#[test]
fn no_reading_or_offer_cuts_a_control() {
    let dir = common::tempdir("narrow-readings");
    let (_, five) = long_named(&dir);
    let (mut read, mut bad) = (0, Vec::new());
    for tube in ["New ring tube", "New elbow tube"] {
        let mut driver = opened(Some(&five), 1280.0);
        click(&mut driver, "Add");
        click(&mut driver, tube);
        let (more, cut) = cut_by_a_reading(&mut driver, tube);
        read += more;
        bad.extend(cut);
        // Two lengths alike: one is offered the other's.
        for start in ["tube major radius", "tube minor radius"] {
            write(&mut driver, start, "0.02");
        }
        assert!(driver.shows("same value as"), "{}", driver.dump());
        let state = format!("{tube}, an offer");
        bad.extend(cut_at_each_width(&mut driver, &state, &mut BTreeSet::new()));
    }
    // Values with long names.
    let mut driver = opened(Some(&five), 1280.0);
    click(&mut driver, "Add");
    click(&mut driver, "New plane");
    click(&mut driver, "Close");
    // A zero has no range.
    write(&mut driver, "slide along x value", "0.02");
    write(&mut driver, "spin about x value", "0.3");
    let (more, cut) = cut_by_a_reading(&mut driver, "a plane");
    read += more;
    bad.extend(cut);
    let ring = dir.join("ring.pncad");
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::copy(here.join("tests/gallery_ring.pncad"), &ring).expect("copied");
    let mut driver = opened(Some(&ring), 1280.0);
    select(&mut driver, "Revolve");
    driver.resize(egui::vec2(1280.0, 2400.0));
    driver.settle().expect("settles");
    write(&mut driver, "axis slide x", "0.001");
    let (more, cut) = cut_by_a_reading(&mut driver, "a revolve");
    read += more;
    bad.extend(cut);
    assert_eq!(read, 10, "readings");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Clicks, in the picture, a face that `is` answers for.
fn pick(driver: &mut Driver, is: impl Fn(&str) -> bool) {
    for (x, y) in (1..20).flat_map(|x| (3..17).map(move |y| (x, y))) {
        let (x, y) = (x as f32 / 20.0, y as f32 / 20.0);
        let at = driver.in_viewport(x, y).expect("the viewport");
        driver.move_to(at);
        driver.step(Vec::new());
        let Some(Hovered::Face(face)) = driver.session().hover() else {
            continue;
        };
        let name = format!("{:?}", face.name);
        if is(&name) {
            driver
                .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("picked");
            driver.settle().expect("settles");
            return;
        }
    }
    panic!("no such face is seen")
}

/// Turns the picture over.
fn turn_over(driver: &mut Driver) {
    let from = driver.in_viewport(0.5, 0.9).expect("the viewport");
    for _ in 0..4 {
        let to = from - egui::vec2(0.0, 300.0);
        driver
            .drag(
                from,
                to,
                egui::PointerButton::Middle,
                egui::Modifiers::NONE,
                10,
            )
            .expect("turns");
    }
}

/// **A tool is whole with what its picks make it say**: the measures two
/// faces rule out, greyed; what a gap through a wall is; and that a curved
/// face is no plane. Those words are whole too.
///
/// *Breaks if* such a line, or the row it stands under, is laid out past
/// the pane.
#[test]
fn no_line_about_a_pick_cuts_a_control() {
    let tol = pncad::tolerance::witness();
    let mut bad = Vec::new();
    let mut walk = |driver: &mut Driver, words: &str| {
        for width in WIDTHS {
            driver.resize(egui::vec2(width, 2400.0));
            driver.settle().expect("settles");
            let said: Vec<Landed> = (driver.screen().iter())
                .filter(|run| run.text.replace('\n', " ").contains(words))
                .cloned()
                .collect();
            assert!(!said.is_empty(), "{words} {width}: {}", driver.dump());
            for run in &said {
                if is_cut(driver, run) {
                    bad.push(format!("{width}: {:?} is cut", run.text));
                }
            }
            let cut = cut_controls(driver, &mut BTreeSet::new());
            bad.extend(cut.into_iter().map(|cut| format!("{words} {width}: {cut}")));
        }
        driver.resize(egui::vec2(1600.0, 1200.0));
        driver.settle().expect("settles");
    };
    let blocks = |label: &str| {
        let (doc, _, _) = viewer::test_support::two_blocks_apart(tol);
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut driver = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
        driver.resize(egui::vec2(1600.0, 1200.0));
        driver.settle().expect("settles");
        click(&mut driver, "Require");
        click(&mut driver, "Assertion tool…");
        click(&mut driver, "gap");
        driver
    };
    // A top and a wall beside it have no gap.
    let mut driver = blocks("narrow-refused");
    pick(&mut driver, |name| name.contains("Cap(End)"));
    pick(&mut driver, |name| !name.contains("Cap("));
    let gap = driver.find("gap", 0).expect("the measure");
    assert!(driver.disabled_at(gap), "{}", driver.dump());
    walk(&mut driver, "inserted at least contact");
    // A top and the bottom under it look away from each other.
    let mut driver = blocks("narrow-note");
    pick(&mut driver, |name| name.contains("Cap(End)"));
    turn_over(&mut driver);
    pick(&mut driver, |name| name.contains("Cap(Start)"));
    walk(&mut driver, "This gap is negative");
    // A ring's body, then its curved face for the plane of a split.
    let ring = common::tempdir("narrow-curved").join("ring.pncad");
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::copy(here.join("tests/gallery_ring.pncad"), &ring).expect("copied");
    let mut driver = opened(Some(&ring), 1280.0);
    driver.resize(egui::vec2(1600.0, 1200.0));
    driver.settle().expect("settles");
    click(&mut driver, "Combine");
    click(&mut driver, "Split tool…");
    pick(&mut driver, |_| true);
    pick(&mut driver, |_| true);
    walk(&mut driver, "a curved face has no plane");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// What stands where, but for the number pressed at `at`.
fn standing(driver: &mut Driver, at: egui::Pos2) -> Vec<(String, egui::Rect)> {
    let mut controls = driver.controls();
    controls.retain(|control| !control.name.is_empty() && !control.shown.contains(at));
    (controls.into_iter())
        .map(|control| (control.name, control.rect))
        .collect()
}

/// **Opening a number to type in it moves nothing**, in any row of any
/// tool: what stood under a pointer resting on the number stands there
/// still, for the second press of a double click, and so does all the
/// rest of the window.
///
/// *Breaks if* an open field is narrower than it was closed, and the next
/// one in its row, or on the next line, comes up beside it.
#[test]
fn opening_a_number_moves_nothing() {
    let (_, five) = long_named(&common::tempdir("narrow-opens"));
    let mut bad = Vec::new();
    let mut opened_fields = 0;
    let walked = entries(&mut opened(Some(&five), 1280.0));
    for (menu, entry) in &walked {
        let mut driver = opened(Some(&five), 1280.0);
        select(&mut driver, "the copy of Bracket 4");
        click(&mut driver, menu);
        if driver.click(entry, 0).is_err() {
            continue;
        }
        driver.settle().expect("settles");
        for more in [
            "Add rectangle loop",
            "Add circle loop",
            "Add path loop",
            "axis",
        ] {
            if driver.click(more, 0).is_ok() {
                driver.settle().expect("settles");
            }
        }
        for width in [360.0, 480.0, 1280.0] {
            driver.resize(egui::vec2(width, 2400.0));
            driver.settle().expect("settles");
            let mut numbers = driver.controls();
            numbers.retain(|c| c.role == Role::SpinButton && c.shown.width() > 12.0);
            for number in numbers {
                opened_fields += 1;
                // At its end, which a narrower field would leave.
                let at = number.shown.right_center() - egui::vec2(3.0, 0.0);
                driver.move_to(at);
                driver.settle().expect("settles");
                let before = standing(&mut driver, at);
                driver
                    .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                    .expect("clicked");
                driver.settle().expect("settles");
                let open = (driver.controls().into_iter())
                    .find(|control| control.shown.contains(at) && !control.name.is_empty())
                    .map(|control| control.rect);
                // An open box is drawn a point lower than a closed one, in
                // the same place.
                let under = open.is_some_and(|open| open.expand(1.0).contains_rect(number.rect));
                let after = standing(&mut driver, at);
                if !under || after != before {
                    let moved = before.iter().find(|stood| !after.contains(stood));
                    let state = format!("{entry} {width} {:?}", number.rect);
                    let to = after.iter().find(|stands| !before.contains(stands));
                    bad.push(format!("{state}: open {open:?}, moved {moved:?} to {to:?}"));
                }
                driver
                    .key(egui::Key::Escape, egui::Modifiers::NONE)
                    .expect("closes");
                driver.settle().expect("settles");
            }
        }
    }
    assert!(opened_fields > 40, "{opened_fields} numbers");
    assert!(bad.is_empty(), "{bad:#?}");
}
