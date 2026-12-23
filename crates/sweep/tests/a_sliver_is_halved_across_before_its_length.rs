//! **A sliver is embedded in a few hundred cells where the walk halves its
//! width before its length** (`topo::clearance`'s touching split, the strip
//! rule). Every cell as wide as the sliver holds both its long edges,
//! however short it is. By metres alone the walk halved the length down to
//! cells about as short as the sliver is wide.
#![allow(clippy::expect_used)]

use geom_core::{Band, Point2, Tol};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::Revolution;
use sweep::test_support::{extruded, revolved_about_y};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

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

/// **A sliver much narrower somewhere than at its widest**, which is where
/// the rule reads its width: a thin turn of a profile about an axis, its
/// walls as wide as their distance from the axis times the turn. The cone
/// wall is ten times as wide at one end as at the other, and the ring's is
/// thirteen times as wide at its middle as at both its ends.
#[test]
fn a_sliver_of_uneven_width_is_embedded_in_few_cells() {
    let tol = Tol::witness();
    let turn = Revolution::Partial(1e4 * tol.eps());
    let at = |x, y, bulge| (Point2::new(x, y), bulge);
    for (what, profile) in [
        (
            "tenfold along its length",
            vec![at(0.1, 0.0, 0.0), at(1.0, 0.0, 0.0), at(0.1, 1.0, 0.0)],
        ),
        (
            "pinched at both ends",
            vec![at(0.05, 0.0, 1.2), at(0.05, 1.0, 0.0)],
        ),
    ] {
        let body = revolved_about_y(profile, turn, tol);
        embedded_within(what, &body, 1_000, tol);
    }
}
