//! Review tests of PR 10098: the keyboard at a value field under the
//! events a real window sends and under slow frames, and the re-pick
//! tool's read where the corpus has none.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![cfg(feature = "app")]

use crate::common;
use egui::{Event, Key, Modifiers, PointerButton, Vec2};
use viewer::app::drive::Driver;

fn click(d: &mut Driver, label: &str) {
    d.click(label, 0)
        .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
    d.settle().expect("settles");
}

fn press(d: &mut Driver, key: Key) {
    d.key(key, Modifiers::NONE).expect("pressed");
}

fn type_over(d: &mut Driver, text: &str) {
    d.type_text(text).expect("typed");
    press(d, Key::Enter);
}

fn down(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn tab_to(d: &mut Driver, label: &str) {
    for _ in 0..120 {
        if d.focused().as_deref() == Some(label) {
            return;
        }
        press(d, Key::Tab);
    }
    panic!("Tab reaches `{label}`: {}", d.dump());
}

fn plate(label: &str) -> Driver {
    let mut d = Driver::start(
        common::tempdir(label).join("prefs.toml"),
        pncad::tolerance::witness(),
    )
    .expect("the app starts");
    d.resize(Vec2::new(1400.0, 1000.0));
    d.settle().expect("settles");
    for at in ["Add", "New profile", "m", "mm", "Add rectangle loop"] {
        click(&mut d, at);
    }
    click(&mut d, "Extrude");
    type_over(&mut d, "30");
    click(&mut d, "Zoom to fit");
    d
}

fn frame_editor(label: &str) -> Driver {
    let mut d = plate(label);
    click(&mut d, "Add");
    click(&mut d, "New frame");
    for value in ["4 mm", "5 mm", "6 mm"] {
        click(&mut d, "0 mm");
        type_over(&mut d, value);
    }
    d
}

/// **An input method's empty preedit is nothing typed.** winit's Wayland
/// text input pushes `Preedit("")` at every `done` the compositor sends,
/// which it does as a field takes the keyboard, and egui passes it on.
#[test]
fn an_empty_preedit_is_nothing_typed() {
    let mut d = plate("rev-ime");
    tab_to(&mut d, "30 mm");
    d.step(vec![Event::Ime(egui::ImeEvent::Preedit {
        text: String::new(),
        active_range_chars: None,
    })]);
    press(&mut d, Key::Enter);
    assert_eq!(d.focused().as_deref(), Some("30 mm"));
}

/// **A modifier pressed and let go of is nothing typed.** egui 0.36 sends
/// `Key::ShiftLeft` and its kin as keys.
#[test]
fn a_modifier_alone_is_nothing_typed() {
    let mut d = plate("rev-shift");
    tab_to(&mut d, "30 mm");
    press(&mut d, Key::ShiftLeft);
    press(&mut d, Key::Enter);
    assert_eq!(d.focused().as_deref(), Some("30 mm"));
}

/// **Tab and Enter that arrive in one frame never open the field that
/// Tab left**: what is typed next would go into it.
#[test]
fn tab_and_enter_in_one_slow_frame_do_not_open_the_field_before() {
    let mut d = frame_editor("rev-slow");
    tab_to(&mut d, "4 mm");
    d.step(vec![down(Key::Tab), down(Key::Enter)]);
    d.settle().expect("settles");
    assert_ne!(
        d.focused().as_deref(),
        Some("4 mm"),
        "the field Tab left is open"
    );
}

/// **Enter opens the display δ too**: it is a text field that holds a value.
#[test]
fn enter_opens_the_display_delta_that_tab_reached() {
    let mut d = plate("rev-delta");
    click(&mut d, "View");
    tab_to(&mut d, "0.1");
    press(&mut d, Key::Enter);
    assert_eq!(d.focused().as_deref(), Some("0.1"));
}

/// **A field opened by Enter and left by Enter writes nothing.**
#[test]
fn enter_twice_writes_nothing() {
    let mut d = plate("rev-twice");
    let steps = d.session().history().len();
    tab_to(&mut d, "30 mm");
    for _ in 0..6 {
        press(&mut d, Key::Enter);
        press(&mut d, Key::Enter);
        press(&mut d, Key::Tab);
        d.key(Key::Tab, Modifiers::SHIFT).expect("back");
    }
    assert_eq!(d.session().history().len(), steps, "{}", d.dump());
}

/// **An Escape's text is not written by the Tab after it**, in the
/// frame right after it or later, in the placement editor and in
/// Properties.
#[test]
fn an_abandoned_text_is_not_written_by_tab() {
    for (which, at_once) in [(0, true), (0, false), (1, true), (1, false)] {
        let mut d = if which == 0 {
            plate("rev-esc-a")
        } else {
            frame_editor("rev-esc-b")
        };
        let was = if which == 0 { "30 mm" } else { "4 mm" };
        click(&mut d, was);
        d.type_text("99").expect("typed");
        d.step(vec![down(Key::Escape)]);
        if !at_once {
            d.settle().expect("settles");
        }
        let after_escape = d.shows(was);
        d.step(vec![down(Key::Tab)]);
        d.settle().expect("settles");
        assert_eq!(
            d.shows(was),
            after_escape || at_once,
            "{which} {at_once}: {}",
            d.dump()
        );
    }
}

/// **Tab after an Enter that changes the rows above goes on from the
/// same field**: the placement editor's first value typed, whatever that
/// adds above it; and one the editor refuses.
#[test]
fn tab_goes_on_after_the_pane_above_changed() {
    for typed in ["4 mm", "nonsense(", "2 * 3 mm"] {
        let mut d = plate("rev-grow");
        click(&mut d, "Add");
        click(&mut d, "New frame");
        // The y row, told apart by its line.
        let y = d.find("slide along y = ", 0).expect("its row");
        let field = egui::pos2(y.x + 57.0, y.y);
        d.click_at(field, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        type_over(&mut d, typed);
        press(&mut d, Key::Tab);
        type_over(&mut d, "7 mm");
        let at = d.find("7 mm", 0).map(|at| at.y);
        let now_z = d.find("slide along z = ", 0).expect("its row").y;
        assert!(at.is_ok_and(|at| (at - now_z).abs() < 3.0), "{typed}");
    }
}

/// The same in Properties, where the value makes the node fail and its
/// failure stands above the row.
#[test]
fn tab_goes_on_after_the_node_failed() {
    let mut d = plate("rev-fail");
    click(&mut d, "30 mm");
    let onward = {
        press(&mut d, Key::Tab);
        d.focused()
    };
    click(&mut d, "30 mm");
    let was = d.find("30 mm", 0).expect("the row").y;
    type_over(&mut d, "0");
    press(&mut d, Key::Tab);
    println!("row was at {was}; onward {onward:?} now {:?}", d.focused());
    assert_eq!(d.focused(), onward);
}

/// **A re-pick tool open across an undo of the read it opened on does
/// not call the old read what the slot reads.**
#[test]
fn an_undo_under_the_tool_moves_what_it_reads() {
    let mut d = plate("rev-undo");
    for at in ["Reshape", "Blend tool…", "Select all edges", "Commit blend"] {
        click(&mut d, at);
    }
    type_over(&mut d, "2");
    let reopen = |d: &mut Driver| {
        click(d, "Reads (Extrude 1)");
        click(d, "Re-pick tool…");
    };
    reopen(&mut d);
    // Let one go, and commit: eleven.
    let mut left = None;
    'seek: for i in 0..40 {
        for j in 0..40 {
            let at = d
                .in_viewport(i as f32 / 40.0, j as f32 / 40.0)
                .expect("a viewport");
            d.step(vec![Event::PointerMoved(at)]);
            d.step(vec![
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ]);
            d.step(vec![]);
            if d.shows("selection: 11 edges on Extrude 1") {
                left = Some(at);
                break 'seek;
            }
        }
    }
    assert!(left.is_some(), "an edge is let go of: {}", d.dump());
    d.settle().expect("settles");
    click(&mut d, "Commit re-pick");
    if d.dump().contains("Re-pick tool…") {
        click(&mut d, "Re-pick tool…");
    } else {
        reopen(&mut d);
    }
    assert!(d.shows("selection: 11 edges on Extrude 1"), "{}", d.dump());
    click(&mut d, "Undo");
    // The slot reads twelve again; the tool holds eleven, or twelve.
    let same = d.shows("this is what it reads already: change what is picked");
    let eleven = d.shows("selection: 11 edges on Extrude 1");
    assert!(!(same && eleven), "eleven held is not what the slot reads");
}

/// **What the tool opened on, changed and changed back, is no pick lost.**
#[test]
fn a_pick_let_go_of_and_taken_back_loses_nothing() {
    let mut d = plate("rev-back");
    for at in ["Reshape", "Blend tool…", "Select all edges", "Commit blend"] {
        click(&mut d, at);
    }
    type_over(&mut d, "2");
    click(&mut d, "Reads (Extrude 1)");
    click(&mut d, "Re-pick tool…");
    click(&mut d, "Select all edges");
    assert!(d.shows("this is what it reads already: change what is picked"));
    click(&mut d, "Cancel");
    assert!(!d.dump().contains("discarded"), "{}", d.dump());
}

/// **The number typed after them lands in no other field**: the same slow
/// frame, end to end.
#[test]
fn a_slow_tab_and_enter_write_no_other_row() {
    let mut d = frame_editor("rev-slow-write");
    tab_to(&mut d, "4 mm");
    d.step(vec![down(Key::Tab), down(Key::Enter)]);
    d.step(vec![Event::Text("77 mm".to_owned())]);
    d.step(vec![down(Key::Enter)]);
    d.settle().expect("settles");
    assert!(
        d.shows("4 mm"),
        "the first row was overwritten: {}",
        d.dump()
    );
}

/// Shift+Tab moves the keyboard a frame late: an Enter in that frame is for
/// the field it moves to.
#[test]
fn enter_in_the_frame_after_shift_tab_opens_the_right_field() {
    let mut d = frame_editor("rev-back-enter");
    tab_to(&mut d, "6 mm");
    d.step(vec![Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::SHIFT,
    }]);
    d.step(vec![down(Key::Enter)]);
    d.settle().expect("settles");
    assert_ne!(d.focused().as_deref(), Some("6 mm"));
}

