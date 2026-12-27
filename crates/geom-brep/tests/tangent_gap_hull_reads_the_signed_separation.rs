//! **The certificate's `geom_brep::CertifyRead::TangentGapHullSup` reads the pair's SIGNED
//! separation** `r₁ − σ·r₂` between samples, on one partition both
//! surfaces share, never the two surfaces' distances summed. Two
//! fixtures, a unit sphere and a unit cylinder about one axis:
//!
//! - the sphere's centre `δ` off the axis, read along the circle halfway
//!   between them: the separation is `−δ·cos t`, each residual half of
//!   it, so the edge certifies up to the band's edge, `δ = 0.985ε`, where
//!   a sum of the two distances would read `0.985ε` plus both bounds'
//!   slack;
//! - the two exactly touching along their shared equator, the witness
//!   circle displaced `0.8ε` off both along the shared normal: each
//!   distance is `0.8ε` and their sum `1.6ε`, while the separation, the
//!   claim, is zero, and the edge certifies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::arena2;
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Vec3};

fn frame(o: Point3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
}

/// The edge along `carrier` over `[0, π]` between a unit sphere centred
/// at `ball` and the unit cylinder about the z axis.
fn certify(ball: Point3<f64>, carrier: Curve3<f64>) -> Result<EdgeCurve<f64>, CertifyError> {
    certify_over(ball, carrier, (0.0, core::f64::consts::PI))
}

