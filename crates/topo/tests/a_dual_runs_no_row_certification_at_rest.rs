//! **A dual pass re-certifies no stored row at rest** (the `geom-core`
//! README, DL5.3). Tier 3 certifies every stored row again through a
//! certify half (`geom_brep::RowAtRest`, handed to
//! `geom_core::Real::certified`), so that finding is made where the
//! scalar certifies: the base evaluation refuses a stale row, and the
//! dual pass over the same body does not make that finding again. What
//! the pass decides about a stored row (its interval against its
//! edge's) is read at a dual as at its base.
//!
//! This is about stored rows only. On a face that is missing rows the
//! same pass derives them at every scalar and hands their checks to the
//! scalar (`derive_face`, `geom_brep::RowCertify`), which these rows do
//! not exercise.
//!
//! The fixtures are a minted cylinder wall sheet with one boundary
//! edge's row transplanted onto the opposite edge (a row its
//! certification refuses and the pass decides nothing against), and the
//! same sheet holding on a rim the row of a narrower sheet's rim (a row
//! the pass decides against, by its interval).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Certifies, Decide, Dual64, Tol};
use topo::construction::Construct;
use topo::pcurves::validate_pcurves;
use topo::test_support::{CylFrame, cyl_wall_sheet};
use topo::{AtRestPolicy, Body, HalfEdgeKey, PcurveMintError};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A minted cylinder wall sheet over `u`, clean at rest, and its outer
/// loop's half-edges.
fn sheet<T: Decide + AtRestPolicy>(u: (f64, f64)) -> (Body<T>, Vec<HalfEdgeKey>) {
    let mut body = Body::<T>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        u,
        (0.0, 1.0),
        Tol::witness(),
    );
    assert_eq!(
        validate_pcurves(&body, band()),
        vec![],
        "the sheet is clean at {}",
        T::NAME
    );
    let outer = body.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the sheet's outer loop is a cycle")
    };
    let halves = body.loop_cycle(first).unwrap();
    (body, halves)
}

/// The sheet with the stale row, its findings at rest, and the half-edge
/// that holds the row.
fn stale_row_findings<T: Decide + AtRestPolicy>() -> (Vec<PcurveMintError>, HalfEdgeKey) {
    let (mut body, halves) = sheet::<T>((0.2, 1.4));
    let donor = body.pcurve(halves[0]).unwrap().clone();
    body.attach_pcurve(halves[2], donor);
    (validate_pcurves(&body, band()), halves[2])
}

/// The sheet holding, on a rim (the loop's second half-edge, an arc
/// over the sheet's `u` span), the same rim's row of a narrower sheet:
/// its findings at rest, and the half-edge that holds the row.
fn short_row_findings<T: Decide + AtRestPolicy>() -> (Vec<PcurveMintError>, HalfEdgeKey) {
    let (mut body, halves) = sheet::<T>((0.2, 1.4));
    let (narrow, narrow_halves) = sheet::<T>((0.2, 1.0));
    let donor = narrow.pcurve(narrow_halves[1]).unwrap().clone();
    body.attach_pcurve(halves[1], donor);
    (validate_pcurves(&body, band()), halves[1])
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
        "a dual pass re-certifies no stored row"
    );
    // The transplanted row spans its edge's interval and meets its
    // neighbours' joints, so the pass decides nothing against it at
    // either scalar: the certification is the base's only finding.
    // (`a_row_short_of_its_edge…` below is where a decision is compared.)
    assert_eq!(
        decided_findings(&dual),
        Vec::<&PcurveMintError>::new(),
        "the pass decides nothing against this row at a dual"
    );
    assert_eq!(
        decided_findings(&base),
        Vec::<&PcurveMintError>::new(),
        "nor at its base"
    );
}

/// **What the pass decides about a stored row, a dual decides as its
/// base does.** A row stated over less of its carrier than its edge
/// spans is refused by its interval (`RowInterval`), a decision and no
/// certification: both scalars make it, on the same half-edge, and
/// their decided findings are the same list. The dual makes no
/// `Certify` finding beside it.
#[test]
fn a_row_short_of_its_edge_is_decided_at_a_dual_as_at_its_base() {
    let (base, short) = short_row_findings::<f64>();
    let refused = PcurveMintError::RowInterval { half_edge: short };
    assert!(
        base.contains(&refused),
        "CONTROL: the base evaluation decides against the short row: {base:?}"
    );
    let (dual, at) = short_row_findings::<Dual64>();
    assert_eq!(at, short, "one construction, one key");
    assert!(
        dual.contains(&refused),
        "a dual decides against the short row: {dual:?}"
    );
    assert_eq!(
        decided_findings(&dual),
        decided_findings(&base),
        "what the pass decides, a dual decides as its base does"
    );
    assert_eq!(
        certify_findings(&dual),
        Vec::<&PcurveMintError>::new(),
        "a dual pass re-certifies no stored row"
    );
}

/// **The half's fitted door is the policy's.** `RowAtRest::run` names
/// `FittedLane::certified()` where the pass used to read
/// `AtRestPolicy::fitted_lane`. The two agree by type at every
/// certifying scalar: the policy's holder there is
/// `geom_brep::FittedLane<T>`, a type with one constructor and so one
/// value, and the policy answers `Some`. This pins both halves of that
/// until the policy method goes (the unit's item 3). The probe is not
/// listed: this suite is not in the probe sweep, and the probe's wiring
/// to the same constructor is `geom-brep`'s row
/// (`probe_is_wired_to_the_certified_fitted_lane`).
#[test]
fn the_at_rest_halfs_fitted_door_is_the_policys_at_every_certifying_scalar() {
    fn agrees<T: Certifies + AtRestPolicy<FittedLane = geom_brep::FittedLane<T>>>() {
        assert!(
            T::fitted_lane().is_some(),
            "{} certifies, so its policy holds the fitted door",
            T::NAME
        );
    }
    agrees::<f64>();
    agrees::<geom_core::Interval>();
    agrees::<geom_core::Sym<f64>>();
    agrees::<geom_core::Sym<geom_core::Interval>>();
}
