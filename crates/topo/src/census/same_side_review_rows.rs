//! **What the aligned face-pair arm owes a pair whose shared area it
//! reads, and one it does not** ([`super::planar_face_pairs`]): rows from
//! the review of the undecided reading.
//!
//! - A definite reading stands as it stood: no shared area records
//!   nothing, a shared area is the overlap.
//! - An area that does not read is the pair's finding whether or not a
//!   touch of its cells escalates. Two bodies hold such a pair with no
//!   escalation: a brick standing clear in a block's through hole with
//!   its top in the block's top plane, and a plug filling the hole
//!   exactly.
//! - A pair of opposed walls a box wider than the band parts or sinks
//!   into each other may hide an overlap.
//! - Two faces apart by more than the band share no area, at any
//!   distance past it; and over a box the separation answers only where
//!   every member is apart.

#![allow(clippy::expect_used, clippy::panic)]

use super::same_side_undecided::beside;
use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, brick, describe_as_intersections, holed_block, prism_ops,
};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

/// How [`same_side_overlap`] read one aligned pair.
type Reading = Result<bool, String>;

/// Every pair of planar faces of two solids of `body` that Door 1
/// decides on one carrier facing the same way, with the reading of the
/// area they share.
fn aligned_pairs<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    band: Band,
) -> Vec<(FaceKey, FaceKey, Reading)> {
    let lane = T::region_lane().expect("a certifying scalar holds a region door");
    let geo = snapshot(body);
    let mut out = Vec::new();
    let mut balls = FaceBalls::of(body, band);
    for (i, fa) in geo.faces.iter().enumerate() {
        for fb in geo.faces.iter().skip(i + 1) {
            if body.solid_of_face(fa.key) == body.solid_of_face(fb.key) {
                continue;
            }
            let DoorOne::One { aligned: true, .. } = door_one(&mut balls, fa.key, fb.key) else {
                continue;
            };
            let read = same_side_overlap(
                body,
                &geo,
                |x: &FaceGeo<T>, y: &FaceGeo<T>, premise| {
                    lane.declared_overlap(body, x.key, body, y.key, premise, band)
                },
                fa,
                fb,
                crate::chart_region::CarrierPremise::Decided(crate::Facing::Same),
                band,
            )
            .map_err(|unread| match unread {
                SameSideUnread::Region(cause) => format!("the region door: {cause:?}"),
                SameSideUnread::Interiors(cause) => format!("the faces' reading: {cause:?}"),
            });
            out.push((fa.key, fb.key, read));
        }
    }
    out
}

/// The census's findings over a body, at its scalar's region door: a
/// macro, so each row names its scalar and no bound is spelled here.
macro_rules! census {
    ($body:expr, $tol:expr, $band:expr) => {{
        let body = $body;
        census_and_certify(body, &Default::default(), $band, $tol, lane_of(body))
    }};
}

/// The region door of `body`'s scalar.
fn lane_of<T: crate::props::AtRestPolicy>(_: &Body<T>) -> Option<T::RegionLane> {
    T::region_lane()
}

/// Whether a finding names the face pair `a`, `b` as one it could not
/// read.
fn names(findings: &[ValidationError], a: FaceKey, b: FaceKey) -> bool {
    findings.iter().any(|f| {
        matches!(
            *f,
            ValidationError::CensusUndecidable {
                a: EntityId::Face(x),
                b: EntityId::Face(y),
                ..
            } if (x, y) == (a, b) || (x, y) == (b, a)
        )
    })
}

