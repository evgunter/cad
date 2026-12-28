//! **The shallow-arc extrude grid at the certified scalar.** A square
//! whose top edge is an arc of bulge `b`, at offset `off` and scale
//! `L`, validated and extruded at `Interval` and then run through
//! `validate_geometric` — the grid both reviews of #3254 asked of the
//! cap apex, whose `Interval` width decides whether a flat arc's cap
//! plane stays at the chord's scale.
//!
//! What is pinned is the outcome census per ε row: how many cells
//! certify, how many the profile validation refuses (escalations on
//! the shallow arcs, before any sweep runs), and how many the extrude
//! refuses. The census is main's, cell for cell, under the chord-scale
//! apex (`geom_core::Arc2::apex`); a cap-plane change that makes a
//! flat arc refuse where it certified shows up as a count moving out of
//! `ok`.
//!
//! No cell refuses at the extrude at 1e-9: a frame's own rounding is
//! zero at an enclosure scalar, whose frame encloses the rotation it
//! holds, so the `l = 50, b = 1e-4` cells, whose wall radius is
//! `6.25e4` m, spend none of the pcurve certificate's envelope on
//! `u_ref·u_ref − 1`.
//!
//! At the least ε the `off = 600, l = 0.1, b = 1e-4` cell passes validation:
//! the arc and its neighbour's crossing is their shared vertex, which
//! the line's span reads in band at this width, and the segments' ends
//! settle it. It refuses at the extrude's attachment gate instead
//! (the start-endpoint residual, `[0, 2.2e-12]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Point2, Real, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::ExtrudeSide;
use sweep::{Extrusion, extrude};
use topo::validate_geometric;

fn iv(x: f64) -> Interval {
    Interval::from_f64(x)
}

fn p2(x: f64, y: f64) -> Point2<Interval> {
    Point2::new(iv(x), iv(y))
}

/// One cell's outcome class.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Outcome {
    Certifies,
    ProfileRefuses,
    ExtrudeRefuses,
    GeometryRefuses,
}

fn outcome(off: f64, l: f64, b: f64) -> Outcome {
    let lp = bulge_loop(vec![
        (p2(off - l / 2.0, off), iv(b)),
        (p2(off + l / 2.0, off), iv(0.0)),
        (p2(off + l / 2.0, off - l), iv(0.0)),
        (p2(off - l / 2.0, off - l), iv(0.0)),
    ]);
    let Ok(vp) = Profile::new(SketchPlane::<Interval>::xy(), vec![lp]).validate(Tol::witness())
    else {
        return Outcome::ProfileRefuses;
    };
    match extrude(
        &vp,
        Extrusion::straight(iv(l), ExtrudeSide::Along),
        Tol::witness(),
    ) {
        Ok(t) => match validate_geometric(&t.body, Tol::witness()) {
            Ok(()) => Outcome::Certifies,
            Err(_) => Outcome::GeometryRefuses,
        },
        Err(_) => Outcome::ExtrudeRefuses,
    }
}

#[test]
fn the_shallow_arc_grid_census_is_mains_at_every_eps_row() {
    let eps = Tol::witness().eps();
    // (certifies, profile refuses, extrude refuses, geometry refuses)
    let want: (usize, usize, usize, usize) = match test_utils::eps_row(eps).as_str() {
        "1e-6" => (51, 9, 0, 0),
        "1e-9" => (54, 6, 0, 0),
        // Of the arcs that do not certify, the profile refuses three by
        // their radius (`ArcPastRoundingReach`) before the extrude can.
        "least" => (30, 21, 9, 0),
        _ => return,
    };
    let mut got = (0, 0, 0, 0);
    for off in [0.0, 37.0, 600.0] {
        for l in [1e-3, 0.1, 1.0, 50.0] {
            for b in [0.5, 1e-2, 1e-3, 1e-4, 1e-5] {
                match outcome(off, l, b) {
                    Outcome::Certifies => got.0 += 1,
                    Outcome::ProfileRefuses => got.1 += 1,
                    Outcome::ExtrudeRefuses => got.2 += 1,
                    Outcome::GeometryRefuses => got.3 += 1,
                }
            }
        }
    }
    assert_eq!(
        got, want,
        "the shallow-arc grid's census moved at eps={eps:e}"
    );
}