/// Names and the search: Enter leaves them at once, writes nothing, and Tab
/// goes on.
#[test]
fn a_name_and_the_search() {
    let mut d = plate("rev-names");
    let steps = d.session().history().len();
    for label in ["Find a node", "Extrude 1"] {
        tab_to(&mut d, label);
        press(&mut d, Key::Tab);
        let next = d.focused();
        d.key(Key::Tab, Modifiers::SHIFT).expect("back");
        press(&mut d, Key::Enter);
        let left = d.focused();
        press(&mut d, Key::Tab);
        assert_eq!(left, None);
        assert_eq!(d.focused(), next);
    }
    assert_eq!(d.session().history().len(), steps);
}

fn vclick(d: &mut Driver, at: egui::Pos2) {
    d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
        .expect("clicked");
    d.settle().expect("settles");
}

fn line(d: &Driver, with: &str) -> String {
    d.dump()
        .lines()
        .find(|line| line.contains(with))
        .unwrap_or_default()
        .to_owned()
}

/// **A fillet's edge picked on a copy that stands in the world is held as the
/// tool opens, and a click on it there lets it go.**
#[test]
fn a_copys_edge_is_let_go_of_by_a_click() {
    let mut d = plate("rev-copy");
    click(
        &mut d,
        "Place Extrude 1 into the world and add to the product",
    );
    if d.shows("Close") {
        click(&mut d, "Close");
    }
    click(&mut d, "Zoom to fit");
    for at in ["Reshape", "Blend tool…"] {
        click(&mut d, at);
    }
    let mut edge = None;
    for i in 0..60 {
        let at = d.in_viewport(i as f32 / 60.0, 0.6).expect("a viewport");
        vclick(&mut d, at);
        if d.dump().contains("1 edge picked on") {
            edge = Some(at);
            break;
        }
    }
    let edge = edge.expect("an edge");
    click(&mut d, "Commit blend");
    type_over(&mut d, "2");
    let reads = d
        .dump()
        .lines()
        .find_map(|l| l.find("Reads (").map(|at| l[at..].to_owned()))
        .expect("reads");
    click(&mut d, &reads);
    click(&mut d, "Re-pick tool…");
    assert!(line(&d, "selection:").contains("1 edge"));
    vclick(&mut d, edge);
    assert!(d.dump().contains("none picked"), "{}", d.dump());
}

