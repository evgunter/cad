//! **The touch between samples reads the SUM of the two surfaces'
//! limb-2 bounds.** A unit sphere in a unit bore, its centre `δ` off the
//! bore's axis, read along the circle halfway between them: the pair's
//! separation is `−δ·cos t` (crossing by `δ` at `t = 0`, apart by `δ` at
//! `t = π`), each residual half of it. Every sample reads the touch
//! within ε when `δ ≤ ε`, and so does each surface's limb 2; the touch,
//! `|r₁ − σ·r₂| ≤ |r₁| + |r₂|` bounded by the two limbs summed, is what
//! escalates near the band's edge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};
use topo::boolean::contact_verify::tangent_locus_relation;
use topo::contact::TangentVerdict;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn off_axis_ball(delta: f64) -> (Surface<f64>, Surface<f64>, Curve3<f64>) {
    let ball = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(delta, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 1.0,
    };
    let bore = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 1.0,
    };
    let halfway = Curve3::circle(
        Point3::new(0.5 * delta, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        1.0,
        Vec3::new(1.0, 0.0, 0.0),
    );
    (ball, bore, halfway)
}

fn read(delta: f64) -> TangentVerdict {
    let (ball, bore, halfway) = off_axis_ball(delta);
    // The bore's face looks into the hole: its outward normal is the
    // cylinder's inward one, opposed to the ball's.
    tangent_locus_relation(
        &ball,
        true,
        &bore,
        false,
        &halfway,
        0.0,
        core::f64::consts::TAU,
        band(),
    )
}

#[test]
fn the_touch_between_samples_sums_both_surfaces_limbs() {
    let eps = band().zero();
    let tau = core::f64::consts::TAU;
    assert!(
        matches!(read(0.5 * eps), TangentVerdict::Touch(_)),
        "0.5ε: {:?}",
        read(0.5 * eps)
    );
    let delta = 0.985 * eps;
    let (ball, bore, halfway) = off_axis_ball(delta);
    let lane = geom_brep::NurbsLane::<f64>::certified();
    let limb = |s: &Surface<f64>| {
        lane.tangent_witness(&halfway, (0.0, tau), s, band())
            .unwrap()
    };
    let bounds = [limb(&ball), limb(&bore)];
    // The fixture's premise: each surface's limb 2 clears alone, about
    // half the separation each, and their sum puts the touch past ε.
    assert!(
        bounds.iter().all(|&b| b <= 0.6 * eps),
        "each limb: {bounds:?}"
    );
    assert!(bounds[0] + bounds[1] > eps, "the sum: {bounds:?}");
    match read(delta) {
        TangentVerdict::InBand(diag) => {
            assert_eq!(diag.predicate, Some("contact_tangent_touch"), "{diag:?}");
        }
        other => panic!("{delta:e}: the touch refuses on the summed limbs: {other:?}"),
    }
}
