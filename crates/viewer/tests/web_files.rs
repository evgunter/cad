//! **Files in a build with no filesystem** (`viewer::page`): what a
//! browser is handed to download is the file a save writes, a chosen
//! file opens as the document it holds, and work no file holds is asked
//! about before a chosen file replaces it.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common::{self, asm};

use pncad::document::Doc;
use pncad::geom_core::Tol;
use viewer::docio;
use viewer::page::HandedFile;
use viewer::platform::Folders;
use viewer::session::{DocSession, Kept, OpOutcome, Refusal, SessionOp, no_document_directory};
use viewer::tree::RowStatus;

/// A file as a browser hands it over.
fn handed(name: &str, bytes: &[u8]) -> HandedFile {
    HandedFile {
        name: name.to_owned(),
        bytes: Ok(bytes.into()),
    }
}

/// Open… over `session`, given the file `name` holding `bytes`.
fn open(session: &mut DocSession, name: &str, bytes: &[u8]) -> Result<OpOutcome, Box<Refusal>> {
    let read = session
        .read_handed(&handed(name, bytes))
        .map_err(Box::new)?;
    Ok(session.perform(SessionOp::OpenHanded(read)))
}

/// **A download is the file, whole**: byte for byte what a save writes,
/// and a session it is handed to holds the same document, whose own
/// file is the same bytes again. Over an authored document, one with
/// written units, and an assembly whose parts are other files.
#[test]
fn a_download_is_the_bytes_a_save_writes_and_opens_as_the_same_document() {
    let tol = Tol::witness();
    let dir = common::tempdir("web-round-trip");
    let bench = asm::bench("web-round-trip-asm", tol);
    let ring = pncad::document::load(&common::gallery_ring_at(tol), tol).expect("the ring loads");
    for (name, doc) in [
        ("plate", common::parametric_plate(tol).0),
        ("ring", ring),
        (
            "assembly",
            asm::open_bench(&bench, tol).committed_doc().clone(),
        ),
        (
            "empty",
            Doc::empty(pncad::document::DocumentId::derive("web-empty"), tol),
        ),
    ] {
        let text = DocSession::inline(doc.clone(), tol)
            .document_text()
            .expect("the document saves");

        let path = dir.join(format!("{name}.pncad"));
        let mut saver = DocSession::inline(doc.clone(), tol);
        // The parts of a document in no folder are held nowhere, so the
        // save says to write it anyway; the head is the same either way.
        let saved = saver.perform(SessionOp::SaveAnyway(
            viewer::session::SaveAct::Save,
            path.clone(),
        ));
        assert!(saved.refusal.is_none(), "{name}: {:?}", saved.refusal);
        assert_eq!(
            std::fs::read_to_string(&path).expect("the saved file reads"),
            text,
            "{name}: a download holds the bytes a save writes"
        );

        let mut session = DocSession::inline(common::parametric_plate(tol).0, tol);
        let opened =
            open(&mut session, &format!("{name}.pncad"), text.as_bytes()).expect("it reads");
        assert!(opened.refusal.is_none(), "{name}: {:?}", opened.refusal);
        assert_eq!(session.committed_doc(), &doc, "{name}: the same document");
        assert_eq!(
            session.document_text().expect("saves again"),
            text,
            "{name}: and the same file"
        );
        assert!(session.path().is_none(), "{name}: no path is behind it");
        assert_eq!(session.kept(), Kept::File, "{name}: as it stands");
    }
}

/// **A handed-over document has no folder, whatever was open before
/// it**: what Add part… lists is not the folder of the document it
/// replaced.
#[test]
fn a_handed_document_does_not_read_the_last_ones_folder() {
    let tol = Tol::witness();
    let bench = asm::bench("web-folder-left", tol);
    let mut session = asm::open_bench(&bench, tol);
    assert!(session.store_read().dir().is_some(), "the premise");
    let text = session.document_text().expect("saves");
    open(&mut session, "assembly.pncad", text.as_bytes()).expect("it reads");
    assert!(session.store_read().dir().is_none());
}

