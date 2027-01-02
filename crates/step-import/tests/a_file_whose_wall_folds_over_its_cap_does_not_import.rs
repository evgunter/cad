//! **A STEP solid whose spline wall is folded back over its cap along part of
//! their edge does not import**, and the same loft with nothing folded does.
//! The files (`fixtures/folded-loft/`) are `step_export`'s, of the loft of
//! `crates/sweep/tests/a_loft_whose_wall_folds_over_its_cap_is_refused.rs` at
//! 0.006 inside and at 0.2 outside. The kernel refuses to build the first, so
//! it was written with that refusal taken out.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use topo::ValidationError;

#[test]
fn a_file_whose_wall_folds_over_its_cap_does_not_import() {
    let read = |file: &str| import_step(file, &ImportOptions::default(), Tol::witness());
    let sound = read(include_str!("fixtures/folded-loft/sound.step"));
    assert!(matches!(sound, Ok(StepImport::Solid { .. })), "{sound:?}");
    let folded = read(include_str!("fixtures/folded-loft/folded.step"));
    let folds = |finding: &ValidationError| {
        matches!(
            finding,
            ValidationError::MixedDihedral {
                stations: geom_brep::MixedStations::Fold { .. },
                ..
            }
        )
    };
    assert!(
        matches!(&folded, Err(StepImportError::TierInvalid { errors, .. })
            if errors.iter().any(folds)),
        "{folded:?}"
    );
}
