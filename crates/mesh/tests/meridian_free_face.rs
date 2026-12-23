//! **A curved face whose single loop carries no meridian refuses
//! typed** at the lift's door (`TessellateError::DomainUnread` with
//! `OuterOpen`: the loop winds the chart once round the pole or the
//! axis, so it has no reading in one sheet), before anything is emitted,
//! and the seamed statement of the same solid meshes watertight.
//!
//! The bodies come through the Euler doors
//! (`witness_bodies::one_circle_cut`); a STEP file stating the same
//! state imports with the pole made a vertex in the seamed form
//! (`step-import/tests/chart_singularity_vertex.rs`), so the import
//! door no longer reaches it. What this file pins
//! about the kernel's own verbs is the control row and no more: the
//! revolved dome and one plane-cut ball are stated on meridians through
//! a pole vertex.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use sweep::ExtrudeSide;

use common::witness_bodies::one_circle_cut;
use common::*;
use core::f64::consts::PI;
use geom::{Curve3, Surface};
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, test_support::bulge_loop};
use sweep::{Extrusion, Revolution, extrude, revolve};
use topo::AtRestBody;

fn z_axis() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}
fn x_axis() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}

/// The sphere of radius `r` about +Z at the origin.
fn sphere(r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z_axis(), x_axis()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The plane `z = z0`, outward normal up or down.
fn plane(z0: f64, up: bool) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, z0),
            if up { z_axis() } else { -z_axis() },
            x_axis(),
        ),
    }
}

/// The rim about +Z at height `z`, radius `r`.
fn rim(z: f64, r: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        z_axis(),
        geom_core::Size::fixture(r),
        x_axis(),
    )
}

/// The unit sphere's rim at height `z`.
fn unit_rim(z: f64) -> Curve3<f64> {
    rim(z, (1.0 - z * z).sqrt())
}

/// The hemisphere as revolve states it: a quarter disc about +Y.
fn dome() -> topo::AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), (PI / 8.0).tan()),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The block `|x|, |z| ≤ 2`, `−2 ≤ y ≤ y0`.
fn slab_below_y(y0: f64) -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(-2.0, -2.0),
        Point2::new(2.0, -2.0),
        Point2::new(2.0, y0),
        Point2::new(-2.0, y0),
    ]);
    let block = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: 4.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    let block = topo::transform_rigid(
        &block,
        &geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, -2.0)).unwrap(),
    )
    .unwrap();
    topo::test_support::finished("the slab", block, Tol::witness())
}

/// **The positive control: the SEAMED statements of the same two solids
/// mesh watertight.** The revolved dome is the cap above the equator,
/// and `ball ∩ slab(y ≤ ½)` is the ball below `½`; each measures the
/// volume its rim-only twin measures, so the pair is one solid stated
/// two ways and the refusal separates the statements, not the solids.
#[test]
fn the_seamed_twins_of_the_refused_caps_mesh_watertight() {
    let tol = Tol::witness();
    let ball = topo::test_support::finished("the ball", ball(), tol);
    let cut = topo::boolean_op_with(
        topo::BooleanOp::Intersect,
        &ball,
        &slab_below_y(0.5),
        topo::SweepStrategy::Realized,
        tol,
    )
    .unwrap();
    let cut: &topo::AtRestBody<f64> = &cut.body().expect("the ball meets the slab").body;
    for (name, seamed, rim_only, exact) in [
        (
            "dome",
            &dome(),
            one_circle_cut(&unit_rim(0.0), sphere(1.0), Some(plane(0.0, false))),
            (2.0 * PI / 3.0, 3.0 * PI),
        ),
        (
            "ball below 1/2",
            cut,
            one_circle_cut(&unit_rim(0.5), plane(0.5, true), Some(sphere(1.0))),
            (1.125 * PI, 3.75 * PI),
        ),
    ] {
        // Raw door: the measured body is construction state whose joinable vertices tier 3 refuses (JoinableVertexAtRest).
        let (a, b) = (
            topo::test_support::pinned_volume(
                "the measured body",
                &topo::test_support::finished("the measured body", (seamed).clone(), tol),
                tol,
            )
            .volume,
            topo::test_support::measure_unvalidated(
                &rim_only,
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .volume,
        );
        assert!(
            (a - b).abs() <= 1e-12 * exact.0 && (a - exact.0).abs() <= 1e-12 * exact.0,
            "{name}: one solid, two statements — seamed {a}, rim-only {b}, exact {}",
            exact.0
        );
        let mesh = check_mesh_acceptance(seamed, 0.05, Some(exact));
        assert!(
            mesh.patches.iter().all(|p| !p.triangles.is_empty()),
            "{name}: every face of the seamed statement is emitted"
        );
    }
}
