//! **An edge's image on a spline wall is made and proved once in a
//! Boolean**: before the cut's edges are described, whose describer reads
//! the wall beside each through it, and the finish keeps that row. The image
//! is a function of the edge and the chart, so it is the one that the
//! finished body's descriptions give too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use geom_brep::Pcurve;
use geom_core::k_stats::Bracket;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished};
use topo::construction::Construct;

type Finished = <f64 as topo::AtRestPolicy>::Finished;

/// Circles of `radii` lofted through at the least degree, each two arcs.
fn vase(radii: &[f64], tol: Tol) -> Finished {
    let sections: Vec<_> = radii
        .iter()
        .map(|&r| {
            let ends = [(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
            vec![profile::test_support::bulge_loop(ends.to_vec())]
        })
        .collect();
    let heights: Vec<f64> = (0..radii.len()).map(|k| k as f64).collect();
    let places = sweep::test_support::stacked_at(&heights);
    let degree = radii.len() - 1;
    let loft = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, degree, tol);
    finished("the vase", loft.expect("it lofts").body.into_body(), tol)
}

/// A box, turned about `y`.
fn boxed(z: (f64, f64), turn: f64, tol: Tol) -> Finished {
    let tool = finished(
        "the box",
        brick::<f64>((0.5, 3.0), (-0.21, 0.17), z, tol),
        tol,
    );
    let laid = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn);
    let laid = geom_core::test_support::rigid(&laid, tol);
    let laid = topo::transform_rigid(&tool, &laid).unwrap();
    finished("the box, laid", laid, tol)
}

/// The fitted images among `body`'s rows on its spline faces, each held to
/// the one that is derived for its half-edge with the row taken off, bit for
/// bit: how many there are. A row that is no fit is held to its derivation
/// as a map: a wall's piece keeps the row that it had, whose schedule may be
/// a rounding from the one that the cut edge's own interval gives.
fn each_row_is_derived_alike(what: &str, body: &topo::Body<f64>, tol: Tol) -> usize {
    let band = Band::linear(tol).unwrap();
    let mut fitted = 0;
    for (half, _) in body.half_edges() {
        let Some(face) = body.face_of_half_edge(half) else {
            continue;
        };
        if body.face_surface(face).unwrap().spline_chart().is_none() {
            continue;
        }
        let row = body.pcurve(half).expect("a finished body's row");
        let (stored, (a, b)) = (row.pcurve(), row.params());
        let mut bare = body.clone();
        bare.detach_pcurve(half);
        let derived = topo::pcurve_of(&bare, half, band).expect("the image is derived");
        if matches!(stored, Pcurve::General(_) | Pcurve::Fitted(_)) {
            let (stored, derived) = (format!("{stored:?}"), format!("{derived:?}"));
            assert_eq!(stored, derived, "{what}: {half:?}");
            fitted += 1;
            continue;
        }
        for k in 0..=8 {
            let t = a + (b - a) * f64::from(k) / 8.0;
            let apart = stored.eval(t).distance(derived.eval(t));
            assert!(apart <= 1e-12, "{what}: {half:?} at {t}: {apart:e} apart");
        }
    }
    fitted
}

/// **The rows a Boolean ships are those its finished body derives**: a cut
/// across a rim by a tilted box, and one in the wall. Red where a row that
/// was made before its edge was described is another than the description
/// gives.
#[test]
fn a_booleans_rows_on_its_walls_are_the_finished_bodys_own() {
    let tol = Tol::witness();
    let wall = vase(&[1.0, 1.3, 0.9], tol);
    for (what, z, turn, images) in [
        ("across the rim, tilted", (1.6, 2.5), 0.13, 4),
        ("in the wall", (0.31, 0.77), 0.0, 6),
    ] {
        let made = topo::boolean::subtract(&wall, &boxed(z, turn, tol), tol).expect(what);
        let fitted = each_row_is_derived_alike(what, &made.body().expect(what).body, tol);
        assert_eq!(fitted, images, "{what}: fitted images on the walls");
    }
}

/// **A cut's images are made once**: how often a box taken out across a
/// lofted wall's rim asks whether an edge is a column of the net, which each
/// image's derivation does once for each side of each patch it tries. Red
/// where the describer makes an image for itself and the finish another.
#[test]
fn a_cut_makes_each_image_on_its_wall_once() {
    let tol = Tol::witness();
    let (wall, tool) = (vase(&[1.0, 1.3, 0.9], tol), boxed((1.6, 2.5), 0.0, tol));
    let bracket = Bracket::open();
    let made = topo::boolean::subtract(&wall, &tool, tol).expect("the difference");
    let recorded = bracket.finish();
    assert!(made.body().is_some());
    let seam_column = topo::PcurveMintRead::SeamColumn.erased();
    let asked = (recorded.verdicts.iter())
        .filter(|v| v.predicate == seam_column)
        .count();
    assert_eq!(asked, 16);
}
