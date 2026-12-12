//! **Swept faces split and placed, on the chart lane** (issue #653): an
//! iso side carried by several edges, under an oblique placement, meshes
//! watertight and encloses its own volume, for every chart class the
//! revolve builds; and a pole-to-pole band wider than a half turn meshes
//! its own volume, split or placed. The chart lane reads each side from
//! its stored lift, so a side carried by several edges is the same chart
//! line on each of them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{axis_y, ball, cone, donut, rounded_prism, validated, washer};
use geom_core::{Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude, revolve};

/// The die pip fixture's name.
const DIE_PIP: &str = "die pip (boolean cut)";

fn fixtures() -> Vec<(&'static str, topo::AtRestBody<f64>)> {
    let pi = core::f64::consts::PI;
    vec![
        ("ball", ball()),
        ("sphere band (pi/2)", sphere_band(pi / 2.0)),
        (
            "sphere band (2pi - 0.08)",
            sphere_band(core::f64::consts::TAU - 0.08),
        ),
        ("cone", cone()),
        ("mirror nappe (pi + 0.05)", mirror_nappe(pi + 0.05)),
        ("washer", washer()),
        ("donut", donut()),
        ("wedge(pi/2)", wedge(pi / 2.0)),
        ("wedge(pi)", wedge(pi)),
        ("wedge(2pi - 0.05)", wedge(core::f64::consts::TAU - 0.05)),
        ("axis wedge(pi/2)", axis_wedge(pi / 2.0)),
        ("axis wedge(pi + 0.5)", axis_wedge(pi + 0.5)),
        ("rounded prism", rounded_prism()),
        (DIE_PIP, die_pip()),
    ]
}

/// **No fixture refuses**, unsplit and unplaced, at a coarse and a fine δ,
/// and each meshes watertight.
#[test]
fn no_fixture_refuses_through_the_public_entry_point() {
    for (name, body) in fixtures() {
        for delta in [0.25, 0.04] {
            let mesh = mesh::tessellate(&body, delta, Tol::witness())
                .unwrap_or_else(|e| panic!("{name} at delta={delta} refused: {e:?}"));
            mesh::validate::check_mesh(&mesh)
                .unwrap_or_else(|e| panic!("{name} at delta={delta} meshed dirty: {e:?}"));
        }
    }
}

/// A partial-revolve sphere band — the pole-to-pole wedge whose
/// walk is hardest (`revolves.rs`'s `survives_sphere_wedges_...`
/// shape), absent from the sweep until the review asked for it.
fn sphere_band(theta: f64) -> topo::AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -1.0), 1.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

fn wedge(theta: f64) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// Axis-touching partial wedge (`tests/common::axis_wedge`): the
/// axis edge is an ordinary boundary edge shared by the two caps,
/// which is one of the two shapes an earlier review lane built
/// *because the walk is hardest there*.
fn axis_wedge(theta: f64) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The mirror-nappe diamond (`review_m2_pr6_walk_shapes.rs`'s
/// `diamond_profile`): a downward-opening cone under a partial
/// revolve, so the nappe walls carry junction u/v assignments —
/// the other hardest-walk shape.
fn mirror_nappe(theta: f64) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 2.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The die pip (`sweep`'s `m5_s13_pips` shape): a 4 × 4 × 1 slab
/// with a radius-0.5 ball subtracted 0.2 above its top face. The
/// cavity's sphere face is the only curved face in this crate's
/// reach that a BOOLEAN produced rather than a sweep.
fn die_pip() -> topo::AtRestBody<f64> {
    let lp = <ProfileLoop<f64> as RawLoop<f64>>::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(4.0, 0.0),
        Point2::new(4.0, 4.0),
        Point2::new(0.0, 4.0),
    ]);
    let slab = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    let half = bulge_loop(vec![
        (Point2::new(0.0, -0.5), 1.0),
        (Point2::new(0.0, 0.5), 0.0),
    ]);
    let ball = revolve(
        &validated(vec![half]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    let ball = topo::transform_rigid(
        &ball,
        &geom_core::RigidMotion::translation(Vec3::new(2.0, 2.0, 1.2)).unwrap(),
    )
    .unwrap();
    let slab = topo::test_support::finished("the die slab", slab, Tol::witness());
    let ball = topo::test_support::finished("the die ball", ball, Tol::witness());
    let cut = topo::boolean::subtract(&slab, &ball, Tol::witness()).expect("the die pip cuts");
    topo::test_support::finished(
        "the body",
        (*cut.body().expect("a pip is a dent, not a void").body).clone(),
        geom_core::Tol::witness(),
    )
}
