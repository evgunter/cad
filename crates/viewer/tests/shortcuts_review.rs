//! **Orders of the toolbar's keys that `shortcuts.rs` leaves out**: the
//! presses of one slow frame, or of two frames in a row, done in the
//! order they were made; a held key; a drag; and whose undo a press is.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
use viewer::app::drive::Driver;

const CTRL: Modifiers = Modifiers::COMMAND;
const SHIFTED: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

fn click(d: &mut Driver, label: &str) {
    d.click(label, 0)
        .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
}

fn at(d: &Driver) -> usize {
    d.session().history().path().len() - 1
}

/// A plate, with `Extrude 1` selected.
fn plate(label: &str) -> Driver {
    let mut d = Driver::start(
        common::tempdir(label).join("prefs.toml"),
        pncad::tolerance::witness(),
    )
    .expect("the app starts");
    d.resize(Vec2::new(1400.0, 1000.0));
    d.settle().expect("settles");
    for press in ["Add", "New profile", "Add rectangle loop", "Extrude"] {
        click(&mut d, press);
    }
    d
}

/// The same plate, with a file; and what the file holds.
fn filed(label: &str) -> (Driver, std::path::PathBuf) {
    let mut d = plate(label);
    let path = common::tempdir(&format!("{label}-file")).join("plate.pncad");
    d.save(&path).expect("settles");
    (d, path)
}

fn read(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).expect("the file")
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

/// `key` pressed and let go.
fn tap(key: Key, modifiers: Modifiers) -> [Event; 2] {
    [event(key, modifiers, true), event(key, modifiers, false)]
}

