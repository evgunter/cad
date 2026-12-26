//! **A wall whose two seam rows part by their weights alone is torn there, and
//! builds no body.** The rows have the same control points and meet at both
//! rims. The seam is one edge that the wall's face uses twice: it lies on one
//! row, and that the other use lies there too is what the net's closing says.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsSurface;
use geom_brep::ChartAxis;
use geom_core::Tol;
use topo::test_support::{
    barrel, barrel_solid_one_face, barrel_volume, finished, pinned_volume, weighted,
};

/// Every way the one-face barrel is stated: its closed channel, and the side
/// its seam is stated on.
const STATED: [(ChartAxis, bool); 4] = [
    (ChartAxis::U, false),
    (ChartAxis::U, true),
    (ChartAxis::V, false),
    (ChartAxis::V, true),
];

/// The barrel with the weight of its last column's middle point `w`.
fn torn(w: f64) -> NurbsSurface<f64> {
    let wall = barrel(1.0, 0.0);
    let last = wall.control_counts().0 - 1;
    weighted(&wall, |i, j| if (i, j) == (last, 1) { w } else { 1.0 })
}

/// *Breaks if* a net closes by its control points alone: each of these then
/// finishes, and has a volume.
#[test]
fn a_wall_torn_at_its_seam_builds_no_body() {
    let tol = Tol::witness();
    // The rows part by some 7.5e-2 (w − 1) m where w is near 1.
    for w in [3.0, 1.0001, 1.0 + 400.0 * tol.eps(), 1.0 + 40.0 * tol.eps()] {
        let wall = torn(w);
        let apart = wall.eval(0.0, 0.5).distance(wall.eval(1.0, 0.5));
        assert!(apart > 2.0 * tol.eps(), "{w}: the rows part by {apart:e}");
        for (axis, last) in STATED {
            let got = barrel_solid_one_face(&wall, axis, last, tol);
            if let Err(e) = &got {
                println!("REFUSED {w} {axis:?} {last}: {e} | {e:?}");
            }
            assert!(
                got.is_err(),
                "weight {w}, closed in {axis:?}, stated on the last side: {last}: a body"
            );
        }
    }
}

/// **A last row whose weights are the first's in one proportion is the same
/// curve**, and the wall builds as one with equal weights does; so does one
/// whose weights are a rounding off.
///
/// *Breaks if* the closing compares the weights themselves.
#[test]
fn a_wall_whose_seam_weights_are_in_proportion_builds() {
    let tol = Tol::witness();
    let wall = barrel(1.0, 0.0);
    let last = wall.control_counts().0 - 1;
    for (what, middle, others) in [
        ("equal", 1.0, 1.0),
        ("a rounding off", 1.0 + f64::EPSILON, 1.0),
        ("doubled", 2.0, 2.0),
    ] {
        let wall = weighted(&wall, |i, j| match (i == last, j == 1) {
            (false, _) => 1.0,
            (true, true) => middle,
            (true, false) => others,
        });
        for (axis, side) in STATED {
            let body = barrel_solid_one_face(&wall, axis, side, tol)
                .unwrap_or_else(|e| panic!("{what}, closed in {axis:?}, {side}: {e}"));
            let body = finished(what, body, tol);
            let read = pinned_volume(what, &body, tol);
            // Weights that differ along `u` move the wall between the rows.
            if others == 1.0 {
                let off = (read.volume - barrel_volume()).abs();
                assert!(off <= read.volume_pad + 1e-12, "{what}: {off:e} off");
            }
        }
    }
}
