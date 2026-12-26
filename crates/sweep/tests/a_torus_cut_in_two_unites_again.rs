//! **A torus cut in two by a plane unites again**, in both operand orders. The
//! two parts' walls are faces of the torus's one record that meet along the
//! section, a fitted spline, and the union describes that edge as lying inside
//! the record (`topo`'s `describe_edges`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{arc_polygon, brick, revolved_about_y};
use topo::test_support::{finished, volume_at};
use topo::{AtRestBody, BooleanDecision, BooleanError, BooleanResult, Coincide};

/// The width a volume is asked at, in metres of mean displacement of its
/// boundary.
const WIDTH: f64 = 1e-4;

fn built(what: &str, got: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The torus of radii 2 and 1 about `y`, cut by the plane `x = c`: outside its
/// hole, on its spine and between. At the least ε each union stops before the
/// edge is described, where a corner's sector stands in the band of the other
/// part's faces.
#[test]
fn a_torus_cut_in_two_unites_again() {
    let tol = Tol::witness();
    let least = test_utils::eps_row(tol.eps()) == "least";
    let (big, small) = (2.0, 1.0);
    let whole = 2.0 * PI * PI * big * small * small;
    let ring = arc_polygon(2, small, Point2::new(big, 0.0));
    let torus = finished(
        "the torus",
        revolved_about_y(ring, Revolution::Full, tol),
        tol,
    );
    for x in [1.5, 1.7, 2.0] {
        let block = finished(
            "the block",
            brick::<f64>((x, 5.0), (-3.0, 3.0), (-5.0, 5.0), tol),
            tol,
        );
        let low = built("torus less block", topo::subtract(&torus, &block, tol));
        let high = built("torus in block", topo::intersect(&torus, &block, tol));
        for (order, a, b) in [("low first", &low, &high), ("high first", &high, &low)] {
            let what = format!("cut at {x}, {order}");
            let got = topo::union(a, b, tol);
            if least {
                assert!(
                    matches!(
                        got,
                        Err(BooleanError::Escalated {
                            decision: BooleanDecision::Coincidence(Coincide::SectorSide, _),
                            ..
                        })
                    ),
                    "{what}: {got:?}"
                );
                continue;
            }
            let read = volume_at(&what, &built(&what, got), tol, WIDTH);
            let off = (read.volume - whole).abs();
            assert!(
                off <= read.volume_pad,
                "{what}: {off:e} off, pad {:e}",
                read.volume_pad
            );
        }
    }
}
