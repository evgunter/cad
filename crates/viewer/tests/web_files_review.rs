//! **Reviewer's rows on files in a build with no filesystem**
//! (`viewer::page`): the repo's own documents through a download and
//! back, the names a file comes in under, what a held draft and a moved
//! part come to at Open…, and what the desktop keeps of work it replaces.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use pncad::geom_core::Tol;
use viewer::page::HandedFile;
use viewer::props::SlotValue;
use viewer::session::{DocSession, OpOutcome, Refusal, SessionOp};

const DOCUMENTS: [(&str, &str); 4] = [
    ("gallery_ring", include_str!("gallery_ring.pncad")),
    (
        "plate_param",
        include_str!("../../pncad/tests/plate_param.pncad"),
    ),
    (
        "die_tool",
        include_str!("../../editor-core/tests/corpus/die_tool.pncad"),
    ),
    (
        "die_composed_tour",
        include_str!("../../editor-core/tests/corpus/tour/die_composed_tour.pncad"),
    ),
];

fn handed(name: &str, bytes: &[u8]) -> HandedFile {
    HandedFile {
        name: name.to_owned(),
        bytes: Ok(bytes.into()),
    }
}

/// The `at`th of [`DOCUMENTS`], at `tol`.
fn document(at: usize, tol: Tol) -> String {
    editor_core::test_support::restamped_at(DOCUMENTS[at].1, tol)
}

/// Open… over `session`, given the file `name` holding `bytes`.
fn open(session: &mut DocSession, name: &str, bytes: &[u8]) -> Result<OpOutcome, Box<Refusal>> {
    let read = session
        .read_handed(&handed(name, bytes))
        .map_err(Box::new)?;
    Ok(session.perform(SessionOp::OpenHanded(read)))
}

/// Every document the repo keeps as a file goes through Open… and a
/// download byte for byte.
#[test]
fn the_repos_documents_round_trip_byte_for_byte() {
    let tol = Tol::witness();
    for (at, (name, _)) in DOCUMENTS.into_iter().enumerate() {
        let text = document(at, tol);
        let mut session = DocSession::inline(common::parametric_plate(tol).0, tol);
        let opened =
            open(&mut session, &format!("{name}.pncad"), text.as_bytes()).expect("it reads");
        assert!(opened.refusal.is_none(), "{name}: {:?}", opened.refusal);
        let out = session.document_text().expect("saves");
        assert!(out == text, "{name}: the download is not the file opened");
    }
}

/// A desktop save of each of them writes the same bytes, the ones a
/// download hands over (the row above).
#[test]
fn a_desktop_save_writes_the_bytes_a_download_does() {
    for at in 0..DOCUMENTS.len() - 1 {
        saves_what_it_read(at);
    }
}

/// The same of the last of [`DOCUMENTS`], the largest by far.
#[test]
fn a_desktop_save_of_the_largest_document_writes_the_bytes_a_download_does() {
    saves_what_it_read(DOCUMENTS.len() - 1);
}

fn saves_what_it_read(at: usize) {
    let tol = Tol::witness();
    let name = DOCUMENTS[at].0;
    let dir = common::tempdir(&format!("web-review-{name}"));
    let text = document(at, tol);
    let file = format!("{name}.pncad");
    let read = DocSession::inline(common::parametric_plate(tol).0, tol)
        .read_handed(&handed(&file, text.as_bytes()))
        .expect("it reads");
    let path = dir.join(&file);
    let mut desktop = DocSession::inline(std::sync::Arc::unwrap_or_clone(read.doc), tol);
    let saved = desktop.perform(SessionOp::SaveAnyway(
        viewer::session::SaveAct::Save,
        path.clone(),
    ));
    assert!(saved.refusal.is_none(), "{name}: {:?}", saved.refusal);
    let written = std::fs::read_to_string(&path).expect("reads");
    assert!(written == text, "{name}: a desktop save writes other bytes");
}

