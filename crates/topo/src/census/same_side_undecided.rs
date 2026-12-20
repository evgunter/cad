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
/// solids of one body.
fn beside<T: crate::props::AtRestPolicy>(d: T, tol: Tol) -> Body<T> {
    let mut body = Body::<T>::new();
    let lift = |x: f64| geom_core::test_support::fixture::<T>(x);
    prism_ops(
        &mut body,
        &SQUARE,
        (0.0, 1.0),
        |x, y, z| Point3::new(lift(x), lift(y), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    prism_ops(
        &mut body,
        &SQUARE,
        (0.0, 1.0),
        |x, y, z| Point3::new(lift(x + 1.0) - d, lift(y), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// What one fixture says about its aligned pairs: each pair Door 1
/// decides on one carrier facing the same way and whose shared area
/// [`same_side_overlap`] does not read; what the arm made of each; and
/// the census's findings over the body.
struct Read {
    undecided: Vec<(FaceKey, FaceKey)>,
    found: FacePairs,
    findings: Vec<ValidationError>,
}

fn read<T: crate::props::AtRestPolicy + Bounds>(body: &Body<T>, band: Band, tol: Tol) -> Read {
    let lane = T::region_lane().expect("a certifying scalar holds a region door");
    let geo = snapshot(body);
    let mut undecided = Vec::new();
    for (i, fa) in geo.faces.iter().enumerate() {
        for fb in &geo.faces[i + 1..] {
            if body.solid_of_face(fa.key) == body.solid_of_face(fb.key) {
                continue;
            }
            let Ok(Ok(Some(one))) =
                crate::boolean::carrier_pair_decided(body, fa.key, body, fb.key, band)
                    .map(|reading| reading.map(|verdict| verdict.one()))
            else {
                continue;
            };
            if !one.aligned() {
                continue;
            }
            let overlap = same_side_overlap(
                body,
                &geo,
                |x: &FaceGeo<T>, y: &FaceGeo<T>, premise| {
                    lane.declared_overlap(body, x.key, body, y.key, premise, band)
                },
                fa,
                fb,
                crate::chart_region::CarrierPremise::Decided,
                band,
            );
            if overlap.is_err() {
                undecided.push((fa.key, fb.key));
            }
        }
    }
    let cands = Candidates::build(body, &geo, band, CensusStrategy::Realized, None);
    let found = planar_face_pairs(body, &geo, band, Some(lane), &cands);
    let findings = census_and_certify(body, &ContactRecords::default(), band, tol, Some(lane));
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
        let pair = UnreadPair {
            a,
            b,
            reason: Undecidable::MayOverlap,
            read: UnreadOf::Area,
        };
        assert!(
            r.found.unread.contains(&pair),
            "{label}: the arm records {a:?}, {b:?} as unread: {:?}",
            r.found.unread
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
    let body = beside::<f64>(d, tol);
    assert_reported("f64, d mid band", &read(&body, band, tol));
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
        let body = beside::<Sym<Interval>>(d, tol);
        assert_reported("Sym<Interval>, d in [-1e-3, 1e-3]", &read(&body, band, tol));
    });
}
