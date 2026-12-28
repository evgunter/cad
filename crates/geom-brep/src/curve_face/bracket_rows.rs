//! **A conic's bisected root is a bracket the store reads again**
//! (`crate::conic_distance::walk`, `certify::admit_stored`). The walk
//! bisects a root on the surface's residual at the conic's point
//! (`crate::implicit_residual`), not on the distance it steps, because
//! the store reads the bracket's two ends again with that residual and
//! refuses one that does not show the sign change as a kernel fault. The
//! two share their zero set, but at two adjacent scalars a steep crossing
//! can read one sign under one and the other under the other. Each row
//! reads every bisected meeting's two ends with `implicit_residual` and
//! asserts they show the change (opposite signs, or one end on it).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

use super::cross::Place;
use super::{Held, cross};
use crate::curve_pair::Span;

/// The circles and ellipses of the conic walk's batteries against tori,
/// spheres and walls: each crossing the surface steeply or shallowly, at
/// three bands.
fn poses() -> Vec<(String, Curve3<f64>, Surface<f64>)> {
    let frame = |o: Point3<f64>| geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x());
    let circle = |c: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>, r: f64| {
        let n = n.normalize();
        let u = (u - n * u.dot(n)).normalize();
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(c, n, u),
            geom_core::Size::fixture(r),
        ))
    };
    let mut out = Vec::new();
    for (big, r) in [(1.0, 0.25), (1.0, 0.9), (100.0, 0.01), (10.0, 9.9999)] {
        let torus = Surface::Torus {
            frame: frame(Point3::origin()),
            ring: geom::RingTorus::fixture(big, r, Tol::witness()),
        };
        for (k, tilt) in [0.0, 0.2, 0.7, 1.3].into_iter().enumerate() {
            for s in [-0.3, -1e-3, 1e-3] {
                out.push((
                    format!("R {big} / r {r}, winding {k}, s {s:e}"),
                    circle(
                        Point3::new(big, 0.0, 0.0),
                        Vec3::new(tilt, 1.0, 0.1),
                        Vec3::new(1.0, 0.2, 0.3),
                        r * (1.0 + s),
                    ),
                    torus.clone(),
                ));
                out.push((
                    format!("R {big} / r {r}, across {k}, s {s:e}"),
                    circle(
                        Point3::new(0.3 * big, 0.1 * r, 0.2 * r),
                        Vec3::new(0.1, tilt, 1.0),
                        Vec3::new(0.3, 1.0, 0.0),
                        big * (1.0 + s),
                    ),
                    torus.clone(),
                ));
            }
        }
    }
    for r in [0.5, 30.0] {
        let sphere = Surface::Sphere {
            frame: frame(Point3::new(0.1, -0.2, 0.3)),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        let wall = Surface::Cylinder {
            frame: frame(Point3::new(0.1, -0.2, 0.3)),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        for (k, tilt) in [0.05, 0.4, 1.1].into_iter().enumerate() {
            let c = circle(
                Point3::new(0.1 + 0.4 * r, -0.2, 0.3 + 0.2 * r),
                Vec3::new(tilt, 0.3, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                0.9 * r,
            );
            out.push((format!("sphere {r}, {k}"), c.clone(), sphere.clone()));
            out.push((format!("wall {r}, {k}"), c, wall.clone()));
        }
    }
    out
}

/// Every bisected meeting of `carrier` against `surface` on the turn and
/// on two arcs, at `band`, whose two ends the residual reads one side.
fn unheld(carrier: &Curve3<f64>, surface: &Surface<f64>, band: Band) -> Vec<String> {
    let mut bad = Vec::new();
    for span in [(-PI, PI), (0.3, 0.3 + 2.5), (2.0, 2.0 + TAU - 0.4)] {
        let meetings = match cross(&Span::new(carrier, span), surface, band) {
            Ok(got) => got.meetings,
            Err(refused) => refused.found,
        };
        for m in meetings {
            let Place::Proposed(p) = m.place else {
                continue;
            };
            let Held::Bisected(bracket) = p.held() else {
                continue;
            };
            let (lo, hi) = bracket.ends();
            let read = |t: f64| crate::implicit_residual(surface, carrier.eval(t));
            let (a, b) = (read(lo), read(hi));
            if a * b > 0.0 {
                bad.push(format!("{span:?}: [{lo:e}, {hi:e}] reads {a:e} and {b:e}"));
            }
        }
    }
    bad
}

/// **Every bisected root's bracket shows the residual's sign change**
/// (module docs), at ε 1e-6, 1e-9 and 1e-12.
#[test]
fn a_bisected_roots_bracket_shows_the_residuals_sign_change() {
    let mut bad = Vec::new();
    for (label, carrier, surface) in poses() {
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for why in unheld(&carrier, &surface, band) {
                bad.push(format!("{label}, ε {eps:e}: {why}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} brackets the store would refuse:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