/// Work replaced on the desktop: a document with a file keeps every
/// edit in its folder's history, so opening it again and redoing brings
/// an unsaved edit back; one with no file is gone.
#[test]
fn the_desktop_keeps_replaced_work_only_where_there_is_a_file() {
    let tol = Tol::witness();
    let dir = common::tempdir("web-review-desktop-loss");
    let (doc, ..) = common::parametric_plate(tol);
    let var = common::thickness_var(&doc);
    let edit = || SessionOp::SetVariable {
        var,
        value: SlotValue::Continuous(0.020),
    };
    let path = dir.join("plate.pncad");
    let mut session = DocSession::inline(doc.clone(), tol);
    assert!(
        session
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_none()
    );
    session.perform(edit());
    assert_eq!(session.kept(), viewer::session::Kept::Folder);
    let work = session.committed_doc().clone();
    let new = || SessionOp::NewDocument {
        name: "fresh".to_owned(),
    };
    assert!(session.perform(new()).refusal.is_none(), "not asked");
    assert!(
        session.perform(SessionOp::Undo).refusal.is_some(),
        "no undo back"
    );
    assert!(session.perform(SessionOp::Open(path)).refusal.is_none());
    assert_ne!(session.committed_doc(), &work, "the file as saved");
    assert!(session.perform(SessionOp::Redo).refusal.is_none());
    assert_eq!(
        session.committed_doc(),
        &work,
        "the folder's history kept it"
    );

    // Never saved: nothing anywhere holds it.
    let mut session = DocSession::inline(doc, tol);
    session.perform(edit());
    assert!(session.perform(new()).refusal.is_none(), "not asked");
    assert!(session.perform(SessionOp::Undo).refusal.is_some());
    assert!(session.perform(SessionOp::Redo).refusal.is_some());
}