/// The block `[0, 4] × [0, 2] × [0, 2]` with the square hole
/// `[1.5, 2.5] × [0.5, 1.5]` through it, and a brick beside it in one
/// body.
fn block_and_brick(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> Body<f64> {
    let mut body = holed_block::<f64>(4.0, &[2.0], tol);
    describe_as_intersections(&mut body, tol);
    crate::instance::graft_disjoint(&mut body, &brick::<f64>(x, y, z, tol))
        .expect("the brick grafts beside the block");
    body
}

/// Each aligned pair of `body` shares no area, and the arm owes it one
/// of three outcomes: the reading says so; the region door's reading
/// does not, and the faces' own reading decides they share none
/// ([`face_interiors_meet`]) or the census's separation reading proves
/// the two faces apart, so nothing names them; or the pair is the
/// census's finding by name. Returns the census's findings. Red where a
/// pair's area does not read, neither reading decides it, and nothing
/// names the pair.
fn assert_read_or_named(
    label: &str,
    body: &Body<f64>,
    tol: Tol,
    at_least: usize,
) -> Vec<ValidationError> {
    let band = Band::linear(tol).expect("the witness band");
    let pairs = aligned_pairs(body, band);
    assert!(
        pairs.len() >= at_least,
        "{label}: the fixture holds its aligned pairs: {pairs:?}"
    );
    let findings = census!(body, tol, band);
    for (a, b, read) in pairs {
        match read {
            Ok(false) => {}
            Ok(true) => panic!("{label}: {a:?}, {b:?} share no area, and read an overlap"),
            Err(_)
                if face_interiors_meet(body, &snapshot(body), a, b, Facing::Same, band)
                    == Ok(false)
                    || faces_apart((body, a), (body, b), &[], sweep_pad(band), band) =>
            {
                assert!(
                    !names(&findings, a, b),
                    "{label}: {a:?}, {b:?} share no interior, and a finding names them: \
                     {findings:?}"
                );
            }
            Err(why) => assert!(
                names(&findings, a, b),
                "{label}: {a:?}, {b:?} read no area ({why}) and no finding names the pair: \
                 {findings:?}"
            ),
        }
    }
    findings
}

/// **A brick standing clear in a block's hole, its top in the block's
/// top plane.** The two tops lie on one plane facing the same way and
/// share no area: the brick's is inside the hole, a quarter clear of its
/// rim. No cell of one is near a cell of the other, so no sweep
/// escalates.
///
/// The region door escalates on the pair, which asks it for an area
/// that is exactly zero; the two faces are a quarter apart, so the
/// census's separation reading answers it, and the body, honest, reads
/// clean.
///
/// Red on PR 9693's head `b27eb98244` and on its merge base: the arm
/// recorded the pair unread and the census returned no finding at all.
/// The row first asked for the pair to be named; it reads apart since
/// the arm decides a pair the separation proves apart before naming it.
#[test]
fn a_brick_clear_in_a_hole_reads_no_overlap_or_is_named() {
    let tol = Tol::witness();
    let body = block_and_brick((1.75, 2.25), (0.75, 1.25), (1.0, 2.0), tol);
    let findings = assert_read_or_named("a brick clear in the hole", &body, tol, 1);
    assert!(
        findings.is_empty(),
        "a brick clear in the hole: nothing is refused: {findings:?}"
    );
}

/// **A plug filling a block's hole exactly.** Its top and bottom lie in
/// the block's, facing the same way, and fill the hole: each pair shares
/// the hole's rim and no area. Every touch of their cells decides (a
/// rest of the plug's walls on the hole's), so no sweep escalates.
///
/// Red on PR 9693's head `b27eb98244` and on its merge base: the region
/// door escalates on both pairs, the arm records them unread, and the
/// census names neither (it reports the four wall rests and refuses the
/// two solids on their corners).
///
/// The region door's escalation is its area gate's rejection of a Zero
/// it decided less the hole, a deduction and not a reading in the band:
/// the faces' own reading decides each pair shares no interior, so
/// neither is named, and the body is named by the census's other
/// findings: arm 2's refusal of the two solids on their corners. (The
/// row first asked for the pairs to be named; the second fix list asks
/// that the deduction not read as a meeting in the band.)
#[test]
fn a_plug_filling_a_hole_reads_no_overlap_or_is_named() {
    let tol = Tol::witness();
    let body = block_and_brick((1.5, 2.5), (0.5, 1.5), (0.0, 2.0), tol);
    let findings = assert_read_or_named("a plug filling the hole", &body, tol, 2);
    assert!(
        findings.iter().any(|f| matches!(
            f,
            ValidationError::CensusUndecidable {
                a: EntityId::Solid(_),
                b: EntityId::Solid(_),
                reason: Undecidable::MayOverlap,
                ..
            }
        )),
        "a plug filling the hole: arm 2 refuses the two solids: {findings:?}"
    );
}

/// **A definite reading stands as it stood.** Two unit cubes beside each
/// other: flush (`d = 0`), their four aligned pairs share an edge and no
/// area, so the arm records nothing of them and no finding names them;
/// a quarter into each other, the four share a strip, so each is an
/// overlap and none is unread.
///
/// Red if the arm records a pair whose reading is `Ok(false)` as unread
/// or as an overlap, or a pair whose reading is `Ok(true)` as unread.
#[test]
fn an_aligned_pair_whose_area_reads_is_recorded_as_it_read() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
    for (d, overlap) in [(0.0, false), (0.25, true)] {
        let (body, pairs) = beside::<f64>(d, tol);
        let geo = snapshot(&body);
        let cands = Candidates::build(&body, &geo, band, CensusStrategy::Realized, None);
        let read = aligned_pairs(&body, band);
        for &(a, b) in &pairs {
            assert!(
                read.iter().any(
                    |(x, y, r)| ((*x, *y) == (a, b) || (*x, *y) == (b, a)) && *r == Ok(overlap)
                ),
                "d = {d}: {a:?}, {b:?} reads {overlap}: {read:?}"
            );
        }
        let found = planar_face_pairs(&body, &geo, band, lane, &cands);
        assert_eq!(
            found.same_side.len(),
            if overlap { 4 } else { 0 },
            "d = {d}: the overlaps the arm decides"
        );
        assert!(
            found
                .unread
                .iter()
                .all(|p| !matches!(p.read, UnreadOf::Area(_))),
            "d = {d}: an area that read is no unread pair: {:?}",
            found.unread
        );
        let findings = census!(&body, tol, band);
        for &(a, b) in &pairs {
            assert!(
                !names(&findings, a, b),
                "d = {d}: no finding calls {a:?}, {b:?} unread: {findings:?}"
            );
        }
        assert_eq!(
            findings
                .iter()
                .any(|f| matches!(f, ValidationError::SameSideInterference { .. })),
            overlap,
            "d = {d}: the overlap is the census's finding exactly where the strip is: \
             {findings:?}"
        );
    }
}