fn field(d: &Driver, shown: &str) -> Pos2 {
    d.screen()
        .iter()
        .find(|landed| landed.text == shown && landed.visible().is_some())
        .and_then(|landed| landed.visible())
        .unwrap_or_else(|| panic!("the distance's field: {}", d.dump()))
        .center()
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// The distance's field, which reads `shown`, opened by a click.
fn into_the_distance(d: &mut Driver, shown: &str) {
    let at = field(d, shown);
    d.move_to(at);
    d.step(vec![button(at, true)]);
    d.step(vec![button(at, false)]);
    d.settle().expect("settles");
    assert!(d.focused().is_some(), "{}", d.dump());
    d.key(Key::A, CTRL).expect("settles");
}

/// Long enough for egui to keep a point of a field's undo.
fn rest(d: &mut Driver) {
    for _ in 0..90 {
        d.step(Vec::new());
    }
}

/// **Typed, saved and undone in one slow frame**: the file holds what was
/// typed, since the save came first. Red where the undo reaches the field
/// ahead of the save.
#[test]
fn a_save_then_an_undo_in_one_frame_saves_what_was_typed() {
    let (mut d, path) = filed("keys-order-one");
    let before = read(&path);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 mm").expect("settles");
    let events = [tap(Key::S, CTRL), tap(Key::Z, CTRL)].concat();
    d.step(events);
    d.settle().expect("settles");
    assert_ne!(read(&path), before, "saved without it\n{}", d.dump());
}

/// **Saved on one frame and undone on the next**: the undo is somebody's.
/// Red where it is given to a field that the save makes the app leave.
#[test]
fn an_undo_on_the_frame_after_a_save_is_not_dropped() {
    let (mut d, path) = filed("keys-order-next");
    let before = read(&path);
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 mm").expect("settles");
    d.step(tap(Key::S, CTRL).to_vec());
    d.step(tap(Key::Z, CTRL).to_vec());
    d.settle().expect("settles");
    assert_ne!(read(&path), before, "a premise: the text was saved");
    assert_eq!(at(&d), steps, "the undo was dropped\n{}", d.dump());
}

/// **Two undos and a save in one slow frame**, over two typings: the save
/// is last, so the file and the field hold neither.
#[test]
fn two_undos_then_a_save_in_one_frame_are_done_in_order() {
    let (mut d, path) = filed("keys-order-three");
    let before = read(&path);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("3").expect("settles");
    rest(&mut d);
    d.type_text("7 mm").expect("settles");
    rest(&mut d);
    let events = [tap(Key::Z, CTRL), tap(Key::Z, CTRL), tap(Key::S, CTRL)].concat();
    d.step(events);
    d.settle().expect("settles");
    assert_eq!(read(&path), before, "{}", d.dump());
}

/// **An undo and a save in one frame, the caret just moved**: the undo is
/// the document's, and the file holds the document after it.
#[test]
fn an_undo_then_a_save_in_one_frame_saves_the_undone() {
    let (mut d, path) = filed("keys-order-caret");
    let before = read(&path);
    into_the_distance(&mut d, "0.003 m");
    d.step(vec![event(Key::ArrowLeft, Modifiers::NONE, true)]);
    d.step([tap(Key::Z, CTRL), tap(Key::S, CTRL)].concat());
    d.settle().expect("settles");
    assert_ne!(read(&path), before, "saved before the undo\n{}", d.dump());
}

/// **A held Ctrl+Z in a field stops once the field has no more to take
/// back**: the document's steps need a press of their own.
#[test]
fn a_held_undo_in_a_field_stops_at_the_field() {
    let mut d = plate("keys-held-field");
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 mm").expect("settles");
    for _ in 0..12 {
        d.step(vec![event(Key::Z, CTRL, true)]);
        d.step(Vec::new());
    }
    d.step(vec![event(Key::Z, CTRL, false)]);
    d.settle().expect("settles");
    assert_eq!(at(&d), steps, "{}", d.dump());
}

/// **Each press of Undo in a field is one party's**, over many orders of
/// typing, caret moves and rests: the field's text changes, or the
/// document steps back once; never both and never neither.
#[test]
fn each_undo_is_the_fields_or_the_documents() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut roll = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let (mut own, mut documents) = (0, 0);
    for round in 0..40 {
        let mut d = plate("keys-orders");
        into_the_distance(&mut d, "0.003 m");
        let mut did = Vec::new();
        for _ in 0..14 {
            let before = (d.focused(), at(&d));
            let turn = roll(9);
            match turn {
                0 | 1 => d.step(vec![Event::Text("4".to_owned())]),
                2 => d.step(vec![event(Key::ArrowLeft, Modifiers::NONE, true)]),
                3 => d.step(vec![event(Key::Backspace, Modifiers::NONE, true)]),
                4 => rest(&mut d),
                5 => d.step(vec![Event::Paste("12".to_owned())]),
                6 => {
                    d.step(vec![event(Key::A, CTRL, true)]);
                    d.step(vec![Event::Text("9".to_owned())]);
                }
                _ => {
                    d.step(tap(Key::Z, CTRL).to_vec());
                    for _ in 0..6 {
                        d.step(Vec::new());
                    }
                }
            }
            let after = (d.focused(), at(&d));
            did.push(format!("{turn}: {before:?} -> {after:?}"));
            if turn > 6 {
                let stepped = after.1 + 1 == before.1 && after.0.is_none();
                let text = after.1 == before.1 && after.0.is_some() && after.0 != before.0;
                assert!(text != stepped, "round {round}: {did:#?}");
                own += u32::from(text);
                documents += u32::from(stepped);
            }
            if after.0.is_none() {
                break;
            }
        }
    }
    assert!(own > 20 && documents > 5, "{own} and {documents}");
}

/// **Redo pressed once more than there is to put back**, in a field that
/// holds typed text: the text is not entered by it.
#[test]
fn a_redo_too_many_in_a_field_does_not_enter_the_text() {
    let mut d = plate("keys-redo-field");
    // A step to redo in the document.
    d.key(Key::Z, CTRL).expect("settles");
    d.key(Key::Y, CTRL).expect("settles");
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37").expect("settles");
    d.key(Key::Z, CTRL).expect("settles");
    d.key(Key::Z, SHIFTED).expect("settles");
    assert_eq!(d.focused().as_deref(), Some("37"), "a premise");
    d.key(Key::Z, SHIFTED).expect("settles");
    assert_eq!(at(&d), steps, "37 m landed\n{}", d.dump());
}

/// **Refused text that a field still holds, and then Ctrl+Z**: where the
/// undo takes the field's own node away, something says the text went.
#[test]
fn an_undo_that_takes_refused_text_says_so() {
    let mut d = plate("keys-refused-goes");
    into_the_distance(&mut d, "0.003 m");
    d.type_text("37 zz").expect("settles");
    d.key(Key::Enter, Modifiers::NONE).expect("settles");
    assert!(d.dump().contains("37 zz"), "a premise: {}", d.dump());
    d.key(Key::Z, CTRL).expect("settles");
    let gone = d.dump();
    assert!(
        gone.contains("37 zz") || gone.contains("discarded"),
        "{gone}"
    );
}

