//! **An imported edge between two planes stores a point of its line in
//! the session box.** The import rebuilds a flat part's straight edges as
//! the lines its planes meet in, and the session-box door asks the point
//! each line stores: a skew edge near a corner of the box runs, past its
//! ends, out of the box, and its foot from the world's origin can be out
//! there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use topo::test_support::{brick, finished, split_plane};

/// **A block 1.98 km across with a corner cut off askew imports**, from a
/// file declaring 1e-7 m. At the least ε the door reads 1,002 m, and two
/// of the cut's edges have their feet from the origin 1,133 m out along an
/// axis, their own points within 990 m. Its second round trip prints what
/// its first did. *Breaks if* the import stores the line of two planes at
/// its foot from the origin wherever that is, or at a place the printed
/// edge moves.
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
    let options = ImportOptions { eps_in: Some(1e-7) };
    let trip = |text: &str| match import_step(text, &options, tol) {
        Ok(StepImport::Solid { body, .. }) => {
            step_string(&body, &StepOptions::default(), tol).unwrap()
        }
        Ok(_) => panic!("the part imports as a solid"),
        Err(refused) => panic!("the part imports: {refused}"),
    };
    let first = trip(&trip(&text));
    assert_eq!(first, trip(&first), "the second round trip moved");
}