/// A file whose name no document may have still opens, as an untitled
/// document, and the outcome says what it was called and what refused
/// the name; a name a document may have is taken and nothing is said.
#[test]
fn a_file_with_a_name_new_would_refuse_opens_untitled() {
    let tol = Tol::witness();
    let ring = common::gallery_ring_at(tol);
    for name in ["CON.pncad", ".hidden.pncad", "a:b.pncad"] {
        let mut session = DocSession::inline(common::parametric_plate(tol).0, tol);
        let opened = open(&mut session, name, ring.as_bytes()).expect("it reads");
        assert!(opened.refusal.is_none(), "{name}");
        assert_eq!(session.backing(), &viewer::session::Backing::Untitled);
        let refused = Refusal::new_document_name(name).expect_err("the premise");
        assert_eq!(
            opened.unnamed.expect("said").to_string(),
            format!("{name} opened as an untitled document: {refused}")
        );
    }
    let mut session = DocSession::inline(common::parametric_plate(tol).0, tol);
    let opened = open(&mut session, "ring.pncad", ring.as_bytes()).expect("it reads");
    assert!(opened.unnamed.is_none());
}

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use viewer::app::drive::Driver;
    use viewer::page::RecordedPage;

    /// The `at`th of the repo's documents, at the tolerance under test.
    fn document(at: usize) -> String {
        super::document(at, pncad::tolerance::witness())
    }

    fn in_page(label: &str) -> (Driver, RecordedPage) {
        let mut driver = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        driver.resize(egui::vec2(1500.0, 950.0));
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

    fn rectangle(driver: &mut Driver) {
        click(driver, "Add");
        click(driver, "New profile");
        click(driver, "Add rectangle loop");
    }

    /// Text typed over the rectangle's width, left in its field.
    fn type_width(driver: &mut Driver, text: &str) {
        enter_width(driver);
        driver
            .key(egui::Key::A, egui::Modifiers::COMMAND)
            .expect("select all");
        driver.type_text(text).expect("typed");
    }

    /// The rectangle's width field, clicked.
    fn enter_width(driver: &mut Driver) {
        let label = driver
            .screen()
            .iter()
            .find(|run| run.text.starts_with("width = "))
            .and_then(viewer::app::drive::Landed::visible)
            .expect("the width row");
        let to = driver
            .screen()
            .iter()
            .filter_map(viewer::app::drive::Landed::visible)
            .filter(|r| (r.center().y - label.center().y).abs() < 3.0)
            .filter(|r| r.left() >= label.right() - 1.0)
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .expect("its field")
            .center();
        driver
            .click_at(to, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
    }

    /// **Nothing on screen calls a document unsaved once it was
    /// downloaded, or was opened from a file**: the View pane says what
    /// became of it, and calls it unsaved again after an edit.
    #[test]
    fn a_downloaded_document_is_not_called_unsaved() {
        let (mut driver, page) = in_page("web-review-unsaved-word");
        rectangle(&mut driver);
        click(&mut driver, "Save As…");
        assert_eq!(page.downloads().len(), 1);
        assert!(!driver.session().unsaved(), "the premise");
        if !driver.shows("unsaved document") {
            click(&mut driver, "View");
        }
        assert!(
            !driver.shows("unsaved document"),
            "said beside a finished download:\n{}",
            driver.dump()
        );
        assert!(
            driver.shows("handed to the browser as a download"),
            "{}",
            driver.dump()
        );
        click(&mut driver, "Undo");
        assert!(driver.shows("unsaved document"), "{}", driver.dump());
        page.chosen("ring.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        click(&mut driver, "Open it");
        assert!(!driver.shows("unsaved document"), "{}", driver.dump());
        assert!(driver.shows("no unsaved changes"), "{}", driver.dump());
    }

    /// **A field whose text does not commit is not in the file, and the
    /// field keeps its text and its refusal.**
    #[test]
    fn a_refused_field_at_a_download_is_said() {
        let (mut driver, page) = in_page("web-review-refused-field");
        rectangle(&mut driver);
        type_width(&mut driver, "3 furlongs");
        click(&mut driver, "Save As…");
        assert_eq!(page.downloads().len(), 1);
        assert!(
            driver.dump().contains("is not a unit"),
            "the refusal stands at the field:\n{}",
            driver.dump()
        );
    }

    /// **Text no commit took asks too**: the document is downloaded, a
    /// field holds text its door refuses, and a chosen file replaces
    /// both.
    #[test]
    fn a_chosen_file_over_a_refused_field_asks_naming_the_text() {
        let (mut driver, page) = in_page("web-review-draft-open");
        rectangle(&mut driver);
        click(&mut driver, "Save As…");
        type_width(&mut driver, "3 furlongs");
        click(&mut driver, "Open…");
        assert_eq!(page.choosers(), 1);
        page.chosen("ring.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        let dump = driver.dump();
        assert!(
            dump.contains("“3 furlongs”, typed in a field and not in the document, is lost"),
            "the typed text went without a word:\n{dump}"
        );
        assert!(!dump.contains("changes that no file holds"), "{dump}");
    }

    /// A second choice made while the question stands: a good one takes
    /// the question over, a damaged one is refused and leaves the
    /// question about the one before it, and the work stays.
    #[test]
    fn a_second_choice_while_the_question_stands_loses_nothing() {
        let (mut driver, page) = in_page("web-review-second-choice");
        rectangle(&mut driver);
        let work = driver.session().committed_doc().clone();
        page.chosen("first.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        assert!(driver.dump().contains("Opening first.pncad"));
        page.chosen("second.pncad", document(1).as_bytes());
        driver.settle().expect("settles");
        assert!(driver.dump().contains("Opening second.pncad"));
        assert!(!driver.dump().contains("Opening first.pncad"));
        page.chosen("bad.pncad", b"no");
        driver.settle().expect("settles");
        assert!(
            driver.dump().contains("Opening second.pncad"),
            "the question about the file before it stands:\n{}",
            driver.dump()
        );
        let refused = driver
            .session()
            .read_handed(&super::handed("bad.pncad", b"no"))
            .expect_err("the premise");
        assert!(
            driver.shows(&format!(
                "bad.pncad did not open: {}",
                viewer::shown(&refused)
            )),
            "{refused}\n{}",
            driver.dump()
        );
        // Two answers in one frame.
        page.chosen("first.pncad", document(0).as_bytes());
        page.chosen("second.pncad", document(1).as_bytes());
        driver.settle().expect("settles");
        assert_eq!(driver.session().committed_doc(), &work);
        click(&mut driver, "Cancel");
        assert_eq!(driver.session().committed_doc(), &work);
    }

    /// The question is answered by the document as it stands: an edit,
    /// an undo and a download under it all read right.
    #[test]
    fn the_question_follows_the_document_under_it() {
        let (mut driver, page) = in_page("web-review-question-live");
        rectangle(&mut driver);
        page.chosen("first.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        click(&mut driver, "Save As…");
        assert_eq!(page.downloads().len(), 1);
        assert!(
            !driver.dump().contains("changes that no file holds"),
            "{}",
            driver.dump()
        );
        click(&mut driver, "Undo");
        assert!(
            driver.dump().contains("changes that no file holds"),
            "{}",
            driver.dump()
        );
    }

    /// **Work undone and not redone is not asked about**: Redo still
    /// reaches it, and a chosen file takes it away unasked. This records
    /// the head's answer (`DocSession::unsaved` reads the committed
    /// document alone).
    #[test]
    fn undone_work_is_replaced_unasked() {
        let (mut driver, page) = in_page("web-review-undone");
        rectangle(&mut driver);
        click(&mut driver, "Undo");
        click(&mut driver, "Undo");
        assert!(driver.session().history().len() > 1, "Redo reaches it");
        page.chosen("first.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        assert!(!driver.shows("Open it"), "{}", driver.dump());
        assert!(driver.shows("first"), "replaced: {}", driver.dump());
    }

    /// **A placement draft held over a downloaded document is asked
    /// about by name**, before a chosen file replaces both.
    #[test]
    fn a_held_placement_draft_is_not_replaced_in_silence() {
        let tol = pncad::tolerance::witness();
        let (plate, _) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        let mut driver = Driver::start_on(
            common::tempdir("web-review-held-mate").join("prefs.toml"),
            tol,
            Some(plate),
        )
        .expect("the app starts");
        driver.resize(egui::vec2(1500.0, 950.0));
        let page = driver.in_page();
        driver.settle().expect("settles");
        click(&mut driver, "Assemble");
        click(&mut driver, "Place…");
        let body = driver.in_viewport(0.35, 0.5).expect("the viewport");
        driver
            .click_at(body, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("picked");
        driver.settle().expect("settles");
        click(&mut driver, "add a mate");
        driver
            .click_at(body, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("a seat picked");
        driver.settle().expect("settles");
        click(&mut driver, "Save As…");
        assert_eq!(page.downloads().len(), 1);
        let held = driver.dump();
        assert!(
            held.contains("Discard"),
            "the premise: a draft is held\n{held}"
        );
        page.chosen("ring.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        let dump = driver.dump();
        assert!(
            dump.contains("A mate you have not finished is lost"),
            "the held mate went without a word:\n{dump}"
        );
    }

    /// A rectangle drawn, and opened again from its own file, its
    /// profile picked: from here only what the row does next can be lost.
    fn opened(label: &str) -> (Driver, RecordedPage) {
        let (mut driver, page) = in_page(label);
        rectangle(&mut driver);
        let text = driver.session().document_text().expect("saves");
        page.chosen("drawn.pncad", text.as_bytes());
        driver.settle().expect("settles");
        click(&mut driver, "Open it");
        assert!(!page.asks_before_leaving(), "the premise");
        click(&mut driver, "Profile 1");
        (driver, page)
    }

    /// The free-move probe's first box, brought on screen.
    fn probe_box(driver: &mut Driver) -> egui::Pos2 {
        click(driver, "Display");
        let probe = driver
            .screen()
            .iter()
            .find(|run| run.text.starts_with("free-move probe ("))
            .and_then(viewer::app::drive::Landed::visible)
            .unwrap_or_else(|| panic!("the probe\n{}", driver.dump()));
        driver
            .screen()
            .iter()
            .filter(|run| run.text.parse::<f64>().is_ok())
            .filter_map(viewer::app::drive::Landed::visible)
            .filter(|rect| rect.top() >= probe.bottom() && rect.left() >= probe.left() - 1.0)
            .min_by(|a, b| (a.top().total_cmp(&b.top())).then(a.left().total_cmp(&b.left())))
            .expect("the probe's boxes")
            .center()
    }

    /// Drags the free-move probe's first box.
    fn move_in_view(driver: &mut Driver) {
        let field = probe_box(driver);
        driver
            .drag(
                field,
                field + egui::vec2(48.0, 0.0),
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                4,
            )
            .expect("dragged");
        driver.settle().expect("settles");
        assert!(driver.session().display().holds_frames(), "the premise");
    }

    /// **A number typed and not yet committed is asked about when the
    /// tab closes**: no press comes first to commit it, as one does on
    /// the way to Open…. The number the field showed, typed again, is
    /// nothing to lose.
    #[test]
    fn closing_the_tab_asks_over_a_number_still_in_its_field() {
        let (mut driver, page) = opened("web-review-typed-number");
        type_width(&mut driver, "35");
        driver.settle().expect("settles");
        assert!(driver.shows("35"), "the premise\n{}", driver.dump());
        assert!(page.asks_before_leaving(), "{}", driver.dump());
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        assert!(!page.asks_before_leaving(), "let go: {}", driver.dump());
    }

    /// **A value field merely entered holds nothing typed**, where it
    /// shows its number and where its edit opens on an expression it does
    /// not show.
    #[test]
    fn a_field_only_entered_is_nothing_to_lose() {
        let (mut driver, page) = in_page("web-review-entered");
        rectangle(&mut driver);
        for expression in [None, Some("2*10 mm")] {
            if let Some(expression) = expression {
                type_width(&mut driver, expression);
                driver
                    .key(egui::Key::Enter, egui::Modifiers::NONE)
                    .expect("pressed");
                assert!(!driver.dump().contains("is not"), "{}", driver.dump());
            }
            enter_width(&mut driver);
            driver.settle().expect("settles");
            assert_eq!(
                driver.dump().contains("2.0 * 10 mm"),
                expression.is_some(),
                "the premise: the edit is open on its own text\n{}",
                driver.dump()
            );
            page.chosen("ring.pncad", document(0).as_bytes());
            driver.settle().expect("settles");
            assert!(driver.shows("Open it"), "{}", driver.dump());
            assert!(
                !driver.dump().contains("typed in a field"),
                "{}",
                driver.dump()
            );
            click(&mut driver, "Cancel");
        }
    }

    /// **The click that commits a field is asked about with it**, in the
    /// frame that does both: a slow frame takes a press and its release
    /// together.
    #[test]
    fn a_new_document_asks_over_the_edit_its_own_click_committed() {
        let (mut driver, _page) = opened("web-review-same-frame");
        click(&mut driver, "New…");
        driver.type_text("fresh").expect("typed");
        driver.settle().expect("settles");
        driver.click("Profile 1", 1).expect("the name's field");
        driver.settle().expect("settles");
        driver.type_text("lid").expect("typed");
        driver.settle().expect("settles");
        let at = driver.find("Create document", 0).expect("the button");
        driver.move_to(at);
        let before = driver.session().history().len();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        driver.step(vec![button(true), button(false)]);
        assert_eq!(driver.session().history().len(), before + 1, "committed");
        driver.settle().expect("settles");
        assert!(driver.shows("Create it"), "{}", driver.dump());
    }

    /// **What a create form's fields hold is asked about when the tab
    /// closes**, each by itself: a new variable's name and New…'s name.
    /// Open… keeps them, so it opens unasked and only the tab asks.
    #[test]
    fn closing_the_tab_asks_over_what_a_create_form_holds() {
        for (door, typed) in [("New variable…", "wall_gap"), ("New…", "bracket")] {
            let (mut driver, page) = opened("web-review-typed-form");
            click(&mut driver, door);
            driver.type_text(typed).expect("typed");
            driver.settle().expect("settles");
            assert!(driver.shows(typed), "the premise\n{}", driver.dump());
            assert!(page.asks_before_leaving(), "{door} {}", driver.dump());
            page.chosen("ring.pncad", document(0).as_bytes());
            driver.settle().expect("settles");
            assert!(!driver.shows("Open it"), "{door} {}", driver.dump());
            assert!(driver.shows(typed), "{door} kept\n{}", driver.dump());
            assert!(page.asks_before_leaving(), "{door} {}", driver.dump());
        }
    }

    /// **Where the person moved things in the view is not asked about**:
    /// it is a way of looking, as the camera is, so over a document read
    /// from a file a chosen file opens at once and the tab closes.
    #[test]
    fn a_chosen_file_over_moves_in_the_view_asks_nothing() {
        let (mut driver, page) = opened("web-review-moves");
        move_in_view(&mut driver);
        assert!(!page.asks_before_leaving(), "{}", driver.dump());
        page.chosen("ring.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        assert!(!driver.shows("Open it"), "{}", driver.dump());
        assert!(driver.shows("ring"), "opened: {}", driver.dump());
    }

    /// **Nor is a number typed for one**, which the view takes as it is
    /// typed: however it is spelled, the field holds nothing more.
    #[test]
    fn a_number_typed_for_a_move_in_the_view_is_nothing_to_lose() {
        let (mut driver, page) = opened("web-review-typed-move");
        let field = probe_box(&mut driver);
        driver
            .click_at(
                field,
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                1,
            )
            .expect("clicked");
        driver
            .key(egui::Key::A, egui::Modifiers::COMMAND)
            .expect("select all");
        driver.type_text("12.50").expect("typed");
        driver.settle().expect("settles");
        assert!(driver.shows("12.50"), "the premise\n{}", driver.dump());
        assert!(driver.session().display().holds_frames(), "taken");
        assert!(!page.asks_before_leaving(), "{}", driver.dump());
    }

    /// **What a value field holds is what it holds now**: a text no value
    /// took is something to lose until it reads as a number the view
    /// takes, and it is not the next field's.
    #[test]
    fn a_text_a_value_field_no_longer_holds_is_nothing_to_lose() {
        for (then, asks) in [(Some("3"), false), (None, true)] {
            let (mut driver, page) = opened("web-review-text-gone");
            let field = probe_box(&mut driver);
            driver
                .click_at(
                    field,
                    egui::PointerButton::Primary,
                    egui::Modifiers::NONE,
                    1,
                )
                .expect("clicked");
            driver
                .key(egui::Key::A, egui::Modifiers::COMMAND)
                .expect("select all");
            driver.type_text("1e").expect("typed");
            driver.settle().expect("settles");
            assert!(page.asks_before_leaving(), "the premise\n{}", driver.dump());
            if let Some(then) = then {
                driver.type_text(then).expect("typed");
                driver.settle().expect("settles");
            }
            assert_eq!(page.asks_before_leaving(), asks, "{}", driver.dump());
            // New…'s field takes the keyboard, and holds nothing yet.
            click(&mut driver, "New…");
            driver.settle().expect("settles");
            assert!(driver.shows("Create document"), "the premise");
            assert!(!page.asks_before_leaving(), "{}", driver.dump());
        }
    }

    /// **Keeping the document says nothing of the download**: whatever
    /// the question named, a Cancel leaves the download the only copy, so
    /// the tab still asks and the View pane still names it.
    #[test]
    fn a_cancel_does_not_settle_the_download() {
        for typed in [None, Some("3 furlongs")] {
            let (mut driver, page) = in_page("web-review-cancel-for-text");
            rectangle(&mut driver);
            click(&mut driver, "Save As…");
            if let Some(typed) = typed {
                type_width(&mut driver, typed);
                click(&mut driver, "Open…");
            }
            page.chosen("ring.pncad", document(0).as_bytes());
            driver.settle().expect("settles");
            assert_eq!(
                driver.dump().contains("typed in a field"),
                typed.is_some(),
                "the premise"
            );
            click(&mut driver, "Cancel");
            assert_eq!(
                driver.session().kept(),
                viewer::session::Kept::Handed,
                "{}",
                driver.dump()
            );
            assert!(page.asks_before_leaving(), "{}", driver.dump());
            if !driver.shows("handed to the browser as a download") {
                click(&mut driver, "View");
            }
            assert!(
                driver.shows("handed to the browser as a download"),
                "{}",
                driver.dump()
            );
        }
    }

    /// **A question that grows under the pointer keeps its buttons where
    /// they were**: a name typed over a document its file holds commits
    /// from the keyboard, and one short sentence becomes a longer one.
    #[test]
    fn the_buttons_stay_when_the_question_grows() {
        let (mut driver, page) = opened("web-review-question-grows");
        driver.click("Profile 1", 1).expect("the name's field");
        driver.settle().expect("settles");
        driver.type_text("z").expect("typed");
        page.chosen("ring.pncad", document(0).as_bytes());
        driver.settle().expect("settles");
        driver.hover("Open it", 0).expect("hovered");
        driver.settle().expect("settles");
        let stood = driver.find("Open it", 0).expect("drawn");
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("pressed");
        driver.settle().expect("settles");
        assert_eq!(driver.find("Open it", 0).expect("drawn"), stood);
        assert!(
            driver.dump().contains("changes that no file holds"),
            "the new loss is on screen\n{}",
            driver.dump()
        );
    }

    /// **A name typed back to what it was is nothing to lose**, though
    /// its field still has the keyboard.
    #[test]
    fn a_name_typed_back_is_nothing_to_lose() {
        let (mut driver, page) = opened("web-review-typed-back");
        let text = driver.session().document_text().expect("saves");
        assert!(text.contains("\"Profile 1\""), "the premise: {text}");
        driver.click("Profile 1", 1).expect("the name's field");
        driver.settle().expect("settles");
        for (text, asks) in [("lid", true), ("Profile 1", false)] {
            driver
                .key(egui::Key::A, egui::Modifiers::COMMAND)
                .expect("select all");
            driver.type_text(text).expect("typed");
            driver.settle().expect("settles");
            assert_eq!(
                page.asks_before_leaving(),
                asks,
                "{text}\n{}",
                driver.dump()
            );
        }
    }

    /// **A document undone to the empty one it started as holds nothing
    /// to lose**, downloaded on the way or not.
    #[test]
    fn a_document_undone_to_its_start_is_not_asked_about() {
        for downloaded in [false, true] {
            let (mut driver, page) = in_page("web-review-undone-to-start");
            let start = driver.session().committed_doc().clone();
            click(&mut driver, "Add");
            click(&mut driver, "New profile");
            if downloaded {
                click(&mut driver, "Save As…");
            }
            click(&mut driver, "Undo");
            assert_eq!(driver.session().committed_doc(), &start, "the premise");
            assert!(
                !page.asks_before_leaving(),
                "downloaded: {downloaded}\n{}",
                driver.dump()
            );
        }
    }

    /// **A label typed in a tool that was then cancelled is let go of
    /// with it**: no field on screen holds it.
    #[test]
    fn a_cancelled_tools_label_is_not_asked_about() {
        let (mut driver, page) = opened("web-review-cancelled-label");
        click(&mut driver, "Combine");
        click(&mut driver, "Boolean tool…");
        click(&mut driver, "Union 1");
        driver.type_text("lid").expect("typed");
        driver.settle().expect("settles");
        assert!(driver.dump().contains("lid"), "{}", driver.dump());
        assert!(page.asks_before_leaving(), "typed in the open form");
        click(&mut driver, "Cancel");
        assert!(!driver.dump().contains("lid"), "{}", driver.dump());
        assert!(!page.asks_before_leaving(), "{}", driver.dump());
    }
}
