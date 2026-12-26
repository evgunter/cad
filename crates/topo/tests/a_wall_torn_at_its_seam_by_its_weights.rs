//! **A wall whose two seam rows part by their weights alone is torn there, and
//! builds no body.** The rows have the same control points and meet at both
//! rims. The seam is one edge that the wall's face uses twice: it lies on one
//! row, and that the other use lies there too is what the net's closing says.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use core::cell::Cell;

use geom::NurbsSurface;
use geom_brep::ChartAxis;
use geom_core::Tol;
use topo::test_support::{
    Stored, barrel, barrel_solid, barrel_solid_one_face, barrel_volume, finished, pinned_len,
    restate_geometry, volume_at, weighted,
};
use topo::{PcurveMintError, ValidationError};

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
            assert!(
                matches!(got, Err(PcurveMintError::LoopDiscontinuity { .. })),
                "weight {w}, closed in {axis:?}, stated on the last side: {last}: {:?}",
                got.map(|_| "a body")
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
            // Weights that differ along `u` move the wall between the rows.
            if others == 1.0 {
                // A width that `f64` meets on this wall at every tolerance.
                let read = volume_at(what, &body, tol, pinned_len(tol).max(1e-6));
                let off = (read.volume - barrel_volume()).abs();
                assert!(off <= read.volume_pad + 1e-12, "{what}: {off:e} off");
            }
        }
    }
}

/// **Tier 3 asks the closing again of the rows a body stores**: a sound body
/// whose wall is torn under its minted rows is refused there, so it cannot be
/// finished and [`topo::mass_properties`], which takes finished bodies, is
/// never asked its volume. The seam is one edge that one face uses twice, or
/// parts two faces, each with one use of it.
///
/// *Breaks if* tier 3 reads the seam's other use off the stored rows alone,
/// or finds the wall changed and not that its seam does not meet.
#[test]
fn a_wall_torn_under_its_stored_rows_is_refused_at_tier_three() {
    // Every weight of the wall, equal to no other scalar of it.
    const MARK: f64 = 1.25;
    let tol = Tol::witness();
    let wall = weighted(&barrel(1.0, 0.0), |_, _| MARK);
    let (columns, rows) = wall.control_counts();
    // Where the last column's middle weight stands among the net's.
    let place = |axis| match axis {
        ChartAxis::U => (columns - 1) * rows + 1,
        ChartAxis::V => columns + columns - 1,
    };
    let whole = STATED.map(|(axis, side)| {
        let body = barrel_solid_one_face(&wall, axis, side, tol).unwrap();
        (axis, body)
    });
    let split = (ChartAxis::U, barrel_solid(&wall, (0.0, 0.5), tol));
    for (k, (axis, sound)) in whole.into_iter().chain([split]).enumerate() {
        for factor in [1.0, 3.0, 1.0001] {
            let mut body = sound.clone();
            let marks = Cell::new(0);
            restate_geometry(&mut body, |stored, x| {
                if stored != Stored::Surface || x != MARK {
                    return x;
                }
                let at = marks.replace(marks.get() + 1);
                if at == place(axis) { x * factor } else { x }
            });
            assert_eq!(marks.get(), columns * rows, "the wall's weights");
            let read = topo::validate_geometric(&body, tol);
            let unmet = |findings: &Vec<ValidationError>| {
                findings.iter().any(|finding| {
                    matches!(
                        finding,
                        ValidationError::Pcurve {
                            finding: PcurveMintError::LoopDiscontinuity { .. }
                        }
                    )
                })
            };
            let as_told = match &read {
                Ok(()) => factor == 1.0,
                Err(findings) => factor != 1.0 && unmet(findings),
            };
            assert!(as_told, "body {k}, {axis:?}, by {factor}: {read:?}");
        }
    }
}
