//! **The Properties pane edits one thing**: the open tool, or with none
//! open the selection. Driven through the window for every tool there is
//! ([`ToolKind::ALL`]).

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_one_editor_here,
    absent = "coverage of the pane's one edited thing",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::RecipeNodeId;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;
    use viewer::tools::ToolKind;

    fn empty(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        d
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn click_at(d: &mut Driver, at: egui::Pos2) {
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// The node the selection stands on: itself, or the body of a face or
    /// an edge.
    fn selected(d: &Driver) -> Option<RecipeNodeId> {
        d.session().selection().node(d.session().doc())
    }

    fn noun(d: &Driver) -> Option<&'static str> {
        let node = d.session().doc().node(selected(d)?)?;
        Some(pncad::document::node_kind_noun(node))
    }

    /// Where a click selects a face of `wanted`, by a scan of the picture;
    /// taken before a tool that reads the clicks is open.
    fn on_the_body(d: &mut Driver, wanted: RecipeNodeId) -> egui::Pos2 {
        for y in 1..30 {
            for x in 1..40 {
                let at = d
                    .in_viewport(x as f32 / 40.0, y as f32 / 30.0)
                    .expect("the viewport");
                click_at(d, at);
                if matches!(d.session().selection(), Selection::Face(_))
                    && selected(d) == Some(wanted)
                {
                    return at;
                }
            }
        }
        panic!("the premise: the body is on screen: {}", d.dump())
    }

    /// A rectangle extruded, the extrude selected.
    fn a_block(label: &str) -> Driver {
        let mut d = empty(label);
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        click(&mut d, "Extrude");
        assert_eq!(noun(&d), Some("Extrude"), "the premise: {}", d.dump());
        d
    }

    /// What a person opens to reach `kind`'s door.
    fn menu(kind: ToolKind) -> &'static str {
        match kind {
            ToolKind::ProfileOnFace | ToolKind::Loft => "Add",
            ToolKind::Boolean
            | ToolKind::Split
            | ToolKind::Pattern
            | ToolKind::Part
            | ToolKind::Mirror => "Combine",
            ToolKind::Blend | ToolKind::Shell => "Reshape",
            ToolKind::Place => "Assemble",
            ToolKind::Assertion => "Require",
            // Opened off the selected node's own reads.
            ToolKind::Repick => READS,
            // Opened on a selected profile, and not on this block.
            ToolKind::RevolveAxis => unreachable!("{kind:?} has no door here"),
        }
    }

    /// Open `kind` by the door a person opens it by.
    fn open(d: &mut Driver, kind: ToolKind) {
        // The fold stays as it was left.
        if !d.shows(&kind.button()) {
            click(d, menu(kind));
        }
        click(d, &kind.button());
        assert!(d.shows(way_out(kind)), "{kind:?} is open: {}", d.dump());
    }

    fn way_out(kind: ToolKind) -> &'static str {
        match kind {
            ToolKind::Place => "Close",
            _ => "Cancel",
        }
    }

    const READS: &str = "Reads (Profile 1)";

    /// What only the selected extrude's own rows paint.
    const ROWS: [&str; 5] = [
        "Delete",
        "Place Extrude 1 into the world and add to the product",
        "0.003 m",
        READS,
        "Display",
    ];

    /// **Ev's report**: a part placed and mated, its second side clicked
    /// on an elbow, and the elbow's bend radius under the mate's rows, a
    /// number one slip away from being typed over. Red where the pane
    /// draws the selected node under the open tool.
    #[test]
    fn mating_to_an_elbow_does_not_put_its_bend_radius_under_the_tool() {
        const BEND: &str = "tube major radius";
        let mut d = empty("one-editor-elbow");
        click(&mut d, "Add");
        click(&mut d, "New elbow tube");
        let elbow = selected(&d).expect("made selected");
        assert!(d.shows(BEND), "the premise: its rows: {}", d.dump());
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        click(&mut d, "Extrude");
        let block = selected(&d).expect("made selected");
        click(&mut d, "Zoom to fit");
        let on_elbow = on_the_body(&mut d, elbow);
        let on_block = on_the_body(&mut d, block);

        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        click_at(&mut d, on_block);
        let held = d.session().doc().clone();
        let mated = selected(&d);
        click_at(&mut d, on_elbow);
        let dump = d.dump();
        assert_eq!(selected(&d), mated, "the click answers the row: {dump}");
        assert!(d.shows("Close"), "the tool is still open: {dump}");
        assert!(!d.shows(BEND), "the elbow's rows are not: {dump}");
        assert!(!d.shows("Delete"), "nor its Delete: {dump}");

        click(&mut d, "Close");
        assert_eq!(selected(&d), mated, "closing keeps the selection");
        assert!(!d.shows(BEND), "which is not the elbow: {}", d.dump());
        click_at(&mut d, on_elbow);
        assert_eq!(selected(&d), Some(elbow), "with it closed, a click selects");
        assert!(d.shows(BEND), "whose rows return: {}", d.dump());
        assert_eq!(
            d.session().doc().node(elbow),
            held.node(elbow),
            "and nothing was written to it"
        );
    }

    /// **No tool draws the selected node's rows under its own**, and its
    /// way out puts them back. Where the distance was typed, typing
    /// writes nothing.
    #[test]
    fn every_open_tool_is_the_one_thing_the_pane_edits() {
        for kind in ToolKind::ALL {
            if kind == ToolKind::RevolveAxis {
                continue;
            }
            let mut d = a_block("one-editor-every-tool");
            let node = selected(&d).expect("selected");
            for row in ROWS {
                assert!(d.shows(row), "the premise: {row:?}: {}", d.dump());
            }
            open(&mut d, kind);
            assert_eq!(selected(&d), Some(node), "{kind:?} keeps the selection");
            let dump = d.dump();
            for row in ROWS {
                assert!(!d.shows(row), "{kind:?} open draws {row:?}: {dump}");
            }
            click(&mut d, way_out(kind));
            assert_eq!(selected(&d), Some(node), "{kind:?} closed keeps it");
            for row in ROWS {
                assert!(d.shows(row), "{kind:?} closed: {row:?}: {}", d.dump());
            }
        }
    }

    /// Two presses at `at` a tenth of a second apart, the pointer still:
    /// a person's double click, frames drawn between.
    fn double_click(d: &mut Driver, at: egui::Pos2) {
        d.move_to(at);
        for _ in 0..2 {
            for pressed in [true, false] {
                d.step(vec![egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }]);
            }
            for _ in 0..4 {
                d.step(Vec::new());
            }
        }
        d.settle().expect("settles");
    }

    /// **A double click on a tool's way out closes it and does nothing
    /// more**, at every height of the button: whatever the selection's
    /// rows put under the pointer, a Delete among them, takes no second
    /// press; and the pane takes the next press the pointer moves to.
    #[test]
    fn a_double_click_on_a_tools_way_out_only_closes_it() {
        for kind in ToolKind::ALL {
            if kind == ToolKind::RevolveAxis {
                continue;
            }
            let mut d = a_block("one-editor-double-press");
            let node = selected(&d).expect("selected");
            let before = d.session().history().len();
            open(&mut d, kind);
            let out = d.find(way_out(kind), 0).expect("the way out");
            for down in [-6.0, -3.0, 0.0, 3.0, 6.0] {
                if !d.shows(way_out(kind)) {
                    open(&mut d, kind);
                }
                double_click(&mut d, out + egui::vec2(0.0, down));
                assert_eq!(
                    d.session().history().len(),
                    before,
                    "{kind:?} closed at {down}: {}",
                    d.dump()
                );
            }
            if d.shows(way_out(kind)) {
                click(&mut d, way_out(kind));
            }
            click(&mut d, "Delete");
            assert!(d.session().doc().node(node).is_none(), "{kind:?}");
        }
    }

    /// **A failed node is read whole under a tool, and edited nowhere
    /// there**; the offer that opens its field leaves the tool. Red where
    /// the failure is not drawn, or the field stays behind the tool.
    #[test]
    fn a_failed_nodes_failure_stands_under_a_tool() {
        for kind in ToolKind::ALL {
            if kind == ToolKind::RevolveAxis {
                continue;
            }
            let mut d = a_block("one-editor-failure");
            // The distance is focused as the extrude is made.
            fail(&mut d);
            let failure = FAILURE;
            assert!(d.dump().contains(failure), "the premise: {}", d.dump());
            open(&mut d, kind);
            let dump = d.dump();
            assert!(dump.contains(failure), "{kind:?} open: {dump}");
            for row in ROWS {
                assert!(!d.shows(row), "{kind:?} open draws {row:?}: {dump}");
            }
        }
    }

    const FAILURE: &str = "the extrude op refused: ";
    fn fail(d: &mut Driver) {
        d.type_text("0").expect("typed");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
    }

    /// **Place selects the placement it makes**, so with the tool closed
    /// the pane holds it, and one undo takes both back.
    #[test]
    fn a_placement_made_is_selected() {
        let mut d = a_block("one-editor-place");
        let block = selected(&d).expect("selected");
        let at = on_the_body(&mut d, block);
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        click_at(&mut d, at);
        assert_eq!(noun(&d), Some("Place"), "{}", d.dump());
        click(&mut d, "Close");
        assert_eq!(noun(&d), Some("Place"), "{}", d.dump());
        click(&mut d, "Undo");
        assert_eq!(selected(&d), Some(block), "{}", d.dump());
    }

    /// A new profile, a path begun in its editor and left one leg long.
    fn an_unfinished_outline(label: &str) -> Driver {
        let mut d = empty(label);
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add path loop");
        click(&mut d, "pick a verb");
        click(&mut d, "start at");
        click(&mut d, "☰");
        click(&mut d, "Insert step after");
        click(&mut d, "pick a verb");
        click(&mut d, "line to");
        assert!(d.dump().contains("pending"), "the premise: {}", d.dump());
        d
    }

    const LETS_GO: &str = "the changes pending in the profile editor were discarded";

    /// **An unfinished outline goes when a tool opens**, the hover of its
    /// entry saying so before and the line after: the tool is what the
    /// pane edits, so the outline's editor is left.
    #[test]
    fn an_unfinished_outline_left_for_a_tool_is_said_before_and_after() {
        for kind in ToolKind::ALL {
            if kind == ToolKind::RevolveAxis {
                continue;
            }
            if kind == ToolKind::Repick {
                // Its doors on a profile wait for the outline
                // (`the_draw_doors_wait_for_an_unfinished_outline`).
                continue;
            }
            let mut d = an_unfinished_outline("one-editor-outline");
            click(&mut d, menu(kind));
            d.hover(&kind.button(), 0).expect("the entry");
            let dump = d.dump();
            assert!(
                dump.contains("the changes pending in the profile editor will be discarded"),
                "{kind:?} says before: {dump}"
            );
            click(&mut d, &kind.button());
            let dump = d.dump();
            assert!(
                dump.contains(&format!("{LETS_GO} — a tool was opened")),
                "{kind:?} says after: {dump}"
            );
        }
    }

    /// **A datum's button opens the placement editor, so it is such an
    /// entry**: the outline is said to go before and after, never to stay
    /// open, and the datum is selected.
    #[test]
    fn an_unfinished_outline_left_for_a_new_datum_is_said() {
        for button in ["New plane", "New axis", "New frame"] {
            let mut d = an_unfinished_outline("one-editor-outline-datum");
            click(&mut d, "Add");
            d.hover(button, 0).expect("the entry");
            let dump = d.dump();
            assert!(
                dump.contains("the changes pending in the profile editor will be discarded"),
                "{button} says before: {dump}"
            );
            click(&mut d, button);
            let dump = d.dump();
            assert!(dump.contains(LETS_GO), "{button} says after: {dump}");
            assert!(!dump.contains("stay open"), "{button}: {dump}");
            assert_eq!(noun(&d), Some("Datum"), "{button}: {dump}");
        }
    }

    /// **A double click on a button of the pane that opens a tool leaves
    /// it open, holding nothing more**: what of the tool's comes to stand
    /// under the pointer, its way out among it, takes no second press.
    #[test]
    fn a_double_click_on_a_tools_door_in_the_pane_only_opens_it() {
        let mut d = a_block("one-editor-double-door");
        let block = selected(&d).expect("selected");
        let at = on_the_body(&mut d, block);
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        click_at(&mut d, at);
        click(&mut d, "Close");
        let before = d.session().history().len();
        for down in [-6.0, -3.0, 0.0, 3.0, 6.0] {
            // Its near end, where the narrower Close comes to stand.
            let door = d.find("edit placement", 0).expect("the door") - egui::vec2(35.0, 0.0);
            double_click(&mut d, door + egui::vec2(0.0, down));
            let dump = d.dump();
            assert!(
                d.shows("Close") && dump.contains("editing the copy of"),
                "open at {down}: {dump}"
            );
            assert_eq!(d.session().history().len(), before, "{down}: {dump}");
            click(&mut d, "Close");
        }
    }
}
