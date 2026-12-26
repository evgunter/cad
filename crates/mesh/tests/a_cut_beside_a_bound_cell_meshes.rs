//! **Where a wall is cut does not set how finely it is meshed.** A rational
//! wall's second derivatives are bounded on sixteenths of each knot span, so
//! a cut at a sixteenth ends the face on one of those lines or within a
//! rounding of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::rigid;
use geom_core::{Point2, Point3, Tol, Vec3};
use mesh::validate::{check_mesh, check_volume, signed_volume};
use mesh::{Mesh, TessellateError};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at, turn_about};
use topo::test_support::pinned_volume;
use topo::{AtRestBody, BooleanError, BooleanResult};

/// Half of a round barrel, its side of `y ≥ 0`: a loft of three half
/// discs over `0 ≤ z ≤ 1`, of radius `1 + 1.2·z(1 − z)`, widest at
/// mid-height and one knot span tall.
fn barrel(tol: Tol) -> AtRestBody<f64> {
    let section = |r: f64| {
        vec![bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 0.0),
        ])]
    };
    let sections: Vec<sweep::Section> = [1.0, 1.3, 1.0].map(section).into();
    let lofted = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 0.5, 1.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the loft builds");
    finished("the barrel", lofted.body.into_body(), tol)
}

/// The barrel's volume under height `z`: `½π∫r²`.
fn under(z: f64) -> f64 {
    let area = |a: f64, b: f64, c: f64| a * z + b * z.powi(2) / 2.0 + c * z.powi(3) / 3.0;
    // `r² = 1 + 2.4z − 0.96z² − 2.88z³ + 1.44z⁴`
    let whole = area(1.0, 2.4, -0.96) - 2.88 * z.powi(4) / 4.0 + 1.44 * z.powi(5) / 5.0;
    0.5 * PI * whole
}

/// A part of the barrel, its volume, and what it is.
type Part = (AtRestBody<f64>, f64, String);

/// The one part that a boolean of the barrel leaves.
fn left(cut: Result<BooleanResult<f64>, BooleanError>, what: &str, tol: Tol) -> AtRestBody<f64> {
    let cut = cut.unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let part = (*cut.body().expect("a part is left").body).clone();
    finished("the part", part, tol)
}

/// The barrel's part above height `z`, or below it.
fn cut(z: f64, above: bool, tol: Tol) -> Part {
    let what = format!("cut at {z}, above {above}");
    let host = barrel(tol);
    let upper = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (z, 3.0), tol);
    let upper = finished("the half space", upper, tol);
    if above {
        let part = left(topo::intersect(&host, &upper, tol), &what, tol);
        (part, under(1.0) - under(z), what)
    } else {
        let part = left(topo::subtract(&host, &upper, tol), &what, tol);
        (part, under(z), what)
    }
}

/// The least cosine between a wall triangle's normal and the wall's own,
/// `(x, y, −r·r′)` for the slope `r′` at a height, at its middle. The wall's
/// patches are the ones that are flat in neither `y` nor `z`: a cap's
/// corners are on the wall too.
fn least_cosine(mesh: &Mesh, slope: impl Fn(f64) -> f64) -> f64 {
    let mut least = f64::INFINITY;
    for patch in &mesh.patches {
        let corners = |t: &[u32; 3]| t.map(|i| mesh.positions[i as usize]);
        let spread = |along: fn(Point3<f64>) -> f64| {
            let all = patch.triangles.iter().flat_map(corners).map(along);
            all.clone().fold(f64::MIN, f64::max) - all.fold(f64::MAX, f64::min)
        };
        if spread(|p| p.y) < 1e-3 || spread(|p| p.z) < 1e-3 {
            continue;
        }
        for t in &patch.triangles {
            let [a, b, c] = corners(t);
            let normal = (b - a).cross(c - a);
            let (x, y, z) = (a.x + b.x + c.x, a.y + b.y + c.y, a.z + b.z + c.z);
            let (x, y, z) = (x / 3.0, y / 3.0, z / 3.0);
            let out = Vec3::new(x, y, -x.hypot(y) * slope(z));
            least = least.min(normal.dot(out) / (normal.norm() * out.norm()));
        }
    }
    least
}

