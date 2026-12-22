//! **Two unit rods, the second turned a hair**
//! (`work/sect/two-rods-one-tilted-1e-8-trips-the-bisector-nodes-debug-assert-in-the-union.md`):
//! rods about `(0, 0)` and `(2, 0)`, each extruded 1 along z, touching
//! along `x = 1`; the second turned by `θ` about the y or the x axis
//! through `(1, 0, 0.5)`. Turned about y, the axes meet at a hair's
//! angle `2/θ` below the rods, and the walls are the bisector pose, its
//! nodes standing there, outside the region. The union, in either order,
//! builds the closed form or refuses typed, at every ε.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use crate::line_contact_support::{circle, close, report, tol, volume};

use geom_core::{Point3, Vec3};
use profile::SketchPlane;
use sweep::test_support::{assert_legal_operand, extruded, finished, sketch_from_axes};
use topo::{AtRestBody, BooleanResult};

#[derive(Clone, Copy, Debug)]
enum About {
    Y,
    X,
}

/// A unit rod about `c` on `plane`, extruded 1 along its normal.
fn rod(plane: SketchPlane<f64>, c: (f64, f64)) -> AtRestBody<f64> {
    finished(
        "a rod",
        extruded(plane, vec![circle(c, 1.0, 0.3)], 1.0, tol()),
        tol(),
    )
}

/// The rod about `(2, 0)`, turned by `theta` about the line through
/// `(1, 0, 0.5)` along `about`: its sketch plane is the world xy plane
/// turned so.
fn turned_rod(theta: f64, about: About) -> AtRestBody<f64> {
    let plane = match about {
        About::Y => sketch_from_axes(
            Point3::new(-0.5 * theta, 0.0, theta),
            Vec3::new(1.0, 0.0, -theta),
            Vec3::new(0.0, 1.0, 0.0),
            tol(),
        ),
        About::X => sketch_from_axes(
            Point3::new(0.0, 0.5 * theta, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, theta),
            tol(),
        ),
    };
    rod(plane, (2.0, 0.0))
}

/// **The union's volume in closed form**: two unit rods, `2π`, less their
/// overlap. Turned about x the axes are skew, `2` apart at the touch and
/// further elsewhere, and nothing overlaps. Turned about y they stand
/// `2 − θ(½ − z)` apart below the touch; a lens of depth `δ` has area
/// `(4/3)·δ^{3/2}` to leading order, so the overlap is
/// `(8/15)·(½)^{5/2}·θ^{3/2}`.
fn want(theta: f64, about: About) -> f64 {
    match about {
        About::X => 2.0 * PI,
        About::Y => 2.0 * PI - 8.0 / 15.0 * 0.5_f64.powf(2.5) * theta.powf(1.5),
    }
}

/// The union in both orders: a body is a legal operand at the closed
/// form's volume; anything else is a typed refusal, which a `Result` is by
/// construction, so what the row catches is a panic or a wrong body.
fn unions_or_refuses(theta: f64, about: About) {
    let (a, b) = (rod(SketchPlane::xy(), (0.0, 0.0)), turned_rod(theta, about));
    let mut fails = Vec::new();
    for (order, (p, q)) in [("rod, turned", (&a, &b)), ("turned, rod", (&b, &a))] {
        let what = format!("θ={theta:e} about {about:?}, {order}");
        match topo::union(p, q, tol()) {
            Ok(BooleanResult::Body(r)) => {
                assert_legal_operand(&what, &r.body, tol());
                let (got, want) = (volume(&what, &r.body), want(theta, about));
                if !close(got, want) {
                    fails.push(format!("{what}: volume {got}, want {want}"));
                }
                eprintln!("{what}: builds, volume {got}");
            }
            Ok(BooleanResult::Empty) => fails.push(format!("{what}: empty")),
            Err(e) => eprintln!("{what}: refuses {e:?}"),
        }
    }
    report(&format!("θ={theta:e} about {about:?}"), &fails);
    assert!(fails.is_empty());
}

/// Turned 1e-8 about y: the bisector pose, its nodes `2e8` below the rods,
/// where their coordinates round by more than the default ε's band.
#[test]
fn a_rod_turned_1e_8_about_y_unions_or_refuses_typed() {
    unions_or_refuses(1e-8, About::Y);
}

/// Turned 1e-6 about y: the bisector pose, its nodes `2e6` below the rods,
/// past the 1e-12 row's band.
#[test]
fn a_rod_turned_1e_6_about_y_unions_or_refuses_typed() {
    unions_or_refuses(1e-6, About::Y);
}

/// Turned 1e-8 about x: skew axes, touching at one point.
#[test]
fn a_rod_turned_1e_8_about_x_unions_or_refuses_typed() {
    unions_or_refuses(1e-8, About::X);
}

/// Turned 1e-6 about x.
#[test]
fn a_rod_turned_1e_6_about_x_unions_or_refuses_typed() {
    unions_or_refuses(1e-6, About::X);
}
