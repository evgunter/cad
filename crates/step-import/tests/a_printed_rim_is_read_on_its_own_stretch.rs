//! **A printed curve is read against the nearest stretch of its built one,
//! and the built one against the printed** (`[import]`, D7 step 2;
//! `crates/step-import/src/stand_off.rs`, `geom::NearestOn`). Prisms on a
//! spline wall (`fixtures/doubling/`, each written by the generator beside
//! it): a wall that winds beside itself, one with a bulb behind a neck
//! narrower than the file's uncertainty, and a rim that runs back along its
//! wall on its way.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, NormalizationKind, StepImport, StepImportError, import_step};

fn import(name: &str) -> Result<StepImport, StepImportError> {
    let path = format!(
        "{}/tests/fixtures/doubling/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    import_step(&text, &ImportOptions::default(), Tol::witness())
}

/// The volume of `name`'s one solid (m³), and its greatest carrier move.
fn imported(name: &str) -> (f64, f64) {
    let (body, normalizations) = match import(name) {
        Ok(StepImport::Solid {
            body,
            normalizations,
            ..
        }) => (body, normalizations),
        Ok(_) => panic!("{name}: a solid was expected"),
        Err(e) => panic!("{name}: {}", e.render()),
    };
    let moved = normalizations
        .iter()
        .filter_map(|n| match n.kind {
            NormalizationKind::CarrierBuilt { moved_by } => Some(moved_by),
            _ => None,
        })
        .fold(0.0, f64::max);
    let tol = Tol::witness();
    let finished = topo::test_support::finished(name, body.into_body(), tol);
    let volume = topo::test_support::pinned_volume(name, &finished, tol).volume;
    (volume, moved)
}

/// The message `name` refuses with.
fn refused(name: &str) -> String {
    match import(name) {
        Ok(_) => panic!("{name}: imported"),
        Err(e) => e.to_string(),
    }
}

/// **A sound file is not told that it misses itself**: the wall's rims are
/// printed at most 1e-7 m off along each axis, inside the file's 1e-6 m. Red
/// where a foot on another stretch of the wall is taken as the nearest:
/// "miss each other by 0.6959 m".
#[test]
fn a_rim_beside_another_stretch_of_its_wall_imports() {
    let (_, moved) = imported("wave");
    let band = Tol::witness().eps().max(1e-6);
    assert!(
        moved > 0.0 && moved <= 3.0_f64.sqrt() * 1e-7 + band / 8.0,
        "the rims' own nudge, bounded: {moved:e}"
    );
}

/// **A rim that cuts across a neck is no rim of the bulb behind it**, though
/// every point of it lies on the wall within the file's uncertainty. The
/// same wall with its rim printed whole imports, at its closed-form volume.
#[test]
fn a_rim_across_a_neck_refuses_and_round_the_bulb_imports() {
    let message = refused("neck_cut");
    assert!(
        message.contains("(step_import::Reading::EdgeOnDescription)"),
        "refused at the edge's description: {message}"
    );
    let (volume, _) = imported("neck_whole");
    assert!((volume - 3.660_081).abs() <= 1e-9, "{volume}");
}

/// **The ledger says how far the wall runs from a rim that cuts across a
/// shallow bulb**: the bulb is 0.96 mm deep, inside ten times the file's
/// 0.1 mm, so the body comes in with it, while no point of the rim stands a
/// tenth of a millimetre off the wall. Red if the move reported is the rim's
/// alone.
#[test]
fn a_bulb_a_rim_cuts_across_is_reported_at_its_depth() {
    let (_, moved) = imported("bulb_shallow_cut");
    assert!(moved > 7e-4 && moved < 1e-3, "{moved:e}");
}

/// **A rim that runs back along its wall and on again** covers it, and
/// imports at the wall's volume; one that runs back at its middle, where its
/// sense is read, refuses saying so.
#[test]
fn a_rim_that_doubles_back_imports_or_says_why_not() {
    let (volume, _) = imported("doubled_along");
    assert!((volume - 3.575).abs() <= 1e-9, "{volume}");
    let message = refused("doubled_back");
    assert!(
        message.contains("runs back along it at its middle"),
        "{message}"
    );
}
