//! **A sliver cut off a rod by a plane near its top is embedded in a few
//! hundred cells**: the slice `100 ε` thick at its middle and a metre long,
//! whose wall and flat share both its long edges. Every cell as wide as the
//! slice holds both, however short it is, so the walk halves the width
//! before the length (`topo::clearance`'s touching split, the strip rule).
//! By metres alone it halved the length down to cells about as short as the
//! slice is wide, and spent its budget of 65,536 pairs on a valid body.
#![allow(clippy::expect_used)]

use geom_core::{Band, Point2, Tol};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::test_support::extruded;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

/// The rod's radius.
const R: f64 = 0.5;

#[test]
fn a_slice_a_hundred_bands_thick_is_embedded_in_a_few_hundred_cells() {
    let tol = Tol::witness();
    let deep = 100.0 * tol.eps();
    let half = (deep * (2.0 * R - deep)).sqrt();
    let slice = extruded(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(-half, 0.0), 0.0),
            (Point2::new(half, 0.0), deep / half),
        ])],
        1.0,
        tol,
    );
    let of = topo::geometric(&slice, tol).expect("the slice passes tier 3");
    let faces = slice.faces().map(|(f, _)| f).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let band = Band::linear(tol).expect("the witness band");
    let report = embedded(&of, faces, band, budgets);
    assert_eq!(report.verdict, Embedding::Embedded, "{:?}", report.receipt);
    assert!(report.receipt.splits < 1_000, "{:?}", report.receipt);
}
