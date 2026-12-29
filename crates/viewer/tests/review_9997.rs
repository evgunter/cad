//! What a drag, a press that lands a typed number, a placed leg and a
//! worked-out wall do off the round numbers and the plain box that the
//! rest of the suite starts from.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use pncad::geom_core::{Point2, Tol};
use pncad::profile::{Step, Target, Verb};
use pncad::quantity::Notation;

/// **A leg picked at an open end leaves square to the last one**,
/// wherever the chain starts: off a start on no round number, the two
/// legs after a level one run along `y` and back along `x`.
#[test]
fn legs_off_an_odd_start_are_square() {
    let tol = Tol::witness();
    for (x, y, long) in [(0.01234, 0.00567, 0.05), (0.0125, 0.0025, 0.0101)] {
        let mut steps = vec![
            Step::Start(Point2::new(x, y)),
            Step::LineTo(Target::Point(Point2::new(x + long, y))),
        ];
        let mut last = [x + long, y];
        for along_y in [true, false] {
            let step = viewer::sketch::placed_step(
                (Verb::LineTo, None, viewer::sketch::ReadAs::Loops),
                None,
                (&steps, &[]),
                None,
                Notation::DEFAULT,
                tol,
            );
            let Step::LineTo(Target::Point(at)) = step else {
                panic!("a line_to to a point: {step:?}")
            };
            let across = if along_y {
                at.x - last[0]
            } else {
                at.y - last[1]
            };
            assert!(
                across.abs() < 1e-9,
                "from {last:?} the leg runs to {at:?}, {across} m off square"
            );
            last = [at.x, at.y];
            steps.push(step);
        }
    }
}