/// The triangles of `part` at each of [`DELTAS`]: its mesh closed, its
/// volume the one stated within δ on its boundary, and every wall triangle
/// along the wall.
fn triangles((part, volume, what): &Part, tol: Tol) -> [usize; 2] {
    let measured = pinned_volume("the part", part, tol);
    assert!(
        (measured.volume - volume).abs() < 1e-4,
        "{what}: {measured:?}"
    );
    DELTAS.map(|delta| {
        let what = format!("{what}, δ = {delta:e}");
        let mesh = mesh::tessellate(part, delta, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        check_volume(&mesh, *volume, measured.surface_area, delta)
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        // Chords of a convex wall lie inside it.
        assert!(signed_volume(&mesh) < *volume, "{what}");
        let cosine = least_cosine(&mesh, |z| 1.2 - 2.4 * z);
        assert!(cosine > 0.9, "{what}: a triangle across the wall, {cosine}");
        mesh.patches.iter().map(|p| p.triangles.len()).sum()
    })
}

const DELTAS: [f64; 2] = [1e-2, 1e-3];

/// Each part takes about the triangles of the part below 0.45, which no line
/// is near, or fewer.
fn assert_no_jump(parts: &[Part], tol: Tol) {
    let beside = triangles(&cut(0.45, false, tol), tol);
    for part in parts {
        let at = triangles(part, tol);
        for (at, beside) in at.into_iter().zip(beside) {
            assert!(at < beside * 5 / 4, "{}: {at} against {beside}", part.2);
        }
    }
}

/// **The barrel cut on a line of the bound**, at mid-height and at 7/16,
/// both parts.
///
/// *Breaks if* the strip of a rounding that the cut leaves past the line
/// counts in the wall's lattice metric (a part asks gigabytes, and refuses),
/// or if it lays nodes on the line in its own row step (at 7/16, 28
/// triangles in the plane of the cut, facing into the body, at δ = 1e-2).
#[test]
fn a_barrel_cut_on_a_line_of_its_bound_meshes() {
    let tol = Tol::witness();
    let parts = [(0.5, false), (0.5, true), (0.4375, false), (0.4375, true)]
        .map(|(z, above)| cut(z, above, tol));
    assert_no_jump(&parts, tol);
}

/// Hairs of a tenth of a micron to ten (at a coarse ε, the nearest cuts the
/// boolean decides).
fn hairs(tol: Tol) -> [f64; 3] {
    [1e-7, 1e-6, 1e-5].map(|h: f64| h.max(100.0 * tol.eps()))
}

/// **The barrel cut a hair above the line at 7/16, the part below**, which
/// ends in a strip past the line.
///
/// *Breaks if* a strip counts in the metric while it is thicker than ε (at
/// a micron it asks 35 times the wall's triangles), or if it lays nodes in
/// its own row step.
#[test]
fn a_barrel_cut_a_hair_past_a_line_of_its_bound_meshes_below() {
    let tol = Tol::witness();
    let parts = hairs(tol).map(|hair| cut(0.4375 + hair, false, tol));
    assert_no_jump(&parts, tol);
}

/// **The barrel cut a hair to either side of the line, the part above**: it
/// starts in a strip where the cut is below the line, and has none where the
/// cut is above it.
///
/// *Breaks if* the strip is read at one end of a wall alone.
#[test]
fn a_barrel_cut_a_hair_past_a_line_of_its_bound_meshes_above() {
    let tol = Tol::witness();
    let [least, micron, most] = hairs(tol);
    let parts = [-micron, least, micron, most].map(|hair| cut(0.4375 + hair, true, tol));
    assert_no_jump(&parts, tol);
}

/// **A slab of the barrel with a strip at each end, and the part under a
/// slant whose strip runs along part of the wall alone**: the slab ends a
/// micron past 7/16 and past 9/16, and the slant is 1e-4 through 7/16.
///
/// *Breaks if* a strip lays nodes in its own row step (under the slant), or
/// if one strip alone of two has no say in the metric.
#[test]
fn a_strip_at_each_end_and_one_along_part_of_a_wall_mesh() {
    let tol = Tol::witness();
    let host = barrel(tol);
    let micron = hairs(tol)[1];
    let ends = (0.4375 - micron, 0.5625 + micron);
    let slab = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), ends, tol);
    let slab = finished("the slab", slab, tol);
    let what = "between two strips".to_string();
    let slab = left(topo::intersect(&host, &slab, tol), &what, tol);
    let slab = (slab, under(ends.1) - under(ends.0), what);
    // The barrel is its own mirror image in `x`, so to first order in the
    // slope the part under the slant has the level cut's volume.
    let upper = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.4375, 3.0), tol);
    let slant = turn_about([0.0, 0.0, 0.4375], [0.0, 1.0, 0.0], 1e-4);
    let upper = topo::transform_rigid(&upper, &rigid(&slant, tol)).expect("the half space turns");
    let upper = finished("the slanted half space", upper, tol);
    let what = "under a slant".to_string();
    let slanted = left(topo::subtract(&host, &upper, tol), &what, tol);
    assert_no_jump(&[slab, (slanted, under(0.4375), what)], tol);
}

