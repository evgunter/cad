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

/// `key` pressed and let go.
fn tap(key: Key, modifiers: Modifiers) -> [Event; 2] {
    [event(key, modifiers, true), event(key, modifiers, false)]
}

/// A click at `pos`.
fn clicked(pos: egui::Pos2) -> [Event; 2] {
    [true, false].map(|pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    })
}

/// **A key, and what is typed after it, in one slow frame**: the text goes
/// where the key leads. Red where the typing is handed over before the
/// key is done.
#[test]
fn what_is_typed_after_a_key_comes_after_it() {
    let mut d = plate("keys-then-text");
    let mut events = tap(Key::N, Modifiers::COMMAND).to_vec();
    events.push(Event::Text("bracket".to_owned()));
    d.step(events);
    d.settle().expect("settles");
    assert_eq!(d.focused().as_deref(), Some("bracket"), "{}", d.dump());
}

/// **Keys, and a click after them, in one slow frame**: Undo twice and a
/// click on Redo, which is live only once they are done. Red where the
/// click goes ahead of either.
#[test]
fn a_click_after_a_key_comes_after_it() {
    let mut d = plate("keys-then-click");
    let steps = at(&d);
    let redo = d.find("Redo", 0).expect("drawn");
    d.move_to(redo);
    let undo = tap(Key::Z, Modifiers::COMMAND);
    d.step([undo.clone(), undo, clicked(redo)].concat());
    d.settle().expect("settles");
    assert_eq!(at(&d), steps - 1, "{}", d.dump());
}

/// **A click after a key lands on nothing that the key put under it**:
/// Undo takes `Extrude 1` away and shows `Profile 1`, whose own Delete
/// may stand where that one's did. The click is dropped, and said. Red
/// where it deletes the profile, and where it goes without a word.
#[test]
fn a_click_after_a_key_lands_on_nothing_else() {
    for (label, name) in [("Delete", "delete"), ("Extrude 1", "node")] {
        let mut d = plate(&format!("keys-click-gone-{name}"));
        let steps = at(&d);
        let on = d.find(label, 0).expect("drawn");
        d.move_to(on);
        d.step([tap(Key::Z, Modifiers::COMMAND), clicked(on)].concat());
        d.settle().expect("settles");
        assert_eq!(at(&d), steps - 1, "{}", d.dump());
        assert_eq!(d.session().committed_doc().ids().len(), 1, "{}", d.dump());
        assert!(d.dump().contains("click again"), "{}", d.dump());
        // The next click is heard.
        click(&mut d, "Redo");
        assert_eq!(at(&d), steps, "{}", d.dump());
    }
}

/// **What says nothing does not part the repeats of a held key**: the
/// pointer moved or gone, another key let go of, an input method with
/// nothing composed. A scroll does part them.
#[test]
fn only_what_a_person_did_parts_the_repeats() {
    let quiet = [
        vec![Event::MouseMoved(Vec2::new(1.0, 0.0))],
        vec![Event::PointerGone],
        vec![event(Key::X, Modifiers::COMMAND, false)],
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: String::new(),
            active_range_chars: None,
        })],
    ];
    let scroll = vec![Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: Vec2::new(0.0, 1.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::COMMAND,
    }];
    let undone = |between: &[Event]| {
        let mut d = plate("keys-parted");
        let steps = at(&d);
        assert!(steps >= 3, "the premise: {steps}");
        let mut events = Vec::new();
        for _ in 0..3 {
            events.push(event(Key::Z, Modifiers::COMMAND, true));
            events.extend_from_slice(between);
        }
        events.push(event(Key::Z, Modifiers::COMMAND, false));
        d.step(events);
        d.settle().expect("settles");
        steps - at(&d)
    };
    for between in &quiet {
        assert_eq!(undone(between), 2, "{between:?}");
    }
    assert_eq!(undone(&scroll), 3, "a scroll");
}