/// **The offer pressed twice**, as a double click: the second lands on
/// nothing that took its place.
#[test]
fn a_double_click_on_the_offer_seats_the_plate_once() {
    let mut d = plate("keys-seat");
    click(&mut d, "Zoom to fit");
    let top = d.in_viewport(0.5, 0.4).expect("drawn");
    d.click_at(top, PointerButton::Primary, Modifiers::NONE, 1)
        .expect("clicked");
    for press in [
        "Add",
        "New profile on a face…",
        "New profile on a face",
        "Add circle loop",
        "Extrude",
        "Combine",
        "Boolean tool…",
        "subtract",
    ] {
        click(&mut d, press);
    }
    let offer = d.find("Pick Extrude 1 too", 0).expect("the offer");
    d.move_to(offer);
    for _ in 0..2 {
        d.step(vec![button(offer, true)]);
        d.step(vec![button(offer, false)]);
    }
    d.settle().expect("settles");
    assert!(
        d.shows("body kept: Extrude 1; body removed: Extrude 2"),
        "{}",
        d.dump()
    );
}

/// **Typed and undone in one frame** is the field's alone, whether the
/// field was opened by a click or a double click.
#[test]
fn typed_and_undone_in_one_frame_is_the_fields() {
    for presses in [1, 2] {
        let mut d = plate("keys-typed-undone");
        let steps = at(&d);
        let pos = field(&d, "0.003 m");
        d.click_at(pos, PointerButton::Primary, Modifiers::NONE, presses)
            .expect("clicked");
        let opened = d.focused();
        assert!(opened.is_some(), "{}", d.dump());
        let mut events = vec![Event::Text("5".to_owned())];
        events.extend(tap(Key::Z, CTRL));
        d.step(events);
        d.settle().expect("settles");
        assert_eq!((d.focused(), at(&d)), (opened, steps), "{presses}");
        d.key(Key::Z, CTRL).expect("settles");
        assert_eq!(at(&d), steps - 1, "{presses}: {}", d.dump());
    }
}

/// **An undo while a value is dragged says why it does nothing**, for as
/// long as the drag goes on. Red where the next move takes the words
/// away.
#[test]
fn an_undo_during_a_drag_says_why_not() {
    const SAID: &str = "a drag is still open";
    let mut d = plate("keys-drag-said");
    let steps = at(&d);
    let from = field(&d, "0.003 m");
    d.move_to(from);
    d.step(vec![button(from, true)]);
    for i in 1..=5_u8 {
        d.step(vec![Event::PointerMoved(
            from + Vec2::new(8.0 * f32::from(i), 0.0),
        )]);
    }
    d.step(tap(Key::Z, CTRL).to_vec());
    for _ in 0..4 {
        d.step(Vec::new());
    }
    assert_eq!(at(&d), steps);
    assert!(d.dump().contains(SAID), "{}", d.dump());
    d.step(vec![Event::PointerMoved(from + Vec2::new(48.0, 0.0))]);
    for _ in 0..4 {
        d.step(Vec::new());
    }
    assert!(d.dump().contains(SAID), "{}", d.dump());
}

/// **A field gone back to starts its undo afresh**: the text it held
/// before it was left stays, and the undo is the document's.
#[test]
fn a_field_gone_back_to_keeps_its_text() {
    let (mut d, _path) = filed("keys-back-to");
    let steps = at(&d);
    d.key(Key::N, CTRL).expect("settles");
    d.type_text("bracket").expect("settles");
    d.key(Key::S, CTRL).expect("settles");
    d.key(Key::N, CTRL).expect("settles");
    assert_eq!(d.focused().as_deref(), Some("bracket"), "a premise");
    d.key(Key::Z, CTRL).expect("settles");
    assert!(d.shows("bracket"), "{}", d.dump());
    assert_eq!(at(&d), steps - 1);
}

/// **Two undos in one frame, in a field**, each take back one typing.
#[test]
fn two_undos_in_one_frame_take_back_two_typings() {
    let mut d = plate("keys-two-undos");
    let steps = at(&d);
    into_the_distance(&mut d, "0.003 m");
    let opened = d.focused();
    d.type_text("3").expect("settles");
    rest(&mut d);
    d.type_text("7 mm").expect("settles");
    rest(&mut d);
    d.step([tap(Key::Z, CTRL), tap(Key::Z, CTRL)].concat());
    d.settle().expect("settles");
    assert_eq!((d.focused(), at(&d)), (opened, steps), "{}", d.dump());
}

