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

use reads::{Difference, Known, Shows, hold, judge_pair, names_every_test, one_more, still_there};
pub(crate) use reads::{Lane, in_session, stored_apart};

use crate::Segment;
use crate::meeting::{Lowered, read};
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::seg_reach_fuzz::{Shape, draw, joint, rivals};
use crate::test_support::{CarrierAsRead, PairAsRead};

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

type Draw = fn(&mut fuzz::Rng, f64, f64) -> (Shape, Shape, &'static [SharedEnds]);

/// The reach fuzz's three sources, each with the share of its draws that
/// the instance may refuse and `seg` answer: over what it refuses
/// today at the band and the scalar where it refuses most, so that one more kind of
/// refusal shows. `draw` refuses most at `Interval` and the least zero, 0.14
/// (`work/ovoid/a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md`).
const SOURCES: [(&str, Draw, f64); 3] = [
    (
        "draw",
        |rng, eps, k| {
            let (s1, s2) = draw(rng, eps, k);
            (s1, s2, &[])
        },
        0.17,
    ),
    (
        "rivals",
        |rng, eps, k| {
            let (s1, s2) = rivals(rng, eps, k);
            (s1, s2, &[])
        },
        0.055,
    ),
    (
        "joint",
        |rng, eps, k| {
            let (s1, s2, _) = joint(rng, eps, k);
            (s1, s2, &[SharedEnds::EndToStart])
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
        let (s1, s2, shared) = draw(&mut rng, t.eps, t.k);
        let (Some(p), Some(q)) = (built::<T>(s1, band()), built::<T>(s2, band())) else {
            continue;
        };
        let read = PairAsRead::of(&p, &q, shared, band()).expect("a line has a direction");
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

/// **An arc up to a vertex that may stand off it, and a leg from there**: the
/// vertex up to 0.95 `eps` inside or outside, the leg a line or an arc, turned from
/// the arc's tangent by a thousandth of the angle that the band leaves open to ten
/// thousand times it, either way, and going back beside the arc or on.
fn off_its_arc(rng: &mut fuzz::Rng, eps: f64) -> (Shape, Shape, (f64, f64)) {
    let sign = |rng: &mut fuzz::Rng| if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let r = rng.log_uniform(0.05, 50.0);
    let off = if rng.unit() < 0.3 {
        0.0
    } else {
        sign(rng) * rng.log_uniform(1e-2, 0.95) * eps
    };
    let open = (2.0 * eps / r).sqrt();
    let turn = sign(rng) * (rng.log_uniform(1e-3, 1e4) * open).min(1.0);
    let back = if rng.unit() < 0.7 { -1.0 } else { 1.0 };
    let v = (r + off, 0.0);
    let u = (-turn.sin(), back * turn.cos());
    let long = r * rng.log_uniform(1e-2, 0.8);
    let host = Shape::Arc {
        c: (0.0, 0.0),
        r,
        start: -1.0,
        sweep: 1.0,
    };
    if rng.unit() < 0.5 {
        let b = (v.0 + long * u.0, v.1 + long * u.1);
        return (host, Shape::Line { a: v, b }, v);
    }
    let q = r * rng.log_uniform(0.3, 30.0);
    // Counterclockwise where positive, the centre on the leg's left.
    let round = sign(rng);
    let c = (v.0 - round * q * u.1, v.1 + round * q * u.0);
    let leg = Shape::Arc {
        c,
        r: q,
        start: (v.1 - c.1).atan2(v.0 - c.0),
        sweep: round * (long / q).min(1.0),
    };
    (host, leg, v)
}

/// **How far the carriers of `host` and `leg` pass each other at the extreme that
/// comes nearest zero**, and how far that extreme is from the vertex `v`, positive on
/// the side that the leg runs.
fn nearest_extreme([host, leg]: [Shape; 2], v: (f64, f64)) -> (f64, f64) {
    let along = |p: (f64, f64)| {
        let d = (p.0 - v.0, p.1 - v.1);
        let u = match leg {
            Shape::Line { a, b } => (b.0 - a.0, b.1 - a.1),
            Shape::Arc { start, sweep, .. } => {
                (-start.sin() * sweep.signum(), start.cos() * sweep.signum())
            }
        };
        d.0.hypot(d.1).copysign(d.0 * u.0 + d.1 * u.1)
    };
    let towards = |c: (f64, f64), d: (f64, f64), r: f64| {
        let far = (d.0 - c.0).hypot(d.1 - c.1);
        [r, -r].map(|r| (c.0 + (d.0 - c.0) / far * r, c.1 + (d.1 - c.1) / far * r))
    };
    match (host, leg) {
        (Shape::Line { a, b }, Shape::Arc { c, r, .. })
        | (Shape::Arc { c, r, .. }, Shape::Line { a, b }) => {
            let long = (b.0 - a.0).hypot(b.1 - a.1);
            let u = ((b.0 - a.0) / long, (b.1 - a.1) / long);
            let side = u.0 * (c.1 - a.1) - u.1 * (c.0 - a.0);
            let foot = (c.0 + u.1 * side, c.1 - u.0 * side);
            (r - side.abs(), along(foot))
        }
        (Shape::Arc { c, r, .. }, Shape::Arc { c: d, r: q, .. }) => {
            let far = (d.0 - c.0).hypot(d.1 - c.1);
            let [near, over] = towards(c, d, r);
            let [inside, outside] = [far - (r - q).abs(), r + q - far];
            if inside.abs() < outside.abs() {
                // The smaller is inside, and they come nearest past its centre.
                (inside, along(if r > q { near } else { over }))
            } else {
                (outside, along(near))
            }
        }
        (Shape::Line { .. }, Shape::Line { .. }) => (f64::INFINITY, f64::INFINITY),
    }
}

/// How far apart the carriers of the two are beside `p`, a place near both.
fn apart_at(pair: [Shape; 2], p: (f64, f64)) -> f64 {
    let off = pair.map(|s| match s {
        Shape::Line { a, b } => {
            let u = (b.0 - a.0, b.1 - a.1);
            let far = u.0.hypot(u.1);
            let side = (u.0 * (p.1 - a.1) - u.1 * (p.0 - a.0)) / far;
            (side, (-u.1 / far, u.0 / far))
        }
        Shape::Arc { c, r, .. } => {
            let d = (p.0 - c.0, p.1 - c.1);
            let far = d.0.hypot(d.1);
            (far - r, (d.0 / far, d.1 / far))
        }
    });
    let [(h, n), (k, m)] = off;
    let same = (n.0 * m.0 + n.1 * m.1).signum();
    (h - k * same).abs()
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

/// **What a pass that excuses a shared vertex reads of it off the instance**, where it
/// excuses a pair whose one meeting is at the vertex and took nothing in beside it
/// (`Meetings::took_in`). Validation's own pass excuses more, a crossing that closes a
/// lobe within the zero ([`crate::meeting::read`]), which
/// [`what_an_ellipse_arcs_corner_excuses_has_a_lobe_within_the_zero`] judges.
///
/// - **None that it excuses crosses past the band of the vertex**, however shallow
///   the angle and however near the vertex is to its arc, a line's too. The judge is
///   [`passes_through`], and its rule is its own. Two things are no crossing. One
///   is what the stored numbers do not say ([`reads::stored_apart`]), and that over the
///   angle along them. The other is a touch, which C5 says is the meeting: the carriers' nearest
///   extreme is within the zero and is not on the leg past the band of the vertex, and
///   the crossing is within the zero of the tangent there. The tangent is the
///   extreme's and the band the vertex's, so the two add up: a crossing may be the
///   band of the vertex farther off than a touch at the vertex reaches.
/// - **It names more only where there is more**: where `seg` excuses the pair
///   and the instance names a place beside the vertex, the leg passes through its
///   neighbour, or its far end lies on it, or the place is the vertex's own crossing,
///   stored past the band of it at a shallow angle.
///
/// - **An answer over a box holds at every member**: of a leg whose far end is known
///   to a box, the middle and the corners are judged, and boxes of no width.
///
/// Where the instance refuses is not asked here: its share is [`SOURCES`]'.
#[test]
fn a_joint_that_the_instance_excuses_has_no_crossing_but_its_own() {
    let t = Tol::witness().get();
    let mut rng = fuzz::start("plane_differential::shared joints");
    let (mut excused, mut boxed) = (0, 0);
    for k in 0..fuzz::scaled(8_000) {
        let (host, leg, v) = match k % 4 {
            0 => {
                let (host, leg, _) = joint(&mut rng, t.eps, t.k);
                (host, leg, host.ends()[1])
            }
            1 => {
                let (host, leg) = legs(&mut rng, t.eps);
                (host, leg, host.ends()[1])
            }
            _ => off_its_arc(&mut rng, t.eps),
        };
        let corner = Corner {
            host,
            leg,
            ends: [host.ends()[0], v, leg.ends()[1]],
        };
        let is = |read| usize::from(read == Some(Beside::Nothing));
        excused += is(corner.judged(0.0, |x: f64, _| x, band()));
        let wide = [0.0, rng.log_uniform(1e-5, 1e3) * t.eps][k / 4 % 2];
        let within = |x: f64, wide: f64| Interval::from_bounds(x - wide, x + wide);
        boxed += is(corner.judged(wide, within, band()));
    }
    assert!(excused > fuzz::scaled(2_000), "{excused} excused");
    assert!(boxed > fuzz::scaled(1_000), "{boxed} excused over a box");
}

/// **A corner is read though its line's direction is known to a third of a radian**:
/// the line's carrier then crosses the arc somewhere in five radians of it. Red where
/// the two spans are not read after their carriers.
#[test]
fn a_corner_of_a_line_known_to_a_wide_box_is_the_corner_alone() {
    let (a, v, b) = (
        (0.07258778729113324, -0.11304878064281784),
        (0.13434653636485927, 0.0),
        (0.1368293118853359, 0.0015941718287205563),
    );
    let corner = Corner {
        host: Shape::Arc {
            c: (0.0, 0.0),
            r: 0.13434661763010913,
            start: -1.0,
            sweep: 1.0,
        },
        leg: Shape::Line { a: v, b },
        ends: [a, v, b],
    };
    let within = |x: f64, wide: f64| Interval::from_bounds(x - wide, x + wide);
    let read = corner.judged(
        2.0956340153246503e-4,
        within,
        Band::new(1e-6, 1e-5).unwrap(),
    );
    assert_eq!(read, Some(Beside::Nothing));
}

/// **A corner known to a box that crosses away from itself at every member is not
/// excused**: a line whose far end is known to a two-thousandth of the zero, which
/// crosses the arc before it 91 zeros from their corner, and a line and an arc of
/// plain numbers that cross 63,000 zeros from theirs.
///
/// Red where a root whose distance from the corner is not decided is taken for the
/// corner's own.
#[test]
fn a_corner_in_a_box_that_crosses_beside_itself_is_not_excused() {
    let within = |x: f64, wide: f64| Interval::from_bounds(x - wide, x + wide);
    let arc = |a: (f64, f64), c: (f64, f64), r, sweep| Shape::Arc {
        c,
        r,
        start: (a.1 - c.1).atan2(a.0 - c.0),
        sweep,
    };
    let (a, v) = ((0.0013621087225731293, -0.007447123775658756), (0.0, 0.0));
    let b = (0.0013300971825072053, -0.00819181088269975);
    let line_off_an_arc = Corner {
        host: arc(
            a,
            (0.19255156095978374, 0.03137032113538151),
            0.1950902373140124,
            -0.03880840892485394,
        ),
        leg: Shape::Line { a: v, b },
        ends: [a, v, b],
    };
    let a = (-3.8450452790581826, -1.8996610657295732);
    let v = (0.4770021646838378, -0.5746866646162327);
    let arc_off_a_line = Corner {
        host: Shape::Line { a, b: v },
        leg: arc(
            v,
            (-15.537095146624686, 51.66334195821064),
            54.63755985670802,
            -0.1270978983092689,
        ),
        ends: [a, v, (-6.273651572950724, -2.1832137371418483)],
    };
    for (corner, wide, eps) in [
        (line_off_an_arc, 2e-13, 1e-9),
        (arc_off_a_line, 0.0, 1.37e-12),
    ] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let read = corner.judged(wide, within, band);
        assert_ne!(read, Some(Beside::Nothing), "{corner:?}");
    }
}

/// Two segments of a loop that share a vertex, `ends` the first's start, the
/// vertex, and the second's end.
#[derive(Clone, Copy, Debug)]
struct Corner {
    host: Shape,
    leg: Shape,
    ends: [(f64, f64); 3],
}

/// What the instance says of a corner beside its vertex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Beside {
    /// Nothing, so a pass excuses it.
    Nothing,
    /// A place.
    Something,
}

impl Corner {
    /// **What the instance says of it, judged**: excused, it has no crossing but the
    /// vertex, and named, there is one or an end (the rules are
    /// [`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`]'s). `None`
    /// where the instance refuses, or the drawn numbers are no segment.
    ///
    /// The leg's far end is known to `wide` each way, `at` a number and that, and
    /// an answer has to hold at every member: it is judged with that end at the middle
    /// and at each corner of its box.
    fn judged<T: Lane>(self, wide: f64, at: impl Fn(f64, f64) -> T, band: Band) -> Option<Beside> {
        let Self {
            host,
            leg,
            ends: [a, v, b],
        } = self;
        let exact = |(x, y): (f64, f64)| Point2::new(at(x, 0.0), at(y, 0.0));
        let make = |s: Shape, a, b, wide: f64| {
            let segment = match s {
                Shape::Line { .. } => Segment::Line,
                Shape::Arc { c, r, sweep, .. } => Segment::Arc(Arc2 {
                    centre: exact(c),
                    radius: at(r, 0.0),
                    sweep: at(sweep, wide / r),
                }),
            };
            build_seg(a, b, segment, Consistency::Decide, band).ok()
        };
        let end = Point2::new(at(b.0, wide), at(b.1, wide));
        let first = || make(host, exact(a), exact(v), 0.0);
        let (p, q, third) = (first()?, make(leg, exact(v), end, wide)?, first()?);
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band).expect("a direction");
        // An arc flatter than the zero is built as its chord, and both readers read
        // that.
        let as_read = |k: usize, s: Shape, a, b| match read.pair[k].carrier {
            CarrierAsRead::Line(..) => Shape::Line { a, b },
            _ => s,
        };
        let host = as_read(0, host, a, v);
        let vertex = (SpanEnd::Stop, SpanEnd::Start);
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let pair = InOnePlane::in_sketch(one, two).sharing(&[vertex], band);
        let met = pair.meet(band).ok()?;
        let at_the_vertex = |m: &Meeting<T>| matches!((m.on_a, m.on_b), (Hit::End(a), Hit::End(b)) if (a, b) == vertex);
        if met.shares_a_run() || !met.points.iter().all(at_the_vertex) {
            return None;
        }
        let excused = met.took_in.is_empty();
        let seg_is_clear =
            crate::validate::judge_pair(&Lowered::of(&[vec![p, q, third]]), [(0, 0), (0, 1)], band)
                .is_ok();
        let to = [
            (0.0, 0.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ];
        for (x, y) in &to[..if wide > 0.0 { 5 } else { 1 }] {
            let leg = as_read(1, leg, v, (b.0 + x * wide, b.1 + y * wide));
            let leg = match leg {
                Shape::Line { a, .. } => Shape::Line {
                    a,
                    b: (b.0 + x * wide, b.1 + y * wide),
                },
                arc => arc,
            };
            let (deep, place) = passes_through([host, leg], v);
            let size = |s| match s {
                Shape::Line { .. } => 0.0,
                Shape::Arc { r, .. } => r,
            };
            let stored = reads::stored_apart([host, leg].map(size), v.0.hypot(v.1));
            let (nearest, along) = nearest_extreme([host, leg], v);
            // Off the tangent at the extreme, by the flatter of two arcs or the arc
            // beside a line.
            let rise = (place - along).powi(2) / 2.0 / size(host).max(size(leg));
            let zero = band.zero() + stored;
            let touch = nearest.abs() <= zero && along <= band.escalate() && rise <= zero;
            // The place is known to that over the angle, which is `deep / place` or more.
            let past = place * (1.0 - stored / deep) > band.escalate();
            let crosses = deep > stored && past && !touch;
            let pose = || {
                format!(
                    "{}, {host:?} × {leg:?}, its end to {wide:e}: {deep:e} at {place:e}\n{}",
                    T::NAME,
                    fuzz::replay()
                )
            };
            if excused {
                assert!(!crosses, "excused, and crosses: {}", pose());
            } else if seg_is_clear {
                let took_an_end = (met.took_in.iter())
                    .any(|(_, m)| matches!(m.on_a, Hit::End(_)) || matches!(m.on_b, Hit::End(_)));
                // At a shallow angle the vertex's own crossing is stored past the band
                // of it: up to there the two are no farther apart than they are stored
                // (`work/ovoid/a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance.md`).
                let its_own = (met.took_in.iter()).all(|(_, m)| {
                    let [x, y] = [m.point.x, m.point.y].map(Lane::mid);
                    let half = ((x + v.0) / 2.0, (y + v.1) / 2.0);
                    apart_at([host, leg], half) <= stored
                });
                assert!(
                    took_an_end || deep > 0.0 || its_own,
                    "names more: {}",
                    pose()
                );
            }
        }
        Some(if excused {
            Beside::Nothing
        } else {
            Beside::Something
        })
    }
}

/// **What `seg` calls a crossing at a joint and the instance excuses, and the
/// reverse at the charge**: each kind that the draws have, at a band of its own.
///
/// - **The corner's own root.** Stored to the last digit over a shallow angle, it is
///   past the band of the corner. It is the corner, and no second place: the other
///   root is behind it.
/// - **Two roots that the rounding makes**: the arcs pass each other by less than
///   their stored numbers say (`geom_core::rounding_charge`). `seg` calls one pair a
///   crossing and clears the other.
///
/// The judge of the draws has no other allowance, so a third kind fails
/// [`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`]. Red where the
/// charge is a tenth of what it is.
#[test]
fn what_seg_calls_a_crossing_and_the_instance_excuses_is_the_corner_or_rounding() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let host = |r| Shape::Arc {
        c: (0.0, 0.0),
        r,
        start: -1.0,
        sweep: 1.0,
    };
    let leg = |c, r, start, sweep| Shape::Arc { c, r, start, sweep };
    let cases = [
        (
            host(6.993218537097958),
            leg(
                (-3.9604669760606726e-5, -2.2010352145859043e-8),
                6.993258141767718,
                3.14736732144931e-9,
                -0.10464482204114246,
            ),
            (true, false),
        ),
        (
            host(1.0370848440345652),
            leg(
                (-1.830696854110414e-7, 1.6579145933993007e-11),
                1.0370850271042507,
                -1.5986293795297873e-11,
                -0.7049085518024891,
            ),
            (true, true),
        ),
        (
            host(0.31692734234790043),
            leg(
                (-2.843081158832028e-7, -2.3626155581649383e-11),
                0.3169276266560163,
                7.454747896526073e-11,
                -1.5872289561280606,
            ),
            (false, true),
        ),
    ];
    for (host, leg, (crosses, rounding)) in cases {
        let label = format!("{host:?} and {leg:?}");
        let v = host.ends()[1];
        let pt = |(x, y): (f64, f64)| Point2::new(x, y);
        let make = |s: Shape, a, b| {
            let Shape::Arc { c, r, sweep, .. } = s else {
                panic!("an arc")
            };
            let arc = Segment::Arc(Arc2 {
                centre: pt(c),
                radius: r,
                sweep,
            });
            build_seg::<f64>(pt(a), pt(b), arc, Consistency::Decide, band)
                .ok()
                .unwrap()
        };
        let p = make(host, host.ends()[0], v);
        let q = make(leg, v, leg.ends()[1]);
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band).unwrap();
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let met = InOnePlane::in_sketch(one, two)
            .sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band)
            .meet(band)
            .unwrap_or_else(|why| panic!("{label}: {why:?}"));
        assert!(
            met.points.len() == 1 && met.took_in.is_empty(),
            "{label}: {met:?}"
        );
        let third = make(host, host.ends()[0], v);
        let said =
            crate::validate::judge_pair(&Lowered::of(&[vec![p, q, third]]), [(0, 0), (0, 1)], band);
        assert_eq!(said.is_err(), crosses, "{label}: {said:?}");
        let (deep, _) = nearest_extreme([host, leg], v);
        let radii = [host, leg].map(|s| match s {
            Shape::Arc { r, .. } => r,
            Shape::Line { .. } => 0.0,
        });
        let charge = geom_core::rounding_charge(radii[0] + radii[1]);
        assert_eq!(deep.abs() <= charge, rounding, "{label}: {deep:e}");
    }
}

