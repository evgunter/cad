//! **A document that holds an import is shown** (DESIGN
//! `[import.document]`): its body is drawn and picked like any other, a
//! file that does not read says so at its node, and nothing panics on
//! either.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_imported_body_is_shown_here,
    absent = "coverage of the app over a document that holds an import",
);

#[cfg(feature = "app")]
mod driven {
    use crate::{common, fixture};
    use pncad::document::{
        Doc, ImportFile, ImportUncertainty, Node, ProfileDoc, RecipeNodeId, save,
    };
    use pncad::geom_core::Tol;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    const CUBE: &[u8] = include_bytes!("../../step-export/tests/fixtures/cube.step");

    /// A document that holds an import of `file` and nothing else.
    fn importing(file: &[u8]) -> (ProfileDoc, RecipeNodeId) {
        fixture::insert(
            Doc::empty_derived("imported", Tol::witness()),
            Node::Import {
                file: ImportFile::new(file),
                uncertainty: ImportUncertainty::Declared,
                id: None,
            },
        )
    }

    fn opened(label: &str, doc: &ProfileDoc) -> Driver {
        let tol = Tol::witness();
        let dir = common::tempdir(label);
        let file = dir.join("imported.pncad");
        std::fs::write(&file, save(doc, tol).expect("saves")).expect("writes");
        let mut driver = Driver::start(dir.join("prefs.toml"), tol).expect("the app starts");
        driver.open(&file).expect("opens");
        driver.settle().expect("settles");
        driver
    }

    #[test]
    fn an_imported_body_is_drawn_and_its_face_picked() {
        let (doc, part) = importing(CUBE);
        let mut driver = opened("import-drawn", &doc);
        driver.select(part).expect("selected");
        driver.settle().expect("settles");
        let at = driver.in_viewport(0.5, 0.5).expect("the viewport");
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicks");
        driver.settle().expect("settles");
        let Selection::Face(face) = driver.session().selection() else {
            panic!("a face: {:?}", driver.session().selection())
        };
        assert_eq!(face.name.node, part);
        // The cube's face toward the camera, by the file's own number.
        assert!(
            driver.shows("the file's face #102 of Import"),
            "{}",
            driver.dump()
        );
    }

    #[test]
    fn a_file_that_does_not_read_says_so_at_its_node() {
        let (doc, part) = importing(b"not a STEP file");
        let mut driver = opened("import-refused", &doc);
        driver.select(part).expect("selected");
        driver.settle().expect("settles");
        assert!(
            driver.shows(
                "Import failed: the file does not import: line 1: expected the 'ISO-10303-21;' \
                 exchange-file magic"
            ),
            "{}",
            driver.dump()
        );
    }
}
