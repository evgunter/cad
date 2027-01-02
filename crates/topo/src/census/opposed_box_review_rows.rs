//! **Opposed walls over a box: the review's probes** of
//! [`super::undecided_carriers`]. An opposed pair Door 1 leaves undecided
//! is thin only where no corner of one face sinks into the other's solid
//! past the band's edge ([`super::opposed_sink`]). Each row builds a body over a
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
        let found = planar_face_pairs(&body, &geo, band, lane, &cands.whole());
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
/// overlap; one wide on the gap side alone stays thin.** `d` over
/// `[0, w]`: every member sinks the brick into the cube, by at most `w`.
/// `d` over `[-3e, e/2]`: members part the two by up to three bands, and
/// none sinks the brick past half of one. Red where the verdict reads the
/// near end, reads the offset's magnitude rather than the sinking side,
/// reads every undecided opposed pair in band, or reads every one
/// `MayOverlap`.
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
    assert!(
        matches!(
            parting.1[..],
            [UnreadPair {
                reason: Undecidable::ThinInBand,
                read: UnreadOf::Carrier,
                ..
            }]
        ),
        "wide on the gap side alone: no member sinks the brick past the band: {parting:?}"
    );
    assert!(
        !may_overlap(&parting.0),
        "wide on the gap side alone: nothing may overlap: {:?}",
        parting.0
    );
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
    assert!(
        read.1
            .iter()
            .any(|p| p.read == UnreadOf::Spread && p.reason == Undecidable::MayOverlap),
        "tilted walls: the escalated pair's finding names the box's span: {:?}",
        read.1
    );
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
/// arm reads a wide aligned pair thin. The region door refuses this pair
/// over the box, as its carrier gate refuses every pair whose standoff
/// spans past the band, and [`aligned_unread`] answers.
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
    assert!(
        read.1
            .iter()
            .any(|p| p.read == UnreadOf::Spread && p.reason == Undecidable::MayOverlap),
        "aligned tops: the pair's finding names the box's span: {:?}",
        read.1
    );
}

/// **Aligned tops over a wide box that share no area read thin, and
/// name the span.** The unit cube and a brick `[1, 2] × [¼, ¾] × [0, 1 -
/// d]` beside it, `d` over `[-1e-2, 1e-2]`: the tops face `+z` over a
/// box wider than the band and meet only along `x = 1`, so whatever they
/// share is no thicker than the band. The pair is `ThinInBand`, and its
/// words name the box's span, not the tolerance. Red where a wide aligned
/// pair is read in band, or read `MayOverlap` though it shares no area.
#[test]
fn aligned_tops_over_a_wide_box_sharing_no_area_read_thin_and_name_the_span() {
    let read = read_over(|| {
        let tol = Tol::witness();
        let d = boxed("opp_review_aligned_beside", -1e-2, 1e-2);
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
            &[(1.0, 0.25), (2.0, 0.25), (2.0, 0.75), (1.0, 0.75)],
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
    let tops = read
        .1
        .iter()
        .find(|p| p.read == UnreadOf::Spread)
        .unwrap_or_else(|| panic!("the tops are unread over the box's span: {:?}", read.1));
    assert_eq!(
        tops.reason,
        Undecidable::ThinInBand,
        "the tops share no area: {tops:?}"
    );
    assert!(
        read.0.iter().all(|f| !matches!(
            f,
            ValidationError::CensusUndecidable { what, .. } if what.contains("is within the tolerance band")
        )),
        "no finding says the box lies within the band: {:?}",
        read.0
    );
}

/// **A corner sinking past the band, under walls in band, may overlap.**
/// The brick moved `d` into the cube and sheared about its wall's middle,
/// `x ↦ x - d - t (z - ½)`: `d` a box of both signs reaching `0.99 e`, `t`
/// a box of both signs half the zero edge wide, so Door 1 reads the walls'
/// tilt zero and their offset undecided, while the deepest member sinks a
/// corner `0.99 e + t/4` past the band's edge: the box may overlap. At
/// `f64`, that member: the corner is decided sunk past the band, so each
/// wall is parted from the other's plane and the census decides the
/// overlap, a vertex inside the other solid and two edges piercing its
/// wall, which is stronger than may. Red where the pair is read thin off
/// Door 1's offset at the wall's middle, which does not see the tilt's
/// lever to the corner, or where the member's overlap goes unreported.
#[test]
fn a_corner_sinking_past_the_band_under_walls_in_band_may_overlap() {
    let (e, z) = (band().escalate(), band().zero());
    let (dw, tw) = (0.99 * e, 0.5 * z);
    let boxed_read = read_over(|| {
        let d = boxed("opp_review_corner_d", -dw, dw);
        let t = boxed("opp_review_corner_t", -tw, tw);
        let lift = |v: f64| geom_core::test_support::fixture::<S>(v);
        cube_and_brick((0.25, 0.75), move |_, _, pz| d + t * (lift(pz) - lift(0.5)))
    });
    assert_wide("a corner over the box", &boxed_read);
    let tol = Tol::witness();
    let member = {
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            (0.0, 1.0),
            Point3::new,
            FaceGeometry::Certified,
            tol,
        );
        prism_ops(
            &mut body,
            &[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75)],
            (0.25, 0.75),
            |x, y, pz| Point3::new(x + 1.0 - dw - tw * (pz - 0.5), y, pz),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        body
    };
    // At f64 each wall holds a corner decided past the band from the
    // other's plane (the brick's sinks 0.99e + z/8, just past e), so the
    // two carriers answer for the area the walls share and the planar arm
    // leaves the pair to the sweeps. They decide what the pair's finding
    // only said may be: a vertex of the brick inside the cube's material,
    // and its edges piercing the cube's wall.
    let unread = unread_of(&member);
    assert!(unread.is_empty(), "f64: each wall is parted: {unread:?}");
    let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
    let findings = census_and_certify(&member, &Default::default(), band(), tol, lane);
    let pierces = findings
        .iter()
        .filter(|f| {
            matches!(
                f,
                ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFacePierce { .. },
                    ..
                }
            )
        })
        .count();
    assert!(
        pierces == 2
            && findings
                .iter()
                .any(|f| matches!(f, ValidationError::InstanceInterference { .. })),
        "f64, the deepest member: a vertex of the brick decided inside the cube, two edges \
         piercing its wall: {findings:?}"
    );
}