/// **A press that can only move the camera is aimed at no document**: a
/// drag of the middle button that comes with an Undo turns the picture, and
/// nothing is said of it. Red where it is dropped as a click is.
#[test]
fn a_drag_of_the_camera_after_a_key_is_not_dropped() {
    let mut d = plate("keys-camera");
    let steps = at(&d);
    let from = d.in_viewport(0.4, 0.5).expect("drawn");
    d.move_to(from);
    let middle = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Middle,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let mut events = tap(Key::Z, Modifiers::COMMAND).to_vec();
    events.push(middle(from, true));
    d.step(events);
    d.settle().expect("settles");
    assert_eq!(at(&d), steps - 1, "{}", d.dump());
    assert!(!d.dump().contains("click again"), "{}", d.dump());
    d.step(vec![middle(from, false)]);
}

/// **An input method that has composed nothing has typed nothing**: a Redo
/// after it, in a field whose caret moved, is the document's. Red where its
/// empty report counts as typing.
#[test]
fn an_empty_composition_is_not_typing() {
    let mut d = plate("keys-ime");
    into_the_distance(&mut d, "0.003 m");
    let mut events = tap(Key::End, Modifiers::NONE).to_vec();
    events.push(Event::Ime(egui::ImeEvent::Preedit {
        text: String::new(),
        active_range_chars: None,
    }));
    events.extend(tap(Key::Z, SHIFTED));
    d.step(events);
    d.settle().expect("settles");
    assert!(d.dump().contains("nothing to redo"), "{}", d.dump());
    assert!(!d.dump().contains("in the field"), "{}", d.dump());
}

/// **The repeats that pile up behind a slow frame are one**: the document
/// does not go on stepping after the key is let go. Red where each is a
/// step.
#[test]
fn the_repeats_of_a_slow_frame_are_one() {
    let mut d = plate("keys-piled");
    let steps = at(&d);
    assert!(steps >= 3, "the premise: {steps}");
    let mut events = vec![event(Key::Z, Modifiers::COMMAND, true); 9];
    events.push(event(Key::Z, Modifiers::COMMAND, false));
    d.step(events);
    d.settle().expect("settles");
    assert_eq!(at(&d), steps - 2, "{}", d.dump());
}

/// **A key let go of in another window is not held here**: the save after
/// it is one. Red where that press is read as a repeat, and does nothing.
#[test]
fn a_key_let_go_of_elsewhere_is_not_held() {
    let mut d = plate("keys-away");
    let page = d.in_page();
    d.step(vec![event(Key::S, Modifiers::COMMAND, true)]);
    d.step(vec![Event::WindowFocused(false)]);
    d.step(vec![Event::WindowFocused(true)]);
    d.step(vec![event(Key::S, Modifiers::COMMAND, true)]);
    d.settle().expect("settles");
    assert_eq!(page.downloads().len(), 2);
}

/// **In a Mac's browser, which says no key went up while ⌘ is down, two
/// presses of ⌘S are two saves, and ⌘S held down is not a save for each
/// repeat**: the first repeat comes late enough to pass for a press, and
/// is the only one that does. Red where the second press is read as a
/// repeat, and where the repeats, a tenth of a second apart, are read as
/// presses.
#[test]
fn two_saves_under_one_command_are_two_on_a_macs_page() {
    let mut d = plate("keys-mac-page");
    d.on_a_mac();
    let page = d.in_page();
    let save = |d: &mut Driver| d.step(vec![event(Key::S, Modifiers::COMMAND, true)]);
    let wait = |d: &mut Driver, frames| (0..frames).for_each(|_| d.step(Vec::new()));
    save(&mut d);
    wait(&mut d, 7);
    save(&mut d);
    wait(&mut d, 7);
    assert_eq!(page.downloads().len(), 2, "two presses");
    for _ in 0..10 {
        save(&mut d);
        wait(&mut d, 1);
    }
    assert_eq!(page.downloads().len(), 3, "held on");
}

