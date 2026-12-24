//! **A face across the seam of its closed spline wall meshes on the wall**:
//! the lane reads its net repeated past the seam
//! (`geom_brep::chart_over`), and its rims have a chord point on the seam's
//! line, a crease of that net.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::ChartAxis;
use geom_core::Tol;
use mesh::validate::{check_mesh, check_volume, signed_volume};
use topo::test_support::{
    barrel, barrel_solid, barrel_solid_split_on_the_seam, barrel_volume, finished, pinned_volume,
};

/// The barrel meshes wherever its wall is cut, each mesh's volume the closed
/// form's to a fifth of what reading the net's extension puts it off by.
///
/// *Breaks if* the lane evaluates or bounds the net past its domain on the
/// boundary cell's extension (cut at `0.2` and `0.7` the volume is `0.15`
/// off, with no error), or if a rim has no chord point where it crosses the
/// seam (the lane refuses the crease).
#[test]
fn a_barrel_meshes_wherever_its_wall_is_cut() {
    let tol = Tol::witness();
    for (period, cuts) in [(1.0, (0.2, 0.7)), (1.0, (0.05, 0.95)), (1.1, (0.33, 1.045))] {
        let body = barrel_solid(&barrel(period, 0.0), cuts, tol);
        let body = finished("the barrel", body, tol);
        let area = pinned_volume("the barrel", &body, tol).surface_area;
        let delta = 2e-2;
        let mesh = mesh::tessellate(&body, delta, tol)
            .unwrap_or_else(|e| panic!("cut at {cuts:?}, δ = {delta:e}: {e:?}"));
        check_mesh(&mesh).expect("watertight, manifold, outward");
        check_volume(&mesh, barrel_volume(), area, delta)
            .unwrap_or_else(|e| panic!("cut at {cuts:?}, δ = {delta:e}: {e:?}"));
        let off = signed_volume(&mesh) - barrel_volume();
        assert!(off.abs() < 0.03, "cut at {cuts:?}: {off:e} off");
    }
}

/// A face across the seam bounded by iso lines alone meshes on the wall: its
/// mesh's volume closes on the closed form as δ falls.
///
/// *Breaks if* the lane lays the lifted loop on the net's extension (the
/// volume settles `2.2e-2` too large, with no error).
#[test]
fn a_face_of_iso_rows_across_the_seam_meshes_on_the_wall() {
    let tol = Tol::witness();
    let body =
        barrel_solid_split_on_the_seam(&barrel(1.0, 0.0), ChartAxis::U, (0.0625, 0.875), tol);
    let body = finished("the barrel", body, tol);
    for (delta, within) in [(2e-2, 1e-2), (5e-3, 2e-3)] {
        let mesh = mesh::tessellate(&body, delta, tol).unwrap();
        check_mesh(&mesh).expect("watertight, manifold, outward");
        let off = signed_volume(&mesh) - barrel_volume();
        assert!(off.abs() < within, "δ = {delta:e}: {off:e} off");
    }
}
