//! The **reassembly oracle** (test-only): split, then re-glue the two
//! sides and verify the surgery is undone — census, per-shell
//! Euler–Poincaré, and mass properties equal to the reference.
//!
//! Runs at the pre-carve seam (the finish product before the two
//! bodies are carved): cross-BODY combination is PR 5's ratified
//! boundary (`kfmrh`'s `CrossSolid` refusal — the boolean combine owns
//! it), so the oracle glues the two sides while they still share one
//! solid — which is exactly the surgery whose invertibility the oracle
//! certifies. Reported as a deviation in the PR writeup.
//!
//! The reference for census equality is the operand **with the same
//! crossing vertices inserted** (reduction's `split_edge` residue):
//! inverting an edge split needs a `join_edge` op (kill a degree-2
//! vertex, re-certify the merged span) that does not exist and is out
//! of PR 3 scope. That crossing-mode reference is the ONLY mode this
//! oracle implements: a pristine-operand comparison for sections that
//! run entirely through existing vertices/edges is not built (future
//! work if such fixtures join the net).
//!
//! Scope, plainly: `carve` is OUTSIDE this oracle's net — the oracle
//! stops at the pre-carve seam, so the carve step is never round-trip
//! certified here. Compensating coverage: the PR 3 review's
//! referential-integrity audit of the carved bodies, plus the
//! acceptance tests' per-body censuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};

use super::split_scratch;
use crate::euler::FaceSurface;
use crate::fixtures::reglue_pair;
use crate::test_support_fixtures::quad_prism;
use crate::validate::{validate, validate_closed};

/// The generic-plane oracle on a cube: split at y = 0.5, re-glue at
/// the pre-carve seam, merge the same-key coplanar pairs, and compare
/// against the operand-with-crossings reference.
#[test]
fn reassembly_oracle_generic_cube() {
    let tol = Tol::witness();
    let operand = quad_prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0, tol);
    let plane = crate::test_support::split_plane(
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Tol::witness(),
    );
    let (red, completed, _fragments) = split_scratch(&operand, &plane, tol).unwrap();
    assert_eq!(completed.len(), 1);
    let mut body = red.body;

    // Finish through promotion + distribution (the pre-carve state):
    // mirror split_finish's promotion inline via the public pieces.
    let section = &completed[0];
    let face_data = body.get_face(section.face).unwrap();
    let ring = if face_data.outer == section.above_loop {
        section.below_loop
    } else {
        section.above_loop
    };
    let promoted = body.mfkrh(ring, FaceSurface::Inherit).unwrap();
    let (above_face, below_face) = if ring == section.above_loop {
        (promoted.face, section.face)
    } else {
        (section.face, promoted.face)
    };
    assert!(
        body.null_face_pair(section.face).is_none(),
        "mfkrh drops the record naming the ring it promotes"
    );
    let shells: Vec<_> = body.shells().map(|(k, _)| k).collect();
    for shell in shells {
        body.movefac(shell).unwrap();
    }
    assert_eq!(body.shells().count(), 2);
    assert_eq!(validate(&body), Ok(()));

    // Re-glue and compare.
    reglue_pair(&mut body, below_face, above_face, tol);
    assert_eq!(validate(&body), Ok(()));
    // The oracle compares against the operand with the crossings
    // inserted, which the public door's join would take away.
    crate::test_support::merge_unjoined(&mut body, tol).unwrap();
    assert_eq!(validate_closed(&body), Ok(()));

    // Reference: operand + the same crossing insertions only.
    let reference = {
        let band = geom_core::Band::linear(tol).unwrap();
        let mut b = operand.clone();
        let (mut sides, mut on, on_plane) =
            super::classify::classify_vertices(&b, &plane, band).unwrap();
        super::classify::insert_crossings(
            &mut b,
            (
                &plane,
                &mut super::parallel_face::FaceClaims::new(&plane, band),
            ),
            (&mut sides, &mut on, &on_plane),
            tol,
        )
        .unwrap();
        b
    };
    assert_eq!(
        body.arena_counts(),
        reference.arena_counts(),
        "census equality"
    );
    // Raw door: the measured body is construction state whose joinable vertices tier 3 refuses (JoinableVertexAtRest).
    let m1 = crate::test_support::measure_unvalidated(
        &body,
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .unwrap();
    // Raw door: the measured body is a body still carrying construction scaffolding, which tier 3 refuses (ScaffoldAtRest).
    let m0 = crate::test_support::measure_unvalidated(
        &operand,
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .unwrap();
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-12 * b.abs().max(1.0);
    assert!(
        close(m1.enclosure.volume, m0.enclosure.volume),
        "volume restored: {} vs {}",
        m1.enclosure.volume,
        m0.enclosure.volume
    );
    assert!(
        close(m1.enclosure.surface_area, m0.enclosure.surface_area),
        "area restored"
    );
}
