//! A file sets its solids side by side and says nothing of how they meet, so
//! they are the operands of a `⊔` (`docs/DESIGN.md`, `[import]` step 5): what
//! the census finds between two of them, and does not record, is reported and
//! refuses nothing. An op that joins two such solids answers for how they
//! meet (`[topology.tiers]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::{brick, cylinder_of_arcs_at};
use topo::{
    Assembled, AtRestBody, Bar, Body, BooleanError, BooleanOp, BooleanResult, Censused, Operand,
    SweepStrategy, ValidationError,
};

use crate::common::at_rest;

fn tol() -> Tol {
    Tol::witness()
}

fn assembled(solids: [Body<f64>; 2]) -> Censused<f64> {
    let [mut all, second] = solids;
    topo::graft_disjoint(&mut all, &second).unwrap();
    topo::finish_assembled(Assembled::of_solids(all), tol()).unwrap()
}

fn rod(r: f64, (x, y): (f64, f64), z: (f64, f64)) -> Body<f64> {
    cylinder_of_arcs_at(2, r, Point2::new(x, y), z.0, z.1 - z.0, tol())
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    brick(x, y, z, tol())
}

type Ran = Result<BooleanResult<f64>, BooleanError>;

fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Ran {
    topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol())
}

fn built(ran: Ran) -> AtRestBody<f64> {
    match ran {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("empty"),
        Err(e) => panic!("{e}"),
    }
}

/// `body` written and read back, with the import's findings.
fn read_back(what: &str, body: &AtRestBody<f64>) -> (AtRestBody<f64>, Vec<ValidationError>) {
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol()).unwrap();
    match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, findings, .. }) => (body, findings),
        Ok(_) => panic!("{what}: no solid"),
        Err(e) => panic!("{what}: {}", e.render()),
    }
}

/// `pair` comes back as the solids it was, with a finding of the kind `is`
/// between its two and no finding elsewhere. Hands back what was read.
fn comes_back_reported(
    what: &str,
    pair: &AtRestBody<f64>,
    is: fn(&ValidationError) -> bool,
) -> AtRestBody<f64> {
    let (back, findings) = read_back(what, pair);
    let counts = |b: &Body<f64>| {
        let solids = b.solids().count();
        (
            solids,
            b.faces().count(),
            b.edges().count(),
            b.vertices().count(),
        )
    };
    assert_eq!(counts(&back), counts(pair), "{what}");
    let volume = |b| topo::test_support::pinned_volume(what, b, tol());
    let (v, w) = (volume(pair), volume(&back));
    let pads = v.volume_pad + w.volume_pad;
    assert!((v.volume - w.volume).abs() <= pads, "{what}");
    assert_eq!(back.bar(), Bar::Tier3, "{what}");
    assert!(findings.iter().any(is), "{what}: {findings:?}");
    for finding in &findings {
        let (a, b) = topo::census_finding_solids(&back, finding).unwrap();
        assert_ne!(a, b, "{what}: {finding:?}");
    }
    back
}

fn unlooked(e: &ValidationError) -> bool {
    matches!(e, ValidationError::CensusUndecidable { .. })
}

/// Two halves of a rod that a rod of its own radius was cut from. They touch
/// at two points. Both rods have a seam there, so the cut records both.
fn halves() -> AtRestBody<f64> {
    let rod = |half: f64| {
        let foot = Point2::new(0.0, 0.0);
        cylinder_of_arcs_at(4, 0.5, foot, -half, 2.0 * half, tol())
    };
    let across = RigidMotion::axes_zx(Point3::origin());
    let across = topo::transform_rigid(&rod(2.5), &across).unwrap();
    built(op(
        BooleanOp::Subtract,
        &at_rest(&rod(1.5)),
        &at_rest(&across),
    ))
}

