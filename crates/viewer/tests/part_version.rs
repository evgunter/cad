//! **What an assembly says of the parts it is made of**
//! (`crates/viewer/README.md`), driven through the chrome: a part whose
//! file is not what is drawn is said on the toolbar once, with the
//! accept; a face of a copy is said as the copy's, with the copy's rows
//! under it; a part just added shows whole.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_part_version_coverage_here,
    absent = "coverage of what an assembly says of its parts",
);

#[cfg(feature = "app")]
mod driven {
    use std::path::{Path, PathBuf};

    use crate::common;
    use pncad::document::{Node, RecipeNodeId};
    use viewer::app::drive::Driver;
    use viewer::session::{FaceSelection, Selection};

    /// The strip's words for a pin of two copies whose file moved on.
    const MOVED_ON: &str =
        "parts: pin.pncad (2 copies) holds another version than the one used here";
    /// The button beside them.
    const ACCEPT: &str = "Accept updated version of pin.pncad, at every instance of it";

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

    /// The plate with two copies of the pin, saved; the pin then changed
    /// by `change`, and the plate opened afresh.
    fn opened_after(label: &str, change: impl FnOnce(&Path)) -> (PathBuf, Driver) {
        let (dir, mut plate) = workshop(label);
        add_part(&mut plate);
        add_part(&mut plate);
        assert_eq!(instances(&plate).len(), 2, "the premise: two copies");
        assert!(
            !plate.dump().contains("parts:"),
            "a part whose file is what is drawn is not said: {}",
            plate.dump()
        );
        click(&mut plate, "Save");
        change(&dir);
        let mut again = started(&dir, "plate-again");
        again
            .open(&dir.join("plate.pncad"))
            .expect("the plate opens");
        again.settle().expect("settles");
        (dir, again)
    }

