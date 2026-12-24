//! **The keyboard at a value field**, in the running app: Enter on a
//! field Tab has just reached opens it, Tab goes on from the field Enter
//! left and Shift+Tab back from it, and the size a node is inserted at
//! has the keyboard, whether or not the node built
//! (`crates/viewer/README.md`, "Nothing moves under the pointer").
//!
//! The four editors a value field stands in are each driven: the
//! Properties pane's slot rows, the profile editor, the placement editor
//! and the variables list.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![cfg(feature = "app")]

use crate::common;
use egui::{Key, Modifiers, PointerButton, Vec2};
use viewer::app::drive::Driver;

fn empty(label: &str) -> Driver {
    let mut d = Driver::start(
        common::tempdir(label).join("prefs.toml"),
        pncad::tolerance::witness(),
    )
    .expect("the app starts");
    d.resize(Vec2::new(1400.0, 1000.0));
    d.settle().expect("settles");
    d
}

fn click(d: &mut Driver, label: &str) {
    d.click(label, 0)
        .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
    d.settle().expect("settles");
}

fn vclick(d: &mut Driver, fx: f32, fy: f32) {
    let at = d.in_viewport(fx, fy).expect("the viewport is drawn");
    d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
        .expect("clicked");
    d.settle().expect("settles");
}

fn press(d: &mut Driver, key: Key) {
    d.key(key, Modifiers::NONE).expect("pressed");
}

fn type_over(d: &mut Driver, text: &str) {
    d.type_text(text).expect("typed");
    press(d, Key::Enter);
}

/// What the keyboard is on after each of `keys` in turn.
fn walk(d: &mut Driver, keys: &[(Key, Modifiers)]) -> Vec<Option<String>> {
    keys.iter()
        .map(|&(key, modifiers)| {
            d.key(key, modifiers).expect("pressed");
            d.focused()
        })
        .collect()
}

const TAB: (Key, Modifiers) = (Key::Tab, Modifiers::NONE);
const BACK: (Key, Modifiers) = (Key::Tab, Modifiers::SHIFT);

/// Tab until `label` has the keyboard.
fn tab_to(d: &mut Driver, label: &str) {
    for _ in 0..120 {
        if d.focused().as_deref() == Some(label) {
            return;
        }
        press(d, Key::Tab);
    }
    panic!("Tab reaches `{label}`: {}", d.dump());
}

/// A plate 60 by 40 by 30, its `distance` left by Enter.
fn plate(label: &str) -> Driver {
    let mut d = empty(label);
    for at in ["Add", "New profile", "m", "mm", "Add rectangle loop"] {
        click(&mut d, at);
    }
    click(&mut d, "Extrude");
    type_over(&mut d, "30");
    click(&mut d, "Zoom to fit");
    d
}

/// **The whole rule on one field**, which reads `was` and is reached by
/// Tab from the window's first control:
///
/// - the first Enter keeps the keyboard on it, and `typed` then replaces
///   all of its text, so it reads `now`;
/// - the Enter after that leaves the keyboard on nothing, so the
///   window's keys are heard;
/// - Tab then lands where Tab lands from the field itself, and Shift+Tab
///   where Shift+Tab does.
fn the_rule_holds(d: &mut Driver, was: &str, typed: &str, now: &str) {
    tab_to(d, was);
    let onward = walk(d, &[TAB]);
    let there = walk(d, &[BACK]);
    assert_eq!(there, [Some(was.to_owned())], "Shift+Tab undoes Tab");
    let back = walk(d, &[BACK]);
    assert_ne!(back, onward, "the premise: the field has two neighbours");
    assert_eq!(walk(d, &[TAB]), [Some(was.to_owned())]);

    press(d, Key::Enter);
    assert_eq!(
        d.focused().as_deref(),
        Some(was),
        "Enter on a field just reached opens it: {}",
        d.dump()
    );
    type_over(d, typed);
    assert!(d.shows(now), "{typed} replaced {was}: {}", d.dump());
    assert_eq!(d.focused(), None, "Enter leaves the field it lands");

    assert_eq!(walk(d, &[TAB]), onward, "Tab goes on from the field");
    assert_eq!(walk(d, &[BACK]), [Some(now.to_owned())]);
    // Opened, and left again as it was.
    press(d, Key::Enter);
    press(d, Key::Enter);
    assert_eq!(d.focused(), None, "a second Enter leaves the field");
    assert_eq!(walk(d, &[BACK]), back, "Shift+Tab goes back from it");
}