/// **A tool opened on edges the body no longer has says so, and holds the
/// rest**; opened over a failed body it is quiet.
#[test]
fn a_read_that_is_gone() {
    let mut d = plate("rev-gone");
    for at in ["Reshape", "Blend tool…", "Select all edges", "Commit blend"] {
        click(&mut d, at);
    }
    type_over(&mut d, "2");
    // The outline replaced by a circle: the edges of the rectangle go.
    click(&mut d, "Profile 1");
    click(&mut d, "Remove loop");
    click(&mut d, "Add circle loop");
    click(&mut d, "Fillet 1");
    click(&mut d, "Reads (Extrude 1)");
    click(&mut d, "Re-pick tool…");
    let said = "still holds 0";
    assert!(
        d.dump().contains(said) && d.shows("none picked"),
        "{}",
        d.dump()
    );
}

/// **No row of the panel moves in the frames after the press that opens the
/// tool**, as the picture that groups its edges lands.
#[test]
fn the_pane_is_still_after_the_tool_opens() {
    let mut d = plate("rev-still");
    for at in ["Reshape", "Blend tool…", "Select all edges", "Commit blend"] {
        click(&mut d, at);
    }
    type_over(&mut d, "2");
    click(&mut d, "Reads (Extrude 1)");
    let at = d.find("Re-pick tool…", 0).expect("the button");
    let b = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    d.move_to(at);
    d.step(vec![b(true), b(false)]);
    let pane = |d: &Driver| -> Vec<String> {
        (d.dump().lines())
            .filter(|line| {
                (line.split(',').next())
                    .and_then(|x| x.parse::<i32>().ok())
                    .is_some_and(|x| x > 922)
            })
            .map(|line| line.trim_end_matches(" [disabled]").to_owned())
            .collect()
    };
    d.step(Vec::new());
    let first = pane(&d);
    for _ in 0..40 {
        d.step(Vec::new());
        assert_eq!(pane(&d), first);
    }
}