/// Undo's keys held down over a hand that is on the mouse: `count`
/// presses with a move of the pointer after each, then the release.
fn held_over_a_moving_mouse(count: u8) -> Vec<Event> {
    let mut events = Vec::new();
    for i in 0..count {
        events.push(event(Key::Z, CTRL, true));
        events.push(Event::PointerMoved(Pos2::new(300.0 + f32::from(i), 400.0)));
    }
    events.push(event(Key::Z, CTRL, false));
    events
}

/// **The repeats that pile up behind a slow frame are one, whatever else
/// arrived among them**: a hand on the mouse moves it. Red where only
/// repeats that touch each other count as piled up.
#[test]
fn the_repeats_of_a_slow_frame_are_one_over_a_moving_mouse() {
    let mut d = plate("keys-piled-moves");
    let steps = at(&d);
    assert!(steps >= 3, "the premise: {steps}");
    // The same presses with a still mouse, from the same place.
    let mut still = plate("keys-piled-still");
    let mut presses = held_over_a_moving_mouse(9);
    presses.retain(|event| !matches!(event, Event::PointerMoved(_)));
    still.step(presses);
    rest(&mut still);
    assert_eq!(at(&still), steps - 2, "the premise: {}", still.dump());

    d.step(held_over_a_moving_mouse(9));
    rest(&mut d);
    assert_eq!(at(&d), steps - 2, "{}", d.dump());
}

