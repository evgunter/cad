//! **The reviewer's rows for "whether a document is a part is said
//! before it matters"** (`crates/viewer/README.md`; PR 9149's decisions
//! 3 and 4): the chooser over a folder holding files that do not read,
//! a Save As beside the open document, the add door asked past the
//! greyed button, an instance label beside labels already taken, and
//! the toolbar's standing product entry beside the reads it shares a
//! row with.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_part_product_review_coverage_here,
    absent = "the reviewer's coverage of the part chooser's product rule",
);

#[cfg(feature = "app")]
mod driven {
    use std::path::Path;

    use crate::common;
    use pncad::document::{Doc, Node};
    use viewer::app::drive::Driver;
    use viewer::session::{DocSession, Refusal, SessionOp};

    fn started(dir: &Path, label: &str) -> Driver {
        Driver::start(
            dir.join(format!("{label}-prefs.toml")),
            pncad::tolerance::witness(),
        )
        .expect("the app starts")
    }

    fn click(driver: &mut Driver, text: &str, nth: usize) {
        if let Err(error) = driver.click(text, nth) {
            panic!("{error}\n{}", driver.dump());
        }
    }

    fn click_opening(driver: &mut Driver, prefix: &str) {
        let text = driver
            .screen()
            .iter()
            .find(|landed| landed.text.starts_with(prefix) && landed.visible().is_some())
            .map(|landed| landed.text.clone())
            .unwrap_or_else(|| panic!("nothing opens with `{prefix}`:\n{}", driver.dump()));
        click(driver, &text, 0);
    }

    fn extruded(driver: &mut Driver, loop_button: &str) {
        click(driver, "Add feature", 0);
        click(driver, "New profile", 0);
        click(driver, loop_button, 0);
        click_opening(driver, "Extrude \"Profile 1\"");
        driver.settle().expect("settles");
    }

    /// A part with a product, saved at `path` by its own app.
    fn part_with_a_product(dir: &Path, path: &Path) -> Driver {
        let mut pin = started(dir, "pin");
        extruded(&mut pin, "Add circle loop");
        click(&mut pin, "Extrude 1", 0);
        click(&mut pin, "Add to the product", 0);
        pin.save(path).expect("the part saves");
        assert!(pin.session().doc().product().is_some(), "the premise");
        pin
    }