    /// **An assembly opened after its part was changed says so, once,
    /// with nothing selected, and the button beside it moves every
    /// copy**; one undo brings the old version and the words back. Red if
    /// the strip says nothing of it, says it once for each copy, or if
    /// the button leaves a copy behind.
    #[test]
    fn an_assembly_opened_after_its_part_changed_says_so_and_offers_the_accept() {
        let (dir, mut d) = opened_after("part-version-moved-on", change_the_pin);
        assert_eq!(d.session().selection(), &Selection::None, "the premise");
        let pins = |d: &Driver| -> Vec<_> {
            instances(d)
                .into_iter()
                .map(|id| match d.session().doc().node(id) {
                    Some(Node::InstantiatePart { doc_ref, .. }) => doc_ref.pin,
                    other => unreachable!("an instance: {other:?}"),
                })
                .collect()
        };
        let before = pins(&d);
        let said = |d: &Driver| {
            d.screen()
                .iter()
                .filter(|landed| landed.text.contains("pin.pncad (2 copies)"))
                .count()
        };
        assert!(d.shows(MOVED_ON), "the strip says it: {}", d.dump());
        assert_eq!(said(&d), 1, "once for its two copies: {}", d.dump());

        click(&mut d, ACCEPT);
        let after = pins(&d);
        assert!(
            after.iter().all(|pin| *pin == after[0]) && after[0] != before[0],
            "both copies are on the file's version: {before:?} -> {after:?}"
        );
        assert!(
            !d.dump().contains("parts:"),
            "and nothing is left to say: {}",
            d.dump()
        );

        click(&mut d, "Undo");
        assert_eq!(pins(&d), before, "one undo takes both back");
        assert!(d.shows(MOVED_ON), "and says it again: {}", d.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// Where `text` first stands in what is painted, its part on screen.
    fn seen(d: &Driver, text: &str) -> Option<egui::Rect> {
        d.screen()
            .iter()
            .filter(|landed| landed.text == text)
            .find_map(viewer::app::drive::Landed::visible)
    }

    /// **The offer is in view while a notice stands**, in a wide window
    /// and a narrow one, and a click on it is a click on the accept. Red
    /// if the reads or the notice push the button past the row's edge.
    #[test]
    fn the_accept_is_in_view_while_a_notice_stands() {
        let (dir, mut d) = opened_after("part-version-notice", change_the_pin);
        d.open(&dir.join("absent.pncad"))
            .expect("the open is asked");
        d.settle().expect("settles");
        for wide in [1280.0, 700.0] {
            d.resize(egui::vec2(wide, 800.0));
            d.settle().expect("settles");
            assert!(
                d.dump().contains("cannot read the file"),
                "the premise: a notice stands at {wide}: {}",
                d.dump()
            );
            let strip = seen(&d, MOVED_ON).unwrap_or_else(|| panic!("{wide}: {}", d.dump()));
            let button = seen(&d, ACCEPT).unwrap_or_else(|| panic!("{wide}: {}", d.dump()));
            assert!(strip.width() > 80.0, "{wide}: {strip:?}");
            assert!(button.width() > 80.0, "{wide}: {button:?}");
            assert!(button.right() <= wide, "{wide}: {button:?}");
        }
        click(&mut d, ACCEPT);
        assert!(!d.dump().contains("parts:"), "{}", d.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The strip that goes moves nothing under a resting pointer**: the
    /// checks badge after it stays where it was until the pointer leaves
    /// the row, and then takes the room. Red if the badge slides under
    /// the pointer, or if the room is never given back.
    #[test]
    fn a_read_after_the_strip_stays_under_a_resting_pointer() {
        let (dir, mut d) = opened_after("part-version-hold", change_the_pin);
        let badge = d
            .screen()
            .iter()
            .map(|landed| landed.text.clone())
            .find(|text| text.starts_with("checks: "))
            .expect("the badge is drawn");
        let before = seen(&d, &badge).expect("in view");
        click(&mut d, ACCEPT);
        assert!(!d.dump().contains("parts:"), "{}", d.dump());
        let read = |d: &Driver| {
            d.screen()
                .iter()
                .find(|landed| landed.text.starts_with("checks: "))
                .map(|landed| landed.allocated.left())
                .expect("the badge is drawn")
        };
        assert_eq!(read(&d), before.left(), "held under the pointer");
        d.move_to(d.in_viewport(0.5, 0.5).expect("the viewport is drawn"));
        d.settle().expect("settles");
        assert!(read(&d) < before.left(), "and given back: {}", d.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A strip that arrives waits for the pointer to leave the row**.
    /// Red if the badge under the pointer is pushed along by it.
    #[test]
    fn a_strip_that_arrives_moves_nothing_under_a_resting_pointer() {
        let (dir, mut plate) = workshop("part-version-arrives");
        add_part(&mut plate);
        let badge = |d: &Driver| {
            d.screen()
                .iter()
                .find(|landed| landed.text.starts_with("checks: "))
                .and_then(viewer::app::drive::Landed::visible)
                .expect("the badge is in view")
        };
        let before = badge(&plate);
        plate.move_to(before.center());
        change_the_pin(&dir);
        // A save reads the folder again.
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the save is asked");
        plate.settle().expect("settles");
        assert_eq!(plate.session().parts_apart().len(), 1, "the premise");
        assert_eq!(
            badge(&plate).left(),
            before.left(),
            "held under the pointer"
        );
        plate.move_to(plate.in_viewport(0.5, 0.5).expect("the viewport is drawn"));
        plate.settle().expect("settles");
        assert!(plate.shows(ACCEPT), "{}", plate.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A copy that failed is not said to use a version**: its part's
    /// file moved on and the version it asks for is in no folder, so the
    /// strip says the version asked for, and still offers the accept. Red
    /// if it says one is used here, or if the offer goes.
    #[test]
    fn a_failed_copy_is_not_said_to_use_a_version() {
        let (dir, mut d) = opened_after("part-version-failed", |dir| {
            change_the_pin(dir);
            for entry in std::fs::read_dir(dir).expect("the folder reads") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    std::fs::remove_dir_all(&path).expect("the kept versions go");
                }
            }
        });
        let dump = d.dump();
        assert!(dump.contains("failed"), "the premise: {dump}");
        assert!(!dump.contains("used here"), "{dump}");
        assert!(
            d.shows(
                "parts: pin.pncad (2 copies) holds another version than the one this document \
                 asks for"
            ),
            "{dump}"
        );
        click(&mut d, ACCEPT);
        assert!(!d.dump().contains("failed"), "{}", d.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A part drawn from its kept version, its own file gone, says
    /// so**, naming a copy, since no file is left to name; the hover says
    /// where to put the file back. Red if the strip says nothing, or
    /// offers a version no file holds.
    #[test]
    fn a_part_whose_file_is_gone_is_said_while_its_kept_version_is_drawn() {
        const GONE: &str = "parts: the file of pin 1 (2 copies) is gone, and the version kept \
                            of it is drawn";
        let (dir, mut d) = opened_after("part-version-gone", |dir| {
            std::fs::remove_file(dir.join("pin.pncad")).expect("the pin's file goes");
        });
        assert!(
            !d.dump().contains("failed:"),
            "the premise: the kept version is drawn: {}",
            d.dump()
        );
        assert!(d.shows(GONE), "{}", d.dump());
        assert!(!d.shows(ACCEPT), "nothing is there to accept");
        d.hover(GONE, 0).expect("the words are drawn");
        assert!(
            d.dump().contains("put its file back in"),
            "the hover says what to do: {}",
            d.dump()
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A part whose file is damaged is said so**, by the file where its
    /// head still reads, and as gone or not opening where it does not,
    /// with the file that may be it on hover. Red if either is silent, or
    /// if a folder with an unreadable file in it says plainly "gone".
    #[test]
    fn a_part_whose_file_is_damaged_is_said_while_its_kept_version_is_drawn() {
        let (dir, d) = opened_after("part-version-damaged", |dir| {
            let file = dir.join("pin.pncad");
            let text = std::fs::read_to_string(&file).expect("the pin reads");
            std::fs::write(&file, &text[..text.len() * 3 / 4]).expect("the pin is cut short");
        });
        let said = "parts: pin.pncad (2 copies) does not open, and the version kept of it is \
                    drawn";
        assert!(d.shows(said), "{}", d.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");

        let (dir, mut d) = opened_after("part-version-unreadable", |dir| {
            std::fs::write(dir.join("pin.pncad"), "no document").expect("the pin is overwritten");
        });
        let said = "parts: the file of pin 1 (2 copies) is gone or does not open, and the \
                    version kept of it is drawn";
        assert!(d.shows(said), "{}", d.dump());
        d.hover(said, 0).expect("the words are drawn");
        assert!(
            d.dump()
                .contains("pin.pncad there does not open, and may be it"),
            "the hover names the file: {}",
            d.dump()
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A click on a face of a copy says the copy, then the face in the
    /// part's own words, and shows the copy's rows and its Delete.** Red
    /// if the title says the part's feature as one this document does not
    /// hold, or if the copy's own values are not under it.
    #[test]
    fn a_click_on_a_face_of_an_added_part_is_a_click_on_the_copy() {
        let (dir, mut d) = workshop("part-version-face");
        add_part(&mut d);
        let copy = instances(&d)[0];
        click_a_face_of(&mut d, copy, "pin 1's copy of the end cap of Extrude 1");
        let dump = d.dump();
        assert!(!dump.contains("not in this document"), "{dump}");
        assert!(d.shows("Delete pin 1"), "the copy's Delete: {dump}");
        assert!(d.shows("slide along x value"), "the copy's rows: {dump}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A copy of a part that this document was itself saved from is
    /// still the copy's**, though every id the part spells its faces with
    /// is held here, by this document's own features. Red if the click
    /// says, shows or offers to delete the host's extrude.
    #[test]
    fn a_face_of_a_part_whose_ids_this_document_holds_is_the_copys() {
        let dir = common::tempdir("part-version-colliding");
        let mut d = started(&dir, "pin");
        part(&mut d, "Add circle loop", &dir.join("pin.pncad"));
        saved_as_new(&mut d, &dir.join("host.pncad"));
        add_part(&mut d);
        let copy = instances(&d)[0];
        let face = click_a_face_of(&mut d, copy, "pin 1's copy of the end cap of Extrude 1");
        assert!(
            d.session().doc().node(face.name.node).is_some(),
            "the premise: the host holds the id the pin spelled the face with"
        );
        let dump = d.dump();
        assert!(d.shows("Delete pin 1"), "{dump}");
        assert!(!d.shows("Delete Extrude 1"), "{dump}");
        assert!(d.shows("slide along x value"), "{dump}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **A part inside a part is said from the outside in**: the copy
    /// here, then the copy in it, then the face in the innermost part's
    /// words. Red if a level is left out or said by another document's
    /// names.
    #[test]
    fn a_face_of_a_part_in_a_part_says_each_copy() {
        let (dir, mut plate) = workshop("part-version-nested");
        // Taller than the plate is thick, or it is drawn inside it.
        change_the_pin(&dir);
        add_part(&mut plate);
        click(
            &mut plate,
            "Move pin 1 into the world and add to the product",
        );
        saved_as_new(&mut plate, &dir.join("assembly.pncad"));
        let mut d = started(&dir, "top");
        part(&mut d, "Add rectangle loop", &dir.join("top.pncad"));
        add_part(&mut d);
        let copy = instances(&d)[0];
        click_a_face_of(
            &mut d,
            copy,
            "assembly 1's copy of pin 1's copy of the side wall ",
        );
        let dump = d.dump();
        assert!(d.shows("Delete assembly 1"), "{dump}");
        assert!(!dump.contains("not in this document"), "{dump}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// Whether every corner drawn of `copy` is in the picture.
    fn shown_whole(d: &Driver, copy: RecipeNodeId) -> bool {
        let pane = d.viewport().expect("the viewport is drawn");
        let aspect = f64::from(pane.width()) / f64::from(pane.height());
        let projector = d.camera().projector(aspect).expect("the camera projects");
        let index = d.index().expect("the picture is indexed");
        let scene = d.scene();
        let mut corners = scene
            .positions()
            .iter()
            .zip(scene.ids())
            .filter(|(_, id)| {
                index
                    .ids()
                    .key_of(**id)
                    .is_some_and(|patch| patch.node == copy)
            })
            .map(|(at, _)| {
                projector
                    .project(pncad::geom_core::Point3::from_array(at.map(f64::from)))
                    .expect("a corner projects")
            })
            .peekable();
        assert!(corners.peek().is_some(), "the copy is drawn");
        corners.all(|at| at.is_some_and(|[x, y, _]| x.abs() <= 1.0 && y.abs() <= 1.0))
    }

    /// **A part just added shows whole, and the camera only draws back
    /// for it**: its target and its angle stay, and a camera that shows
    /// the part already does not move. Red if the part is cut by the
    /// edge of the picture, or if the camera turns, pans or draws nearer.
    #[test]
    fn a_part_just_added_shows_whole_and_the_camera_moves_no_more_than_that() {
        let (dir, mut d) = workshop("part-version-shown");
        click(&mut d, "Zoom to fit");
        let before = *d.camera();
        add_part(&mut d);
        let first = instances(&d)[0];
        assert!(shown_whole(&d, first), "{:?}", d.camera());
        let after = *d.camera();
        assert!(
            after.target().equals_exactly(before.target()),
            "the camera looks where it did"
        );
        assert_eq!(
            (after.yaw(), after.pitch()),
            (before.yaw(), before.pitch()),
            "and from where it did"
        );
        assert!(
            after.distance() > before.distance(),
            "the premise: the part stood outside the picture"
        );

        // Far enough back that the next one shows where it lands.
        let middle = d.in_viewport(0.5, 0.5).expect("the viewport is drawn");
        for _ in 0..12 {
            d.scroll(middle, egui::vec2(0.0, -120.0)).expect("scrolled");
        }
        d.settle().expect("settles");
        let before = *d.camera();
        assert!(
            before.distance() > 2.0 * after.distance(),
            "the premise: {before:?}"
        );
        add_part(&mut d);
        let second = *instances(&d)
            .iter()
            .find(|&&copy| copy != first)
            .expect("a second copy");
        assert!(shown_whole(&d, second));
        assert_eq!(*d.camera(), before, "a picture that shows it stays");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }
}