/// Where the two differ on the pairs that `seg`'s own rows read, today
/// ([`Difference`], which says who is right).
const KNOWN: Known = &[
    // Their ends stand 10.0016 zeros apart, which the instance decides.
    (
        "a_collinear_pair_a_hair_inside_the_band_edge_escalates",
        Shows::These(&["SegEscalates"]),
    ),
    (
        "a_crossing_read_in_band_settles_on_the_ends_inside_its_stretch",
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
        "a_gap_read_apart_is_a_real_gap_on_points_in_the_box",
        Shows::Drawn,
    ),
    (
        "a_pair_reads_a_touch_near_its_shared_end_only_within_the_band_of_it",
        Shows::Drawn,
    ),
];

/// **Compares a pair that one of `seg`'s own rows reads**: its
/// `pair_contacts` and `collinear_overlap` there call this first.
pub(crate) fn tap<T: Lane>(s1: &Seg<T>, s2: &Seg<T>, shared: &[SharedEnds], band: Band) {
    if !one_more::<T>() {
        return;
    }
    let read = PairAsRead::of(s1, s2, shared, band).expect("a line's direction");
    hold(KNOWN, judge_pair(&read, band));
}

/// Every pair of every row, and every difference that a row lists still
/// there: one that is mended comes off the list.
#[test]
fn every_row_shows_the_differences_it_lists() {
    let rows = crate::seg::pair_contact_tests::every_row();
    let source = include_str!("seg.rs");
    let from = source.find("mod pair_contact_tests {").unwrap();
    let long = source[from..].find("\n}\n").unwrap();
    let named: Vec<_> = rows.iter().map(|&(row, _)| row).collect();
    names_every_test(&source[from..from + long], &named);
    for (row, run) in rows {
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
            met.points.len() == 1 && met.took_in.is_empty(),
            "{host:?} and {leg:?}: {met:?}"
        );
    }
}

