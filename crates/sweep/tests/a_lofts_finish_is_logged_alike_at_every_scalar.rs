//! **A loft's finish logs one record at every scalar.** Four flat walls,
//! each a spline chart whose numbers are exact, meet at right angles, and
//! the finish reads each edge's contact over a reach of `√2`: one number at
//! `f64`, two neighbouring ones at an enclosure. A drive certifies a leaf on
//! equal records, so a question one lane decides is one the others decide.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Point2, Point3, Sym, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};

/// What the finish of the straight loft of a `2 × 1` rectangle, one high,
/// decides: each predicate with its sign, in order.
fn finish_record<T: geom_core::Decide + topo::AtRestPolicy>() -> Vec<String> {
    let tol = Tol::witness();
    let c = T::from_f64;
    let section = || -> Vec<ProfileLoop<T>> {
        let corner = |x: f64, y: f64| (Point2::new(c(x), c(y)), T::zero());
        vec![bulge_loop(vec![
            corner(0.0, 0.0),
            corner(2.0, 0.0),
            corner(2.0, 1.0),
            corner(0.0, 1.0),
        ])]
    };
    let places = [0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), c(z))));
    let body =
        sweep::test_support::loft_body_construction::<T>(&[section(), section()], &places, 1, tol)
            .expect("the loft builds")
            .body;
    let bracket = geom_core::k_stats::Bracket::open();
    let _finished = topo::test_support::finished("the loft", body, tol);
    let log = bracket.finish();
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
    log.verdicts
        .iter()
        .map(|v| format!("{} {:?}", v.predicate, v.sign))
        .collect()
}

/// *Red where* the arm a crossing is levered at is read only over a reach
/// that is one number: at `Interval` every wall's edge is then left
/// undecided, and logs an escalation on its crossing, where `f64` logs the
/// crossing decided.
#[test]
fn a_straight_lofts_finish_logs_alike_at_every_scalar() {
    let at_f64 = finish_record::<f64>();
    assert!(
        at_f64
            .iter()
            .any(|v| v.starts_with(geom_brep::ContactRead::Crossing.key())),
        "the walls' edges are read as crossings"
    );
    let same = |what: &str, got: Vec<String>| {
        let parted = at_f64.iter().zip(&got).position(|(a, b)| a != b);
        assert_eq!(
            parted.map(|at| (at, &at_f64[at], &got[at])),
            None,
            "{what}: the first decision it parts at"
        );
        assert_eq!(at_f64.len(), got.len(), "{what}: one record's length");
    };
    same("Interval", finish_record::<Interval>());
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (boxed, _) = geom_core::sym::with_session(budget, finish_record::<Sym<Interval>>);
    same("Sym<Interval>", boxed);
}

/// **A joint that opens as `v²` closes at its second order, and its finish
/// logs that alone.** Three sections of a rectangle with a vertex in the
/// middle of one side, moved out by nothing, by `middle` and by a fifth of
/// a metre, so the two walls beside it are flush at their strut's start.
/// With the middle section at `v`, a middle of `0.2·v²` turns them as `v²`,
/// where `v` is the loft's own ([`sweep::loft_parameters`]), solved for; one
/// of `0.1` turns them as `v` first. Red where order one's failed reading
/// stays on the log beside order two's answer.
#[test]
fn a_joint_opening_at_its_second_order_logs_no_escalation() {
    use geom_brep::ContactRead::{EndOrder, EndSlope};
    let tol = Tol::witness();
    let places = [0.0, 1.0, 2.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    let sections = |middle: f64| {
        [0.0, middle, 0.2].map(|out| {
            let corner = |x: f64, y: f64| (Point2::new(x, y), 0.0);
            vec![bulge_loop(vec![
                corner(0.0, 0.0),
                corner(1.0, -out),
                corner(2.0, 0.0),
                corner(2.0, 1.0),
                corner(0.0, 1.0),
            ])]
        })
    };
    let at = |middle| sweep::loft_parameters(&sections(middle), &places, 2, tol).unwrap()[1];
    let on_square = (0..40).fold(0.05, |middle, _| 0.2 * at(middle) * at(middle));
    for (middle, slope) in [
        (0.1, geom_core::Sign::Positive),
        (on_square, geom_core::Sign::Zero),
    ] {
        let body =
            sweep::test_support::loft_body_construction::<f64>(&sections(middle), &places, 2, tol)
                .expect("the loft builds")
                .body;
        let bracket = geom_core::k_stats::Bracket::open();
        let _finished = topo::test_support::finished("the loft", body, tol);
        let log = bracket.finish();
        let said = |name: geom_brep::ContactRead| {
            let of = log.verdicts.iter().filter(|v| v.predicate == name.erased());
            of.map(|v| v.sign).collect::<Vec<_>>()
        };
        assert!(
            log.escalations.is_empty(),
            "{middle}: {:?}",
            log.escalations
        );
        assert!(!said(EndOrder).is_empty(), "{middle}: no end is read");
        let slopes = said(EndSlope);
        assert!(slopes.contains(&slope), "{middle}: {slopes:?}");
    }
}