/// **A round loft of five stations cut level at its walls' first inner
/// knot**, `z ≈ 1.4978`: the lower half meshes closed, along its walls, with
/// the volume of its generatrix, for about the triangles of a cut 0.02
/// lower. The rim strays 3e-9 past the knot, a line of the bound, at every ε.
///
/// *Breaks if* the strip it leaves counts in the wall's lattice metric (the
/// half asks gigabytes, and refuses), or if it lays nodes in its own row
/// step (some of its triangles lie in the plane of the cut).
#[test]
fn a_loft_cut_at_its_own_knot_meshes() {
    let tol = Tol::witness();
    let circle = |r: f64| {
        let at = |x: f64| (Point2::new(x, 0.0), 1.0);
        vec![bulge_loop(vec![at(r), at(-r)])]
    };
    let sections: Vec<sweep::Section> = [1.0, 1.3, 1.5, 1.3, 1.0].map(circle).into();
    let stations = stacked_at(&[0.0, 1.0, 2.0, 3.0, 4.0]);
    let loft = sweep::loft_body::<f64>(&sections, &stations, &sweep::LoftMatch::InOrder, 2, tol)
        .expect("the loft builds");
    let loft = finished("the loft", loft.body.into_body(), tol);
    let wall = loft
        .faces()
        .find_map(|(f, _)| match loft.face_surface(f) {
            Ok(geom::Surface::Nurbs(wall)) => Some(wall.clone()),
            _ => None,
        })
        .expect("a spline wall");
    // The height of the wall's first knot.
    let knots = wall.knot_values_v();
    let first = knots.values()[knots.structure().first_span() + 1];
    let knot = wall.eval(0.0, first).z;
    assert!((knot - 1.497_8).abs() < 1e-4, "{knot}");
    // The wall's generatrix below a height, as `(z, r)`.
    let generatrix: Vec<(f64, f64)> = (0..=20_000)
        .map(|i| wall.eval(0.0, f64::from(i) / 20_000.0))
        .map(|p| (p.z, p.x.hypot(p.y)))
        .collect();
    let slope = |z: f64| {
        let k = generatrix.partition_point(|p| p.0 < z);
        let (a, b) = (generatrix[k - 1], generatrix[k]);
        (b.1 - a.1) / (b.0 - a.0)
    };
    let counts = [knot, knot - 0.02].map(|z| {
        let above = brick::<f64>((-7.0, 7.2), (-7.1, 7.3), (z, z + 9.0), tol);
        let above = finished("the block", above, tol);
        let cut = topo::subtract(&loft, &above, tol).unwrap_or_else(|e| panic!("at {z}: {e:?}"));
        let half = &cut.body().expect("a half is left").body;
        let mesh = mesh::tessellate(half, 0.05, tol).unwrap_or_else(|e| panic!("at {z}: {e:?}"));
        check_mesh(&mesh).unwrap_or_else(|e| panic!("at {z}: {e:?}"));
        let (mut volume, mut area) = (0.0, PI * (1.0 + 1.5 * 1.5));
        for w in generatrix.windows(2).filter(|w| w[1].0 <= z) {
            let (h, r, dr) = (w[1].0 - w[0].0, 0.5 * (w[0].1 + w[1].1), w[1].1 - w[0].1);
            volume += PI * r * r * h;
            area += 2.0 * PI * r * h.hypot(dr);
        }
        assert!(
            (signed_volume(&mesh) - volume).abs() < 0.05 * area,
            "at {z}: {volume}"
        );
        assert!(signed_volume(&mesh) > 0.99 * volume, "at {z}: {volume}");
        let cosine = least_cosine(&mesh, slope);
        assert!(cosine > 0.9, "at {z}: a triangle across the wall, {cosine}");
        mesh.patches
            .iter()
            .map(|p| p.triangles.len())
            .sum::<usize>()
    });
    assert!(counts[0] < counts[1] * 5 / 4, "{counts:?}");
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
    match mesh::tessellate(&barrel(tol), 1e-7, tol) {
        Err(TessellateError::ResolutionOverflow { count }) => {
            assert!(count > 16_777_216.0, "{count}");
        }
        other => panic!("expected ResolutionOverflow, got {:?}", other.map(|_| ())),
    }
}