/// **One face sunk past the band, the other inside it: thin.** At `f64`,
/// the brick moved `d` into the cube and sheared about its wall's middle
/// by `t`, half the zero edge, with `d = e - z/5`: the cube's wall,
/// read against the brick's plane, reaches it at its corners `d + t/2`
/// deep, decided past the edge, while the brick's own corners sink
/// `d + t/4`, inside the band. Over the area the two share, the brick's
/// corners bound the depth, so the pair hides nothing thicker than the
/// band and is `ThinInBand`. Red where the first face's cause wins over a
/// face that reads shallow.
#[test]
fn a_face_inside_the_band_reads_thin_beside_one_sunk_past_it() {
    let (e, z) = (band().escalate(), band().zero());
    let (d, t) = (e - 0.2 * z, 0.5 * z);
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    prism_ops(
        &mut body,
        &[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75)],
        (0.25, 0.75),
        |x, y, pz| Point3::new(x + 1.0 - d - t * (pz - 0.5), y, pz),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let geo = snapshot(&body);
    let cands = Candidates::build(&body, &geo, band(), CensusStrategy::Realized, None);
    let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
    let unread = planar_face_pairs(&body, &geo, band(), lane, &cands.whole()).unread;
    assert!(
        matches!(
            unread[..],
            [UnreadPair {
                reason: Undecidable::ThinInBand,
                read: UnreadOf::Carrier,
                ..
            }]
        ),
        "the brick's corners sink inside the band: the walls' pair is thin: {unread:?}"
    );
}

/// Two prisms in one body at `f64`: the unit cube, and `profile`
/// extruded over `z` and placed by `map`, every face described as the
/// intersection of its neighbours.
fn cube_and(
    profile: &[(f64, f64)],
    z: (f64, f64),
    map: impl Fn(f64, f64, f64) -> Point3<f64>,
) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    prism_ops(&mut body, profile, z, map, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    body
}

/// The planar arm's unread pairs over `body` at `f64`.
fn unread_of(body: &Body<f64>) -> Vec<UnreadPair> {
    let geo = snapshot(body);
    let cands = Candidates::build(body, &geo, band(), CensusStrategy::Realized, None);
    let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
    let pairs = PairCandidates {
        all: &cands,
        reads: PairScope::Every,
    };
    planar_face_pairs(body, &geo, band(), lane, &pairs).unread
}

/// **Two carriers answer for the shared area where each face is parted,
/// and these good bodies gain no finding.** Each pair below is two
/// carriers, and each face of it holds a point decided past the band
/// from the other's carrier, so the planar arm leaves it to the sweeps,
/// as it did: a wedge resting on the cube's top by an edge; a plank
/// tilted 10° about its own edge on the cube's top, crossing it; walls
/// standing `2e` apart; and a second cube meeting the first at a face,
/// for its perpendicular pairs (its flush walls are one carrier). Red
/// where every two-carrier pair is read on a face's own reading, as the
/// wedge and the plank then read thin.
#[test]
fn good_bodies_whose_two_carriers_are_each_parted_gain_no_finding() {
    let e = band().escalate();
    let (s, c) = 10.0_f64.to_radians().sin_cos();
    let bodies: [(&str, Body<f64>); 4] = [
        (
            "a wedge resting on the top by an edge",
            cube_and(
                &[(0.5, 0.0), (0.8, 0.5), (0.2, 0.5)],
                (-0.75, -0.25),
                |x, y, z| Point3::new(x, -z, 1.0 + y),
            ),
        ),
        (
            "a plank tilted 10° about its edge on the top, crossing it",
            cube_and(
                &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.2), (0.0, 0.2)],
                (-1.5, 0.5),
                |u, h, z| Point3::new(0.2 + u * c - h * s, -z, 1.0 + u * s + h * c),
            ),
        ),
        (
            "walls 2e apart",
            cube_and(
                &[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75)],
                (0.25, 0.75),
                |x, y, z| Point3::new(x + 1.0 + 2.0 * e, y, z),
            ),
        ),
        (
            "two cubes meeting at a face",
            cube_and(
                &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                (0.0, 1.0),
                |x, y, z| Point3::new(x + 1.0, y, z),
            ),
        ),
    ];
    for (name, body) in &bodies {
        let unread = unread_of(body);
        assert!(unread.is_empty(), "{name}: no unread pair: {unread:?}");
    }
}
