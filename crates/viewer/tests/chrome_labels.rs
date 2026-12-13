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

    /// The name New… gives a document, through its one door.
    fn named(typed: &str) -> Backing {
        Backing::Named(Refusal::new_document_name(typed).expect("one file's name"))
    }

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
            document_name(&named("plate")),
            "plate",
            "an unsaved document New… named shows that name"
        );
        assert_eq!(
            document_name(&named("bracket.pncad")),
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
            save_as_file_name(&named("plate")),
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
            save_as_file_name(&named(&format!("bracket.{extension}"))),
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
            ("..pncad", FileNameFault::Dots),
            (".pncad", FileNameFault::Dots),
            (".hidden", FileNameFault::LeadingDot),
            ("COM\u{b9}", FileNameFault::Reserved),
            ("lpt\u{b3}.txt", FileNameFault::Reserved),
            ("COM0", FileNameFault::Reserved),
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
        let longest = "a".repeat(255 - 1 - pncad::workspace::DOC_EXTENSION.len());
        let too_long = format!("{longest}a");
        assert!(
            matches!(
                Refusal::new_document_name(&too_long),
                Err(Refusal::NotAFileName(FileNameFault::TooLong))
            ),
            "255 bytes once Save As… adds the extension, and one more"
        );
        for typed in [
            " plate ",
            "console",
            "com10",
            "COM0x",
            "a.b",
            "bracket.pncad",
            longest.as_str(),
        ] {
            assert!(
                Refusal::new_document_name(typed).is_ok(),
                "{typed:?} is one file's name"
            );
        }
    }

    /// The naming rules as the lane states them: a doubled extension,
    /// a device name with an extension or a space before it.
    #[test]
    fn names_as_the_lane_states_them() {
        assert_eq!(document_name(&named("a.pncad.pncad")), "a.pncad");
        assert_eq!(
            document_name(&Backing::File(PathBuf::from("/d/a.pncad.pncad"))),
            "a.pncad",
            "and the same once saved at what Save As offers"
        );
        assert_eq!(
            save_as_file_name(&named("a.pncad.pncad")),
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
        for passes in ["console", "COM0x"] {
            assert!(Refusal::new_document_name(passes).is_ok(), "{passes:?}");
        }
        // Round 3 refuses what round 2 let through here: a leading dot
        // (a hidden file) and a name that is only dots once the
        // extension is off (`..pncad` read as `.`).
        for refused in [".x", "..pncad"] {
            assert!(Refusal::new_document_name(refused).is_err(), "{refused:?}");
        }
    }

    /// Names that are not one file's name on every system: the
    /// superscript device names and an overlong name.
    #[test]
    fn names_that_pass_and_are_not_one_files_on_every_system() {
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
