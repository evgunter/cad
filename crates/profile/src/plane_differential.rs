//! **`seg`'s pair reader against the plane instance on the crate's own
//! corpora** (`tests/common/plane_differential.rs`, which compares one
//! pair and says what a difference is): the pairs that `seg`'s
//! `pair_contact_tests` read, as they read them, the reach fuzz's draws, and
//! a rectangle and a disc whose sizes are boxes.
//!
//! The rejection rows compare their own profiles (`tests/rejections.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../tests/common/plane_differential.rs"]
mod reads;

use std::collections::BTreeMap;

use geom_core::{Arc2, Band, Decide, Interval, Point2, Sym, Tol};
use test_utils::fuzz;

pub(crate) use reads::Lane;
use reads::{Difference, Known, Shows, hold, in_session, judge_pair, one_more, still_there};

use crate::Segment;
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::seg_reach_fuzz::{Shape, draw, joint, rivals};
use crate::test_support::PairAsRead;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's band")
}

/// `s` as `seg` builds it.
fn built<T: Decide>(s: Shape, band: Band) -> Option<Seg<T>> {
    let pt = |(x, y): (f64, f64)| Point2::new(T::from_f64(x), T::from_f64(y));
    let [a, b] = s.ends();
    let segment = match s {
        Shape::Line { .. } => Segment::Line,
        Shape::Arc { c, r, sweep, .. } => Segment::Arc(Arc2 {
            centre: pt(c),
            radius: T::from_f64(r),
            sweep: T::from_f64(sweep),
        }),
    };
    build_seg(pt(a), pt(b), segment, Consistency::Decide, band).ok()
}

type Draw = fn(&mut fuzz::Rng, f64, f64) -> (Shape, Shape);

/// The reach fuzz's three sources, each with the share of its draws that
/// the instance may refuse and `seg` answer: over what it refuses
/// today at the band where it refuses most, so that one more kind of refusal
/// shows.
const SOURCES: [(&str, Draw, f64); 3] = [
    ("draw", draw, 0.15),
    ("rivals", rivals, 0.09),
    (
        "joint",
        |rng, eps, k| {
            let (s1, s2, _) = joint(rng, eps, k);
            (s1, s2)
        },
        0.27,
    ),
];

/// `n` draws of `source`, by both readers: every difference has a ruling
/// ([`Difference`]), and the instance refuses no larger a share than the
/// source allows, where the draws are enough to say.
fn fuzzed<T: Lane>((source, draw, may_refuse): (&str, Draw, f64), n: usize) {
    let t = Tol::witness().get();
    let mut rng = fuzz::start(&format!("plane_differential::{source}"));
    let mut tally: BTreeMap<&str, usize> = BTreeMap::new();
    for _ in 0..n {
        let (s1, s2) = draw(&mut rng, t.eps, t.k);
        let (Some(p), Some(q)) = (built::<T>(s1, band()), built::<T>(s2, band())) else {
            continue;
        };
        let read = PairAsRead::of(&p, &q, &[], band()).expect("a line has a direction");
        let how = match judge_pair(&read, band()) {
            Err(wrong) => panic!("{s1:?} × {s2:?}: {wrong}\n{}", fuzz::replay()),
            Ok(None) => "agree",
            Ok(Some(Difference::InstanceRefuses(_))) => "the instance refuses",
            Ok(Some(Difference::SegEscalates)) => "seg escalates",
            Ok(Some(Difference::SegTouchesPastAnArcsEnd)) => "seg touches past an arc's end",
            Ok(Some(Difference::StretchAsAPoint)) => "a stretch as a point",
            Ok(Some(Difference::KindLeftOpen)) => "a kind left open",
            Ok(Some(Difference::AnEndOwnsTheMeeting)) => "an end owns the meeting",
            Ok(Some(Difference::SegCallsACrossingATouch)) => "seg calls a crossing a touch",
            Ok(Some(Difference::SegLeavesAMeetingOut)) => "seg leaves a meeting out",
            Ok(Some(Difference::MeetsPastAFineBand)) => "a meeting past a fine band",
            Ok(Some(Difference::SegPlacesItOffTheSegments)) => "seg places it off the segments",
            Ok(Some(Difference::SegMissesARun)) => "seg misses a run",
            Ok(Some(Difference::SegTouchesAtTheEndsOfARun)) => "a run's ends as touches",
        };
        *tally.entry(how).or_default() += 1;
    }
    println!("{source} at {}: {tally:?}", T::NAME);
    let refused = tally.get("the instance refuses").copied().unwrap_or(0);
    let share = refused as f64 / n as f64;
    assert!(
        n < 1000 || share <= may_refuse,
        "{source} at {}: the instance refuses {share} of what seg answers\n{}",
        T::NAME,
        fuzz::replay()
    );
}

