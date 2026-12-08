//! **Every census predicate a node's verdict log carries has words**
//! (`topo::decision_words`): a finish that runs the census logs its
//! decisions, and an editor's diagnosis names the one that flipped.

use std::collections::BTreeSet;

use geom_core::Tol;
use topo::Body;
use topo::test_support::{CylFrame, cyl_wall_sheet, holed_block, seamless_drum, straddle_seat};

/// The `pm_census_*` predicates tier 3′ logs over `body`, its census
/// among them.
fn logged(body: &Body<f64>) -> BTreeSet<&'static str> {
    let tol = Tol::witness();
    let (_, log) = geom_core::k_stats::detached(|| {
        topo::validate_pseudomanifold(body, &Default::default(), tol)
    });
    let names = log.recorded().verdicts.iter().map(|v| v.predicate);
    names.filter(|p| p.starts_with("pm_census_")).collect()
}

/// **Each `pm_census_*` predicate tier 3′ logs over a seat straddling a
/// post, a holed block, a drum and a cylinder wall has words.**
///
/// Red where the census logs a predicate `decision_words` has no words
/// for, or (the anti-vacuity half) where it no longer logs the edge–face
/// residual and the parallel read the gate's flip moved diagnoses onto.
#[test]
fn every_census_predicate_on_the_log_has_words() {
    let tol = Tol::witness();
    let mut wall = Body::<f64>::new();
    cyl_wall_sheet(
        &mut wall,
        CylFrame::canonical(1.0),
        (0.0, 3.0),
        (0.0, 1.0),
        tol,
    );
    let bodies = [
        straddle_seat(tol).body,
        holed_block::<f64>(4.0, &[1.0, 3.0], tol),
        seamless_drum::<f64>(0.8125, 1.0, tol),
        wall,
    ];
    let logged: BTreeSet<&str> = bodies.iter().flat_map(logged).collect();
    for p in ["pm_census_ef_residual", "pm_census_ee_parallel"] {
        assert!(logged.contains(p), "the census logs no {p}: {logged:?}");
    }
    let wordless: Vec<&str> = logged
        .iter()
        .copied()
        .filter(|p| topo::decision_words(p).is_none())
        .collect();
    assert!(
        wordless.is_empty(),
        "logged with no words: {wordless:?} (of {logged:?})"
    );
}
