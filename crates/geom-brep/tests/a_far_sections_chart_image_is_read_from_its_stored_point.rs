//! An ellipse held on its arc is imaged and bounded from the point it
//! stores, at every size: its plane chart image certifies on its own
//! plane and refuses a plane the band's width off it, and the cone's
//! incidence bound and its focal chart image pass a cone section whose
//! centre lies megametres off the arc it serves.
//!
//! The oracles, taken in 60-digit arithmetic on the stored numbers each
//! fixture prints (anchor, axis, seam, semi-axes, phase, span): every
//! ellipse below lies in its own plane to 1e-16 m over the span, and
//! every cone section lies on its cone to 1.3e-16 m over the edge's span.
//! So a refusal on the own plane or the own cone, or
//! `props_cone_ellipse_on_cone` read off or in band, is a false refusal;
//! a certificate `30 ε` off would be a wrong one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Conic, Curve3, Ellipse, Frame, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::props::{PropsError, curved_face_loops};
use geom_core::{Point3, Size, Vec3};

/// The anchored ellipse `plane_cone_section` mints, of semi-axes `a` and
/// `b`, its anchor off the origin and its frame turned off the axes.
#[allow(clippy::disallowed_methods)]
fn anchored(a: f64, b: f64) -> Ellipse<f64> {
    Ellipse::anchored(
        Point3::new(1.3, -0.7, 0.4),
        Vec3::new(
            0.552_224_005_079_454_5,
            0.311_002_641_842_427_3,
            0.773_515_355_362_152_8,
        ),
        Vec3::new(
            0.681_651_412_537_234_2,
            -0.702_621_773_621_506,
            -0.204_142_095_166_485_82,
        ),
        Size::fixture(a),
        Size::fixture(b),
    )
}

/// `e`'s own plane lifted `lift` along its normal.
#[allow(clippy::disallowed_methods)]
fn plane_of(e: &Ellipse<f64>, lift: f64) -> Surface<f64> {
    let (n, u) = (e.axis(), e.u_ref());
    Surface::Plane {
        frame: Frame::new(Point3::new(1.3, -0.7, 0.4) + n * lift, n, u),
    }
}

/// `chart_pcurve` then the certificate over ten metres of arc either side
/// of the anchor.
fn certify(e: Ellipse<f64>, plane: &Surface<f64>) -> Result<(), String> {
    let carrier = Curve3::Ellipse(e);
    let half = 10.0 / e.semi_v();
    let image = geom_brep::chart_pcurve(&carrier, plane, band()).map_err(|r| format!("{r:?}"))?;
    geom_brep::PcurveCache::certify(image, -half, half, &carrier, plane, band())
        .map(|_| ())
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn a_far_sections_plane_image_certifies_on_its_own_plane_at_every_size() {
    let eps = band().zero();
    for a in [1e3_f64, 1e6, 1e9] {
        for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
            let e = anchored(a, b);
            assert!(
                certify(e, &plane_of(&e, 0.0)).is_ok(),
                "{shape} a = {a:e}: the image on its own plane refuses: {:?}",
                certify(e, &plane_of(&e, 0.0))
            );
            assert!(
                certify(e, &plane_of(&e, 30.0 * eps)).is_err(),
                "{shape} a = {a:e}: the image certifies on a plane 30 ε off"
            );
        }
    }
}

/// The cone `z ≥ 1` of half-angle `0.5` about the `z` axis, and the
/// section by the plane through the point at slant `1` on the generator
/// at azimuth `0`, tilted `delta` from the plane parallel to the opposite
/// generator: an ellipse whose centre runs off as `1/delta`.
#[allow(clippy::disallowed_methods)]
fn near_parabola(delta: f64) -> (Surface<f64>, Curve3<f64>, Point3<f64>) {
    let alpha = 0.5_f64;
    let cone = Surface::Cone {
        frame: Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let q = Point3::new(alpha.sin(), 0.0, 1.0 + alpha.cos());
    let n = Vec3::new((alpha + delta).cos(), 0.0, (alpha + delta).sin());
    let plane = Surface::Plane {
        frame: Frame::new(q, n, Vec3::unit_y()),
    };
    let reach = geom_brep::Reach::fixture(q, 4.0);
    let Ok(PlaneConeSection::TiltedEllipse(section)) =
        plane_cone_section(&plane, &cone, &reach, band())
    else {
        panic!("δ = {delta:e}: the plane meets the cone in an ellipse")
    };
    (cone, section, q)
}

#[test]
fn a_far_cone_sections_arc_is_bounded_on_its_cone() {
    for delta in [1e-2_f64, 1e-5, 1e-8] {
        let (cone, section, q) = near_parabola(delta);
        let Curve3::Ellipse(e) = section else {
            panic!("an ellipse")
        };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let half = 0.5 / b.min(a);
        let edge = crate::shared::topo::edge(section, t - half, t + half, 0, 1);
        // The one edge does not close a loop, so the lane answers
        // `ChartLoopOpen` after every edge's incidence has passed.
        match curved_face_loops(&cone, &[&[edge]], true, band()) {
            Err(PropsError::ChartLoopOpen) => {}
            other => {
                panic!("δ = {delta:e}, a = {a:e}: the arc on the cone is not read on it: {other:?}")
            }
        }
    }
}

/// `chart_pcurve` then the certificate of `section` on `cone` over
/// `±0.5/b` about the anchor `q`.
fn certify_on(cone: &Surface<f64>, section: &Curve3<f64>, q: Point3<f64>) -> Result<(), String> {
    let Curve3::Ellipse(e) = section else {
        panic!("an ellipse")
    };
    let (a, b) = e.semi_axes();
    let t = e.param_in(q, (-3.0, 3.0));
    let half = 0.5 / b.min(a);
    let image = geom_brep::chart_pcurve(section, cone, band()).map_err(|r| format!("{r:?}"))?;
    geom_brep::PcurveCache::certify(image, t - half, t + half, section, cone, band())
        .map(|_| ())
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn a_far_cone_sections_focal_image_certifies_on_its_cone_and_refuses_off_it() {
    let eps = band().zero();
    for delta in [1e-2_f64, 1e-5, 1e-8] {
        let (cone, section, q) = near_parabola(delta);
        assert!(
            certify_on(&cone, &section, q).is_ok(),
            "δ = {delta:e}: the focal image on its cone refuses: {:?}",
            certify_on(&cone, &section, q)
        );
        // Moved along the axis by `30 ε / sin α`: 30 ε off the cone.
        let off = section
            .translated(Vec3::unit_z() * (30.0 * eps / 0.5_f64.sin()))
            .unwrap();
        assert!(
            certify_on(&cone, &off, q).is_err(),
            "δ = {delta:e}: the image certifies for a section 30 ε off its cone"
        );
    }
}
