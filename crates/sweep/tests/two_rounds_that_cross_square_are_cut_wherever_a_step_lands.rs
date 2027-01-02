//! **Two rounds that cross square are united and cut, whatever their radii**:
//! where a step of their section's march lands beside the ball that the
//! section is read over decides nothing.
#![allow(clippy::panic, clippy::expect_used)]

use core::f64::consts::FRAC_PI_2;

use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::crossed_run::{placed, rod_of_arcs};
use sweep::test_support::finished;
use sweep::test_support::keyed::prism_at;
use topo::{AtRestBody, BooleanResult};

/// The upright rod's radius, and half its height.
const ROD: (f64, f64) = (0.01, 0.03);

fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("it measures, got {e:?}"))
        .enclosure
        .volume
}

fn body_of<E: core::fmt::Debug>(
    made: Result<BooleanResult<f64>, E>,
) -> Result<AtRestBody<f64>, String> {
    match made {
        Ok(BooleanResult::Body(made)) => Ok(made.body),
        other => Err(format!("{other:?}")),
    }
}

/// **A rod of 10 mm with half its end cut 3 mm lower, and a round of `r` lying
/// across that end**, for six radii a tenth of a millimetre apart: the two
/// unite, the round cuts the rod, and what the one adds is what the other
/// leaves of the round.
///
/// Red at ε 1e-6, at three of the radii for each, where a march refuses a step
/// that lands within ten ε of the region's edge. One round refuses there, both ways, by
/// another reading, of two faces at a corner
/// (`work/sectarms/a-ball-tilted-by-1e-2-on-a-wall-refuses-its-departure-at-1e-6.md`),
/// and is pinned.
#[test]
fn a_round_across_a_rods_end_unites_with_it_and_cuts_it() {
    let tol = Tol::witness();
    let (big, half) = ROD;
    let corners = [(-0.02, -0.02), (0.02, -0.02), (0.02, 0.0), (-0.02, 0.0)];
    let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let low = finished("the cut", prism_at(corners, 0.027, 0.023, tol), tol);
    let whole = rod_of_arcs(big, (-half, half), 2, 40.1, tol);
    let rod = finished("the rod", whole, tol);
    let rod = body_of(topo::subtract(&rod, &low, tol)).expect("the lowered rod");
    let mut refused = Vec::new();
    for r in [0.0058, 0.0059, 0.006, 0.0061, 0.0062, 0.0063] {
        let lying = finished("the round", rod_of_arcs(r, (-half, half), 2, 0.0, tol), tol);
        let across = (Vec3::unit_y(), FRAC_PI_2);
        let round = placed(&lying, across, Vec3::new(0.0, 0.0, half), tol);
        let made = [
            ("bar", topo::union(&rod, &round, tol)),
            ("groove", topo::subtract(&rod, &round, tol)),
        ]
        .map(|(what, made)| match body_of(made) {
            Ok(body) => {
                let valid = topo::validate_geometric(&body, tol);
                assert_eq!(valid, Ok(()), "a {what} of {r}");
                Some(volume(&body))
            }
            Err(e) => {
                refused.push(format!("{what} {r}: {}", e.contains("FaceDeparture")));
                None
            }
        });
        if let [Some(bar), Some(groove)] = made {
            let round = volume(&round);
            assert!(
                (bar - groove - round).abs() < 1e-3 * tol.eps(),
                "{r}: {bar}, {groove} and {round}"
            );
        }
    }
    let pinned: &[&str] = if tol.eps() > 1e-7 {
        &["bar 0.0062: true", "groove 0.0062: true"]
    } else {
        &[]
    };
    assert_eq!(refused, pinned, "what refuses, and whether by that reading");
}
