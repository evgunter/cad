//! **A body carrying a crossing in a pair its door touched still
//! refuses** (`[topology.tiers]`'s carry), finished beside a holding
//! operand whose unchanged pairs it carries: a crossing of two new faces,
//! and one of a carried face with a new one.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use topo::{Built, ValidationError};

/// A pentagon section.
fn pent(pts: [(f64, f64); 5]) -> Vec<ProfileLoop<f64>> {
    vec![ProfileLoop::polygon(
        pts.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// A loft from `bottom` at `z = 0` to `top` at `z = 1`, bare.
fn lofted(bottom: [(f64, f64); 5], top: [(f64, f64); 5], tol: Tol) -> topo::Body<f64> {
    let places = [0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    sweep::test_support::loft_body_construction::<f64>(&[pent(bottom), pent(top)], &places, 1, tol)
        .expect("the loft builds")
        .body
}

/// The carvetail fold, whose walls 0 and 1 cross, beside a holding loft
/// on the same bottom pentagon: the bottom cap's own pair is carried.
#[test]
fn a_crossing_in_a_pair_with_a_new_face_refuses_beside_a_carried_operand() {
    let tol = Tol::witness();
    let bottom = [
        (0.0, 0.0),
        (2.0, 0.0),
        (0.03, 0.347),
        (-2.0, 1.0),
        (-2.0, -1.0),
    ];
    let shifted = bottom.map(|(x, y)| (x + 0.25, y));
    let holding = topo::finish(Built::of(lofted(bottom, shifted, tol)), tol)
        .expect("the straight loft holds");
    let carvetail = lofted(
        bottom,
        [
            (0.0, 0.0),
            (2.0, 0.0),
            (0.03, -0.347),
            (3.0, -3.0),
            (3.0, 3.0),
        ],
        tol,
    );
    let n = carvetail.faces().count();
    let before = topo::pairs_asked_on_this_thread();
    let refused = topo::finish(Built::of(carvetail).built_from([&holding]), tol)
        .expect_err("the carvetail crosses itself");
    let asked = usize::try_from(topo::pairs_asked_on_this_thread() - before).expect("a count");
    assert!(
        asked < n * (n + 1) / 2,
        "the bottom cap's own pair is carried: {asked} of {} asked",
        n * (n + 1) / 2
    );
    assert!(
        refused
            .as_slice()
            .iter()
            .any(|f| matches!(f, ValidationError::BoundaryMeetsItself { .. })),
        "the crossing refuses where a new wall meets another: {refused:?}"
    );
}

/// A square section of half-side `h`.
fn square(h: f64) -> Vec<ProfileLoop<f64>> {
    vec![ProfileLoop::polygon(
        [(-h, -h), (h, -h), (h, h), (-h, h)]
            .iter()
            .map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// A loft through `sections` at the heights `zs`, bare.
fn lofted_at(sections: &[Vec<ProfileLoop<f64>>], zs: &[f64], tol: Tol) -> topo::Body<f64> {
    let places: Vec<_> = zs
        .iter()
        .map(|&z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)))
        .collect();
    sweep::test_support::loft_body_construction::<f64>(sections, &places, 2, tol)
        .expect("the loft builds")
        .body
}

/// **A crossing between a carried face and a new one refuses**: a
/// degree-2 loft from a wide square at `z = 0` through a half-size one at
/// `z = 0.1` to a small one at `z = 1`, whose walls dip below its bottom
/// and rise back through it, finished beside a holding loft on the same
/// two caps. Both caps are the operand's, bit for bit, and their pairs
/// are carried; the walls are new, and where one rises through the
/// carried bottom cap the finish asks the pair and refuses. No door
/// builds such a body (the loft door asks it whole); the operand is
/// handed here by hand.
#[test]
fn a_crossing_of_a_carried_face_with_a_new_one_refuses() {
    let tol = Tol::witness();
    let holding = topo::finish(
        Built::of(lofted_at(
            &[square(1.0), square(0.6), square(0.25)],
            &[0.0, 0.5, 1.0],
            tol,
        )),
        tol,
    )
    .expect("the straight loft holds");
    let dipping = lofted_at(
        &[square(1.0), square(0.5), square(0.25)],
        &[0.0, 0.1, 1.0],
        tol,
    );
    let cap = |b: &topo::Body<f64>| {
        b.faces()
            .map(|(f, _)| f)
            .find(|&f| {
                matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame })
                    if frame.origin().z == 0.0 && frame.axis().z.abs() == 1.0)
            })
            .expect("a bottom cap")
    };
    let bottom = cap(&dipping);
    let n = dipping.faces().count();
    let before = topo::pairs_asked_on_this_thread();
    let refused = topo::finish(Built::of(dipping).built_from([&holding]), tol)
        .expect_err("the dipping loft crosses its own bottom");
    let asked = usize::try_from(topo::pairs_asked_on_this_thread() - before).expect("a count");
    assert!(
        asked < n * (n + 1) / 2,
        "the bottom cap's own pair is carried"
    );
    // The rising wall is read as a change of side through the cap, which
    // the gate refuses unverified, never embedded
    // (`work/embedgate/the-at-rest-gate-reads-no-change-of-side-witness.md`);
    // a coincidence it re-reads is `BoundaryMeetsItself`.
    assert!(
        refused.as_slice().iter().any(|f| match f {
            ValidationError::BoundaryMeetsItself { faces, .. } => faces.contains(&bottom),
            ValidationError::EmbeddingUncertified {
                refusal: topo::clearance::EngineRefusal::WitnessUnverified { a, b, .. },
                ..
            } => *a == bottom || *b == bottom,
            _ => false,
        }),
        "the cap, carried, meets a new wall: {refused:?}"
    );
}
