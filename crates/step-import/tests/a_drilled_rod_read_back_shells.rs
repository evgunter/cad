//! **A drilled rod read back from STEP shells as the one it was written
//! from**: a hole crossing a run at a slant, whose loop on the run is
//! long and thin. The records of an imported body are not the ones the
//! cut makes, and `shell` moves each corner of the loop by them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::slanted_hole::{drilled_at_a_slant, drilled_at_a_slant_volume};

use crate::common;

/// [`drilled_at_a_slant`] written out, read back and shelled by `t`, against the
/// wall's closed volume.
fn read_back_shells(degrees: f64, hole: f64, t: f64) {
    let tol = Tol::witness();
    let name = format!("{degrees} degrees, a hole of {hole}, by {t}");
    let body = drilled_at_a_slant(degrees, hole, (0.0, 0.0), tol);
    let text = step_string(&body, &StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{name}: export: {e:?}"));
    let back = match import_step(&text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{name}: imported as no solid: {other:?}"),
        Err(e) => panic!("{name}: import: {}", e.render()),
    };
    let shelled = topo::shell(&back, t, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{name}: shell: {e}"));
    topo::validate_geometric(&shelled.body, tol)
        .unwrap_or_else(|e| panic!("{name}: tier 3 refuses it: {e:?}"));
    let of = |inset| drilled_at_a_slant_volume(degrees, hole, inset);
    let want = of(0.0) - of(t);
    let got = shelled
        .body
        .measure(topo::test_support::pinned_resolution::<f64>(tol))
        .expect("the shell measures")
        .enclosure;
    assert!(
        (got.volume - want).abs() <= got.volume_pad + 1e-7 * want,
        "{name}: {} ± {} against {want}",
        got.volume,
        got.volume_pad
    );
}

/// A corner at the loop's tip lands past the reach that its edge's middle
/// asks for.
#[test]
fn a_tip_that_outruns_its_edges_middle() {
    read_back_shells(25.0, 0.003, 0.0005);
}

/// A corner's old place is nearer the widened hole's far side.
#[test]
fn a_corner_nearer_the_far_side() {
    read_back_shells(45.0, 0.0015, 0.0025);
}

/// An edge's old end stands between the widened loop's two sides.
#[test]
fn an_end_between_the_loops_two_sides() {
    read_back_shells(28.0, 0.0015, 0.0025);
}
