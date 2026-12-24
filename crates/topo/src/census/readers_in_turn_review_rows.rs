//! **Rows from the review of the readers asked in turn**: whose ends a
//! shared run is recorded between, in every arrangement and with either
//! edge walked backwards, and a body whose census reads its long edges
//! charged over a box and uncharged at a member.

#![allow(clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, holed_block, prism_ops};
use geom_core::k_stats::Bracket;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

/// The run `[0, 4]` on `x̂` shares with `[from, to]`, walked from `from`:
/// its bounds, and what the record says of it.
fn shared(from: f64, to: f64) -> (Option<(f64, f64)>, Vec<(geom_core::Predicate, Sign)>) {
    let span = |p: f64, q: f64| {
        let (p, q) = (Point3::new(p, 0.0, 0.0), Point3::new(q, 0.0, 0.0));
        let along = geom_core::UnitVec3::exact_x();
        Span {
            p0: p,
            dir: if q.x > p.x { along } else { -along },
            along: Along {
                from: 0.0,
                length: (q - p).norm(),
            },
            ends: [p, q],
            points: [None, None],
            produced: 0.0,
            stored: true,
        }
    };
    let band = Band::new(1e-9, 1e-8).expect("a band");
    let bracket = Bracket::open();
    let mut errors = Vec::new();
    let read = collinear_overlap(&span(0.0, 4.0), &span(from, to), band, &mut errors);
    let log = bracket.finish();
    assert!(
        errors.is_empty() && log.escalations.is_empty(),
        "{errors:?}"
    );
    let said = log.verdicts.iter().map(|v| (v.predicate, v.sign));
    let bounds = read.expect("decided").map(|(bounds, _)| bounds);
    (bounds, said.collect())
}

/// **The record says whose end each bound is**, and the bound handed back
/// is that end's: an end of the first edge reads Zero, the second's start
/// Negative and its stop Positive, whichever way the second runs. Red where
/// a bound is recorded as another end's than the one handed back.
#[test]
fn a_shared_run_is_recorded_between_the_ends_that_bound_it() {
    let (own, start, stop) = (Sign::Zero, Sign::Negative, Sign::Positive);
    for (from, to, bounds, begins, ends) in [
        (1.0, 6.0, (1.0, 4.0), start, own),
        (6.0, 1.0, (1.0, 4.0), stop, own),
        (-2.0, 3.0, (0.0, 3.0), own, stop),
        (3.0, -2.0, (0.0, 3.0), own, start),
        (1.0, 3.0, (1.0, 3.0), start, stop),
        (3.0, 1.0, (1.0, 3.0), stop, start),
        (-1.0, 5.0, (0.0, 4.0), own, own),
        (5.0, -1.0, (0.0, 4.0), own, own),
    ] {
        let said = vec![
            (CensusRead::EdgesShareRun.erased(), Sign::Positive),
            (CensusRead::RunStart.erased(), begins),
            (CensusRead::RunStop.erased(), ends),
        ];
        assert_eq!(shared(from, to), (Some(bounds), said), "{from} to {to}");
    }
    for (from, to) in [(4.0, 6.0), (6.0, 4.0), (5.0, 6.0), (-3.0, 0.0)] {
        let said = vec![(CensusRead::EdgesShareRun.erased(), Sign::Zero)];
        assert_eq!(shared(from, to), (None, said), "{from} to {to}");
    }
}

/// A bar `length` long on its long side, its ends mitred, drawn oblique
/// about the origin, so that the boxes of its long edges meet.
fn bar<T: crate::props::AtRestPolicy>(length: T) -> Body<T> {
    let lift = |x: f64| geom_core::test_support::fixture::<T>(x);
    let mut body = Body::<T>::new();
    // A corner's first coordinate is its distance in from the end it is at,
    // negative at the far end.
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (-0.0, 0.0), (-7.0, 1.0), (7.0, 1.0)],
        (0.0, 1.0),
        |x, y, z| {
            let half = length * lift(0.5);
            let end = if x.is_sign_negative() { half } else { -half };
            let along = end + lift(x);
            Point3::new(
                along * lift(0.8) - lift(0.6 * y),
                along * lift(0.6) + lift(0.8 * y),
                lift(z),
            )
        },
        FaceGeometry::Certified,
        Tol::witness(),
    );
    body
}

