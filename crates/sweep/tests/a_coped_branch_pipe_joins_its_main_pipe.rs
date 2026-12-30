//! **A branch pipe coped to its main pipe is united with it.** The stub is a
//! rod less the main pipe that it stands on, so its end is a piece of that
//! pipe's wall and its rim a fitted edge in it. The volume is the two parts'
//! sum, from an integral that no kernel code computes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{arc_polygon, prism_at, revolved_about_y};
use topo::test_support::{finished, volume_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The branch's radius; the main pipe's is 1.
const BRANCH: f64 = 0.5;

/// How much of a rod of radius [`BRANCH`] along `z`, its axis `aside` of the
/// main pipe's, lies in the main pipe on one side of `z = 0`: `√(1 − x²)`
/// summed over the rod's disc, at `x = aside + BRANCH·sin t`.
fn sunk(aside: f64) -> f64 {
    let n = 100_000;
    let step = PI / f64::from(n);
    (0..n)
        .map(|k| {
            let t = -PI / 2.0 + step * (f64::from(k) + 0.5);
            let x = aside + BRANCH * t.sin();
            2.0 * (BRANCH * t.cos()).powi(2) * (1.0 - x * x).sqrt() * step
        })
        .sum()
}

fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, volume: f64, tol: Tol) {
    match got {
        Ok(BooleanResult::Body(got)) => {
            let read = volume_at(what, &got.body, tol, 1e-4);
            let off = (read.volume - volume).abs();
            assert!(
                off <= read.volume_pad + 1e-6,
                "{what}: {off:e} off, pad {:e}",
                read.volume_pad
            );
        }
        other => panic!("{what}: {other:?}"),
    }
}

/// **A stub on one side, its axis off the main pipe's, and a branch through
/// and through**, whose cope is in two pieces: each is united with the main
/// pipe in either order, and takes nothing from it. Red where a germ along a
/// fitted edge of one solid has no locus.
#[test]
fn a_coped_branch_pipe_is_united_with_its_main_pipe() {
    let tol = Tol::witness();
    let p = Point2::new;
    let main = finished(
        "the main pipe",
        revolved_about_y(
            vec![
                (p(0.0, -3.0), 0.0),
                (p(1.0, -3.0), 0.0),
                (p(1.0, 3.0), 0.0),
                (p(0.0, 3.0), 0.0),
            ],
            Revolution::Full,
            tol,
        ),
        tol,
    );
    let whole = 6.0 * PI;
    for (what, aside, sides) in [("aside", 0.2, 1.0), ("through", 0.0, 2.0)] {
        let from = if sides > 1.0 { -3.0 } else { 0.0 };
        let disc = arc_polygon(2, BRANCH, p(aside, 0.1));
        let rod = finished("the rod", prism_at(disc, from, 3.0 * sides, tol), tol);
        let stub: AtRestBody<f64> = match topo::subtract(&rod, &main, tol) {
            Ok(BooleanResult::Body(stub)) => stub.body,
            other => panic!("the stub {what}: {other:?}"),
        };
        let own = sides * (3.0 * PI * BRANCH * BRANCH - sunk(aside));
        for (op, got, volume) in [
            ("on its pipe", topo::union(&main, &stub, tol), whole + own),
            (
                "under its pipe",
                topo::union(&stub, &main, tol),
                whole + own,
            ),
            ("off its pipe", topo::subtract(&main, &stub, tol), whole),
        ] {
            holds(&format!("the stub {what} {op}"), got, volume, tol);
        }
    }
}
