//! **A round loft holds what stands on its axis**: `point_in_solid`, and
//! the three ops of a ball there. The loft's walls share their seams at
//! `x = ±1` and `y = ±1`, so the first ray of the schedule, along `x`,
//! leaves the axis exactly at a seam, where neither wall's door reads the
//! crossing and the ray has to be set aside. It once answered `Out`
//! (`work/splice/a-point-on-a-round-lofts-axis-read-outside-it.md`).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Band, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, lofted_cylinder};
use topo::SolidContainment;
use topo::test_support::{assert_volume_near, pinned_resolution};

/// Red where a ray at the seam of two spline walls crosses neither and is
/// not set aside.
#[test]
fn a_ball_on_a_round_lofts_axis_is_inside_it() {
    // Pinned red at 1e-6, as it has been since PR 10914 landed it: the
    // union's volume pad is 2.8e-3 there, over the row's flat 1e-3
    // (`work/lathe/the-ball-in-a-round-lofts-union-pad-is-over-its-flat-bar-at-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a ball on a round lofts axis is inside it",
        &["the union: ± 2.77"],
        a_ball_on_a_round_lofts_axis_is_inside_it_row,
    );
}

/// The row [`a_ball_on_a_round_lofts_axis_is_inside_it`] runs, under its pin.
fn a_ball_on_a_round_lofts_axis_is_inside_it_row() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let loft = finished("the lofted cylinder", lofted_cylinder(2.0, tol), tol);
    for z in [0.25, 1.0, 1.25, 1.75] {
        let at = topo::point_in_solid(&loft, Point3::new(0.0, 0.0, z), band, tol);
        assert!(matches!(at, Ok(SolidContainment::In)), "z = {z}: {at:?}");
    }
    let r = 0.25;
    let ball = finished(
        "the ball",
        ball_poled_z(r, Vec3::new(0.0, 0.0, 1.0), tol),
        tol,
    );
    let (v_loft, v_ball) = (2.0 * PI, 4.0 / 3.0 * PI * r * r * r);
    for (what, result, want) in [
        ("the union", topo::boolean::union(&loft, &ball, tol), v_loft),
        (
            "the meet",
            topo::boolean::intersect(&loft, &ball, tol),
            v_ball,
        ),
        (
            "the difference",
            topo::boolean::subtract(&loft, &ball, tol),
            v_loft - v_ball,
        ),
    ] {
        let result = result.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let body = &result
            .body()
            .unwrap_or_else(|| panic!("{what} is empty"))
            .body;
        let m = topo::mass_properties(body, tol, pinned_resolution(tol)).unwrap();
        let (volume, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
        assert!(pad < 1e-3, "{what}: ± {pad:e}");
        assert_volume_near(what, volume, pad, want, 1e-6);
    }
}

/// Scratch: outside the slow set's list.
#[test]
fn zz_a_ball_on_a_round_lofts_axis_i() {
    a_ball_on_a_round_lofts_axis_is_inside_it();
}
