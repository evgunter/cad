//! **An aligned pair whose shared area does not read is the arm's
//! finding, never "no overlap"** ([`super::planar_face_pairs`]).
//!
//! Two unit cubes beside each other, the second pushed into the first by
//! `d` along `x`: their floors, roofs and the two walls square to `y` lie
//! on one plane each, facing the same way, and share a strip `d` wide.
//! Door 1 decides each of those carriers exactly; whether the strip
//! exists is the region door's to read, and it reads nothing where `d`
//! lies in the band (`f64`) or where `d` is a box holding both signs
//! (`Sym<Interval>`).

#![allow(clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The unit cube, and the unit cube beside it at `x + 1 - d`, as two
/// solids of one body, and the four pairs, one face of each, that lie on
/// one plane facing the same way: the floors, the roofs, and the walls
/// at `y = 0` and at `y = 1` (`SQUARE`'s sides 0 and 2).
pub(super) fn beside<T: crate::props::AtRestPolicy>(
    d: T,
    tol: Tol,
) -> (Body<T>, Vec<(FaceKey, FaceKey)>) {
    let mut body = Body::<T>::new();
    let lift = |x: f64| geom_core::test_support::fixture::<T>(x);
    let first = prism_ops(
        &mut body,
        &SQUARE,
        (0.0, 1.0),
        |x, y, z| Point3::new(lift(x), lift(y), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    let second = prism_ops(
        &mut body,
        &SQUARE,
        (0.0, 1.0),
        |x, y, z| Point3::new(lift(x + 1.0) - d, lift(y), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let aligned = |ops: &crate::test_support_fixtures::PrismOps| {
        [
            ops.bottom.face,
            ops.seed.face,
            ops.sides[0].face,
            ops.sides[2].face,
        ]
    };
    let pairs = aligned(&first).into_iter().zip(aligned(&second)).collect();
    (body, pairs)
}

/// What one fixture says about its aligned pairs: those whose shared
/// area [`same_side_overlap`] does not read, on the carrier Door 1
/// decides; what the arm made of the body; and the census's findings.
struct Read {
    undecided: Vec<(FaceKey, FaceKey)>,
    found: FacePairs,
    findings: Vec<ValidationError>,
}

/// [`Read`] of `body`, its `pairs`, and the census's `cands` and
/// `findings`, which the caller runs at its own scalar.
fn read<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    pairs: &[(FaceKey, FaceKey)],
    band: Band,
    cands: &Candidates,
    findings: Vec<ValidationError>,
) -> Read {
    let lane = T::region_lane().expect("a certifying scalar holds a region door");
    let geo = snapshot(body);
    let undecided = pairs
        .iter()
        .copied()
        .filter(|&(a, b)| {
            let (Some(fa), Some(fb)) = (planar_face(&geo, a), planar_face(&geo, b)) else {
                panic!("the cubes' faces are planar");
            };
            same_side_overlap(
                body,
                &geo,
                |x: &FaceGeo<T>, y: &FaceGeo<T>, premise| {
                    lane.declared_overlap(body, x.key, body, y.key, premise, band)
                },
                fa,
                fb,
                crate::chart_region::CarrierPremise::Decided,
                band,
            )
            .is_err()
        })
        .collect();
    let found = planar_face_pairs(body, &geo, band, Some(lane), cands);
    Read {
        undecided,
        found,
        findings,
    }
}

/// **Which arm reports each pair**: every aligned pair whose area does
/// not read is the face-pair arm's own finding by name, and arm 2 of
/// the backstop refuses the two solids; nothing decides an overlap or
/// clears one. Red if the arm reads the undecided area as no overlap
/// (the pair goes unnamed), or if the fixture stops being undecided.
fn assert_reported(label: &str, r: &Read) {
    assert_eq!(
        r.undecided.len(),
        4,
        "{label}: floors, roofs and the two walls square to y read no shared area: {:?}",
        r.undecided
    );
    assert!(
        r.found.same_side.is_empty(),
        "{label}: an undecided area decides no overlap"
    );
    for &(a, b) in &r.undecided {
        let pair = r
            .found
            .unread
            .iter()
            .copied()
            .find(|p| (p.a, p.b) == (a, b) || (p.a, p.b) == (b, a))
            .unwrap_or_else(|| {
                panic!(
                    "{label}: the arm records {a:?}, {b:?} as unread: {:?}",
                    r.found.unread
                )
            });
        assert_eq!(
            (pair.read, pair.reason),
            (UnreadOf::Area, Undecidable::MayOverlap),
            "{label}: {a:?}, {b:?} is an area that did not read, and may hide an overlap"
        );
        assert!(
            r.findings.contains(&unread_finding(pair)),
            "{label}: the census names {a:?}, {b:?}: {:?}",
            r.findings
        );
    }
    assert!(
        r.findings.iter().any(|f| matches!(
            f,
            ValidationError::CensusUndecidable {
                a: EntityId::Solid(_),
                b: EntityId::Solid(_),
                reason: Undecidable::MayOverlap,
                ..
            }
        )),
        "{label}: arm 2 refuses the two solids: {:?}",
        r.findings
    );
    assert!(
        !r.findings.iter().any(|f| matches!(
            f,
            ValidationError::SameSideInterference { .. }
                | ValidationError::InstanceInterference { .. }
        )),
        "{label}: nothing decides an overlap: {:?}",
        r.findings
    );
}

/// At `f64`, `d` in the middle of the band: the region door escalates
/// on the strip, and the faces' own reading does not reach it.
#[test]
fn an_aligned_pair_whose_strip_is_in_band_is_named_at_f64() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let d = 0.5 * (1.0 + tol.k()) * tol.eps();
    let (body, pairs) = beside::<f64>(d, tol);
    let cands = Candidates::build(
        &body,
        &snapshot(&body),
        band,
        CensusStrategy::Realized,
        None,
    );
    let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
    let findings = census_and_certify(&body, &Default::default(), band, tol, lane);
    assert_reported(
        "f64, d mid band",
        &read(&body, &pairs, band, &cands, findings),
    );
}

/// At `Sym<Interval>`, `d` a box of both signs and wider than the band:
/// some members overlap by more than the band and some stand apart, so
/// the strip reads nothing however the band is set.
#[test]
fn an_aligned_pair_whose_strip_is_a_box_of_both_signs_is_named_at_sym() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let w = 1e-3;
    let ((), _) = geom_core::sym::with_session(budget, || {
        let d = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("same_side_undecided_d")),
            Interval::from_bounds(-w, w),
            -w,
            w,
        );
        let (body, pairs) = beside::<Sym<Interval>>(d, tol);
        let cands = Candidates::build(
            &body,
            &snapshot(&body),
            band,
            CensusStrategy::Realized,
            None,
        );
        let lane = <Sym<Interval> as crate::props::AtRestPolicy>::region_lane();
        let findings = census_and_certify(&body, &Default::default(), band, tol, lane);
        assert_reported(
            "Sym<Interval>, d in [-1e-3, 1e-3]",
            &read(&body, &pairs, band, &cands, findings),
        );
    });
}