/// A feature's own row. Red on `None` for the keyboard after the first
/// Enter, on `30 mm` for the value, and on `New…`, the window's first
/// control, after Tab.
#[test]
fn the_rule_holds_in_properties() {
    let mut d = plate("keyboard-properties");
    the_rule_holds(&mut d, "30 mm", "25", "25 mm");
}

/// The profile editor's held step.
#[test]
fn the_rule_holds_in_the_profile_editor() {
    let mut d = empty("keyboard-profile");
    for at in ["Add", "New profile", "m", "mm", "Add circle loop"] {
        click(&mut d, at);
    }
    the_rule_holds(&mut d, "5 mm", "7", "7 mm");
}

/// A variable's row, which a declaration opens.
#[test]
fn the_rule_holds_in_the_variables_list() {
    let mut d = plate("keyboard-variables");
    click(&mut d, "New variable…");
    d.type_text("w").expect("typed");
    click(&mut d, "length");
    click(&mut d, "Create variable");
    type_over(&mut d, "12");
    the_rule_holds(&mut d, "12", "14", "14");
}

/// The placement editor's value rows.
#[test]
fn the_rule_holds_in_the_placement_editor() {
    let mut d = plate("keyboard-placement");
    click(&mut d, "Add");
    click(&mut d, "New frame");
    // Three rows told apart by their numbers.
    for value in ["4 mm", "5 mm", "6 mm"] {
        click(&mut d, "0 mm");
        type_over(&mut d, value);
    }
    the_rule_holds(&mut d, "5 mm", "7 mm", "7 mm");
}

/// **A placement's row reached by Tab from the row above it is typed
/// over**, as a feature's is. Red on `9 mm6 mm`, or whatever of the old
/// text the caret stood beside.
#[test]
fn tab_from_one_placement_row_to_the_next_selects_its_text() {
    let mut d = plate("keyboard-placement-tab");
    click(&mut d, "Add");
    click(&mut d, "New frame");
    for value in ["4 mm", "8 mm", "6 mm"] {
        click(&mut d, "0 mm");
        type_over(&mut d, value);
    }
    tab_to(&mut d, "8 mm");
    assert_eq!(walk(&mut d, &[TAB]), [Some("6 mm".to_owned())]);
    type_over(&mut d, "9 mm");
    assert!(d.shows("9 mm") && d.shows("8 mm"), "{}", d.dump());
}

/// **A feature's row that refused its text keeps to the rule**, text that
/// does not parse and text of another kind of value alike
/// (`Refusal::keeps_text`): Tab goes on from it and Shift+Tab comes back,
/// an Enter there opens it to be typed over, and Escape puts back the
/// value. Red on the refused text kept.
#[test]
fn the_rule_holds_over_a_features_refused_text() {
    for refused in ["nonsense(", "5 deg"] {
        let mut d = plate("keyboard-refused-slot");
        tab_to(&mut d, "30 mm");
        let onward = walk(&mut d, &[TAB]);
        walk(&mut d, &[BACK]);
        press(&mut d, Key::Enter);
        type_over(&mut d, refused);
        assert!(d.shows(refused), "{refused} stands: {}", d.dump());
        assert_eq!(d.focused(), None, "{refused}: Enter leaves it");
        assert_eq!(walk(&mut d, &[TAB]), onward, "{refused}");
        assert_eq!(walk(&mut d, &[BACK]), [Some(refused.to_owned())]);
        press(&mut d, Key::Enter);
        assert_eq!(d.focused().as_deref(), Some(refused), "Enter opens it");
        type_over(&mut d, "25");
        assert!(d.shows("25 mm") && !d.shows(refused), "{}", d.dump());

        tab_to(&mut d, "25 mm");
        press(&mut d, Key::Enter);
        type_over(&mut d, refused);
        press(&mut d, Key::Escape);
        assert!(d.shows("25 mm") && !d.shows(refused), "{}", d.dump());
        assert_eq!(walk(&mut d, &[TAB]), onward, "{refused}");
    }
}

