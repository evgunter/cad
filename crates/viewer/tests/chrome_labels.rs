//! **What the chrome calls things.**
//!
//! Three of the names a user reads are pure functions of state rather
//! than pixels, so they are pinned here: the toolbar's name for the
//! open document, the file name Save As… offers, and the initial
//! layout's shape. Wording that lives
//! inside widget calls is held where it is drawn, by the headless
//! harnesses in `app.rs`'s tests (`toolbar_row`, `Toolbar`) and
//! `pane/view.rs`'s key-event rows, not here; this suite claims only
//! the three names above.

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

    use viewer::app::{Pane, document_name, initial_layout, model_stack, save_as_file_name};
    use viewer::session::Refusal;

    #[test]
    fn the_toolbar_names_the_open_document_not_the_program() {
        assert_eq!(
            document_name(
                Some(Path::new("/tmp/gallery/diefillet.pncad")),
                Some("plate")
            ),
            "diefillet",
            "the file stem, without the directory or the extension, over a name typed at New…"
        );
        assert_eq!(
            document_name(None, Some("plate")),
            "plate",
            "an unsaved document New… named shows that name"
        );
        assert_eq!(
            document_name(None, None),
            "untitled",
            "a document with no path of its own still has a name to show"
        );
        // A path that is all directory has no stem; the label must still
        // say something rather than come up empty.
        assert_eq!(document_name(Some(Path::new("/")), None), "untitled");
    }

    #[test]
    fn save_as_offers_the_saved_file_or_the_name_typed_at_new() {
        let extension = pncad::workspace::DOC_EXTENSION;
        assert_eq!(
            save_as_file_name(None, Some("plate")),
            Some(format!("plate.{extension}")),
            "an unsaved document New… named offers that name"
        );
        assert_eq!(
            save_as_file_name(Some(Path::new("/tmp/die.pncad")), Some("plate")),
            Some("die.pncad".to_owned()),
            "a saved document offers its own file"
        );
        assert_eq!(save_as_file_name(None, None), None, "nothing to offer");
        assert_eq!(
            save_as_file_name(None, Some(&format!("bracket.{extension}"))),
            Some(format!("bracket.{extension}")),
            "a name typed with the extension is offered as itself"
        );
    }

    /// **A name New… cannot offer as one file is refused at the form**,
    /// with its reason, the way a blank one is.
    #[test]
    fn a_name_that_is_not_one_file_name_is_refused_at_new() {
        for typed in ["a/b", "a\\b"] {
            assert!(
                matches!(
                    Refusal::new_document_name(typed),
                    Err(Refusal::NotAFileName)
                ),
                "{typed:?} names a path, not a file"
            );
        }
        assert!(
            matches!(Refusal::new_document_name(" plate "), Ok("plate")),
            "a file name passes, trimmed"
        );
    }

    #[test]
    fn the_starting_layout_stacks_the_graph_over_properties() {
        let tree = initial_layout();
        for pane in [Pane::Viewport, Pane::Graph, Pane::Properties, Pane::View] {
            assert!(tree.tiles.find_pane(&pane).is_some(), "{pane:?} has a tile");
        }
        // The graph and Properties share one container — the tile the
        // `Model` tab title keys off.
        assert!(
            model_stack(&tree.tiles).is_some(),
            "the starting layout stacks the two panes the user reads together"
        );
    }
}