/// **An aligned pair whose strip is a box inside the zero band hides no
/// overlap.** The cubes of [`beside`] at the symbolic scalar, `d` a box
/// of both signs no wider than the band's zero: the strip's reading does
/// not decide, and every member's strip is thinner than the band, so
/// each pair's finding is the thin one ([`aligned_unread`]).
///
/// Red if the arm gives an unread area `MayOverlap` whatever the two
/// share (the reason read off no slab).
#[test]
fn an_aligned_pair_whose_strip_is_a_box_inside_the_zero_band_is_thin_at_sym() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let w = band.zero();
    let ((), _) = geom_core::sym::with_session(budget, || {
        let d = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("same_side_review_thin_d")),
            Interval::from_bounds(-w, w),
            -w,
            w,
        );
        let (body, pairs) = beside::<Sym<Interval>>(d, tol);
        let geo = snapshot(&body);
        let cands = Candidates::build(&body, &geo, band, CensusStrategy::Realized, None);
        let lane = <Sym<Interval> as crate::props::AtRestPolicy>::region_lane();
        let found = planar_face_pairs(&body, &geo, band, lane, &cands);
        let findings = census!(&body, tol, band);
        for (a, b) in pairs {
            let pair = found
                .unread
                .iter()
                .find(|p| (p.a, p.b) == (a, b) || (p.a, p.b) == (b, a))
                .unwrap_or_else(|| panic!("{a:?}, {b:?} is unread: {:?}", found.unread));
            assert_eq!(
                (&pair.read, pair.reason),
                (
                    &UnreadOf::Area(AreaUnread::Meeting),
                    Undecidable::ThinInBand
                ),
                "{a:?}, {b:?} shares no slab wider than the band"
            );
            assert!(
                findings.contains(&unread_finding(pair)),
                "the census names {a:?}, {b:?} with the thin text: {findings:?}"
            );
        }
    });
}

