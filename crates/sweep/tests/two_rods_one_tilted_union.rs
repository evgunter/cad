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

use geom_core::{Point3, Predicate, Vec3};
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

/// What a pose answers at one of the suite's ε rows: a body, or the
/// typed refusal, by the predicate that escalated or the refusal's name.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
    Builds,
    Escalates(Predicate),
    Refuses(&'static str),
}

/// **What each pose answers at each ε the suite runs at**, the same in
/// both orders. At `1e-6` the hair `1e-8` is a hundredth of the zero
/// band and the union builds; `1e-6` turns the axes by one zero band and
/// the cylinders' parallelism escalates. At `1e-9`, turned `1e-8` about x
/// (ten zero bands, the escalate edge), the face-pair door reads the
/// walls' tilt in band and the curve meeting the face grazes its belly in
/// band; about y the pierce is a kind the curved lane does not read. At
/// the least ε the bisector's side (about x; at `1e-6` the near-tangent
/// walls see no crossing, and how many sections they have is not certified)
/// and the material's entry (about y; at `1e-6`, the bend of the edge that
/// reads it) escalate. `None` at any
/// other ε: there the row asks only for a body
/// at the closed form or a typed refusal.
fn pinned_at_eps(theta: f64, about: About) -> Option<Want> {
    let eps = geom_core::Band::linear(tol())
        .expect("the witness band")
        .zero();
    let bisector = Want::Escalates(topo::ReclassifyRead::BisectorSide.erased());
    let entry = Want::Escalates(geom_brep::EntersRead::Enters.erased());
    Some(match (eps, theta, about) {
        (1e-6, 1e-8, _) => Want::Builds,
        (1e-6, 1e-6, _) => Want::Escalates(geom_brep::CcDecision::Parallel.erased()),
        (1e-9, 1e-8, About::X) => Want::Escalates(geom_brep::EdgeFacePose::BellyGraze.erased()),
        (1e-9, 1e-8, About::Y) => Want::Refuses("CurvedPierceUnsupported"),
        (1e-9, 1e-6, About::X) => bisector,
        (1e-9, 1e-6, About::Y) => entry,
        // The least ε the rows run at (`.config/least-eps`).
        (eps, 1e-8, About::X) if eps < 1e-11 => bisector,
        (eps, 1e-6, About::X) if eps < 1e-11 => Want::Refuses("FallbackExtentUnsupported"),
        (eps, 1e-8, About::Y) if eps < 1e-11 => entry,
        (eps, 1e-6, About::Y) if eps < 1e-11 => {
            Want::Escalates(geom_brep::ConicBendRead::Bend.erased())
        }
        _ => return None,
    })
}

/// The union in both orders: a body is a legal operand at the closed
/// form's volume; anything else is a typed refusal, which a `Result` is by
/// construction, so what the row catches is a panic or a wrong body; and
/// at the suite's ε rows each order answers as [`pinned_at_eps`] pins it.
fn unions_or_refuses(theta: f64, about: About) {
    let (a, b) = (rod(SketchPlane::xy(), (0.0, 0.0)), turned_rod(theta, about));
    let pinned = pinned_at_eps(theta, about);
    let mut fails = Vec::new();
    for (order, (p, q)) in [("rod, turned", (&a, &b)), ("turned, rod", (&b, &a))] {
        let what = format!("θ={theta:e} about {about:?}, {order}");
        let got = match topo::union(p, q, tol()) {
            Ok(BooleanResult::Body(r)) => {
                assert_legal_operand(&what, &r.body, tol());
                let (got, want) = (volume(&what, &r.body), want(theta, about));
                if !close(got, want) {
                    fails.push(format!("{what}: volume {got}, want {want}"));
                }
                eprintln!("{what}: builds, volume {got}");
                Some(Want::Builds)
            }
            Ok(BooleanResult::Empty) => {
                fails.push(format!("{what}: empty"));
                None
            }
            Err(e) => {
                eprintln!("{what}: refuses {e:?}");
                Some(match &e {
                    topo::BooleanError::Escalated(diag) => Want::Escalates(diag.predicate),
                    topo::BooleanError::CurvedPierceUnsupported { .. } => {
                        Want::Refuses("CurvedPierceUnsupported")
                    }
                    topo::BooleanError::FallbackExtentUnsupported { .. } => {
                        Want::Refuses("FallbackExtentUnsupported")
                    }
                    _ => Want::Refuses("another refusal"),
                })
            }
        };
        if let Some(pin) = pinned
            && got != Some(pin)
        {
            fails.push(format!("{what}: {got:?}, pinned {pin:?}"));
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
