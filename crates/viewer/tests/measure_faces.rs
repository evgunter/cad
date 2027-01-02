//! **A measure of two faces is offered as it would be answered**: a pair
//! it refuses is greyed in its own words, and a gap over two
//! faces that look away from each other says which measure says how far
//! apart they are. **A count is typed whole**, and
//! **each choice of a tool says what it is for**.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_measure_faces_coverage_here,
    absent = "coverage of the assertion tool over two faces",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use eframe::egui;
    use pncad::document::{RecipeNodeId, SlotId};
    use viewer::app::drive::{DriveError, Driver};
    use viewer::session::Selection;

    const PARALLEL: &str = "needs two parallel faces, and these are not";
    const AWAY: &str = "This gap is negative because the two faces look away from each other. \
                        A distance says how far apart they are.";
    const WHOLE: &str = "a count is a whole number";

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn pick(d: &mut Driver, at: egui::Pos2) {
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// Whether `dump` says `words`, wherever its lines break.
    fn said(d: &Driver, words: &str) -> bool {
        d.dump().replace('⏎', " ").contains(words)
    }

    /// `label` hovered, and what the window then says.
    fn hovered(d: &mut Driver, label: &str) -> String {
        d.hover(label, 0).expect("the choice");
        d.settle().expect("settles");
        d.dump().replace('⏎', " ")
    }

    fn greyed(d: &mut Driver, label: &str) -> bool {
        matches!(d.click(label, 0), Err(DriveError::Disabled { .. }))
    }

    /// Two blocks side by side.
    fn blocks(label: &str) -> (Driver, [RecipeNodeId; 2]) {
        let tol = pncad::tolerance::witness();
        let (doc, _, copies) = viewer::test_support::two_blocks_apart(tol);
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        (d, copies)
    }

    /// The faces the picture shows of `node`, by name, and where, up to
    /// the first that makes them `enough`.
    fn faces(
        d: &mut Driver,
        node: RecipeNodeId,
        enough: impl Fn(&[(String, egui::Pos2)]) -> bool,
    ) -> Vec<(String, egui::Pos2)> {
        let mut found: Vec<(String, egui::Pos2)> = Vec::new();
        for (x, y) in (1..20).flat_map(|x| (3..17).map(move |y| (x, y))) {
            let at = d
                .in_viewport(x as f32 / 20.0, y as f32 / 20.0)
                .expect("the viewport");
            d.move_to(at);
            d.step(Vec::new());
            if let Some(viewer::session::Hovered::Face(face)) = d.session().hover()
                && face.node == node
            {
                let name = format!("{:?}", face.name);
                if found.iter().all(|(held, _)| *held != name) {
                    found.push((name, at));
                }
            }
            if enough(&found) {
                break;
            }
        }
        found
    }

    /// Where the picture shows the cap `end` of `node`.
    fn cap(d: &mut Driver, node: RecipeNodeId, end: &str) -> egui::Pos2 {
        let named = format!("Cap({end}, ");
        let is = |(name, _): &(String, egui::Pos2)| name.contains(&named);
        let faces = faces(d, node, |found| found.iter().any(is));
        let at = faces.iter().find(|face| is(face));
        at.unwrap_or_else(|| panic!("the premise: {named} is seen: {faces:?}"))
            .1
    }

    fn assertion_tool(d: &mut Driver) {
        click(d, "Require");
        click(d, "Assertion tool…");
    }

    /// **Two faces that are not parallel are offered no gap and no
    /// distance**: both are greyed with the measure's own reason, a
    /// choice made before the picks is not committed over it, and a
    /// clearance is.
    ///
    /// Red where either is live, where its hover does not say why, or
    /// where the commit writes a requirement that fails at once.
    #[test]
    fn faces_that_are_not_parallel_are_offered_no_gap_and_no_distance() {
        let (mut d, [left, _]) = blocks("measure-faces-tilted");
        let seen = faces(&mut d, left, |found| found.len() == 2);
        let [(_, one), (_, other), ..] = seen[..] else {
            panic!("the premise: two faces of a block are seen: {seen:?}")
        };
        assertion_tool(&mut d);
        click(&mut d, "gap");
        pick(&mut d, one);
        pick(&mut d, other);
        for measure in ["gap", "distance"] {
            assert!(greyed(&mut d, measure), "{measure} is live: {}", d.dump());
            let says = hovered(&mut d, measure);
            assert!(says.contains(PARALLEL), "{measure}: {says}");
        }
        assert!(greyed(&mut d, "Commit assertion"), "{}", d.dump());
        click(&mut d, "clearance");
        click(&mut d, "Commit assertion");
        assert!(!said(&d, PARALLEL), "{}", d.dump());
    }

    /// **Two parallel faces that look the same way are offered both
    /// measures**, and neither is noted.
    #[test]
    fn parallel_faces_of_two_blocks_are_offered_both_and_no_note() {
        let (mut d, [left, right]) = blocks("measure-faces-level");
        let tops = [cap(&mut d, left, "End"), cap(&mut d, right, "End")];
        assertion_tool(&mut d);
        for at in tops {
            pick(&mut d, at);
        }
        for measure in ["distance", "gap"] {
            let says = hovered(&mut d, measure);
            assert!(!says.contains(PARALLEL), "{measure}: {says}");
            click(&mut d, measure);
            assert!(!said(&d, AWAY), "{measure}: {}", d.dump());
        }
    }

    /// **A gap over a block's top and bottom points at a distance**: in the tool while
    /// it is chosen, and beside the negative reading in Properties. A
    /// distance over the same pair says nothing of it.
    ///
    /// Red where either place shows the negative gap alone.
    #[test]
    fn a_gap_through_a_block_points_at_a_distance() {
        for (measure, noted) in [("gap", true), ("distance", false)] {
            let (mut d, [left, _]) = blocks("measure-faces-away");
            let top = cap(&mut d, left, "End");
            assertion_tool(&mut d);
            pick(&mut d, top);
            let mid = d.in_viewport(0.5, 0.9).expect("the viewport");
            for _ in 0..4 {
                d.drag(
                    mid,
                    mid - egui::vec2(0.0, 300.0),
                    egui::PointerButton::Middle,
                    egui::Modifiers::NONE,
                    10,
                )
                .expect("orbits");
            }
            let bottom = cap(&mut d, left, "Start");
            pick(&mut d, bottom);
            click(&mut d, measure);
            assert_eq!(said(&d, AWAY), noted, "{measure}: {}", d.dump());
            click(&mut d, "Commit assertion");
            assert_eq!(said(&d, AWAY), noted, "{measure}: {}", d.dump());
            assert_eq!(
                said(&d, "measured -0.01 m"),
                noted,
                "{measure}: {}",
                d.dump()
            );
        }
    }

    /// The bound of the selected requirement.
    fn bound(d: &Driver) -> f64 {
        let Selection::Node(node) = *d.session().selection() else {
            panic!("a requirement is selected: {:?}", d.session().selection())
        };
        let row = viewer::props::slot_rows(d.session().committed_doc(), node)
            .into_iter()
            .find(|row| row.slot == SlotId::Bound)
            .expect("the bound is a row");
        row.value.expect("reads").one().expect("one value").as_f64()
    }

    fn entered(d: &mut Driver, text: &str) {
        d.type_text(text).expect("typed");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
    }

    /// **A fraction typed at a count is refused in words and stays in
    /// its field**; a whole number, however it is written, is a count.
    ///
    /// Red where `2.5` writes `2`, or goes from the field.
    #[test]
    fn a_fraction_typed_at_a_count_stays_and_says_a_count_is_whole() {
        let (mut d, _) = blocks("measure-faces-count");
        assertion_tool(&mut d);
        click(&mut d, "left");
        click(&mut d, "solids");
        click(&mut d, "Commit assertion");
        assert_eq!(bound(&d), 1.0, "the premise: {}", d.dump());
        // The commit leaves the bound's field with the keyboard.
        entered(&mut d, "2.5");
        assert_eq!(bound(&d), 1.0, "nothing is written: {}", d.dump());
        assert!(said(&d, "2.5"), "{}", d.dump());
        assert!(said(&d, WHOLE), "{}", d.dump());
        let at = d.find("2.5", 0).expect("the field");
        pick(&mut d, at);
        entered(&mut d, "2.0");
        assert_eq!(bound(&d), 2.0, "{}", d.dump());
        assert!(!said(&d, WHOLE), "{}", d.dump());
    }

    /// **A count variable's row refuses a fraction as a slot's field
    /// does**, and keeps it.
    ///
    /// Red where `2.5` writes `2`, or goes from the row.
    #[test]
    fn a_fraction_typed_at_a_count_variable_stays_in_its_row() {
        let (mut d, _) = blocks("measure-faces-count-variable");
        click(&mut d, "New variable…");
        d.type_text("n").expect("typed");
        d.settle().expect("settles");
        click(&mut d, "count");
        click(&mut d, "Create variable");
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("lets the field go");
        d.settle().expect("settles");
        let held = |d: &Driver| {
            let doc = d.session().committed_doc();
            let var = doc.var_named("n").expect("declared");
            format!("{:?}", doc.var(var).expect("held").def())
        };
        let typed = |d: &mut Driver, text: &str| {
            let at = d.find("n = ", 0).expect("n's row");
            pick(d, at);
            entered(d, text);
        };
        typed(&mut d, "4");
        let four = held(&d);
        assert!(four.contains('4'), "the premise: {four}");
        typed(&mut d, "2.5");
        assert_eq!(held(&d), four, "nothing is written: {}", d.dump());
        assert!(said(&d, "2.5"), "{}", d.dump());
        assert!(said(&d, WHOLE), "{}", d.dump());
        typed(&mut d, "3.0");
        assert_ne!(held(&d), four, "a whole number is taken: {}", d.dump());
        assert!(!said(&d, WHOLE), "{}", d.dump());
    }

    /// **Each choice of the boolean, the pattern, the blend, a mate and a
    /// trace says what a person would use it for**, on its hover.
    #[test]
    fn each_choice_of_a_tool_says_what_it_is_for() {
        let rows = [
            (
                "Combine",
                "Boolean tool…",
                vec![
                    ("union", "for adding material"),
                    ("intersect", "for trimming one shape"),
                    ("subtract", "for a hole, a slot or a pocket"),
                ],
            ),
            (
                "Combine",
                "Pattern tool…",
                vec![
                    ("linear", "for a line of holes or ribs"),
                    ("circular", "for the bolt holes of a flange"),
                    ("instances", "for repeated parts"),
                    ("fused", "for repeated features of one part"),
                ],
            ),
            (
                "Reshape",
                "Blend tool…",
                vec![
                    ("fillet", "an edge that is handled"),
                    ("chamfer", "for a lead-in"),
                ],
            ),
        ];
        for (menu, tool, choices) in rows {
            let (mut d, _) = blocks("measure-faces-choices");
            click(&mut d, menu);
            click(&mut d, tool);
            for (label, meaning) in choices {
                let says = hovered(&mut d, label);
                assert!(says.contains(meaning), "{tool} {label}: {says}");
            }
        }
        let says = |d: &mut Driver, rows: &[(&str, &str)]| {
            for (label, meaning) in rows {
                let says = hovered(d, label);
                assert!(says.contains(meaning), "{label}: {says}");
            }
        };

        let (mut d, _) = blocks("measure-faces-mate");
        click(&mut d, "the copy of left");
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        click(&mut d, "add a mate");
        // The new row's kinds and senses are above what the pane scrolled to.
        let at = d.find("add a mate", 0).expect("the button");
        d.scroll(at, egui::vec2(0.0, 400.0)).expect("scrolled");
        for (kind, rows) in [
            (
                "plane",
                [("opposed", "for parts that touch"), ("flush", "level")],
            ),
            (
                "axis",
                [("same", "the same way"), ("opposed", "opposite ways")],
            ),
            (
                "frame",
                [
                    ("same", "the same way up"),
                    ("turned over", "Turns the copy upside down"),
                ],
            ),
        ] {
            click(&mut d, kind);
            says(&mut d, &rows);
        }

        let (mut d, [left, _]) = blocks("measure-faces-trace");
        let seen = faces(&mut d, left, |found| found.len() == 2);
        let [(_, one), (_, other), ..] = seen[..] else {
            panic!("the premise: two faces of a block are seen: {seen:?}")
        };
        click(&mut d, "Add");
        click(&mut d, "New profile on a face…");
        pick(&mut d, one);
        // The latch of the face traced, under the face drawn on's.
        d.click("use the picked face", 1)
            .expect("the trace's latch");
        d.settle().expect("settles");
        pick(&mut d, other);
        says(
            &mut d,
            &[
                ("leaves", "comes out of the material"),
                ("enters", "goes into the material"),
                ("with", "material on the left"),
                ("against", "material on the right"),
            ],
        );
    }
}