/// The unit cube and a brick `[1 - d, 2 - d] × [¼, ¾] × [¼, ¾]` against
/// its wall `x = 1`: the two walls square to `x` are the one pair on one
/// carrier, opposed.
fn against_the_wall<T: crate::props::AtRestPolicy>(d: T, tol: Tol) -> Body<T> {
    let mut body = Body::<T>::new();
    let lift = |x: f64| geom_core::test_support::fixture::<T>(x);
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
        &[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75)],
        (0.25, 0.75),
        |x, y, z| Point3::new(lift(x + 1.0) - d, lift(y), lift(z)),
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

/// **Opposed walls in the band hide no overlap; opposed walls over a box
/// wider than the band may.** At `f64`, the brick `d` into the cube with
/// `d` in the middle of the band: the walls' pair is the one finding,
/// thin. At the symbolic scalar, `d` a box of both signs a thousandth
/// wide: members of the box sink the brick a thousandth into the cube,
/// far past the band, so some finding owes `MayOverlap`.
#[test]
fn opposed_walls_over_a_box_wider_than_the_band_may_overlap() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let mid = 0.5 * (band.zero() + band.escalate());
    let plain = census!(&against_the_wall::<f64>(mid, tol), tol, band);
    assert!(
        matches!(
            plain[..],
            [ValidationError::CensusUndecidable {
                a: EntityId::Face(_),
                b: EntityId::Face(_),
                reason: Undecidable::ThinInBand,
                ..
            }]
        ),
        "f64, d mid band: the walls' pair, thin, is the one finding: {plain:?}"
    );
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let w = 1e-3;
    let ((), _) = geom_core::sym::with_session(budget, || {
        let d = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("same_side_review_wall_d")),
            Interval::from_bounds(-w, w),
            -w,
            w,
        );
        let boxed = census!(&against_the_wall::<Sym<Interval>>(d, tol), tol, band);
        assert!(
            may_overlap(&boxed),
            "Sym<Interval>, d in [-1e-3, 1e-3]: members sink the brick a thousandth into the \
             cube, and no finding says the two may overlap: {boxed:?}"
        );
    });
}

/// [`against_the_wall`] at the symbolic scalar, `d` a box of both signs
/// `w` wide either way: the census's findings, and the unread pairs the
/// face-pair arm found, whose reasons are the ones arm 2's material probe
/// reads its exemptions off ([`answered_in_band`]).
fn walls_over_a_box(w: f64, symbol: &str) -> (Vec<ValidationError>, Vec<UnreadPair>) {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (read, _) = geom_core::sym::with_session(budget, || {
        let d = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id(symbol)),
            Interval::from_bounds(-w, w),
            -w,
            w,
        );
        let body = against_the_wall::<Sym<Interval>>(d, tol);
        let geo = snapshot(&body);
        let cands = Candidates::build(&body, &geo, band, CensusStrategy::Realized, None);
        let lane = <Sym<Interval> as crate::props::AtRestPolicy>::region_lane();
        let found = planar_face_pairs(&body, &geo, band, lane, &cands);
        (census!(&body, tol, band), found.unread)
    });
    read
}

