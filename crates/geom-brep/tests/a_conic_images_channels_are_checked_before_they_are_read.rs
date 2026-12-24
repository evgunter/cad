//! A conic's plane image is its two heights along the chart's axes
//! (`Channel::Along`), held as the conic is. Certification checks the
//! pair of channels against its chart and carrier before it reads them,
//! and refuses a pair it cannot read with a typed
//! `PcurveCertifyError::ImageMismatch`, never a panic: one channel of
//! each spelling, the conic spelling offered for a line, a height of
//! degree two, the conic restated as free harmonics. The stored constant
//! of a centre-held image is the conic's own centre, read exactly.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods
)]

use crate::shared::tol::band;
use geom::{Conic, Curve3, Ellipse, Frame, Surface};
use geom_brep::{Channel, Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::{Interval, Point3, Size, UnitVec3, Vec3, lift::Embed};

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

fn plane_of(e: &Ellipse<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: Frame::new(Point3::new(1.3, -0.7, 0.4), e.axis(), e.plane_basis().0),
    }
}

fn free(c: &Channel<f64>) -> Channel<f64> {
    let [c, a, b, l] = c.coefficients();
    Channel::Free { c, a, b, l }
}

fn is_mismatch<C>(r: Result<C, PcurveCertifyError>, row: &str) {
    match r {
        Err(PcurveCertifyError::ImageMismatch { .. }) => {}
        Err(e) => panic!("{row}: refused, but not as a mismatched image: {e:?}"),
        Ok(_) => panic!("{row}: certified"),
    }
}

/// One conic height and one free harmonic, each right on its own, at
/// f64: refused as a pair, where it once reached an `unreachable!`.
#[test]
fn one_conic_height_and_one_free_channel_are_refused() {
    let e = anchored(1e3, 300.0);
    let plane = plane_of(&e);
    let carrier = Curve3::Ellipse(e);
    let Pcurve::Harmonic { u, v } = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap()
    else {
        panic!("a conic's plane image is harmonic")
    };
    let half = 10.0 / 300.0;
    let mixed = Pcurve::Harmonic { u, v: free(&v) };
    is_mismatch(
        PcurveCache::certify(mixed, -half, half, &carrier, &plane, band()),
        "(Along, Free)",
    );
}

/// The conic's own image offered for a line in its plane, at Interval
/// (where check 4 is the whole statement): refused.
#[test]
fn a_conics_heights_offered_for_a_line_are_refused() {
    let e = anchored(1e3, 300.0);
    let plane = plane_of(&e);
    let image = geom_brep::chart_pcurve(&Curve3::Ellipse(e), &plane, band()).unwrap();
    let line = Curve3::line(
        Point3::new(1.3, -0.7, 0.4),
        UnitVec3::new(
            e.derivative_at(0.0),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap(),
    );
    let iv = <Interval as geom_core::Real>::from_f64;
    let (image, line, plane): (Pcurve<Interval>, Curve3<Interval>, Surface<Interval>) = (
        image.fixture_at(Embed),
        line.fixture_at(Embed),
        plane.fixture_at(Embed),
    );
    is_mismatch(
        PcurveCache::certify(image, iv(-1e-6), iv(1e-6), &line, &plane, band()),
        "(Along, Along) on a line",
    );
}

/// A height of degree two that agrees with the circle's own as a
/// function on the circle (it adds `δ·(κ² + σ²)/r² − δ`, zero there):
/// refused as a height of degree two, at f64 and at Interval.
#[test]
fn a_height_of_degree_two_is_refused() {
    let r = 2.0_f64;
    let centre = Point3::new(0.1, 0.2, 0.3);
    let c = geom::Circle::new(
        Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()),
        Size::fixture(r),
    );
    let carrier = Curve3::Circle(c);
    let plane = Surface::Plane {
        frame: Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()),
    };
    let Pcurve::Harmonic {
        u: Channel::Along(fu),
        v,
    } = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap()
    else {
        panic!("a circle's plane image is its heights")
    };
    for delta in [1e-3_f64, 1e-6] {
        let ghost = c
            .position()
            .squared_distance(centre, None)
            .scaled(delta / (r * r))
            .shifted(-delta);
        let bad = Pcurve::Harmonic {
            u: Channel::Along(fu.sum(&ghost)),
            v,
        };
        is_mismatch(
            PcurveCache::certify(bad.clone(), -1.0, 1.0, &carrier, &plane, band()),
            "degree two, f64",
        );
        let iv = <Interval as geom_core::Real>::from_f64;
        let (bad, carrier, plane): (Pcurve<Interval>, Curve3<Interval>, Surface<Interval>) = (
            bad.fixture_at(Embed),
            carrier.fixture_at(Embed),
            plane.fixture_at(Embed),
        );
        is_mismatch(
            PcurveCache::certify(bad, iv(-1.0), iv(1.0), &carrier, &plane, band()),
            "degree two, Interval",
        );
    }
}

/// The conic's image restated as two free harmonics: one spelling of a
/// conic's plane image is certified, and this is not it.
#[test]
fn a_conics_image_restated_as_free_harmonics_is_refused() {
    for a in [1e3_f64, 1e6] {
        let e = anchored(a, 0.3 * a);
        let plane = plane_of(&e);
        let carrier = Curve3::Ellipse(e);
        let Pcurve::Harmonic { u, v } = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap()
        else {
            panic!("a conic's plane image is harmonic")
        };
        let half = 10.0 / (0.3 * a);
        let restated = Pcurve::Harmonic {
            u: free(&u),
            v: free(&v),
        };
        is_mismatch(
            PcurveCache::certify(restated, -half, half, &carrier, &plane, band()),
            "(Free, Free)",
        );
    }
}

/// A centre-held circle's image stores the circle's centre, measured
/// along the chart's axes, exactly: the datum door hands back that
/// constant, not one derived from an arc.
#[test]
fn a_centre_held_images_constant_is_its_centre() {
    for r in [1.0, 1e3, 1e6] {
        let c = geom::Circle::new(
            Frame::new(
                Point3::new(0.1, 0.2, 0.0),
                Vec3::unit_z(),
                Vec3::new(0.6, 0.8, 0.0),
            ),
            Size::fixture(r),
        );
        let plane = Surface::Plane {
            frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        let Pcurve::Harmonic { u, v } =
            geom_brep::chart_pcurve(&Curve3::Circle(c), &plane, band()).unwrap()
        else {
            panic!("a circle's plane image is harmonic")
        };
        assert_eq!(
            (u.coefficients()[0], v.coefficients()[0]),
            (0.1, 0.2),
            "r = {r:e}"
        );
    }
}
