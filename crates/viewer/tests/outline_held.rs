//! **The document holds an outline as far as it is written**: driven as a
//! person draws one, corner by corner, with the profile left and come back
//! to, stepped back and forth, saved and opened again, and read by an
//! extrude.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_outline_held_coverage_here,
    absent = "coverage of an outline held as it is written",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use eframe::egui;
    use pncad::document::Node;
    use viewer::app::drive::Driver;
    use viewer::frame::Tone;
    use viewer::nodes::RowStatus;

    /// The half-section of a knob after its start at the origin, in mm.
    const CORNERS: [(u32, u32); 6] = [(20, 0), (20, 8), (16, 12), (16, 20), (10, 24), (0, 24)];
    /// How many corners are written before the profile is left.
    const STOPPED_AT: usize = 4;
    /// Where the first side crosses the viewport once zoomed to fit, and a
    /// point clear of the outline.
    const ON_THE_OUTLINE: egui::Pos2 = egui::pos2(323.0, 557.0);
    const NOTHING_THERE: egui::Pos2 = egui::pos2(100.0, 700.0);
    const OPEN: &str = "loop 0 is not closed";

    fn click(d: &mut Driver, label: &str, nth: usize) {
        d.click(label, nth).expect(label);
        d.settle().expect("settles");
    }

    fn click_at(d: &mut Driver, at: egui::Pos2) {
        let held = egui::Modifiers::default();
        d.click_at(at, egui::PointerButton::Primary, held, 1)
            .expect("in the window");
        d.settle().expect("settles");
    }

    /// The next corner of the outline, in mm.
    fn corner(d: &mut Driver, (x, y): (u32, u32)) {
        click(d, "Add step", 0);
        for (at, key) in [(x, egui::Key::Tab), (y, egui::Key::Enter)] {
            d.key(egui::Key::A, egui::Modifiers::COMMAND)
                .expect("a field has the keyboard");
            d.type_text(&format!("{at} mm")).expect("typed");
            d.key(key, egui::Modifiers::default()).expect("pressed");
        }
        d.settle().expect("settles");
    }

    /// A new profile with a path started at the origin and `corners`
    /// written after it.
    fn begun(label: &str, corners: usize) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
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

    /// The steps of the document's first profile, its start included.
    fn steps(d: &Driver) -> usize {
        let doc = d.session().committed_doc();
        let program = (doc.ids().into_iter())
            .find_map(|id| match doc.node(id) {
                Some(Node::Profile(program)) => Some(program),
                _ => None,
            })
            .expect("a profile");
        program.loops.iter().map(|each| each.authored_steps()).sum()
    }

    /// How many paintings on screen contain `text`.
    fn says(d: &Driver, text: &str) -> usize {
        d.dump().matches(text).count()
    }

    fn status(d: &Driver, node: usize) -> RowStatus {
        d.session().node_rows().swap_remove(node).status
    }

    /// **An outline stopped part way survives a click on nothing**: it is
    /// there when it is clicked again, Undo and Redo step it across the
    /// click, a save holds it, and it is gone on with.
    ///
    /// Red where the editor alone holds an open outline: the document has
    /// no steps after the click.
    #[test]
    fn a_half_drawn_knob_outlives_a_click_on_nothing_and_a_save() {
        let mut d = begun("outline-held", STOPPED_AT);
        assert_eq!(status(&d, 0).tone(), Tone::Advisory, "said quietly");
        assert_eq!(says(&d, "failed"), 0, "and no failure: {}", d.dump());

        click(&mut d, "Zoom to fit", 0);
        click_at(&mut d, NOTHING_THERE);
        assert!(!d.shows("Add step"), "the profile is left: {}", d.dump());
        assert_eq!(says(&d, "discarded"), 0, "{}", d.dump());
        assert_eq!(steps(&d), 1 + STOPPED_AT);

        // The corner's row, its x and its y are an edit each.
        for (way, left) in [("Undo", STOPPED_AT), ("Redo", 1 + STOPPED_AT)] {
            for _ in 0..3 {
                click(&mut d, way, 0);
            }
            assert_eq!(steps(&d), left, "{way}, three times");
        }

        click_at(&mut d, ON_THE_OUTLINE);
        assert!(d.shows("Add step"), "the click opens it: {}", d.dump());
        assert!(d.shows("unfinished"), "{}", d.dump());
        assert_eq!(says(&d, OPEN), 1, "said once: {}", d.dump());
        corner(&mut d, CORNERS[STOPPED_AT]);
        assert_eq!(steps(&d), 2 + STOPPED_AT, "gone on with");

        let path = common::tempdir("outline-held-saved").join("knob.pncad");
        d.save(&path).expect("saves");
        d.settle().expect("settles");
        d.open(&path).expect("opens");
        d.settle().expect("settles");
        assert_eq!(steps(&d), 2 + STOPPED_AT, "as it was saved");
        assert_eq!(status(&d, 0).tone(), Tone::Advisory);
    }

    /// **An open outline is a failure once an extrude reads it, and a step
    /// that cannot follow is one at that step**: the finished knob
    /// extruded, its closing row removed and undone, then a middle corner
    /// rounded, whose first change leaves the side after it with no way to
    /// follow. Each is one step in the history, and the reason is said once
    /// in the pane and once in the picture.
    #[test]
    fn a_read_outline_fails_where_it_is_broken_and_undoes() {
        let mut d = begun("outline-read", CORNERS.len());
        d.resize(egui::vec2(1280.0, 2400.0));
        d.settle().expect("settles");
        click(&mut d, "Add step", 0);
        click(&mut d, "point", CORNERS.len());
        click(&mut d, "Start (close)", 0);
        click(&mut d, "Extrude", 0);
        click(&mut d, "Profile 1", 0);
        let closed = steps(&d);
        let ok = |d: &Driver| [0, 1].map(|node| matches!(status(d, node), RowStatus::Ok));
        assert_eq!(ok(&d), [true, true], "{}", d.dump());

        click(&mut d, "☰", CORNERS.len() + 1);
        click(&mut d, "Remove step", 0);
        assert_eq!(steps(&d), closed - 1, "the removal is in the document");
        let row = status(&d, 0);
        assert!(matches!(row, RowStatus::Failed { .. }), "{row:?}");
        assert!(matches!(status(&d, 1), RowStatus::Poisoned { .. }));
        assert_eq!(says(&d, OPEN), 2, "the pane and the callout: {}", d.dump());
        click(&mut d, "Undo", 0);
        assert_eq!(ok(&d), [true, true], "{}", d.dump());

        click(&mut d, "line to", 3);
        click(&mut d, "head toward", 0);
        assert_eq!(steps(&d), closed, "the verb is in the document");
        let refused = "loop 0 refused at step 5: \"line to\" cannot come after";
        assert_eq!(says(&d, refused), 2, "once each: {}", d.dump());
        let said = |words: &str| {
            let landed = (d.screen().iter())
                .find(|run| run.text.contains(words) && run.text.contains("failed:"));
            landed
                .expect("said in the pane")
                .clip
                .intersect(landed.expect("said").allocated)
        };
        let row = |nth| d.find("☰", nth).expect("a row").y;
        let at = said(refused).center().y;
        assert!(row(5) < at && at < row(6), "at the step: {}", d.dump());
        click(&mut d, "☰", 4);
        click(&mut d, "Insert step after", 0);
        click(&mut d, "pick a verb", 0);
        click(&mut d, "fillet corner", 0);
        assert_eq!(steps(&d), closed + 1, "and so is the fillet");
        for _ in 0..2 {
            click(&mut d, "Undo", 0);
        }
        assert_eq!(steps(&d), closed);
        assert_eq!(ok(&d), [true, true], "{}", d.dump());
    }
}
