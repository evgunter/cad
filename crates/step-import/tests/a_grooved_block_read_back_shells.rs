//! **A block with a groove and a closed slot narrower than two walls shells
//! when it is read back from STEP**, to the volume counted on its grid.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::cut_block::CutBlock;

use crate::common;

#[test]
fn a_grooved_block_read_back_shells() {
    let (tol, mm) = (Tol::witness(), 1e-3);
    let range = |(lo, hi): (f64, f64)| (lo * mm, hi * mm);
    let part = CutBlock {
        block: [(0.0, 60.0), (0.0, 40.0), (0.0, 30.0)].map(range),
        cuts: vec![
            [(15.0, 18.0), (-1.0, 41.0), (10.0, 31.0)].map(range),
            [(40.0, 40.5), (10.0, 30.0), (10.0, 31.0)].map(range),
        ],
    };
    let text = step_string(&part.body(tol), &StepOptions::default(), tol).unwrap();
    let back = match import_step(&text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("imported as no solid: {other:?}"),
        Err(e) => panic!("import: {}", e.render()),
    };
    let t = 2.0 * mm;
    let out = topo::shell(&back, t, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("shells, got {e}"))
        .body;
    let got = topo::mass_properties(&out, tol, topo::test_support::pinned_resolution(tol))
        .expect("the walls are measured")
        .enclosure;
    let slack = got.volume_pad + tol.eps() * 0.1 + 1e-15;
    assert!(
        (got.volume - part.walls(t)).abs() <= slack,
        "volume {} (pad {}), want {}",
        got.volume,
        got.volume_pad,
        part.walls(t)
    );
}
