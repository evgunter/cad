//! **A spline wall put back together meshes as one face**: the cube with a
//! domed top, its top cut in two and merged, whose mesh reads the outline
//! the merge leaves.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use mesh::validate::{check_mesh, signed_volume};
use topo::test_support::{finished, notched_dome};

/// The merged body's mesh closes on the domed cube's volume, `1 + 1.6/36`,
/// as δ falls.
///
/// *Breaks if* the merge leaves the top an outline that is not the whole
/// top's: the notch is a quarter of it.
#[test]
fn a_notch_merged_back_meshes_to_the_domed_cube() {
    let tol = Tol::witness();
    let (mut body, _) = notched_dome(tol);
    let outcome = body.merge_coplanar_faces(tol).expect("the run merges");
    assert_eq!(outcome.groups.len(), 1, "{outcome:?}");
    let body = finished("the domed cube", body, tol);
    for (delta, within) in [(1e-2, 1e-2), (2e-3, 2e-3)] {
        let mesh = mesh::tessellate(&body, delta, tol).unwrap();
        check_mesh(&mesh).expect("watertight, manifold, outward");
        let off = signed_volume(&mesh) - (1.0 + 1.6 / 36.0);
        assert!(off.abs() < within, "δ = {delta:e}: {off:e} off");
    }
}
