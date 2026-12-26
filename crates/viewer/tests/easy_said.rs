//! **What a refusal, a menu and the status line say, read off the
//! running app**: a refusal calls a value and a button what its row and
//! its label do, a count says why it takes no fraction, a drag keeps the
//! line, and a save says which file it wrote.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

#[cfg(all(feature = "app", feature = "test-support"))]
mod driven {
    use crate::common;
    use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
    use pncad::document::RecipeNodeId;
    use viewer::app::drive::Driver;

    const CTRL: Modifiers = Modifiers::COMMAND;
    const WHOLE: &str = "a count is a whole number. Escape puts back the value held";

    fn resized(mut d: Driver) -> Driver {
        d.resize(Vec2::new(1600.0, 1200.0));
        d.settle().expect("settles");
        d
    }

    fn empty(label: &str) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        resized(Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts"))
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn presses(d: &mut Driver, labels: &[&str]) {
        for label in labels {
            click(d, label);
        }
    }

    fn pick(d: &mut Driver, at: Pos2) {
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    fn said(d: &Driver) -> String {
        d.dump().replace('⏎', " ")
    }

    /// The first thing painted right of `label` on its line: its field.
    fn beside(d: &Driver, label: &str) -> Pos2 {
        let label = (d.find(label, 0)).unwrap_or_else(|why| panic!("{label}: {why}\n{}", d.dump()));
        d.screen()
            .iter()
            .filter_map(|landed| landed.visible())
            .map(|rect| rect.center())
            .filter(|at| (at.y - label.y).abs() < 6.0 && at.x > label.x + 5.0)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("its field")
    }

    /// What is painted at `at`.
    fn text_at(d: &Driver, at: Pos2) -> Option<String> {
        let mut runs = d.screen().iter();
        let run = runs.find(|run| run.visible().is_some_and(|rect| rect.contains(at)));
        run.map(|run| run.text.trim().to_owned())
    }

    /// `text` typed over what the field at `at` holds, and entered.
    fn enter(d: &mut Driver, at: Pos2, text: &str) {
        pick(d, at);
        d.key(Key::A, CTRL).expect("selects");
        d.type_text(text).expect("typed");
        d.key(Key::Enter, Modifiers::NONE).expect("entered");
        d.settle().expect("settles");
    }

    fn at(d: &Driver) -> usize {
        d.session().history().path().len() - 1
    }

    /// **A failure calls a value what its row calls it**: a loft's height
    /// by that name, and a placement's by the freedom it is of. Red where
    /// they read `section 2 slide` and `slide value`.
    #[test]
    fn a_failure_calls_a_value_what_its_row_does() {
        let mut d = empty("easy-loft");
        presses(
            &mut d,
            &[
                "Add",
                "New profile",
                "Add rectangle loop",
                "Add",
                "New profile",
                "Add rectangle loop",
                "Add",
                "Loft tool…",
                "Profile 1",
                "Commit loft",
            ],
        );
        let height = beside(&d, "height");
        enter(&mut d, height, "10 mm / 0");
        let dump = said(&d);
        assert!(dump.contains("at slot height failed"), "{dump}");
        assert!(!dump.contains("section 2 slide"), "{dump}");
    }

    /// A box, its distance's field, and a drag of it under way.
    fn dragging(label: &str) -> (Driver, Pos2) {
        let mut d = empty(label);
        presses(
            &mut d,
            &["Add", "New profile", "Add rectangle loop", "Extrude"],
        );
        d.key(Key::Escape, Modifiers::NONE)
            .expect("leaves the field");
        let from = beside(&d, "distance");
        d.move_to(from);
        d.step(vec![button(from, true)]);
        for i in 1..=5_u8 {
            moved(&mut d, from, 8.0 * f32::from(i));
        }
        (d, from)
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn moved(d: &mut Driver, from: Pos2, by: f32) {
        d.step(vec![Event::PointerMoved(from + Vec2::new(by, 0.0))]);
        for _ in 0..3 {
            d.step(Vec::new());
        }
    }

    /// **What is refused while a value is dragged stands through the
    /// drag's next moves**, and the release takes it away. Red where the
    /// next move does.
    #[test]
    fn a_drags_moves_leave_what_was_refused_during_it() {
        const SAID: &str = "a drag is still open";
        let (mut d, from) = dragging("easy-drag");
        let steps = at(&d);
        d.step(vec![Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: CTRL,
        }]);
        for by in [48.0, 56.0, 64.0] {
            moved(&mut d, from, by);
            assert!(said(&d).contains(SAID), "{by}: {}", d.dump());
        }
        assert_eq!(at(&d), steps, "nothing was undone");
        d.step(vec![button(from + Vec2::new(64.0, 0.0), false)]);
        d.settle().expect("settles");
        assert!(!said(&d).contains(SAID), "{}", d.dump());
        assert_eq!(at(&d), steps + 1, "and the drag landed");
    }

    /// **A form's count refuses a fraction as a document's does**: in the
    /// same words, the text left in its field, and the held number read by
    /// nothing. Red where `2.5` is taken as `2`.
    #[test]
    fn a_split_circles_count_keeps_a_fraction_and_says_why() {
        let mut d = empty("easy-split");
        presses(
            &mut d,
            &[
                "Add",
                "New profile",
                "Add circle loop",
                "circle",
                "split circle",
            ],
        );
        let field = |d: &Driver| beside(d, "n = ");
        let count = |d: &Driver| text_at(d, field(d));
        let held = count(&d);
        let steps = at(&d);
        let its = field(&d);
        enter(&mut d, its, "2.5");
        assert!(said(&d).contains(WHOLE), "{}", d.dump());
        assert_eq!(count(&d).as_deref(), Some("2.5"), "{}", d.dump());
        assert_eq!(at(&d), steps, "nothing is written: {}", d.dump());
        // Escape puts back the count held.
        d.key(Key::Escape, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
        assert_eq!(count(&d), held, "{}", d.dump());
        assert!(!said(&d).contains(WHOLE), "{}", d.dump());
        // A number past the field's ends is refused in words too.
        let its = field(&d);
        enter(&mut d, its, "5000");
        assert!(
            said(&d).contains("a count here is 2 to 1024. Escape puts back the value held"),
            "{}",
            d.dump()
        );
        assert_eq!(at(&d), steps, "nothing is written: {}", d.dump());
        let its = field(&d);
        enter(&mut d, its, "7.0");
        assert_eq!(count(&d).as_deref(), Some("7"), "{}", d.dump());
        assert_eq!(at(&d), steps + 1, "a whole number is: {}", d.dump());
        assert!(!said(&d).contains("a count"), "{}", d.dump());
    }

    /// **A form's count answers a text as a document's does**: with what
    /// is wrong with that text. Red where each reads "a count is a whole
    /// number".
    #[test]
    fn a_forms_count_says_what_is_wrong_with_the_text() {
        let mut d = empty("easy-count-words");
        presses(&mut d, &["Add", "New profile", "Add circle loop"]);
        presses(&mut d, &["circle", "split circle"]);
        for (text, says) in [
            ("5 mm", "this is a count"),
            ("abc", "abc"),
            ("1e30", "does not fit"),
        ] {
            let its = beside(&d, "n = ");
            enter(&mut d, its, text);
            let dump = said(&d);
            assert!(d.shows(text), "{text} stands: {dump}");
            assert!(!dump.contains(WHOLE), "{text}: {dump}");
            assert!(dump.contains(says), "{text}: {dump}");
        }
    }

    /// **A count's refused text is said as its field goes**: with its
    /// loop, and with its form. Red where it goes without a word.
    #[test]
    fn a_counts_text_is_said_as_its_field_goes() {
        const GONE: &str = "“2.5”, typed in a field, was discarded";
        let mut d = empty("easy-count-gone");
        presses(&mut d, &["Add", "New profile", "Add circle loop"]);
        presses(&mut d, &["circle", "split circle"]);
        let its = beside(&d, "n = ");
        enter(&mut d, its, "2.5");
        assert!(!said(&d).contains(GONE), "it stands: {}", d.dump());
        click(&mut d, "split circle");
        click(&mut d, "rectangle");
        assert!(said(&d).contains(GONE), "{}", d.dump());
    }

    /// **The verb menu shows its first verb and its last at once**, and in
    /// a window too short for that it scrolls to its last. Red where the
    /// menu stops short of the window, or runs past it.
    #[test]
    fn the_verb_menu_is_whole_or_scrolls() {
        let mut d = empty("easy-verb-menu");
        presses(&mut d, &["Add", "New profile", "Add circle loop"]);
        let first = "head at angle";
        click(&mut d, "circle");
        assert!(d.find(first, 0).is_ok(), "{}", d.dump());
        assert!(d.find("rectangle", 0).is_ok(), "{}", d.dump());
        d.key(Key::Escape, Modifiers::NONE).expect("closes");

        d.resize(Vec2::new(1600.0, 370.0));
        d.settle().expect("settles");
        let row = d.find("Add circle loop", 0).expect("the row above");
        d.scroll(row, Vec2::new(0.0, -120.0)).expect("scrolls");
        d.settle().expect("settles");
        click(&mut d, "circle");
        let top = d
            .find(first, 0)
            .unwrap_or_else(|why| panic!("{why}\n{}", d.dump()));
        assert!(d.find("rectangle", 0).is_err(), "too short: {}", d.dump());
        d.scroll(top, Vec2::new(0.0, -2000.0)).expect("scrolls");
        d.settle().expect("settles");
        assert!(d.find("rectangle", 0).is_ok(), "{}", d.dump());
    }

    /// **A drag of a value that an expression drives keeps the reason**
    /// that its press was refused for, through its moves and its release.
    /// Red where a move says "no drag is in progress".
    #[test]
    fn a_refused_presss_reason_stands_through_the_drag() {
        const DRIVEN: &str = "driven by an expression";
        let mut d = empty("easy-driven");
        presses(
            &mut d,
            &["Add", "New profile", "Add rectangle loop", "Extrude"],
        );
        let distance = beside(&d, "distance");
        enter(&mut d, distance, "wide * 2");
        click(&mut d, "Create variable");
        let from = d.find("0.006 m", 0).expect("what the expression gives");
        d.move_to(from);
        d.step(vec![button(from, true)]);
        for by in [12.0, 24.0, 36.0] {
            moved(&mut d, from, by);
            assert!(said(&d).contains(DRIVEN), "{by}: {}", d.dump());
        }
        d.step(vec![button(from + Vec2::new(36.0, 0.0), false)]);
        d.settle().expect("settles");
        assert!(said(&d).contains(DRIVEN), "{}", d.dump());
    }

    /// **Each choice of an arc's menus says what it is**: in words, or on
    /// its hover. Red where the menu reads `ccw` or a hover says nothing.
    #[test]
    fn an_arcs_menus_say_what_their_choices_are() {
        let mut d = empty("easy-arcs");
        presses(&mut d, &["Add", "New profile", "Add path loop"]);
        presses(&mut d, &["pick a verb", "start at", "Add step"]);
        presses(&mut d, &["line to", "arc"]);
        let dump = d.dump();
        let mode = ["bulge", "centre", "via"]
            .into_iter()
            .find(|mode| d.shows(mode))
            .unwrap_or_else(|| panic!("the arc's form: {dump}"));
        click(&mut d, mode);
        for (label, meaning) in [
            ("via", "a point it passes through"),
            ("bulge", "1 is a half circle bending left"),
            ("centre", "which way round it goes"),
        ] {
            let nth = usize::from(label == mode);
            d.hover(label, nth).expect("the choice");
            d.settle().expect("settles");
            assert!(said(&d).contains(meaning), "{label}: {}", d.dump());
        }
        d.click("centre", usize::from(mode == "centre"))
            .expect("chosen");
        d.settle().expect("settles");
        let winds = ["counterclockwise", "clockwise"]
            .into_iter()
            .find(|word| d.shows(word))
            .unwrap_or_else(|| panic!("which way round: {}", d.dump()));
        click(&mut d, winds);
        for word in ["counterclockwise", "clockwise"] {
            assert!(d.shows(word), "{word}: {}", d.dump());
        }
        d.key(Key::Escape, Modifiers::NONE).expect("closes it");
        // The menu keeps its width, so nothing after it moves. Red where
        // it is as wide as the word it shows.
        let after = d.find("point", 0).expect("the menu after it");
        click(&mut d, winds);
        let other = ["counterclockwise", "clockwise"]
            .into_iter()
            .find(|word| *word != winds)
            .expect("two of them");
        click(&mut d, other);
        assert!(d.shows(other) && !d.shows(winds), "{}", d.dump());
        let now = d.find("point", 0).expect("the menu after it");
        assert_eq!(now, after, "{}", d.dump());
        click(&mut d, "point");
        for (label, meaning) in [
            ("point", "given by its x and y"),
            ("Start (close)", "Ends where the loop starts"),
        ] {
            let nth = usize::from(label == "point");
            d.hover(label, nth).expect("the choice");
            d.settle().expect("settles");
            assert!(said(&d).contains(meaning), "{label}: {}", d.dump());
        }
    }

    /// **A save says the file it wrote**, by its keys as by the button,
    /// and until the next act. Red where a second save says nothing.
    #[test]
    fn a_save_says_the_file_it_wrote() {
        let mut d = empty("easy-save");
        presses(&mut d, &["Add", "New profile", "Add rectangle loop"]);
        let path = common::tempdir("easy-save-file").join("plate.pncad");
        d.save(&path).expect("settles");
        assert!(said(&d).contains("saved plate.pncad"), "{}", d.dump());
        click(&mut d, "Add circle loop");
        assert!(!said(&d).contains("saved plate.pncad"), "{}", d.dump());
        d.key(Key::S, CTRL).expect("pressed");
        d.settle().expect("settles");
        assert!(said(&d).contains("saved plate.pncad"), "{}", d.dump());
        click(&mut d, "Add circle loop");
        click(&mut d, "Save");
        assert!(said(&d).contains("saved plate.pncad"), "{}", d.dump());
    }

    /// **In a browser a save is a download, and is said as one.**
    #[test]
    fn a_browsers_save_says_it_was_handed_over() {
        let prefs = common::tempdir("easy-page").join("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
        let page = d.in_page();
        let mut d = resized(d);
        presses(&mut d, &["Add", "New profile", "Add rectangle loop"]);
        d.key(Key::S, CTRL).expect("pressed");
        d.settle().expect("settles");
        assert_eq!(page.downloads().len(), 1, "{}", d.dump());
        let dump = said(&d);
        assert!(
            dump.contains("handed untitled.pncad to the browser"),
            "{dump}"
        );
        assert!(!dump.contains("saved untitled"), "{dump}");
    }

    /// Two blocks side by side.
    fn blocks(label: &str) -> (Driver, [RecipeNodeId; 2]) {
        let tol = pncad::tolerance::witness();
        let (doc, _, copies) = viewer::test_support::two_blocks_apart(tol);
        let prefs = common::tempdir(label).join("prefs.toml");
        let d = Driver::start_on(prefs, tol, Some(doc)).expect("the app starts");
        (resized(d), copies)
    }

    /// Where the picture shows the top of `node`.
    fn top(d: &mut Driver, node: RecipeNodeId) -> Pos2 {
        for (x, y) in (1..20).flat_map(|x| (3..17).map(move |y| (x, y))) {
            let at = (d.in_viewport(x as f32 / 20.0, y as f32 / 20.0)).expect("the viewport");
            d.move_to(at);
            d.step(Vec::new());
            if let Some(viewer::session::Hovered::Face(face)) = d.session().hover()
                && face.node == node
                && format!("{:?}", face.name).contains("Cap(End, ")
            {
                return at;
            }
        }
        panic!("the premise: its top is seen: {}", d.dump())
    }

    /// **Text refused at a placement's value is said as the value's row
    /// goes**: by a mate added in the editor, and by an undo that brings
    /// one back. Red where either takes the text with no word.
    #[test]
    fn a_placement_values_text_is_said_as_its_row_goes() {
        const ROW: &str = "slide along z = ";
        const SAID: &str = "“5 zz”, typed in a field, was discarded";
        let (mut d, [left, right]) = blocks("easy-value-row");
        let (left_top, right_top) = (top(&mut d, left), top(&mut d, right));
        click(&mut d, "the copy of left");
        presses(&mut d, &["Assemble", "Place…"]);
        let field = beside(&d, ROW);
        enter(&mut d, field, "5 zz");
        assert!(d.shows("5 zz"), "the premise: {}", d.dump());
        pick(&mut d, left_top);
        pick(&mut d, right_top);
        assert!(
            d.find(ROW, 0).is_err(),
            "the premise: it goes: {}",
            d.dump()
        );
        assert!(said(&d).contains(SAID), "by the mate: {}", d.dump());
        click(&mut d, "remove");
        let field = beside(&d, ROW);
        enter(&mut d, field, "5 zz");
        assert!(d.shows("5 zz"), "the premise: {}", d.dump());
        click(&mut d, "Undo");
        assert!(
            d.find(ROW, 0).is_err(),
            "the premise: it goes: {}",
            d.dump()
        );
        assert!(said(&d).contains(SAID), "by the undo: {}", d.dump());
    }

    /// **A failed placement's value is called by its freedom.**
    #[test]
    fn a_placement_failure_names_the_freedom() {
        let (mut d, _) = blocks("easy-freedom");
        click(&mut d, "the copy of left");
        let field = beside(&d, "slide along x value");
        enter(&mut d, field, "5 mm / 0");
        let dump = said(&d);
        assert!(
            dump.contains("at slot slide along x value failed"),
            "{dump}"
        );
    }
}