/// **A corner that `seg`'s reader of a pair clears and the instance refuses has a leg
/// whose far end is in the band of the other leg.** The segment after it starts there,
/// with no vertex of that leg to share. So a loop that holds one refuses by that other
/// pair, unless the segment after it ends at the other leg's far end: in a loop of three
/// a sliver is two shared vertices and no more, and its own number is then the largest
/// distance (DESIGN `[topology.census]`), which can stand past the band. A few such loops
/// validate by `seg` and not by the instance, and the row
/// `work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md` counts
/// them. A corner whose legs part is answered.
///
/// **But for a fold along one tangent**, whose legs lean apart by less than they bend
/// beside it, so that no line stands between them there as far as past the band. They
/// may be past it at their ends, and are refused.
///
/// That none is answered by its spans while it is such a one is
/// `what_the_spans_answer_parts_for_good`'s (`geom-brep`, `in_one_plane_rows.rs`).
#[test]
fn a_corner_that_is_refused_has_a_far_end_in_the_band() {
    let t = Tol::witness().get();
    let band = band();
    let mut rng = fuzz::start("plane_differential::refused corners");
    let mut refused = 0;
    for k in 0..fuzz::scaled(8_000) {
        let (host, leg) = if k % 2 == 0 {
            let (host, leg, _) = joint(&mut rng, t.eps, t.k);
            (host, leg)
        } else {
            legs(&mut rng, t.eps)
        };
        let ends = |s: Shape| s.ends();
        let ([a, v], [_, b]) = (ends(host), ends(leg));
        let make = |s: Shape, a: (f64, f64), b: (f64, f64)| {
            let segment = match s {
                Shape::Line { .. } => Segment::Line,
                Shape::Arc { c, r, sweep, .. } => Segment::Arc(Arc2 {
                    centre: Point2::new(c.0, c.1),
                    radius: r,
                    sweep,
                }),
            };
            let [a, b] = [a, b].map(|(x, y)| Point2::new(x, y));
            build_seg::<f64>(a, b, segment, Consistency::Decide, band).ok()
        };
        let (Some(p), Some(q), Some(third)) = (make(host, a, v), make(leg, v, b), make(host, a, v))
        else {
            continue;
        };
        let read = PairAsRead::of(&p, &q, &[SharedEnds::EndToStart], band).expect("a direction");
        let loops = [vec![p, q, third]];
        if crate::validate::judge_pair(&Lowered::of(&loops), [(0, 0), (0, 1)], band).is_err() {
            continue;
        }
        let vertex = (SpanEnd::Stop, SpanEnd::Start);
        let [one, two] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let met = InOnePlane::in_sketch(one, two)
            .sharing(&[vertex], band)
            .meet(band);
        let (off, slack) = reads::far_ends_off(&read.pair);
        if let Err(why) = met {
            refused += 1;
            // The way out of the corner along each leg, and how it bends.
            let out = |s: Shape, sweep: f64| match s {
                Shape::Line { a: p, b: q } => {
                    let (x, y) = (q.0 - p.0, q.1 - p.1);
                    let l = x.hypot(y) * sweep;
                    ((x / l, y / l), 0.0)
                }
                Shape::Arc { c, r, sweep: w, .. } => {
                    let turn = sweep * w.signum() / r;
                    ((-(v.1 - c.1) * turn, (v.0 - c.0) * turn), 1.0 / r)
                }
            };
            let ((x, bend), (y, other)) = (out(host, -1.0), out(leg, 1.0));
            let lean = (x.0 * y.1 - x.1 * y.0).abs();
            let folded = x.0 * y.0 + x.1 * y.1 > 0.0
                && lean.powi(2) < 40.0 * band.escalate() * bend.max(other);
            assert!(
                folded || off <= band.escalate() * reads::AT_THE_EDGE + slack,
                "refused, and its far ends are {off:e} off: {host:?} × {leg:?}, {why:?}\n{}",
                fuzz::replay()
            );
        }
    }
    assert!(refused > fuzz::scaled(50), "{refused} refused");
}

