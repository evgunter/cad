//! **A sliver is embedded in a few hundred cells where the walk halves its
//! width before its length** (`topo::clearance`'s touching split, the strip
//! rule). Every cell as wide as the sliver holds both its long edges,
//! however short it is. By metres alone the walk halved the length down to
//! cells about as short as the sliver is wide.
#![allow(clippy::expect_used)]

use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::Revolution;
use sweep::test_support::{extruded, finished, revolved_about_y};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::splitting::split;
use topo::test_support::split_plane;

/// The rod's radius.
const R: f64 = 0.5;

/// `body` is embedded, at the gate's budgets, in fewer than `most` splits.
#[track_caller]
fn embedded_within(what: &str, body: &Body<f64>, most: usize, tol: Tol) {
    let of = topo::geometric(body, tol).expect("the sliver passes tier 3");
    let faces = body.faces().map(|(f, _)| f).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let band = Band::linear(tol).expect("the witness band");
    let report = embedded(&of, faces, band, budgets);
    println!("[sliver] {what}: {:?} {:?}", report.verdict, report.receipt);
    assert_eq!(
        report.verdict,
        Embedding::Embedded,
        "{what}: {:?}",
        report.receipt
    );
    assert!(report.receipt.splits < most, "{what}: {:?}", report.receipt);
}

/// **The slice `100 ε` thick a plane cuts off a rod near its top**, a metre
/// long, whose wall and flat share both its long edges. By metres alone it
/// spent its budget of 65,536 pairs.
#[test]
fn a_slice_a_hundred_bands_thick_is_embedded_in_a_few_hundred_cells() {
    let tol = Tol::witness();
    let deep = 100.0 * tol.eps();
    let half = (deep * (2.0 * R - deep)).sqrt();
    let slice = extruded(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(-half, 0.0), 0.0),
            (Point2::new(half, 0.0), deep / half),
        ])],
        1.0,
        tol,
    );
    embedded_within("the slice", &slice, 1_000, tol);
}

/// **A sliver of uneven width takes no more cells than an even one**: the
/// rule reads each cell's own width, so it needs no widest place.
/// - Tenfold: a plane a little off a rod's axis, `100 ε` deep at one end of
///   the rod and `10,000 ε` at the other. Its flat is ten times as wide at
///   the deep end.
/// - Pinched: a plane `100 ε` into the belly of a barrel, along its axis.
///   Its flat comes to a point at each end.
#[test]
fn a_sliver_of_uneven_width_is_embedded_in_a_few_hundred_cells() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let at = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);

    let rod = extruded(
        SketchPlane::xy(),
        vec![bulge_loop(vec![at(-R, 0.0, 1.0), at(R, 0.0, 1.0)])],
        1.0,
        tol,
    );
    let (near, far) = (100.0 * eps, 10_000.0 * eps);
    let cut = split(
        &finished("the rod", rod, tol),
        &split_plane(
            Point3::new(0.0, R - near, 0.0),
            Vec3::new(0.0, 1.0, far - near),
            tol,
        ),
        tol,
    )
    .expect("the rod is cut");
    let part = cut.above.body().expect("a sliver above");
    embedded_within("ten times as wide at one end", part, 1_000, tol);

    let (chord, sagitta) = (1.0, 1e-3);
    let barrel = revolved_about_y(
        vec![
            at(0.0, -0.5, 0.0),
            at(0.3, -0.5, sagitta / (chord / 2.0)),
            at(0.3, 0.5, 0.0),
            at(0.0, 0.5, 0.0),
        ],
        Revolution::Full,
        tol,
    );
    let belly = 0.3 + sagitta;
    // Turned off the axis plane the profile is in, where the seam is.
    let out = Vec3::new(0.6, 0.0, 0.8);
    let cut = split(
        &finished("the barrel", barrel, tol),
        &split_plane(Point3::origin() + out * (belly - near), out, tol),
        tol,
    )
    .expect("the barrel is cut");
    let part = cut.above.body().expect("a sliver above");
    embedded_within("pinched at both ends", part, 1_000, tol);
}
