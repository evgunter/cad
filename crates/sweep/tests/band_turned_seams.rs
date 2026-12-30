//! **A body filleted in place and then turned is the body that it was.** Two
//! bands that meet at a corner of the rim nearly straight on cross at a small
//! angle, and the seam's certificate is read again wherever the body is put.
//! Read along the world's axes alone it held in place and not turned.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/ssi/",
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_feet_and_mouths.rs",
    "crates/sweep/tests/band_round_turn.rs",
];

use geom_core::{Affine3, Point3, Vec3};
use sweep::test_support::at_rest;
use topo::{AtRestBody, validate_geometric};

use super::band_feet_and_mouths::block;
use super::band_round_turn::{Outline, Verb, at_height, edges_where, prism, tol, volume};

/// `body` turned by `deg` about `axis` is valid, and holds what it held.
fn holds_turned(what: &str, body: &AtRestBody<f64>, axis: Vec3<f64>, deg: f64) {
    let to = Affine3::rotation_about_axis(Point3::origin(), axis.normalize(), deg.to_radians());
    let to = geom_core::test_support::rigid(&to, tol());
    let moved = topo::transform_rigid(body, &to).unwrap();
    let what = format!("{what}, {deg} degrees about {axis:?}");
    validate_geometric(&moved, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let ((v0, w0), (v1, w1)) = (volume::<f64>(body), volume::<f64>(&at_rest(&moved, tol())));
    assert!((v0 - v1).abs() <= w0 + w1, "{what}: {v0} and then {v1}");
}

/// **A plate whose top's rim turns by 0.0031 rad at a corner**, beside an arc
/// on either side, the whole rim filleted. Its tangent there lies along x, so
/// in place and at quarter turns the seam lies along the axes, and at every
/// other turn it does not. At a coarser tolerance the outline itself is too
/// near tangent there to be told, and at the finest the fillet refuses.
#[test]
fn a_filleted_plate_with_a_nearly_straight_corner_turns() {
    if !(1e-10..1e-8).contains(&tol().eps()) {
        return;
    }
    let o: Outline = vec![
        (0.745_119, -0.279_685, 0.181_496),
        (0.0, 0.0, 0.530_816),
        (-0.248_389, -0.369_601, 0.0),
        (-1.6, -1.6, 0.0),
        (1.6, -1.6, 0.0),
    ];
    let plate = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
    let rim = edges_where(&plate, |p| (p.z - 1.0).abs() < 1e-9);
    assert_eq!(rim.len(), o.len(), "FIXTURE: the top's rim");
    let out = Verb::Fillet
        .apply::<f64>(&plate, &rim, 0.066_857_924_711_297_67)
        .unwrap();
    let up = Vec3::new(0.0, 0.0, 1.0);
    for (axis, deg) in [
        (up, 90.0),
        (up, 15.0),
        (up, 45.0),
        (up, 200.0),
        (Vec3::new(0.3, -0.5, 0.8), 40.0),
        (Vec3::new(-0.7, 0.2, 0.4), 130.0),
    ] {
        holds_turned("the plate", &out.body, axis, deg);
    }
}

/// **A boss's whole foot whose bands meet at 0.16 and 0.19 rad**, at every
/// 15 degrees.
#[test]
fn a_filleted_foot_with_small_turns_turns() {
    let o: Outline = vec![
        (1.2, 0.0, 0.0),
        (0.017_709, 0.751_335, 1.663_862),
        (0.159_567, -0.491_373, 0.0),
    ];
    let slab =
        |o: &Outline, from: f64, h: f64| at_rest(&prism::<f64>(o, at_height(from), h), tol());
    let made = topo::boolean::union(&slab(&block(0.0), -3.0, 3.0), &slab(&o, -1.0, 4.0), tol());
    let body = at_rest(&made.unwrap().body().expect("a body").body, tol());
    let on = |p: Point3<f64>| {
        o.iter()
            .any(|&(x, y, _)| (p - Point3::new(x, y, 0.0)).norm() < 1e-9)
    };
    let rim = edges_where(&body, on);
    assert_eq!(rim.len(), o.len(), "FIXTURE: the foot");
    let out = Verb::Fillet
        .apply::<f64>(&body, &rim, 0.086_220_080_278_134_67)
        .unwrap();
    for k in 1..24 {
        holds_turned(
            "the foot",
            &out.body,
            Vec3::new(0.0, 0.0, 1.0),
            15.0 * f64::from(k),
        );
    }
}
