//! **A closed spline wall cut across its seam, by the booleans.** The barrel
//! (`topo::test_support::barrel`) is one spline net closed in `u`, cut into
//! two faces by generators, its seam inside one of them. A partner whose
//! section with the wall runs through the seam has an edge whose image breaks
//! there, and leaves faces that lie across it: the image, the certificate, the
//! volume and the mesh all read the wall past its seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use mesh::validate::{check_mesh, check_volume};
use topo::test_support::{barrel, barrel_solid, barrel_volume, finished, volume_at};
use topo::{AtRestBody, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The barrel, cut close on both sides of its seam.
fn wall() -> AtRestBody<f64> {
    let body = barrel_solid(&barrel(1.0, 0.0), (0.05, 0.95), tol());
    finished("the barrel", body, tol())
}

/// The volume of a boolean's one body, meshed too: the mesh is watertight and
/// its volume the body's to δ times its area.
fn measured(what: &str, result: Result<BooleanResult<f64>, topo::BooleanError>) -> f64 {
    let Ok(BooleanResult::Body(built)) = result else {
        panic!("{what} builds a body: {result:?}");
    };
    let read = volume_at(what, &built.body, tol(), 1e-5);
    let delta = 2e-2;
    let mesh = mesh::tessellate(&built.body, delta, tol())
        .unwrap_or_else(|e| panic!("{what} meshes: {e:?}"));
    check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}'s mesh is closed: {e:?}"));
    check_volume(&mesh, read.volume, read.surface_area, delta)
        .unwrap_or_else(|e| panic!("{what}'s mesh: {e:?}"));
    read.volume
}

/// **A half space whose plane runs up the wall five millimetres off its seam**
/// cuts the barrel at its closed form. The section is a line up the wall at
/// the seam's far side and one across it, and the piece kept holds the seam
/// or not. The barrel is symmetric about the plane `y = 0`, so the half kept
/// is half the barrel less the strip between, `2 d` wide at the wall's own
/// scale, whose integral up the height is `1.1`.
///
/// *Breaks if* the section's image stops at the seam (the operation
/// refuses), or a face left across it is measured on the net's extension.
#[test]
fn a_half_space_beside_the_seam_cuts_at_its_closed_form() {
    let d = 5e-3;
    let half = sweep::test_support::brick((-3.0, 3.0), (d, 3.0), (-1.0, 2.0), tol());
    let half = finished("the half space", half, tol());
    let kept = barrel_volume() / 2.0 - 2.0 * d * 1.1;
    let both = measured("the meet", topo::intersect(&wall(), &half, tol()));
    assert!((both - kept).abs() < 1e-5, "the meet is {both}, not {kept}");
    let rest = measured("the rest", topo::subtract(&wall(), &half, tol()));
    let want = barrel_volume() - kept;
    assert!((rest - want).abs() < 1e-5, "the rest is {rest}, not {want}");
}

/// **A round notch down the wall across its seam**: a cylinder of radius 0.3
/// parallel to the axis, centred off the seam, whose two section curves run
/// up the wall on either side of it, so the rims it cuts cross the seam. The
/// volume it takes is the disc's part inside the wall's section at each
/// height, integrated (a 24-point Gauss rule in the height, polar rays from
/// the disc's centre against the section's own parabolas).
#[test]
fn a_notch_across_the_seam_cuts_at_its_volume() {
    let taken = 0.076_941_7;
    let rod = sweep::test_support::cylinder_of_arcs_at(
        3,
        0.3,
        Point2::new(1.2, 0.03),
        -1.0,
        3.0,
        tol(),
    );
    let rod = finished("the rod", rod, tol());
    let rest = measured("the notched barrel", topo::subtract(&wall(), &rod, tol()));
    let want = barrel_volume() - taken;
    assert!((rest - want).abs() < 5e-5, "the rest is {rest}, not {want}");
}
