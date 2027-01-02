//! The demo-document gallery: every document-authored scene, saved as
//! a `.pncad` a person can open in the viewer.
//!
//! # What this mode is for
//!
//! The GUI's acceptance shape is "open the application and load one of
//! the existing demo documents through a file dialog". That needs the
//! documents to exist as files. This mode writes them, from the SAME
//! authoring functions the tour renders — never a second authoring,
//! which would make the gallery evidence about itself rather than
//! about the scenes (`memories/demo-purpose.md`).
//!
//! # Which scenes are here, and which are not
//!
//! The document-authored scenes are the ones that build a `Doc` and
//! evaluate it: **bracket, checks, ring, diefillet, heatsink, teapot,
//! impeller, plate, chain, clevis, soapdish, s_duct, duct_adapter,
//! spring, stool**, plus **assembly**, whose documents are a workspace of several
//! files and are written by that scene's own store. `plate` is the document the
//! tolerance and plate-density cells share, and `chain` the one the
//! chain-density and certified chain cells share, at its four links.
//! Each document places what its scene means as its product; the
//! denotation table below says what that is per scene, and where it is
//! other than the part the scene is about, why. The rest of the tour
//! drives the kernel API directly and has no document to save; they join
//! the gallery as they are re-authored, which is per-scene library work
//! and independent of the GUI.
//!
//! The folder is a store ([`Workspace`]), as the viewer's own Save
//! takes it to be: its save validates each document, and refuses two
//! that claim one identity. A run first deletes the files that it is
//! about to write, since a store refuses to write over a document that
//! this build, or this run's ε, cannot read. Anything else in the folder
//! is the reader's own and stays, and a `.pncad` of theirs whose header
//! does not read stops the run, by name.

use std::path::PathBuf;

use pncad::document::{
    CancelToken, CheckId, ChecksConfig, EvalOptions, ProfileDoc, evaluate, run_checks,
};
use pncad::geom_core::Tol;
use pncad::workspace::{Missing, Replaces, Workspace};

/// Write the gallery into `dir` (default `gallery/`).
pub fn run(dir: Option<String>, tol: Tol) {
    let dir = PathBuf::from(dir.unwrap_or_else(|| "gallery".to_owned()));
    std::fs::create_dir_all(&dir).expect("create the gallery directory");

    println!("demo-document gallery → {}", dir.display());
    let documents = [
        ("bracket", crate::bracket::gallery_document(tol)),
        ("checks", crate::checks::gallery_document(tol)),
        ("ring", crate::ring::gallery_document(tol)),
        ("diefillet", crate::diefillet::gallery_document(tol)),
        ("heatsink", crate::heatsink::gallery_document(tol)),
        ("teapot", crate::teapot::gallery_document(tol)),
        ("impeller", crate::impeller::gallery_document(tol)),
        ("plate", crate::plate::gallery_document(tol)),
        ("chain", crate::chain::gallery_document(tol)),
        ("clevis", crate::clevis::gallery_document(tol)),
        ("soapdish", crate::soapdish::gallery_document(tol)),
        ("s_duct", crate::skinned::s_duct_gallery_document(tol)),
        ("duct_adapter", crate::adapter::gallery_document(tol)),
        ("spring", crate::springs::document(tol).0),
        ("stool", crate::stool::gallery_document(tol)),
    ];
    for (name, _) in &documents {
        let last = dir.join(format!("{name}.pncad"));
        match std::fs::remove_file(&last) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("cannot clear {}: {error}", last.display()),
        }
    }
    let mut store = Workspace::open(&dir)
        .unwrap_or_else(|error| panic!("the gallery's folder does not open as a store: {error}"));
    for (name, doc) in &documents {
        write_one(&mut store, name, doc, tol);
    }

    // The assembly scene's documents are a WORKSPACE — several files
    // that reference one another by content pin — so they are written
    // by that scene's own store rather than by the loop above. Running
    // its stops is what populates it, exactly as the ordinary tour run
    // does.
    let work = dir.join("assembly");
    let stops = crate::assembly::stops(&work, tol);
    let assembly_files = std::fs::read_dir(&work)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.path().extension().is_some_and(|x| x == "pncad"))
                .count()
        })
        .unwrap_or(0);
    println!(
        "   assembly/: {assembly_files} document(s) from {} stop(s)",
        stops.len()
    );
    println!(
        "gallery complete: {} standalone document(s) + {assembly_files} assembly document(s)",
        documents.len()
    );
    println!("   open one with: cargo run -p viewer --features app  (Open… in the toolbar)");
}

/// Save one document, loudly.
///
/// The store validates before it writes. A document it refuses is a
/// finding about that scene, not something to skip past, so this
/// panics rather than logging and continuing.
fn write_one(store: &mut Workspace, name: &str, doc: &ProfileDoc, tol: Tol) {
    let path = store
        .save_at(
            doc,
            format!("{name}.pncad"),
            Replaces::Overwrite,
            &[],
            Missing::Refuse,
            tol,
        )
        .unwrap_or_else(|error| panic!("the {name} document does not save: {error}"));
    let bytes = std::fs::metadata(&path)
        .unwrap_or_else(|error| panic!("cannot read back {}: {error}", path.display()))
        .len();
    println!(
        "   {name}.pncad — {} node(s), {} placement(s), {} byte(s){}",
        doc.len(),
        doc.placements().len(),
        bytes,
        advisory(doc, tol)
    );
}

/// What the advisory registry says about the document being written,
/// as a phrase for the line above.
///
/// **Why the exporter says it at all.** A gallery document's whole job
/// is to be opened in the viewer, and the viewer runs this same
/// registry on every landing — so a scene whose document reports a
/// finding ships a picture that is wrong in a way only the badge
/// explains. The die shipped exactly that for as long as this exporter
/// has existed: two bodies in its product, one sitting on the other, the pips
/// filled in and the outer faces z-fighting (#1162 diagnosed it; the
/// at-rest check is what reports it). Writing the count here
/// means the next one is noticed when it is WRITTEN rather than when
/// someone opens the file and wonders what they are looking at.
///
/// A count, never a verdict: the registry reports, it does not gate
/// (`editor_core::checks`), and the scenes that report today —
/// `checks`, whose finding is its subject, the teapot, whose union
/// meets where no name says it does, and the chain, whose pins stand
/// inside bars with no bores — are no reason to refuse their files.
fn advisory(doc: &ProfileDoc, tol: Tol) -> String {
    let evaluation = evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), tol)
        .expect("nothing stops the run");
    match run_checks(
        doc,
        &evaluation,
        &ChecksConfig::default(),
        &pncad::document::Stop::default(),
        tol,
    ) {
        Err(error) => format!(" — the check registry refused: {}", error.spoken(doc)),
        Ok(report) if report.findings.is_empty() => String::new(),
        Ok(report) => {
            let at_rest = report
                .findings
                .iter()
                .filter(|finding| finding.check == CheckId::AtRest)
                .count();
            format!(
                " — {} finding(s), {at_rest} of them at rest",
                report.findings.len()
            )
        }
    }
}
