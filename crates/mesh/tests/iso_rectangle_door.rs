//! **The iso-rectangle SHAPE door (`geom_brep::props::require_iso_rectangle`)
//! on bodies the Euler doors assemble** (issues 727 and 726), and what
//! the chart lane, which reads a face's domain from its stored lift and
//! asks no door, makes of them.
//!
//! * **the keyway**: a cylinder wall whose iso domain is a U (a notch
//!   cut into the top rim) — iso-bounded, every edge a rim or a
//!   generator, and not a rectangle;
//! * **the oblique lens**: a sphere face bounded by two plane sections
//!   that are neither coaxial rims nor great circles, meeting off the
//!   axis.
//!
//! A notched iso domain is decided no rectangle at the shape door with
//! props' predicate name; the lens is decided no rectangle there too. A
//! rimless lune (the partial sphere wedge) meshes and measures: the
//! door is the shape predicate, and the flux lane reads the lune's own
//! width.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::*;
use geom::Surface;
use geom_core::Tol;

/// The SHAPE door and the flux lane answer the same rimless lune on
/// their own premises: the partial sphere wedge is a chart rectangle
/// `[0, θ] × [−π/2, π/2]`, so the door admits it and it meshes, and
/// `mass_properties` measures it by the flux lane's Gauss–Bonnet
/// reading of its loop — the wedge of the
/// unit ball over `θ = 2`, volume `(2/3)·θ`. The door's answer is the
/// shape's and does not depend on which lunes the flux lane measures.
#[test]
fn a_rimless_lune_meshes_through_the_door_and_measures() {
    let body = sphere_wedge(2.0);
    let mesh = mesh::tessellate(&body, 0.05, Tol::witness()).expect("the lune meshes");
    mesh::validate::check_mesh(&mesh).expect("watertight");
    let sphere_face = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .map(|(fk, f)| (fk, f.outer))
        .expect("the wedge has a sphere face");
    let (outer, _) =
        topo::props::loop_edges(body.cycle_loop(sphere_face.1).expect("a cycle loop")).unwrap();
    let surface = body.face_surface(sphere_face.0).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    assert_eq!(
        geom_brep::props::iso_rectangle_sides(surface, &outer, band),
        Ok(vec![geom_brep::IsoFamily::U; outer.len()]),
        "a rimless lune is a chart rectangle, every side of it a meridian"
    );
    let volume = topo::test_support::pinned_volume(
        "the flux lane measures the lune by its meridian pair",
        &topo::test_support::finished("the measured body", body.clone(), Tol::witness()),
        Tol::witness(),
    )
    .volume;
    let exact = 2.0 / 3.0 * 2.0;
    assert!(
        (volume - exact).abs() / exact < 1e-12,
        "the wedge of the unit ball over θ = 2: volume {volume:.15e} != {exact:.15e}"
    );
}
