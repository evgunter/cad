//! **The at-rest gate asks the certificate** (`[topology.tiers]`): every
//! certifying scalar's finish asks the embedding question of each solid
//! after tier 3, over the verdict it holds. A crossing refuses as
//! [`ValidationError::BoundaryMeetsItself`] and an engine refusal as
//! [`ValidationError::EmbeddingUncertified`], never `Ok`; faces of two
//! solids are never paired.

#![allow(clippy::expect_used, clippy::panic)]
use geom_core::{Band, Tol};
use topo::clearance::{Embedding, GATE_BUDGETS, embedded};
use topo::test_support::brick;
use topo::{AtRestPolicy, Body, Built, ContactRecords};

/// Two unit bricks resting face to face, one body of two solids, and
/// their contacts as the census records them.
fn resting() -> (Body<f64>, ContactRecords) {
    let tol = Tol::witness();
    let mut body: Body<f64> = brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let other: Body<f64> = brick((1.0, 2.0), (0.0, 1.0), (0.0, 1.0), tol);
    let second = topo::graft_disjoint(&mut body, &other).expect("the bricks graft");
    let recorded = topo::record_at_rest(
        &body,
        &ContactRecords::default(),
        |records| {
            topo::validate_pseudomanifold(&body, records, tol)
                .err()
                .unwrap_or_default()
        },
        &|solid| Some(u32::from(solid == second)),
        Band::linear(tol).expect("the tolerance has a band"),
    );
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    assert!(!recorded.records.is_empty(), "the bricks touch");
    (body, recorded.records)
}

/// **Each solid certifies alone; the two together cross.** The resting
/// bricks finish, with and without their records, because the gate never
/// pairs faces of two solids (Ev, PR 7068): where they meet is the
/// census's. Asked of every face of the body at once, the question finds
/// them crossing where they rest, so a gate that paired two solids'
/// faces refuses this body.
#[test]
fn two_resting_bricks_finish_each_certified_alone() {
    let tol = Tol::witness();
    let (body, records) = resting();
    let geometric = topo::geometric(&body, tol).expect("the bricks pass tier 3");
    let band = Band::linear(tol).expect("the witness tolerance has a band");
    let whole = embedded(
        &geometric,
        body.faces().map(|(k, _)| k).collect(),
        band,
        GATE_BUDGETS,
    )
    .verdict;
    assert!(
        matches!(whole, Embedding::Crosses(_)),
        "asked of both solids' faces at once, the bricks cross: {whole:?}"
    );
    assert!(
        f64::finish(Built::of(body.clone()), tol).is_ok(),
        "each brick certifies alone"
    );
    assert!(
        f64::finish(Built::of(body).recording(records), tol).is_ok(),
        "each brick certifies alone beside the records between them"
    );
}

/// **A slab `(1 + K)·ε` thick finishes**: its two faces one ε past the
/// band apart, the departure arm reads it at every top edge.
#[test]
fn a_slab_one_epsilon_past_the_band_finishes() {
    let tol = Tol::witness();
    let dz = (1.0 + tol.k()) * tol.eps();
    let slab: Body<f64> = brick((0.0, 1.0), (0.0, 0.5), (0.0, dz), tol);
    if let Err(findings) = f64::finish(Built::of(slab), tol) {
        panic!("the slab is embedded: {findings:?}");
    }
}