/// **A Redo with nothing to put back leaves a field and its text alone,
/// and says so**, and is the document's where the field holds only what
/// it opened with. Red where it enters the text, where it goes without a
/// word, and where a field merely open keeps the document's Redo.
#[test]
fn a_redo_with_nothing_to_put_back_says_so() {
    let mut d = plate("keys-redo-said");
    press(&mut d, Modifiers::COMMAND, Key::Z);
    press(&mut d, SHIFTED, Key::Z);
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37").expect("settles");
    press(&mut d, SHIFTED, Key::Z);
    assert_eq!(d.focused().as_deref(), Some("37"), "{}", d.dump());
    assert_eq!(at(&d), steps);
    let said = "nothing to redo in the field";
    assert!(d.dump().contains(said), "{}", d.dump());
    press(&mut d, Modifiers::COMMAND, Key::Z);
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(at(&d), steps - 1, "{}", d.dump());
    press(&mut d, SHIFTED, Key::Z);
    assert_eq!(at(&d), steps, "{}", d.dump());
    // A field opened, and its caret just moved, and nothing typed.
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 mm").expect("settles");
    press(&mut d, Modifiers::NONE, Key::Enter);
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(at(&d), steps, "{}", d.dump());
    into_the_distance(&mut d, "0.003 m");
    d.step(vec![event(Key::ArrowLeft, Modifiers::NONE, true)]);
    d.step(tap(Key::Z, SHIFTED).to_vec());
    d.settle().expect("settles");
    assert_eq!(at(&d), steps + 1, "{}", d.dump());
}

/// **A field opened on an expression has nothing of its own to undo**:
/// the document's undo it is, and the expression stays. Red where the
/// field's undo reaches back to the number it showed before it opened.
#[test]
fn a_field_opened_on_an_expression_does_not_undo_into_its_number() {
    let mut d = plate("keys-driven");
    into_the_distance(&mut d, "0.003 m");
    d.type_text("2 mm + 3 mm").expect("settles");
    press(&mut d, Modifiers::NONE, Key::Enter);
    let steps = at(&d);
    let shown = (d.screen().iter())
        .map(|landed| landed.text.clone())
        .find(|text| text == "5 mm" || text == "0.005 m")
        .unwrap_or_else(|| panic!("the field: {}", d.dump()));
    into_the_distance(&mut d, &shown);
    assert_eq!(d.focused().as_deref(), Some("2 mm + 3 mm"), "the premise");
    press(&mut d, Modifiers::COMMAND, Key::Z);
    assert_eq!(at(&d), steps - 1, "{:?}\n{}", d.focused(), d.dump());
}

/// **Text goes with the node its field was of, and is said**: by Undo's
/// button, by its key and by Delete. The next node, which an undo gives
/// the same id, opens without it. Red where the line is silent or leaves
/// out the text, and where the text stands in the next node's field.
#[test]
fn text_goes_with_its_node_and_is_said() {
    for way in ["Undo", "Ctrl+Z", "Delete"] {
        let mut d = plate(&format!("keys-text-gone-{way}"));
        into_the_distance(&mut d, "0.003 m");
        d.type_text("37 zz").expect("settles");
        press(&mut d, Modifiers::NONE, Key::Enter);
        match way {
            "Ctrl+Z" => press(&mut d, Modifiers::COMMAND, Key::Z),
            button => click(&mut d, button),
        }
        let said = "Extrude 1: “37 zz”, typed in a field, was discarded — \
                    it is no longer in the document";
        assert!(d.dump().contains(said), "{way}: {}", d.dump());
        click(&mut d, "Fit");
        click(&mut d, "Profile 1");
        click(&mut d, "Extrude");
        assert!(d.shows("Extrude 1"), "{way}: {}", d.dump());
        assert!(!d.dump().contains("37 zz"), "{way}: {}", d.dump());
    }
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