/// An ellipse arc's last stretch into its end corner, and a line from there.
struct FromAnEllipse {
    semi: (f64, f64),
    /// Where on the ellipse the corner is, by its angle, and how far the arc turns to it.
    at: f64,
    sweep: f64,
    /// The corner, and the line's far end.
    line: [(f64, f64); 2],
}

impl FromAnEllipse {
    /// The corner stands `off` outside the ellipse at the angle `at`; the line goes
    /// back beside the arc, or on past its end where `on`, and leans out by `lean`.
    fn new(
        semi: (f64, f64),
        (at, sweep): (f64, f64),
        off: f64,
        (on, lean, long): (bool, f64, f64),
    ) -> Self {
        let (u, v) = semi;
        let (x, y) = (-u * at.sin(), v * at.cos());
        let speed = x.hypot(y);
        let (x, y) = (x / speed, y / speed);
        let out = (y, -x);
        let way = if on { lean.cos() } else { -lean.cos() };
        let corner = (u * at.cos() + off * out.0, v * at.sin() + off * out.1);
        let far = (
            corner.0 + long * (way * x + lean.sin() * out.0),
            corner.1 + long * (way * y + lean.sin() * out.1),
        );
        Self {
            semi,
            at,
            sweep,
            line: [corner, far],
        }
    }

