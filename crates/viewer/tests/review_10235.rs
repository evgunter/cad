//! **Reviewer (10235)**: a count's refused text against the field it was
//! typed at, and what a save and a placement's buttons say.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

#[cfg(all(feature = "app", feature = "test-support"))]
mod driven {
    use crate::common;
    use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
    use pncad::document::{Doc, ProfileProgram, RecipeNodeId, TargetAxis};
    use viewer::app::drive::Driver;

    const CTRL: Modifiers = Modifiers::COMMAND;
    const WHOLE: &str = "a count is a whole number";

    fn on(label: &str, doc: Option<Doc<ProfileProgram>>) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start_on(prefs, pncad::tolerance::witness(), doc).expect("starts");
        d.resize(Vec2::new(1600.0, 1200.0));
        d.settle().expect("settles");
        d
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label}: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn presses(d: &mut Driver, labels: &[&str]) {
        for label in labels {
            click(d, label);
        }
    }

    fn said(d: &Driver) -> String {
        d.dump().replace('⏎', " ")
    }

    fn beside(d: &Driver, label: &str, nth: usize) -> Pos2 {
        let label =
            (d.find(label, nth)).unwrap_or_else(|why| panic!("{label}: {why}\n{}", d.dump()));
        d.screen()
            .iter()
            .filter_map(|landed| landed.visible())
            .map(|rect| rect.center())
            .filter(|at| (at.y - label.y).abs() < 6.0 && at.x > label.x + 5.0)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("its field")
    }

    fn text_at(d: &Driver, at: Pos2) -> String {
        (d.screen().iter())
            .find(|run| run.visible().is_some_and(|rect| rect.contains(at)))
            .map(|run| run.text.trim().to_owned())
            .unwrap_or_default()
    }

    fn typed(d: &mut Driver, at: Pos2, text: &str) {
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.key(Key::A, CTRL).expect("selects");
        d.type_text(text).expect("typed");
    }

    fn enter(d: &mut Driver, at: Pos2, text: &str) {
        typed(d, at, text);
        d.key(Key::Enter, Modifiers::NONE).expect("entered");
        d.settle().expect("settles");
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    /// Two blocks and a row of twelve of each.
    fn rows() -> (Doc<ProfileProgram>, [RecipeNodeId; 2]) {
        let tol = pncad::tolerance::witness();
        let (doc, _, copies) = viewer::test_support::two_blocks_apart(tol);
        let mut doc = doc;
        let mut made = [RecipeNodeId::WORLD; 2];
        for (i, copy) in copies.into_iter().enumerate() {
            let axis = (TargetAxis::Y, 0.03);
            let (with, row) = viewer::test_support::row_of_copies(&doc, copy, 12, axis, tol);
            (doc, made[i]) = (with, row);
        }
        (doc, made)
    }

    fn projecting(label: &str) -> (Driver, [RecipeNodeId; 2]) {
        let (doc, made) = rows();
        let mut d = on(label, Some(doc));
        d.select(made[0]).expect("selects");
        presses(&mut d, &["Combine", "Projection tool…"]);
        (d, made)
    }

    /// A split circle, and a plain circle after it.
    fn split_then_circle(label: &str) -> Driver {
        let mut d = on(label, None);
        presses(&mut d, &["Add", "New profile"]);
        for _ in 0..2 {
            click(&mut d, "Add circle loop");
            d.click("circle", 0).expect("verb");
            d.settle().expect("settles");
            click(&mut d, "split circle");
        }
        d
    }

    /// The number right of the `nth` ` = ` on `label`'s line.
    fn count_at(d: &Driver, label: &str) -> Pos2 {
        let sign = beside(d, label, 0);
        let y = sign.y;
        d.screen()
            .iter()
            .filter_map(|run| {
                run.visible()
                    .map(|rect| (run.text.trim().to_owned(), rect.center()))
            })
            .filter(|(text, at)| {
                (at.y - y).abs() < 6.0 && at.x > sign.x + 2.0 && !text.is_empty() && text != "="
            })
            .map(|(_, at)| at)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("a number")
    }

    /// Every face the picture shows on a coarse grid, once each.
    fn faces(d: &mut Driver) -> Vec<(RecipeNodeId, String, Pos2)> {
        let mut found: Vec<(RecipeNodeId, String, Pos2)> = Vec::new();
        for (x, y) in (1..24).flat_map(|x| (3..22).map(move |y| (x, y))) {
            let at = (d.in_viewport(x as f32 / 24.0, y as f32 / 24.0)).expect("the viewport");
            d.move_to(at);
            d.step(Vec::new());
            if let Some(viewer::session::Hovered::Face(face)) = d.session().hover() {
                let name = format!("{:?}", face.name.path);
                if !found.iter().any(|(n, f, _)| *n == face.node && *f == name) {
                    found.push((face.node, name, at));
                }
            }
        }
        found
    }

    /// `(document, copy)`: the left block's copy with two mates to the
    /// right's, both reading the world.
    fn two_mates(label: &str) -> (Driver, RecipeNodeId) {
        let tol = pncad::tolerance::witness();
        let (doc, _, copies) = viewer::test_support::two_blocks_apart(tol);
        let mut d = on(label, Some(doc));
        let on_copy = |d: &mut Driver, copy, cap: bool| {
            let shown = faces(d);
            (shown
                .iter()
                .find(|(n, f, _)| *n == copy && f.contains("Cap") == cap))
            .unwrap_or_else(|| panic!("a face: {shown:?}"))
            .2
        };
        let tops = copies.map(|copy| on_copy(&mut d, copy, true));
        click(&mut d, "the copy of left");
        presses(&mut d, &["Assemble", "Place…"]);
        for at in tops {
            pick(&mut d, at);
        }
        click(&mut d, "add a mate");
        for copy in copies {
            let at = on_copy(&mut d, copy, false);
            pick(&mut d, at);
        }
        (d, copies[0])
    }

    fn pick(d: &mut Driver, at: Pos2) {
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("c");
        d.settle().expect("s");
    }

    fn last_made(d: &Driver) -> RecipeNodeId {
        *d.session().committed_doc().ids().last().expect("a node")
    }

    /// **A count's reason goes with its field.** Red: `count_note` is
    /// drawn for every row and only a drawn `count_field` drops the text,
    /// so the reason stands under a circle, and Escape does not end it.
    #[test]
    fn a_counts_reason_goes_with_its_field_as_the_loop_goes() {
        let mut d = split_then_circle("rv-orphan-loop");
        let at = beside(&d, "n = ", 0);
        enter(&mut d, at, "2.5");
        assert!(said(&d).contains(WHOLE), "the premise: {}", d.dump());
        click(&mut d, "Remove loop");
        assert!(d.find("n = ", 0).is_err(), "the premise: {}", d.dump());
        d.key(Key::Escape, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
        assert!(!said(&d).contains(WHOLE), "{}", d.dump());
    }

    /// The same as the step's verb changes. Red.
    #[test]
    fn a_counts_reason_goes_with_its_field_as_the_verb_changes() {
        let mut d = split_then_circle("rv-orphan-verb");
        let at = beside(&d, "n = ", 0);
        enter(&mut d, at, "2.5");
        assert!(said(&d).contains(WHOLE), "the premise: {}", d.dump());
        presses(&mut d, &["split circle", "rectangle"]);
        assert!(d.find("n = ", 0).is_err(), "the premise: {}", d.dump());
        assert!(!said(&d).contains(WHOLE), "{}", d.dump());
    }

    /// **A form does not commit a count that its field does not show.**
    /// Red: the button stays live over the refused text, and makes the
    /// copy of member 1.
    #[test]
    fn a_form_commits_no_count_its_field_does_not_show() {
        let (mut d, _) = projecting("rv-commit");
        let steps = d.session().history().len();
        let at = count_at(&d, "instance");
        enter(&mut d, at, "2.5");
        assert!(d.shows("2.5") && said(&d).contains(WHOLE), "{}", d.dump());
        if d.click("Commit projection", 0).is_ok() {
            d.settle().expect("settles");
        }
        let made = d.session().history().len() - steps;
        assert!(
            made == 0 || said(&d).contains("2.5"),
            "{made} step made from a count not shown, with no word: {:?}",
            d.session().committed_doc().node(last_made(&d))
        );
    }

    /// **Refused text stands only over the count it was typed at**: the
    /// first of two split circles removed. Red: the second takes it.
    #[test]
    fn refused_text_does_not_move_to_the_next_loops_count() {
        let mut d = on("rv-twins", None);
        presses(&mut d, &["Add", "New profile", "Add circle loop"]);
        presses(
            &mut d,
            &["circle", "split circle", "Add circle loop", "circle"],
        );
        // The open menu's choice is the last painted of its name.
        let last = (0..9).rev().find(|n| d.find("split circle", *n).is_ok());
        d.click("split circle", last.expect("the menu's"))
            .expect("pressed");
        d.settle().expect("settles");
        assert!(d.find("n = ", 1).is_ok(), "the premise: {}", d.dump());
        let at = beside(&d, "n = ", 0);
        enter(&mut d, at, "2.5");
        click(&mut d, "Remove loop");
        let at = beside(&d, "n = ", 0);
        assert_eq!(text_at(&d, at), "4", "{}", d.dump());
    }

    /// The same for a form's count as another pattern is picked. Red.
    #[test]
    fn refused_text_does_not_move_to_another_picks_count() {
        let (mut d, _) = projecting("rv-other-pick");
        let at = count_at(&d, "instance");
        enter(&mut d, at, "2.5");
        click(&mut d, "the pattern of the copy of right");
        assert!(!d.shows("2.5"), "{}", d.dump());
    }

    /// **A member's refused text goes with its pick** as the picks change
    /// place: it stands at the row the pick is in now. Red where it stays
    /// at member 1, which is another pick.
    #[test]
    fn refused_text_does_not_move_to_another_members_count() {
        let mut d = on("rv-members", Some(rows().0));
        click(&mut d, "the pattern of the copy of left");
        presses(&mut d, &["Combine", "Boolean tool…"]);
        click(&mut d, "the pattern of the copy of right");
        let at = count_at(&d, "member 1: read member");
        enter(&mut d, at, "2.5");
        click(&mut d, "the pattern of the copy of left");
        let read = |row| text_at(&d, count_at(&d, row));
        assert_eq!(read("member 1: read member"), "0", "{}", d.dump());
        assert_eq!(read("member 2: read member"), "2.5", "{}", d.dump());
    }

    /// **A form's count takes what a document's count takes**: `1 + 1`
    /// writes 2 at a pattern's count. Red: "a count is a whole number".
    #[test]
    fn a_forms_count_takes_a_sum() {
        let (mut d, _) = projecting("rv-sum");
        let at = count_at(&d, "instance");
        enter(&mut d, at, "1 + 1");
        assert_eq!(text_at(&d, count_at(&d, "instance")), "2", "{}", d.dump());
    }

    /// A drag stops at each end, Escape in a drag and Escape over refused
    /// text put back the value held.
    #[test]
    fn a_forms_count_drags_within_its_ends_and_escape_restores() {
        let (mut d, _) = projecting("rv-ends");
        let read = |d: &Driver| text_at(d, count_at(d, "instance"));
        let at = count_at(&d, "instance");
        let to = at - Vec2::new(700.0, 0.0);
        d.drag(at, to, PointerButton::Primary, Modifiers::NONE, 20)
            .expect("dragged");
        assert_eq!(read(&d), "0", "the lower end");
        let at = count_at(&d, "instance");
        d.move_to(at);
        d.step(vec![button(at, true)]);
        for i in 1..10_u8 {
            let to = at + Vec2::new(10.0 * f32::from(i), 0.0);
            d.step(vec![Event::PointerMoved(to)]);
        }
        assert_ne!(read(&d), "0", "the premise: it moved");
        d.key(Key::Escape, Modifiers::NONE).expect("pressed");
        d.step(vec![button(at + Vec2::new(90.0, 0.0), false)]);
        d.settle().expect("settles");
        assert_eq!(read(&d), "0", "Escape in the drag");
        let at = count_at(&d, "instance");
        enter(&mut d, at, "2.5");
        d.key(Key::Escape, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
        assert_eq!(read(&d), "0", "Escape over the text");
        assert!(!said(&d).contains(WHOLE), "{}", d.dump());
    }

    /// A member's count, which has both ends, stops at each.
    #[test]
    fn a_members_count_drags_within_its_ends() {
        const ROW: &str = "member 1: read member";
        let mut d = on("rv-member-ends", Some(rows().0));
        click(&mut d, "the pattern of the copy of left");
        presses(&mut d, &["Combine", "Boolean tool…"]);
        for (by, end) in [(-700.0, "0"), (400.0, "11"), (-700.0, "0")] {
            let at = count_at(&d, ROW);
            let to = at + Vec2::new(by, 0.0);
            d.drag(at, to, PointerButton::Primary, Modifiers::NONE, 20)
                .expect("dragged");
            assert_eq!(text_at(&d, count_at(&d, ROW)), end, "{by}");
        }
    }

    /// **The reason comes and goes under a resting pointer** with the
    /// control below it in place, to a point.
    #[test]
    fn a_counts_reason_moves_nothing_under_a_resting_pointer() {
        let (mut d, _) = projecting("rv-rest");
        let at = count_at(&d, "instance");
        typed(&mut d, at, "2.5");
        let rest = d.find("Commit projection", 0).expect("shown");
        d.move_to(rest);
        for (key, stands) in [(Key::Enter, true), (Key::Escape, false)] {
            d.step(Vec::new());
            d.key(key, Modifiers::NONE).expect("pressed");
            d.step(Vec::new());
            assert_eq!(said(&d).contains(WHOLE), stands, "{key:?}");
            let now = d.find("Commit projection", 0).expect("shown");
            assert!((now - rest).length() < 1.0, "{key:?}: {rest:?} to {now:?}");
        }
    }

    /// **A save that a question interrupts says "saved" once answered**,
    /// and only by an answer that writes.
    #[test]
    fn a_questioned_save_says_saved_by_the_answer_that_writes() {
        for (choice, says) in [
            ("Overwrite plate.pncad", Some("saved plate.pncad")),
            (
                "Save as a new document, plate-new.pncad",
                Some("saved plate-new.pncad"),
            ),
            ("Dismiss", None),
        ] {
            let path = common::tempdir("rv-choice").join("plate.pncad");
            let mut d = on("rv-choice-1", None);
            presses(&mut d, &["Add", "New profile", "Add rectangle loop"]);
            d.save(&path).expect("saves");
            let mut other = on("rv-choice-2", None);
            other.open(&path).expect("opens");
            let profile = other.session().committed_doc().ids()[0];
            other.select(profile).expect("selects");
            presses(&mut other, &["Add circle loop", "Save"]);
            presses(&mut d, &["Add circle loop", "Save"]);
            assert!(!said(&d).contains("saved plate"), "{}", d.dump());
            click(&mut d, choice);
            match says {
                Some(says) => assert!(said(&d).contains(says), "{choice}: {}", d.dump()),
                None => assert!(!said(&d).contains("saved plate"), "{}", d.dump()),
            }
        }
    }

    /// **Several readers' button counts them, and takes them.**
    #[test]
    fn several_readers_button_counts_and_takes_them() {
        const BUTTON: &str = "remove the 2 that read the world";
        let (mut d, copy) = two_mates("rv-readers");
        click(&mut d, "a new space");
        assert!(d.find(BUTTON, 0).is_ok(), "{}", d.dump());
        click(&mut d, BUTTON);
        assert!(d.find(BUTTON, 0).is_err(), "{}", d.dump());
        assert!(d.find("mate 1", 0).is_err(), "{}", d.dump());
        assert!(d.session().committed_doc().node(copy).is_some());
    }

    /// **A placement's refused text waits for its node**: it stands again
    /// as the copy is selected again, and is said as the copy is deleted.
    #[test]
    fn a_placement_values_text_waits_for_its_copy_and_is_said_with_it() {
        let doc = viewer::test_support::two_blocks_apart(pncad::tolerance::witness()).0;
        let mut d = on("rv-waits", Some(doc));
        click(&mut d, "the copy of left");
        let at = beside(&d, "slide along x value", 0);
        enter(&mut d, at, "5 zz");
        click(&mut d, "the copy of right");
        assert!(!d.shows("5 zz"), "{}", d.dump());
        click(&mut d, "the copy of left");
        assert!(d.shows("5 zz"), "{}", d.dump());
        click(&mut d, "Delete and 1 dependent feature");
        assert_eq!(said(&d).matches("5 zz").count(), 1, "{}", d.dump());
    }
}