/// **A placement row that refused its text keeps to the rule**: Enter
/// leaves it with the text standing, Tab and Shift+Tab go on from it and
/// come back, an Enter there opens it to be typed over, and one Escape
/// puts back what the row held, whether the keyboard is in it or on
/// nothing. Red on the refused text kept, or on `New…` after Tab.
#[test]
fn the_rule_holds_over_a_placement_rows_refused_text() {
    const REFUSED: &str = "nonsense(";
    let mut d = three_slides("keyboard-refused");
    let refuse = |d: &mut Driver, was: &str| {
        tab_to(d, was);
        press(d, Key::Enter);
        type_over(d, REFUSED);
        assert!(d.shows(REFUSED) && !d.shows(was), "{}", d.dump());
        assert_eq!(d.focused(), None, "Enter leaves it");
    };
    refuse(&mut d, "8 mm");
    assert_eq!(walk(&mut d, &[TAB]), [Some("6 mm".to_owned())]);
    assert_eq!(walk(&mut d, &[BACK]), [Some(REFUSED.to_owned())]);
    press(&mut d, Key::Enter);
    assert_eq!(d.focused().as_deref(), Some(REFUSED), "Enter opens it");
    type_over(&mut d, "7 mm");
    assert!(d.shows("7 mm") && !d.shows(REFUSED), "{}", d.dump());

    refuse(&mut d, "7 mm");
    press(&mut d, Key::Escape);
    assert!(d.shows("7 mm") && !d.shows(REFUSED), "{}", d.dump());
    assert_eq!(walk(&mut d, &[TAB]), [Some("6 mm".to_owned())]);

    refuse(&mut d, "7 mm");
    walk(&mut d, &[TAB, BACK]);
    press(&mut d, Key::Enter);
    d.type_text("99").expect("typed");
    press(&mut d, Key::Escape);
    assert!(d.shows("7 mm") && !d.shows(REFUSED), "{}", d.dump());
    assert_eq!(d.focused(), None, "Escape leaves it");
    assert_eq!(walk(&mut d, &[TAB]), [Some("6 mm".to_owned())]);
}

/// **A drag of a placement row leaves the keyboard on nothing**, and what
/// it wrote is a row like any other: Tab reaches it and Enter opens it.
/// Red on a keyboard that the drag left somewhere.
#[test]
fn a_placement_row_that_was_dragged_keeps_to_the_rule() {
    let mut d = three_slides("keyboard-dragged");
    let from = d.find("8 mm", 0).expect("the row");
    d.drag(
        from,
        from + Vec2::new(40.0, 0.0),
        PointerButton::Primary,
        Modifiers::NONE,
        8,
    )
    .expect("dragged");
    assert!(!d.shows("8 mm"), "the premise: {}", d.dump());
    assert_eq!(d.focused(), None);
    tab_to(&mut d, "6 mm");
    let back = walk(&mut d, &[BACK]);
    press(&mut d, Key::Enter);
    assert_eq!(vec![d.focused()], back, "Enter opens it");
    type_over(&mut d, "9 mm");
    assert!(d.shows("9 mm"), "{}", d.dump());
    assert_eq!(walk(&mut d, &[TAB]), [Some("6 mm".to_owned())]);
}

/// **A press of the pointer ends the walk**: Tab then starts where egui
/// starts it, at the window's first control. Red if the field left by
/// Enter is gone on from after a click elsewhere, which would take the
/// keyboard to a place the person left.
#[test]
fn a_press_elsewhere_ends_the_walk() {
    let mut d = plate("keyboard-press");
    click(&mut d, "30 mm");
    type_over(&mut d, "25");
    vclick(&mut d, 0.05, 0.05);
    assert_eq!(walk(&mut d, &[TAB]), [Some("New…".to_owned())]);
}