/// **The review's hundredth box: the walls' pair may overlap, and it
/// answers for no vertex in band.** The brick `[1 - d, 2 - d] × [¼, ¾]²`
/// against the unit cube, `d` over `[-1e-2, 1e-2]`: members sink the
/// brick a hundredth into the cube. The walls' pair is unread, its
/// reason `MayOverlap`, and the census names it so; no unread pair is
/// thin, so arm 2 exempts none of the brick's vertices from its material
/// probe. Red where Door 1's undecided opposed reading is read as in
/// band whatever its width.
#[test]
fn opposed_walls_over_the_reviews_hundredth_box_answer_for_no_vertex_in_band() {
    let (findings, unread) = walls_over_a_box(1e-2, "same_side_review_wall_hundredth");
    let walls = unread
        .iter()
        .find(|p| p.read == UnreadOf::Spread)
        .unwrap_or_else(|| panic!("the walls' pair reads over a span past the band: {unread:?}"));
    assert_eq!(
        walls.reason,
        Undecidable::MayOverlap,
        "the walls over a hundredth box may overlap: {walls:?}"
    );
    assert!(
        findings.contains(&unread_finding(walls)),
        "the census names the walls' pair, may overlap: {findings:?}"
    );
    assert!(
        unread.iter().all(|p| p.reason == Undecidable::MayOverlap),
        "no unread pair answers for a vertex in band: {unread:?}"
    );
}

/// **Opposed walls over a box inside the band stay thin.** `d` over a box
/// of both signs reaching the middle of the band: Door 1 reads the walls
/// undecided, and every member lies within the band, so the walls' pair
/// hides no overlap thicker than it and is the census's one finding,
/// `ThinInBand`. Red where every undecided opposed reading over a box is
/// read as wide.
#[test]
fn opposed_walls_over_a_box_inside_the_band_stay_thin() {
    let band = Band::linear(Tol::witness()).expect("the witness band");
    let mid = 0.5 * (band.zero() + band.escalate());
    let (findings, unread) = walls_over_a_box(mid, "same_side_review_wall_mid");
    assert!(
        matches!(
            unread[..],
            [UnreadPair {
                reason: Undecidable::ThinInBand,
                read: UnreadOf::Carrier,
                ..
            }]
        ),
        "the walls' pair is the one unread pair, thin: {unread:?}"
    );
    assert_eq!(
        findings,
        vec![unread_finding(&unread[0])],
        "the walls' pair, thin, is the one finding"
    );
}

/// **A brick in a block's hole, three bands clear of its rim, reads no
/// overlap.** The brick's top lies in the block's top plane, facing the
/// same way, and its nearest side stands off the hole's rim by three
/// times the band's escalation threshold: decidedly apart, as every
/// sweep reads it (no touch escalates, none is a contact). The region
/// door escalates on the pair as it does at any distance (it asks a
/// holed face for an area that is exactly zero), so the separation is
/// what answers it.
///
/// Red on PR 9693's fix pass `187089470e`: the separation reading clears
/// two edges only past the band and both pads (about 3.4 escalation
/// widths), so between one band and that the pair is named alone,
/// `MayOverlap`, "not decided: within the tolerance band", on a body
/// that reads clean on `b27eb98244` and on main (with the naming switched
/// off, the census here is empty).
#[test]
fn a_brick_three_bands_clear_of_a_holes_rim_reads_no_overlap() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let gap = 3.0 * band.escalate();
    let body = block_and_brick((1.5 + gap, 2.0), (0.75, 1.25), (1.0, 2.0), tol);
    let findings = census!(&body, tol, band);
    assert!(
        findings.is_empty(),
        "three bands clear of the rim: the two are apart, and nothing is refused: {findings:?}"
    );
}

/// The block of [`block_and_brick`] at the symbolic scalar, and a brick
/// `[x₀ + d, x₁ + d] × [¾, 1¼] × [1, 2]` in its hole, `d` a box of both
/// signs `w` wide either way: the census's findings.
fn boxed_brick_in_the_hole(x: (f64, f64), w: f64, symbol: &str) -> Vec<ValidationError> {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (findings, _) = geom_core::sym::with_session(budget, || {
        let d = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id(symbol)),
            Interval::from_bounds(-w, w),
            -w,
            w,
        );
        let lift = |v: f64| geom_core::test_support::fixture::<Sym<Interval>>(v);
        let mut body = holed_block::<Sym<Interval>>(4.0, &[2.0], tol);
        prism_ops(
            &mut body,
            &[(x.0, 0.75), (x.1, 0.75), (x.1, 1.25), (x.0, 1.25)],
            (1.0, 2.0),
            |px, py, pz| Point3::new(lift(px) + d, lift(py), lift(pz)),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        census!(&body, tol, band)
    });
    findings
}

