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
use viewer::session::{DocSession, SessionOp, no_document_directory};
use viewer::tree::RowStatus;

/// A file as a browser hands it over.
fn handed(name: &str, bytes: &[u8]) -> HandedFile {
    HandedFile {
        name: name.to_owned(),
        bytes: Ok(bytes.into()),
    }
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
        let opened = session.perform(SessionOp::OpenHanded(handed(
            &format!("{name}.pncad"),
            text.as_bytes(),
        )));
        assert!(opened.refusal.is_none(), "{name}: {:?}", opened.refusal);
        assert_eq!(session.committed_doc(), &doc, "{name}: the same document");
        assert_eq!(
            session.document_text().expect("saves again"),
            text,
            "{name}: and the same file"
        );
        assert!(session.path().is_none(), "{name}: no path is behind it");
        assert!(!session.unsaved(), "{name}: a file holds it as it stands");
    }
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
        let refused = session
            .perform(SessionOp::OpenHanded(handed("damaged.pncad", &bytes)))
            .refusal
            .unwrap_or_else(|| panic!("{what}: refused"));
        assert_eq!(refused.to_string(), native.to_string(), "{what}");
        assert_eq!(session.committed_doc(), &before, "{what}: still open");
        assert_eq!(session.history().len(), states, "{what}: still undoable");
    }
    let unread = session.perform(SessionOp::OpenHanded(HandedFile {
        name: "gone.pncad".to_owned(),
        bytes: Err("the file moved".to_owned()),
    }));
    assert_eq!(
        unread.refusal.expect("refused").to_string(),
        "cannot read the file: the file moved"
    );
    assert_eq!(session.committed_doc(), &before);
}

/// **What replacing the document would lose** is an edit no file holds:
/// none at the start, one after an edit, none once handed over, and
/// one again at an undo past what was handed over.
#[test]
fn a_document_is_unsaved_exactly_while_no_file_holds_it() {
    let tol = Tol::witness();
    let (doc, ..) = common::parametric_plate(tol);
    let var = common::thickness_var(&doc);
    let mut session = DocSession::inline(doc, tol);
    assert!(!session.unsaved(), "nothing has been done");
    session.perform(SessionOp::SetVariable {
        var,
        value: viewer::props::SlotValue::Continuous(0.020),
    });
    assert!(session.unsaved(), "an edit no file holds");
    session.handed_over();
    assert!(!session.unsaved(), "the download holds it");
    session.perform(SessionOp::Undo);
    assert!(session.unsaved(), "the download holds another state");
    session.perform(SessionOp::Redo);
    assert!(!session.unsaved(), "and this one again");
    session.perform(SessionOp::NewDocument {
        name: "fresh".to_owned(),
    });
    assert!(!session.unsaved(), "a new document holds nothing yet");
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

    // And a handed-over assembly draws that refusal, at the part: this
    // build's, which has folders.
    let tol = Tol::witness();
    let bench = asm::bench("web-assembly", tol);
    let text = asm::open_bench(&bench, tol)
        .document_text()
        .expect("the assembly saves");
    let mut session = DocSession::inline(Doc::empty_derived("web-assembly-in", tol), tol);
    let opened = session.perform(SessionOp::OpenHanded(handed(
        "assembly.pncad",
        text.as_bytes(),
    )));
    assert!(opened.refusal.is_none(), "the document itself opens");
    session.pump();
    let rows = asm::instance_rows(&session);
    assert!(!rows.is_empty(), "the premise: it has parts");
    for row in rows {
        let RowStatus::Failed { failure, .. } = &row.status else {
            panic!("a part with no folder is refused: {:?}", row.status);
        };
        assert!(
            failure.line.to_string().contains(&desktop),
            "{}",
            failure.line
        );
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
    /// once it has one.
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
    }

    /// **A chosen file asks before it replaces work no file holds**:
    /// Cancel keeps the work, Open it replaces it, a document a file
    /// holds is replaced unasked, and a damaged file is refused without
    /// a question.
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

        draw(&mut driver);
        click(&mut driver, "Save As…");
        page.chosen("other.pncad", empty.as_bytes());
        driver.settle().expect("settles");
        assert_eq!(
            driver.session().document_text().expect("saves"),
            empty,
            "a downloaded document is replaced unasked"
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
