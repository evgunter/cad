//! **The touch between samples reads the pair's SIGNED separation**
//! `ε₁d₁ + ε₂d₂`, each `dᵢ` the carrier's signed distance from its
//! surface, on one partition both share: never the two distances summed.
//! A unit sphere in a unit bore:
//!
//! - its centre `δ` off the bore's axis, read along the circle halfway
//!   between them: the separation is `−δ·cos t` (crossing by `δ` at
//!   `t = 0`, apart by `δ` at `t = π`), each residual half of it, and the
//!   pair touches up to the band's edge, `δ = 0.985ε`;
//! - coaxial, exactly touching along the equator, the witness circle
//!   displaced `0.8ε` off both along the shared normal: each distance is
//!   `0.8ε`, the sum `1.6ε`, the separation zero, and the pair touches.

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
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let bore = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let halfway = Curve3::circle(
        Point3::new(0.5 * delta, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    (ball, bore, halfway)
}

fn read(delta: f64) -> TangentVerdict {
    let (ball, bore, halfway) = off_axis_ball(delta);
    along(&ball, &bore, &halfway)
}

fn along(ball: &Surface<f64>, bore: &Surface<f64>, halfway: &Curve3<f64>) -> TangentVerdict {
    // The bore's face looks into the hole: its outward normal is the
    // cylinder's inward one, opposed to the ball's.
    tangent_locus_relation(
        ball,
        true,
        bore,
        false,
        halfway,
        0.0,
        core::f64::consts::TAU,
        band(),
    )
}

#[test]
fn an_off_axis_ball_touches_to_the_bands_edge() {
    let eps = band().zero();
    for delta in [0.5 * eps, 0.985 * eps] {
        let got = read(delta);
        assert!(
            matches!(got, TangentVerdict::Touch(_)),
            "δ = {delta:e}: {got:?}"
        );
    }
}

#[test]
fn a_witness_displaced_along_the_normal_reads_the_separation_not_the_sum() {
    let eps = band().zero();
    let lift = 0.8 * eps;
    let (ball, bore, _) = off_axis_ball(0.0);
    let witness = Curve3::circle(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0 + lift),
        Vec3::new(1.0, 0.0, 0.0),
    );
    // The premise: the witness stands `0.8ε` off each surface, so the
    // two distances sum past ε.
    let p = witness.eval(1.0);
    let (r1, r2) = (
        geom_brep::implicit_residual(&ball, p),
        geom_brep::implicit_residual(&bore, p),
    );
    assert!(r1.abs() + r2.abs() > eps, "the sum: {r1:e} + {r2:e}");
    let got = along(&ball, &bore, &witness);
    assert!(
        matches!(got, TangentVerdict::Touch(_)),
        "the separation is zero: {got:?}"
    );
}

/// **A separation past ε only between samples is the touch's to refuse.**
/// A ball of radius `0.8` in the hole of the torus `R = 1`, `r = 0.2`,
/// its centre `1.02ε` off the axis, read along the circle halfway between
/// them over a window whose samples stand `0.22` rad either side of the
/// separation's peak: every sample reads within ε, each surface's distance
/// is about half the separation, and the separation `≈ 1.02ε·cos t` passes
/// ε only between samples. The table's touch, the signed reading between
/// samples, escalates on it, ahead of the drift (the circle is off the
/// torus's axis).
#[test]
fn a_separation_past_eps_between_samples_escalates_at_the_touch() {
    let eps = band().zero();
    let delta = 1.02 * eps;
    let ball = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(delta, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
    };
    let halfway = Curve3::circle(
        Point3::new(0.5 * delta, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(0.8),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let h = 0.44;
    let got = tangent_locus_relation(
        &ball,
        true,
        &torus,
        true,
        &halfway,
        -4.5 * h,
        3.5 * h,
        band(),
    );
    match got {
        TangentVerdict::InBand(diag) => {
            assert_eq!(
                diag.diag().predicate,
                Some(topo::ContactVerifyRead::Touch.erased()),
                "{diag:?}"
            );
        }
        other => panic!("the touch between samples escalates: {other:?}"),
    }
}