    /// Click the chooser's `add` on the row whose file name is `file`.
    fn add_on_row(driver: &mut Driver, file: &str) {
        let row = driver
            .find(file, 0)
            .unwrap_or_else(|error| panic!("{error}\n{}", driver.dump()));
        let add = driver
            .screen()
            .iter()
            .filter(|landed| landed.text == "add")
            .filter_map(|landed| landed.visible())
            .map(|rect| rect.center())
            .find(|at| (at.y - row.y).abs() < 4.0)
            .unwrap_or_else(|| panic!("`{file}`'s row has an add:\n{}", driver.dump()));
        driver
            .click_at(add, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("the click settles");
    }

    fn instances(driver: &Driver) -> usize {
        let doc = driver.session().doc();
        doc.ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
            .count()
    }

    /// **A file whose body does not load is its own greyed row, and the
    /// other parts stay addable**: a `.pncad` truncated after its header
    /// is listed with the store's reason, a non-document file is not
    /// listed, and the part beside them inserts.
    #[test]
    fn a_truncated_document_is_greyed_alone_and_the_part_beside_it_adds() {
        let dir = common::tempdir("rv-part-truncated");
        let _pin = part_with_a_product(&dir, &dir.join("pin.pncad"));
        let id = pncad::document::DocumentId::derive("rv-part-truncated-broken");
        std::fs::write(dir.join("broken.pncad"), format!("id: {id}\n{{\"snap"))
            .expect("the truncated file writes");
        std::fs::write(dir.join("notes.txt"), "not a document").expect("the note writes");

        let mut plate = started(&dir, "plate");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        click(&mut plate, "Assemble parts", 0);
        click(&mut plate, "Add part…", 0);
        let dump = plate.dump();
        assert!(
            plate.shows("broken.pncad"),
            "the bad file is listed: {dump}"
        );
        assert!(!plate.shows("notes.txt"), "a non-document is not: {dump}");
        assert!(
            !plate.shows("Open broken.pncad"),
            "Open is offered only where the act is a product edit: {dump}"
        );
        add_on_row(&mut plate, "pin.pncad");
        assert_eq!(
            instances(&plate),
            1,
            "the good part inserts: {}",
            plate.dump()
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **One file whose header does not read must not take the whole
    /// list with it** (PR 9149 decision 3, "lists the other documents in
    /// the folder"): an empty `.pncad` beside a part with a product
    /// leaves that part addable.
    #[test]
    fn an_unreadable_header_beside_a_part_leaves_the_part_addable() {
        let dir = common::tempdir("rv-part-bad-header");
        let _pin = part_with_a_product(&dir, &dir.join("pin.pncad"));
        // Written after the plate's save: a write door still refuses a
        // folder holding a head it cannot read
        // (`work/versions/a-save-is-refused-beside-a-file-whose-header-does-not-read.md`),
        // and this row's subject is the chooser.
        let mut plate = started(&dir, "plate");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        assert!(
            plate.session().path().is_some(),
            "the premise: the plate saved"
        );
        std::fs::write(dir.join("empty.pncad"), "").expect("the empty file writes");
        click(&mut plate, "Assemble parts", 0);
        click(&mut plate, "Add part…", 0);
        assert!(
            plate.shows("pin.pncad"),
            "the part is still listed: {}",
            plate.dump()
        );
        add_on_row(&mut plate, "pin.pncad");
        assert_eq!(instances(&plate), 1, "and it inserts: {}", plate.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **Save As into the same folder lists neither copy of the open
    /// document, and leaves the part beside them addable.**
    #[test]
    fn save_as_beside_itself_leaves_the_chooser_listing_the_part() {
        let dir = common::tempdir("rv-part-save-as");
        let _pin = part_with_a_product(&dir, &dir.join("pin.pncad"));
        let mut plate = started(&dir, "plate");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        plate
            .save(&dir.join("plate-copy.pncad"))
            .expect("the plate saves as a copy");
        click(&mut plate, "Assemble parts", 0);
        click(&mut plate, "Add part…", 0);
        let dump = plate.dump();
        assert!(
            !plate.shows("plate.pncad") && !plate.shows("plate-copy.pncad"),
            "the open document is listed under neither name: {dump}"
        );
        add_on_row(&mut plate, "pin.pncad");
        assert_eq!(instances(&plate), 1, "the part inserts: {}", plate.dump());
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The add door refuses a part with no product before any node or
    /// undo entry**, asked past the greyed button (as a stale chooser or
    /// the API asks it), both bare and as the labelled creation the
    /// chooser pushes. Goes red if the refusal moves after the insert.
    #[test]
    fn the_add_door_refuses_an_empty_product_before_any_node_or_undo_entry() {
        let tol = pncad::tolerance::witness();
        let dir = common::tempdir("rv-part-door");
        let mut store = pncad::workspace::Workspace::open(&dir).expect("the store opens");
        let part = Doc::empty_derived("rv-part-door-pin", tol);
        store
            .save_at(
                &part,
                "pin.pncad",
                pncad::workspace::Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                tol,
            )
            .expect("the part stores");
        let mut session = DocSession::inline(Doc::empty_derived("rv-part-door-host", tol), tol);
        let saved = session.perform(SessionOp::Save(dir.join("host.pncad")));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        session.pump();
        let label = pncad::document::Label::new("pin 1".to_owned()).expect("a label");
        let creation = viewer::session::Creation::of(SessionOp::AddInstance { id: part.id() })
            .expect("an add is a creation");
        for op in [
            SessionOp::AddInstance { id: part.id() },
            SessionOp::CreateLabelled { creation, label },
        ] {
            let ids = session.doc().ids().len();
            let steps = session.history().len();
            let outcome = session.perform(op);
            session.pump();
            assert!(
                matches!(outcome.refusal, Some(Refusal::PartHasNoProduct { .. })),
                "refused as the chooser greys it: {:?}",
                outcome.refusal
            );
            assert_eq!(session.doc().ids().len(), ids, "no node");
            assert_eq!(session.history().len(), steps, "no undo entry");
        }
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **An instance's label does not repeat a label the document
    /// already holds**: a part whose stem is a kind word (`Extrude.pncad`)
    /// added to a plate holding `Extrude 1`.
    #[test]
    fn an_instance_label_does_not_repeat_a_label_the_host_holds() {
        let dir = common::tempdir("rv-part-label-kind");
        let _part = part_with_a_product(&dir, &dir.join("Extrude.pncad"));
        let mut plate = started(&dir, "plate");
        extruded(&mut plate, "Add rectangle loop");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        click(&mut plate, "Assemble parts", 0);
        click(&mut plate, "Add part…", 0);
        add_on_row(&mut plate, "Extrude.pncad");
        let doc = plate.session().doc();
        let mut labels: Vec<String> = doc
            .ids()
            .into_iter()
            .filter_map(|id| doc.label(id).map(|label| label.as_str().to_owned()))
            .collect();
        let all = labels.clone();
        labels.sort();
        labels.dedup();
        assert_eq!(labels.len(), all.len(), "no label repeats: {all:?}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **Two parts whose files have the same stem over time get distinct
    /// labels**: `pin.pncad` instanced, renamed away, and a new
    /// `pin.pncad` (another document) instanced beside it.
    #[test]
    fn a_renamed_part_and_its_successor_do_not_share_a_label() {
        let dir = common::tempdir("rv-part-label-rename");
        let _old = part_with_a_product(&dir, &dir.join("pin.pncad"));
        let mut plate = started(&dir, "plate");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        click(&mut plate, "Assemble parts", 0);
        click(&mut plate, "Add part…", 0);
        add_on_row(&mut plate, "pin.pncad");
        std::fs::rename(dir.join("pin.pncad"), dir.join("pin-old.pncad"))
            .expect("the part renames");
        let _new = part_with_a_product(&dir, &dir.join("pin.pncad"));
        click(&mut plate, "Add part…", 0);
        click(&mut plate, "Rescan", 0);
        add_on_row(&mut plate, "pin.pncad");
        let doc = plate.session().doc();
        let labels: Vec<String> = doc
            .ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
            .filter_map(|id| doc.label(id).map(|label| label.as_str().to_owned()))
            .collect();
        assert_eq!(
            labels.len(),
            2,
            "both labelled: {labels:?}\n{}",
            plate.dump()
        );
        assert_ne!(labels[0], labels[1], "distinct labels: {labels:?}");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The standing `product: none` entry does not push the reads row's
    /// controls out of view** in the default window: with a status line
    /// standing (the reads then get half the row), the palette picker
    /// is still on screen beside a fresh body's empty product.
    #[test]
    fn the_empty_product_entry_leaves_the_palette_picker_in_view() {
        let dir = common::tempdir("rv-part-entry-width");
        let mut pin = started(&dir, "pin");
        extruded(&mut pin, "Add circle loop");
        pin.save(&dir.join("pin.pncad")).expect("the pin saves");
        let dump = pin.dump();
        assert!(
            pin.screen()
                .iter()
                .any(|landed| landed.text.starts_with("product: none")),
            "the premise: the entry is drawn: {dump}"
        );
        assert!(
            pin.shows(viewer::theme::Theme::DEFAULT.name),
            "the palette picker is on screen: {dump}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }
}