/// **Over a box, the separation answers only where every member is
/// apart.** A brick in the block's hole, its top in the block's top, its
/// place along `x` a box a hundredth wide either way. Two hundredths
/// clear of the rim at the box's middle, every member is clear by a
/// hundredth: the pair reads apart and nothing is refused. Half a
/// hundredth clear at the middle, members of the box sink the brick half
/// a hundredth into the block: the pair is its finding, and it may hide
/// an overlap.
///
/// Red if the separation clears a pair on a box that straddles contact
/// (read at the box's middle, say), or if an aligned pair apart over its
/// whole box is refused.
#[test]
fn a_boxed_brick_in_a_hole_reads_apart_only_where_every_member_is() {
    let clear = boxed_brick_in_the_hole((1.52, 2.0), 1e-2, "same_side_review_hole_clear");
    assert!(
        clear.is_empty(),
        "every member is a hundredth clear of the rim: {clear:?}"
    );
    let straddling = boxed_brick_in_the_hole((1.505, 2.0), 1e-2, "same_side_review_hole_rim");
    assert!(
        may_overlap(&straddling),
        "members sink the brick into the block, and no finding says the two may overlap: \
         {straddling:?}"
    );
}

/// **A match with a vertex decided apart hides no reading after it.** The
/// tops of two prisms share the unit square, on a carrier Door 1 read in
/// band, the second reaching a unit further one way and three zeros
/// further the other: a match of their vertices is undecided at one corner
/// and decided apart at another. Whichever corner the loops start at, the
/// refusal is the outlines', which read the edges three zeros apart, and
/// never a match's. Red where a rotation ends undecided at its first
/// undecided vertex, before the ones after it are read.
#[test]
fn a_match_decided_apart_hides_no_reading_after_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let turned = |x0: f64, x1: f64, start: usize| {
        let mut corners = [(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)];
        corners.rotate_left(start);
        corners
    };
    let read = |start: usize| {
        let mut body = Body::<f64>::new();
        let mut top = |x0, x1| {
            let profile = turned(x0, x1, start);
            let geometry = FaceGeometry::Certified;
            prism_ops(&mut body, &profile, (0.0, 1.0), Point3::new, geometry, tol)
                .seed
                .face
        };
        let (one, two) = (top(0.0, 1.0), top(-3.0 * band.zero(), 2.0));
        let geo = snapshot(&body);
        let face = |key| planar_face(&geo, key).expect("a prism's top is planar");
        let lane = lane_of(&body).expect("a region door");
        let bracket = geom_core::k_stats::Bracket::open();
        let read = same_side_overlap(
            &body,
            &geo,
            |x: &FaceGeo<f64>, y: &FaceGeo<f64>, premise| {
                lane.declared_overlap(&body, x.key, &body, y.key, premise, band)
            },
            face(one),
            face(two),
            crate::chart_region::CarrierPremise::InBand(crate::Facing::Same),
            band,
        )
        .map_err(|unread| match unread {
            SameSideUnread::Region(cause) => format!("the region door: {cause:?}"),
            SameSideUnread::Interiors(cause) => format!("the faces' reading: {cause:?}"),
        });
        (read, bracket.finish().escalations.len())
    };
    for start in 0..4 {
        let (said, escalated) = read(start);
        assert!(
            matches!(&said, Err(cause) if cause.contains("geom_brep::OutlineRead::")),
            "start {start}: {said:?}"
        );
        // The question's one, whichever orders the faces were asked in.
        assert_eq!(escalated, 1, "start {start}");
    }
}

