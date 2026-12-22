//! M5 S10 acceptance row: the tessellator honours `Face::sense`.
//!
//! S10 gave `topo::Face` an explicit orientation bit — the face's
//! outward normal is the chart normal, negated where the bit is
//! `false`. Most of the mesh
//! crate is deliberately **sense-invariant by derivation**: the emitted
//! triangle order comes from the loop's stored winding, which the
//! interior-left rule already ties to the outward normal, and which
//! `revert` flips in the same step as the bit. Multiplying there would
//! double-count.
//!
//! One site is not like that. A pole-to-pole sphere band's meridian
//! walk needs to know **which azimuth half** the band occupies, and its
//! loop's winding cannot say: the walk reads it off the loop's stored
//! lift, whose joint at each pole is the turn the face takes there on its
//! own side, which topo decides from the sense. This row is what proves the
//! bit reaches the band: a band whose bit were ignored would mesh the
//! complementary half of the sphere.
//!
//! **Tolerance shape**: structural, per the `PartialSphereFace`
//! precedent. The sense is a `bool` selecting a negation, never a
//! decided quantity, so there is no ε-relative margin to sweep — the
//! discrimination is an exact branch change, and the assertions are
//! against the analytic ball or against bitwise equality.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::*;
use geom_core::Tol;
use mesh::validate::signed_volume;

/// **Acceptance row (tessellation).** The unit ball is two rimless
/// pole-to-pole bands on one sphere surface — the exact face
/// population whose azimuth branch the boundary winding cannot supply
/// on its own. The ball meshes outward, and the same bands with their
/// sense bits false, as a cavity in a brick, mesh the cavity's volume.
#[test]
fn tessellation_follows_the_band_sense() {
    let body = ball();

    // The clean body still meshes watertight and correctly oriented,
    // converging on the analytic ball — the bit-identity half, run
    // through the crate's own acceptance helper so it means exactly
    // what every other revolve row means.
    let (v, a) = (
        4.0 * core::f64::consts::PI / 3.0,
        4.0 * core::f64::consts::PI,
    );
    for d in [0.1, 0.01, 0.002] {
        check_mesh_acceptance(&body, d, Some((v, a)));
    }
    let honest = mesh::tessellate(&body, 0.05, Tol::witness()).unwrap();
    assert!(
        signed_volume(&honest) > 0.0,
        "the unflipped ball meshes outward"
    );

    // The same bands with their sense bits false: the ball as a cavity
    // in a brick. Were the bands' columns not reading the face's side,
    // each would mesh the complementary half and the cavity's volume
    // would not come back.
    let tol = Tol::witness();
    let brick = topo::test_support::finished(
        "the brick",
        sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let cavity = topo::subtract(&brick, &body, tol)
        .expect("the ball subtracts")
        .body()
        .expect("the brick is left")
        .body
        .clone();
    assert!(
        cavity
            .faces()
            .any(|(fk, f)| f.sense == geom_brep::FaceSense::AGAINST
                && matches!(cavity.face_surface(fk), Ok(geom::Surface::Sphere { .. }))),
        "the cavity's bands face inward"
    );
    for d in [0.1, 0.01] {
        check_mesh_acceptance(&cavity, d, Some((64.0 - v, 96.0 + a)));
    }
}
