//! **A closed spline wall cut across its seam, by the booleans.** The wall
//! (`topo::test_support::straight_barrel`) is one spline net closed in `u`,
//! cut into two faces by generators, its seam inside one of them. A partner
//! whose section with the wall runs through the seam has an edge whose image
//! breaks there, and leaves a face that lies across it: the image, the
//! certificate, the volume and the mesh all read the wall past its seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use mesh::validate::{check_mesh, check_volume};
use topo::test_support::{barrel_section, barrel_solid, finished, straight_barrel, volume_at};
use topo::{Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The volume of the wall's solid less `partner`, meshed too: the mesh is
/// closed and its volume the body's to δ times its area.
fn left_by(partner: Body<f64>) -> f64 {
    let wall = barrel_solid(&straight_barrel(), (0.05, 0.95), tol());
    let wall = finished("the wall", wall, tol());
    let partner = finished("the partner", partner, tol());
    let result = topo::subtract(&wall, &partner, tol());
    let Ok(BooleanResult::Body(built)) = result else {
        panic!("the cut builds a body: {result:?}");
    };
    let read = volume_at("the cut", &built.body, tol(), 1e-5);
    let delta = 2e-2;
    let mesh = mesh::tessellate(&built.body, delta, tol())
        .unwrap_or_else(|e| panic!("the cut meshes: {e:?}"));
    check_mesh(&mesh).unwrap_or_else(|e| panic!("the mesh is closed: {e:?}"));
    check_volume(&mesh, read.volume, read.surface_area, delta)
        .unwrap_or_else(|e| panic!("the mesh holds the body: {e:?}"));
    read.volume
}

/// **A half space whose plane runs up the wall five millimetres off its
/// seam** leaves the solid's closed form: the half on the other side of
/// `y = 0`, about which the wall is symmetric, and the strip between, two
/// wide. The rims it cuts run past the seam by those five millimetres.
///
/// *Breaks if* the section's image stops at the seam (the operation
/// refuses), or the face left across it is measured on the net's extension.
#[test]
fn a_half_space_beside_the_seam_leaves_its_closed_form() {
    let d = 5e-3;
    let left = left_by(sweep::test_support::brick(
        (-3.0, 3.0),
        (d, 3.0),
        (-1.0, 2.0),
        tol(),
    ));
    let want = 0.5 * barrel_section() + 2.0 * d;
    assert!((left - want).abs() < 1e-5, "{left} is left, not {want}");
}

/// **A round notch down the wall across its seam**: a rod of radius 0.3
/// parallel to the axis, centred off the seam, whose two section lines run
/// up the wall on either side of it, so the seam is cut from both rims. What
/// it takes is the disc's part inside the wall's section, integrated apart
/// from the kernel (24 000 polar rays from the disc's centre against the
/// section's parabolas, each a polygon of 200 sides).
#[test]
fn a_notch_across_the_seam_leaves_its_volume() {
    let taken = 0.027_614_26;
    let left = left_by(sweep::test_support::cylinder_of_arcs_at(
        3,
        0.3,
        Point2::new(1.2, 0.03),
        -1.0,
        3.0,
        tol(),
    ));
    let want = barrel_section() - taken;
    assert!((left - want).abs() < 5e-6, "{left} is left, not {want}");
}
