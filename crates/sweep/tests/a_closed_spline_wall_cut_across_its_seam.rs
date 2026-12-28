//! **A closed spline wall cut across its seam, by the booleans.** The wall
//! (`topo::test_support::straight_barrel`) is one spline net closed in `u`,
//! cut into two faces by generators, its seam inside one of them. A partner
//! whose section with the wall runs through the seam has an edge whose image
//! breaks there, and leaves a face that lies across it: the image, the
//! certificate, the volume and the mesh all read the wall past its seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use mesh::validate::{check_mesh, check_volume};
use topo::test_support::{
    barrel, barrel_section, barrel_solid, finished, straight_barrel, volume_at,
};
use topo::{Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The volume of the wall's solid, cut into two faces at `cuts`, less
/// `partner`, and its half-width, meshed too: the mesh is closed and its
/// volume the body's to δ times its area.
fn left_by(cuts: (f64, f64), partner: Body<f64>) -> (f64, f64) {
    left_of(barrel_solid(&straight_barrel(), cuts, tol()), partner)
}

/// [`left_by`]'s volume, of the solid `wall`.
fn left_of(wall: Body<f64>, partner: Body<f64>) -> (f64, f64) {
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

/// The wall's cuts on either side of a quarter of its turn: far enough apart
/// that its rims certify at ε 1e-12
/// (`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
const APART: (f64, f64) = (0.2, 0.7);

/// The half space above `y = d`, as a brick past the wall.
fn above(d: f64) -> Body<f64> {
    sweep::test_support::brick((-3.0, 3.0), (d, 3.0), (-1.0, 2.0), tol())
}

/// The area of the wall's section between `y = 0` and `y = d`, for `d` from 0
/// to 1: twice `∫ x dy` along its parabolas up to `y = d`. Each has its ends
/// on the unit circle an eighth of `π` apart and its middle control point at
/// the 16-gon's corner between them, so `x dy/dt` is a cubic in `t`, which
/// Simpson's rule integrates exactly.
fn strip(d: f64) -> f64 {
    let half = std::f64::consts::PI / 16.0;
    let mut area = 0.0;
    for k in 0..4 {
        let on = |j: i32, r: f64| {
            let (y, x) = (f64::from(2 * k + j) * half).sin_cos();
            (r * x, r * y)
        };
        let (p, q, r) = (on(0, 1.0), on(1, 1.0 / half.cos()), on(2, 1.0));
        if p.1 >= d {
            break;
        }
        let (rise, bend) = (2.0 * (q.1 - p.1), p.1 - 2.0 * q.1 + r.1);
        let up = d - p.1;
        let end = (2.0 * up / (rise + (rise * rise + 4.0 * bend * up).max(0.0).sqrt())).min(1.0);
        let run = |t: f64| {
            let x = p.0 * (1.0 - t).powi(2) + 2.0 * q.0 * t * (1.0 - t) + r.0 * t * t;
            x * (rise + 2.0 * bend * t)
        };
        area += end / 6.0 * (run(0.0) + 4.0 * run(0.5 * end) + run(end));
    }
    2.0 * area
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
        let (left, pad) = left_by(APART, above(d));
        let want = 0.5 * barrel_section() + side * strip(5e-3);
        let off = (left - want).abs();
        assert!(
            off <= pad + 1e-14 && pad < 1e-4,
            "{d}: {left} is left to {pad:e}, not {want}"
        );
    }
}

/// **A half space whose plane holds the seam leaves half the solid**, the
/// half on either side, of a straight wall and of a bulging one, both
/// symmetric about it.
///
/// *Breaks if* a section along the seam is listed as two arcs, one on each
/// side of the chart (the operation refuses `PadsMeet`), or as a line that
/// ends on neither rim (it refuses `CurvedPairUnsupported`).
#[test]
fn a_half_space_through_the_seam_leaves_half() {
    for (wall, name) in [
        (straight_barrel(), "straight"),
        (barrel(1.0, 0.0), "bulging"),
    ] {
        let solid = || barrel_solid(&wall, APART, tol());
        let whole = volume_at(name, &finished(name, solid(), tol()), tol(), 1e-5);
        for y in [(0.0, 3.0), (-3.0, 0.0)] {
            let half = sweep::test_support::brick((-3.0, 3.0), y, (-1.0, 2.0), tol());
            let (left, pad) = left_of(solid(), half);
            let pad = pad + 0.5 * whole.volume_pad;
            assert!(
                (left - 0.5 * whole.volume).abs() <= pad + 1e-14 && pad < 1e-4,
                "{name}, less y in {y:?}: {left} is left to {pad:e} of {}",
                whole.volume
            );
        }
    }
}

/// **A brick with a face through the seam and two edges ending on it takes
/// its closed form from the wall**, in either operand order: the wall's
/// section between `y = 0` and `y = 0.13` ([`strip`]'s half), less what lies
/// inside `x = 0.5`, 0.3 high.
///
/// *Breaks if* a section along the seam is listed as two arcs (the operation
/// refuses `PadsMeet`), or the seam's normal is not read where the brick's
/// edges end (it refuses `NormalAtSplineCrease`).
#[test]
fn a_brick_cornered_on_the_seam_meets_the_wall_in_its_closed_form() {
    let wall = finished(
        "the wall",
        barrel_solid(&straight_barrel(), APART, tol()),
        tol(),
    );
    let brick = finished(
        "the brick",
        sweep::test_support::brick::<f64>((0.5, 1.5), (0.0, 0.13), (0.3, 0.6), tol()),
        tol(),
    );
    let want = 0.3 * (0.5 * strip(0.13) - 0.5 * 0.13);
    for (order, a, b) in [
        ("wall first", &wall, &brick),
        ("brick first", &brick, &wall),
    ] {
        let result = topo::intersect(a, b, tol());
        let Ok(BooleanResult::Body(built)) = result else {
            panic!("{order}: the two meet in a body: {result:?}");
        };
        let read = volume_at(order, &built.body, tol(), 1e-5);
        assert!(
            (read.volume - want).abs() <= read.volume_pad + 1e-14 && read.volume_pad < 1e-6,
            "{order}: {} to {:e}, not {want}",
            read.volume,
            read.volume_pad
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
    let rod =
        sweep::test_support::cylinder_of_arcs_at(3, 0.3, Point2::new(1.2, 0.03), -1.0, 3.0, tol());
    let (left, pad) = left_by(APART, rod);
    let want = barrel_section() - taken;
    let off = (left - want).abs();
    assert!(
        off <= pad + 1e-14 && pad < 1e-4,
        "{left} is left to {pad:e}, not {want}"
    );
}

/// The half space above `y = d` cut from a wall split at `cut` of a turn on
/// either side of its seam leaves the section's closed form below it.
fn cut_clear_of_the_seam(cut: f64, d: f64) {
    let (left, pad) = left_by((cut, 1.0 - cut), above(d));
    let want = 0.5 * barrel_section() + strip(d);
    let off = (left - want).abs();
    assert!(
        off <= pad + 1e-14 && pad < 1e-4,
        "{cut}: {left} is left to {pad:e}, not {want}"
    );
}

/// **A wall split evenly about its seam is described there**: its face
/// across the seam has rims whose middles are on the seam to the last bit,
/// which is where each is read against the plane it ends on, and the half
/// space above `y = 0.85` leaves those rims whole.
///
/// *Breaks if* a tangent-continuous seam reads no normal
/// (`EdgeUndescribed { failure: Crease }`).
#[test]
fn a_wall_split_evenly_about_its_seam_is_cut_clear_of_it() {
    cut_clear_of_the_seam(0.15, 0.85);
}

/// The same with a narrow face across the seam, a tenth of a turn wide. The
/// other face's rims are nine tenths of a turn, whose images do not certify
/// at ε 1.37e-12, so the wall itself is not built there
/// (`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
#[test]
fn a_narrow_face_about_the_seam_is_cut_clear_of_it() {
    if tol().eps() < 5e-12 {
        test_utils::vacuity::stood_down(
            "a_narrow_face_about_the_seam_is_cut_clear_of_it",
            "a cut of a wall whose rims do not certify at this ε",
        );
        return;
    }
    cut_clear_of_the_seam(0.05, 0.59);
}
