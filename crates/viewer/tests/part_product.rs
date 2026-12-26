//! **Whether a document is a part is said before it matters**
//! (`crates/viewer/README.md`), driven through the chrome: a document
//! whose product slot reads nothing is listed by Add part greyed, with
//! its reason and **Open** beside it, and its pick makes no node; the
//! open document is not listed and ids are on hover only; Add part is
//! greyed before the first save; an instance is labelled after its part.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_part_product_coverage_here,
    absent = "coverage of the part chooser's product rule",
);

#[cfg(feature = "app")]
mod driven {
    use std::path::Path;

    use crate::common;
    use pncad::document::Node;
    use viewer::app::drive::{DriveError, Driver};

    const NO_PRODUCT: &str = "pin.pncad has no product: open it and add a body to its product";

    fn started(dir: &Path, label: &str) -> Driver {
        Driver::start(
            dir.join(format!("{label}-prefs.toml")),
            pncad::tolerance::witness(),
        )
        .expect("the app starts")
    }

    /// Click the `nth` painting of `text`, or fail with the screen.
    fn click(driver: &mut Driver, text: &str, nth: usize) {
        if let Err(error) = driver.click(text, nth) {
            panic!("{error}\n{}", driver.dump());
        }
    }

    /// Press `text` though it is greyed, which [`Driver::click`] refuses.
    fn press_greyed(driver: &mut Driver, text: &str) {
        let refused = driver.click(text, 0);
        assert!(
            matches!(refused, Err(DriveError::Disabled { .. })),
            "{text} is greyed: {refused:?}\n{}",
            driver.dump()
        );
        let at = driver.find(text, 0).expect("it is on screen");
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("pressed");
    }

    /// Click the first painting that opens with `prefix`, or fail with
    /// the screen: a control whose words end in a node's tag.
    fn click_opening(driver: &mut Driver, prefix: &str) {
        let text = driver
            .screen()
            .iter()
            .find(|landed| landed.text.starts_with(prefix) && landed.visible().is_some())
            .map(|landed| landed.text.clone())
            .unwrap_or_else(|| panic!("nothing opens with `{prefix}`:\n{}", driver.dump()));
        click(driver, &text, 0);
    }

    /// **A profile with one loop, extruded, through the chrome**: the
    /// pin of exploratory drive 2, or the plate with a rectangle. The
    /// body is left out of the product, as a fresh body lands.
    fn extruded(driver: &mut Driver, loop_button: &str) {
        click(driver, "Add", 0);
        click(driver, "New profile", 0);
        click(driver, loop_button, 0);
        click(driver, "Extrude", 0);
        driver.settle().expect("settles");
    }

    /// The instances the open document holds, by label.
    fn instance_labels(driver: &Driver) -> Vec<Option<String>> {
        let doc = driver.session().doc();
        doc.ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
            .map(|id| doc.label(id).map(|label| label.as_str().to_owned()))
            .collect()
    }

