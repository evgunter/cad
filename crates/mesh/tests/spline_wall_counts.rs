//! What spline walls cost in triangles.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;
use std::collections::BTreeSet;

use geom::NurbsCurve3;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{
    cylinder_of_arcs_at, finished, rectangle_to_circle, sketch_from_axes, stacked_at,
};
use sweep::{LoftMatch, loft_body, sweep_body};
use topo::AtRestBody;

/// The plane through `path`'s start, square to its tangent there.
fn start(path: &NurbsCurve3<f64>, up: Vec3<f64>) -> SketchPlane<f64> {
    let (p, d) = path.ders1(path.domain().0);
    sketch_from_axes(p, up.cross(d), d.cross(up.cross(d)), Tol::witness())
}

/// A round of four arcs lofted straight from radius 1 to radius `top`.
fn lofted_arc(top: f64) -> AtRestBody<f64> {
    let bulge = (TAU / 16.0).tan();
    let section = |r: f64| {
        vec![bulge_loop(
            (0..4)
                .map(|k| {
                    let (s, c) = (TAU * f64::from(k) / 4.0).sin_cos();
                    (Point2::new(r * c, r * s), bulge)
                })
                .collect(),
        )]
    };
    loft_body::<f64>(
        &[section(1.0), section(top)],
        &stacked_at(&[0.0, 1.0]),
        &LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("the round lofts")
    .body
}

/// A square wire swept `turns` turns along the projectbox's coil.
fn spring(turns: u32) -> AtRestBody<f64> {
    let n = turns * 32;
    let points: Vec<_> = (0..=n)
        .map(|k| {
            let a = TAU * f64::from(k) / 32.0;
            Point3::new(0.14 * a.cos(), 0.14 * a.sin(), 0.08 * a / TAU)
        })
        .collect();
    let path = NurbsCurve3::interpolate(&points, 3).unwrap();
    let place = start(&path, Vec3::new(0.0, 0.0, 1.0));
    let h = 0.025;
    let wire = vec![ProfileLoop::polygon(
        [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(x, y)),
    )];
    sweep_body::<f64>(&wire, place, &path, n as usize + 1, 3, Tol::witness())
        .expect("the spring sweeps")
        .body
}

/// A 20 x 10 rectangle lofted to a circle of radius 4 at height 6: four
/// flat triangles and four quarter cones.
fn duct() -> AtRestBody<f64> {
    let (sections, places, struts) = rectangle_to_circle(4.0, 6.0);
    loft_body::<f64>(&sections, &places, &struts, 1, Tol::witness())
        .expect("the duct lofts")
        .body
}

/// Each face's triangles, and the vertices that they stand on.
fn faces(body: &AtRestBody<f64>, delta: f64) -> Vec<(usize, usize)> {
    let mesh = mesh::tessellate(body, delta, Tol::witness()).expect("meshes");
    mesh::validate::check_mesh(&mesh).expect("a closed mesh");
    mesh.patches
        .iter()
        .map(|p| {
            let on: BTreeSet<_> = p.triangles.iter().flatten().collect();
            (p.triangles.len(), on.len())
        })
        .collect()
}

/// **A wall that one column or one row serves has no vertex inside it**: a
/// disc of `n` boundary points is `n − 2` triangles exactly then.
///
/// *Breaks if* a cut where the bound is read becomes a row of the lattice,
/// or a coil's rows are sized for a lattice wider than its wire.
#[test]
fn a_wall_one_strip_wide_has_no_vertex_inside() {
    for (what, body) in [
        ("a round lofted straight", lofted_arc(1.0)),
        ("a coil", spring(1)),
    ] {
        for (triangles, points) in faces(&body, 1e-2) {
            assert_eq!(triangles + 2, points, "{what}: {triangles} triangles");
        }
    }
}

/// **A wall ruled to one point costs the chords of its rim**, at any δ: a
/// flat one is a triangle, and a quarter cone has one triangle a chord, of
/// which it has at most half as many again as its rim's own sagitta asks.
///
/// *Breaks if* such a wall is sized by the general net's bound, which reads
/// a twist along its rulings.
#[test]
fn a_wall_ruled_to_one_point_costs_its_rims_chords() {
    let (duct, r) = (duct(), 4.0);
    for delta in [1e-1, 1e-2, 1e-3] {
        let mut walls: Vec<_> = faces(&duct, delta);
        assert!(walls.iter().all(|(t, n)| t + 2 == *n), "{walls:?}");
        walls.sort_unstable();
        let chords = TAU / 4.0 / (2.0 * (1.0 - delta / r).acos());
        // Four flat walls and four quarter cones, and the rectangle among
        // the caps.
        assert!(walls[..4].iter().all(|w| w.0 == 1), "{walls:?}");
        assert_eq!(walls[4].0, 2, "the rectangle: {walls:?}");
        for (triangles, _) in &walls[5..9] {
            #[allow(clippy::cast_precision_loss)]
            let n = *triangles as f64;
            assert!(
                n >= chords.floor() && n <= 1.5 * chords.ceil(),
                "{n} triangles on a rim that asks {chords} at {delta:e}"
            );
        }
    }
}

/// **A wall ruled to one point meshes beside a neighbour that chords the
/// ruling between them.** A post cut through the duct leaves the one wall a
/// fan and gives the other, which lost its point or has a notch, points all
/// along that side. They are one line in space.
///
/// *Breaks if* a ruling is laid past a point of the side it runs along: the
/// three make a triangle that has no winding, and the face refuses.
#[test]
fn a_wall_ruled_to_one_point_meshes_beside_a_side_with_points_along_it() {
    let tol = Tol::witness();
    // Of nine posts tried, the one whose side reads a rounding off its line.
    let post = cylinder_of_arcs_at(2, 1.0, Point2::new(4.5, 4.5), -3.0, 12.0, tol);
    let cut = topo::subtract(&duct(), &finished("the post", post, tol), tol).expect("cuts");
    let cut = finished("the cut duct", cut.body().unwrap().body.clone(), tol);
    assert_eq!(
        faces(&cut, 3e-1).len(),
        12,
        "the duct's ten faces and the post's two"
    );
}

/// **No wall's grid has more cells than one step pair for the whole of it
/// would lay**: reading the bound cell by cell can only save.
///
/// *Breaks if* the bands lay a line at each cut of the cell table: the
/// straight round's walls then have sixteen rows for one.
#[cfg(feature = "budget")]
#[test]
fn a_walls_grid_is_no_finer_than_the_whole_patchs() {
    use mesh::budget::{self, Mode};
    for top in [1.0, 0.5] {
        budget::arm(Mode::Sizing);
        mesh::tessellate(&lofted_arc(top), 1e-2, Tol::witness()).expect("meshes");
        let walls = budget::take();
        assert_eq!(walls.len(), 4, "a wall an arc, to radius {top}");
        for m in walls {
            let count = |(lo, hi): (f64, f64), h: f64| ((hi - lo) / h).ceil().max(1.0);
            let whole = count(m.u, m.patch_steps.0) * count(m.v, m.patch_steps.1);
            #[allow(clippy::cast_precision_loss)]
            let built = m.grid_cells as f64;
            assert!(
                built <= whole,
                "to radius {top}: {built} cells against {whole}"
            );
        }
    }
}
