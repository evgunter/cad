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
use crate::census::CensusRead;
use crate::chart_region::ChartRegionRead;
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
/// area does not read on the carrier Door 1 decides, by the arm's own
/// reading ([`aligned_area`]); what the arm made of the body; and the
/// census's findings.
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
            let read = |x: &FaceGeo<T>, y: &FaceGeo<T>, premise| {
                lane.declared_overlap(body, x.key, body, y.key, premise, band)
            };
            aligned_area(body, &geo, read, fa, fb, band).is_err()
        })
        .collect();
    let found = planar_face_pairs(body, &geo, band, Some(lane), &cands.whole());
    Read {
        undecided,
        found,
        findings,
    }
}

/// **Which arm reports each pair**: every aligned pair whose area does
/// not read is the face-pair arm's own finding by name, an undecided
/// meeting that may hide an overlap; nothing decides an overlap or
/// clears one. Red if the arm reads the undecided area as no overlap
/// (the pair goes unnamed), or if the fixture stops being undecided.
///
/// Arm 2's refusal of the two solids is this fixture's, not the arm's:
/// the cubes' edges escalate in the band and over the box, and `blocks`
/// reads them. A strip inside the band's zero refuses no solid
/// (`same_side_review_rows`' thin row).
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
            .find(|p| (p.a, p.b) == (a, b) || (p.a, p.b) == (b, a))
            .unwrap_or_else(|| {
                panic!(
                    "{label}: the arm records {a:?}, {b:?} as unread: {:?}",
                    r.found.unread
                )
            });
        assert_eq!(
            (&pair.read, pair.reason),
            (
                &UnreadOf::Area(AreaUnread::Meeting),
                Undecidable::MayOverlap
            ),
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

/// **The flush door's finding is added once, and only where it is the
/// census's own** ([`with_flush_findings`]). Over one face pair: the
/// census holds the aligned arm's undecided meeting and arm 1's own
/// refusal; the flush door says the same meeting, its faces in the other
/// order, and the region door's typed refusal of another pair. The
/// meeting is held once; arm 1's refusal and the other pair's stand.
/// Red if the merge drops a census finding the flush door does not say,
/// or adds one it already holds.
#[test]
fn the_flush_doors_finding_is_held_once_and_nothing_else_is_dropped() {
    let (_body, pairs) = beside::<f64>(0.0, Tol::witness());
    let [(a, b), (c, d), ..] = pairs[..] else {
        panic!("the cubes hold four aligned pairs");
    };
    let meeting = |x, y| area_unread_finding(x, y, &AreaUnread::Meeting, Undecidable::MayOverlap);
    let arm_one = ValidationError::CensusUndecidable {
        a: EntityId::Face(a),
        b: EntityId::Face(b),
        what: Undecided::CurvedWithinReach.what(),
        fault: None,
        reason: Undecidable::MayOverlap,
    };
    let region = ValidationError::CensusUnsupported {
        subject: CensusSubject::FacePair(c, d),
        cause: CensusUnsupportedCause::ChartRegion(ChartRegionError::RayExhausted),
    };
    let mut census = vec![meeting(a, b), arm_one.clone()];
    with_flush_findings(&mut census, vec![meeting(b, a), region.clone()]);
    assert_eq!(census, vec![meeting(a, b), arm_one, region]);
}

/// **Each cause the area reading meets is its own finding**
/// ([`AreaUnread::of`], [`area_unread_finding`]): an escalation of the
/// region door and an undecided faces' reading are one undecided
/// meeting, with the pair's reason; the area gate's rejection of the
/// sign it decided less the holes is its own deduction; a reading not
/// built and a normal
/// that does not read are each their own text, `MayOverlap`; any other
/// region refusal is the door's own typed refusal. An undecided meeting
/// that may hide an overlap and a kernel fault are named with no
/// escalation to stand for; the rest are not. Red if the causes collapse
/// into one text, a kernel fault reads as the band's, or which causes
/// are named alone moves.
#[test]
fn each_cause_of_an_unread_area_is_its_own_finding() {
    let (_body, pairs) = beside::<f64>(0.0, Tol::witness());
    let (a, b) = pairs[0];
    let band = Band::linear(Tol::witness()).expect("the witness band");
    let escalated = ChartRegionError::Escalated(
        decide(
            CensusRead::UnreadSlab,
            Margin::of(0.5 * band.escalate()),
            band,
        )
        .expect_err("a margin inside the band escalates")
        .erased(),
    );
    // The area gate's rejection of a decided Negative area, as a face
    // swallowed by the other's hole reads it: a deduction, never a reading
    // in the band.
    let deduced = ChartRegionError::Escalated(
        crate::validate::decide_positive(ChartRegionRead::Area, Margin::of(-0.25_f64), band)
            .expect_err("a decided Negative is the positive gate's rejection")
            .erased(),
    );
    let finding = |unread| {
        let cause = AreaUnread::of(unread);
        let reason = cause.reason(|| Undecidable::ThinInBand);
        area_unread_finding(a, b, &cause, reason)
    };
    let undecidable = |what: &'static str, fault, reason| ValidationError::CensusUndecidable {
        a: EntityId::Face(a),
        b: EntityId::Face(b),
        what,
        fault,
        reason,
    };
    for (unread, want) in [
        (
            SameSideUnread::Region(escalated),
            undecidable(FLUSH_MEETING_UNDECIDED, None, Undecidable::ThinInBand),
        ),
        (
            SameSideUnread::Interiors(InteriorsUnread::Undecided),
            undecidable(FLUSH_MEETING_UNDECIDED, None, Undecidable::ThinInBand),
        ),
        (
            SameSideUnread::Region(deduced),
            undecidable(AREA_DEDUCED, None, Undecidable::MayOverlap),
        ),
        (
            SameSideUnread::Interiors(InteriorsUnread::Unbuilt),
            undecidable(FLUSH_UNREAD, None, Undecidable::MayOverlap),
        ),
        (
            SameSideUnread::Interiors(InteriorsUnread::NormalFault),
            undecidable(
                FLUSH_NORMAL_FAULT,
                Some(geom_core::Culprit::Kernel),
                Undecidable::MayOverlap,
            ),
        ),
        (
            SameSideUnread::Region(ChartRegionError::RayExhausted),
            ValidationError::CensusUnsupported {
                subject: CensusSubject::FacePair(a, b),
                cause: CensusUnsupportedCause::ChartRegion(ChartRegionError::RayExhausted),
            },
        ),
    ] {
        assert_eq!(finding(unread), want);
    }
    // Which causes are the pair's finding with no escalation to stand for.
    for (cause, reason, named) in [
        (AreaUnread::Meeting, Undecidable::MayOverlap, true),
        (AreaUnread::Meeting, Undecidable::ThinInBand, false),
        (AreaUnread::NormalFault, Undecidable::MayOverlap, true),
        (AreaUnread::Deduced, Undecidable::MayOverlap, false),
        (AreaUnread::Unbuilt, Undecidable::MayOverlap, false),
        (
            AreaUnread::Region(ChartRegionError::RayExhausted),
            Undecidable::MayOverlap,
            false,
        ),
    ] {
        assert_eq!(cause.named(reason), named, "{cause:?}, {reason:?}");
    }
}