/// **A file that is no document is refused in the words Open… refuses
/// it with from a folder**, and the session is left as it was, its
/// history included.
#[test]
fn a_damaged_file_is_refused_in_the_native_words_and_loses_nothing() {
    let tol = Tol::witness();
    let dir = common::tempdir("web-damaged");
    let (doc, ..) = common::parametric_plate(tol);
    let text = docio::text(&doc, tol).expect("saves");
    let other_id = pncad::document::DocumentId::derive("web-another").to_string();
    let mut session = DocSession::inline(doc.clone(), tol);
    session.perform(SessionOp::SetVariable {
        var: common::thickness_var(&doc),
        value: viewer::props::SlotValue::Continuous(0.020),
    });
    let (before, states) = (session.committed_doc().clone(), session.history().len());
    assert_eq!(states, 2, "the premise: an edit to lose");
    for (what, bytes) in [
        ("empty", Vec::new()),
        ("not a document", b"not a document".to_vec()),
        ("not text", vec![0xff, 0xfe, 0x00, 0x9f]),
        ("cut short", text.as_bytes()[..text.len() / 2].to_vec()),
        (
            "another document's id line",
            text.replacen(&doc.id().to_string(), &other_id, 1)
                .into_bytes(),
        ),
        (
            "nested without end",
            format!("id: {}\n{}", doc.id(), "[".repeat(1_000_000)).into_bytes(),
        ),
    ] {
        let path = dir.join("damaged.pncad");
        std::fs::write(&path, &bytes).expect("the fixture is writable");
        let native = DocSession::inline(doc.clone(), tol)
            .perform(SessionOp::Open(path))
            .refusal
            .unwrap_or_else(|| panic!("{what}: the native build refuses it"));
        let refused = open(&mut session, "damaged.pncad", &bytes)
            .err()
            .unwrap_or_else(|| panic!("{what}: refused"));
        assert_eq!(refused.to_string(), native.to_string(), "{what}");
        assert_eq!(session.committed_doc(), &before, "{what}: still open");
        assert_eq!(session.history().len(), states, "{what}: still undoable");
    }
    let unread = session.read_handed(&HandedFile {
        name: "gone.pncad".to_owned(),
        bytes: Err("the file moved".to_owned()),
    });
    assert_eq!(
        unread.expect_err("refused").to_string(),
        "cannot read the file: the file moved"
    );
    assert_eq!(session.committed_doc(), &before);
}

/// **Who holds the document as it stands**: nobody has to at the start,
/// nobody does after an edit, the browser once it was handed over, a
/// file once the person was asked to look for it, and nobody again at
/// an undo past what was handed over. A second download is asked about
/// afresh, and a replaced document takes the last one's download with
/// it.
#[test]
fn a_document_is_held_by_whoever_has_its_last_change() {
    let tol = Tol::witness();
    let (doc, ..) = common::parametric_plate(tol);
    let var = common::thickness_var(&doc);
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.kept(), Kept::Untouched, "nothing has been done");
    session.perform(SessionOp::SetVariable {
        var,
        value: viewer::props::SlotValue::Continuous(0.020),
    });
    assert_eq!(session.kept(), Kept::Nowhere, "an edit no file holds");
    session.handed_over();
    assert_eq!(session.kept(), Kept::Handed, "only the download holds it");
    session.perform(SessionOp::Undo);
    assert_eq!(
        session.kept(),
        Kept::Nowhere,
        "the download holds another state"
    );
    session.perform(SessionOp::Redo);
    assert_eq!(session.kept(), Kept::Handed, "and this one again");
    session.download_asked_about();
    assert_eq!(session.kept(), Kept::File, "the person has looked");
    session.handed_over();
    assert_eq!(session.kept(), Kept::Handed, "another download");
    session.perform(SessionOp::NewDocument {
        name: "fresh".to_owned(),
    });
    assert_eq!(
        session.kept(),
        Kept::Untouched,
        "a new document holds nothing yet"
    );
}

