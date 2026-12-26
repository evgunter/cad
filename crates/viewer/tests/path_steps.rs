//! **The profile editor's loops and steps, pressed as a person presses
//! them** (`crates/viewer/README.md`, "Working in it" and "Nothing moves
//! under the pointer"): an open chain's next step is one press, a button
//! that loses something waits when it came to stand under a resting
//! pointer, and the picture says which loop is which.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

#[cfg(all(feature = "app", feature = "test-support"))]
mod driven {
    use crate::common;
    use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
    use viewer::app::drive::Driver;

    const ADD_CIRCLE: &str = "Add circle loop";
    const WAITS: &str = "it came to stand under the pointer";

    /// A new profile with the loops that `adds` name, in a window.
    fn profile(label: &str, window: Vec2, adds: &[&str]) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(window);
        d.settle().expect("settles");
        for press in ["Add", "New profile"].iter().chain(adds) {
            click(&mut d, press);
        }
        // Off the pane, which gives back the room it holds while pointed at.
        d.move_to(Pos2::ZERO);
        d.settle().expect("settles");
        d
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
    }

    /// Press where the pointer rests, long after any press before it.
    fn press_again(d: &mut Driver, at: Pos2) {
        for _ in 0..20 {
            d.step(Vec::new());
        }
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("settles");
    }

    fn typed(d: &mut Driver, text: &str) {
        d.type_text(text).expect("types");
        d.key(Key::Tab, Modifiers::NONE).expect("pressed");
    }

    /// How many paintings of exactly `label` are on screen.
    fn count(d: &Driver, label: &str) -> usize {
        d.screen()
            .iter()
            .filter(|landed| landed.text == label && landed.visible().is_some())
            .count()
    }

    fn nodes(d: &Driver) -> usize {
        d.session().node_rows().len()
    }

    /// **Eight corners are eight presses and their numbers**, none of them
    /// in a menu once the chain has its start, and closing it is one more
    /// press where its last row ends on the start.
    ///
    /// Red where a new row asks for its verb, where its first number does
    /// not hold the keyboard, or where `Add step` moves from under the
    /// pointer that presses it.
    #[test]
    fn a_corner_is_one_press_and_two_numbers() {
        let mut d = profile(
            "steps-corner",
            Vec2::new(1400.0, 1000.0),
            &["Add path loop"],
        );
        click(&mut d, "pick a verb");
        click(&mut d, "start at");
        click(&mut d, "Add step");
        let at = d.find("Add step", 0).expect("still offered");
        let corners = [
            (20, 0),
            (20, 8),
            (15, 8),
            (15, 12),
            (8, 12),
            (8, 30),
            (0, 30),
            (0, 0),
        ];
        for (nth, (x, y)) in corners.into_iter().enumerate() {
            if nth > 0 {
                press_again(&mut d, at);
            }
            typed(&mut d, &format!("{x} mm"));
            typed(&mut d, &format!("{y} mm"));
        }
        assert_eq!(count(&d, "line to"), 8, "{}", d.dump());
        assert!(!d.shows("pick a verb"), "{}", d.dump());
        click(&mut d, "Close loop 0 at its start");
        assert!(d.shows("1 loop(s), drawn in the viewport"), "{}", d.dump());
        assert!(!d.shows("Add step"), "a closed loop takes no step");
        for number in ["x = ", "15 mm", "30 mm"] {
            assert!(d.shows(number), "{number}: {}", d.dump());
        }
    }

    /// **`Add step` repeats the last verb only where it can follow**, and
    /// is greyed under a row that has no verb yet.
    ///
    /// Red where `start at` is written twice, or where a press adds a
    /// second row with no verb.
    #[test]
    fn add_step_writes_a_verb_that_follows() {
        let mut d = profile("steps-verb", Vec2::new(1400.0, 1000.0), &["Add path loop"]);
        d.click("Add step", 0).expect_err("greyed");
        assert_eq!(count(&d, "pick a verb"), 1, "{}", d.dump());
        click(&mut d, "pick a verb");
        click(&mut d, "start at");
        click(&mut d, "Add step");
        assert_eq!(
            (count(&d, "start at"), count(&d, "line to")),
            (1, 1),
            "{}",
            d.dump()
        );
        // A heading cannot follow a heading: a line along it does.
        let mut d = profile("steps-ahead", Vec2::new(1400.0, 1000.0), &["Add path loop"]);
        for press in [
            "pick a verb",
            "start at",
            "Add step",
            "line to",
            "head at angle",
        ] {
            click(&mut d, press);
        }
        click(&mut d, "Add step");
        assert_eq!(
            (count(&d, "head at angle"), count(&d, "line to")),
            (1, 1),
            "{}",
            d.dump()
        );
    }

    /// **Four presses on one spot add four loops**, in the window that the
    /// app opens at.
    ///
    /// Red where a loop arrives above the buttons that add one.
    #[test]
    fn four_presses_add_four_loops() {
        let window = Vec2::new(1280.0, 800.0);
        let mut d = profile("steps-four", window, &["Add rectangle loop"]);
        let at = d.find(ADD_CIRCLE, 0).expect("the button");
        for _ in 0..4 {
            press_again(&mut d, at);
        }
        // The picture's labels, since the later loops are below the fold.
        assert!(
            d.shows("loop 4") && !d.shows("loop 5"),
            "five loops: {}",
            d.dump()
        );
        assert_eq!(d.find(ADD_CIRCLE, 0).expect("the button"), at);
    }

    /// **A `Delete` that came under a resting pointer deletes nothing
    /// until the pointer leaves it and comes back.** `Extrude` puts it
    /// there; the second press comes long after a double click's time, and
    /// a third as long after that.
    ///
    /// Red where a slow press reaches it, where it does not say that it
    /// waits, or where it goes on waiting for a pointer that came back.
    #[test]
    fn a_delete_under_a_resting_pointer_waits() {
        let window = Vec2::new(1280.0, 800.0);
        let mut d = profile("steps-delete", window, &["Add rectangle loop"]);
        let at = d.find("Extrude", 0).expect("the button");
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("settles");
        assert_eq!(nodes(&d), 2);
        let delete = (d.screen().iter())
            .find(|landed| landed.text == "Delete")
            .and_then(viewer::app::drive::Landed::visible)
            .expect("the extrude's Delete");
        assert!(
            delete.expand(3.0).contains(at),
            "premise: it stands where Extrude did, {delete:?} at {at:?}"
        );
        for _ in 0..2 {
            press_again(&mut d, at);
            assert_eq!(nodes(&d), 2, "{}", d.dump());
        }
        d.rest_at(at + Vec2::new(1.0, 0.0));
        assert!(d.dump().contains(WAITS), "{}", d.dump());
        d.move_to(at + Vec2::new(0.0, 200.0));
        d.rest_at(at);
        assert!(!d.dump().contains(WAITS), "{}", d.dump());
        press_again(&mut d, at);
        assert_eq!(nodes(&d), 1, "{}", d.dump());
    }

    /// **The keyboard's press reaches a button that waits for the
    /// pointer**: it goes to what has the focus.
    #[test]
    fn the_keyboard_presses_a_button_that_waits() {
        let window = Vec2::new(1280.0, 800.0);
        let mut d = profile("steps-keyboard", window, &["Add rectangle loop"]);
        click(&mut d, "Extrude");
        for _ in 0..80 {
            if d.focused().as_deref() == Some("Delete") {
                break;
            }
            d.key(Key::Tab, Modifiers::NONE).expect("pressed");
        }
        assert_eq!(d.focused().as_deref(), Some("Delete"), "{}", d.dump());
        d.key(Key::Enter, Modifiers::NONE).expect("pressed");
        assert_eq!(nodes(&d), 1, "{}", d.dump());
    }

    /// **A loop that moves up to the place of one removed is not removed
    /// by the next press there**.
    ///
    /// Red where the second `Remove loop` takes the pointer's press.
    #[test]
    fn the_next_loops_remove_waits_for_the_pointer() {
        let window = Vec2::new(1400.0, 1000.0);
        let adds = ["Add rectangle loop", ADD_CIRCLE, ADD_CIRCLE, ADD_CIRCLE];
        let mut d = profile("steps-remove", window, &adds);
        let at = d.find("Remove loop", 1).expect("loop 1's");
        for _ in 0..3 {
            press_again(&mut d, at);
        }
        assert_eq!(count(&d, "Remove loop"), 3, "one went: {}", d.dump());
        d.move_to(at + Vec2::new(300.0, 0.0));
        press_again(&mut d, at);
        assert_eq!(count(&d, "Remove loop"), 2, "aimed: {}", d.dump());
    }

    /// **The picture names each loop of several, once**: a loop of one
    /// step by its name alone, a path by its name before its first step's
    /// number, and no label stands on another. A profile of one loop says
    /// step numbers alone.
    ///
    /// Red where every loop is numbered from a bare 0, and where a name is
    /// painted under a label drawn after it.
    #[test]
    fn the_picture_says_which_loop_is_which() {
        let window = Vec2::new(1400.0, 1000.0);
        let mut d = profile("steps-names", window, &["Add rectangle loop"]);
        // On the picture, not in the pane.
        let pictured = |d: &Driver| -> Vec<String> {
            let edge = d.in_viewport(1.0, 0.0).expect("the viewport").x;
            let mut said: Vec<String> = (d.screen().iter())
                .filter(|landed| landed.visible().is_some_and(|at| at.right() < edge))
                .filter(|landed| {
                    landed.text.starts_with("loop ") || landed.text.parse::<usize>().is_ok()
                })
                .map(|landed| landed.text.clone())
                .collect();
            said.sort();
            said
        };
        assert_eq!(pictured(&d), ["0"]);
        for press in [
            ADD_CIRCLE,
            ADD_CIRCLE,
            ADD_CIRCLE,
            "Add path loop",
            "pick a verb",
            "start at",
            "Add step",
            "Add step",
        ] {
            click(&mut d, press);
        }
        let said = pictured(&d);
        for name in ["loop 0", "loop 1", "loop 2", "loop 3", "loop 4: 0"] {
            assert!(said.iter().any(|each| each == name), "{name}: {said:?}");
        }
        // Each can be read: no label stands on another.
        let edge = d.in_viewport(1.0, 0.0).expect("the viewport").x;
        let labels: Vec<_> = (d.screen().iter())
            .filter(|landed| said.contains(&landed.text))
            .filter_map(|landed| Some((landed.text.clone(), landed.visible()?)))
            .filter(|(_, at)| at.right() < edge)
            .collect();
        for (nth, (text, at)) in labels.iter().enumerate() {
            for (other, there) in &labels[..nth] {
                assert!(
                    !at.shrink(0.5).intersects(there.shrink(0.5)),
                    "{text} {at:?} covers {other} {there:?}"
                );
            }
        }
    }

    /// A press and its release where a frame draws the button between
    /// them, for a button that arrives while the press is held.
    #[test]
    fn a_press_held_as_the_button_arrives_is_not_its() {
        let window = Vec2::new(1280.0, 800.0);
        let mut d = profile("steps-held", window, &["Add rectangle loop"]);
        let at = d.find("Extrude", 0).expect("the button");
        let press = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        d.rest_at(at);
        d.step(vec![press(true), press(false)]);
        for _ in 0..20 {
            d.step(Vec::new());
        }
        d.step(vec![press(true)]);
        d.step(Vec::new());
        d.step(vec![press(false)]);
        d.settle().expect("settles");
        assert_eq!(nodes(&d), 2, "{}", d.dump());
    }

    /// **A changed verb keeps what was typed**: a circle's radius as its
    /// split circle's, and a side's end as the end of the arc that takes
    /// its place.
    ///
    /// Red where the new step is placed as if its row were empty.
    #[test]
    fn a_changed_verb_keeps_what_was_typed() {
        let window = Vec2::new(1400.0, 1000.0);
        let mut d = profile("steps-verb-circle", window, &[ADD_CIRCLE]);
        click(&mut d, "radius = ");
        typed(&mut d, "5 mm");
        click(&mut d, "circle");
        click(&mut d, "split circle");
        assert_eq!(
            (count(&d, "split circle"), count(&d, "5 mm")),
            (1, 1),
            "{}",
            d.dump()
        );

        let mut d = profile("steps-verb-line", window, &["Add path loop"]);
        for press in ["pick a verb", "start at", "Add step"] {
            click(&mut d, press);
        }
        typed(&mut d, "13 mm");
        typed(&mut d, "0 mm");
        click(&mut d, "Add step");
        typed(&mut d, "4 mm");
        typed(&mut d, "15 mm");
        d.click("line to", 1).expect("the second leg's verb");
        click(&mut d, "arc onto");
        assert_eq!(count(&d, "arc onto"), 1, "{}", d.dump());
        for number in ["4 mm", "15 mm"] {
            assert_eq!(count(&d, number), 1, "{number}: {}", d.dump());
        }

        // Its direction, written the other way and back, is the same one.
        let angles = |d: &Driver| -> Vec<String> {
            (d.screen().iter())
                .filter(|landed| landed.text.ends_with(" rad") && landed.text != "pi rad")
                .map(|landed| landed.text.clone())
                .collect()
        };
        let before = angles(&d);
        assert!(!before.is_empty(), "{}", d.dump());
        click(&mut d, "arriving at angle");
        click(&mut d, "arriving toward");
        assert!(angles(&d).is_empty(), "{}", d.dump());
        click(&mut d, "arriving toward");
        click(&mut d, "arriving at angle");
        assert_eq!(angles(&d), before, "{}", d.dump());
    }

    /// **A loop that is not closed names `Add step` only while it can be
    /// pressed**: not under a row that has no verb yet. What stands beside
    /// it says once how far the loop has got: no steps, then not closed.
    ///
    /// Red where the sentence names a greyed button.
    #[test]
    fn the_sentence_names_add_step_only_where_it_can_be_pressed() {
        let mut d = profile("steps-named", Vec2::new(1400.0, 1000.0), &["Add path loop"]);
        const NAMED: &str = "\"Add step\" writes the next one";
        let said = |d: &Driver, words: &str| d.dump().matches(words).count();
        assert_eq!(said(&d, "loop 0 has no steps yet"), 1, "{}", d.dump());
        assert!(!d.dump().contains(NAMED), "{}", d.dump());
        click(&mut d, "pick a verb");
        click(&mut d, "start at");
        assert_eq!(said(&d, "loop 0 is not closed yet"), 1, "{}", d.dump());
        assert!(d.dump().contains(NAMED), "{}", d.dump());
    }

    /// **`Add step` writes in the unit its profile is written in**, and not
    /// in the one the pane is set to.
    ///
    /// Red where the new row reads in metres beside rows in millimetres.
    #[test]
    fn add_step_writes_in_the_unit_of_the_rows_above() {
        let adds = ["Add path loop", "pick a verb", "start at", "Add step"];
        let mut d = profile("steps-unit", Vec2::new(1400.0, 1000.0), &adds);
        typed(&mut d, "12 mm");
        typed(&mut d, "3 mm");
        click(&mut d, "Add step");
        assert_eq!(count(&d, "line to"), 2, "{}", d.dump());
        let metres = (d.screen().iter())
            .filter(|landed| landed.text.ends_with(" m") && landed.text != "0 m")
            .filter(|landed| landed.visible().is_some_and(|at| at.left() > 900.0))
            .count();
        assert_eq!(metres, 0, "{}", d.dump());
    }

    /// **A row in two units says each beside its number**, with nothing
    /// hovered.
    ///
    /// Red where a field's unit is not in it, or is one word for the row.
    #[test]
    fn a_row_in_two_units_says_each_beside_its_number() {
        let mut d = profile("steps-two", Vec2::new(1400.0, 1000.0), &[ADD_CIRCLE]);
        click(&mut d, "0 m");
        typed(&mut d, "15 mm");
        let (x, y) = (d.find("15 mm", 0), d.find("0 m", 0));
        let (x, y) = (x.expect("the centre's x"), y.expect("its y"));
        assert!((x.y - y.y).abs() < 1.0, "one row: {}", d.dump());
        assert!(!d.dump().contains("mixed"), "{}", d.dump());
    }
}
