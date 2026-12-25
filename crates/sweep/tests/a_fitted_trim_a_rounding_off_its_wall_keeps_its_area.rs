//! **A cut wall whose fitted trim ends a rounding off its chart measures.**
//! A unit circle lofted to its own copy turned about an axis beside it, met
//! with a box across the walls' thin side: a fitted section curve on a wall
//! ends at `v = −1e-17`, where the chart starts at zero. The trimmed
//! quadrature holds that end to the chart and pays for the move
//! (`props::quad::trimmed`, `TrimCell::held_to`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, rigid_places, turn_about};
use topo::{AtRestBody, BooleanResult};

/// The unit circle in two half turns from 45°, lofted at degree 1 to its copy
/// turned by 0.4 about the axis through `(1.05, 0, 0)` along
/// `(0, cos 0.6, sin 0.6)`. The end off the chart is the last bit of a
/// rounding, so how each number is computed is the pose: the second vertex is
/// at `cos(45° + π)` and the first section is placed by the identity.
fn turned_loft(t: Tol) -> AtRestBody<f64> {
    let vertex = |k: f64| {
        let angle = 45f64.to_radians() + PI * k;
        (Point2::new(angle.cos(), angle.sin()), 1.0)
    };
    let section = || vec![bulge_loop(vec![vertex(0.0), vertex(1.0)])];
    let along = [0.0, 0.6f64.cos(), 0.6f64.sin()];
    let turned = turn_about([1.05, 0.0, 0.0], along, 0.4);
    let loft = sweep::loft_body::<f64>(
        &[section(), section()],
        &rigid_places(&[Affine3::identity(), turned], t),
        &sweep::LoftMatch::InOrder,
        1,
        t,
    );
    loft.expect("the circle lofts").body
}

fn volume(what: &str, body: &AtRestBody<f64>, t: Tol) -> (f64, f64) {
    let m = topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
        .unwrap_or_else(|e| panic!("{what} measures: {e}"));
    let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
    println!("{what}: {v} ± {pad:e}");
    (v, pad)
}

/// **The two parts that a box cuts a turned loft into add up to it** (the
/// pose of `a-fitted-trim-a-rounding-below-its-wall-leaves-the-face-no-area`).
/// Red at ε = 1e-9 where the end off the chart is left there: that wall's area
/// is NaN and the part in the box has no volume.
#[test]
fn a_turned_loft_and_a_box_split_its_volume() {
    let t = Tol::witness();
    let loft = turned_loft(t);
    let slab = brick::<f64>((0.8, 1.4), (-0.05, 0.3), (-0.4, 0.4), t);
    let slab = finished("the box", slab, t);
    let part = |name: &str, got: Result<BooleanResult<f64>, topo::BooleanError>| match got {
        Ok(BooleanResult::Body(b)) => volume(name, &b.body, t),
        other => panic!("{name}: {other:?}"),
    };
    let (whole, pad) = volume("the loft", &loft, t);
    let (inside, pad_in) = part("in the box", topo::intersect(&loft, &slab, t));
    let (outside, pad_out) = part("out of it", topo::subtract(&loft, &slab, t));
    assert!(inside > 0.0 && inside < whole);
    assert!(
        (inside + outside - whole).abs() <= pad + pad_in + pad_out + 1e-12 * whole,
        "{inside} and {outside} make {whole}"
    );
}