/// **A part a browser cannot find is refused in words a browser can act
/// on**: neither sentence sends a person to a save beside its parts,
/// which only a folder has room for, and each names the build that has
/// one. The desktop's words stay its own.
#[test]
fn a_part_with_no_folder_to_be_in_says_so_in_the_browsers_words() {
    let browser = docio::no_file(Folders::None);
    let problems = test_utils::refusal::problems("Part/Unresolved(NoFile)", &browser, &[], false);
    assert!(problems.is_empty(), "{problems:?}");
    let desktop = docio::no_file(Folders::OnDisk);
    assert!(desktop.contains("save it beside its parts"), "{desktop}");
    assert!(no_document_directory(Folders::OnDisk).contains("save the document first"));
    for said in [browser.as_str(), no_document_directory(Folders::None)] {
        assert!(said.contains("browser"), "{said}");
        assert!(said.contains("desktop viewer"), "{said}");
        assert!(!said.contains("save it beside its parts"), "{said}");
        assert!(!said.contains("save the document first"), "{said}");
    }

    // And a handed-over assembly draws that refusal, at the part, in the
    // words of the folders its session has.
    let tol = Tol::witness();
    let bench = asm::bench("web-assembly", tol);
    let text = asm::open_bench(&bench, tol)
        .document_text()
        .expect("the assembly saves");
    let mut session = DocSession::inline(Doc::empty_derived("web-assembly-in", tol), tol);
    session.set_folders(Folders::None);
    let opened = open(&mut session, "assembly.pncad", text.as_bytes()).expect("it reads");
    assert!(opened.refusal.is_none(), "the document itself opens");
    // Again under the open document: it says so in the new answer's words.
    for (folders, said) in [(Folders::None, &browser), (Folders::OnDisk, &desktop)] {
        session.set_folders(folders);
        session.pump();
        let open = session.committed_doc().id();
        let listed = session.store_read().catalogue(open);
        assert!(
            matches!(listed, Err(Refusal::NoDocumentDirectory(said)) if said == folders),
            "{listed:?}"
        );
        let rows = asm::instance_rows(&session);
        assert!(!rows.is_empty(), "the premise: it has parts");
        for row in rows {
            let RowStatus::Failed { failure, .. } = &row.status else {
                panic!("a part with no folder is refused: {:?}", row.status);
            };
            assert!(
                failure.line.to_string().contains(said.as_str()),
                "{}",
                failure.line
            );
        }
    }
}

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_page_coverage_here,
    absent = "coverage of the page's controls",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use viewer::app::drive::Driver;
    use viewer::page::RecordedPage;

    /// The app as a browser runs it, on an empty document.
    fn in_page(label: &str) -> (Driver, RecordedPage) {
        let mut driver = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        let page = driver.in_page();
        driver.settle().expect("settles");
        (driver, page)
    }

    fn click(driver: &mut Driver, label: &str) {
        driver
            .click(label, 0)
            .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
        driver.settle().expect("settles");
    }

    /// One committed edit.
    fn draw(driver: &mut Driver) {
        let before = driver.session().history().len();
        click(driver, "Add");
        click(driver, "New profile");
        assert_eq!(driver.session().history().len(), before + 1, "one edit");
    }

    /// **Make a part, download it, open it again**, through the
    /// controls: Open…, Save, Save As… and Copy document are live and
    /// go to the page, and the file that comes back is the document
    /// that went out, under its own name.
    #[test]
    fn a_part_made_in_a_page_is_downloaded_and_opened_again() {
        let (mut driver, page) = in_page("web-drive-round-trip");
        click(&mut driver, "New…");
        driver.type_text("bracket").expect("typed");
        click(&mut driver, "Create document");
        draw(&mut driver);
        let made = driver.session().committed_doc().clone();

        click(&mut driver, "Save As…");
        click(&mut driver, "Save");
        let downloads = page.downloads();
        assert_eq!(downloads.len(), 2, "both controls download");
        assert_eq!(downloads[0], downloads[1]);
        let (name, text) = &downloads[0];
        assert_eq!(name, "bracket.pncad");
        assert_eq!(
            text,
            &driver.session().document_text().expect("saves"),
            "the document as it stands"
        );
        click(&mut driver, "Copy document");
        assert_eq!(page.copies(), vec![text.clone()], "the same text");
        assert!(
            driver.shows("the document's text is on the clipboard"),
            "{}",
            driver.dump()
        );

        click(&mut driver, "New…");
        driver.type_text("other").expect("typed");
        click(&mut driver, "Create document");
        assert!(
            driver
                .dump()
                .contains("Check that it is in your downloads."),
            "{}",
            driver.dump()
        );
        click(&mut driver, "Create it");
        assert_ne!(driver.session().committed_doc(), &made);
        click(&mut driver, "Open…");
        assert_eq!(page.choosers(), 1, "Open… puts up the browser's chooser");
        page.chosen(name, text.as_bytes());
        driver.settle().expect("settles");
        assert_eq!(driver.session().committed_doc(), &made, "the same document");
        assert!(driver.shows("bracket"), "its name: {}", driver.dump());
    }

    /// **Text still in a field when a file control is clicked is in
    /// what it hands over**: the click commits the field, and the page
    /// gets the document after that commit. Here the field is the
    /// selected node's name.
    #[test]
    fn a_field_the_click_commits_is_in_the_file() {
        for control in ["Save As…", "Copy document"] {
            let (mut driver, page) = in_page("web-drive-field");
            draw(&mut driver);
            // The graph's box is painted first, the property pane's
            // field after it.
            driver.click("Profile 1", 1).expect("the name's field");
            driver.settle().expect("settles");
            driver.type_text("zebra").expect("typed");
            assert!(
                !driver
                    .session()
                    .document_text()
                    .expect("saves")
                    .contains("zebra"),
                "the premise: the text is still only in the field"
            );
            click(&mut driver, control);
            let handed = match control {
                "Copy document" => page.copies(),
                _ => page.downloads().into_iter().map(|(_, text)| text).collect(),
            };
            assert_eq!(handed.len(), 1, "{control}");
            assert!(handed[0].contains("zebra"), "{control}: {}", handed[0]);
            assert!(!driver.session().unsaved() || control == "Copy document");
        }
    }

    /// **What a download leaves behind is said on the button**, before
    /// the click: nothing on a document with no past, its undo history
    /// once it has one, and where a thing was moved to in the view once
    /// one was.
    #[test]
    fn the_button_says_what_a_download_leaves_in_the_tab() {
        let (mut driver, _page) = in_page("web-drive-note");
        for label in ["Save", "Save As…"] {
            driver.hover(label, 0).expect("hovered");
            assert!(
                driver.shows("downloads untitled.pncad, which holds the whole document"),
                "{label}: {}",
                driver.dump()
            );
        }
        draw(&mut driver);
        for label in ["Save", "Save As…"] {
            driver.hover(label, 0).expect("hovered");
            assert!(
                driver
                    .dump()
                    .contains("undo history stays in this tab only"),
                "{label}: {}",
                driver.dump()
            );
        }

        // The free-move probe's first box, dragged.
        click(&mut driver, "Add circle loop");
        click(&mut driver, "Display");
        let probe = driver
            .screen()
            .iter()
            .find(|run| run.text.starts_with("free-move probe ("))
            .and_then(viewer::app::drive::Landed::visible)
            .unwrap_or_else(|| panic!("the profile is offered the probe\n{}", driver.dump()));
        let field = driver
            .screen()
            .iter()
            .filter(|run| run.text.parse::<f64>().is_ok())
            .filter_map(viewer::app::drive::Landed::visible)
            .filter(|rect| rect.top() >= probe.bottom() && rect.left() >= probe.left() - 1.0)
            .min_by(|a, b| (a.top().total_cmp(&b.top())).then(a.left().total_cmp(&b.left())))
            .expect("the probe's boxes")
            .center();
        driver
            .drag(
                field,
                field + egui::vec2(48.0, 0.0),
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                4,
            )
            .expect("dragged");
        assert!(
            driver.session().display().holds_frames(),
            "{}",
            driver.dump()
        );
        driver.hover("Save As…", 0).expect("hovered");
        assert!(
            driver.dump().contains(
                "Its undo history, and where you moved things in the view, stay in this tab only"
            ),
            "{}",
            driver.dump()
        );
    }

    /// **A chosen file asks before it replaces work no file holds**:
    /// Cancel keeps the work, Open it replaces it, and a damaged file is
    /// refused without a question.
    #[test]
    fn a_chosen_file_asks_before_it_replaces_unsaved_work() {
        const ASKED: &str = "has changes that no file holds";
        let (mut driver, page) = in_page("web-drive-unsaved");
        let empty = driver.session().document_text().expect("saves");
        draw(&mut driver);
        let work = driver.session().committed_doc().clone();

        page.chosen("damaged.pncad", b"not a document");
        driver.settle().expect("settles");
        assert!(!driver.dump().contains(ASKED), "{}", driver.dump());
        assert_eq!(driver.session().committed_doc(), &work, "nothing lost");

        page.chosen("other.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        assert!(driver.dump().contains(ASKED), "{}", driver.dump());
        assert_eq!(driver.session().committed_doc(), &work, "asked, not done");
        click(&mut driver, "Cancel");
        assert!(!driver.dump().contains(ASKED), "{}", driver.dump());
        assert_eq!(driver.session().committed_doc(), &work, "kept");
        assert_eq!(driver.session().history().len(), 2, "with its history");

        page.chosen("other.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        click(&mut driver, "Open it");
        assert_eq!(driver.session().document_text().expect("saves"), empty);
        assert!(!driver.dump().contains(ASKED), "{}", driver.dump());
    }

    /// **A file opened unasked takes an earlier file's question down**:
    /// the work the question was about was undone, so the next choice
    /// opens at once.
    #[test]
    fn a_file_opened_unasked_takes_the_question_down() {
        let (mut driver, page) = in_page("web-drive-stale-question");
        let empty = driver.session().document_text().expect("saves");
        draw(&mut driver);
        page.chosen("first.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        assert!(driver.shows("Open it"), "{}", driver.dump());
        click(&mut driver, "Undo");
        assert!(driver.shows("Open it"), "{}", driver.dump());
        page.chosen("second.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        assert!(driver.shows("second"), "opened: {}", driver.dump());
        assert!(!driver.shows("Open it"), "{}", driver.dump());
    }

    /// **A download that is the only copy is asked about once, in softer
    /// words**: the page cannot know it arrived. Whoever keeps the
    /// document to go and look, by Cancel or by Escape, is not asked
    /// again, until there is another download.
    #[test]
    fn a_download_that_is_the_only_copy_is_asked_about_once() {
        const ASKED: &str =
            "untitled.pncad was handed to the browser. Check that it is in your downloads.";
        for kept in ["Cancel", "Escape"] {
            let (mut driver, page) = in_page("web-drive-only-copy");
            let empty = driver.session().document_text().expect("saves");
            draw(&mut driver);
            let work = driver.session().committed_doc().clone();
            let choose = |driver: &mut Driver| {
                page.chosen("other.pncad", empty.as_bytes());
                driver.settle().expect("settles");
            };
            for _ in 0..2 {
                click(&mut driver, "Save As…");
                assert!(
                    driver.shows("handed untitled.pncad to the browser"),
                    "{}",
                    driver.dump()
                );
                choose(&mut driver);
                assert!(driver.shows(ASKED), "{}", driver.dump());
                assert!(
                    !driver.dump().contains("no file holds"),
                    "{}",
                    driver.dump()
                );
                if kept == "Cancel" {
                    click(&mut driver, "Cancel");
                } else {
                    driver
                        .key(egui::Key::Escape, egui::Modifiers::NONE)
                        .expect("pressed");
                    driver.settle().expect("settles");
                }
                assert!(!driver.shows(ASKED), "{kept}: {}", driver.dump());
                assert_eq!(driver.session().committed_doc(), &work, "{kept}: kept");
            }
            choose(&mut driver);
            assert!(!driver.shows(ASKED), "{kept}: {}", driver.dump());
            assert_ne!(driver.session().committed_doc(), &work, "{kept}: opened");
        }
    }

    /// **Closing the tab asks exactly while something would be lost**:
    /// not on an untouched document, after an edit, over a download
    /// nobody has looked for, over text a field holds, and not once a
    /// file has it all.
    #[test]
    fn closing_the_tab_asks_exactly_while_something_would_be_lost() {
        let (mut driver, page) = in_page("web-drive-leaving");
        let empty = driver.session().document_text().expect("saves");
        assert!(!page.asks_before_leaving(), "untouched");
        draw(&mut driver);
        assert!(page.asks_before_leaving(), "an edit no file holds");
        click(&mut driver, "Save As…");
        assert!(page.asks_before_leaving(), "only the download has it");
        page.chosen("other.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        click(&mut driver, "Cancel");
        assert!(!page.asks_before_leaving(), "and it was looked for");
        driver.click("Profile 1", 1).expect("the name's field");
        driver.settle().expect("settles");
        driver.type_text("zebra").expect("typed");
        driver.settle().expect("settles");
        assert!(page.asks_before_leaving(), "a name typed and not taken");
        page.chosen("other.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        // The press commits the name, which rewords the question: the
        // button stays under the pointer until it is let go of.
        click(&mut driver, "Open it");
        assert!(
            !page.asks_before_leaving(),
            "the file holds it all: {}",
            driver.dump()
        );
    }

    /// **The question's buttons stay under a resting pointer** while a
    /// field committed from the keyboard rewords it, and take the room
    /// the words need once the pointer leaves.
    #[test]
    fn the_questions_buttons_stay_under_the_pointer() {
        let (mut driver, page) = in_page("web-drive-held-question");
        let empty = driver.session().document_text().expect("saves");
        draw(&mut driver);
        click(&mut driver, "Save As…");
        driver.click("Profile 1", 1).expect("the name's field");
        driver.settle().expect("settles");
        driver.type_text("zebra").expect("typed");
        page.chosen("other.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        assert!(
            driver.dump().contains("typed in a field"),
            "{}",
            driver.dump()
        );
        driver.hover("Open it", 0).expect("hovered");
        let stood = driver.find("Open it", 0).expect("drawn");
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("pressed");
        driver.settle().expect("settles");
        assert!(
            !driver.dump().contains("typed in a field"),
            "the premise: the question is reworded\n{}",
            driver.dump()
        );
        assert_eq!(driver.find("Open it", 0).expect("drawn"), stood);
        driver.hover("Undo", 0).expect("hovered");
        driver.settle().expect("settles");
        assert!(driver.find("Open it", 0).expect("drawn").y < stood.y);
    }

    /// **A file whose name no document may have says that it opened
    /// untitled, and why.**
    #[test]
    fn a_name_no_document_may_have_is_said_when_the_file_opens() {
        let (mut driver, page) = in_page("web-drive-unnamed");
        let empty = driver.session().document_text().expect("saves");
        page.chosen("CON.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        let why = viewer::session::Refusal::new_document_name("CON.pncad").expect_err("refused");
        assert!(
            driver.shows(&format!("CON.pncad opened as an untitled document: {why}")),
            "{}",
            driver.dump()
        );
    }

    /// **A page's words are the browser's everywhere on screen**: adding
    /// a part refuses in them, since whether the app has folders is read
    /// off its page.
    #[test]
    fn a_page_refuses_a_part_in_the_browsers_words() {
        let (mut driver, _page) = in_page("web-drive-folders");
        click(&mut driver, "Assemble");
        click(&mut driver, "Add part…");
        assert!(
            driver
                .dump()
                .contains("a browser tab has no folder to take a part from"),
            "{}",
            driver.dump()
        );
        assert!(
            !driver.shows("save the document first"),
            "{}",
            driver.dump()
        );
    }

    /// **What the browser does not do is said**: a refused download,
    /// copy and chooser each on the status line, and a download it
    /// refused leaves the work unsaved. A page with no clipboard says so
    /// on the control.
    #[test]
    fn what_the_browser_refuses_is_said() {
        let (mut driver, page) = in_page("web-drive-refused");
        draw(&mut driver);
        page.refuse("blocked");
        for (label, said) in [
            (
                "Save As…",
                "the browser did not start the download: blocked",
            ),
            (
                "Copy document",
                "the browser did not copy the document: blocked",
            ),
            (
                "Open…",
                "the browser did not open its file chooser: blocked",
            ),
        ] {
            click(&mut driver, label);
            assert!(driver.shows(said), "{label}: {}", driver.dump());
        }
        assert!(driver.session().unsaved(), "nothing was downloaded");
        page.without_clipboard("no clipboard here");
        driver.hover("Copy document", 0).expect("hovered");
        assert!(driver.shows("no clipboard here"), "{}", driver.dump());
    }

    /// **The desktop build is unchanged**: no page, so no Copy document
    /// and no download.
    #[test]
    fn a_build_with_folders_has_no_copy_document() {
        let driver = Driver::start(
            common::tempdir("web-drive-desktop").join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        assert!(driver.shows("Save As…"), "{}", driver.dump());
        assert!(!driver.shows("Copy document"), "{}", driver.dump());
    }
}
