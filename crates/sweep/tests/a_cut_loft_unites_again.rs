//! **A loft cut in two by a plane, and its halves united**
//! (`work/splice/a-loft-cut-in-two-does-not-unite-again.md`): both halves
//! build and their volumes add to the loft's; their union refuses, typed,
//! at a wall's own edge read against the other half's copy of the wall.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The square barrel: squares of half-width 1, 1.2 and 1 at `z` 0, 1 and
/// 2, lofted at degree 2.
fn barrel(tol: Tol) -> AtRestBody<f64> {
    let sections: Vec<_> = [1.0, 1.2, 1.0]
        .into_iter()
        .map(|w: f64| {
            let corner = |x: f64, y: f64| (Point2::new(w * x, w * y), 0.0);
            vec![profile::test_support::bulge_loop(vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ])]
        })
        .collect();
    let built = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 1.0, 2.0]), 2, tol);
    finished("the barrel", built.unwrap().body.into_body(), tol)
}

fn volume(body: &AtRestBody<f64>, tol: Tol) -> f64 {
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, resolution).unwrap();
    read.enclosure.volume
}

/// **The halves of the barrel cut at `z = 0.6` hold its volume, and their
/// union refuses at a wall's edge**, in either order. Red where the union
/// builds: hold it to the barrel's volume, area and faces then.
#[test]
fn a_cut_barrels_halves_hold_its_volume_and_their_union_refuses() {
    let tol = Tol::witness();
    let a = barrel(tol);
    let far = 5.0;
    let above = finished(
        "the half space",
        brick::<f64>((-far, far), (-far, far), (0.6, far), tol),
        tol,
    );
    let half = |r: Result<BooleanResult<f64>, BooleanError>| match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("a half builds: {other:?}"),
    };
    let below = half(topo::subtract(&a, &above, tol));
    let top = half(topo::intersect(&a, &above, tol));
    let (sum, whole) = (volume(&below, tol) + volume(&top, tol), volume(&a, tol));
    assert!((sum - whole).abs() < 1e-6, "{sum} for {whole}");
    for (first, second) in [(&below, &top), (&top, &below)] {
        let united = topo::union(first, second, tol);
        assert!(
            matches!(
                united,
                Err(BooleanError::SplineCrossingUnsettled {
                    why: geom_brep::roots::Unsettled::Floor,
                    ..
                })
            ),
            "{united:?}"
        );
    }
}