/// **Every place a click can land, right after an Undo and one frame
/// after it**: the document steps back once, and nothing else changes it.
#[test]
fn a_click_behind_an_undo_changes_nothing_else() {
    let mut wrong = Vec::new();
    let d = plate("keys-every-place");
    let steps = at(&d);
    let places: Vec<(String, Pos2)> = d
        .screen()
        .iter()
        .filter_map(|landed| Some((landed.text.clone(), landed.visible()?.center())))
        .filter(|(_, at)| at.x > 920.0 && at.y > 340.0)
        .collect();
    drop(d);
    for (text, pos) in places {
        for together in [true, false] {
            let mut d = plate("keys-every-place");
            d.move_to(pos);
            let click = vec![button(pos, true), button(pos, false)];
            if together {
                d.step([tap(Key::Z, CTRL).to_vec(), click].concat());
            } else {
                d.step(tap(Key::Z, CTRL).to_vec());
                d.step(click);
            }
            d.settle().expect("settles");
            let nodes = d.session().committed_doc().ids().len();
            if at(&d) != steps - 1 || nodes != 1 {
                wrong.push(format!("{text}, one frame {together}: at {}", at(&d)));
            }
            if together && !d.dump().contains("click again") {
                wrong.push(format!("{text}: dropped without a word"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **One Undo and a click on the Redo it makes live, in one frame**: the
/// click lands, or is said to have been dropped. Red where it is handed on
/// before the window was drawn with the undo done, and egui drops it.
#[test]
fn a_click_on_the_redo_an_undo_made_live_lands() {
    let mut d = plate("keys-live-redo");
    let steps = at(&d);
    let redo = d.find("Redo", 0).expect("drawn");
    d.move_to(redo);
    // The same click once the undo has been drawn lands.
    d.step(tap(Key::Z, CTRL).to_vec());
    rest(&mut d);
    d.step(vec![button(redo, true), button(redo, false)]);
    rest(&mut d);
    assert_eq!(at(&d), steps, "the premise: {}", d.dump());
    d.step(
        [
            tap(Key::Z, CTRL).to_vec(),
            vec![button(redo, true), button(redo, false)],
        ]
        .concat(),
    );
    d.settle().expect("settles");
    let said = d.dump().contains("click again");
    assert!(at(&d) == steps || said, "at {}\n{}", at(&d), d.dump());
}

/// **A drag of a value with a save inside it**, after its press or among
/// its moves, is one step, and ends.
#[test]
fn a_drag_with_a_key_inside_it_is_one_step() {
    for split in 0..5 {
        let (mut d, _path) = filed("keys-drag-split");
        // Leaves the field, since a press in one being typed in selects.
        d.step(tap(Key::S, CTRL).to_vec());
        d.settle().expect("settles");
        let steps = at(&d);
        let from = field(&d, "0.003 m");
        d.move_to(from);
        let mut parts = vec![
            vec![button(from, true)],
            vec![Event::PointerMoved(from + Vec2::new(30.0, 0.0))],
            vec![Event::PointerMoved(from + Vec2::new(60.0, 0.0))],
            vec![button(from + Vec2::new(60.0, 0.0), false)],
        ];
        parts.insert(split, tap(Key::S, CTRL).to_vec());
        // A frame each: egui loses a whole drag in one, with no key in it.
        for part in parts {
            d.step(part);
        }
        d.settle().expect("settles");
        assert!(!d.dump().contains("Cancel drag"), "{split}: {}", d.dump());
        assert!(at(&d) == steps + 1, "{split}: {}", d.dump());
    }
}

/// **A burst of keys, typing and clicks, in one frame or a frame each**,
/// ends the same.
#[test]
fn one_frame_and_many_end_the_same() {
    let mut seed = 0x1234_5678_9ABC_DEF1_u64;
    let mut roll = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let mut wrong = Vec::new();
    for round in 0..12 {
        let mut did = Vec::new();
        let mut parts: Vec<Vec<Event>> = Vec::new();
        for _ in 0..7 {
            let (name, events) = match roll(7) {
                0 => ("undo", tap(Key::Z, CTRL).to_vec()),
                1 => ("redo", tap(Key::Z, SHIFTED).to_vec()),
                2 => ("save", tap(Key::S, CTRL).to_vec()),
                3 => ("4", vec![Event::Text("4".to_owned())]),
                4 => ("enter", tap(Key::Enter, Modifiers::NONE).to_vec()),
                5 => ("back", tap(Key::Backspace, Modifiers::NONE).to_vec()),
                _ => ("left", tap(Key::ArrowLeft, Modifiers::NONE).to_vec()),
            };
            did.push(name);
            parts.push(events);
        }
        let run = |together: bool| {
            let (mut d, path) = filed("keys-same-end");
            into_the_distance(&mut d, "0.003 m");
            if together {
                d.step(parts.concat());
                rest(&mut d);
            } else {
                for part in &parts {
                    d.step(part.clone());
                    for _ in 0..5 {
                        d.step(Vec::new());
                    }
                }
            }
            d.settle().expect("settles");
            let slot = |text: &str| text.lines().filter(|line| !line.contains("id")).count();
            (at(&d), d.focused(), slot(&read(&path)))
        };
        let (one, many) = (run(true), run(false));
        if one != many {
            wrong.push(format!("{round} {did:?}: together {one:?}, apart {many:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Text typed and not entered, and the click that both enters it and
/// takes its node away**: the text is refused, its node goes, and the line
/// says so. Red where the refusal is recorded only once the node is gone.
#[test]
fn text_refused_by_the_click_that_takes_its_node_is_said() {
    let mut silent = Vec::new();
    for button in ["Undo", "Delete"] {
        let mut d = plate("keys-refused-and-gone");
        into_the_distance(&mut d, "0.003 m");
        d.type_text("37 zz").expect("settles");
        click(&mut d, button);
        if !d.dump().contains("37 zz") {
            silent.push(button);
        }
        // Refused first and its node taken after, it is said.
        let mut d = plate("keys-refused-then-gone");
        into_the_distance(&mut d, "0.003 m");
        d.type_text("37 zz").expect("settles");
        d.key(Key::Enter, Modifiers::NONE).expect("settles");
        click(&mut d, button);
        if !d.dump().contains("37 zz") {
            silent.push("the premise");
        }
    }
    assert!(silent.is_empty(), "nothing said: {silent:?}");
}

/// **`Driver::settle` leaves nothing in the queue of keys**, so that what
/// a test reads after it is what the presses came to.
#[test]
fn settling_empties_the_queue_of_keys() {
    let mut d = plate("keys-settle");
    let steps = at(&d);
    let mut events: Vec<Event> = (0..6).flat_map(|_| tap(Key::Y, CTRL)).collect();
    events.extend(tap(Key::Z, CTRL));
    d.step(events);
    d.settle().expect("settles");
    assert_eq!(at(&d), steps - 1, "the undo is still waiting");
}

/// **A click on a button that Ctrl+N moved** says so, and presses nothing.
#[test]
fn a_click_on_a_button_a_key_moved_is_said() {
    let (mut d, _path) = filed("keys-moved-button");
    let undo = d.find("Undo", 0).expect("drawn");
    d.move_to(undo);
    d.step(
        [
            tap(Key::N, CTRL).to_vec(),
            vec![button(undo, true), button(undo, false)],
        ]
        .concat(),
    );
    d.settle().expect("settles");
    assert!(d.dump().contains("click again"), "{}", d.dump());
}
