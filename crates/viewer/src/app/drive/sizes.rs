//! **A thread's size made and changed through the window**: declared from
//! the coarse table, made another row, and written out with numbers and
//! formulas of its own.
//!
//! Module kind: **driver** — tests of the app driver.
#![allow(clippy::expect_used, clippy::panic)]

use eframe::egui;
use pncad::document::{Dimension, Doc, Formula, ProfileProgram, ThreadLength, ThreadSize, VarName};
use pncad::geom_core::{Notation, Tol};

use super::Driver;
use crate::pane::properties::{NEW_SIZE, NEW_SIZE_COMMIT, THREADS_OF_A_TABLE, WRITTEN_OUT};
use crate::session::{DocSession, SessionOp};

/// The app on an empty document, in millimetres, and `ops`.
fn started(ops: Vec<SessionOp>) -> Driver {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let prefs = std::env::temp_dir().join(format!(
        "sizes-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let tol = Tol::witness();
    let mut driver = Driver::start(prefs, tol).expect("starts");
    let doc = driver.session().doc().clone();
    let seam = Box::new(crate::evalseam::InlineEvaluator::new());
    driver.app.session = DocSession::new(doc, tol, seam);
    driver.app.session.set_notation(Notation {
        length: pncad::quantity::MM,
        ..Notation::DEFAULT
    });
    driver.resize(egui::vec2(1280.0, 1000.0));
    for op in ops {
        driver.app.perform_batch(vec![op]);
    }
    driver.settle().expect("settles");
    driver
}

fn click(driver: &mut Driver, label: &str) {
    driver
        .click(label, 0)
        .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
    driver.settle().expect("settles");
}

fn type_in(driver: &mut Driver, text: &str) {
    driver.type_text(text).expect("typed");
    driver
        .key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("entered");
    driver.settle().expect("settles");
}

fn says(driver: &Driver, text: &str) -> bool {
    (driver.screen().iter()).any(|run| run.visible().is_some() && run.text.contains(text))
}

/// A size `screw` of the coarse table, the row `row`.
fn sized(row: &str) -> SessionOp {
    SessionOp::DeclareThreadSize {
        name: VarName::from_static("screw"),
        table: None,
        row: pncad::document::ThreadName::new(row).expect("a name"),
    }
}

/// The millimetres that `text` reads in the document.
fn reads(driver: &Driver, text: &str) -> f64 {
    let doc = driver.session().committed_doc();
    let formula = doc.parse_formula(text).expect("parses");
    let read = crate::props::formula_reading(doc, &formula, Dimension::Length);
    let read = read.expect("its names resolve").expect("it evaluates");
    read.one().expect("one value").as_f64() * 1e3
}

/// The size `screw`, each written length as the document writes it.
fn screw(doc: &Doc<ProfileProgram>) -> ThreadSize<Formula> {
    let var = doc.var_named("screw").expect("declared");
    let def = doc.var(var).and_then(|held| held.def().size());
    let size = def.expect("a size").size();
    size.try_map(|expr| Ok::<_, core::convert::Infallible>(doc.written(expr)))
        .expect("infallible")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// **A size is made with its table in one step, and is another row by one
/// choice**: what reads it follows, and an undo of each gives back what was
/// there.
#[test]
fn a_size_is_declared_with_the_coarse_table_and_made_another_row() {
    let mut driver = started(Vec::new());
    let empty = driver.session().committed_doc().clone();
    click(&mut driver, NEW_SIZE);
    assert!(says(&driver, "name the size"), "{}", driver.dump());
    driver.type_text("screw").expect("typed");
    assert!(says(&driver, "pick a size first"), "{}", driver.dump());
    click(&mut driver, "size");
    click(&mut driver, "M6: diameter 6 mm, pitch 1 mm");
    click(&mut driver, NEW_SIZE_COMMIT);
    let doc = driver.session().committed_doc().clone();
    assert_eq!(crate::sizes::threads_rows(&doc).len(), 2, "a table, a size");
    assert!(says(&driver, "of threads: diameter 6 mm, pitch 1 mm"));
    assert!(!driver.app.drafts.new_size_open);
    assert!(near(reads(&driver, "screw.diameter + screw.pitch"), 7.0));

    click(&mut driver, "M6");
    click(&mut driver, "M8: diameter 8 mm, pitch 1.25 mm");
    assert!(near(reads(&driver, "screw.diameter + screw.pitch"), 9.25));
    assert!(says(&driver, "of threads: diameter 8 mm, pitch 1.25 mm"));
    driver.app.perform_batch(vec![SessionOp::Undo]);
    assert!(driver.session().committed_doc().bit_eq(&doc));
    driver.app.perform_batch(vec![SessionOp::Undo]);
    assert!(
        driver.session().committed_doc().bit_eq(&empty),
        "the table went with the size that brought it"
    );
}

/// **A second size is of the table that the document has**, and a name
/// that the document has is refused before the click.
#[test]
fn a_second_size_is_of_the_table_that_is_there() {
    let mut driver = started(vec![sized("M6")]);
    click(&mut driver, NEW_SIZE);
    driver.type_text("screw").expect("typed");
    driver.settle().expect("settles");
    assert!(
        says(&driver, "the document already has a variable screw"),
        "{}",
        driver.dump()
    );
    driver.type_text("s").expect("typed");
    click(&mut driver, "size");
    click(&mut driver, "M8: diameter 8 mm, pitch 1.25 mm");
    click(&mut driver, NEW_SIZE_COMMIT);
    let doc = driver.session().committed_doc();
    assert_eq!(crate::sizes::threads_rows(doc).len(), 3, "one table");
    assert!(near(reads(&driver, "screws.diameter"), 8.0));
    assert!(near(reads(&driver, "screw.diameter"), 6.0));
}

/// **A table's row opens to its threads and their source.**
#[test]
fn a_table_opens_to_its_threads() {
    let mut driver = started(vec![sized("M6")]);
    assert!(!says(&driver, "M24: diameter"));
    click(&mut driver, THREADS_OF_A_TABLE);
    let source = pncad::document::ThreadTable::iso_metric_coarse();
    let first = source.source().split_whitespace().next().expect("a word");
    assert!(says(&driver, first), "{}", driver.dump());
    assert!(says(&driver, "M1.6: diameter 1.6 mm, pitch 0.35 mm"));
}

/// **A size written out keeps the lengths that it has**, and each is a
/// field: a number and a formula are taken, one that is no length stands
/// refused, and the other length stays what it was.
#[test]
fn a_size_written_out_has_a_field_for_each_length() {
    let mut driver = started(vec![sized("M6")]);
    click(&mut driver, "M6");
    click(&mut driver, WRITTEN_OUT);
    assert!(near(reads(&driver, "screw.diameter"), 6.0));
    assert!(near(reads(&driver, "screw.pitch"), 1.0));
    let count = driver.session().committed_doc().vars().len();

    click(&mut driver, "1 mm");
    type_in(&mut driver, "0.75");
    assert!(
        near(reads(&driver, "screw.pitch"), 0.75),
        "{}",
        driver.dump()
    );
    assert!(near(reads(&driver, "screw.diameter"), 6.0));
    assert_eq!(
        driver.session().committed_doc().vars().len(),
        count,
        "the number is written where the last one was"
    );

    click(&mut driver, "0.75 mm");
    type_in(&mut driver, "5 deg");
    assert!(near(reads(&driver, "screw.pitch"), 0.75));
    assert!(says(&driver, "5 deg"), "it stands\n{}", driver.dump());
    click(&mut driver, "5 deg");
    type_in(&mut driver, "screw.diameter / 8");
    assert!(
        !driver
            .app
            .drafts
            .standing(&crate::drafts::EntryField::SizeLength {
                var: driver
                    .session()
                    .committed_doc()
                    .var_named("screw")
                    .expect("it"),
                which: ThreadLength::Pitch,
            })
            .is_none(),
        "a length of a size is not written over the size itself"
    );
    let ThreadSize::Written { pitch, .. } = screw(driver.session().committed_doc()) else {
        panic!("written out")
    };
    assert_eq!(pitch.literal_value().map(|metres| metres * 1e3), Some(0.75));

    click(&mut driver, "6 mm");
    type_in(&mut driver, "5 mm + 0.5 mm");
    assert!(
        near(reads(&driver, "screw.diameter"), 5.5),
        "{}",
        driver.dump()
    );
    driver.app.perform_batch(vec![SessionOp::Undo]);
    assert!(near(reads(&driver, "screw.diameter"), 6.0));
}

/// **A length that names a variable the document lacks offers to make
/// it**, and the entry lands with it.
#[test]
fn a_size_offers_the_variable_that_its_length_names() {
    let mut driver = started(vec![sized("M6")]);
    click(&mut driver, "M6");
    click(&mut driver, WRITTEN_OUT);
    let steps = driver.session().history().len();
    click(&mut driver, "6 mm");
    type_in(&mut driver, "bolt");
    click(&mut driver, crate::pane::properties::NEW_VARIABLE_COMMIT);
    assert!(near(reads(&driver, "bolt"), 6.0), "{}", driver.dump());
    assert!(near(reads(&driver, "screw.diameter"), 6.0));
    assert_eq!(driver.session().history().len(), steps + 1, "one step");
    assert!(says(&driver, "bolt"), "{}", driver.dump());
}

/// **A drag over a number of a size moves it, and one over a formula is
/// refused in words.**
#[test]
fn a_drag_over_a_sizes_length() {
    let mut driver = started(vec![sized("M6")]);
    click(&mut driver, "M6");
    click(&mut driver, WRITTEN_OUT);
    let drag = |driver: &mut Driver, field: &str| {
        let from = driver.find(field, 0).expect("the field");
        let to = from + egui::vec2(30.0, 0.0);
        driver
            .drag(
                from,
                to,
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                6,
            )
            .expect("dragged");
        driver.settle().expect("settles");
    };
    drag(&mut driver, "6 mm");
    let wide = reads(&driver, "screw.diameter");
    assert!(wide > 6.0, "{wide}\n{}", driver.dump());
    let pitch = ThreadLength::Pitch;
    let var = driver.session().committed_doc().var_named("screw");
    driver.app.perform_batch(vec![SessionOp::SetThreadSize {
        var: var.expect("it"),
        to: crate::sizes::SizeTo::Length {
            which: pitch,
            by: crate::sizes::LengthEntry::Text("1 mm + 1 mm".to_owned()),
        },
    }]);
    driver.settle().expect("settles");
    let doc = driver.session().committed_doc().clone();
    drag(&mut driver, "2 mm");
    assert!(driver.session().committed_doc().bit_eq(&doc));
    let session = &mut driver.app.session;
    let var = doc.var_named("screw").expect("it");
    let begun = session.perform(SessionOp::BeginVariableGesture { var });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    let moved = session.perform(SessionOp::PreviewVariableGesture { var, value: 3e-3 });
    let why = moved
        .refusal
        .map(|why| crate::shown(&why))
        .expect("refused");
    assert!(why.contains("screw is a thread's size"), "{why}");
}

#[path = "sizes_probes.rs"]
#[allow(clippy::all, clippy::pedantic, clippy::unwrap_used)]
mod probes;