/// The block `[0, 4] × [0, 2] × [0, 2]` with the square hole
/// `[1.5, 2.5] × [0.5, 1.5]` through it, and a brick standing in the hole
/// clear of its rim by `g` on every side, its top in the block's top.
fn brick_in_the_hole<T: crate::props::AtRestPolicy>(g: T, tol: Tol) -> Body<T> {
    let mut body = crate::test_support_fixtures::holed_block::<T>(4.0, &[2.0], tol);
    let lift = |x: f64| geom_core::test_support::fixture::<T>(x);
    let side = |lo: f64, u: f64| lift(lo) + g + lift(u) * (lift(1.0) - g - g);
    prism_ops(
        &mut body,
        &SQUARE,
        (1.0, 2.0),
        |u, v, z| Point3::new(side(1.5, u), side(0.5, v), lift(z)),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// The gaps the scan reads, in escalation widths: inside the zero, in
/// the band, just past it, and past the separation's width (the band and
/// both pads, about 3.4 widths).
const GAPS: [f64; 8] = [0.05, 0.5, 1.05, 2.0, 3.0, 3.39, 3.41, 5.0];

/// **A brick clear of its neighbour by more than the band reads no
/// overlap, at every gap** (`aligned_area`). Two families, a brick in a
/// block's hole with its top in the block's, and a cube beside a cube,
/// each at every gap of [`GAPS`]: past the band the census holds
/// nothing, and the arm records no aligned pair unread; inside it,
/// something stands. Red where a clear body is refused in the window
/// between the band and the separation's width, as it was with the
/// separation alone answering a swallowed face, or where its area does
/// not read (the faces' own reading not asked).
#[test]
fn a_brick_clear_by_more_than_the_band_reads_no_overlap_at_every_gap() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
    let census = |body: &Body<f64>| census_and_certify(body, &Default::default(), band, tol, lane);
    let mut table = Vec::new();
    for w in GAPS {
        let g = w * band.escalate();
        for (family, body) in [
            ("in the hole", brick_in_the_hole::<f64>(g, tol)),
            ("beside", beside::<f64>(-g, tol).0),
        ] {
            let findings = census(&body);
            table.push(format!(
                "{family:12} {w:5.2} widths: {} findings",
                findings.len()
            ));
            if w > 1.0 {
                assert!(
                    findings.is_empty(),
                    "{family}, {w} widths clear: nothing is refused: {findings:?}"
                );
                // Read, not merely unnamed: the arm records no unread area.
                let geo = snapshot(&body);
                let cands = Candidates::build(&body, &geo, band, CensusStrategy::Realized, None);
                let found = planar_face_pairs(&body, &geo, band, lane, &cands.whole());
                assert!(
                    !found
                        .unread
                        .iter()
                        .any(|p| matches!(p.read, UnreadOf::Area(_))),
                    "{family}, {w} widths clear: every aligned pair's area reads: {:?}",
                    found.unread
                );
            } else if w > band.zero() / band.escalate() {
                assert!(
                    !findings.is_empty(),
                    "{family}, {w} widths, in the band: something stands"
                );
            }
        }
    }
    eprintln!("{}", table.join("\n"));
}

/// **Over a box, a brick in a hole reads no overlap where every member is
/// clear by more than the band, and is refused where the box reaches into
/// it** ([`brick_in_the_hole`] at the symbolic scalar): the gap a box of
/// one width about 5 widths, about 2 widths, and about half a width.
#[test]
fn a_brick_in_a_hole_over_a_box_reads_as_its_members_do() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let e = band.escalate();
    let mut table = Vec::new();
    for (c, clear) in [(5.0, true), (2.0, true), (0.5, false)] {
        let (lo, hi) = ((c - 0.45) * e, (c + 0.45) * e);
        let ((), _) = geom_core::sym::with_session(budget, || {
            let g = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("same_side_undecided_gap")),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            );
            let body = brick_in_the_hole::<Sym<Interval>>(g, tol);
            let lane = <Sym<Interval> as crate::props::AtRestPolicy>::region_lane();
            let findings = census_and_certify(&body, &Default::default(), band, tol, lane);
            table.push(format!("box about {c} widths: {} findings", findings.len()));
            assert_eq!(
                findings.is_empty(),
                clear,
                "gap in [{lo:e}, {hi:e}]: {findings:?}"
            );
        });
    }
    eprintln!("{}", table.join("\n"));
}

