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
use std::f64::consts::TAU;

use geom_brep::curve_pair::{Hit, InOnePlane, Meeting, SpanEnd};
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
            Ok(Some(Difference::OneStretchNamedElsewhere)) => "one stretch, named elsewhere",
            Ok(Some(Difference::StretchNamesWhatItTookIn)) => "a stretch that says so",
            Ok(Some(Difference::StretchAsAPoint)) => "a stretch as a point",
            Ok(Some(Difference::KindLeftOpen)) => "a kind left open",
            Ok(Some(Difference::TouchLeftOpenPastTheReach)) => "a touch left open past the reach",
            Ok(Some(Difference::AnEndOwnsTheMeeting)) => "an end owns the meeting",
            Ok(Some(Difference::SegReadsAnEndThere)) => "seg reads an end there",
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

/// An arc or a line that ends at a vertex, and a leg back from there within a
/// tenth of a radian of its tangent, bent as it is or by up to 3 per metre
/// otherwise: a cusp, a fold or a corner.
fn legs(rng: &mut fuzz::Rng, eps: f64) -> (Shape, Shape) {
    let sign = |rng: &mut fuzz::Rng| if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let r = rng.log_uniform(0.1, 10.0);
    let v = (r, 0.0);
    let (host, bend) = if rng.unit() < 0.3 {
        (Shape::Line { a: (r, -1.0), b: v }, 0.0)
    } else {
        let (start, sweep) = (-1.0, 1.0);
        let c = (0.0, 0.0);
        (Shape::Arc { c, r, start, sweep }, 1.0 / r)
    };
    let turn = if rng.unit() < 0.4 {
        0.0
    } else {
        sign(rng) * rng.log_uniform(1e-2 * eps, 0.1)
    };
    let long = rng.log_uniform(0.02, 1.0);
    let bend = if rng.unit() < 0.25 {
        0.0
    } else {
        bend + sign(rng) * rng.log_uniform(1e-2 * eps, 3.0)
    };
    // Down the tangent, turned in by `turn`, and bent toward the host's centre.
    let u = (-turn.sin(), -turn.cos());
    if bend.abs() < 1e-3 {
        let b = (v.0 + long * u.0, long * u.1);
        return (host, Shape::Line { a: v, b });
    }
    let c = (v.0 + u.1 / bend, -u.0 / bend);
    let leg = Shape::Arc {
        c,
        r: 1.0 / bend.abs(),
        start: (v.1 - c.1).atan2(v.0 - c.0),
        sweep: -long * bend,
    };
    (host, leg)
}

/// **How deep `leg` passes through `host`**, by the lesser side, and how far
/// from the vertex `v` it does so at the most: read off four thousand of its
/// points, nearer together near `v`, over each stretch of it beside `host`, and
/// halved down to where it crosses.
fn passes_through([host, leg]: [Shape; 2], v: (f64, f64)) -> (f64, f64) {
    let along = |w: f64| match leg {
        Shape::Line { a, b } => (a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w),
        Shape::Arc { c, r, start, sweep } => {
            let (sin, cos) = (start + sweep * w).sin_cos();
            (c.0 + r * cos, c.1 + r * sin)
        }
    };
    let height = |p: (f64, f64)| match host {
        Shape::Line { a, b } => ((p.1 - a.1) * (p.1 - b.1) <= 0.0).then_some(a.0 - p.0),
        Shape::Arc { c, r, start, sweep } => {
            let d = (p.0 - c.0, p.1 - c.1);
            let at = ((d.1.atan2(d.0) - start) * sweep.signum()).rem_euclid(TAU);
            let off = (r * r - d.0 * d.0 - d.1 * d.1) / (r + d.0.hypot(d.1));
            (at <= sweep.abs()).then_some(off)
        }
    };
    let mut worst = (0.0, 0.0);
    let (mut lo, mut hi, mut last, mut place, mut was) = (0f64, 0f64, 0f64, 0f64, 0f64);
    for k in 0..=4000 {
        let w = (f64::from(k) / 4000.0).powi(3);
        let Some(h) = height(along(w)) else {
            (lo, hi, last, place) = (0.0, 0.0, 0.0, 0.0);
            continue;
        };
        if last * h < 0.0 {
            let (mut before, mut after) = (was, w);
            for _ in 0..50 {
                let middle = (before + after) / 2.0;
                if height(along(middle)).is_some_and(|m| m * h > 0.0) {
                    after = middle;
                } else {
                    before = middle;
                }
            }
            let p = along(after);
            place = place.max((p.0 - v.0).hypot(p.1 - v.1));
        }
        if h != 0.0 {
            (last, was) = (h, w);
        }
        (lo, hi) = (lo.min(h), hi.max(h));
        if hi.min(-lo) > worst.0 {
            worst = (hi.min(-lo), place);
        }
    }
    worst
}