#[cfg(feature = "app")]
mod driven {
    use crate::common::{self, len};
    use pncad::document::{RecipeNodeId, SlotId};
    use pncad::geom_core::Tol;
    use viewer::app::drive::Driver;
    use viewer::session::{DocSession, Selection, SessionOp};

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn a_box(label: &str) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
        d.resize(egui::vec2(1600.0, 1400.0));
        d.settle().expect("settles");
        for press in ["Add", "New profile", "Add rectangle loop", "Extrude"] {
            click(&mut d, press);
        }
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("leaves");
        d
    }

    fn field_beside(d: &Driver, label: &str) -> egui::Pos2 {
        let label = d
            .find(label, 0)
            .unwrap_or_else(|e| panic!("{e} {}", d.dump()));
        d.screen()
            .iter()
            .filter_map(|landed| landed.visible())
            .map(|rect| rect.center())
            .filter(|at| (at.y - label.y).abs() < 6.0 && at.x > label.x + 5.0)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("its field")
    }

    fn selected(d: &Driver) -> RecipeNodeId {
        let Selection::Node(node) = *d.session().selection() else {
            panic!("{:?}", d.session().selection())
        };
        node
    }

    fn type_in(d: &mut Driver, label: &str, text: &str) {
        let at = field_beside(d, label);
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("in");
        let all = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        d.key(egui::Key::A, all).expect("all");
        d.type_text(text).expect("typed");
    }

    /// A drag through `path` (points from the press, whether Shift is held).
    fn drag(d: &mut Driver, label: &str, path: &[(f32, bool)]) {
        let from = field_beside(d, label);
        d.move_to(from);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        d.step(vec![button(from, true)]);
        let mut at = from;
        let mut shifted = false;
        for &(by, shift) in path {
            at = from + egui::vec2(by, 0.0);
            let mut events = Vec::new();
            if shift != shifted {
                shifted = shift;
                events.push(egui::Event::Key {
                    key: egui::Key::ShiftLeft,
                    physical_key: None,
                    pressed: shift,
                    repeat: false,
                    modifiers: if shift {
                        egui::Modifiers::SHIFT
                    } else {
                        egui::Modifiers::NONE
                    },
                });
            }
            events.push(egui::Event::PointerMoved(at));
            d.step(events);
        }
        d.step(vec![button(at, false)]);
        d.settle().expect("settles");
    }

    fn profile(label: &str) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
        d.resize(egui::vec2(1600.0, 1400.0));
        d.settle().expect("settles");
        for press in ["Add", "New profile", "Add rectangle loop"] {
            click(&mut d, press);
        }
        d
    }

    /// Type `text` in `field`, then press `button`: `held` lets go some
    /// frames after the press, as a hand does, and otherwise Enter lands
    /// the number first.
    fn typed_then_pressed(d: &mut Driver, field: &str, text: &str, button: &str, held: bool) {
        type_in(d, field, text);
        if !held {
            d.key(egui::Key::Enter, egui::Modifiers::NONE).expect("in");
            click(d, button);
            return;
        }
        let at = d.find(button, 0).expect("the button");
        d.rest_at(at);
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        d.step(vec![press(true)]);
        d.step(vec![]);
        d.step(vec![]);
        d.step(vec![press(false)]);
        d.settle().expect("settles");
    }

    /// **A loop added by the press that lands a number is put inside the
    /// outline that number makes**, as one added after Enter is.
    #[test]
    fn a_loop_added_by_the_landing_press_fits_the_new_outline() {
        for held in [false, true] {
            let mut d = profile("r9997-loop");
            typed_then_pressed(&mut d, "width = ", "1 mm", "Add circle loop", held);
            assert!(
                d.session().failed_rows().is_empty(),
                "held {held}: {}",
                d.dump()
            );
        }
    }

    /// **An extrude made by the press that lands a number is as deep as
    /// the new profile asks**: a quarter of 20 mm, not of the 10 mm it
    /// was, whether or not the profile's run is in by the press.
    #[test]
    fn an_extrude_made_by_the_landing_press_reads_the_new_profile() {
        let depth = |held| {
            let mut d = profile("r9997-extrude");
            typed_then_pressed(&mut d, "width = ", "20 mm", "Extrude", held);
            let made = selected(&d);
            viewer::props::slot_literal(d.session().doc(), made, SlotId::Distance).ok()
        };
        for held in [true, false] {
            assert_eq!(depth(held), Some(0.005), "held {held}");
        }
    }

    /// **A second press on a loop's remove takes no other loop**, where
    /// the draft was refused and so no loop has a committed step: the next
    /// loop moves up under the pointer, on the frame the press lands on.
    /// Red where such a loop is known by its place.
    #[test]
    fn a_second_press_on_remove_loop_takes_no_other_loop() {
        let mut d = profile("r9997-remove-twice");
        for _ in 0..3 {
            click(&mut d, "Add path loop");
        }
        assert!(d.shows("loop 3"), "four loops: {}", d.dump());
        let at = d.find("Remove loop", 1).expect("loop 1's");
        d.rest_at(at);
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for _ in 0..2 {
            d.step(vec![press(true), press(false)]);
        }
        d.settle().expect("settles");
        let dump = d.dump();
        assert!(
            d.shows("loop 2") && !d.shows("loop 3"),
            "three are left: {dump}"
        );
    }

    fn distance_dragged(d: &mut Driver, value: &str, path: &[(f32, bool)]) -> (f64, f64, usize) {
        let node = selected(d);
        let read = |d: &Driver| {
            viewer::props::slot_literal(d.session().committed_doc(), node, SlotId::Distance)
                .expect("a literal")
        };
        type_in(d, "distance", value);
        d.key(egui::Key::Enter, egui::Modifiers::NONE).expect("in");
        let (start, steps) = (read(d), d.session().history().len());
        drag(d, "distance", path);
        (start, read(d), d.session().history().len() - steps)
    }

    /// **A drag is one undo step on a number a person would type**,
    /// through zero, with Shift half way, in either unit.
    #[test]
    fn a_drag_is_one_step_on_a_round_number() {
        let mut d = a_box("r9997-drags");
        let down: Vec<(f32, bool)> = (1..=200u8).map(|n| (-f32::from(n), false)).collect();
        let shift = [(50.0, false), (50.0, true), (100.0, true)];
        for (value, path, want) in [
            ("3 mm", &down[..], -0.0028),
            ("0.0004 mm", &down[..], -3.8e-7),
            ("3 mm", &shift[..], 0.006),
            ("0.5 in", &shift[..], 0.0254),
        ] {
            let (_, got, steps) = distance_dragged(&mut d, value, path);
            assert!((got - want).abs() < 1e-12, "{value}: {got}, not {want}");
            assert_eq!(steps, 1, "{value}: one undo step");
        }
    }

    /// **A drag back to where it began leaves the number it began on**,
    /// round or not, and nothing to undo.
    #[test]
    fn a_drag_out_and_back_leaves_the_number_it_began_on() {
        let mut d = a_box("r9997-back");
        let back = [(10.0, false), (40.0, false), (10.0, false), (0.0, false)];
        for value in ["12.7 mm", "12.34 mm", "0.33333 in"] {
            let (start, got, steps) = distance_dragged(&mut d, value, &back);
            assert_eq!(got, start, "{value}");
            assert_eq!(steps, 0, "{value}: nothing to undo");
        }
    }

    /// **A shell's wall builds where a millimetre would**: a block and a
    /// plate, each with a bore that leaves a web thinner than any edge is
    /// long. Red at a quarter of the shortest edge.
    #[test]
    fn a_shells_wall_builds_where_a_millimetre_does() {
        let tol = Tol::witness();
        let bored = |wide: f64, radius: f64| {
            vec![
                common::rectangle_at([0.0, 0.0], wide, wide).into(),
                common::circle_at([0.0, 0.0], radius).into(),
            ]
        };
        let mut failed = Vec::new();
        for (name, loops, depth) in [
            ("a 40 mm block, 30 mm bore", bored(0.04, 0.015), 0.02),
            ("an 80 mm plate, 70 mm bore", bored(0.08, 0.035), 0.02),
        ] {
            let doc = pncad::document::Doc::empty_derived("r9997-shell", tol);
            let mut session = DocSession::inline(doc, tol);
            let profile = common::session_insert(&mut session, SessionOp::AddProfile { loops });
            let body = common::session_insert(
                &mut session,
                SessionOp::AddExtrude {
                    profile,
                    distance: len(depth),
                },
            );
            session.pump();
            let dir = common::tempdir("r9997-shell");
            let file = dir.join("body.pncad");
            let saved = session.perform(SessionOp::Save(file.clone()));
            assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
            let millimetre = SessionOp::AddShell {
                target: body,
                thickness: len(0.001),
                open: Vec::new(),
            };
            common::session_insert(&mut session, millimetre);
            session.pump();
            assert!(session.failed_rows().is_empty(), "{name}: the premise");

            let mut d = Driver::start(dir.join("prefs.toml"), tol).expect("starts");
            d.open(&file).expect("opens");
            d.resize(egui::vec2(1600.0, 1200.0));
            d.settle().expect("settles");
            click(&mut d, "Reshape");
            click(&mut d, "Shell tool…");
            let rows = d.session().node_rows();
            let row = rows.iter().find(|row| row.id == body).expect("its row");
            let row = row.name.clone();
            click(&mut d, &row);
            click(&mut d, "Commit shell");
            if !d.session().failed_rows().is_empty() {
                let wall = SlotId::ShellThickness;
                let wall = viewer::props::slot_literal(d.session().doc(), selected(&d), wall);
                failed.push((name, wall.ok()));
            }
        }
        assert!(failed.is_empty(), "walls that do not build: {failed:?}");
    }
}
