//! **Every census predicate a node's verdict log carries has words**
//! (`topo::decision_words`): a finish that runs the census logs its
//! decisions, and an editor's diagnosis names the one that flipped.

#![allow(clippy::expect_used)]

use std::collections::BTreeSet;

use geom_core::Tol;
use geom_core::decision::Decision as _;
use topo::test_support::{
    CylFrame, crossed_blocks_on_one_top, cyl_wall_sheet, holed_block, prism_z, seamless_drum,
    straddle_seat,
};
use topo::{Body, CensusRead, CensusSpeedRead, LineWedgeRead, PointTouchRead};

/// Whether `predicate` is a decision of a census pass. The containment
/// backstop's two readings are no pass's.
fn census_pass(predicate: geom_core::Predicate) -> bool {
    CensusRead::of(predicate).is_some_and(|read| {
        !matches!(
            read,
            CensusRead::BackstopGap | CensusRead::BackstopContainment
        )
    }) || CensusSpeedRead::of(predicate).is_some()
        || LineWedgeRead::of(predicate).is_some()
        || PointTouchRead::of(predicate).is_some()
}

/// The census passes' predicates tier 3′ logs over `body`, its census
/// among them.
fn logged(body: &Body<f64>) -> BTreeSet<geom_core::Predicate> {
    let tol = Tol::witness();
    let (_, log) = geom_core::k_stats::detached(|| {
        topo::validate_pseudomanifold(body, &Default::default(), tol)
    });
    let names = log.recorded().verdicts.iter().map(|v| v.predicate);
    names.filter(|&p| census_pass(p)).collect()
}

/// Two blocks of one body, the second over `z`, narrower than the first:
/// resting on its top or driven through it.
fn block_on_block(z: (f64, f64)) -> Body<f64> {
    let tol = Tol::witness();
    let block = |(lo, hi): (f64, f64), (z0, z1)| {
        prism_z::<f64>(&[(lo, lo), (hi, lo), (hi, hi), (lo, hi)], z0, z1, tol).body
    };
    let mut body = block((0.0, 1.0), (0.0, 1.0));
    topo::graft_disjoint(&mut body, &block((0.25, 0.75), z)).expect("the graft");
    body
}

/// **Each census predicate tier 3′ logs over a seat straddling a
/// post, a holed block, a drum, a cylinder wall, a block resting on
/// another and driven through it, and two crossed on one plane record has
/// words.** The last three hold pairs that stand: a pair the census decides
/// clear leaves no predicate on the log. The crossed ones' edges are read by
/// the chain that two edges on one plane record take.
///
/// Red where the census logs a predicate `decision_words` has no words
/// for, or (the anti-vacuity half) where it no longer logs one of those
/// named here, the edge–face residual and the parallel read the gate's
/// flip moved diagnoses onto among them.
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
        block_on_block((1.0, 2.0)),
        block_on_block((0.5, 2.0)),
        crossed_blocks_on_one_top(tol),
    ];
    let logged: BTreeSet<geom_core::Predicate> = bodies.iter().flat_map(logged).collect();
    for p in [
        CensusRead::ConfinedCarrier,
        CensusRead::EdgeFace,
        CensusRead::EdgesGap,
        CensusRead::EdgesParallel,
        CensusRead::EdgesSpan,
        CensusRead::OverlapCornerAfterLeaving,
        CensusRead::OverlapCornerBeforeArriving,
        CensusRead::OverlapCornerStraddle,
        CensusRead::OverlapCornerStraight,
        CensusRead::OverlapCornerTurn,
        CensusRead::PierceLever,
        CensusRead::PierceSpan,
    ]
    .map(|read| read.erased())
    {
        assert!(logged.contains(&p), "the census logs no {p}: {logged:?}");
    }
    let wordless: Vec<geom_core::Predicate> = logged
        .iter()
        .copied()
        .filter(|&p| topo::decision_words(p).is_none())
        .collect();
    assert!(
        wordless.is_empty(),
        "logged with no words: {wordless:?} (of {logged:?})"
    );
}

/// **Every decision a census pass takes has words**, whether or not a
/// fixture reaches it: the row above is what a run logs, this one is
/// every variant a run could log.
#[test]
fn every_census_decision_has_words() {
    let passes = CensusRead::ALL
        .iter()
        .map(|read| read.erased())
        .filter(|&p| census_pass(p))
        .chain(CensusSpeedRead::ALL.iter().map(|read| read.erased()))
        .chain(LineWedgeRead::ALL.iter().map(|read| read.erased()))
        .chain(PointTouchRead::ALL.iter().map(|read| read.erased()));
    let wordless: Vec<geom_core::Predicate> = passes
        .filter(|&p| topo::decision_words(p).is_none())
        .collect();
    assert!(wordless.is_empty(), "decided with no words: {wordless:?}");
}
