//! **What the chrome calls things.**
//!
//! Two of the names a user reads are pure functions of state rather
//! than pixels, so they are pinned here: the toolbar's name for the
//! open document, and the initial layout's shape. Wording that lives
//! inside widget calls is held where it is drawn, by the headless
//! harnesses in `app.rs`'s tests (`toolbar_row`, `Toolbar`) and
//! `pane/view.rs`'s key-event rows, not here; this suite claims only
//! the two names above.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_chrome_coverage_here,
    absent = "coverage of the chrome's labels",
);

#[cfg(feature = "app")]
mod chrome {
    use std::path::Path;

    use viewer::app::{Pane, document_name, initial_layout, model_stack};

    #[test]
    fn the_toolbar_names_the_open_document_not_the_program() {
        assert_eq!(
            document_name(Some(Path::new("/tmp/gallery/diefillet.pncad"))),
            "diefillet",
            "the file stem, without the directory or the extension"
        );
        assert_eq!(
            document_name(None),
            "untitled",
            "a document with no path of its own still has a name to show"
        );
        // A path that is all directory has no stem; the label must still
        // say something rather than come up empty.
        assert_eq!(document_name(Some(Path::new("/"))), "untitled");
    }

    #[test]
    fn the_starting_layout_stacks_features_over_properties() {
        let tree = initial_layout();
        for pane in [
            Pane::Viewport,
            Pane::Features,
            Pane::Graph,
            Pane::Properties,
            Pane::View,
        ] {
            assert!(tree.tiles.find_pane(&pane).is_some(), "{pane:?} has a tile");
        }
        // Features and Properties share one container — the tile the
        // `Model` tab title and the content-driven split both key off.
        assert!(
            model_stack(&tree.tiles).is_some(),
            "the starting layout stacks the two panes the user reads together"
        );
    }
}
