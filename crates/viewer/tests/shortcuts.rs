//! **The toolbar's controls by keyboard** (`crates/viewer/README.md`,
//! "Keys"): a key does what its button does, through the same act, and
//! where the button is greyed the status line says why. A text field that
//! has the keyboard takes its own undo first, and what is typed in it is
//! written before a save.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use egui::{Event, Key, Modifiers, PointerButton, Vec2};
use viewer::app::drive::Driver;

const SHIFTED: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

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
}

fn press(d: &mut Driver, modifiers: Modifiers, key: Key) {
    d.key(key, modifiers).expect("settles");
}

/// The committed steps so far, the root aside.
fn at(d: &Driver) -> usize {
    d.session().history().path().len() - 1
}

/// A plate, with `Extrude 1` selected.
fn plate(label: &str) -> Driver {
    let mut d = empty(label);
    for press in ["Add", "New profile", "Add rectangle loop", "Extrude"] {
        click(&mut d, press);
    }
    d
}

fn event(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

/// The distance of `Extrude 1`, which reads `shown`, clicked into as a
/// hand does, the press and the release on frames of their own, and all
/// of its text selected.
fn into_the_distance(d: &mut Driver, shown: &str) {
    let at = d
        .screen()
        .iter()
        .find(|landed| landed.text == shown && landed.visible().is_some())
        .and_then(|landed| landed.visible())
        .unwrap_or_else(|| panic!("the distance's field: {}", d.dump()));
    d.move_to(at.center());
    for pressed in [true, false] {
        d.step(vec![Event::PointerButton {
            pos: at.center(),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }
    d.settle().expect("settles");
    assert!(
        d.focused().is_some(),
        "a field has the keyboard: {}",
        d.dump()
    );
    press(d, Modifiers::COMMAND, Key::A);
}

/// **Undo and both of Redo's keys step the document**, as the buttons do,
/// and each says why where its button is greyed. Red where a key reaches
/// nothing, or a press the button would refuse goes by without a word.
#[test]
fn undo_and_redo_step_the_document_by_key() {
    let mut d = plate("keys-undo");
    let steps = at(&d);
    assert!(steps >= 2, "a premise: {steps}");
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(at(&d), steps - 1, "Ctrl+Z\n{}", d.dump());
    press(&mut d, SHIFTED, Key::Z);
    assert_eq!(at(&d), steps, "Ctrl+Shift+Z\n{}", d.dump());
    press(&mut d, Modifiers::COMMAND, Key::Z);
    press(&mut d, Modifiers::COMMAND, Key::Y);
    assert_eq!(at(&d), steps, "Ctrl+Y\n{}", d.dump());
    assert!(!d.dump().contains("nothing to redo"), "{}", d.dump());
    press(&mut d, Modifiers::COMMAND, Key::Y);
    assert_eq!(at(&d), steps);
    assert!(d.dump().contains("nothing to redo"), "{}", d.dump());
    for _ in 0..steps {
        press(&mut d, Modifiers::COMMAND, Key::Z);
    }
    assert_eq!(at(&d), 0);
    assert!(!d.dump().contains("nothing to undo"), "{}", d.dump());
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert!(d.dump().contains("nothing to undo"), "{}", d.dump());
}

/// **AltGr is ctrl and alt, and types letters**: with it the keys press
/// nothing. Red where the modifiers are matched loosely.
#[test]
fn altgr_presses_no_control() {
    let mut d = plate("keys-altgr");
    let steps = at(&d);
    press(&mut d, Modifiers::COMMAND | Modifiers::ALT, Key::Z);
    assert_eq!(at(&d), steps);
}

/// **A held key undoes again and again, and saves once.** Red where the
/// repeats of Ctrl+Z are dropped, or a held Ctrl+N presses twice.
#[test]
fn a_held_key_repeats_an_undo_alone() {
    let mut d = plate("keys-held");
    let steps = at(&d);
    // Two presses with no release between, in one slow frame.
    let twice = |key| vec![event(key, Modifiers::COMMAND, true); 2];
    d.step(twice(Key::Z));
    d.settle().expect("settles");
    assert_eq!(at(&d), steps - 2, "{}", d.dump());
    d.step(vec![event(Key::Z, Modifiers::COMMAND, false)]);
    d.without_dialogs();
    d.step(twice(Key::O));
    d.settle().expect("settles");
    assert!(d.dump().contains("zenity"), "{}", d.dump());
}

/// **A field's own undo goes first, and the document's when the field has
/// nothing left to take back.** Red where Ctrl+Z in a field reaches past
/// what was typed there, where it does nothing once that is gone, and
/// where moving the caret counts as something to take back.
#[test]
fn a_fields_own_undo_goes_first() {
    let mut d = plate("keys-field");
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    let opened = d.focused();
    d.type_text("37 mm").expect("settles");
    assert_eq!(d.focused().as_deref(), Some("37 mm"));
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(d.focused(), opened, "the typing is taken back");
    assert_eq!(at(&d), steps, "and nothing else is");
    press(&mut d, SHIFTED, Key::Z);
    assert_eq!(d.focused().as_deref(), Some("37 mm"), "put back");
    assert_eq!(at(&d), steps);
    press(&mut d, Modifiers::COMMAND, Key::Z);
    press(&mut d, Modifiers::NONE, Key::ArrowLeft);
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(at(&d), steps - 1, "{}", d.dump());
}

/// **A field's undo is of what is typed in it now**: the text of the
/// last time it had the keyboard does not come back into it. Red where
/// egui's record of a field outlives its typing.
#[test]
fn a_fields_undo_ends_with_its_typing() {
    let mut d = plate("keys-field-again");
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 mm").expect("settles");
    press(&mut d, Modifiers::NONE, Key::Enter);
    let steps = at(&d);
    into_the_distance(&mut d, "37 mm");
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(at(&d), steps - 1, "the document's undo\n{}", d.dump());
}

/// **What is typed in a field is in the file that Ctrl+S writes**, as a
/// click on Save has it, even where the keys come with the last of the
/// typing in one slow frame. Red where the save leaves the text in the
/// field, or the field loses it.
#[test]
fn a_save_by_key_writes_what_is_typed() {
    let mut d = plate("keys-save");
    let path = common::tempdir("keys-save-file").join("plate.pncad");
    d.save(&path).expect("settles");
    let saved = std::fs::read_to_string(&path).expect("the file");
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    d.step(vec![
        Event::Text("37 mm".to_owned()),
        event(Key::S, Modifiers::COMMAND, true),
    ]);
    d.settle().expect("settles");
    assert_eq!(at(&d), steps + 1, "the field's text landed\n{}", d.dump());
    let again = std::fs::read_to_string(&path).expect("the file");
    assert_ne!(saved, again, "and was saved");
    assert_eq!(d.focused(), None);
}

/// **Text that a field cannot take is not lost to a save**: it is refused
/// in words and stays, as when it is left by a click.
#[test]
fn a_save_by_key_keeps_text_that_is_refused() {
    let mut d = plate("keys-refused");
    let path = common::tempdir("keys-refused-file").join("plate.pncad");
    d.save(&path).expect("settles");
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 zz").expect("settles");
    press(&mut d, Modifiers::COMMAND, Key::S);
    assert_eq!(at(&d), steps);
    assert!(d.dump().contains("37 zz"), "{}", d.dump());
}

/// **The file keys say why where there is no file chooser**, in the words
/// their greyed buttons give; Ctrl+N opens the form and puts the keyboard
/// in it, and pressed again keeps what was typed there.
#[test]
fn the_file_keys_press_their_buttons() {
    let mut d = plate("keys-files");
    d.without_dialogs();
    for (modifiers, key) in [
        (Modifiers::COMMAND, Key::O),
        (Modifiers::COMMAND, Key::S),
        (SHIFTED, Key::S),
    ] {
        press(&mut d, Modifiers::COMMAND, Key::Z);
        assert!(!d.dump().contains("zenity"), "{}", d.dump());
        press(&mut d, modifiers, key);
        assert!(d.dump().contains("zenity"), "{key:?}: {}", d.dump());
        press(&mut d, SHIFTED, Key::Z);
    }
    press(&mut d, Modifiers::COMMAND, Key::N);
    assert!(d.shows("Create document"), "{}", d.dump());
    d.type_text("bracket").expect("settles");
    press(&mut d, Modifiers::COMMAND, Key::N);
    assert_eq!(d.focused().as_deref(), Some("bracket"), "{}", d.dump());
}

/// **Each control's hover and the Controls window say its keys, and a
/// page says only the ones a browser gives it.** Red where a page claims
/// Ctrl+N, which opens the browser's own window and never reaches it.
#[test]
fn the_keys_are_said_where_they_work() {
    let mut d = plate("keys-said");
    let keys = [
        ("New…", "Ctrl+N"),
        ("Open…", "Ctrl+O"),
        ("Save", "Ctrl+S"),
        ("Save As…", "Ctrl+Shift+S"),
        ("Undo", "Ctrl+Z"),
        ("Redo", "Ctrl+Shift+Z or Ctrl+Y"),
    ];
    for paged in [false, true] {
        if paged {
            let _ = d.in_page();
            d.settle().expect("settles");
        }
        let given = |said: &str| !(paged && said == "Ctrl+N");
        for (label, said) in keys {
            d.hover(label, 0).expect("the control");
            assert_eq!(
                d.dump().contains(said),
                given(said),
                "{label}, paged {paged}: {}",
                d.dump()
            );
        }
        click(&mut d, "Controls");
        for (_, said) in keys {
            assert_eq!(d.shows(said), given(said), "{said}: {}", d.dump());
        }
        click(&mut d, "Controls");
    }
    let steps = at(&d);
    press(&mut d, Modifiers::COMMAND, Key::N);
    assert!(!d.shows("Create document"), "the browser's: {}", d.dump());
    assert_eq!(at(&d), steps);
}
