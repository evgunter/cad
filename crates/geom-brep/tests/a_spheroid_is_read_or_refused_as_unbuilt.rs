//! **A spheroid at the doors of an edge**: the doors that pair it with
//! another carrier, or offset it, say that they do not read one yet, and
//! the certificates of a curve on it read its own distance. A spheroid is a
//! sphere stretched along its axis, so a sphere's answer read off one is
//! wrong wherever the reading is a distance: the equator is a circle of
//! both, and no other parallel is.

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

/// Both tables have an unbuilt row for a spheroid against every kind but
/// a plane, which cuts it, and a line, a circle and an ellipse, whose
/// crossings are read.
#[test]
fn both_tables_route_a_spheroid_to_an_unbuilt_door_past_a_plane_a_line_and_a_conic() {
    for other in SurfaceKind::ALL {
        for (a, b) in [
            (SurfaceKind::Spheroid, other),
            (other, SurfaceKind::Spheroid),
        ] {
            let route = geom_brep::route(a, b);
            assert_eq!(
                route.implemented,
                other == SurfaceKind::Plane,
                "{a:?} × {b:?}: {route:?}"
            );
        }
    }
    for curve in CurveKind::ALL {
        let route = geom_brep::curve_face::route(curve, SurfaceKind::Spheroid);
        assert_eq!(
            route.implemented,
            matches!(
                curve,
                CurveKind::Line | CurveKind::Circle | CurveKind::Ellipse
            ),
            "{curve:?}: {route:?}"
        );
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

/// The parallel of `s` at the latitude `v`, on its own carrier.
fn parallel(s: &Surface<f64>, v: f64) -> Curve3<f64> {
    let (east, west) = (s.eval(0.0, v), s.eval(core::f64::consts::PI, v));
    Curve3::circle(
        Point3::new(0.0, 0.0, east.z),
        Vec3::unit_z(),
        geom_core::Size::fixture((east - west).norm() / 2.0),
        Vec3::unit_x(),
    )
}

/// **A parallel's image is derived and certified on its own spheroid**,
/// flat and long, **and a sphere's parallel is off it**, as a line is.
///
/// Mutant: the row's residual read as a sphere's of the equatorial radius,
/// which refuses the spheroid's parallels and takes the sphere's.
#[test]
fn a_parallels_image_is_certified_on_its_own_spheroid() {
    for s in spheroids() {
        for v in [0.0, 0.7, -1.2] {
            let own = parallel(&s, v);
            let image = chart_pcurve(&own, &s, band()).expect("a parallel is imaged");
            PcurveCache::certify(image.clone(), 0.0, 1.0, &own, &s, band())
                .unwrap_or_else(|e| panic!("{v}: {e:?}"));
            if v == 0.0 {
                continue;
            }
            let off = PcurveCache::certify(image, 0.0, 1.0, &parallel(&sphere(), v), &s, band());
            let past = match &off {
                Err(PcurveCertifyError::Incidence(refused)) => refused.why().unwrap_or("no reason"),
                other => panic!("{v}: {other:?}"),
            };
            assert!(past.contains("not on the spheroid"), "{v}: {past}");
        }
        // Tangent at the equator.
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(EQUATORIAL, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let refused = |s: &Surface<f64>| {
            let refused = chart_pcurve(&line, s, band()).expect_err("no line is on it");
            core::mem::discriminant(&refused)
        };
        assert_eq!(refused(&s), refused(&sphere()));
    }
}

/// **An edge's certificate bounds its carrier's distance from a spheroid**:
/// a parallel is on its own, and the sphere's parallel at a latitude is
/// measured off it.
#[test]
fn an_edges_certificate_reads_its_distance_from_a_spheroid() {
    for s in spheroids() {
        for v in [0.0, 0.7, -1.2] {
            let own = parallel(&s, v);
            let level = |c: &Curve3<f64>| Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, c.eval(0.0).z),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
            };
            let read = |c: &Curve3<f64>| {
                geom_brep::analytic_edge_limbs(c, (0.0, 1.0), &s, &level(c), band()).map(|_| ())
            };
            assert_eq!(read(&own), Ok(()), "{v}");
            if v != 0.0 {
                let off = read(&parallel(&sphere(), v));
                assert!(
                    matches!(
                        off,
                        Err(AnalyticRung3Refusal::Limb {
                            operand: SurfaceKind::Spheroid,
                            ..
                        })
                    ),
                    "{v}: {off:?}"
                );
            }
        }
    }
}
