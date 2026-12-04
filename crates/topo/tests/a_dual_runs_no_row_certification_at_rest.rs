//! **A dual pass runs no row certification at rest** (the `geom-core`
//! README, DL5.3). Tier 3 certifies every stored row again through a
//! certify half (`geom_brep::RowAtRest`, handed to
//! `geom_core::Real::certified`), so the finding is made where the
//! scalar certifies: the base evaluation refuses a stale row, and the
//! dual pass over the same body does not make that finding again. What
//! the pass decides (a row's interval against its edge's, a joint's
//! element) is read at a dual as at its base.
//!
//! The fixture is a minted cylinder wall sheet with its bottom rim's row
//! transplanted onto its top rim.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Dual64, Tol};
use topo::construction::Construct;
use topo::pcurves::validate_pcurves;
use topo::test_support::{CylFrame, cyl_wall_sheet};
use topo::{AtRestPolicy, Body, HalfEdgeKey, PcurveMintError};

/// The sheet with the stale row, its findings at rest, and the half-edge
/// that holds the row.
fn stale_row_findings<T: Decide + AtRestPolicy>() -> (Vec<PcurveMintError>, HalfEdgeKey) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = Body::<T>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.2, 1.4),
        (0.0, 1.0),
        tol,
    );
    assert_eq!(
        validate_pcurves(&body, band),
        vec![],
        "the sheet is clean at {}",
        T::NAME
    );
    let outer = body.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the sheet's outer loop is a cycle")
    };
    let halves = body.loop_cycle(first).unwrap();
    let donor = body.pcurve(halves[0]).unwrap().clone();
    body.attach_pcurve(halves[2], donor);
    (validate_pcurves(&body, band), halves[2])
}

fn certify_findings(findings: &[PcurveMintError]) -> Vec<&PcurveMintError> {
    findings
        .iter()
        .filter(|f| matches!(f, PcurveMintError::Certify { .. }))
        .collect()
}

fn decided_findings(findings: &[PcurveMintError]) -> Vec<&PcurveMintError> {
    findings
        .iter()
        .filter(|f| !matches!(f, PcurveMintError::Certify { .. }))
        .collect()
}

#[test]
fn a_stale_row_is_the_base_evaluations_finding_and_a_dual_makes_none() {
    let (base, stale) = stale_row_findings::<f64>();
    assert!(
        base.iter().any(|f| matches!(
            f,
            PcurveMintError::Certify { half_edge, .. } if *half_edge == stale
        )),
        "CONTROL: the base evaluation's certification refuses the stale row: {base:?}"
    );

    let (dual, at) = stale_row_findings::<Dual64>();
    assert_eq!(at, stale, "one construction, one key");
    assert_eq!(
        certify_findings(&dual),
        Vec::<&PcurveMintError>::new(),
        "a dual pass certifies no row"
    );
    // The transplanted row spans its edge's interval and meets its
    // neighbours' joints, so the pass decides nothing against it at
    // either scalar: the certification is the base's only finding.
    assert_eq!(
        decided_findings(&dual),
        decided_findings(&base),
        "what the pass decides, a dual decides as its base does"
    );
}