/// [`certify`] over `(t0, t1)`.
fn certify_over(
    ball: Point3<f64>,
    carrier: Curve3<f64>,
    window: (f64, f64),
) -> Result<EdgeCurve<f64>, CertifyError> {
    let sphere = Surface::Sphere {
        frame: frame(ball),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let bore = Surface::Cylinder {
        frame: frame(Point3::origin()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    certify_pair(sphere, bore, carrier, window)
}

/// The edge along `carrier` over `(t0, t1)` between `s1` and `s2`.
fn certify_pair(
    s1: Surface<f64>,
    s2: Surface<f64>,
    carrier: Curve3<f64>,
    (t0, t1): (f64, f64),
) -> Result<EdgeCurve<f64>, CertifyError> {
    let (k1, k2, map) = arena2(s1, s2);
    let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::TangentIntersection {
            pair: SurfacePair::new(k1, k2),
            witness: carrier.eval(0.5 * (t0 + t1)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::certify(
        spec,
        p0,
        p1,
        |k| map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
}

fn circle(center: Point3<f64>, radius: f64) -> Curve3<f64> {
    Curve3::circle(
        center,
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(radius),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

#[test]
fn an_off_axis_ball_certifies_to_the_bands_edge() {
    let eps = band().zero();
    for delta in [0.5 * eps, 0.985 * eps] {
        let got = certify(
            Point3::new(delta, 0.0, 0.0),
            circle(Point3::new(0.5 * delta, 0.0, 0.0), 1.0),
        );
        assert!(got.is_ok(), "δ = {delta:e}: {got:?}");
    }
}

#[test]
fn a_witness_displaced_along_the_normal_reads_the_separation_not_the_sum() {
    let eps = band().zero();
    let lift = 0.8 * eps;
    let carrier = circle(Point3::origin(), 1.0 + lift);
    // The premise: the witness stands `0.8ε` off each surface, so the
    // two distances sum past ε.
    let p = carrier.eval(1.0);
    let sphere = Surface::Sphere {
        frame: frame(Point3::origin()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let bore = Surface::Cylinder {
        frame: frame(Point3::origin()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let (r1, r2) = (
        geom_brep::implicit_residual(&sphere, p),
        geom_brep::implicit_residual(&bore, p),
    );
    assert!(r1.abs() + r2.abs() > eps, "the sum: {r1:e} + {r2:e}");
    let got = certify(Point3::origin(), carrier);
    assert!(got.is_ok(), "the separation is zero: {got:?}");
}

/// The window whose nine samples stand `h/2 = 0.22` rad either side of
/// `t = 0`, between samples four and five, and stay off `±π`: a miss
/// `δ·cos t` peaks between samples, at `δ`, while every sample reads at
/// most `δ·cos 0.22 ≈ 0.976·δ`.
const BETWEEN: (f64, f64) = (-4.5 * 0.44, 3.5 * 0.44);

/// **A separation past ε only between samples refuses at the touch.** A
/// torus (`R = 1`, `r = 0.2`) and a plane tilted `φ` off its top, with
/// `sin φ = 1.02ε`, along the top latitude tilted `φ/2`: the circle
/// stands `∓(φ/2)·cos t` off each surface, within ε of both everywhere,
/// and the pair's separation `φ·cos t` peaks between samples, at `1.02ε`,
/// where every sample reads at most `0.995ε`. Parallelism is the tilt
/// over `κ_rel = 1/r`, far inside the band, so only the touch's signed
/// reading between samples sees the miss; it reads before the drift
/// (the circle is off the torus's axis). A torus divisor read too large
/// (its distance read short) clears it.
#[test]
fn a_separation_past_eps_between_samples_refuses_at_the_touch() {
    let eps = band().zero();
    let phi = (1.02 * eps).asin();
    let half = 0.5 * phi;
    let torus = Surface::Torus {
        frame: frame(Point3::origin()),
        ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
    };
    let top = Point3::new(0.0, 0.0, 0.2);
    let tilted = Surface::Plane {
        frame: geom::Frame::new(
            top,
            Vec3::new(phi.sin(), 0.0, phi.cos()),
            Vec3::new(phi.cos(), 0.0, -phi.sin()),
        ),
    };
    let carrier = Curve3::circle(
        top,
        Vec3::new(half.sin(), 0.0, half.cos()),
        geom_core::Size::fixture(1.0),
        Vec3::new(half.cos(), 0.0, -half.sin()),
    );
    let got = certify_pair(torus, tilted, carrier, BETWEEN);
    assert!(
        matches!(
            got,
            Err(CertifyError::Escalated {
                check: geom_brep::CertCheck::TangentHull,
                ..
            })
        ),
        "the touch between samples: {got:?}"
    );
}

/// **A witness off both surfaces only between samples refuses at limb
/// 2.** The sphere and the bore touch exactly along the equator; the
/// witness circle is centred `δ = 1.02ε` off the axis, so it stands
/// `≈ δ·cos t` off BOTH surfaces along their shared normal. Every sample
/// reads within ε of each, and the touch, the two distances' difference,
/// is zero throughout: only the witness's own limb 2 against each surface
/// sees the `1.02ε` between samples.
#[test]
fn a_witness_off_both_surfaces_between_samples_refuses_at_limb_2() {
    let eps = band().zero();
    let delta = 1.02 * eps;
    let got = certify_over(
        Point3::origin(),
        circle(Point3::new(delta, 0.0, 0.0), 1.0),
        BETWEEN,
    );
    assert!(
        matches!(got, Err(CertifyError::AnalyticRung3(_))),
        "the witness between samples: {got:?}"
    );
}

/// **The touch reads a gap at its size on every kind**, so a divisor read
/// too large on any kind (its distance read short) shows. Each row is a
/// circle standing a true gap `g = 1.5ε` off one surface, on its outer
/// side, paired with the plane the circle lies in (its distance exactly
/// zero): the touch's enclosure must hold `g`, and so not clear ε. A
/// distance read short (a divisor read too large) leaves `g` outside it.
#[test]
fn the_touch_reads_a_gap_at_its_size_on_every_kind() {
    use geom_core::test_support::RawEnds as _;
    let eps = band().zero();
    let g = 1.5 * eps;
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let at = |h: f64| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, h), z, x),
    };
    let ring = |h: f64, radius: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, h),
            z,
            geom_core::Size::fixture(radius),
            x,
        )
    };
    let torus = Surface::Torus {
        frame: frame(Point3::origin()),
        ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
    };
    let alpha = 0.5f64;
    let cone = Surface::Cone(geom::Cone::at_apex(
        frame(Point3::origin()),
        geom::ConeSlope::fixture_half_angle(alpha),
    ));
    let (h, slant) = (0.7, g / alpha.cos());
    let rows: [(&str, Surface<f64>, Curve3<f64>, f64); 7] = [
        ("plane", at(0.0), ring(g, 1.0), g),
        (
            "cylinder",
            Surface::Cylinder {
                frame: frame(Point3::origin()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            ring(0.0, 1.0 + g),
            0.0,
        ),
        (
            "sphere",
            Surface::Sphere {
                frame: frame(Point3::origin()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            ring(0.0, 1.0 + g),
            0.0,
        ),
        (
            "torus, outer equator",
            torus.clone(),
            ring(0.0, 1.2 + g),
            0.0,
        ),
        ("torus, inner equator", torus, ring(0.0, 0.8 - g), 0.0),
        (
            "cone, opening nappe",
            cone.clone(),
            ring(h, h * alpha.tan() + slant),
            h,
        ),
        (
            "cone, mirror nappe",
            cone,
            ring(-h, h * alpha.tan() + slant),
            -h,
        ),
    ];
    let lane = geom_brep::NurbsLane::<f64>::certified();
    let quarter = (0.0, core::f64::consts::FRAC_PI_2);
    for (what, surface, carrier, height) in rows {
        let flat = at(height);
        let s = lane
            .tangent_touch(&carrier, quarter, [(&surface, true), (&flat, true)], band())
            .unwrap_or_else(|e| panic!("{what}: the touch reads: {e:?}"));
        let geom_brep::TouchMargin::Enclosure(s) = s else {
            panic!("{what}: a point scalar's touch is its enclosure: {s:?}")
        };
        let s = (s.lo(), s.hi());
        assert!(
            s.0 <= g && g <= s.1,
            "{what}: the enclosure [{:e}, {:e}] holds the gap {g:e}",
            s.0,
            s.1
        );
        assert!(
            s.1 > eps,
            "{what}: the enclosure [{:e}, {:e}] does not clear ε",
            s.0,
            s.1
        );
    }
}

/// A ball of radius `0.8` centred at `ball` in the hole of the torus
/// `R = 1`, `r = 0.2` about the z axis: tangent along the torus's inner
/// equator, their outward normals OPPOSED there (σ = −1), so the
/// separation is `r₁ + r₂`.
fn ball_in_the_hole(
    ball: Point3<f64>,
    carrier: Curve3<f64>,
    window: (f64, f64),
) -> Result<EdgeCurve<f64>, CertifyError> {
    let sphere = Surface::Sphere {
        frame: frame(ball),
        radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
    };
    let torus = Surface::Torus {
        frame: frame(Point3::origin()),
        ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
    };
    certify_pair(sphere, torus, carrier, window)
}

/// **The opposed pair reads the separation too, both ways.** The witness
/// circle displaced `0.8ε` outward stands `+0.8ε` off the ball and `−0.8ε`
/// off the torus (inside its tube): the separation `r₁ + r₂` is zero and
/// the edge certifies, where a σ read the wrong way would read `1.6ε`.
/// The ball centred `1.02ε` off the axis, read along the circle halfway:
/// each surface's distance is about half of `1.02ε·cos t`, every sample
/// within ε, and the separation past ε only between samples, so the touch
/// refuses.
#[test]
fn an_opposed_pair_reads_its_separation_both_ways() {
    let eps = band().zero();
    let pi = core::f64::consts::PI;
    let lifted = circle(Point3::origin(), 0.8 + 0.8 * eps);
    let got = ball_in_the_hole(Point3::origin(), lifted, (0.0, pi));
    assert!(
        got.is_ok(),
        "the displaced witness's separation is zero: {got:?}"
    );
    let delta = 1.02 * eps;
    let got = ball_in_the_hole(
        Point3::new(delta, 0.0, 0.0),
        circle(Point3::new(0.5 * delta, 0.0, 0.0), 0.8),
        BETWEEN,
    );
    assert!(
        matches!(
            got,
            Err(CertifyError::Escalated {
                check: geom_brep::CertCheck::TangentHull,
                ..
            })
        ),
        "the opposed pair's touch between samples: {got:?}"
    );
}
