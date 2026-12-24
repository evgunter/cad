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

/// The volume of the wall's solid less `partner` and its half-width, meshed
/// too: the mesh is closed and its volume the body's to δ times its area.
fn left_by(partner: Body<f64>) -> (f64, f64) {
    left_of((0.2, 0.7), partner)
}

/// [`left_by`], the wall in two faces cut at `cuts`, which are far enough
/// apart that its rims certify at ε 1e-12
/// (`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
fn left_of(cuts: (f64, f64), partner: Body<f64>) -> (f64, f64) {
    let wall = barrel_solid(&straight_barrel(), cuts, tol());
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
    (read.volume, read.volume_pad)
}

/// The area of the wall's section between `y = 0` and `y = d`, inside its
/// first parabola: `(1, 0)`, `(1, tan h)`, `(cos 2h, sin 2h)` with `h` half a
/// side's turn, so `x = 1 − (1 − cos 2h)t²` and `y` a quadratic in `t`. It is
/// two wide less what the parabola falls in, `4.0e-8` at five millimetres.
fn strip(d: f64) -> f64 {
    let (s, c) = (std::f64::consts::PI / 16.0).sin_cos();
    let (rise, up) = (2.0 * s / c, 2.0 * s * c);
    let bend = up - rise;
    let t = 2.0 * d / (rise + (rise * rise + 4.0 * bend * d).sqrt());
    let fallen = 2.0 * s * s * (rise * (t.powi(3) / 3.0 - t.powi(4) / 2.0) + up * t.powi(4) / 2.0);
    2.0 * (d - fallen)
}

/// **A half space whose plane runs up the wall five millimetres off its
/// seam, on either side of it, leaves the solid's closed form**: the half on
/// the far side of `y = 0`, about which the wall is symmetric, and the strip
/// between ([`strip`]) more or less. The rims it cuts run past the seam by
/// those five millimetres.
///
/// *Breaks if* the section's image stops at the seam, or the foot of a point
/// on the seam's low side does (the operation refuses), or the face left
/// across it is measured on the net's extension.
#[test]
fn a_half_space_beside_the_seam_leaves_its_closed_form() {
    for side in [1.0, -1.0] {
        let d = side * 5e-3;
        let (left, pad) = left_by(sweep::test_support::brick(
            (-3.0, 3.0),
            (d, 3.0),
            (-1.0, 2.0),
            tol(),
        ));
        let want = 0.5 * barrel_section() + side * strip(5e-3);
        let off = (left - want).abs();
        assert!(
            off <= pad + 1e-14 && pad < 1e-4,
            "{d}: {left} is left to {pad:e}, not {want}"
        );
    }
}

/// **A round notch down the wall across its seam**: a rod of radius 0.3
/// parallel to the axis, centred off the seam, whose two section lines run
/// up the wall on either side of it, so the seam is cut from both rims. What
/// it takes is the disc's part inside the wall's section, integrated apart
/// from the kernel: Green's theorem round its boundary, by Gauss's rule along
/// the section's parabolas and in closed form along the rod's arc.
#[test]
fn a_notch_across_the_seam_leaves_its_volume() {
    let taken = 0.027_614_388_455_888;
    let (left, pad) = left_by(sweep::test_support::cylinder_of_arcs_at(
        3,
        0.3,
        Point2::new(1.2, 0.03),
        -1.0,
        3.0,
        tol(),
    ));
    let want = barrel_section() - taken;
    let off = (left - want).abs();
    assert!(
        off <= pad + 1e-14 && pad < 1e-4,
        "{left} is left to {pad:e}, not {want}"
    );
}

/// **A rim whose middle is on the seam is kept whole**: the wall is cut into
/// its faces a quarter turn apart, evenly about its seam, so the rims of the
/// face across it have their middles on it, where the edge's class is read.
/// A half space past `y = 0.8` leaves that face whole. What it takes is the
/// section past that line, integrated apart from the kernel along its
/// parabolas.
///
/// *Breaks if* a rim's class is read once at its middle: the seam is a line
/// the wall's normal may break across, and the cut refuses.
#[test]
fn a_rim_whose_middle_is_on_the_seam_is_kept_whole() {
    let taken = 0.163_638_431_679_563;
    let past = sweep::test_support::brick((-3.0, 3.0), (0.8, 3.0), (-1.0, 2.0), tol());
    let (left, pad) = left_of((0.125, 0.875), past);
    let want = barrel_section() - taken;
    let off = (left - want).abs();
    assert!(
        off <= pad + 1e-14 && pad < 1e-4,
        "{left} is left to {pad:e}, not {want}"
    );
}
