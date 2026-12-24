//! **Review rows of what an assembly says of its parts**
//! (`crates/viewer/tests/part_version.rs`): a copy that is gone while a
//! face of it is still held, two copies a pick cannot tell apart, and the
//! rows of the Checks window.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_part_version_review_coverage_here,
    absent = "review coverage of what an assembly says of its parts",
);

#[cfg(feature = "app")]
mod driven {
    use std::path::{Path, PathBuf};

    use crate::common;
    use pncad::document::{Node, RecipeNodeId};
    use viewer::app::drive::Driver;
    use viewer::session::{FaceSelection, Selection};

    fn started(dir: &Path, label: &str) -> Driver {
        Driver::start(
            dir.join(format!("{label}-prefs.toml")),
            pncad::tolerance::witness(),
        )
        .expect("the app starts")
    }

    /// Click the first painting of `text`, settled after, or fail with
    /// the screen.
    fn click(d: &mut Driver, text: &str) {
        d.click(text, 0)
            .unwrap_or_else(|why| panic!("{why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    /// A profile with one loop, extruded and in the product, saved.
    fn part(d: &mut Driver, loop_button: &str, path: &Path) {
        click(d, "Add");
        click(d, "New profile");
        click(d, loop_button);
        click(d, "Extrude");
        click(d, "Extrude 1");
        click(d, "Place Extrude 1 into the world and add to the product");
        d.save(path).expect("the part saves");
    }

    /// Saves the open document as a new one at `path`, keeping every id in
    /// it but its own.
    fn saved_as_new(d: &mut Driver, path: &Path) {
        d.save(path).expect("the save is asked");
        let file = path.file_name().expect("a file").to_string_lossy();
        click(d, &format!("Save {file} as a new document"));
    }

    /// Adds a copy of the first part the chooser lists.
    fn add_part(d: &mut Driver) {
        click(d, "Assemble");
        click(d, "Add part…");
        click(d, "add");
    }

    /// A folder with a pin and a plate in it, the plate open.
    fn workshop(label: &str) -> (PathBuf, Driver) {
        let dir = common::tempdir(label);
        part(
            &mut started(&dir, "pin"),
            "Add circle loop",
            &dir.join("pin.pncad"),
        );
        let mut plate = started(&dir, "plate");
        part(&mut plate, "Add rectangle loop", &dir.join("plate.pncad"));
        (dir, plate)
    }

    /// The document's instances, in its order.
    fn instances(d: &Driver) -> Vec<RecipeNodeId> {
        let doc = d.session().doc();
        doc.ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
            .collect()
    }

    /// Clicks over the viewport until a face drawn on `on` is picked whose
    /// title says `words`.
    fn click_a_face_of(d: &mut Driver, on: RecipeNodeId, words: &str) -> FaceSelection {
        // Close enough that a click lands in a face and not on its edge.
        click(d, "Zoom to fit");
        let mut said = Vec::new();
        for row in 8..16_u8 {
            for column in 4..38_u8 {
                let at = d
                    .in_viewport(f32::from(column) / 40.0, f32::from(row) / 20.0)
                    .expect("the viewport is drawn");
                d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                    .expect("clicked");
                let Selection::Face(face) = d.session().selection().clone() else {
                    continue;
                };
                if face.node != on {
                    continue;
                }
                d.settle().expect("settles");
                if d.dump().contains(words) {
                    return face;
                }
                said.push(face);
            }
        }
        panic!("no face of {on:?} says `{words}`: {said:?}\n{}", d.dump())
    }

    /// The pin made longer in its own file, and saved.
    fn change_the_pin(dir: &Path) {
        let mut pin = started(dir, "pin-again");
        pin.open(&dir.join("pin.pncad")).expect("the pin opens");
        pin.settle().expect("settles");
        click(&mut pin, "Extrude 1");
        let distance = pin
            .screen()
            .iter()
            .skip_while(|landed| landed.text != "distance")
            .map(|landed| landed.text.clone())
            .find(|text| text.ends_with(" m"))
            .unwrap_or_else(|| panic!("the extrude's distance is shown\n{}", pin.dump()));
        click(&mut pin, &distance);
        pin.type_text("0.03").expect("typed");
        pin.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        pin.settle().expect("settles");
        click(&mut pin, "Save");
    }

    /// A pin, and a host saved from it, so that every id the pin spells
    /// its faces with is held by the host too; `copies` of the pin in it.
    fn saved_from_its_part(label: &str, copies: usize) -> (PathBuf, Driver) {
        let dir = common::tempdir(label);
        let mut d = started(&dir, "pin");
        part(&mut d, "Add circle loop", &dir.join("pin.pncad"));
        saved_as_new(&mut d, &dir.join("host.pncad"));
        for _ in 0..copies {
            add_part(&mut d);
        }
        (dir, d)
    }

    /// **A face still held after its copy was deleted is no face of the
    /// host's**, whatever ids the host holds. Red if the title says the
    /// host's extrude, or if the pane offers the extrude's display.
    #[test]
    fn a_held_face_of_a_deleted_copy_is_not_said_as_the_hosts() {
        let (dir, mut d) = saved_from_its_part("part-version-review-deleted", 1);
        let copy = instances(&d)[0];
        click_a_face_of(&mut d, copy, "pin 1's copy of the end cap of Extrude 1");
        click(&mut d, "Delete pin 1");
        assert!(instances(&d).is_empty(), "the premise: the copy is gone");
        let dump = d.dump();
        let held = d.session().selection().clone();
        if let Some(node) = held.node(d.session().doc()) {
            assert!(
                d.session().doc().node(node).is_none(),
                "a face of the deleted copy is read as the host's {node:?}\n{dump}"
            );
        }
        assert!(
            !dump.contains("the end cap of Extrude 1, on pin 1"),
            "the host's extrude is said for the deleted copy's face\n{dump}"
        );
        assert!(
            dump.contains("copy of the end cap of Extrude 1"),
            "it goes on saying the part's face, on the copy\n{dump}"
        );
        assert!(!dump.contains("Delete Extrude 1"), "{dump}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A new plane is not seated on a face whose copy is gone**, though
    /// the host has a feature that spells it alike. Red if the face is
    /// read off the host's extrude and fed to the plane's first mate.
    #[test]
    fn a_new_plane_reads_no_held_face_of_a_deleted_copy_off_the_host() {
        let (dir, mut d) = saved_from_its_part("part-version-review-datum", 1);
        let copy = instances(&d)[0];
        click_a_face_of(&mut d, copy, "pin 1's copy of the end cap of Extrude 1");
        click(&mut d, "Delete pin 1");
        assert!(
            matches!(d.session().selection(), Selection::Face(face) if face.node == copy),
            "the premise: the face is still held\n{}",
            d.dump()
        );
        click(&mut d, "Add");
        click(&mut d, "New plane");
        println!("{}", d.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **Two copies in one place refuse a click by their own names.** Red
    /// if the refusal says the part's feature as a node this document does
    /// not hold, or as its own.
    #[test]
    fn a_click_two_copies_tie_on_says_each_copy() {
        let (dir, mut d) = workshop("part-version-review-tie");
        change_the_pin(&dir);
        for n in 1..=2 {
            add_part(&mut d);
            click(
                &mut d,
                &format!("Move pin {n} into the world and add to the product"),
            );
        }
        click(&mut d, "Zoom to fit");
        let mut tied = None;
        'over: for row in 6..16_u8 {
            for column in 4..38_u8 {
                let at = d
                    .in_viewport(f32::from(column) / 40.0, f32::from(row) / 20.0)
                    .expect("the viewport is drawn");
                d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                    .expect("clicked");
                if let Some(said) = d
                    .screen()
                    .iter()
                    .find(|landed| landed.text.contains("the ray is tied between"))
                {
                    tied = Some(said.text.clone());
                    break 'over;
                }
            }
        }
        let tied = tied.unwrap_or_else(|| panic!("the premise: a tie\n{}", d.dump()));
        assert!(tied.contains("pin 1's copy of"), "{tied}");
        assert!(!tied.contains("not in this document"), "{tied}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The Checks window says which face of a copy it means**, as the
    /// property title does. Red if a row says "a face" of the copy, which
    /// tells no face from another.
    #[test]
    fn a_checks_row_says_which_face_of_a_copy_it_means() {
        let (dir, mut d) = saved_from_its_part("part-version-review-checks", 1);
        click(&mut d, "Move pin 1 into the world and add to the product");
        let badge = d
            .screen()
            .iter()
            .map(|landed| landed.text.clone())
            .find(|text| text.starts_with("checks: "))
            .expect("the badge is drawn");
        click(&mut d, &badge);
        let dump = d.dump();
        assert!(
            dump.contains("lines up with pin 1's copy of"),
            "the premise: a row about a face of the copy\n{dump}"
        );
        assert!(!dump.contains("pin 1's copy of a face"), "{dump}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **An offered assertion says which face of a copy it is over**, as
    /// the row beside it does. Red if it reads "a face" of the copy.
    #[test]
    fn an_offered_assertion_says_which_face_of_a_copy_it_is_over() {
        let (dir, mut d) = saved_from_its_part("part-version-review-offer", 1);
        click(&mut d, "Move pin 1 into the world and add to the product");
        let offers = viewer::test_support::finding_offers(d.session().current())
            .expect("the landing checked");
        let asserts: Vec<String> = offers
            .iter()
            .flatten()
            .filter_map(|offer| offer.label().map(str::to_owned))
            .filter(|label| label.starts_with("Assert ") && label.contains("pin 1's copy of"))
            .collect();
        assert!(
            !asserts.is_empty(),
            "the premise: such an offer\n{offers:?}"
        );
        assert!(
            asserts
                .iter()
                .all(|label| !label.contains("copy of a face")),
            "{asserts:#?}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A committed clearance says which face of a copy each side is**, as
    /// the tool that made it did. Red if both read "a face" of the copy.
    #[test]
    fn a_committed_clearance_says_which_face_of_a_copy_it_measures() {
        let (dir, mut d) = saved_from_its_part("part-version-review-clearance", 1);
        let copy = instances(&d)[0];
        click_a_face_of(&mut d, copy, "pin 1's copy of the end cap of Extrude 1");
        let cap = d.pointer();
        click(&mut d, "Require");
        click(&mut d, "Assertion tool…");
        for _ in 0..2 {
            d.click_at(cap, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("clicked");
            d.settle().expect("settles");
        }
        let held = d.dump();
        assert!(
            held.contains("second seat: pin 1's copy of the end cap"),
            "the premise: the tool says its seats\n{held}"
        );
        click(&mut d, "Commit assertion");
        let dump = d.dump();
        assert!(dump.contains("asked clearance("), "the premise: {dump}");
        assert!(!dump.contains("pin 1's copy of a face"), "{dump}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A part's own finding says which face of the part's own copy it
    /// means**: the assembly holds a part that holds a pin. Red if the
    /// row says "a face" of the inner copy.
    #[test]
    fn a_checks_row_in_a_part_says_which_face_of_its_copy_it_means() {
        let (dir, mut d) = saved_from_its_part("part-version-review-nested", 1);
        click(&mut d, "Move pin 1 into the world and add to the product");
        click(&mut d, "Save");
        saved_as_new(&mut d, &dir.join("top.pncad"));
        click(&mut d, "Assemble");
        click(&mut d, "Add part…");
        // The host is the first part listed.
        click(&mut d, "add");
        click(&mut d, "Move host 1 into the world and add to the product");
        let session = d.session();
        let rows: Vec<String> = viewer::frame::check_rows(
            session.checks().expect("the landing checked"),
            session.landed_pair().expect("landed"),
            None,
        )
        .iter()
        .map(|row| row.headline.to_string())
        .filter(|text| text.contains("in its part") && text.contains("lines up with"))
        .collect();
        assert!(!rows.is_empty(), "the premise: such a row\n{}", d.dump());
        assert!(
            rows.iter().all(|row| !row.contains("copy of a face")),
            "{rows:#?}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **Deleting the host's feature leaves a fillet on a copy's edge as
    /// it was**, in a host whose ids are the part's. Red if the button
    /// counts the copy's name as stranded, if a notice says the fillet
    /// refuses, or if the saved file opens with it failed.
    #[test]
    fn a_fillet_on_a_copy_outlives_the_hosts_feature() {
        let (dir, mut d) = saved_from_its_part("part-version-review-fillet", 1);
        let copy = instances(&d)[0];
        click(&mut d, "Zoom to fit");
        click(&mut d, "Reshape");
        click(&mut d, "Blend tool…");
        let on_the_copy = |d: &mut Driver, column: u8, row: u8| {
            let at = d
                .in_viewport(f32::from(column) / 40.0, f32::from(row) / 80.0)
                .expect("the viewport is drawn");
            d.move_to(at);
            d.step(Vec::new());
            let hit = matches!(
                d.session().hover(),
                Some(viewer::session::Hovered::Edge(edge)) if edge.node == copy
            );
            if hit {
                d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                    .expect("clicked");
                d.settle().expect("settles");
            }
            hit
        };
        let picked =
            (4..38_u8).any(|column| (8..72_u8).any(|row| on_the_copy(&mut d, column, row)));
        assert!(picked, "the premise: an edge of the copy\n{}", d.dump());
        click(&mut d, "Commit blend");
        // The whole graph, where the host's own feature is.
        click(&mut d, "Fit");
        click(&mut d, "Extrude 1");
        let delete = d
            .screen()
            .iter()
            .map(|landed| landed.text.clone())
            .find(|text| text.starts_with("Delete"))
            .unwrap_or_else(|| panic!("the button\n{}", d.dump()));
        assert!(!delete.contains("stranding"), "{delete}");
        click(&mut d, &delete);
        let builds = |d: &Driver| {
            let (doc, run) = d.session().landed_pair().expect("landed");
            let fillet = doc
                .ids()
                .into_iter()
                .find(|&id| matches!(doc.node(id), Some(Node::Fillet { .. })))
                .expect("the fillet is held");
            let failed = run.node_error(fillet).map(|error| error.kind.to_string());
            assert_eq!(failed, None, "the fillet builds\n{}", d.dump());
            assert!(!d.dump().contains("refuses"), "{}", d.dump());
        };
        builds(&d);
        click(&mut d, "Save");
        let mut again = started(&dir, "again");
        again.open(&dir.join("host.pncad")).expect("the host opens");
        again.settle().expect("settles");
        builds(&again);
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }
}