/// **Two tops in band of one plane, facing one way, are ordered so**: two
/// blocks whose tops lie three zeros apart, over half of each other, overlap,
/// and in both orders. Red where the in-band pair is handed over as facing
/// each other: the second top then refuses as inside-out, and the pair is left
/// undecided.
#[test]
fn two_tops_in_band_of_one_plane_are_ordered_as_facing_one_way() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let mut body = Body::<f64>::new();
    let mut top = |(x0, x1): (f64, f64), (y0, y1): (f64, f64), z| {
        let profile = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let geometry = FaceGeometry::Certified;
        prism_ops(&mut body, &profile, z, Point3::new, geometry, tol)
            .seed
            .face
    };
    let one = top((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let two = top((0.5, 1.5), (0.25, 0.75), (0.5, 1.0 + 3.0 * band.zero()));
    let geo = snapshot(&body);
    let lane = lane_of(&body).expect("a region door");
    let mut balls = FaceBalls::of(&body, band);
    for (a, b) in [(one, two), (two, one)] {
        let DoorOne::Undecided(err) = door_one(&mut balls, a, b) else {
            panic!("two planes three zeros apart are in band")
        };
        let face = |key| planar_face(&geo, key).expect("a prism's top is planar");
        let said = std::cell::RefCell::new(Vec::new());
        let read = undecided_carriers(
            &body,
            &geo,
            |x: &FaceGeo<f64>, y: &FaceGeo<f64>, premise| {
                let read = lane.declared_overlap(&body, x.key, &body, y.key, premise, band);
                said.borrow_mut().push(format!("{read:?}"));
                read
            },
            (face(a), face(b)),
            err,
            band,
        );
        assert!(matches!(read, UndecidedCarriers::Overlap(_)), "{said:?}");
    }
}

/// **Which reading said whether two faces share interior is on no
/// record.** Two aligned tops that share the unit square, read as one
/// question of five region doors: one that answers in the pair's order, one
/// that escalates there and answers in the other, one that refuses at a
/// shared boundary, where the faces' own reading answers, and one whose area
/// gate rejects a deduced area in one order and escalates in the other,
/// either way round, where that reading answers too. Each leaves the
/// one answer and no escalation. So does the one-record reading of a pair
/// its region door answers and one it leaves to the faces. Red where an
/// order's escalation or its verdicts stay beside another reading's answer.
#[test]
fn a_shared_area_is_recorded_once_whichever_reading_gave_it() {
    use crate::chart_region::{CarrierPremise, ChartOverlap};
    use geom_core::k_stats::Bracket;
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let body = |x1: (f64, f64)| {
        let mut body = Body::<f64>::new();
        let mut top = |x0: f64, x1: f64| {
            let corners = [(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)];
            let geometry = FaceGeometry::Certified;
            prism_ops(&mut body, &corners, (0.0, 1.0), Point3::new, geometry, tol)
                .seed
                .face
        };
        let (one, two) = (top(0.0, 1.0), top(x1.0, x1.1));
        (body, one, two)
    };
    let undecided = || {
        let read = decide(
            ChartRegionRead::Area,
            Margin::of(f64::midpoint(band.zero(), band.escalate())),
            band,
        );
        ChartRegionError::Escalated(read.expect_err("a margin in the gap").erased())
    };
    let deduced = || {
        let gate =
            geom_core::k_stats::decide_positive(ChartRegionRead::Area, Margin::of(0.0), band);
        let refusal = ChartRegionError::Escalated(gate.expect_err("no width").erased());
        assert!(area_deduced(&refusal), "the premise: {refusal:?}");
        refusal
    };
    let shares = CensusRead::SharesInterior.erased();
    for (across, answer) in [((0.5, 1.5), Sign::Positive), ((3.0, 4.0), Sign::Zero)] {
        let (body, one, two) = body(across);
        let geo = snapshot(&body);
        let face = |key| planar_face(&geo, key).expect("a prism's top is planar");
        let says = || match answer {
            Sign::Positive => Ok(ChartOverlap::PositiveArea),
            _ => Ok(ChartOverlap::Empty),
        };
        let told = |door: &dyn Fn(FaceKey) -> Result<ChartOverlap, ChartRegionError>| {
            let read = |x: &FaceGeo<f64>, _: &FaceGeo<f64>, _: CarrierPremise| door(x.key);
            let bracket = Bracket::open();
            let got = aligned_area(&body, &geo, read, face(one), face(two), band);
            let log = bracket.finish();
            assert_eq!(got.ok(), Some(answer == Sign::Positive), "{across:?}");
            log
        };
        let one_record = |door: &dyn Fn() -> Result<ChartOverlap, ChartRegionError>| {
            let bracket = Bracket::open();
            let got = one_record_overlap(&body, &geo, door, (one, two), band);
            (got.is_ok(), bracket.finish())
        };
        let mut logs = vec![
            told(&|_| says()),
            told(&|x| if x == one { Err(undecided()) } else { says() }),
            told(&|_| Err(ChartRegionError::TouchingBoundary)),
            told(&|x| Err(if x == one { deduced() } else { undecided() })),
            told(&|x| Err(if x == one { undecided() } else { deduced() })),
            one_record(&says).1,
        ];
        // The faces' own reading certifies a pair apart there, and no more.
        let (read, log) = one_record(&|| Err(ChartRegionError::TouchingBoundary));
        assert_eq!(read, answer == Sign::Zero, "{across:?}");
        if read {
            logs.push(log);
        }
        for (i, log) in logs.iter().enumerate() {
            let said: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            assert_eq!(said, [(shares, answer)], "{across:?}, reading {i}");
            assert!(log.escalations.is_empty(), "{across:?}, reading {i}");
        }
    }
}

/// **A fault ends the question of whether two faces share interior, and is
/// its refusal.** The region door reads the arena torn in the pair's order
/// or in the other, and the other order, the faces' own reading and the
/// separation reading would each answer: nothing answers past it, and
/// nothing is recorded. An order that answers first is asked nothing after.
/// Red where a reading is asked past the fault, or where the refusal is
/// another order's.
#[test]
fn a_fault_in_either_order_is_the_pairs_refusal() {
    use crate::chart_region::{CarrierPremise, ChartOverlap};
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let mut body = Body::<f64>::new();
    let mut top = |x0: f64, x1: f64| {
        let corners = [(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)];
        let geometry = FaceGeometry::Certified;
        prism_ops(&mut body, &corners, (0.0, 1.0), Point3::new, geometry, tol)
            .seed
            .face
    };
    let (one, two) = (top(0.0, 1.0), top(3.0, 4.0));
    let geo = snapshot(&body);
    let face = |key| planar_face(&geo, key).expect("a prism's top is planar");
    let empty = || Ok(ChartOverlap::Empty);
    let touching = || Err(ChartRegionError::TouchingBoundary);
    let torn = || Err(ChartRegionError::Corrupt);
    type Said = Result<ChartOverlap, ChartRegionError>;
    let bracketed = |read: &dyn Fn() -> Result<bool, ChartRegionError>| {
        let bracket = geom_core::k_stats::Bracket::open();
        let said = read();
        let log = bracket.finish();
        (said, log.verdicts.len() + log.escalations.len())
    };
    let aligned = |first: Said, second: Said| {
        bracketed(&|| {
            let door = |x: &FaceGeo<f64>, _: &FaceGeo<f64>, _: CarrierPremise| {
                if x.key == one {
                    first.clone()
                } else {
                    second.clone()
                }
            };
            aligned_area(&body, &geo, door, face(one), face(two), band).map_err(|unread| {
                match unread {
                    AreaUnread::Region(why) => why,
                    other => panic!("the region door's refusal: {other:?}"),
                }
            })
        })
    };
    let fault = (Err(ChartRegionError::Corrupt), 0);
    assert_eq!(aligned(torn(), empty()), fault, "torn, then an answer");
    assert_eq!(aligned(torn(), touching()), fault, "torn, then a touch");
    assert_eq!(aligned(touching(), torn()), fault, "a touch, then torn");
    assert_eq!(aligned(empty(), torn()), (Ok(false), 1), "answered first");
    assert_eq!(
        aligned(touching(), touching()),
        (Ok(false), 1),
        "the faces' own"
    );
    let one_record = bracketed(&|| {
        one_record_overlap(&body, &geo, torn, (one, two), band)
            .map(|overlap| overlap == ChartOverlap::PositiveArea)
    });
    assert_eq!(one_record, fault, "the faces of one record");
}
