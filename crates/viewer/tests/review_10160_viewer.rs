//! **An outline held by the document as it is written**, driven as a
//! person draws and reworks one.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_review_10160_viewer_coverage_here,
    absent = "the review of an outline held as it is written, driven in the app",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use crate::common::pressed::cut_controls;
    use eframe::egui;
    use pncad::document::Node;
    use std::collections::BTreeSet;
    use viewer::app::drive::Driver;

    /// The half-section of a knob after its start at the origin, in mm.
    const CORNERS: [(u32, u32); 6] = [(20, 0), (20, 8), (16, 12), (16, 20), (10, 24), (0, 24)];

    fn click(d: &mut Driver, label: &str, nth: usize) {
        d.click(label, nth)
            .unwrap_or_else(|e| panic!("{label} #{nth}: {e}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn click_at(d: &mut Driver, at: egui::Pos2) {
        let held = egui::Modifiers::default();
        d.click_at(at, egui::PointerButton::Primary, held, 1)
            .expect("in the window");
        d.settle().expect("settles");
    }

    fn key(d: &mut Driver, key: egui::Key) {
        d.key(key, egui::Modifiers::default()).expect("pressed");
        d.settle().expect("settles");
    }

    /// `text` typed over what the focused field holds, not entered.
    fn type_over(d: &mut Driver, text: &str) {
        d.key(egui::Key::A, egui::Modifiers::COMMAND)
            .expect("a field has the keyboard");
        d.type_text(text).expect("typed");
    }

    /// The next corner of the outline, in mm.
    fn corner(d: &mut Driver, (x, y): (u32, u32)) {
        click(d, "Add step", 0);
        for (at, key) in [(x, egui::Key::Tab), (y, egui::Key::Enter)] {
            type_over(d, &format!("{at} mm"));
            d.key(key, egui::Modifiers::default()).expect("pressed");
        }
        d.settle().expect("settles");
    }

    fn started(label: &str, size: egui::Vec2) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
        d.resize(size);
        d.settle().expect("settles");
        d
    }

    /// A new profile with a path started at the origin and `corners`
    /// written after it, in a window of `size`, as the last corner left
    /// it: the pointer rests on "Add step".
    fn drawn(label: &str, corners: usize, size: egui::Vec2) -> Driver {
        let mut d = started(label, size);
        click(&mut d, "Add", 0);
        click(&mut d, "New profile", 0);
        click(&mut d, "Add path loop", 0);
        click(&mut d, "pick a verb", 0);
        click(&mut d, "start at", 0);
        for at in &CORNERS[..corners] {
            corner(&mut d, *at);
        }
        d
    }

    /// [`drawn`] in a window tall enough for every row, its profile
    /// selected from the graph.
    fn begun(label: &str, corners: usize) -> Driver {
        let mut d = drawn(label, corners, egui::vec2(1280.0, 2400.0));
        click(&mut d, "Profile 1", 0);
        d
    }

    /// A rectangle's profile and its extrude, the extrude selected.
    fn boxed(label: &str) -> Driver {
        let mut d = started(label, egui::vec2(1280.0, 1600.0));
        click(&mut d, "Add", 0);
        click(&mut d, "New profile", 0);
        click(&mut d, "Add rectangle loop", 0);
        click(&mut d, "Extrude", 0);
        d
    }

    fn steps_in_history(d: &Driver) -> usize {
        d.session().history().len()
    }

    /// The document's profiles, as written.
    fn written(d: &Driver) -> String {
        let doc = d.session().committed_doc();
        (doc.ids().into_iter())
            .filter_map(|id| match doc.node(id) {
                Some(Node::Profile(program)) => Some(format!("{program:?}")),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Where each painting of `text` is on screen.
    fn places(d: &Driver, text: &str) -> Vec<egui::Pos2> {
        (d.screen().iter())
            .filter(|run| run.text == text)
            .filter_map(|run| run.visible().map(|shown| shown.center()))
            .collect()
    }

    /// Row `row`'s handle, which opens its menu.
    fn handle(d: &Driver, row: usize) -> egui::Pos2 {
        d.find("☰", row).expect("a row")
    }

    /// Row `row`'s verb, which opens the verb menu.
    fn verb_of(d: &Driver, row: usize) -> egui::Pos2 {
        handle(d, row) + egui::vec2(60.0, 0.0)
    }

    /// The painting of `choice` that a click at `opens` brought, with the
    /// screen as the menu left it.
    fn brought(d: &mut Driver, opens: egui::Pos2, choice: &str) -> Option<egui::Pos2> {
        let before = places(d, choice);
        click_at(d, opens);
        (places(d, choice).into_iter()).find(|at| !before.iter().any(|was| was.distance(*at) < 2.0))
    }

    /// Click at `opens`, then the choice `choice` of what it opened.
    fn pick(d: &mut Driver, opens: egui::Pos2, choice: &str) {
        let at = brought(d, opens, choice)
            .unwrap_or_else(|| panic!("{choice} is not offered:\n{}", d.dump()));
        assert!(!d.disabled_at(at), "{choice} is greyed");
        click_at(d, at);
    }

    /// The rows with a handle on screen.
    fn rows(d: &Driver) -> usize {
        places(d, "☰").len()
    }

    /// The lines on screen that hold `word`.
    fn saying(d: &Driver, word: &str) -> Vec<String> {
        (d.dump().lines())
            .filter(|line| line.contains(word))
            .map(str::to_owned)
            .collect()
    }

    /// **Each act in the editor is one step of the history, and undoing it
    /// changes what the profile is written as**: a step added, a number
    /// typed, a verb chosen, a target changed, a step inserted, moved and
    /// removed, a loop of each kind added, a loop removed and cleared. A
    /// number typed as it stands, a row with no verb and the pane's own
    /// unit are no step.
    #[test]
    fn each_act_is_one_step_of_the_history_and_its_undo_shows() {
        type Act = (&'static str, usize, fn(&mut Driver));
        let acts: [Act; 16] = [
            ("a step added", 1, |d| click(d, "Add step", 0)),
            ("a number typed", 1, |d| {
                click(d, "8 mm", 0);
                type_over(d, "9 mm");
                key(d, egui::Key::Enter);
            }),
            ("the same number typed", 0, |d| {
                click(d, "9 mm", 0);
                type_over(d, "9 mm");
                key(d, egui::Key::Enter);
            }),
            ("a verb chosen", 1, |d| {
                let at = verb_of(d, 5);
                pick(d, at, "line of length");
            }),
            ("a target changed", 1, |d| {
                let at = *places(d, "point").last().expect("a target");
                pick(d, at, "Start, arriving tangent");
            }),
            ("a row with no verb", 0, |d| {
                let at = handle(d, 2);
                pick(d, at, "Insert step after");
            }),
            ("its verb", 1, |d| {
                let at = verb_of(d, 3);
                pick(d, at, "line to");
            }),
            ("a step moved later", 1, |d| {
                let at = handle(d, 2);
                pick(d, at, "Move later");
            }),
            ("a step moved earlier", 1, |d| {
                let at = handle(d, 3);
                pick(d, at, "Move earlier");
            }),
            ("a step removed", 1, |d| {
                let at = handle(d, 3);
                pick(d, at, "Remove step");
            }),
            ("a path loop", 1, |d| click(d, "Add path loop", 0)),
            ("a circle loop", 1, |d| click(d, "Add circle loop", 0)),
            ("a rectangle loop", 1, |d| click(d, "Add rectangle loop", 0)),
            ("a loop removed", 1, |d| {
                let last = places(d, "Remove loop").len() - 1;
                click(d, "Remove loop", last);
            }),
            ("a loop cleared", 1, |d| click(d, "Clear", 0)),
            ("the pane's unit", 0, |d| {
                click(d, "m", 0);
                click(d, "mm", 0);
            }),
        ];
        let mut d = begun("rv10160-acts", 4);
        for (name, makes, act) in acts {
            let (len, was) = (steps_in_history(&d), written(&d));
            act(&mut d);
            assert_eq!(steps_in_history(&d) - len, makes, "{name}: {}", d.dump());
            if makes == 0 {
                assert_eq!(written(&d), was, "{name} writes nothing");
                continue;
            }
            let now = written(&d);
            assert_ne!(now, was, "{name} changes the profile");
            click(&mut d, "Undo", 0);
            assert_eq!(written(&d), was, "{name}, undone");
            click(&mut d, "Redo", 0);
            assert_eq!(written(&d), now, "{name}, redone");
        }
    }

    /// **A row with no verb is the person's, and an undo of something else
    /// leaves it.** A row is inserted and left blank, a number is typed in
    /// another row, and Undo takes the number back.
    ///
    /// Red where the editor reloads without its blank rows.
    #[test]
    fn a_blank_row_outlives_the_undo_of_another_change() {
        let mut d = begun("rv10160-blank", 4);
        let at = handle(&d, 2);
        pick(&mut d, at, "Insert step after");
        assert_eq!(rows(&d), 6, "the blank row: {}", d.dump());
        click(&mut d, "20 mm", 0);
        type_over(&mut d, "21 mm");
        key(&mut d, egui::Key::Enter);
        assert_eq!(rows(&d), 6, "it stays beside a change that lands");
        click(&mut d, "Undo", 0);
        assert!(!d.shows("21 mm"), "the number is taken back");
        assert_eq!(rows(&d), 6, "and the blank row is not: {}", d.dump());
    }

    /// **What an outline being drawn still needs is on screen while it is
    /// drawn**, in a window as the app opens it and in a tall one: after
    /// each corner, with the pointer resting on "Add step" where the last
    /// press left it.
    ///
    /// Red where the sentence is said in the status alone, over the rows:
    /// each new row arrives above the pointer, the pane scrolls to keep
    /// "Add step" under it (`pane/hold.rs`), and the status leaves by the
    /// top.
    #[test]
    fn what_an_outline_still_needs_is_on_screen_while_it_is_drawn() {
        for height in [800.0, 1600.0] {
            let mut d = drawn("rv10160-in-view", 0, egui::vec2(1280.0, height));
            for (nth, at) in CORNERS[..4].iter().enumerate() {
                corner(&mut d, *at);
                let said = saying(&d, "is not closed");
                assert_eq!(
                    said.len(),
                    1,
                    "a window {height} tall, corner {nth}: {}",
                    d.dump()
                );
            }
        }
    }

    /// **Where what is said of the steps is out of view, the status line
    /// brings it there**: a refused step under rows that do not fit, and an
    /// open loop over another, each in a low window, with the profile
    /// selected from the graph.
    ///
    /// Red where the state stands with no way to its reason.
    #[test]
    fn the_status_line_leads_to_what_is_said_of_a_step_out_of_view() {
        let low = egui::vec2(1280.0, 560.0);
        let mut d = begun("rv10160-lead", CORNERS.len());
        let at = verb_of(&d, 5);
        pick(&mut d, at, "continue smoothly");
        let away = |d: &mut Driver| {
            d.resize(low);
            d.settle().expect("settles");
            click_at(d, egui::pos2(100.0, 500.0));
            click(d, "Profile 1", 0);
        };
        away(&mut d);
        let pane = |d: &Driver, words: &str| {
            let run = |run: &&viewer::app::drive::Landed| {
                run.text.contains(words) && run.clip.left() > 800.0 && run.visible().is_some()
            };
            d.screen().iter().filter(run).count()
        };
        let refused = "refused at step 6:";
        assert_eq!(pane(&d, refused), 0, "premise: {}", d.dump());
        click(&mut d, "at step 6 of loop 0", 0);
        assert_eq!(pane(&d, refused), 1, "{}", d.dump());

        click(&mut d, "Undo", 0);
        d.resize(egui::vec2(1280.0, 2400.0));
        d.settle().expect("settles");
        click(&mut d, "Add circle loop", 0);
        away(&mut d);
        assert_eq!(pane(&d, "loop 0 is not closed yet"), 0, "{}", d.dump());
        click(&mut d, "at the end of loop 0", 0);
        assert_eq!(pane(&d, "loop 0 is not closed yet"), 1, "{}", d.dump());
    }

    /// **Text that a field refused is not lost without a word** when
    /// another row of the same loop is removed.
    ///
    /// Red where a change to the rows lets go of the text.
    #[test]
    fn refused_text_is_not_lost_unsaid_when_another_row_goes() {
        let mut d = begun("rv10160-refused", 4);
        click(&mut d, "16 mm", 0);
        type_over(&mut d, "zz");
        key(&mut d, egui::Key::Enter);
        assert!(d.shows("zz"), "the refused text stands: {}", d.dump());
        let at = handle(&d, 1);
        pick(&mut d, at, "Remove step");
        assert!(
            d.shows("zz") || !saying(&d, "“zz”").is_empty(),
            "kept, or said to be let go of: {}",
            d.dump()
        );
    }

    /// **Refused text is its row's**: it stands there when a row above is
    /// inserted, moved or removed and when a number is typed in another,
    /// and is said when its own row goes.
    ///
    /// Red where it is held by the row's place, or let go of by any change.
    #[test]
    fn refused_text_goes_with_its_own_row_alone() {
        let mut d = begun("rv10160-own-row", 4);
        // The fourth row, whose y is the only 12 mm.
        click(&mut d, "12 mm", 0);
        type_over(&mut d, "zz");
        key(&mut d, egui::Key::Enter);
        let row_of = |d: &Driver| {
            let y = d.find("zz", 0).expect("the refused text").y;
            (places(d, "☰").iter().rposition(|at| at.y < y + 5.0)).expect("a row above")
        };
        assert_eq!(row_of(&d), 3, "{}", d.dump());
        let at = handle(&d, 3);
        pick(&mut d, at, "Move earlier");
        assert_eq!(row_of(&d), 2, "moved with its row: {}", d.dump());
        click(&mut d, "8 mm", 0);
        type_over(&mut d, "9 mm");
        key(&mut d, egui::Key::Enter);
        assert!(d.shows("9 mm"), "{}", d.dump());
        assert_eq!(row_of(&d), 2, "over another number: {}", d.dump());
        let at = handle(&d, 1);
        pick(&mut d, at, "Remove step");
        assert_eq!(row_of(&d), 1, "a row above gone: {}", d.dump());
        assert!(saying(&d, "discarded").is_empty(), "{}", d.dump());
        let at = handle(&d, 1);
        pick(&mut d, at, "Remove step");
        assert!(!d.shows("zz"), "{}", d.dump());
        assert_eq!(saying(&d, "“zz”, typed in a field, was discarded").len(), 1);
    }

    /// **Each field keeps the text it refused**, whatever another refuses:
    /// both stand, Escape in one puts back that one, and a number entered
    /// in the other releases the other.
    ///
    /// Red where a second refused text takes the place of the first.
    #[test]
    fn two_fields_each_keep_the_text_they_refused() {
        let mut d = begun("rv10160-two-texts", 4);
        for (was, text) in [("12 mm", "zz"), ("8 mm", "yy")] {
            click(&mut d, was, 0);
            type_over(&mut d, text);
            key(&mut d, egui::Key::Enter);
        }
        assert!(d.shows("zz") && d.shows("yy"), "{}", d.dump());
        click(&mut d, "yy", 0);
        key(&mut d, egui::Key::Escape);
        assert!(!d.shows("yy") && d.shows("8 mm"), "{}", d.dump());
        assert!(d.shows("zz"), "{}", d.dump());
        click(&mut d, "zz", 0);
        type_over(&mut d, "11 mm");
        key(&mut d, egui::Key::Enter);
        assert!(!d.shows("zz") && d.shows("11 mm"), "{}", d.dump());
    }

    /// What happened to text typed into the field showing `was`, when Undo
    /// is pressed: the steps the history gained before the undo, whether
    /// the field shows `was` again, and whether Redo is live.
    fn typed_then_undo(d: &mut Driver, was: &str) -> (usize, bool, bool) {
        let len = steps_in_history(d);
        click(d, was, 0);
        type_over(d, "7 mm");
        click(d, "Undo", 0);
        let redo = !d.dump().contains("Redo [disabled]");
        (steps_in_history(d) - len, d.shows(was), redo)
    }

    /// **A number typed into a profile's field and then Undo does what
    /// every other value field does**: the text lands, the undo takes it
    /// back, and Redo returns it. So nothing typed is lost.
    #[test]
    fn a_number_typed_then_undo_is_what_a_slot_field_does() {
        let mut extrude = boxed("rv10160-typed-slot");
        let slot = typed_then_undo(&mut extrude, "0.003 m");
        let mut profile = boxed("rv10160-typed-profile");
        click(&mut profile, "Profile 1", 0);
        let held = typed_then_undo(&mut profile, "0.01 m");
        assert_eq!(held, slot);
        assert_eq!(held, (1, true, true), "landed, undone, and Redo is live");
        click(&mut profile, "Redo", 0);
        assert!(profile.shows("7 mm"), "{}", profile.dump());
    }

    /// **Text typed and not entered, or refused, is named before the
    /// window closes**, for a profile's field as for a slot's.
    #[test]
    fn typed_text_is_named_before_the_window_closes() {
        for (text, enter) in [("7 mm", false), ("zz", true)] {
            let mut d = boxed("rv10160-close");
            click(&mut d, "Profile 1", 0);
            click(&mut d, "0.01 m", 0);
            type_over(&mut d, text);
            if enter {
                key(&mut d, egui::Key::Enter);
            }
            d.close_window().expect("asked");
            assert!(!d.closed(), "it asks first");
            let lost = format!("“{text}”, typed in a field and not in the document, is lost.");
            assert_eq!(saying(&d, &lost).len(), 1, "{}", d.dump());
        }
    }

    /// **Every choice of a row's verb and of a target either lands as one
    /// step that Undo takes back, or is greyed and says why on hover**: the
    /// middle row and the last row of an open chain, and the last target.
    #[test]
    fn every_choice_lands_or_says_why_it_is_greyed() {
        let mut d = begun("rv10160-choices", 4);
        let verbs: Vec<&str> = (pncad::profile::Verb::ALL.iter())
            .map(|verb| verb.phrase_at(Some(pncad::profile::TipState::DirectedPoint)))
            .collect();
        let targets = ["Start (close)", "Start, arriving tangent"];
        let last_target = |d: &Driver| *places(d, "point").last().expect("the last row's target");
        type Menu<'a> = (&'a [&'a str], &'a dyn Fn(&Driver) -> egui::Pos2);
        let menus: [Menu; 3] = [
            (&verbs, &|d| verb_of(d, 2)),
            (&verbs, &|d| verb_of(d, 4)),
            (&targets, &last_target),
        ];
        let mut live = 0;
        for (choices, opens) in menus {
            for choice in choices {
                if *choice == "line to" {
                    continue;
                }
                let (len, was) = (steps_in_history(&d), written(&d));
                let at = opens(&d);
                let at = brought(&mut d, at, choice)
                    .unwrap_or_else(|| panic!("{choice} is not offered:\n{}", d.dump()));
                if d.disabled_at(at) {
                    let menu = d.dump();
                    d.rest_at(at);
                    assert_ne!(d.dump(), menu, "{choice} is greyed and says nothing");
                    key(&mut d, egui::Key::Escape);
                    key(&mut d, egui::Key::Escape);
                    continue;
                }
                click_at(&mut d, at);
                assert_eq!(steps_in_history(&d) - len, 1, "{choice}: {}", d.dump());
                assert_ne!(written(&d), was, "{choice} is written");
                click(&mut d, "Undo", 0);
                assert_eq!(written(&d), was, "{choice}, undone");
                live += 1;
            }
        }
        assert!(live >= 20, "premise: most choices are live: {live}");
    }

    /// **No button of the editor is cut at 360, 480 and 760 points wide**
    /// over an outline that is unfinished, one with a refused step, and
    /// one with a row that has no verb.
    #[test]
    fn no_button_is_cut_over_an_outline_that_is_held() {
        type State = (&'static str, fn(&mut Driver));
        let states: [State; 3] = [
            ("unfinished", |_| {}),
            ("a refused step", |d| {
                let at = verb_of(d, 2);
                pick(d, at, "continue smoothly");
                assert!(d.shows("refused at step"), "premise: {}", d.dump());
            }),
            ("a row with no verb", |d| {
                let at = handle(d, 2);
                pick(d, at, "Insert step after");
            }),
        ];
        let mut bad = Vec::new();
        for width in [360.0, 480.0, 760.0] {
            for (name, state) in &states {
                let mut d = begun("rv10160-narrow", 4);
                d.resize(egui::vec2(width, 2400.0));
                d.settle().expect("settles");
                state(&mut d);
                let cut = cut_controls(&mut d, &mut BTreeSet::new());
                bad.extend(cut.into_iter().map(|cut| format!("{name} {width}: {cut}")));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// **A part's worth of other work over an unfinished outline leaves
    /// it as it was**: a second profile is added and becomes the
    /// selection, Undo takes it back and the first is selected again, its
    /// rows as they were and nothing said to be discarded.
    #[test]
    fn a_second_profile_over_an_unfinished_outline_leaves_it() {
        let mut d = begun("rv10160-second", 4);
        let was = written(&d);
        click(&mut d, "Add", 0);
        click(&mut d, "New profile", 0);
        assert!(d.shows("Profile 2"), "{}", d.dump());
        assert!(d.shows("no loops yet, so nothing is drawn"), "{}", d.dump());
        assert!(saying(&d, "discarded").is_empty(), "{}", d.dump());
        click(&mut d, "Undo", 0);
        assert_eq!(written(&d), was);
        assert_eq!(rows(&d), 5, "its editor is open again: {}", d.dump());
    }
}