/// **A bar's whole census records alike over lengths its long edges read
/// charged and at a member they read uncharged** ([`span_charge`]): at
/// `ε = 3·10⁻¹³` the turn is near 760 m, inside the session box. Red where
/// the spans' comparisons stay on the record, under other names at the
/// member than over the box.
#[test]
fn a_long_bars_census_records_alike_over_a_box_that_reads_it_charged() {
    fn census<T: crate::props::AtRestPolicy + Bounds>(
        length: T,
    ) -> (bool, geom_core::k_stats::Recorded) {
        let band = Band::new(3e-13, 3e-12).expect("a fine band");
        let body = bar(length);
        let geo = snapshot(&body);
        let [a, b] = [0, 2].map(|i| &geo.edges[i]);
        let ends = |e: &EdgeGeo<T>| (e.p0, e.p1);
        let noise = on_one_line(a.dir.get(), ends(a), ends(b), T::zero()).noise;
        let bracket = Bracket::open();
        let tol = Tol::witness();
        let found = census_and_certify(
            &body,
            &ContactRecords::default(),
            band,
            tol,
            T::region_lane(),
        );
        assert!(found.is_empty(), "{found:?}");
        (span_charge(noise, band).is_some(), bracket.finish())
    }
    let (at, half) = (759.9, 0.1);
    let (charged, member) = census(at);
    assert!(!charged, "the member reads uncharged");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let ((charged, boxed), _) = geom_core::sym::with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("readers_in_turn_bar"));
        let off = Sym::param_over(symbol, Interval::from_bounds(-half, half), -half, half);
        census(geom_core::test_support::fixture::<Sym<Interval>>(at) + off)
    });
    assert!(charged, "the box reads charged");
    let said = |log: &geom_core::k_stats::Recorded| -> Vec<_> {
        assert!(log.escalations.is_empty(), "{:?}", log.escalations);
        log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect()
    };
    assert_eq!(said(&member), said(&boxed));
}

/// **A brick standing clear in a block's hole shares no interior with the
/// block's top over a box of its place**: the region door leaves the area
/// undecided over the box, where it decides one at the member, and each
/// answers by another reading. Both record the answer alone. Red where the
/// region door's escalation stays beside another reading's answer.
#[test]
fn a_brick_moved_in_a_hole_is_read_clear_over_the_box_as_at_the_member() {
    type Said = Vec<(bool, Vec<(geom_core::Predicate, Sign)>)>;
    // The hole is [1.5, 2.5] by [0.5, 1.5], and the brick is clear of it by
    // eleven zeros of the band at the nearest.
    fn read<T: crate::props::AtRestPolicy>(off: T) -> Said {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let lift = |x: f64| geom_core::test_support::fixture::<T>(x);
        let mut body = holed_block::<T>(4.0, &[2.0], tol);
        let near = 1.5 - 11.0 * tol.eps();
        prism_ops(
            &mut body,
            &[(1.6, near), (1.6, 0.95), (2.2, 0.95), (2.2, near)],
            (0.0, 2.0),
            |x, y, z| Point3::new(lift(x) + off, lift(y), lift(z)),
            FaceGeometry::Certified,
            tol,
        );
        let lane = T::region_lane().expect("a certifying scalar holds a region door");
        let geo = snapshot(&body);
        let door = |x: &FaceGeo<T>, y: &FaceGeo<T>, premise| {
            lane.declared_overlap(&body, x.key, &body, y.key, premise, band)
        };
        let mut said = Said::new();
        let mut balls = FaceBalls::of(&body, band);
        for (i, a) in geo.faces.iter().enumerate() {
            for b in geo.faces.iter().skip(i + 1) {
                let aligned = matches!(
                    door_one(&mut balls, a.key, b.key),
                    DoorOne::One { aligned: true, .. }
                );
                if !aligned || body.solid_of_face(a.key) == body.solid_of_face(b.key) {
                    continue;
                }
                for (x, y) in [(a, b), (b, a)] {
                    let bracket = Bracket::open();
                    let Ok(meet) = aligned_area(&body, &geo, door, x, y, band) else {
                        panic!("the pair's area reads")
                    };
                    let log = bracket.finish();
                    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
                    let verdicts = log.verdicts.iter().map(|v| (v.predicate, v.sign));
                    said.push((meet, verdicts.collect()));
                }
            }
        }
        said
    }
    let half = 0.05;
    let clear = (
        false,
        vec![(CensusRead::SharesInterior.erased(), Sign::Zero)],
    );
    let expected = vec![clear; 4];
    assert_eq!(read(0.0_f64), expected, "at the member");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (boxed, _) = geom_core::sym::with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("readers_in_turn_brick"));
        let off = Sym::param_over(symbol, Interval::from_bounds(-half, half), -half, half);
        read(off)
    });
    assert_eq!(boxed, expected, "over the box");
}