/// **What a pass that excuses a shared vertex reads of it off the instance.** It
/// excuses a pair whose one meeting is at the vertex and took nothing in beside
/// it (`Meetings::joined`).
///
/// - **None that it excuses has a crossing but the vertex's own.** Three are the
///   vertex's: one whose middle is within the escalation of it; between two arcs, one within the zero of the flatter arc's tangent
///   there, which is at most `√(2rε)` along and less than the zero deep; and one
///   whose lens is within the rounding of the two carriers. [`passes_through`] judges, which is neither reader.
/// - **It names more only where there is more**: where `seg` excuses the pair
///   and the instance names a place beside the vertex, the leg passes through its
///   neighbour or its far end lies on it.
///
/// Where the instance refuses is not asked here: its share is [`SOURCES`]'.
#[test]
fn a_joint_that_the_instance_excuses_has_no_crossing_but_its_own() {
    let t = Tol::witness().get();
    let mut rng = fuzz::start("plane_differential::shared joints");
    let pt = |(x, y): (f64, f64)| Point2::new(x, y);
    let make = |s: Shape, a, b| {
        let segment = match s {
            Shape::Line { .. } => Segment::Line,
            Shape::Arc { c, r, sweep, .. } => Segment::Arc(Arc2 {
                centre: pt(c),
                radius: r,
                sweep,
            }),
        };
        build_seg(pt(a), pt(b), segment, Consistency::Decide, band()).ok()
    };
    let vertex = (SpanEnd::Stop, SpanEnd::Start);
    let mut excused = 0;
    for k in 0..fuzz::scaled(8_000) {
        let (host, leg) = if k % 2 == 0 {
            let (host, leg, _) = joint(&mut rng, t.eps, t.k);
            (host, leg)
        } else {
            legs(&mut rng, t.eps)
        };
        let ([a, v], [_, b]) = (host.ends(), leg.ends());
        let (Some(p), Some(q), Some(third)) = (make(host, a, v), make(leg, v, b), make(host, a, v))
        else {
            continue;
        };
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band()).expect("a direction");
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let pair = InOnePlane::in_sketch(one, two).sharing(&[vertex], band());
        let Ok(met) = pair.meet(band()) else {
            continue;
        };
        let at_the_vertex =
            |m: &Meeting<f64>| (m.on_a, m.on_b) == (Hit::End(vertex.0), Hit::End(vertex.1));
        if met.shares_a_run() || !met.points.iter().all(at_the_vertex) {
            continue;
        }
        let (deep, place) = passes_through([host, leg], v);
        let sizes = [host, leg].map(|s| match s {
            Shape::Line { .. } => f64::INFINITY,
            Shape::Arc { r, .. } => r,
        });
        // A line is its own tangent, and excuses nothing by it.
        let flatter = Some(sizes[0].max(sizes[1])).filter(|r| r.is_finite());
        let round = sizes.iter().filter(|r| r.is_finite()).sum::<f64>().max(1.0);
        // The judge's own rounding is within the carriers'.
        let crosses = place > 2.0 * t.k * t.eps * 1.001
            && deep > 2.0 * geom_core::rounding_charge(round)
            && place.powi(2) > 2.0 * flatter.unwrap_or(0.0) * t.eps * 1.001
            || deep > t.eps * 1.001;
        let pose = || {
            format!(
                "{host:?} × {leg:?}: {deep:e} at {place:e}\n{}",
                fuzz::replay()
            )
        };
        if met.joined.is_empty() {
            excused += 1;
            assert!(!crosses, "excused, and crosses: {}", pose());
        } else if crate::validate::judge_pair(&[vec![p, q, third]], (0, 0), (0, 1), band()).is_ok()
        {
            let took_an_end = (met.joined.iter())
                .any(|(_, m)| matches!(m.on_a, Hit::End(_)) || matches!(m.on_b, Hit::End(_)));
            assert!(took_an_end || deep > 0.0, "names more: {}", pose());
        }
    }
    assert!(excused > fuzz::scaled(2_000), "{excused} excused");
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

/// **A sound cusp on two circles drawn to touch is its joint alone**, though
/// the two are stored passing each other by a few last digits, or stopping
/// short by them, and so with roots a long way from the joint
/// (`Range::rootless` in `geom_brep::curve_pair::pose`).
#[test]
fn a_cusp_on_circles_stored_a_rounding_off_a_touch_is_its_joint_alone() {
    // Drawn for the default band: at a coarser one the centres are a few zeros
    // apart, and the circles are nearly one.
    if band().zero() > 1e-9 {
        return;
    }
    let arc = |c, r, start, sweep| Shape::Arc { c, r, start, sweep };
    let cusps = [
        [
            arc(
                (-0.18395140372210195, 0.8812137027747609),
                0.4504994023548004,
                10.159635607962759,
                -6.276624313102233,
            ),
            arc(
                (-0.1839514285303394, 0.8812136800579977),
                0.45049936871702445,
                -2.4001740123190625,
                2.4353205708441013,
            ),
        ],
        [
            arc(
                (1.4294315092611702, -1.8405672347285935),
                1.767114895309868,
                9.326353848449578,
                -5.946937090040838,
            ),
            arc(
                (1.4294273016095056, -1.8405682547127422),
                1.7671105657948614,
                -2.903768548770874,
                1.736303370452045,
            ),
        ],
        [
            arc(
                (-1.7500681310646784, -1.9768062570550256),
                0.23415703607642321,
                6.9299713370352505,
                -2.2480632432312424,
            ),
            arc(
                (-1.7500681658916521, -1.9768073992867696),
                0.2341558933138603,
                -1.6012772133757875,
                2.978305553082127,
            ),
        ],
        [
            arc(
                (-1.8930591715154663, -1.5429138054315263),
                1.9107758611529055,
                3.9479651867873784,
                -1.1241602628242493,
            ),
            arc(
                (-1.8930597266594402, -1.5429136228247056),
                1.9107752767471538,
                2.823804923963126,
                5.976141831537575,
            ),
        ],
    ];
    for [host, leg] in cusps {
        let (p, q) = (
            built::<f64>(host, band()).unwrap(),
            built::<f64>(leg, band()).unwrap(),
        );
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band()).unwrap();
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let vertex = [(SpanEnd::Stop, SpanEnd::Start)];
        let met = InOnePlane::in_sketch(one, two)
            .sharing(&vertex, band())
            .meet(band());
        let met = met.unwrap_or_else(|why| panic!("{host:?} and {leg:?}: {why:?}"));
        assert!(
            met.points.len() == 1 && met.joined.is_empty(),
            "{host:?} and {leg:?}: {met:?}"
        );
    }
}
