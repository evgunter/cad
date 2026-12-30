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
/// the heights 0, ½ and 1 above `foot`, a corner at the azimuth `turn`.
fn triangles((x, y): (f64, f64), foot: f64, turn: f64) -> AtRestBody<f64> {
    let sections = [1.0, 1.3, 1.0].map(|r: f64| {
        let corners = (0..3).map(|k| {
            let (s, c) = (turn + f64::from(k) * TAU / 3.0).sin_cos();
            (Point2::new(x + r * c, y + r * s), 0.0)
        });
        vec![bulge_loop(corners.collect())]
    });
    let places = stacked_at(&[0.0, 0.5, 1.0].map(|z| z + foot));
    let tol = Tol::witness();
    let lofted = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol);
    finished("the loft", lofted.unwrap().body.into_body(), tol)
}

/// **An edge that ends where it crosses a wall's side is read against the
/// wall**, in every operation, with the two lofts on one plane and one raised.
/// What stops the pair is the walls' own section, which has no reading of a
/// crossing on a side of each at once
/// (`work/sectarms/two-crossing-lofts-refuse-every-boolean.md`, stop 4). Red at
/// ε 1e-9 and 1e-6 where a box beside the crossing, thin along the wall, is grown
/// by its own sides and never reaches it.
#[test]
fn an_edge_that_ends_on_a_walls_side_is_read_against_the_wall() {
    let tol = Tol::witness();
    let a = triangles((0.0, 0.0), 0.0, 0.0);
    for (height, foot, turn) in [
        (0.2, 0.0, 0.9_f64),
        (0.252, 0.0, 0.903),
        (0.225, 0.05, 0.86),
    ] {
        // The two corner edges cross at this height.
        let radius = |z: f64| 1.0 + 1.2 * z * (1.0 - z);
        let (p, q) = (radius(height), radius(height - foot));
        let b = triangles((p + q * turn.cos(), q * turn.sin()), foot, PI + turn);
        for (what, got) in [
            ("a ∪ b", topo::union(&a, &b, tol)),
            ("b ∪ a", topo::union(&b, &a, tol)),
            ("a ∖ b", topo::subtract(&a, &b, tol)),
            ("a ∩ b", topo::intersect(&a, &b, tol)),
        ] {
            assert!(
                matches!(&got, Ok(_) | Err(BooleanError::GermSectionUnbuilt { .. })),
                "at {height}, {foot} up, turned {turn}, {what}: {:?}",
                got.err()
            );
        }
    }
}
