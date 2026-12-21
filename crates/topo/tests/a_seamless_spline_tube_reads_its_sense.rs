//! Scratch probe (premise check).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite, Rechart};
use topo::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The wall: a rounded square of half-side 1 swept from `z = 0` to
/// `z = h`, `u` round the tube counterclockwise about `+z` over `[0, 1]`
/// and `v` up it over `[0, 1]`.
fn wall(h: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ring = [(1.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [0.0, h].map(|z| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap()
}

fn rim(key: topo::SurfaceKey, net: &NurbsSurface<f64>, top: bool) -> EdgeCurveSpec<f64> {
    let row = geom_brep::boundary_iso_v(net, top).unwrap();
    let v = if top { 1.0 } else { 0.0 };
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_row(v, (0.0, 1.0), (0.0, 1.0))),
        carrier: Curve3::Nurbs(Arc::new(row)),
        param_start: 0.0,
        param_end: 1.0,
    }
}

fn tube(h: f64) -> (Body<f64>, FaceKey) {
    let net = wall(h);
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net.clone())),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let cap_b = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim(key, &net, false),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: cap_b.he_plus,
                he2: cap_b.he_plus,
            },
            Point3::new(1.0, 0.0, h),
            tol(),
        )
        .unwrap();
    let cap_t = body
        .mef(
            MefSite::Chords {
                he1: strut.he_minus,
                he2: strut.he_minus,
            },
            rim(key, &net, true),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let plane = |z: f64, n: f64| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::new(0.0, 0.0, n), Vec3::unit_x()),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -1.0), cap_b.face, geom_brep::FaceSense::ALONG),
            Rechart::new(plane(h, 1.0), cap_t.face, geom_brep::FaceSense::ALONG),
        ],
        &[],
        tol(),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, seed.face)
}

#[test]
fn probe() {
    let (body, w) = tube(2.0);
    eprintln!("wall face {w:?}");
    eprintln!("closed: {:?}", topo::validate::validate_closed(&body, tol()));
    eprintln!("side: {:?}", topo::test_support::spline_chart_side(&body, w, tol()));
    eprintln!("mass: {:?}", topo::mass_properties(&body, tol()).map(|m| m.volume));
    let flipped = body.flipped_face_sense_for_tests(w, tol()).unwrap();
    eprintln!("flipped closed: {:?}", topo::validate::validate_closed(&flipped, tol()));
    eprintln!("flipped side: {:?}", topo::test_support::spline_chart_side(&flipped, w, tol()));
}
