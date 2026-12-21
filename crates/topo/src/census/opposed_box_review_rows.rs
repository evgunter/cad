//! **Opposed walls over a box: the review's probes** of
//! [`super::in_band_reading`]. Door 1's undecided reading is in band only
//! where no member of the box reaches the band's edge
//! ([`geom_core::ladder::within_band`]). Each row builds a body over a
//! box at the symbolic scalar and reads the face-pair arm's unread pairs
//! and the census's findings. Red where a box some of whose members sink
//! one solid into the other past the band reads `ThinInBand`, or where a
//! box every member of which stays inside the band reads anything else.

#![allow(clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, holed_block, prism_ops,
};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

type S = Sym<Interval>;

/// A box `[lo, hi]` over a fresh symbol.
fn boxed(symbol: &str, lo: f64, hi: f64) -> S {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(symbol)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// The census's findings and the face-pair arm's unread pairs over the
/// body `build` makes inside a symbolic session.
fn read_over(build: impl FnOnce() -> Body<S>) -> (Vec<ValidationError>, Vec<UnreadPair>) {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (read, _) = geom_core::sym::with_session(budget, || {
        let body = build();
        let geo = snapshot(&body);
        let cands = Candidates::build(&body, &geo, band, CensusStrategy::Realized, None);
        let lane = <S as crate::props::AtRestPolicy>::region_lane();
        let found = planar_face_pairs(&body, &geo, band, lane, &cands);
        let findings = census_and_certify(&body, &Default::default(), band, tol, lane);
        (findings, found.unread)
    });
    read
}

/// The witness band.
fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

/// The unit cube and a brick `[1, 2] × y × [¼, ¾]` whose every point
/// `(x, y, z)` is moved by `shift(x, y, z)` along `-x`.
fn cube_and_brick(y: (f64, f64), shift: impl Fn(f64, f64, f64) -> S) -> Body<S> {
    let tol = Tol::witness();
    let mut body = Body::<S>::new();
    let lift = |v: f64| geom_core::test_support::fixture::<S>(v);
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        |x, y, z| Point3::new(lift(x), lift(y), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    prism_ops(
        &mut body,
        &[(0.0, y.0), (1.0, y.0), (1.0, y.1), (0.0, y.1)],
        (0.25, 0.75),
        |x, y, z| Point3::new(lift(x + 1.0) - shift(x, y, z), lift(y), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// Whether some finding says the census cannot clear an overlap.
fn may_overlap(findings: &[ValidationError]) -> bool {
    findings.iter().any(|f| {
        matches!(
            f,
            ValidationError::CensusUndecidable {
                reason: Undecidable::MayOverlap,
                ..
            }
        )
    })
}

/// Whether some pair Door 1 left unread on its carriers reads thin.
fn thin_carrier(unread: &[UnreadPair]) -> bool {
    unread
        .iter()
        .any(|p| p.read == UnreadOf::Carrier && p.reason == Undecidable::ThinInBand)
}

/// A wide box: the body is refused, some finding may overlap, and no
/// carrier pair is thin.
fn assert_wide(label: &str, (findings, unread): &(Vec<ValidationError>, Vec<UnreadPair>)) {
    assert!(
        may_overlap(findings),
        "{label}: members overlap past the band, and no finding may overlap: {findings:?}"
    );
    assert!(
        !thin_carrier(unread),
        "{label}: a carrier pair over a box wider than the band reads thin: {unread:?}"
    );
}

/// **A one-sided box inside the band stays thin; one past it may
/// overlap.** `d` over `[0, w]`: every member sinks the brick into the
/// cube, by at most `w`. Red where the verdict reads the near end, where
/// every undecided opposed pair reads in band, and where every one reads
/// `MayOverlap`. A box wide on the gap side alone (`d` over `[-3e,
/// e/2]`) reads `MayOverlap` though no member sinks the brick past the
/// band: the offset is a magnitude, and this row pins that as it is.
#[test]
fn a_one_sided_sinking_box_is_thin_inside_the_edge_and_may_overlap_past_it() {
    let e = band().escalate();
    let inside = read_over(|| {
        let d = boxed("opp_review_one_sided_in", 0.0, 0.9 * e);
        cube_and_brick((0.25, 0.75), move |_, _, _| d)
    });
    assert!(
        matches!(
            inside.1[..],
            [UnreadPair {
                reason: Undecidable::ThinInBand,
                read: UnreadOf::Carrier,
                ..
            }]
        ),
        "every member sinks the brick less than the band: {inside:?}"
    );
    let past = read_over(|| {
        let d = boxed("opp_review_one_sided_past", 0.0, 3.0 * e);
        cube_and_brick((0.25, 0.75), move |_, _, _| d)
    });
    assert_wide("one-sided past the edge", &past);
    let parting = read_over(|| {
        let d = boxed("opp_review_one_sided_parting", -3.0 * e, 0.5 * e);
        cube_and_brick((0.25, 0.75), move |_, _, _| d)
    });
    assert_wide("wide on the gap side alone", &parting);
}

/// **A box whose sinking end stands at the band's edge may overlap.**
/// `d` over `[-e/2, e]`, `e` the escalation edge. Red where the verdict
/// reads the box's near end (zero, for a straddle) instead of its far
/// one, or reads every undecided opposed pair in band. The offset's
/// enclosure rounds past `e`, so `<=` for `<` at the edge is the
/// geom-core table's to catch, not this row's.
#[test]
fn a_box_whose_sinking_end_is_the_edge_may_overlap() {
    let e = band().escalate();
    let at = read_over(|| {
        let d = boxed("opp_review_edge", -0.5 * e, e);
        cube_and_brick((0.25, 0.75), move |_, _, _| d)
    });
    assert_wide("sinking end at the edge", &at);
}

/// **Tilted walls over a box may overlap.** The brick sheared about its
/// wall's middle, `x ↦ x - t (z - ½)`, `t` a box of both signs a
/// thousandth wide: members tilt the wall into the cube by a quarter of
/// that. Door 1 escalates on the walls' parallelism before it reads an
/// offset, so this row is red where an escalated Door 1 reads thin, not
/// under any change to the offset's verdict.
#[test]
fn tilted_walls_over_a_box_may_overlap() {
    let read = read_over(|| {
        let t = boxed("opp_review_tilt", -1e-3, 1e-3);
        let lift = |v: f64| geom_core::test_support::fixture::<S>(v);
        cube_and_brick((0.25, 0.75), move |_, _, z| t * (lift(z) - lift(0.5)))
    });
    assert_wide("tilted walls", &read);
}

/// **Unequal walls over the review's hundredth box may overlap.** The
/// brick wider than the cube in `y`, so the walls share part of each.
#[test]
fn unequal_walls_over_a_hundredth_box_may_overlap() {
    let read = read_over(|| {
        let d = boxed("opp_review_unequal", -1e-2, 1e-2);
        cube_and_brick((-0.5, 1.5), move |_, _, _| d)
    });
    assert_wide("unequal walls", &read);
}

/// **A brick's wall against a through-hole's rim, over the review's
/// hundredth box, may overlap.** The block of
/// [`holed_block`] with its hole `[1.5, 2.5] × [0.5, 1.5]`, and a brick
/// `[1.7, 2.5 + d] × [¾, 1¼] × [½, 1½]` in it: its `+x` wall on the
/// rim's carrier, opposed.
#[test]
fn a_wall_against_a_holes_rim_over_a_hundredth_box_may_overlap() {
    let read = read_over(|| {
        let tol = Tol::witness();
        let d = boxed("opp_review_rim", -1e-2, 1e-2);
        let lift = |v: f64| geom_core::test_support::fixture::<S>(v);
        let mut body = holed_block::<S>(4.0, &[2.0], tol);
        prism_ops(
            &mut body,
            &[(1.7, 0.75), (2.5, 0.75), (2.5, 1.25), (1.7, 1.25)],
            (0.5, 1.5),
            |px, py, pz| {
                let x = if px > 2.0 { lift(px) + d } else { lift(px) };
                Point3::new(x, lift(py), lift(pz))
            },
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        body
    });
    assert_wide("wall against a hole's rim", &read);
}

/// **Aligned tops over a box wider than the band, sharing area.** The
/// unit cube and a brick `[½, 1½] × [¼, ¾] × [0, 1 - d]`, `d` over
/// `[-1e-2, 1e-2]`: the two tops face `+z` on one carrier to the box,
/// sharing `[½, 1] × [¼, ¾]`, and the brick lies half inside the cube.
/// Every member overlaps, and some finding may overlap. Red where the
/// arm reads a wide aligned pair thin. It does not go red with the
/// aligned gate of [`in_band_reading`] reverted alone: the region door
/// refuses this pair over the box, and [`aligned_unread`] answers
/// either way.
#[test]
fn aligned_tops_over_a_wide_box_sharing_area_may_overlap() {
    let read = read_over(|| {
        let tol = Tol::witness();
        let d = boxed("opp_review_aligned_tops", -1e-2, 1e-2);
        let lift = |v: f64| geom_core::test_support::fixture::<S>(v);
        let mut body = Body::<S>::new();
        prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            (0.0, 1.0),
            |x, y, z| Point3::new(lift(x), lift(y), lift(z)),
            FaceGeometry::Certified,
            tol,
        );
        prism_ops(
            &mut body,
            &[(0.5, 0.25), (1.5, 0.25), (1.5, 0.75), (0.5, 0.75)],
            (0.0, 1.0),
            |x, y, z| {
                let z = if z > 0.5 { lift(z) - d } else { lift(z) };
                Point3::new(lift(x), lift(y), z)
            },
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        body
    });
    assert_wide("aligned tops sharing area", &read);
}
