//! **Two lofts whose corner edges cross.** Each corner edge is split where it
//! crosses the other's, so both its ends stand on the side of the other's walls,
//! and the edge between is read against those walls.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{finished, stacked_at};
use topo::{AtRestBody, BooleanError};

/// The loft through three triangles about `(x, y)`, corner radii 1, 1.3 and 1 at
/// the heights 0, ½ and 1, a corner at the azimuth `turn`.
fn triangles((x, y): (f64, f64), turn: f64) -> AtRestBody<f64> {
    let sections = [1.0, 1.3, 1.0].map(|r: f64| {
        let corners = (0..3).map(|k| {
            let (s, c) = (turn + f64::from(k) * TAU / 3.0).sin_cos();
            (Point2::new(x + r * c, y + r * s), 0.0)
        });
        vec![bulge_loop(corners.collect())]
    });
    let places = stacked_at(&[0.0, 0.5, 1.0]);
    let tol = Tol::witness();
    let lofted = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol);
    finished("the loft", lofted.unwrap().body.into_body(), tol)
}

/// **The edge between two crossings is read clear of the walls**, in every
/// operation: what stops the pair is that the join has no frame for two spline
/// walls that cross (`work/sectarms/two-crossing-lofts-refuse-every-boolean.md`),
/// and with one it builds. Each pose was refused `SplineCrossingUnsettled` at one
/// ε: a box beside the crossing, thin along the wall, was grown by its own sides
/// and never reached it.
#[test]
fn an_edge_between_two_crossings_is_read_clear_of_the_walls() {
    let tol = Tol::witness();
    let a = triangles((0.0, 0.0), 0.0);
    for (height, turn) in [(0.2, 0.9_f64), (0.252, 0.903)] {
        // The two corner edges cross at this height, and at as far from the top.
        let r = 1.0 + 1.2 * height * (1.0 - height);
        let b = triangles((r + r * turn.cos(), r * turn.sin()), PI + turn);
        for (what, got) in [
            ("a ∪ b", topo::union(&a, &b, tol)),
            ("b ∪ a", topo::union(&b, &a, tol)),
            ("a ∖ b", topo::subtract(&a, &b, tol)),
            ("a ∩ b", topo::intersect(&a, &b, tol)),
        ] {
            assert!(
                matches!(&got, Ok(_) | Err(BooleanError::GermFrameUnsupported { .. })),
                "at {height}, turned {turn}, {what}: {:?}",
                got.err()
            );
        }
    }
}