/// **Escape leaves a field as Enter does**: the value stands, and Tab
/// goes on. Red on `New…`.
#[test]
fn tab_goes_on_from_a_field_escape_left() {
    let mut d = plate("keyboard-escape");
    click(&mut d, "30 mm");
    let onward = walk(&mut d, &[TAB]);
    click(&mut d, "30 mm");
    d.type_text("99").expect("typed");
    press(&mut d, Key::Escape);
    assert!(d.shows("30 mm"), "Escape wrote nothing: {}", d.dump());
    assert_eq!(d.focused(), None);
    assert_eq!(walk(&mut d, &[TAB]), onward);
}

/// A press of `key`, for a frame that is handed more than one thing.
fn down(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// The placement editor with its three slides at 4, 8 and 6 mm.
fn three_slides(label: &str) -> Driver {
    let mut d = plate(label);
    click(&mut d, "Add");
    click(&mut d, "New frame");
    for value in ["4 mm", "8 mm", "6 mm"] {
        click(&mut d, "0 mm");
        type_over(&mut d, value);
    }
    d
}

/// **What is pressed in one slow frame does what it does pressed slowly**:
/// a walk by Tab or Shift+Tab, an Enter, a value and an Enter write the
/// field that the walk ended on, and no other; and a value typed ahead of
/// a Tab lands in the field it was typed in. Red on the value in the field
/// before, or in none.
#[test]
fn a_slow_frame_does_what_its_keys_do_one_by_one() {
    let text = |words: &str| egui::Event::Text(words.to_owned());
    let tab = || down(Key::Tab, Modifiers::NONE);
    let back = || down(Key::Tab, Modifiers::SHIFT);
    let enter = || down(Key::Enter, Modifiers::NONE);
    // `8 mm` and `6 mm` are one Tab apart.
    let slides = |from: &str, events: Vec<egui::Event>| {
        let mut d = three_slides("keyboard-slow");
        tab_to(&mut d, from);
        d.step(events);
        d.settle().expect("settles");
        ["4 mm", "8 mm", "6 mm"].map(|was| d.shows(was))
    };
    let seven = || text("7 mm");
    assert_eq!(
        slides("8 mm", vec![tab(), enter(), seven(), enter()]),
        [true, true, false]
    );
    assert_eq!(
        slides("6 mm", vec![back(), enter(), seven(), enter()]),
        [true, false, true]
    );
    assert_eq!(
        slides("8 mm", vec![enter(), seven(), tab()]),
        [true, false, true]
    );
    assert_eq!(slides("8 mm", vec![seven(), tab()]), [true, false, true]);
}

/// **Tab goes on from a field left in the very next frame after Tab
/// reached it.** Red on `New…`.
#[test]
fn tab_goes_on_from_a_field_left_as_soon_as_it_was_reached() {
    let mut d = three_slides("keyboard-at-once");
    tab_to(&mut d, "6 mm");
    let onward = walk(&mut d, &[TAB]);
    assert_ne!(onward, [Some("New…".to_owned())], "the premise");
    tab_to(&mut d, "8 mm");
    d.step(vec![down(Key::Tab, Modifiers::NONE)]);
    d.step(vec![down(Key::Escape, Modifiers::NONE)]);
    d.settle().expect("settles");
    assert_eq!(d.focused(), None, "the premise");
    assert_eq!(walk(&mut d, &[TAB]), onward);
}

/// **What is typed in the frame of the Enter that opens a field is the
/// field's to undo**, and not the document's. Red on a step taken back
/// from the history, or landed in it.
#[test]
fn a_character_typed_with_the_opening_enter_is_undone_in_the_field() {
    let mut d = plate("keyboard-undo-opening");
    let steps = d.session().history().len();
    tab_to(&mut d, "30 mm");
    d.step(vec![
        down(Key::Enter, Modifiers::NONE),
        egui::Event::Text("7".to_owned()),
    ]);
    d.settle().expect("settles");
    assert_eq!(d.focused().as_deref(), Some("7"), "the premise");
    d.key(Key::Z, Modifiers::CTRL | Modifiers::COMMAND)
        .expect("pressed");
    d.settle().expect("settles");
    assert_eq!(d.focused().as_deref(), Some("30 mm"), "{}", d.dump());
    assert_eq!(d.session().history().len(), steps, "{}", d.dump());
}

/// **An Escape in the frame after the Enter that opens a field is the
/// field's**, and a floating window stays. Red on the window closed.
#[test]
fn an_escape_right_after_a_field_opens_is_the_fields() {
    let mut d = plate("keyboard-escape-window");
    click(&mut d, "Controls");
    // The toolbar's button, and the window's title.
    let open = |d: &Driver| {
        let said = d.screen().iter().filter(|landed| landed.text == "Controls");
        said.count() == 2
    };
    assert!(open(&d), "the premise: {}", d.dump());
    tab_to(&mut d, "30 mm");
    d.step(vec![down(Key::Enter, Modifiers::NONE)]);
    d.step(vec![down(Key::Escape, Modifiers::NONE)]);
    d.settle().expect("settles");
    assert_eq!(d.focused(), None, "the field took it");
    assert!(open(&d), "and the window stays: {}", d.dump());
}

/// **The size a node is inserted at has the keyboard, however it was
/// made**: each creation that inserts a size, and the row it is typed
/// into. Red on `None` for a creation `typed_over` does not name.
#[test]
fn a_new_nodes_size_has_the_keyboard() {
    let mut d = empty("keyboard-sizes");
    for at in ["Add", "New profile", "m", "mm", "Add rectangle loop"] {
        click(&mut d, at);
    }
    common::revolve_about_a_side(&mut d);
    assert_eq!(d.focused().as_deref(), Some("2 pi rad"), "{}", d.dump());
    for tube in ["New ring tube", "New hollow elbow tube"] {
        let mut d = empty("keyboard-tubes");
        click(&mut d, "Add");
        click(&mut d, tube);
        type_over(&mut d, "77 mm");
        let row = d.find("tube major radius", 0).expect("its row").y;
        let typed = d.find("77 mm", 0).expect("the value typed").y;
        assert!((row - typed).abs() < 3.0, "{tube}: {}", d.dump());
    }
}

/// **A shell's thickness has the keyboard whether or not it built**: a
/// plate opened at the top, and the same plate with every edge rounded,
/// which no wall of the inserted size hollows. Red on `None` for both.
#[test]
fn a_shells_thickness_has_the_keyboard_built_or_failed() {
    for rounded in [false, true] {
        let mut d = plate(if rounded {
            "shell-failed"
        } else {
            "shell-built"
        });
        if rounded {
            for at in ["Reshape", "Blend tool…", "Select all edges", "Commit blend"] {
                click(&mut d, at);
            }
            type_over(&mut d, "4");
        }
        click(&mut d, "Reshape");
        click(&mut d, "Shell tool…");
        vclick(&mut d, 0.5, 0.42);
        click(&mut d, "Commit shell");
        assert_eq!(d.shows("Shell 1 failed"), rounded, "{}", d.dump());
        type_over(&mut d, "2");
        let row = d.find("shell thickness", 0).expect("its row").y;
        let typed = d.find("2 mm", 0).expect("the value typed").y;
        assert!((row - typed).abs() < 3.0, "{}", d.dump());
    }
}

/// **A loft's height is called its height**, and the number typed next
/// is it. Red on `section 2 station slide 1`, and on the `v degree` and
/// `structural` of its other row.
#[test]
fn a_lofts_height_is_called_height_and_has_the_keyboard() {
    let mut d = empty("keyboard-loft");
    for at in [
        "Add",
        "New profile",
        "m",
        "mm",
        "Add rectangle loop",
        "Add",
        "New profile",
        "Add rectangle loop",
        "Add",
        "Loft tool…",
        "Profile 1",
        "Commit loft",
    ] {
        click(&mut d, at);
    }
    type_over(&mut d, "17");
    let row = d.find("height", 0).expect("its row").y;
    let typed = d.find("17 mm", 0).expect("the value typed").y;
    assert!((row - typed).abs() < 3.0, "{}", d.dump());
    assert!(d.shows("degree between sections"), "{}", d.dump());
    assert!(!d.shows("structural"), "{}", d.dump());
}
