//! **A ball cut flat beside a pole is a body, wherever its rim stands
//! within ε of the ball.** The rim's image on the ball is a parallel,
//! read at the rim's own point; read off the rim's height alone it stood
//! `R/ρ` times the rim's distance off the ball away from the rim, and the
//! mint refused a body within tolerance.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};

use geom::{Curve3, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::{Band, Point3, Tol, Vec3};

use crate::body::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};

/// The surface of equatorial radius 1 and polar radius `polar`, its
/// chart's axis `axis` (`±z`) and its centre `over` below the origin, cut
/// flat by the plane where the same surface about the origin is `rho` from
/// its axis: the flat's rim is one whole circle and stands `over` off the
/// surface along the axis. The round face's seam runs from the rim down
/// a meridian to the far pole, which is its tip.
fn cut_flat(polar: f64, rho: f64, axis: Vec3<f64>, over: f64, tol: Tol) -> Body<f64> {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let centre = Point3::origin() - z * over;
    let frame = geom::Frame::new(centre, axis, x);
    let surface = if polar.to_bits() == 1.0_f64.to_bits() {
        Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(1.0, tol),
        }
    } else {
        Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(1.0, polar, tol),
        }
    };
    let sine = ((1.0 - rho) * (1.0 + rho)).sqrt();
    let top = Point3::origin() + z * (polar * sine);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(top + x * rho, FaceSense::ALONG).unwrap();
    let ball = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface,
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    // About `ŷ` the meridian's parameter is the latitude's negative.
    let meridian = if polar.to_bits() == 1.0_f64.to_bits() {
        Curve3::circle(centre, y, geom_core::Size::fixture(1.0), x)
    } else {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(centre, y, x),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(polar),
        ))
    };
    let span = (-f64::atan2(sine, rho), FRAC_PI_2);
    let slit = EdgeCurveSpec {
        description: EdgeDescriptionSpec::wrap(ball),
        carrier: geom_brep::StatedCurve::new(meridian),
        param_start: span.0,
        param_end: span.1,
    };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let slit = body.mev(lone, centre - z * polar, slit, tol).unwrap();
    // About `−ẑ`, so the round face's loop has the far pole on its left.
    let circle = Curve3::circle(top, -z, geom_core::Size::fixture(rho), x);
    let flat = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(top, z, x),
    });
    let rim = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(ball, flat),
            selector: CurveSelector::Witness(circle.mid_point(0.0, TAU)),
        },
        carrier: geom_brep::StatedCurve::new(circle),
        param_start: 0.0,
        param_end: TAU,
    };
    let site = MefSite::Chords {
        he1: slit.he_plus,
        he2: slit.he_plus,
    };
    let face = FaceSurface::Shared {
        key: flat,
        sense: FaceSense::ALONG,
    };
    body.mef(site, rim, face, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol)
        .unwrap_or_else(|e| panic!("polar {polar}, {axis:?}, off by {over:e}: {e:?}"));
    body
}

/// The ball of a metre, and spheroids flat and tall, cut flat where they
/// are 10 cm from the axis, the flat's rim on the surface and half an ε
/// off it along the axis either way (less by the radii's ratio on the flat
/// one), with the chart's axis out of the
/// flat (the rim beside its north pole) and into the body (the south):
/// each body's images are minted, and it is valid at rest. *Breaks if* a
/// parallel's latitude is read off its height.
#[test]
fn a_ball_cut_flat_beside_a_pole_is_valid_with_its_rim_within_the_band() {
    let tol = Tol::witness();
    let half = 0.5 * Band::linear(tol).unwrap().zero();
    for polar in [1.0_f64, 0.4, 2.0] {
        for axis in [Vec3::unit_z(), -Vec3::unit_z()] {
            // A flat spheroid's incidence is read up to its radii's ratio
            // over the distance, which the offset leaves room for.
            let half = half * polar.min(1.0);
            for over in [0.0, half, -half] {
                let body = cut_flat(polar, 0.1, axis, over, tol);
                crate::validate::validate_geometric(&body, tol)
                    .unwrap_or_else(|e| panic!("polar {polar}, {axis:?}, off by {over:e}: {e:?}"));
            }
        }
    }
}
