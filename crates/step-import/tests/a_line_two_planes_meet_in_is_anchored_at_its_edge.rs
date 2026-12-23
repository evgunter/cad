//! **An imported edge between two planes stores a point of its own
//! piece.** The import rebuilds a flat part's straight edges as the lines
//! its planes meet in, and the session-box door asks the point each line
//! stores: a skew edge near a corner of the box runs, past its ends, out
//! of the box, and its foot from the world's origin can be out there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, import_step};
use topo::test_support::{brick, finished, split_plane};

/// **A block 1.98 km across with a corner cut off askew imports**, from a
/// file declaring 1e-7 m. At the least ε the door reads 1,002 m, and two
/// of the cut's edges have their feet from the origin 1,133 m out along an
/// axis, their own points within 990 m. *Breaks if* the import anchors the
/// line of two planes anywhere but at the edge.
#[test]
fn a_big_block_with_a_skew_corner_cut_imports() {
    let tol = Tol::witness();
    let e = 990.0;
    let block = brick::<f64>((-e, e), (-e, e), (-e, e), tol);
    let normal = Vec3::new(0.07, 0.3, 1.0).normalize();
    let plane = split_plane(Point3::new(e, e, e) - normal * (0.05 * e), normal, tol);
    let cut = topo::split(&finished("the block", block, tol), &plane, tol).unwrap();
    let part = cut.below.body().expect("the cut leaves the block's middle");
    let text = step_string(part, &StepOptions::default(), tol).unwrap();
    let options = ImportOptions {
        eps_in: Some(1e-7),
        ..ImportOptions::default()
    };
    if let Err(refused) = import_step(&text, &options, tol) {
        panic!("the part imports: {refused}");
    }
}
