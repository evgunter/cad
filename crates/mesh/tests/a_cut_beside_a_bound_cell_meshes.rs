//! **Where a wall is cut does not set how finely it is meshed.** A rational
//! wall's second derivatives are bounded on sixteenths of each knot span, so
//! a cut at a sixteenth ends the face on one of those lines or within a
//! rounding of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol};
use mesh::TessellateError;
use mesh::validate::{check_mesh, check_volume, signed_volume};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::AtRestBody;
use topo::test_support::pinned_volume;

/// A loft of three circles over `0 ≤ z ≤ 1`, of radius
/// `1 + 1.2·z(1 − z)`: widest at mid-height, and one knot span tall.
/// Where `half`, its side of `y ≥ 0`.
fn barrel(half: bool, tol: Tol) -> AtRestBody<f64> {
    let section = |r: f64| {
        let back = if half { 0.0 } else { 1.0 };
        vec![bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), back),
        ])]
    };
    let sections: Vec<sweep::Section> = [1.0, 1.3, 1.0].map(section).into();
    let lofted = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 0.5, 1.0]), 2, tol)
        .expect("the loft builds");
    finished("the barrel", lofted.body.into_body(), tol)
}

/// The barrel's volume under height `z`: `π∫r²`.
fn under(half: bool, z: f64) -> f64 {
    let area = |a: f64, b: f64, c: f64| a * z + b * z.powi(2) / 2.0 + c * z.powi(3) / 3.0;
    // `r² = 1 + 2.4z − 0.96z² − 2.88z³ + 1.44z⁴`
    let whole = area(1.0, 2.4, -0.96) - 2.88 * z.powi(4) / 4.0 + 1.44 * z.powi(5) / 5.0;
    PI * whole * if half { 0.5 } else { 1.0 }
}

/// The triangles of the barrel's part above height `z`, or below it: its
/// mesh closed, and its volume the closed form's within δ on its boundary.
fn triangles(half: bool, z: f64, above: bool, delta: f64, tol: Tol) -> usize {
    let what = format!("half {half}, cut at {z}, above {above}, δ = {delta:e}");
    let host = barrel(half, tol);
    let upper = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (z, 3.0), tol);
    let upper = finished("the half space", upper, tol);
    let cut = if above {
        topo::intersect(&host, &upper, tol)
    } else {
        topo::subtract(&host, &upper, tol)
    }
    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let part = (*cut.body().expect("a part is left").body).clone();
    let part = finished("the part", part, tol);
    let volume = if above {
        under(half, 1.0) - under(half, z)
    } else {
        under(half, z)
    };
    let measured = pinned_volume("the part", &part, tol);
    assert!(
        (measured.volume - volume).abs() < 1e-4,
        "{what}: {measured:?}"
    );
    let mesh = mesh::tessellate(&part, delta, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    check_volume(&mesh, volume, measured.surface_area, delta)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    // Chords of a convex wall lie inside it.
    assert!(signed_volume(&mesh) < volume, "{what}");
    mesh.patches.iter().map(|p| p.triangles.len()).sum()
}

/// **The barrel cut at mid-height**, a sixteenth line of its walls, meshes
/// on either side of the cut in about the triangles that the cut at 0.45
/// gives.
///
/// *Breaks if* the strip of a rounding that the cut leaves past the line
/// counts in the wall's lattice metric: the part below asks 2.7 GB.
#[test]
fn a_barrel_cut_at_mid_height_meshes() {
    let tol = Tol::witness();
    let beside = triangles(false, 0.45, false, 1e-2, tol);
    for above in [false, true] {
        let at = triangles(false, 0.5, above, 1e-2, tol);
        assert!(at < beside * 5 / 4, "above {above}: {at} against {beside}");
    }
}

/// **Beside the line and at another**: half the barrel cut a micron and a
/// nanometre past mid-height, a micron short of it and at `z = 7/16` takes
/// about the triangles that the cut at 0.45 gives, however thin the strip.
///
/// *Breaks if* a strip counts in the metric while it is thicker than ε, or
/// if only mid-height is let off.
#[test]
fn a_cut_a_hair_past_a_bound_cell_meshes_as_one_beside_it() {
    let tol = Tol::witness();
    let beside = triangles(true, 0.45, false, 1e-2, tol);
    for z in [0.500_001, 0.500_000_001, 0.499_999, 0.4375] {
        let at = triangles(true, z, false, 1e-2, tol);
        assert!(at < beside * 5 / 4, "cut at {z}: {at} against {beside}");
    }
}

/// **A deviation whose lattice is past the cap refuses typed**, though
/// each axis of it counts under the cap: the count is of the lattice's
/// points, read before they are made.
///
/// *Breaks if* the points are capped one axis at a time: the mesher then
/// asks for the lattice itself, gigabytes of it.
#[test]
fn a_lattice_past_the_cap_refuses_typed() {
    let tol = Tol::witness();
    match mesh::tessellate(&barrel(false, tol), 1e-7, tol) {
        Err(TessellateError::ResolutionOverflow { count }) => {
            assert!(count > 16_777_216.0, "{count}");
        }
        other => panic!("expected ResolutionOverflow, got {:?}", other.map(|_| ())),
    }
}