#[test]
fn the_reach_fuzz_agrees() {
    for source in SOURCES {
        fuzzed::<f64>(source, 150);
        fuzzed::<Interval>(source, 20);
        in_session(|| fuzzed::<Sym<Interval>>(source, 1));
    }
}

/// [`the_reach_fuzz_agrees`] at the draws that the reach fuzz itself takes.
fn whole(source: usize, n: usize) {
    fuzzed::<f64>(SOURCES[source], fuzz::scaled(n));
    fuzzed::<Interval>(SOURCES[source], fuzz::scaled(n / 4));
    in_session(|| fuzzed::<Sym<Interval>>(SOURCES[source], fuzz::scaled(n / 400)));
}

#[test]
fn every_draw_of_the_reach_fuzz_agrees() {
    whole(0, 40_000);
}

#[test]
fn every_rival_of_the_reach_fuzz_agrees() {
    whole(1, 40_000);
}

#[test]
fn every_joint_of_the_reach_fuzz_agrees() {
    whole(2, 20_000);
}

/// Where the two differ on the pairs that `seg`'s own rows read, today
/// ([`Difference`], which says who is right).
const KNOWN: Known = &[
    (
        "a_crossing_read_in_band_settles_on_the_ends_inside_its_stretch",
        Shows::These(&["SegEscalates"]),
    ),
    (
        "a_pair_apart_only_along_the_second_axis_is_no_contact_both_ways",
        Shows::These(&["InstanceRefuses geom::CarrierRead::Gap"]),
    ),
    (
        "a_straight_continuation_straddling_its_overlaps_charge_still_escalates",
        Shows::These(&["SegEscalates"]),
    ),
    (
        "a_tangency_reads_at_the_midpoint_of_the_nearest_points",
        Shows::These(&["InstanceRefuses geom::CarrierRead::Gap"]),
    ),
    (
        "an_end_inside_answers_past_an_end_in_band",
        Shows::These(&["InstanceRefuses geom_brep::SpanRead::EndChord"]),
    ),
    (
        "every_pair_the_shared_end_touch_rescues_escalates_at_its_joint",
        Shows::Drawn,
    ),
    (
        "the_collinear_arm_keeps_its_contract_on_the_real_overlap",
        Shows::Drawn,
    ),
    (
        "the_collinear_arm_reads_the_old_arms_projections_and_verdict",
        Shows::Drawn,
    ),
    (
        "a_gap_read_apart_is_a_real_gap_on_points_far_from_the_origin",
        Shows::Drawn,
    ),
    (
        "a_pair_reads_a_touch_near_its_shared_end_only_within_the_band_of_it",
        Shows::Drawn,
    ),
    (
        "an_end_at_the_band_edge_touches_escalates_or_clears",
        Shows::TheseAtAFinerBand(&["InstanceRefuses geom::CarrierRead::Gap"]),
    ),
    (
        "arcs_crossing_at_unequal_radii_never_read_no_contact",
        Shows::TheseAtAFinerBand(&["InstanceRefuses geom_brep::MeetRead::PairGap"]),
    ),
];

/// **Compares a pair that one of `seg`'s own rows reads**: its
/// `pair_contacts` and `collinear_overlap` there call this first.
pub(crate) fn tap<T: Lane>(s1: &Seg<T>, s2: &Seg<T>, shared: Option<SharedEnds>, band: Band) {
    if !one_more::<T>() {
        return;
    }
    let read = PairAsRead::of(s1, s2, shared.as_slice(), band).expect("a line's direction");
    hold(KNOWN, judge_pair(&read, band));
}

/// Every pair of every row, and every difference that a row lists still
/// there: one that is mended comes off the list.
#[test]
fn every_row_shows_the_differences_it_lists() {
    for (row, run) in crate::seg::pair_contact_tests::every_row() {
        still_there(KNOWN, row, run);
    }
}