    /// How the reader says that the two meet away from their corner, which is the
    /// arc's end, or where `back` its start, the two run the other way.
    fn read(
        &self,
        back: bool,
    ) -> Option<Result<crate::validate::Meeting, crate::seg::PairRefusal>> {
        let (u, v) = self.semi;
        let pt = |(x, y): (f64, f64)| Point2::new(x, y);
        let start = self.at - self.sweep;
        let arc = Segment::Ellipse(geom_core::Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: geom_core::UnitVec2::exact_x(),
            semi_u: u,
            semi_v: v,
            sweep: if back { -self.sweep } else { self.sweep },
        });
        let [corner, far] = self.line.map(pt);
        let from = Point2::new(u * start.cos(), v * start.sin());
        let make = |a, b, s| build_seg::<f64>(a, b, s, Consistency::Decide, band()).ok();
        let (p, q) = if back {
            (make(far, corner, Segment::Line)?, make(corner, from, arc)?)
        } else {
            (make(from, corner, arc)?, make(corner, far, Segment::Line)?)
        };
        let shared = [SharedEnds::EndToStart];
        Some(
            Lowered::of(&[vec![p, q]])
                .spans([(0, 0), (0, 1)])
                .and_then(|two| read(two, &shared, band())),
        )
    }

    /// How far the arc and the line part between the corner and the first place past
    /// the band of it where they cross, if they do.
    fn lobe(&self) -> Option<f64> {
        let (u, v) = self.semi;
        let [a, b] = self.line;
        let d = (b.0 - a.0, b.1 - a.1);
        let long = d.0.hypot(d.1);
        let square = (d.0 / u).powi(2) + (d.1 / v).powi(2);
        let half = a.0 * d.0 / (u * u) + a.1 * d.1 / (v * v);
        let rise = (a.0 / u).powi(2) + (a.1 / v).powi(2) - 1.0;
        let under = half * half - square * rise;
        if under <= 0.0 {
            return None;
        }
        let big = -(half + half.signum() * under.sqrt());
        let turn = |s: f64| {
            let (x, y) = (a.0 + s * d.0, a.1 + s * d.1);
            (self.at - (y / v).atan2(x / u)).rem_euclid(core::f64::consts::TAU)
        };
        let past = 10.0 * band().zero() / long;
        let first = [big / square, rise / big]
            .into_iter()
            .filter(|&s| past < s && s <= 1.0 && turn(s) <= self.sweep)
            .min_by(f64::total_cmp)?;
        let height = |t: f64| {
            let (x, y) = (u * t.cos() - a.0, v * t.sin() - a.1);
            ((x * d.1 - y * d.0) / long).abs()
        };
        let to = turn(first);
        (0..=60)
            .map(|k| height(self.at - to * f64::from(k) / 60.0))
            .max_by(f64::total_cmp)
    }
}

