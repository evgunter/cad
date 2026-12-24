//! **A loft cut in two by a plane, and its halves united**
//! (`work/splice/a-loft-cut-in-two-does-not-unite-again.md`): both halves
//! build and their volumes add to the loft's; their union refuses, typed,
//! at a wall's own edge read against the other half's copy of the wall.
//! And a half against bricks that hold its cut face in one of theirs.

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

/// Holds `body` to the volume `want`, a closed form: within the reading's
/// own pad, which is within the resolution asked for over its surface.
fn holds(body: &AtRestBody<f64>, want: f64, tol: Tol) {
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, resolution)
        .unwrap()
        .enclosure;
    let asked = topo::test_support::pinned_len(tol) * read.surface_area;
    assert!(read.volume_pad <= asked, "{read:?} pads past {asked:e}");
    assert!(
        (read.volume - want).abs() <= read.volume_pad,
        "{want} for {read:?}"
    );
}

/// The volume of [`barrel`] below `z`: its half-width there is
/// `w = 1.2 − 0.2·(z − 1)²`, and its section's area `4w²`.
fn barrel_below(z: f64) -> f64 {
    let to = |s: f64| 1.44 * s - 0.16 * s.powi(3) + 0.008 * s.powi(5);
    4.0 * (to(z - 1.0) - to(-1.0))
}

fn built(r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the operation builds: {other:?}"),
    }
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
    let below = built(topo::subtract(&a, &above, tol));
    let top = built(topo::intersect(&a, &above, tol));
    let whole = barrel_below(2.0);
    holds(&a, whole, tol);
    holds(&below, barrel_below(0.6), tol);
    holds(&top, whole - barrel_below(0.6), tol);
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

/// **A half of the barrel cut at `y = 0.13`, against bricks holding its cut
/// face inside a face of their own.** Two of its cut edges are splines lying
/// in that plane. United with the brick across the plane it holds both
/// volumes. Less that brick, and in common with the one on its own side, it
/// is itself: the cut edges are drawn on the brick's face, their images
/// there derived from the splines and bounded over each span. Red against
/// an edge door that derives no image of a spline: the first three
/// operations refuse `Euler(DescriptionUncertified)`, and the union with
/// the brick that holds the half refuses `OneRecordUncertified`.
#[test]
fn a_cut_half_against_a_brick_flush_with_its_cut() {
    let tol = Tol::witness();
    let far = 5.0;
    let across = |y| {
        let b = brick::<f64>((-far, far), y, (-far, far), tol);
        finished("a brick", b, tol)
    };
    let (own, other) = (across((-far, 0.13)), across((0.13, far)));
    let half = built(topo::intersect(&barrel(tol), &own, tol));
    // Half the barrel, and the slab `0 ≤ y ≤ 0.13` of it, `0.26·∫w dz`.
    let in_half = 0.5 * barrel_below(2.0) + 0.26 * (2.4 - 0.4 / 3.0);
    holds(&half, in_half, tol);
    let united = built(topo::union(&half, &other, tol));
    holds(&united, 4.87 * 100.0 + in_half, tol);
    for itself in [
        topo::subtract(&half, &other, tol),
        topo::intersect(&half, &own, tol),
    ] {
        holds(&built(itself), in_half, tol);
    }
    // The brick on the half's own side holds it, and is the union: the two
    // coplanar faces merge, their spline edges restated on the plane.
    let held = built(topo::union(&half, &own, tol));
    holds(&held, 5.13 * 100.0, tol);
}

/// **A round loft cut level at the knot of its own walls** is cut into two
/// mirror halves, each half its volume. The circles have radii
/// 1, 1.4, 1.4 and 1 at `z` 0 to 3, so the walls, of degree 2, have a knot
/// at `z = 1.5`, and the cut's edges run along it to within their rounding.
///
/// *Breaks if* a trim edge along a knot is bounded over its whole column:
/// each half then reads its volume to about 2.
#[test]
fn a_round_loft_cut_at_its_walls_knot_holds_its_halves() {
    let tol = Tol::witness();
    let third = std::f64::consts::TAU / 3.0;
    let sections: Vec<_> = [1.0, 1.4, 1.4, 1.0]
        .into_iter()
        .map(|r: f64| {
            let corner = |k: f64| {
                let (y, x) = (k * third).sin_cos();
                (Point2::new(r * x, r * y), (0.25 * third).tan())
            };
            vec![profile::test_support::bulge_loop(vec![
                corner(0.0),
                corner(1.0),
                corner(2.0),
            ])]
        })
        .collect();
    let at = stacked_at(&[0.0, 1.0, 2.0, 3.0]);
    let loft = sweep::loft_body::<f64>(&sections, &at, 2, tol).unwrap();
    let loft = finished("the loft", loft.body.into_body(), tol);
    let far = 5.0;
    let above = brick::<f64>((-far, far), (-far, far), (1.5, far), tol);
    let above = finished("the half space", above, tol);
    let bar = 1e-5 + 3e4 * tol.eps();
    let read = |what: &str, body: &AtRestBody<f64>| {
        let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap()
            .enclosure;
        assert!(read.volume_pad < bar, "{what}: {read:?} past {bar:e}");
        (read.volume, read.volume_pad)
    };
    let (whole, pad) = read("the loft", &loft);
    let (below, own_below) = read("below", &built(topo::subtract(&loft, &above, tol)));
    let (over, own_over) = read("above", &built(topo::intersect(&loft, &above, tol)));
    for (what, half, own) in [("below", below, own_below), ("above", over, own_over)] {
        let off = (half - 0.5 * whole).abs();
        assert!(off <= own + 0.5 * pad, "{what}: {half} of {whole}");
    }
}
