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
use core::f64::consts::{FRAC_PI_4, PI};
use geom::SurfaceKind;
use geom::{Curve3, Surface};
use geom_brep::chart_singularity::Singularity;
use geom_core::{Point2, Point3, Tol, Vec3};
use mesh::TessellateError;
use profile::{ProfileLoop, RawLoop, test_support::bulge_loop};
use sweep::{Extrusion, Revolution, extrude, revolve};
use topo::{AtRestBody, FaceKey};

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

/// The first face, in arena order, on a surface of `kind` — the face
/// `tessellate`'s fold answers for when several refuse.
fn first_face_on(body: &topo::AtRestBody<f64>, kind: SurfaceKind) -> FaceKey {
    body.faces()
        .find(|(fk, _)| body.face_surface(*fk).unwrap().kind() == kind)
        .map(|(fk, _)| fk)
        .expect("the body carries a face of that kind")
}

/// `tessellate` refuses `body` at the lift's door, naming the first face
/// on a `kind` surface: its loop winds the chart once round the pole or
/// the axis (`DomainUnread { OuterOpen }`).
fn assert_refuses_meridian_free(
    name: &str,
    body: &topo::AtRestBody<f64>,
    kind: SurfaceKind,
    delta: f64,
) {
    let got = mesh::tessellate(body, delta, Tol::witness()).map(|_| ());
    assert!(
        matches!(&got, Err(TessellateError::DomainUnread { face, cause })
            if *face == first_face_on(body, kind)
                && matches!(**cause, topo::pcurves::RingPlacementError::OuterOpen { .. })),
        "{name}: {got:?}"
    );
}

/// Tier 3's verdict on a hand-built rim-only body: the sphere face holds
/// `pole` inside it, and check 11 refuses each of its rim's vertices.
fn pole_inside(body: &topo::AtRestBody<f64>, pole: Singularity) -> Vec<topo::ValidationError> {
    core::iter::once(topo::ValidationError::ChartSingularityNotAVertex {
        face: first_face_on(body, SurfaceKind::Sphere),
        point: pole,
        lies: topo::SingularityLies::Interior,
    })
    .chain(
        body.vertices()
            .map(|(vertex, _)| topo::ValidationError::JoinableVertexAtRest { vertex }),
    )
    .collect()
}

