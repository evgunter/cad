//! **A seamless band's outer loop does not close in its chart, and the
//! mesh refuses it typed.** A cylinder and a cone frustum, each one face
//! between two whole-turn rims with no seam, built through the Euler
//! doors and finished (`topo::finish` finds nothing). The outer loop
//! winds the axis once and the ring the other way, so no whole-period
//! move puts the ring inside a polygon of the outer loop. The face holds
//! a ring, so the chart lane takes it and reads its domain through
//! `Body::face_lift`, which refuses: `DomainUnread { OuterOpen }`. The
//! frustum's ring holds the cone's apex in its hole, and its loops wind
//! about the apex, so the door refuses before any polygon is drawn.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_4, PI, TAU};

use geom::{Curve3, Surface, SurfaceKind};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Vec3};
use topo::Body;
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};

use crate::reach_probes::{kind_of, tol};

#[test]
fn a_finished_seamless_band_refuses_outer_open() {
    for (name, body, chart) in [
        ("the seamless pipe", seamless_pipe(), SurfaceKind::Cylinder),
        (
            "the seamless frustum",
            seamless_frustum(),
            SurfaceKind::Cone,
        ),
    ] {
        let body = topo::test_support::finished(name, body, tol());
        for delta in [1e-2, 1e-3] {
            match mesh::tessellate(&body, delta, tol()) {
                Err(mesh::TessellateError::DomainUnread { face, cause }) => {
                    assert_eq!(
                        (cause.name(), kind_of(&body, face)),
                        ("outer_open", chart),
                        "{name}, δ {delta}"
                    );
                }
                other => panic!("{name}, δ {delta}: wanted DomainUnread, got {other:?}"),
            }
        }
    }
}

fn z_axis() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}

fn x_axis() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}

/// The rim about `+z` at height `z`, radius `r`.
fn rim(z: f64, r: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        z_axis(),
        geom_core::Size::fixture(r),
        x_axis(),
    )
}

/// A whole-turn rim on the wall `surface`, described by its chart until
/// the cap it bounds exists.
fn whole_turn(surface: topo::SurfaceKey, carrier: Curve3<f64>) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart {
            surface,
            image: None,
            wrap: false,
            declared: None,
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: 0.0,
        param_end: TAU,
    }
}

/// **A seamless band**: one face of `surface` between the whole-turn
/// rims `bottom` and `top`, capped by the planes `caps`, with no seam,
/// so each of its two loops winds the axis once. Through the Euler doors,
/// by the operator sequence of `topo`'s
/// `a_seamless_pipe_cut_by_an_oblique_plane_measures`: `strut` is the
/// scaffolding edge between the rims' start points (a chord line where
/// `None`), killed by `kemr`.
fn seamless_band(
    surface: Surface<f64>,
    bottom: Curve3<f64>,
    top: Curve3<f64>,
    caps: [Surface<f64>; 2],
    strut: Option<EdgeCurveSpec<f64>>,
) -> Body<f64> {
    let tol = tol();
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(bottom.eval(0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let face = FaceSurface::New {
        surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    let wall = body.set_face_surface(seed.face, face).unwrap();
    let lone = MefSite::Lone {
        r#loop: seed.r#loop,
    };
    let cap_b = body
        .mef(
            lone,
            whole_turn(wall, bottom.clone()),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let site = MevSite::Fan {
        he1: cap_b.he_plus,
        he2: cap_b.he_plus,
    };
    let strut = match strut {
        None => body.mev_line(site, top.eval(0.0), tol).unwrap(),
        Some(spec) => body.mev(site, top.eval(0.0), spec, tol).unwrap(),
    };
    let chords = MefSite::Chords {
        he1: strut.he_minus,
        he2: strut.he_minus,
    };
    let cap_t = body
        .mef(
            chords,
            whole_turn(wall, top.clone()),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let [plane_b, plane_t] = caps;
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane_b, cap_b.face, geom_brep::FaceSense::ALONG),
            Rechart::new(plane_t, cap_t.face, geom_brep::FaceSense::ALONG),
        ],
        &[],
        tol,
    )
    .unwrap();
    for (cap, carrier) in [(&cap_b, bottom), (&cap_t, top)] {
        let plane = body.get_face(cap.face).unwrap().surface;
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(wall, plane),
                selector: geom_brep::CurveSelector::Witness(carrier.eval(PI)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: TAU,
        };
        body.set_edge_curve(cap.edge, spec, tol).unwrap();
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// The plane `z = z0` whose normal is `±z`.
fn level(z0: f64, up: bool) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, z0),
            if up { z_axis() } else { -z_axis() },
            x_axis(),
        ),
    }
}

/// The rim about `−z` at height `z`, radius `r`: a band's top rim.
fn rim_down(z: f64, r: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        -z_axis(),
        geom_core::Size::fixture(r),
        x_axis(),
    )
}

/// The seamless pipe of `topo`'s `a_seamless_pipe_cut_by_an_oblique_plane_measures`: radius 1, floor at `z = 0`, the
/// roof 2 above it on the axis and tilted 0.4 about `y`, an ellipse.
fn seamless_pipe() -> Body<f64> {
    let (r, h, theta) = (1.0, 2.0, 0.4f64);
    let (s, c) = theta.sin_cos();
    let n = Vec3::new(s, 0.0, c);
    let major = Vec3::new(c, 0.0, -s);
    let roof = Point3::new(0.0, 0.0, h);
    let ellipse = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(roof, -n, major),
        geom_core::Size::fixture(r / c),
        geom_core::Size::fixture(r),
    ));
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), z_axis(), x_axis()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let tilted = Surface::Plane {
        frame: geom::Frame::new(roof, n, major),
    };
    seamless_band(
        cylinder,
        rim(0.0, r),
        ellipse,
        [level(0.0, false), tilted],
        None,
    )
}

/// A seamless frustum: the cone of half-angle `π/4` between `z = 1` and
/// `z = 2`.
fn seamless_frustum() -> Body<f64> {
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), z_axis(), x_axis()),
        geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
    ));
    let caps = [level(1.0, false), level(2.0, true)];
    seamless_band(cone, rim(1.0, 1.0), rim_down(2.0, 2.0), caps, None)
}
