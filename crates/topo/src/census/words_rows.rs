//! **Every census predicate a node's verdict log carries has words**
//! (`crate::decision_words`): a finish that runs the census logs its
//! decisions, and an editor's diagnosis names the one that flipped.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use geom_core::{Band, Tol};

use crate::{Body, ContactRecords};

/// The `pm_census_*` predicates the census logs over `body`.
fn logged(body: &Body<f64>) -> BTreeSet<&'static str> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let records = ContactRecords::default();
    let (_, log) =
        geom_core::k_stats::detached(|| super::census_and_certify(body, &records, band, tol, None));
    let recorded = log.recorded();
    let names = recorded.verdicts.iter().map(|v| v.predicate);
    names.filter(|p| p.starts_with("pm_census_")).collect()
}

/// **Each `pm_census_*` predicate the census logs over a seat straddling
/// a post, a holed block, a drum and three curved caps has words.**
///
/// Red where the census logs a predicate `decision_words` has no words
/// for, or (the anti-vacuity half) where it no longer logs the edge–face
/// residual and the parallel read the gate's flip moved diagnoses onto.
#[test]
fn every_census_predicate_on_the_log_has_words() {
    let tol = Tol::witness();
    let bodies = [
        crate::test_support_fixtures::straddle_seat(tol).body,
        crate::test_support_fixtures::holed_block::<f64>(4.0, &[1.0, 3.0], tol),
        crate::test_support_fixtures::seamless_drum::<f64>(0.8125, 1.0, tol),
        crate::test_support_fixtures::sphere_cap(0.5, tol).0,
        crate::test_support_fixtures::cone_cap(0.5, 0.5, tol).0,
        crate::test_support_fixtures::seamless_cone_band(0.2, 0.8, tol).0,
    ];
    let logged: BTreeSet<&str> = bodies.iter().flat_map(logged).collect();
    for p in ["pm_census_ef_residual", "pm_census_ee_parallel"] {
        assert!(logged.contains(p), "the census logs no {p}: {logged:?}");
    }
    let wordless: Vec<&str> = logged
        .iter()
        .copied()
        .filter(|p| crate::decision_words(p).is_none())
        .collect();
    assert!(
        wordless.is_empty(),
        "logged with no words: {wordless:?} (of {logged:?})"
    );
}
