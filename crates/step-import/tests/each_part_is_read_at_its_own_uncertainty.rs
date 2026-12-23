//! **Each part of a file is read at the uncertainty its own context
//! declares** (`docs/DESIGN.md`, `[import]`), and a caller's ε_in stands
//! for every part.
//!
//! The witness is FreeCAD's two-part file: a 1 mm cube and a sphere of
//! radius 0.5 mm, each a representation with its own context. At
//! [`COARSE`] the cube reads as before and the sphere's radius lies in the
//! band, so a value that reached the other part would show either way
//! round.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, StepImportError, import_step};

const FILE: &str = include_str!("fixtures/freecad/twobody_importexport.step");
/// The cube's and the sphere's `UNCERTAINTY_MEASURE_WITH_UNIT`.
const CUBE: u64 = 191;
const SPHERE: u64 = 222;
/// 0.07 mm: ten times it is under the cube's side and over the sphere's
/// radius.
const COARSE: &str = "0.07";

/// The witness with `id`'s uncertainty (in millimetres) restated.
fn declaring(text: &str, id: u64, mm: &str) -> String {
    let old = format!("#{id} = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07)");
    assert_eq!(text.matches(&old).count(), 1, "#{id}'s record");
    text.replace(&old, &old.replace("1.E-07", mm))
}

fn import(text: &str, eps_in: Option<f64>) -> Result<StepImport, StepImportError> {
    import_step(text, &ImportOptions { eps_in }, Tol::witness())
}

/// The import's own ε_in, and each instance's.
fn read_at(import: StepImport) -> (f64, Vec<f64>) {
    match import {
        StepImport::Solid {
            eps_in, instances, ..
        } => (eps_in, instances.iter().map(|i| i.eps_in).collect()),
        StepImport::Wireframe { .. } => panic!("a solid was expected"),
    }
}

#[test]
fn two_parts_with_two_uncertainties_import_each_at_its_own() {
    let text = declaring(FILE, CUBE, COARSE);
    let (whole, parts) = read_at(import(&text, None).unwrap_or_else(|e| panic!("{}", e.render())));
    let [cube, sphere] = parts.as_slice() else {
        panic!("two parts, got {parts:?}");
    };
    assert!((cube - 7e-5).abs() < 1e-18, "the cube's own: {cube:e}");
    assert!(
        (sphere - 1e-10).abs() < 1e-22,
        "the sphere's own: {sphere:e}"
    );
    assert_eq!(whole, *cube, "the import reports the coarsest");
}

#[test]
fn a_part_too_coarse_for_its_own_features_refuses_whatever_the_other_declares() {
    let err = import(&declaring(FILE, SPHERE, COARSE), None).unwrap_err();
    let message = err.render();
    assert!(
        message.contains("a sphere's radius, which must be positive")
            && message.contains("declared ε_in = 7e-5 m"),
        "the sphere is read at its own ε_in: {message}"
    );
}

#[test]
fn a_callers_eps_in_stands_for_every_part() {
    let text = declaring(&declaring(FILE, SPHERE, COARSE), CUBE, "0.001");
    let (whole, parts) =
        read_at(import(&text, Some(1e-10)).unwrap_or_else(|e| panic!("{}", e.render())));
    assert_eq!((whole, parts), (1e-10, vec![1e-10, 1e-10]));
}

/// Two values inside one part's context leave that part no single ε_in,
/// and a caller's settles it.
#[test]
fn one_part_declaring_two_uncertainties_refuses_unless_the_caller_states_one() {
    let two = FILE.replace(
        "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#222))",
        "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#222,#191))",
    );
    assert_ne!(two, FILE);
    let two = declaring(&two, CUBE, "0.001");
    match import(&two, None) {
        Err(StepImportError::MalformedRecord { expected, .. }) => assert!(
            expected.contains("one representation context declaring several"),
            "{expected}"
        ),
        other => panic!("an ambiguous part refuses, got {other:?}"),
    }
    assert_eq!(
        read_at(import(&two, Some(1e-10)).unwrap()).1,
        [1e-10, 1e-10]
    );
}

/// A part whose context declares none takes the one value the file
/// declares elsewhere.
#[test]
fn a_part_that_declares_none_takes_the_files_one_value() {
    let text = FILE.replace("GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#222)) ", "");
    assert_ne!(text, FILE);
    let text = declaring(&text, CUBE, "0.001");
    let (_, parts) = read_at(import(&text, None).unwrap_or_else(|e| panic!("{}", e.render())));
    assert_eq!(parts[0], parts[1]);
    assert!((parts[1] - 1e-6).abs() < 1e-20, "{parts:?}");
}
