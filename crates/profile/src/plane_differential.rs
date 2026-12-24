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

use std::cell::Cell;
use std::collections::BTreeMap;

use geom_core::{Arc2, Band, Decide, Interval, Point2, Sym, Tol};
use test_utils::fuzz;

pub(crate) use reads::Lane;
use reads::{Difference, Known, Shows, hold, in_session, judge_pair, still_there};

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

/// The reach fuzz's three sources.
const SOURCES: [(&str, Draw); 3] = [
    ("draw", draw),
    ("rivals", rivals),
    ("joint", |rng, eps, k| {
        let (s1, s2, _) = joint(rng, eps, k);
        (s1, s2)
    }),
];

/// `n` draws of `source`, by both readers: every difference is one that a
/// draw at the band's edge may show, and the instance refuses few that
/// `seg` answers.
fn fuzzed<T: Lane>((source, draw): (&str, Draw), n: usize) {
    let t = Tol::witness().get();
    let mut rng = fuzz::start(&format!("plane_differential::{source}"));
    let mut tally: BTreeMap<&str, usize> = BTreeMap::new();
    for _ in 0..n {
        let (s1, s2) = draw(&mut rng, t.eps, t.k);
        let (Some(p), Some(q)) = (built::<T>(s1, band()), built::<T>(s2, band())) else {
            continue;
        };
        let read = PairAsRead::of(&p, &q, false, None, band()).expect("a line has a direction");
        let how = match judge_pair(&read, band()) {
            Err(wrong) => panic!("{s1:?} × {s2:?}: {wrong}\n{}", fuzz::replay()),
            Ok(None) => "agree",
            Ok(Some(Difference::InstanceRefuses(_))) => "the instance refuses",
            Ok(Some(Difference::SegEscalates)) => "seg escalates",
            Ok(Some(Difference::SegTouchesPastAnArcsEnd)) => "seg touches past an arc's end",
            Ok(Some(Difference::StretchAsAPoint)) => "a stretch as a point",
            Ok(Some(Difference::OneRootTakenForBoth)) => "one root taken for both",
            Ok(Some(Difference::SegLeavesAMeetingOut)) => "seg leaves a meeting out",
            Ok(Some(Difference::MeetsPastAFineBand)) => "a meeting past a fine band",
            Ok(Some(Difference::SegTouchesAtBothEndsOfARun)) => "a run's ends as touches",
        };
        *tally.entry(how).or_default() += 1;
    }
    println!("{source}: {tally:?}");
}

#[test]
fn the_reach_fuzz_agrees() {
    for source in SOURCES {
        fuzzed::<f64>(source, 300);
        fuzzed::<Interval>(source, 40);
        in_session(|| fuzzed::<Sym<Interval>>(source, 2));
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
];

/// How many pairs a row of `seg`'s compares as it runs. Its whole corpus
/// is [`every_row_shows_the_differences_it_lists`]'s.
const AS_IT_RUNS: usize = 100;

thread_local! {
    /// How many more pairs the running row compares.
    static LEFT: Cell<usize> = const { Cell::new(AS_IT_RUNS) };
}

/// **Compares a pair that one of `seg`'s own rows reads**: its
/// `pair_contacts` and `collinear_overlap` there call this first.
pub(crate) fn tap<T: Lane>(s1: &Seg<T>, s2: &Seg<T>, shared: Option<SharedEnds>, band: Band) {
    let left = LEFT.get();
    if left == 0 {
        return;
    }
    LEFT.set(left - 1);
    let read = PairAsRead::of(s1, s2, shared.is_some(), shared, band).expect("a line's direction");
    hold(KNOWN, judge_pair(&read, band));
}

/// Every pair of the rows that show a difference, and every difference
/// that they list, still there: one that is mended comes off the list.
#[test]
fn every_row_shows_the_differences_it_lists() {
    for (row, run) in crate::seg::pair_contact_tests::every_row() { println!("ROW {row}"); let t = std::time::Instant::now();
        LEFT.set(usize::MAX);
        still_there(KNOWN, row, run); println!("T {:?} {row}", t.elapsed());
    }
}