/// **A line that leaves an ellipse arc's end on its outer side crosses nothing**, at
/// any lean and any size: the corner is stored to its last digit, and that over the
/// lean puts the root of the two carriers past the band of it.
///
/// Red where a root that the corner's stretch took in is a crossing, at the least ε one
/// in twenty, and where one whose kind did not settle is unread.
#[test]
fn a_line_that_leaves_an_ellipse_arc_outward_is_no_crossing() {
    use crate::validate::Meeting;
    let mut rng = fuzz::start("plane_differential::lines out of an ellipse arc");
    let mut clear = 0;
    let n = fuzz::scaled(8_000);
    for _ in 0..n {
        let u = rng.log_uniform(0.05, 1000.0);
        let semi = (u, u * rng.log_uniform(0.1, 0.95));
        let of = (
            core::f64::consts::TAU * rng.unit(),
            rng.log_uniform(0.01, 3.0),
        );
        let lean = rng.log_uniform(1e-7, 1e-2);
        let line = (rng.unit() < 0.5, lean, rng.log_uniform(0.01, 10.0));
        let pair = FromAnEllipse::new(semi, of, 0.0, line);
        let Some(read) = pair.read(rng.unit() < 0.5) else {
            continue;
        };
        let named = matches!(
            read,
            Ok(Meeting::Crossing | Meeting::Tangency) | Err(crate::seg::PairRefusal::Unread(_))
        );
        assert!(!named, "{semi:?}, {of:?}, {line:?}: {read:?}");
        clear += usize::from(matches!(read, Ok(Meeting::Clear)));
    }
    assert!(clear > n / 2, "{clear} of {n} clear");
}

