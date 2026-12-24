//! **The blends' interchange rows**: the chamfered cube, and the rims of
//! turned parts blended round their axis, survive a STEP write and read.
//!
//! The chamfer's whole claim is that its output is exact analytic
//! geometry — planes, straight edges, a planar patch per corner, and
//! about an axis a cone, a plane or a cylinder — rather than a fitted
//! band. A STEP round trip is the outside
//! evidence for that: the AP214 analytic subset can carry each
//! of those, so a body that survives the trip with its census, its
//! tiers and its certified volume intact is a body that was made of
//! the shapes the writer has words for.
//!
//! It lives here rather than in `sweep` because this is the crate that
//! dev-depends on BOTH halves of the trip.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use sweep::ExtrudeSide;

use common::arena_census;
use geom_core::{Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::chamfer::chamfer_edges;
use sweep::{Extrusion, extrude};

/// The cube side and the chamfer setback, meters.
const L: f64 = 1.0;
const D: f64 = 0.1;

/// A unit cube with all twelve edges chamfered, built through the
/// public doors a consumer would use.
fn chamfered_cube() -> topo::Body<f64> {
    let lp = bulge_loop(
        [(0.0, 0.0), (L, 0.0), (L, L), (0.0, L)]
            .into_iter()
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("a square is a valid profile");
    let cube = extrude(
        &profile,
        Extrusion::Distance {
            depth: L,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the cube extrudes")
    .body;
    let edges: Vec<topo::EdgeKey> = cube.edges().map(|(k, _)| k).collect();
    chamfer_edges(&cube, &edges, D, Tol::witness())
        .expect("a cube's twelve edges chamfer")
        .body
        .into_body()
}

#[test]
fn the_chamfered_cube_round_trips_through_step() {
    round_trips(&chamfered_cube(), &["PLANE(", "LINE("]);
}

/// A part turned round `y` through a profile of `(radius, height, bulge)`
/// corners, one of its rims blended.
fn turned(corners: &[(f64, f64, f64)], rim: usize, fillet: bool, size: f64) -> topo::Body<f64> {
    let part = sweep::test_support::keyed::revolved_about_y(
        corners
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
        sweep::Revolution::Full,
        Tol::witness(),
    );
    let body = crate::common::at_rest(&part.body);
    let rim = part.rim_in(&body, 0, rim);
    if fillet {
        sweep::fillet::fillet_edges(&body, &rim, size, Tol::witness())
    } else {
        chamfer_edges(&body, &rim, size, Tol::witness())
    }
    .expect("the rim blends")
    .body
    .into_body()
}

/// **A groove's chamfer survives the trip**: a half circle cut into a
/// flat, so its rim is a torus meeting a plane.
///
/// The groove's fillet exports, and refuses to come back: its band touches
/// the groove's wall along a circle, two tori about one axis, which
/// `geom_brep::coaxial_tangent_circle` does not read
/// (`work/importgate/a-revolved-blend-beside-a-cone-or-another-blend-refuses-to-re-import.md`).
#[test]
fn a_grooves_chamfer_round_trips_through_step() {
    let groove = [
        (1.0, 0.0, 0.0),
        (3.0, 0.0, 0.0),
        (3.0, 1.0, 0.0),
        (2.3, 1.0, 1.0),
        (1.7, 1.0, 0.0),
        (1.0, 1.0, 0.0),
    ];
    let text = step_export::step_string(
        &crate::common::at_rest(&turned(&groove, 3, true, 0.05)),
        &step_export::StepOptions::default(),
        Tol::witness(),
    )
    .expect("the filleted groove exports");
    let back = import_step(&text, &ImportOptions::default(), Tol::witness());
    assert!(
        matches!(
            &back,
            Err(step_import::StepImportError::NotYetSupported { what, .. })
                if what.contains("its torus and its torus")
        ),
        "{:?}",
        back.map(|_| ())
    );
    round_trips(
        &turned(&groove, 3, false, 0.05),
        &["TOROIDAL_SURFACE(", "CONICAL_SURFACE("],
    );
}

/// A ridge chamfers to a flat ring between two circles, and it survives
/// the trip.
#[test]
fn a_flat_chamfer_round_trips_through_step() {
    let ridge = [
        (1.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 1.0, 0.0),
        (1.5, 1.5, 0.0),
        (1.0, 1.0, 0.0),
    ];
    round_trips(
        &turned(&ridge, 3, false, 0.1),
        &["PLANE(", "CONICAL_SURFACE("],
    );
}

/// A flange's edge, a V turned on its side, chamfers to a cylinder, and it
/// survives the trip.
#[test]
fn a_cylindrical_chamfer_round_trips_through_step() {
    let flange = [
        (1.0, 0.0, 0.0),
        (1.5, 0.0, 0.0),
        (2.0, 0.5, 0.0),
        (1.5, 1.0, 0.0),
        (1.0, 1.0, 0.0),
    ];
    round_trips(
        &turned(&flange, 2, false, 0.1),
        &["CYLINDRICAL_SURFACE(", "CONICAL_SURFACE("],
    );
}

/// **Write, read, compare.** Census, all three validity tiers and the
/// certified volume come back unchanged, and the file carries the
/// analytic `entities` rather than a fitted surface.
fn round_trips(native: &topo::Body<f64>, entities: &[&str]) {
    let text = step_export::step_string(
        &crate::common::at_rest(native),
        &step_export::StepOptions::default(),
        Tol::witness(),
    )
    .expect("the blended body exports");
    for entity in entities {
        assert!(text.contains(entity), "the file must carry a {entity}");
    }

    let back = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => body,
        other => panic!("the blended body must re-import as a solid, got {other:?}"),
    };

    assert_eq!(
        arena_census(&back),
        arena_census(native),
        "census across the trip"
    );
    assert_eq!(topo::validate(&*back), Ok(()), "tier 1");
    assert_eq!(topo::validate_closed(&*back), Ok(()), "tier 2");
    assert_eq!(
        topo::validate_geometric(&*back, Tol::witness()),
        Ok(()),
        "tier 3"
    );

    let want = topo::mass_properties(
        &topo::test_support::finished("the measured body", native.clone(), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("native props");
    let got = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            back.clone().into_body(),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("imported props");
    assert!(
        (got.enclosure.volume - want.enclosure.volume).abs() <= 1e-12 * want.enclosure.volume,
        "volume across the trip: {} vs {}",
        got.enclosure.volume,
        want.enclosure.volume
    );
}
