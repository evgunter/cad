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
    /// the host has a feature that spells it alike: the editor opens empty,
    /// with nothing to take back. Red if the face is read off the host's
    /// extrude and fed to the plane's first mate, which drops it.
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
        let dump = d.dump();
        assert!(dump.contains("editing the datum"), "the premise\n{dump}");
        assert!(dump.contains("pick a flat face"), "{dump}");
        assert!(!dump.contains("no longer resolves"), "{dump}");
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
        let offers = viewer::test_support::finding_offers(d.session().whole_run())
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

    /// Every node of the landed document with what it is and why it
    /// failed, one a line: what a person's model is, said so that another
    /// process can compare it.
    fn review_b_standing(d: &Driver) -> String {
        let (doc, run) = d.session().landed_pair().expect("landed");
        doc.ids()
            .into_iter()
            .map(|id| {
                let kind = format!("{:?}", doc.node(id).map(core::mem::discriminant));
                let failed = run.node_error(id).map(|error| error.kind.to_string());
                format!("{id:?} {kind}: {failed:?}\n")
            })
            .collect()
    }

    /// The window as it is painted, written to `REVIEW_B_PICTURES` as a
    /// PPM where that is set: for a reviewer to look at, and nothing a
    /// run without it needs.
    fn review_b_picture(d: &Driver, name: &str) {
        let Ok(dir) = std::env::var("REVIEW_B_PICTURES") else {
            return;
        };
        let (device, queue) = pollster::block_on(viewer::app::drive::picture_device())
            .expect("a device to render on");
        let picture = d.picture(&device, &queue).expect("the window renders");
        let mut bytes = format!("P6 {} {} 255\n", picture.size[0], picture.size[1]).into_bytes();
        bytes.extend(picture.rgba.chunks(4).flat_map(|pixel| &pixel[..3]));
        std::fs::write(Path::new(&dir).join(format!("{name}.ppm")), bytes).expect("written");
    }

    /// Moves over the viewport until `wanted` holds of what is hovered,
    /// and clicks there.
    fn review_b_pick(
        d: &mut Driver,
        what: &str,
        wanted: impl Fn(&viewer::session::Hovered) -> bool,
    ) {
        for column in 4..38_u8 {
            for row in 8..72_u8 {
                let at = d
                    .in_viewport(f32::from(column) / 40.0, f32::from(row) / 80.0)
                    .expect("the viewport is drawn");
                d.move_to(at);
                d.step(Vec::new());
                if d.session().hover().is_some_and(&wanted) {
                    d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                        .expect("clicked");
                    d.settle().expect("settles");
                    return;
                }
            }
        }
        panic!("the premise: {what}\n{}", d.dump());
    }

    /// The other half of the row below, run by it in a process of its
    /// own: the saved host opens as it was saved.
    #[test]
    #[ignore = "run by review_b_work_on_a_copy_outlives_the_hosts_feature"]
    fn review_b_opens_afresh() {
        let dir = PathBuf::from(std::env::var("REVIEW_B_DIR").expect("the folder"));
        let mut d = started(&dir, "afresh");
        d.open(&dir.join("host.pncad")).expect("the host opens");
        d.settle().expect("settles");
        let saved = std::fs::read_to_string(dir.join("standing.txt")).expect("what was saved");
        assert_eq!(review_b_standing(&d), saved, "{}", d.dump());
        click(&mut d, "Zoom to fit");
        review_b_picture(&d, "4-opened-afresh");
        assert!(!d.dump().contains("refuses"), "{}", d.dump());
    }

    /// **Work on a copy outlives the host's feature of the same ids**: a
    /// fillet on the copy's edge, a shell opened at a face the fillet
    /// carried in, and a profile on a face of it. The host's Extrude 1 is
    /// deleted, the delete undone and redone, and the file saved and
    /// opened by another process. Red if the button counts a name of the
    /// copy's, if what goes is not what it says, or if a feature on the
    /// copy stands otherwise after any step (review B of PR 10367).
    #[test]
    fn review_b_work_on_a_copy_outlives_the_hosts_feature() {
        use viewer::session::Hovered;
        let (dir, mut d) = saved_from_its_part("review-b-walk", 1);
        let copy = instances(&d)[0];
        let own = {
            let doc = d.session().doc();
            doc.ids()
                .into_iter()
                .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
                .expect("the host's own extrude")
        };
        // A cap, whatever carried it in.
        let flat = |face: &FaceSelection| format!("{:?}", face.name).contains("Cap(");
        click(&mut d, "Zoom to fit");
        click(&mut d, "Reshape");
        click(&mut d, "Blend tool…");
        review_b_pick(
            &mut d,
            "an edge of the copy",
            |hover| matches!(hover, Hovered::Edge(edge) if edge.node == copy),
        );
        click(&mut d, "Commit blend");
        let newest = |d: &Driver| *d.session().doc().ids().last().expect("a node");
        let fillet = newest(&d);
        click(&mut d, "Reshape");
        click(&mut d, "Shell tool…");
        review_b_pick(
            &mut d,
            "a face of the rounded copy",
            |hover| matches!(hover, Hovered::Face(face) if face.node == fillet && flat(face)),
        );
        click(&mut d, "Commit shell");
        let shell = newest(&d);
        click(&mut d, "Add");
        click(&mut d, "New profile on a face…");
        review_b_pick(&mut d, "a face of the shelled copy", |hover| {
            matches!(hover, Hovered::Face(face)
                    if (face.node == shell || face.node == fillet) && flat(face))
        });
        d.click("New profile on a face", 0)
            .unwrap_or_else(|why| panic!("{why}\n{}", d.dump()));
        d.settle().expect("settles");
        let before = review_b_standing(&d);
        eprintln!("before:\n{before}");
        click(&mut d, "Fit");
        d.select(own).expect("the host's extrude is selected");
        d.settle().expect("settles");
        let delete = d
            .screen()
            .iter()
            .map(|landed| landed.text.clone())
            .find(|text| text.starts_with("Delete"))
            .unwrap_or_else(|| panic!("the button\n{}", d.dump()));
        eprintln!("the button: {delete}");
        review_b_picture(&d, "1-selected");
        assert!(!delete.contains("stranding"), "{delete}\n{}", d.dump());
        let held = d.session().doc().ids().len();
        click(&mut d, &delete);
        let after = review_b_standing(&d);
        review_b_picture(&d, "2-deleted");
        eprintln!("after:\n{after}\n{}", d.dump());
        let dependents = delete
            .split_whitespace()
            .find_map(|word| word.parse::<usize>().ok())
            .unwrap_or(0);
        assert_eq!(
            held - d.session().doc().ids().len(),
            1 + dependents,
            "what the button says goes: {delete}\n{after}"
        );
        let key = |line: &str| line.split(" Some(").next().map(str::to_owned);
        let kept: String = before
            .lines()
            .filter(|line| after.lines().any(|kept| key(kept) == key(line)))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(after, kept, "what is kept stands as it did");
        assert!(!d.dump().contains("refuses"), "{}", d.dump());
        click(&mut d, "Undo");
        assert_eq!(review_b_standing(&d), before, "undone\n{}", d.dump());
        review_b_picture(&d, "3-undone");
        click(&mut d, "Redo");
        assert_eq!(review_b_standing(&d), after, "redone\n{}", d.dump());
        assert!(!d.dump().contains("refuses"), "{}", d.dump());
        click(&mut d, "Save");
        std::fs::write(dir.join("standing.txt"), &after).expect("written");
        let afresh = std::process::Command::new(std::env::current_exe().expect("this binary"))
            .args([
                "part_version_review::driven::review_b_opens_afresh",
                "--exact",
                "--ignored",
                "--nocapture",
            ])
            .env("REVIEW_B_DIR", &dir)
            .output()
            .expect("the other process runs");
        assert!(
            afresh.status.success(),
            "opened afresh:\n{}\n{}",
            String::from_utf8_lossy(&afresh.stdout),
            String::from_utf8_lossy(&afresh.stderr)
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
