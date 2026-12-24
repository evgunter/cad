//! **Review of PR 10080, pressed as a person presses it**: losing
//! buttons under a pointer, `Add step` and undo.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr)]

#[cfg(all(feature = "app", feature = "test-support"))]
mod driven {
    use crate::common;
    use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
    use viewer::app::drive::Driver;

    const ADD_CIRCLE: &str = "Add circle loop";
    const REMOVE: &str = "Remove loop";
    const WAITS: &str = "it came to stand under the pointer";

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

    fn idle(d: &mut Driver, frames: usize) {
        for _ in 0..frames {
            d.step(Vec::new());
        }
    }

    fn button(at: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    /// Press and release where the pointer is, with no move of it.
    fn tap(d: &mut Driver, at: Pos2) {
        d.step(vec![button(at, true)]);
        d.step(vec![button(at, false)]);
    }

    fn count(d: &Driver, label: &str) -> usize {
        d.screen()
            .iter()
            .filter(|landed| landed.text == label && landed.visible().is_some())
            .count()
    }

    fn typed(d: &mut Driver, text: &str) {
        d.type_text(text).expect("types");
        d.key(Key::Tab, Modifiers::NONE).expect("pressed");
    }

    /// A closed path of four steps with circles under it, its last but one's menu
    /// open, and where its `Move earlier` lies over loop 1's `Remove loop`.
    fn menu_over_a_losing_button(label: &str) -> (Driver, Pos2) {
        let adds = [
            "Add path loop",
            ADD_CIRCLE,
            ADD_CIRCLE,
            "pick a verb",
            "start at",
            "Add step",
            "Add step",
            "Add step",
        ];
        let mut d = profile(label, Vec2::new(1400.0, 1000.0), &adds);
        // Closed, so that nothing is said between its rows and loop 1.
        d.click("point", 2).expect("the last step's target");
        click(&mut d, "Start (close)");
        d.move_to(Pos2::ZERO);
        d.settle().expect("settles");
        d.click("\u{2630}", 2).expect("the step's handle");
        let place = |d: &Driver, text: &str, nth: usize| {
            (d.screen().iter())
                .filter(|landed| landed.text == text)
                .filter_map(viewer::app::drive::Landed::visible)
                .nth(nth)
                .unwrap_or_else(|| panic!("{text}\n{}", d.dump()))
        };
        let entries: Vec<_> = ([
            "Move earlier",
            "Remove step",
            "Move later",
            "Insert step after",
        ])
        .map(|text| place(&d, text, 0).expand(3.0))
        .to_vec();
        let losing = [place(&d, REMOVE, 1), place(&d, "Clear", 0)];
        let over = losing[0].intersect(entries[0]);
        assert!(
            over.is_positive(),
            "premise: {entries:?} {losing:?}\n{}",
            d.dump()
        );
        (d, over.center())
    }

    /// **The hand shakes by a point as the menu closes**: the button that
    /// was under the menu still waits, whichever frame the shake is in.
    #[test]
    fn a_menu_closing_over_a_losing_button_under_a_hand_that_shakes() {
        let mut dead = Vec::new();
        // Past the fifth, the hand moves a point in every frame.
        for shake_in in 0..6_usize {
            let (mut d, at) = menu_over_a_losing_button(&format!("review-shake-{shake_in}"));
            d.move_to(at);
            idle(&mut d, 3);
            tap(&mut d, at);
            idle(&mut d, shake_in);
            let now = at + Vec2::new(1.0, 0.0);
            if shake_in == 5 {
                for nth in 0..8 {
                    d.move_to(at + Vec2::new((nth % 2) as f32, 0.0));
                }
            }
            d.move_to(now);
            idle(&mut d, 20);
            assert!(!d.shows("Move earlier"), "the menu closed");
            let on = (d.screen().iter())
                .filter(|l| l.text == REMOVE)
                .filter_map(viewer::app::drive::Landed::visible)
                .any(|l| l.expand(3.0).contains(now));
            assert!(on, "premise: a losing button is there\n{}", d.dump());
            let told = d.dump().contains(WAITS);
            eprintln!("shake {shake_in}: told it waits {told}");
            let was = (count(&d, REMOVE), count(&d, "Clear"));
            let dump = d.dump();
            tap(&mut d, now);
            d.settle().expect("settles");
            let is = (count(&d, REMOVE), count(&d, "Clear"));
            eprintln!("shake {shake_in}: {was:?} -> {is:?}");
            if was != is {
                dead.push((shake_in, dump));
            }
        }
        assert!(
            dead.is_empty(),
            "a press took a loop, the hand moved a point in frame(s) {:?} after the release\n{}",
            dead.iter().map(|(at, _)| at).collect::<Vec<_>>(),
            dead[0].1
        );
    }

    /// **A hand that never rests**: it moves a point in every frame from
    /// before the menu's press until after the menu has closed.
    #[test]
    fn a_menu_closing_over_a_losing_button_under_a_hand_that_never_rests() {
        let (mut d, at) = menu_over_a_losing_button("review-restless");
        let place = |nth: usize| at + Vec2::new((nth % 2) as f32, 0.0);
        for nth in 0..12 {
            let mut events = vec![Event::PointerMoved(place(nth))];
            match nth {
                3 => events.push(button(place(nth), true)),
                4 => events.push(button(place(nth), false)),
                _ => {}
            }
            d.step(events);
        }
        idle(&mut d, 20);
        assert!(!d.shows("Move earlier"), "the menu closed");
        let was = count(&d, REMOVE);
        tap(&mut d, place(11));
        d.settle().expect("settles");
        assert_eq!(count(&d, REMOVE), was, "a loop went\n{}", d.dump());
    }

    /// The control: a hand that does not move.
    #[test]
    fn a_menu_closing_over_a_losing_button_under_a_still_hand() {
        let (mut d, at) = menu_over_a_losing_button("review-still");
        d.move_to(at);
        idle(&mut d, 3);
        tap(&mut d, at);
        idle(&mut d, 20);
        let was = count(&d, REMOVE);
        tap(&mut d, at);
        d.settle().expect("settles");
        assert_eq!(count(&d, REMOVE), was, "{}", d.dump());
    }

    /// **A person who presses `Remove loop` again and again is told why
    /// nothing happens**, without having to stop or to move.
    #[test]
    fn a_person_who_keeps_pressing_is_told_why() {
        let window = Vec2::new(1400.0, 1000.0);
        let adds = ["Add rectangle loop", ADD_CIRCLE, ADD_CIRCLE, ADD_CIRCLE];
        let mut d = profile("review-keeps", window, &adds);
        let at = d.find(REMOVE, 1).expect("loop 1's");
        d.move_to(at);
        idle(&mut d, 5);
        let mut told = Vec::new();
        for _ in 0..6 {
            tap(&mut d, at);
            // Half a second between two presses.
            for _ in 0..9 {
                d.step(Vec::new());
                told.push(d.dump().contains(WAITS));
            }
        }
        let first = told.iter().position(|said| *said);
        idle(&mut d, 60);
        eprintln!(
            "told first in frame {first:?} of {}; after 3 s still: {}",
            told.len(),
            d.dump().contains(WAITS)
        );
        assert_eq!(count(&d, REMOVE), 3, "one went");
        d.move_to(at + Vec2::new(2.0, 0.0));
        idle(&mut d, 30);
        eprintln!(
            "told once the pointer moves on it: {}",
            d.dump().contains(WAITS)
        );
        // The first press takes loop 1, which it was aimed at; the second is
        // the first on a button that waits.
        assert_eq!(first, Some(9), "told in the frame after the second press");
    }

    /// **`Remove loop` of a loop just added takes the press of a pointer
    /// that came to it before the loop landed.**
    #[test]
    fn a_loop_landing_does_not_take_its_remove_from_the_pointer_on_it() {
        let window = Vec2::new(1400.0, 1000.0);
        for wait in 0..4_usize {
            let mut d = profile("review-landing", window, &["Add rectangle loop"]);
            let add = d.find(ADD_CIRCLE, 0).expect("the button");
            d.move_to(add);
            idle(&mut d, 5);
            tap(&mut d, add);
            idle(&mut d, wait);
            let Ok(at) = d.find(REMOVE, 1) else {
                eprintln!("wait {wait}: not drawn yet");
                continue;
            };
            d.move_to(at);
            d.settle().expect("settles");
            idle(&mut d, 20);
            assert!(!d.dump().contains(WAITS), "wait {wait}: {}", d.dump());
            tap(&mut d, at);
            d.settle().expect("settles");
            assert_eq!(count(&d, REMOVE), 1, "wait {wait}: aimed\n{}", d.dump());
        }
    }

    /// **A finger's two slow taps remove two loops**: it left between.
    #[test]
    fn a_fingers_taps_are_each_aimed() {
        let window = Vec2::new(1400.0, 1000.0);
        let adds = ["Add rectangle loop", ADD_CIRCLE, ADD_CIRCLE, ADD_CIRCLE];
        let mut d = profile("review-finger", window, &adds);
        let at = d.find(REMOVE, 1).expect("loop 1's");
        d.step(vec![Event::PointerGone]);
        idle(&mut d, 5);
        for _ in 0..2 {
            d.step(vec![Event::PointerMoved(at), button(at, true)]);
            d.step(vec![button(at, false), Event::PointerGone]);
            d.settle().expect("settles");
            idle(&mut d, 20);
        }
        assert_eq!(count(&d, REMOVE), 2, "{}", d.dump());
    }

    /// **A pointer that left the window and came back to the same place
    /// presses the button.**
    #[test]
    fn a_pointer_back_in_the_window_is_aimed() {
        let window = Vec2::new(1400.0, 1000.0);
        let adds = ["Add rectangle loop", ADD_CIRCLE, ADD_CIRCLE, ADD_CIRCLE];
        let mut d = profile("review-gone", window, &adds);
        let at = d.find(REMOVE, 1).expect("loop 1's");
        d.move_to(at);
        idle(&mut d, 2);
        tap(&mut d, at);
        d.settle().expect("settles");
        d.step(vec![Event::PointerGone]);
        d.move_to(at);
        idle(&mut d, 20);
        tap(&mut d, at);
        d.settle().expect("settles");
        assert_eq!(count(&d, REMOVE), 2, "{}", d.dump());
    }

    /// **One undo takes back one `Add step`**, by its button and by its
    /// keys, and the steps before it keep their numbers.
    #[test]
    fn one_undo_takes_back_one_add_step() {
        for by_keys in [false, true] {
            let mut d = profile(
                &format!("review-undo-{by_keys}"),
                Vec2::new(1400.0, 1000.0),
                &["Add path loop", "pick a verb", "start at", "Add step"],
            );
            typed(&mut d, "13 mm");
            typed(&mut d, "0 mm");
            click(&mut d, "Add step");
            typed(&mut d, "13 mm");
            typed(&mut d, "7 mm");
            let steps = |d: &Driver| count(d, "line to");
            assert_eq!(steps(&d), 2);
            click(&mut d, "Add step");
            assert_eq!(steps(&d), 3);
            if by_keys {
                d.key(Key::Z, Modifiers::COMMAND).expect("pressed");
            } else {
                click(&mut d, "Undo");
            }
            assert_eq!(steps(&d), 2, "{by_keys}: {}", d.dump());
            assert!(d.shows("7 mm"), "{by_keys}: {}", d.dump());
        }
    }

    /// **A number typed and not yet left is kept by `Add step`.**
    #[test]
    fn add_step_keeps_the_number_being_typed() {
        for text in ["17 mm", "abc"] {
            let mut d = profile(
                "review-typing",
                Vec2::new(1400.0, 1000.0),
                &["Add path loop", "pick a verb", "start at", "Add step"],
            );
            typed(&mut d, "13 mm");
            d.type_text(text).expect("types");
            click(&mut d, "Add step");
            eprintln!("typed {text:?}\n{}", d.dump());
            if text != "abc" {
                assert_eq!(count(&d, "line to"), 2, "{}", d.dump());
                assert!(d.shows(text), "{}", d.dump());
            }
        }
    }
}
