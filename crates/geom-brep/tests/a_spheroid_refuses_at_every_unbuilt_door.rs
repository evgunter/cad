//! **A spheroid is a valid surface that most doors do not read yet**, and
//! each of those doors says so. A spheroid is a sphere stretched along
//! its axis, so a sphere's answer read off one is wrong wherever the
//! reading is a distance. The rows take a carrier that lies exactly on
//! the spheroid (its equator, which is also a circle of the sphere of its
//! equatorial radius), so an answer or a refusal of the geometry is wrong
//! and a refusal of the kind is right.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, CurveKind, Surface, SurfaceKind};
use geom_brep::{
    AnalyticRung3Refusal, OffsetDistanceError, OffsetError, PcurveCache, PcurveCertifyError,
    chart_pcurve,
};
use geom_core::{NOT_YET_ENDING, Point3, Tol, Vec3};

const EQUATORIAL: f64 = 2.0;

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

/// The oblate and the prolate spheroid of equatorial radius
/// [`EQUATORIAL`].
fn spheroids() -> [Surface<f64>; 2] {
    [0.5, 3.0].map(|polar| Surface::Spheroid {
        frame: frame(),
        radii: geom::SpheroidRadii::fixture(EQUATORIAL, polar, Tol::witness()),
    })
}

/// The sphere that shares the spheroids' equator.
fn sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: frame(),
        radius: geom::Radius::fixture(EQUATORIAL, Tol::witness()),
    }
}

fn equator() -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        frame(),
        geom_core::Size::fixture(EQUATORIAL),
    ))
}

/// Both tables have an unbuilt row for a spheroid against every kind.
#[test]
fn both_tables_route_a_spheroid_to_an_unbuilt_door() {
    for other in SurfaceKind::ALL {
        for (a, b) in [
            (SurfaceKind::Spheroid, other),
            (other, SurfaceKind::Spheroid),
        ] {
            let route = geom_brep::route(a, b);
            assert!(!route.implemented, "{a:?} × {b:?}: {route:?}");
        }
    }
    for curve in CurveKind::ALL {
        let route = geom_brep::curve_face::route(curve, SurfaceKind::Spheroid);
        assert!(!route.implemented, "{curve:?}: {route:?}");
    }
}

/// The offset of a spheroid is no spheroid, so no radius is moved and the
/// distance between two of one kind is not read off their radii.
#[test]
fn a_spheroids_offset_refuses_as_unbuilt() {
    for s in spheroids() {
        for d in [0.1, -0.1] {
            let got = geom_brep::offset_surface(&s, d, band());
            let Err(refused @ OffsetError::Spheroid) = got else {
                panic!("offset by {d}: {got:?}");
            };
            assert!(refused.to_string().ends_with(NOT_YET_ENDING), "{refused}");
        }
        let got = geom_brep::offset_distance(&s, &s);
        assert!(
            matches!(got, Err(OffsetDistanceError::Offset(OffsetError::Spheroid))),
            "{got:?}"
        );
    }
}

/// **No pcurve row is certified on a spheroid, and none is refused as
/// off it.** The sphere's image of the shared equator is the spheroid's
/// too, so a check that read a sphere's distance would pass it on the
/// equator and refuse a true row elsewhere; both doors refuse the chart.
#[test]
fn a_true_image_on_a_spheroid_is_refused_for_its_chart() {
    let carrier = equator();
    let image = chart_pcurve(&carrier, &sphere(), band()).expect("the sphere's equator is imaged");
    PcurveCache::certify(image.clone(), 0.0, 1.0, &carrier, &sphere(), band())
        .expect("and certifies on the sphere");
    let unbuilt = |got: &PcurveCertifyError| {
        matches!(
            got,
            PcurveCertifyError::UnsupportedChart {
                chart: SurfaceKind::Spheroid
            }
        )
    };
    for s in spheroids() {
        // The second carrier is a tangent line at the equator: a curve
        // off the surface is refused for the chart too, as no distance is
        // read of it.
        for carrier in [
            carrier.clone(),
            Curve3::Line(geom::Line {
                origin: Point3::new(EQUATORIAL, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            }),
        ] {
            let derived = chart_pcurve(&carrier, &s, band()).expect_err("no image is derived");
            assert!(unbuilt(&derived), "{carrier:?}: {derived:?}");
        }
        let certified = PcurveCache::certify(image.clone(), 0.0, 1.0, &carrier, &s, band())
            .expect_err("no row is certified");
        assert!(unbuilt(&certified), "{certified:?}");
    }
}

/// The edge certificate bounds the operand's implicit form along the
/// carrier, and has no bound of a spheroid's: it names the kind, and does
/// not call the edge off the surface.
#[test]
fn an_edge_on_a_spheroid_has_no_bound() {
    let plane = Surface::Plane { frame: frame() };
    for s in spheroids() {
        let got = geom_brep::analytic_edge_limbs(&equator(), (0.0, 1.0), &s, &plane, band());
        assert!(
            matches!(
                got,
                Err(AnalyticRung3Refusal::NoOffsetBound {
                    operand: SurfaceKind::Spheroid,
                    ..
                })
            ),
            "{got:?}"
        );
    }
}