    /// **Exploratory drive 2, replayed**: a pin saved with nothing in
    /// its product, then Add part in a plate beside it. The pin is
    /// listed greyed with its reason in plain view and **Open
    /// pin.pncad**, the plate is not listed, no id is painted, and the
    /// pin's `add` makes no node. Opening the pin, adding its body to
    /// the product and saving makes it a part: the plate's Rescan
    /// offers it, and two picks insert `pin 1` and `pin 2`.
    #[test]
    fn a_pin_saved_with_no_product_is_greyed_with_its_reason_until_it_has_one() {
        let dir = common::tempdir("part-product-drive");
        let asm = dir.join("asm");
        std::fs::create_dir_all(&asm).expect("the folder is creatable");

        let mut pin = started(&dir, "pin");
        extruded(&mut pin, "Add circle loop");
        pin.save(&asm.join("pin.pncad")).expect("the pin saves");
        assert!(
            pin.session().doc().product().is_none(),
            "the premise: the pin's product slot reads nothing"
        );

        let mut plate = started(&dir, "plate");
        extruded(&mut plate, "Add rectangle loop");
        plate
            .save(&asm.join("plate.pncad"))
            .expect("the plate saves");
        click(&mut plate, "Assemble", 0);
        click(&mut plate, "Add part…", 0);
        let dump = plate.dump();
        assert!(plate.shows("pin.pncad"), "the pin is listed: {dump}");
        assert!(
            plate.shows(NO_PRODUCT),
            "its reason is in plain view: {dump}"
        );
        assert!(
            plate.shows("Open pin.pncad"),
            "and the act's door beside it: {dump}"
        );
        assert!(
            !plate.shows("plate.pncad"),
            "the open document is not offered as a part of itself: {dump}"
        );
        let pin_id = pin.session().doc().id().to_string();
        let plate_id = plate.session().doc().id().to_string();
        assert!(
            !dump.contains(&pin_id) && !dump.contains(&plate_id),
            "no document id is painted: {dump}"
        );
        assert!(
            !dump.contains("InstantiatePart") && !dump.contains("Instance 1"),
            "no label is proposed before a part is picked: {dump}"
        );

        let before = plate.session().doc().ids().len();
        press_greyed(&mut plate, "add");
        assert_eq!(
            plate.session().doc().ids().len(),
            before,
            "the greyed pick makes no node: {}",
            plate.dump()
        );
        assert!(instance_labels(&plate).is_empty(), "no instance went in");

        // In the pin: its body into the product, and saved.
        click(&mut pin, "Extrude 1", 0);
        click(
            &mut pin,
            "Place Extrude 1 into the world and add to the product",
            0,
        );
        pin.save(&asm.join("pin.pncad"))
            .expect("the pin saves again");
        assert!(
            pin.session().doc().product().is_some(),
            "the premise: the pin now has a product: {}",
            pin.dump()
        );

        click(&mut plate, "Rescan", 0);
        assert!(
            !plate.shows(NO_PRODUCT),
            "the pin is a part now: {}",
            plate.dump()
        );
        click(&mut plate, "add", 0);
        click(&mut plate, "Assemble", 0);
        click(&mut plate, "Add part…", 0);
        click(&mut plate, "add", 0);
        assert_eq!(
            instance_labels(&plate),
            [Some("pin 1".to_owned()), Some("pin 2".to_owned())],
            "each instance is labelled after its part, counted: {}",
            plate.dump()
        );
        let dump = plate.dump();
        assert!(
            !dump.contains("InstantiatePart") && !dump.contains("failed:"),
            "no Rust identifier and no failure on screen: {dump}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The part's own toolbar says its product, standing**: `product:
    /// none` and what it means while the slot is empty, with the act on
    /// hover, and the feature the product reads once a body is added.
    #[test]
    fn the_toolbar_says_the_product_before_another_document_adds_it() {
        const NONE: &str =
            "product: none — this document exports nothing and cannot be added as a part";
        let dir = common::tempdir("part-product-entry");
        let mut pin = started(&dir, "pin");
        extruded(&mut pin, "Add circle loop");
        assert!(pin.shows(NONE), "an empty product is said: {}", pin.dump());
        pin.hover(NONE, 0).expect("the entry is drawn");
        assert!(
            pin.dump()
                .contains("select a body and add it to the product"),
            "its hover says where the act is: {}",
            pin.dump()
        );

        click(&mut pin, "Extrude 1", 0);
        click(
            &mut pin,
            "Place Extrude 1 into the world and add to the product",
            0,
        );
        let dump = pin.dump();
        assert!(!pin.shows(NONE), "{dump}");
        assert!(
            pin.screen()
                .iter()
                .any(|landed| landed.text.starts_with("product: ")
                    && landed.text.contains("Extrude 1")
                    && landed.visible().is_some()),
            "the product names the feature it reads: {dump}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **While the product is broken the red badge stands in the
    /// entry's place, and once it is mended the entry is back**: the
    /// plate's product copy deleted past the app (a stranded slot), then
    /// its extrude added to the product again through the chrome. Goes
    /// red if the toolbar draws both, or neither.
    #[test]
    fn a_broken_product_shows_the_red_badge_in_the_entrys_place_until_mended() {
        let tol = pncad::tolerance::witness();
        let dir = common::tempdir("part-product-broken");
        let (plate, extrude) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        let product = plate.product().expect("the plate has a product");
        let copy = plate.operation_of(product).expect("the product is a copy");
        let (stranded, _) = common::edited(
            &plate,
            pncad::document::DocEdit::DeleteNode { id: copy },
            tol,
        );
        // Opened from its file: a document whose product refuses is not
        // one the app starts on.
        let path = dir.join("plate.pncad");
        pncad::workspace::Workspace::open(&dir)
            .expect("the store opens")
            .save_at(
                &stranded,
                &path,
                pncad::workspace::Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                tol,
            )
            .expect("the plate stores");
        let mut driver = started(&dir, "broken");
        driver.open(&path).expect("the plate opens");
        let entries = |driver: &Driver| -> Vec<String> {
            driver
                .screen()
                .iter()
                .filter(|landed| landed.text.starts_with("product: ") && landed.visible().is_some())
                .map(|landed| landed.text.clone())
                .collect()
        };
        let broken = entries(&driver);
        assert_eq!(
            broken.len(),
            1,
            "one product line on the toolbar: {}",
            driver.dump()
        );
        assert!(
            broken[0].contains("gone"),
            "and it is the red badge's: {broken:?}"
        );

        let tag = viewer::nodes::said(&pncad::document::sentence!(
            pncad::document::Speaker::of(driver.session().doc()).node(extrude)
        ));
        click(&mut driver, &tag, 0);
        click(
            &mut driver,
            "Place Extrude into the world and add to the product",
            0,
        );
        let mended = entries(&driver);
        assert_eq!(
            mended.len(),
            1,
            "one product line on the toolbar: {}",
            driver.dump()
        );
        assert!(
            !mended[0].contains("gone") && mended[0].contains(&tag),
            "the standing entry names the extrude: {mended:?}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The no-product row's Open opens that document**, in place of
    /// the one the chooser was drawn over.
    #[test]
    fn the_greyed_rows_open_opens_the_part() {
        let dir = common::tempdir("part-product-open");
        let mut pin = started(&dir, "pin");
        extruded(&mut pin, "Add circle loop");
        pin.save(&dir.join("pin.pncad")).expect("the pin saves");
        let pin_id = pin.session().doc().id();

        let mut plate = started(&dir, "plate");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        click(&mut plate, "Assemble", 0);
        click(&mut plate, "Add part…", 0);
        click(&mut plate, "Open pin.pncad", 0);
        assert_eq!(
            plate.session().doc().id(),
            pin_id,
            "the pin is the open document: {}",
            plate.dump()
        );
        assert_eq!(
            plate.session().path(),
            Some(dir.join("pin.pncad").as_path()),
            "opened from its file"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **Accept updated version is refused onto a version with no
    /// product**, with the chooser's refusal, and the instance stays on
    /// the version that has one.
    #[test]
    fn an_accept_onto_a_version_with_no_product_is_refused() {
        let dir = common::tempdir("part-product-accept");
        let mut pin = started(&dir, "pin");
        extruded(&mut pin, "Add circle loop");
        click(&mut pin, "Extrude 1", 0);
        click(
            &mut pin,
            "Place Extrude 1 into the world and add to the product",
            0,
        );
        pin.save(&dir.join("pin.pncad")).expect("the pin saves");

        let mut plate = started(&dir, "plate");
        plate
            .save(&dir.join("plate.pncad"))
            .expect("the plate saves");
        click(&mut plate, "Assemble", 0);
        click(&mut plate, "Add part…", 0);
        click(&mut plate, "add", 0);
        let pinned = |driver: &Driver| {
            let doc = driver.session().doc();
            doc.ids()
                .into_iter()
                .find_map(|id| match doc.node(id) {
                    Some(Node::InstantiatePart { doc_ref, .. }) => Some(*doc_ref),
                    _ => None,
                })
                .expect("the instance went in")
        };
        let before = pinned(&plate);

        // The copy the product reads, picked where it is drawn.
        let middle = pin.in_viewport(0.5, 0.5).expect("the viewport is drawn");
        pin.click_at(
            middle,
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            1,
        )
        .expect("the pick settles");
        click(&mut pin, "Take out of the product", 0);
        pin.save(&dir.join("pin.pncad"))
            .expect("the pin saves again");
        assert!(pin.session().doc().product().is_none(), "the premise");

        click(&mut plate, "Assemble", 0);
        click(&mut plate, "Add part…", 0);
        click(&mut plate, "Cancel", 0);
        click_opening(&mut plate, "pin 1");
        click_opening(&mut plate, "Accept updated version");
        assert_eq!(
            pinned(&plate),
            before,
            "the instance stays on the version with a product: {}",
            plate.dump()
        );
        assert!(
            plate.dump().contains(NO_PRODUCT),
            "the accept is refused with the chooser's refusal: {}",
            plate.dump()
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The host says a part's empty product as the part's**: an
    /// instance pinned to a version with no product (the API can still
    /// make one) fails with the act in the part.
    #[test]
    fn a_hosts_instance_of_an_empty_product_points_at_the_part() {
        let tol = pncad::tolerance::witness();
        let dir = common::tempdir("part-product-host");
        let mut store = pncad::workspace::Workspace::open(&dir).expect("the store opens");
        let part = pncad::document::Doc::empty_derived("part-product-host-pin", tol);
        let store_at = |store: &mut pncad::workspace::Workspace, doc, name: &str| {
            store
                .save_at(
                    doc,
                    name,
                    pncad::workspace::Replaces::Overwrite,
                    &[],
                    pncad::workspace::Missing::Refuse,
                    tol,
                )
                .expect("the document stores")
        };
        store_at(&mut store, &part, "pin.pncad");
        let mut host = pncad::document::Doc::empty_derived("part-product-host", tol);
        common::insert_into(
            &mut host,
            crate::fixture::mated_instance(pncad::document::DocRef {
                id: part.id(),
                pin: pncad::document::content_pin(&part, tol).expect("the pin computes"),
            }),
            tol,
        );
        let path = store_at(&mut store, &host, "host.pncad");

        let mut driver = started(&dir, "host");
        driver.open(&path).expect("the host opens");
        // The instance's row, by the file it names.
        let row = driver
            .screen()
            .iter()
            .find(|landed| landed.text.ends_with("— pin.pncad"))
            .map(|landed| landed.text.clone())
            .unwrap_or_else(|| panic!("the instance's row:\n{}", driver.dump()));
        click(&mut driver, &row, 0);
        let dump = driver.dump().replace('⏎', " ");
        assert!(
            dump.contains(
                "the part has no product. Recourse: open the part and add a body to its product"
            ),
            "{dump}"
        );
        assert!(
            !dump.contains("set the product to a body in the world"),
            "the part's own recourse is not said as the host's: {dump}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **Before the first save, Add part… is greyed with its reason**:
    /// a click opens nothing, and the hover says where parts come from.
    #[test]
    fn add_part_is_greyed_before_the_first_save() {
        let dir = common::tempdir("part-product-unsaved");
        let mut driver = started(&dir, "unsaved");
        click(&mut driver, "Assemble", 0);
        press_greyed(&mut driver, "Add part…");
        assert!(
            !driver.shows("Rescan"),
            "the chooser did not open: {}",
            driver.dump()
        );
        click(&mut driver, "Assemble", 0);
        driver.hover("Add part…", 0).expect("the door is drawn");
        assert!(
            driver
                .shows("parts are added from the folder this document is saved in: save it first"),
            "the hover says why: {}",
            driver.dump()
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }
}

/// **The entry names each body once and is bounded**: a body the
/// product reads two copies of is said once with its count, and past
/// `PRODUCT_NAMED` bodies the rest are counted, the whole list on
/// hover.
#[test]
fn the_product_entry_counts_copies_and_bounds_its_list() {
    use viewer::session::{DocSession, SessionOp};
    let tol = pncad::geom_core::Tol::witness();
    let (part, block, boss) = viewer::test_support::boss_on_block("frame-entry-copies", tol);
    // A second copy of the block, placed in the world beside the one
    // the product reads.
    let (part, second) = viewer::test_support::inserted(
        &part,
        pncad::document::Node::place(
            pncad::document::BodyRead::plain(pncad::document::Operand::from(block)),
            pncad::document::Operand::Var(pncad::document::VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let mut session = DocSession::inline(part, tol);
    session.pump();
    for node in [second, boss] {
        let added = session.perform(SessionOp::AddToProduct { node, body: None });
        assert!(added.refusal.is_none(), "{:?}", added.refusal);
        session.pump();
    }
    let doc = session.committed_doc();
    let by = pncad::document::Speaker::of(doc);
    let [block, boss] =
        [block, boss].map(|node| viewer::nodes::said(&pncad::document::sentence!(by.node(node))));
    assert_eq!(
        viewer::frame::product_entry(doc, false)
            .expect("a product")
            .label(),
        format!("product: {block} ×2, {boss}"),
        "two copies of the block, said once with their count"
    );

    let mut session = DocSession::inline(
        pncad::document::Doc::empty_derived("frame-entry-many", tol),
        tol,
    );
    let mut made = Vec::new();
    for k in 0..5 {
        let profile = session
            .perform(SessionOp::AddProfile {
                loops: vec![
                    pncad::document::LoopProgram::circle(0.01 * f64::from(k), 0.0, 0.002)
                        .expect("a circle")
                        .into(),
                ],
            })
            .made
            .expect("a profile");
        session.pump();
        // Labelled, so the five read apart: an unlabelled node is said
        // by its kind alone (GUI-DESIGN G4).
        let creation = viewer::session::Creation::of(SessionOp::AddExtrude {
            profile,
            distance: viewer::test_support::len(0.001),
        })
        .expect("an extrude is a creation");
        let label = pncad::document::Label::new(format!("body {k}")).expect("a label");
        let extrude = session
            .perform(SessionOp::CreateLabelled { creation, label })
            .made
            .expect("an extrude");
        session.pump();
        let added = session.perform(SessionOp::AddToProduct {
            node: extrude,
            body: None,
        });
        assert!(added.refusal.is_none(), "{:?}", added.refusal);
        session.pump();
        made.push(extrude);
    }
    let doc = session.committed_doc();
    let entry = viewer::frame::product_entry(doc, false).expect("a product");
    let by = pncad::document::Speaker::of(doc);
    assert!(
        entry.label().ends_with(" and 2 more"),
        "five bodies, three named: {}",
        entry.label()
    );
    let last = viewer::nodes::said(&pncad::document::sentence!(by.node(made[4])));
    assert!(
        !entry.label().contains(&last)
            && entry.detail().is_some_and(|detail| detail.contains(&last)),
        "the rest on hover: {:?}",
        entry.detail()
    );
}

/// **A split's two halves are two bodies, not two copies of one**: a
/// product reading both halves names each as the document says it, and
/// counts neither twice. Red where the entry counts by the node the
/// halves come from (`Split ×2`).
#[test]
fn the_product_entry_names_a_splits_two_halves_as_two_bodies() {
    use viewer::session::{DocSession, SessionOp};
    let tol = pncad::geom_core::Tol::witness();
    let mut session = DocSession::inline(
        pncad::document::Doc::empty_derived("entry-split-halves", tol),
        tol,
    );
    let target = crate::common::xy_box_in(&mut session, [0.01; 3]);
    let plane = crate::common::cut_across(&session, target, 0.005);
    let split = crate::common::session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: target.into(),
            plane,
        },
    );
    let doc = session.committed_doc().clone();
    // Each half's copy placed in the world, and the product the world's
    // copies.
    let (doc, _) =
        crate::common::placed_read(&doc, pncad::document::Operand::output(split, 0), tol);
    let (doc, _) =
        crate::common::placed_read(&doc, pncad::document::Operand::output(split, 1), tol);
    let doc = &doc;
    let label = viewer::frame::product_entry(doc, false)
        .expect("a product")
        .label();
    let by = pncad::document::Speaker::of(doc);
    let halves: Vec<String> = (0..2)
        .map(|port| {
            let var = doc.output(split, port).expect("a split's half");
            viewer::nodes::said(&by.output(var))
        })
        .collect();
    assert_ne!(halves[0], halves[1], "the premise: the halves read apart");
    assert_eq!(
        label,
        format!("product: {}, {}", halves[0], halves[1]),
        "each half named once, as the document says it"
    );
    assert!(!label.contains('×'), "no half counted as a copy: {label}");
}