/// **A crossing beside a corner is the corner's own where the two part by no more than
/// ε before it, and only there**: a corner up to 0.95 ε off an ellipse arc, and a line
/// back over the arc, whose first crossing past the band of the corner is up to
/// thousands of ε from it. The arc is the one that is run: where it starts at the
/// corner, it is moved to pass through it.
#[test]
fn what_an_ellipse_arcs_corner_excuses_has_a_lobe_within_the_zero() {
    use crate::validate::Meeting;
    let eps = band().zero();
    let mut rng = fuzz::start("plane_differential::lobes beside an ellipse arc's corner");
    let (mut excused, mut refused) = (0, 0);
    let n = fuzz::scaled(8_000);
    for _ in 0..n {
        let u = rng.log_uniform(0.05, 50.0);
        let semi = (u, u * rng.log_uniform(0.1, 0.95));
        let of = (
            core::f64::consts::TAU * rng.unit(),
            rng.log_uniform(0.05, 3.0),
        );
        let off = 0.95 * eps * (2.0 * rng.unit() - 1.0);
        let turn = rng.log_uniform(0.1 * eps.sqrt(), 0.3);
        let lean = if rng.unit() < 0.5 { -turn } else { turn };
        let line = (false, lean, rng.log_uniform(1e-3, 1.0));
        let pair = FromAnEllipse::new(semi, of, off, line);
        let back = rng.unit() < 0.5;
        // Moved to the corner, the arc and the line stand as from a corner on it.
        let run = FromAnEllipse::new(semi, of, if back { 0.0 } else { off }, line);
        let (Some(read), Some(lobe)) = (pair.read(back), run.lobe()) else {
            continue;
        };
        if matches!(read, Ok(Meeting::Clear)) {
            excused += 1;
            // The slack is the lobe's own rounding, at 50 m and the least ε.
            let within = eps + 1e-14;
            assert!(
                lobe <= within,
                "{semi:?}, {of:?}, {off:e}, {line:?}, back {back}: {lobe:e}"
            );
        } else if lobe > 10.0 * eps {
            refused += 1;
        }
    }
    assert!(
        excused > n / 20 && refused > n / 100,
        "{excused}, {refused} of {n}"
    );
}
