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
/// is itself: the cut edges have to be drawn on the brick's face, where the
/// edge door reads no image of a spline
/// (`work/splice/a-fate-cut-along-a-spline-edge-has-no-description-the-door-certifies.md`),
/// and both refuse there, typed. Red where either builds: hold it to the
/// half's volume then.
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
    for refused in [
        topo::subtract(&half, &other, tol),
        topo::intersect(&half, &own, tol),
    ] {
        assert!(
            matches!(
                refused,
                Err(BooleanError::Euler(
                    topo::EulerOpError::DescriptionUncertified {
                        error: geom_brep::CertifyError::Unimplemented,
                        ..
                    }
                ))
            ),
            "{refused:?}"
        );
    }
}

/// **A point on a wall's carrier, off the wall, is not on the wall.** The
/// barrel's half above `z = 0.6` keeps the barrel's walls' charts, trimmed
/// at the cut, so the barrel's own points below the cut lie on them, and
/// are outside the half. Within the band of the cut's edge they are on it,
/// and in the band's gap refuse. Red where a ray's start on a wall's
/// carrier refuses it with the trim unasked, where the boundary pass
/// refuses a point in band of the carrier so, and where a point near the
/// wall's edge is read clear of the wall.
#[test]
fn a_point_on_a_cut_walls_carrier_reads_by_the_wall() {
    use topo::SolidContainment::{In, OnBoundary, Out};
    let tol = Tol::witness();
    let far = 5.0;
    let above = finished(
        "the half space",
        brick::<f64>((-far, far), (-far, far), (0.6, far), tol),
        tol,
    );
    let top = built(topo::intersect(&barrel(tol), &above, tol));
    let band = geom_core::Band::linear(tol).unwrap();
    let eps = band.zero();
    // The barrel's point at `(x, y)` of its half-width at `z`, moved out by
    // `out`.
    let at = |x: f64, y: f64, z: f64, out: f64| {
        let w = 1.2 - 0.2 * (z - 1.0) * (z - 1.0);
        geom_core::Point3::new(x * w, y * w + out, z)
    };
    let is = |q, want, what: &str| {
        let got = topo::point_in_solid(&top, q, band, tol);
        assert!(matches!(got, Ok(got) if got == want), "{what}: {got:?}");
    };
    // The barrel's lower corner and its lower rim's middle, where every ray
    // of the schedule grazes the walls' carriers; and a point beside the
    // carrier by less than the band and in the band's gap.
    is(at(1.0, 1.0, 0.0, 0.0), Out, "the lower corner");
    is(at(0.0, 1.0, 0.0, 0.0), Out, "the lower rim");
    is(at(0.3, 1.0, 0.2, 0.5 * eps), Out, "within the band");
    is(at(0.3, 1.0, 0.2, -5.0 * eps), Out, "in the band's gap");
    // Beside the cut a point is as near the wall as it is to the edge.
    for below in [-0.5, 0.0, 0.5] {
        let q = at(0.3, 1.0, 0.6 - below * eps, 0.0);
        is(q, OnBoundary, &format!("{below} eps below the cut"));
    }
    for below in [1.0, 3.0] {
        let q = at(0.3, 1.0, 0.6 - below * eps, 0.0);
        let got = topo::point_in_solid(&top, q, band, tol);
        assert!(got.is_err(), "{below} eps below the cut: {got:?}");
    }
    is(at(0.3, 1.0, 1.4, 0.0), OnBoundary, "on the wall");
    is(at(0.3, 0.5, 1.4, 0.0), In, "inside");
}
