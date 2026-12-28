//! **A straight rim on a re-timed straight boundary of a spline wall
//! imports on that boundary** (`fixtures/retimed-rim/`): the M7-8 cube,
//! its bowed wall's two straight boundaries moved off their Greville
//! middles (the middle control at `z = 0.2`, not `0.5`), so each traces
//! its line non-affinely. The file states those two rims as two-point
//! splines, which promote to their lines.
//!
//! The straight boundaries are the wall's COLUMNS as the file is
//! committed, the iso rung's (`build::column_match`), and its ROWS in the
//! two planes beside it with the net transposed (`build::cap_row`). The
//! line arm that the two share (`build::line_on_column`) reads each as the
//! segment's locus, not the straight map an affine iso image of a `Line`
//! would read it as, so each rim is carried on the wall's own iso and
//! reports that carrier.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};

#[test]
fn each_straight_rim_is_carried_on_its_wall_boundary() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/retimed-rim/side_column.step"
    ))
    .unwrap();
    for (iso, text) in [("row", transposed(&text)), ("column", text)] {
        let normalizations = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { normalizations, .. }) => normalizations,
            Ok(StepImport::Wireframe { .. }) => panic!("a solid"),
            Err(e) => panic!("the cube with its rims the wall's {iso}s imports: {e}"),
        };
        for rim in [95, 101] {
            assert!(
                normalizations
                    .iter()
                    .any(|n| n.face == rim
                        && matches!(n.kind, NormalizationKind::CarrierBuilt { .. })),
                "rim #{rim} is carried on the wall's {iso}: {normalizations:?}"
            );
        }
    }
}

/// The cube with its bowed wall's net transposed, and its face turned to
/// match.
fn transposed(text: &str) -> String {
    let mut text = text.to_owned();
    for (was, is) in [
        (
            "((#81, #82, #83), (#84, #85, #86), (#87, #88, #89))",
            "((#81, #84, #87), (#82, #85, #88), (#83, #86, #89))",
        ),
        ("(#104), #90, .T.)", "(#104), #90, .F.)"),
    ] {
        assert_eq!(text.matches(was).count(), 1, "the file states {was}");
        text = text.replace(was, is);
    }
    text
}
