//! **Two solids of one body whose material overlaps, at every gate**
//! (`work/restfront/tier-3-admits-two-solids-of-one-body-whose-material-overlaps.md`):
//! a cube with a smaller cube nested inside it as a second solid, and
//! the same cube with a brick crossing its `+x` face, each read by tier 3
//! (`validate_geometric`), tier 3′ (`validate_pseudomanifold`), the
//! finish (`topo::finish`), the `⊔`'s gate (`topo::finish_assembled`)
//! and the n-ary union handed the pair as apart (`nary_boolean_apart`).
//!
//! Each row asserts what the door does today.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use topo::{AtRestBody, Bar, Body, Built, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

type Span = (f64, f64);

fn raw(x: Span, y: Span, z: Span) -> Body<f64> {
    common::brick::<f64>(x, y, z, tol())
}

fn fin(x: Span, y: Span, z: Span) -> AtRestBody<f64> {
    topo::finish(Built::of(raw(x, y, z)), tol()).expect("a brick finishes")
}

const BIG: (Span, Span, Span) = ((0.0, 6.0), (0.0, 6.0), (0.0, 6.0));
const NESTED: (Span, Span, Span) = ((2.0, 4.0), (2.0, 4.0), (2.0, 4.0));
const CROSSING: (Span, Span, Span) = ((4.0, 8.0), (2.0, 4.0), (2.0, 4.0));

/// The variant name of each finding, sorted, duplicates kept.
fn kinds(errors: &[ValidationError]) -> Vec<String> {
    let mut k: Vec<String> = errors
        .iter()
        .map(|e| {
            format!("{e:?}")
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap()
                .to_owned()
        })
        .collect();
    k.sort();
    k
}

/// Whether every finding names two different solids
/// (`census_finding_solids`): the findings HELDRECORDS's variant (ii)
/// of the flipped gate exempts.
fn all_cross_solid(body: &Body<f64>, errors: &[ValidationError]) -> bool {
    errors
        .iter()
        .all(|e| matches!(topo::census_finding_solids(body, e), Some((a, b)) if a != b))
}

/// `second` grafted into `first` as a second solid, bare.
fn grafted(second: (Span, Span, Span)) -> Body<f64> {
    let mut body = raw(BIG.0, BIG.1, BIG.2);
    topo::graft_disjoint_all_keyed(&mut body, &raw(second.0, second.1, second.2))
        .expect("the graft takes the second solid");
    assert_eq!(body.solids().count(), 2, "two solids");
    body
}

/// **A bare graft of the pair**: tier 3 passes, tier 3′ refuses with
/// findings each between the two solids, and `finish` finishes it at
/// `Bar::Tier3` with no record and no finding.
fn a_bare_graft_finishes(second: (Span, Span, Span), owed: &[&str]) {
    let body = grafted(second);
    assert_eq!(
        topo::validate_geometric(&body, tol()),
        Ok(()),
        "tier 3 passes the overlapping pair"
    );
    let findings = topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), tol())
        .expect_err("tier 3′ refuses the overlapping pair");
    let found = kinds(&findings);
    eprintln!("tier 3′ on the bare graft: {found:?}");
    for kind in owed {
        assert!(
            found.iter().any(|k| k == kind),
            "tier 3′ names {kind}: {found:?}"
        );
    }
    assert!(
        all_cross_solid(&body, &findings),
        "every tier-3′ finding is between the two solids, so variant (ii) of the flip \
         exempts all of them: {findings:?}"
    );
    let finished = topo::finish(Built::of(body), tol())
        .unwrap_or_else(|e| panic!("the finish refuses: {:?}", e.as_slice()));
    assert_eq!(finished.solids().count(), 2, "both solids are finished");
    assert_eq!(
        finished.bar(),
        Bar::Tier3,
        "no record, so the bar is tier 3"
    );
    assert!(finished.records().is_empty(), "no record");
}

#[test]
fn a_cube_nested_in_a_cube_as_a_second_solid_finishes_bare() {
    a_bare_graft_finishes(NESTED, &["InstanceInterference"]);
}

#[test]
fn a_brick_crossing_a_cube_as_a_second_solid_finishes_bare() {
    a_bare_graft_finishes(CROSSING, &["InstanceInterference", "UnrecordedContact"]);
}

/// **The `⊔` of the pair**: the gate finishes it, reports the overlap
/// as findings and refuses nothing (DESIGN `[operations.operators]`),
/// its bar `Tier3`.
fn a_gather_finishes_and_reports(second: (Span, Span, Span), owed: &[&str]) {
    let big = fin(BIG.0, BIG.1, BIG.2);
    let other = fin(second.0, second.1, second.2);
    let mut assembled = topo::Assembled::<f64>::new();
    assembled
        .graft_finished(&big, None, tol())
        .expect("the cube grafts");
    assembled
        .graft_finished(&other, None, tol())
        .expect("the second arrival grafts: the graft is disjoint in its cells");
    let censused = topo::finish_assembled(assembled, tol())
        .unwrap_or_else(|e| panic!("the `⊔` refuses: {:?}", e.as_slice()));
    assert_eq!(censused.body.solids().count(), 2, "both pieces kept");
    let found = kinds(&censused.findings);
    eprintln!(
        "the `⊔` reports: {found:?}, records {}",
        censused.body.records().len()
    );
    for kind in owed {
        assert!(
            found.iter().any(|k| k == kind),
            "the `⊔` reports {kind}: {found:?}"
        );
    }
    assert_eq!(
        censused.body.bar(),
        Bar::Tier3,
        "a finding leaves the bar at tier 3"
    );
}

#[test]
fn a_gather_of_a_cube_and_one_nested_in_it_finishes_and_reports_the_overlap() {
    a_gather_finishes_and_reports(NESTED, &["InstanceInterference"]);
}

#[test]
fn a_gather_of_a_cube_and_a_brick_crossing_it_finishes_and_reports_the_overlap() {
    a_gather_finishes_and_reports(CROSSING, &["InstanceInterference"]);
}

/// **An n-ary union handed the crossing pair as apart**
/// (`topo::Apart::of`, which certifies nothing): what it builds, if
/// anything, and how many solids. Three members, so the declared pair's
/// judgement is skipped; the fold still steps every member in.
#[test]
fn a_union_handed_an_overlapping_pair_as_apart() {
    let big = fin(BIG.0, BIG.1, BIG.2);
    let crossing = fin(CROSSING.0, CROSSING.1, CROSSING.2);
    let far = fin((20.0, 21.0), (0.0, 1.0), (0.0, 1.0));
    let members = [&big, &crossing, &far].map(|body| topo::NaryMember::<f64> { body, rank: 0 });
    let run = topo::nary_boolean_apart(
        topo::NaryOp::Union,
        &members,
        &topo::Apart::of([(0, 1)]),
        topo::SweepStrategy::Realized,
        tol(),
    );
    let out = run.result().map(|b| {
        let finished: &AtRestBody<f64> = b.body.finished().expect("the last step's");
        let body: &Body<f64> = finished;
        (
            body.solids().count(),
            topo::validate_pseudomanifold(body, finished.records(), tol()).map_err(|e| kinds(&e)),
        )
    });
    eprintln!("declared-apart union: end {:?}, result {out:?}", run.end);
    assert_eq!(
        out.map(|(solids, _)| solids),
        Some(2),
        "the union fuses the crossing pair and keeps the far cube: the declared pair \
         skips only its judgement, and the step decides the pair again"
    );
}