#[test]
fn round_solids_that_touch_come_back_with_the_touch_reported() {
    let beside = [
        rod(0.5, (0.0, 0.0), (0.0, 2.0)),
        rod(0.5, (1.0, 0.0), (0.0, 2.0)),
    ];
    comes_back_reported("rods side by side", &assembled(beside).body, unlooked);

    let flat = topo::transform_rigid(
        &rod(0.5, (0.0, 0.0), (-1.0, 1.0)),
        &RigidMotion::axes_zx(Point3::origin()),
    );
    let on_a_block = [block((-1.0, 1.0), (-1.5, 1.5), (-1.5, -0.5)), flat.unwrap()];
    let (_, findings) = read_back("a rod on a block", &assembled(on_a_block).body);
    assert!(!findings.is_empty());

    let halves = halves();
    assert_eq!(halves.solids().count(), 2);
    assert_eq!(halves.records().rows().len(), 2);
    comes_back_reported("the halves of a rod", &halves, unlooked);
}

#[test]
fn solids_that_overlap_come_back_with_the_overlap_reported() {
    let blocks = [
        block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        block((0.5, 2.0), (0.5, 2.0), (0.5, 2.0)),
    ];
    comes_back_reported("two blocks", &assembled(blocks).body, |e| !unlooked(e));

    // A pin of radius 0.3 pressed into a bore of 0.29.
    let bored = built(op(
        BooleanOp::Subtract,
        &at_rest(&block((-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0))),
        &at_rest(&rod(0.29, (0.0, 0.0), (-1.0, 2.0))),
    ));
    let pressed = [Body::clone(&bored), rod(0.3, (0.0, 0.0), (-0.5, 1.5))];
    let (back, findings) = read_back("a pressed pin", &assembled(pressed).body);
    assert_eq!(back.solids().count(), 2);
    assert!(!findings.is_empty());
}

/// Too near to call: three bands apart, along an edge.
#[test]
fn solids_too_near_to_call_come_back_reported() {
    let at = 1.0 + 3.0 * tol().eps();
    let blocks = [
        block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        block((at, 2.0), (at, 2.0), (0.0, 1.0)),
    ];
    let native = assembled(blocks);
    assert!(!native.findings.is_empty());
    let (back, findings) = read_back("two blocks", &native.body);
    assert_eq!(back.solids().count(), 2);
    assert!(!findings.is_empty());
}

/// What the census decides, it records, and then there is nothing to report.
#[test]
fn a_touch_that_is_decided_comes_back_as_a_record() {
    let blocks = [
        block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        block((1.0, 2.0), (1.0, 2.0), (0.0, 1.0)),
    ];
    let (back, findings) = read_back("two blocks on an edge", &assembled(blocks).body);
    assert!(findings.is_empty(), "{findings:?}");
    assert!(!back.records().rows().is_empty());
    assert_eq!(back.bar(), Bar::Tier3Prime);
}

/// The halves' own touches are on record, and a bar through both keeps them.
/// The file does not say them, so the same union of what was read refuses.
#[test]
fn an_op_that_joins_two_solids_a_file_left_touching_refuses() {
    let bar = at_rest(&block((-0.1, 0.1), (-0.1, 0.1), (-1.0, 1.0)));
    let halves = halves();
    let native = built(op(BooleanOp::Union, &halves, &bar));
    assert_eq!(native.solids().count(), 1);

    let (back, _) = read_back("the halves", &halves);
    let refused = op(BooleanOp::Union, &back, &bar).map(|_| ()).unwrap_err();
    assert!(
        matches!(
            refused,
            BooleanError::JoinedTouchUnsettled {
                operand: Operand::A,
                ..
            }
        ),
        "{refused}"
    );

    // Away from the touches the two stay two, and nothing is asked.
    let far = at_rest(&block((-1.0, 1.0), (-1.0, 1.0), (1.2, 3.0)));
    let cut = built(op(BooleanOp::Subtract, &back, &far));
    assert_eq!(cut.solids().count(), 2);
}