/// **The sphere cap closed by its disc, at both poles and four
/// latitudes.** The cap ABOVE `z` holds the north pole in its interior,
/// the ball BELOW `z` the south pole; the equator, a shallow cap and a
/// cap past the equator all refuse alike, because nothing about the
/// refusal reads the latitude.
///
/// Tier 3 refuses each body for the pole inside its sphere face, and
/// for its rim's two vertices (the rim is two half arcs, which the join
/// would take into one closed edge, so the hand-built body is
/// construction state, check 11). The Euler doors state it all the
/// same, `tessellate` does not re-validate, and the body measures its
/// closed-form volume as the kernel stands; all three are asserted,
/// which is why the mesh lane refuses the face itself.
#[test]
fn a_rim_only_sphere_cap_refuses_at_either_pole_and_any_latitude() {
    let tol = Tol::witness();
    for z in [0.0_f64, 0.5, 0.9, -0.9] {
        let above = one_circle_cut(&unit_rim(z), sphere(1.0), Some(plane(z, false)));
        assert_eq!(
            topo::validate_geometric(&above, tol),
            Err(pole_inside(
                &topo::test_support::finished("the body", above.clone(), geom_core::Tol::witness()),
                Singularity::North
            )),
            "z = {z}"
        );
        let exact = PI * (1.0 - z).powi(2) * (2.0 + z) / 3.0;
        // Raw door: the measured body is construction state whose joinable vertices tier 3 refuses (JoinableVertexAtRest).
        let volume = topo::test_support::measure_unvalidated(
            &above,
            tol,
            topo::test_support::pinned_resolution(tol),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume;
        assert!(
            (volume - exact).abs() <= 1e-12 * exact,
            "cap above z = {z}: volume {volume} vs {exact}"
        );
        assert_refuses_meridian_free(
            &format!("cap above z = {z}"),
            &topo::test_support::finished("the body", above.clone(), geom_core::Tol::witness()),
            SurfaceKind::Sphere,
            0.01,
        );
    }
    for z in [0.0_f64, 0.5, -0.9] {
        let below = one_circle_cut(&unit_rim(z), plane(z, true), Some(sphere(1.0)));
        assert_eq!(
            topo::validate_geometric(&below, tol),
            Err(pole_inside(
                &topo::test_support::finished("the body", below.clone(), geom_core::Tol::witness()),
                Singularity::South
            )),
            "z = {z}"
        );
        let exact = PI * (1.0 + z).powi(2) * (2.0 - z) / 3.0;
        // Raw door: the measured body is construction state whose joinable vertices tier 3 refuses (JoinableVertexAtRest).
        let volume = topo::test_support::measure_unvalidated(
            &below,
            tol,
            topo::test_support::pinned_resolution(tol),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume;
        assert!(
            (volume - exact).abs() <= 1e-10 * exact,
            "ball below z = {z}: volume {volume} vs {exact}"
        );
        assert_refuses_meridian_free(
            &format!("ball below z = {z}"),
            &topo::test_support::finished("the body", below.clone(), geom_core::Tol::witness()),
            SurfaceKind::Sphere,
            0.01,
        );
    }
}

/// **A sphere stated as two rim-only caps on one rim** — both faces are
/// members, so the fold answers with the first in arena order. The last
/// body has the proportions of `two_level_rim_cap` at
/// `Δv = 0` (R = 10 mm, the rim at latitude 0.5 rad); that fixture's own
/// row is in `mesh12_rim_row_reach.rs`.
#[test]
fn a_sphere_of_two_rim_only_caps_refuses_on_its_first_face() {
    for z in [0.0_f64, 0.5] {
        let body = one_circle_cut(&unit_rim(z), sphere(1.0), None);
        assert_refuses_meridian_free(
            &format!("two caps on the rim at z = {z}"),
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            SurfaceKind::Sphere,
            0.01,
        );
    }
    let (r, v) = (0.010_f64, 0.5_f64);
    let body = one_circle_cut(&rim(r * v.sin(), r * v.cos()), sphere(r), None);
    assert_refuses_meridian_free(
        "R = 10 mm, v = 0.5",
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        SurfaceKind::Sphere,
        1e-4,
    );
}

/// **The class is not the sphere's**: a cone's apex cap and a
/// cylinder's one-rim face wind their charts once round the axis and
/// refuse on the same fact, each face named. The cone is built
/// both ways round so the refusing face is the seed once and the made
/// face once.
#[test]
fn a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind() {
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z_axis(), x_axis()),
        half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
    };
    for (name, seed, made) in [
        ("cone seed, disc made", cone.clone(), plane(1.0, true)),
        ("disc seed, cone made", plane(1.0, true), cone.clone()),
    ] {
        let body = one_circle_cut(&rim(1.0, 1.0), seed, Some(made));
        assert_refuses_meridian_free(
            name,
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            SurfaceKind::Cone,
            0.05,
        );
    }
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z_axis(), x_axis()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let body = one_circle_cut(&rim(1.0, 1.0), cylinder, Some(plane(1.0, true)));
    assert_refuses_meridian_free(
        "one-rim cylinder face",
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        SurfaceKind::Cylinder,
        0.05,
    );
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

/// **The torus member refuses at the same door, on the same fact**: a
/// torus face whose loop is rims only winds the chart once round its
/// axis. Measured on the outer equator and on the top rim.
#[test]
fn a_rim_only_torus_face_refuses_at_the_lifts_door_on_the_same_fact() {
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z_axis(), x_axis()),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    for (name, circle) in [("outer equator", rim(0.0, 2.5)), ("top", rim(0.5, 2.0))] {
        let body = one_circle_cut(&circle, torus.clone(), None);
        assert_refuses_meridian_free(
            name,
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            SurfaceKind::Torus,
            0.05,
        );
    }
}
