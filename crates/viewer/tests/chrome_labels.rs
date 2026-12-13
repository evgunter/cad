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
    use std::path::PathBuf;

    use viewer::app::{Pane, document_name, initial_layout, model_stack, save_as_file_name};
    use viewer::session::{Backing, FileNameFault, Refusal};

    #[test]
    fn the_toolbar_names_the_open_document_not_the_program() {
        assert_eq!(
            document_name(&Backing::File(PathBuf::from(
                "/tmp/gallery/diefillet.pncad"
            ))),
            "diefillet",
            "the file stem, without the directory or the extension"
        );
        assert_eq!(
            document_name(&Backing::Named("plate".to_owned())),
            "plate",
            "an unsaved document New… named shows that name"
        );
        assert_eq!(
            document_name(&Backing::Named("bracket.pncad".to_owned())),
            "bracket",
            "a name typed with the extension reads as it will once saved"
        );
        assert_eq!(
            document_name(&Backing::Untitled),
            "untitled",
            "a document with no path of its own still has a name to show"
        );
        // A path that is all directory has no stem; the label must still
        // say something rather than come up empty.
        assert_eq!(
            document_name(&Backing::File(PathBuf::from("/"))),
            "untitled"
        );
    }

    #[test]
    fn save_as_offers_the_saved_file_or_the_name_typed_at_new() {
        let extension = pncad::workspace::DOC_EXTENSION;
        assert_eq!(
            save_as_file_name(&Backing::Named("plate".to_owned())),
            Some(format!("plate.{extension}")),
            "an unsaved document New… named offers that name"
        );
        assert_eq!(
            save_as_file_name(&Backing::File(PathBuf::from("/tmp/die.pncad"))),
            Some("die.pncad".to_owned()),
            "a saved document offers its own file"
        );
        assert_eq!(
            save_as_file_name(&Backing::Untitled),
            None,
            "nothing to offer"
        );
        assert_eq!(
            save_as_file_name(&Backing::Named(format!("bracket.{extension}"))),
            Some(format!("bracket.{extension}")),
            "a name typed with the extension is offered as itself"
        );
    }

    /// **A name New… cannot offer as one file is refused at the form**,
    /// with its reason, the way a blank one is: one file's name on every
    /// system the document may travel to.
    #[test]
    fn a_name_that_is_not_one_file_name_is_refused_at_new() {
        let faults = [
            ("a/b", FileNameFault::Separator),
            ("a\\b", FileNameFault::Separator),
            (".", FileNameFault::Dots),
            ("..", FileNameFault::Dots),
            ("CON", FileNameFault::Reserved),
            ("nul.txt", FileNameFault::Reserved),
            ("com1", FileNameFault::Reserved),
            ("LPT9", FileNameFault::Reserved),
            ("a<b", FileNameFault::Character('<')),
            ("a?", FileNameFault::Character('?')),
            ("a:b", FileNameFault::Character(':')),
            ("tab\there", FileNameFault::Character('\t')),
            ("plate.", FileNameFault::TrailingDot),
        ];
        for (typed, fault) in faults {
            match Refusal::new_document_name(typed) {
                Err(Refusal::NotAFileName(found)) => {
                    assert_eq!(found, fault, "{typed:?}");
                    assert!(
                        !Refusal::NotAFileName(found).to_string().is_empty(),
                        "{typed:?} is refused in words"
                    );
                }
                other => panic!("{typed:?} is refused as {fault:?}, not {other:?}"),
            }
        }
        for typed in [" plate ", "console", "com10", "a.b", "bracket.pncad"] {
            assert!(
                Refusal::new_document_name(typed).is_ok(),
                "{typed:?} is one file's name"
            );
        }
    }

    /// REVIEW (9146 delta 2), claims 3 and 4: as the lane states them.
    #[test]
    fn rev_names_as_the_lane_states_them() {
        assert_eq!(
            document_name(&Backing::Named("a.pncad.pncad".to_owned())),
            "a.pncad"
        );
        assert_eq!(
            document_name(&Backing::File(PathBuf::from("/d/a.pncad.pncad"))),
            "a.pncad",
            "and the same once saved at what Save As offers"
        );
        assert_eq!(
            save_as_file_name(&Backing::Named("a.pncad.pncad".to_owned())),
            Some("a.pncad.pncad".to_owned())
        );
        assert!(matches!(
            Refusal::new_document_name("con.txt"),
            Err(Refusal::NotAFileName(FileNameFault::Reserved))
        ));
        assert!(matches!(
            Refusal::new_document_name("CON .txt"),
            Err(Refusal::NotAFileName(FileNameFault::Reserved))
        ));
        for passes in ["console", ".x", "..pncad", "COM0x"] {
            assert!(Refusal::new_document_name(passes).is_ok(), "{passes:?}");
        }
        // `..pncad` passes, and reads as `.` before and after a save.
        assert_eq!(document_name(&Backing::Named("..pncad".to_owned())), ".");
    }

    /// REVIEW (9146 delta 2): names that are not one file's name on
    /// every system, which pass at head (each a nit).
    #[test]
    fn rev_names_that_pass_and_are_not_one_files_on_every_system() {
        let long = "a".repeat(300);
        let passing: Vec<String> = ["COM\u{b9}", "LPT\u{b2}", long.as_str()]
            .into_iter()
            .filter(|typed| Refusal::new_document_name(typed).is_ok())
            .map(|typed| typed.chars().take(8).collect())
            .collect();
        assert!(passing.is_empty(), "these pass: {passing:?}");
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