/// **An unread area that may hide an overlap is its own finding with no
/// escalation to stand for it, once** ([`name_unread_areas`]): over
/// synthetic unread pairs, an undecided meeting that may hide an overlap
/// and a kernel fault are pushed, the meeting not twice where its
/// finding already stands; a thin meeting, a deduction, a reading not
/// built and an in-band pair are not. Red if the arm stops naming an
/// unread area alone, or names one twice.
#[test]
fn an_unread_area_that_may_hide_an_overlap_is_named_alone_once() {
    let (_body, pairs) = beside::<f64>(0.0, Tol::witness());
    let pair = |(a, b): (FaceKey, FaceKey), read, reason| UnreadPair { a, b, reason, read };
    let meeting = pair(
        pairs[0],
        UnreadOf::Area(AreaUnread::Meeting),
        Undecidable::MayOverlap,
    );
    let fault = pair(
        pairs[1],
        UnreadOf::Area(AreaUnread::NormalFault),
        Undecidable::MayOverlap,
    );
    let quiet = [
        pair(
            pairs[2],
            UnreadOf::Area(AreaUnread::Meeting),
            Undecidable::ThinInBand,
        ),
        pair(
            pairs[2],
            UnreadOf::Area(AreaUnread::Deduced),
            Undecidable::MayOverlap,
        ),
        pair(
            pairs[3],
            UnreadOf::Area(AreaUnread::Unbuilt),
            Undecidable::MayOverlap,
        ),
        pair(pairs[3], UnreadOf::Carrier, Undecidable::MayOverlap),
    ];
    let unread: Vec<UnreadPair> = [meeting.clone(), fault.clone()]
        .into_iter()
        .chain(quiet)
        .collect();
    let mut errors = vec![unread_finding(&meeting)];
    name_unread_areas(&unread, &mut errors);
    assert_eq!(
        errors,
        vec![unread_finding(&meeting), unread_finding(&fault)]
    );
}
