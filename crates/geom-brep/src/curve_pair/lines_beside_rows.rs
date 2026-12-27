//! **Two lines read where they lie beside each other** (the pose's module
//! docs, "Two lines"), against exact arithmetic on the stored numbers.
//!
//! Two segments' projections on one of them overlap, or meet end to end.
//! Over an overlap longer than the band the lines are within the zero of
//! each other all along it, or part inside it, or pass; end to end they
//! meet at the ends that face each other or not at all. Each row holds
//! [`meet`]'s answer to which of those the exact segments do.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Point3, UnitVec3, Vec3};
use test_utils::fuzz;

use super::{EdgePairPose, Hit, MeetFault, MeetRefusal, Meetings, Pose, Sense, Span, meet, pose};
use crate::exact_q::Q;

type V = [f64; 3];
/// A segment's start and stop.
pub(super) type Seg = (V, V);
/// The same, as points.
type Ends<T> = (Point3<T>, Point3<T>);

const K: f64 = 10.0;
/// Just above the least `K` a run admits.
const LOW_K: f64 = 2.1;

fn band(eps: f64) -> Band {
    band_at(eps, K)
}

fn band_at(eps: f64, k: f64) -> Band {
    Band::new(eps, k * eps).unwrap()
}

/// What [`meet`] says of two segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    /// A run inside both.
    Run(Sense),
    /// A meeting inside both, and no run.
    Inside,
    /// Meetings at an end alone.
    Ends,
    /// No meeting.
    Nowhere,
    /// Undecided.
    Refused,
}

/// The segment with its line, its parameter metres from the start.
fn carrier<T: geom_core::Decide>((p, q): Ends<T>) -> (Curve3<T>, T) {
    let along: Vec3<T> = q - p;
    (Curve3::line(p, UnitVec3::along(along)), along.norm())
}

/// `read` of two segments' spans.
pub(super) fn on_spans<T: geom::StoresFoot, R>(
    (a, b): (Ends<T>, Ends<T>),
    read: impl FnOnce(&Span<'_, T>, &Span<'_, T>) -> R,
) -> R {
    let ((ca, la), (cb, lb)) = (carrier(a), carrier(b));
    read(
        &Span::new(&ca, (T::zero(), la)),
        &Span::new(&cb, (T::zero(), lb)),
    )
}

/// Two segments' ends, each a point at `T`.
pub(super) fn at_points<T: geom_core::Real>((a, b): (Seg, Seg)) -> (Ends<T>, Ends<T>) {
    let at = |v: V| Point3::from_array(v).map(T::from_f64);
    ((at(a.0), at(a.1)), (at(b.0), at(b.1)))
}

/// [`meet`] of two segments at `f64`.
fn met(pair: (Seg, Seg), band: Band) -> Result<Meetings<f64>, MeetRefusal<f64>> {
    on_spans(at_points(pair), |a, b| meet(a, b, band))
}

fn said<T: geom::StoresFoot>(a: Seg, b: Seg, band: Band) -> Said {
    on_spans(at_points::<T>((a, b)), |a, b| {
        meet(a, b, band).map_or(Said::Refused, |m| word(&m))
    })
}

fn word<T: geom_core::Real>(m: &Meetings<T>) -> Said {
    let inside = m.points.iter().any(|p| p.inside_both());
    match (m.shared, inside) {
        (Some(sense), true) => Said::Run(sense),
        (None, true) => Said::Inside,
        _ if m.points.is_empty() => Said::Nowhere,
        _ => Said::Ends,
    }
}

/// `pair` reads as `want` in both orders, at `f64` and at `Interval`.
fn reads(what: &str, (a, b): (Seg, Seg), eps: f64, want: Said) {
    for (order, (a, b)) in [("as given", (a, b)), ("swapped", (b, a))] {
        assert_eq!(said::<f64>(a, b, band(eps)), want, "{what}, {order}");
        let boxed = said::<Interval>(a, b, band(eps));
        assert_eq!(boxed, want, "{what}, {order}, at Interval");
    }
}

/// A segment in the `xy` plane of `len` metres from `from`, rising by
/// `rise` over it.
fn rising(from: V, len: f64, rise: f64) -> Seg {
    (from, [from[0] + len, from[1] + rise, from[2]])
}

/// **A short span lying along a long one shares its whole length with
/// it, however far the long one goes on to leave it.** A centimetre rises
/// `0.3ε` over itself off a long line, which past it leaves by `3ε`, by
/// `45ε` and by thousands. Red where one curve is asked of both whole
/// spans: the pair then reads as a crossing, which the end rule gives to
/// an end of the short span, and the run is lost, or escalates.
#[test]
fn a_run_along_a_short_span_is_not_lost_to_its_end() {
    let eps = 1e-9;
    let short = ([0.0; 3], [0.01, 0.0, 0.0]);
    for ratio in [3.0, 10.0, 20.0, 300.0, 1e5] {
        for (rise, lift) in [(0.3, 0.0), (0.3, 0.5), (0.9, 0.0)] {
            let (len, all) = (0.01 * ratio, rise * eps * ratio);
            for (what, from) in [
                (
                    "about its middle",
                    [0.005 - len / 2.0, -all / 2.0, lift * eps],
                ),
                ("from its start", [0.0, 0.0, lift * eps]),
            ] {
                // Leaving by less than the zero, the two are one line all
                // along both.
                let leaves = if from[0] < 0.0 { all / 2.0 } else { all };
                if leaves < 1.5 * eps {
                    continue;
                }
                reads(
                    &format!("rise {rise} ε, {ratio} times as long, lifted {lift} ε, {what}"),
                    (short, rising(from, len, all)),
                    eps,
                    Said::Run(Sense::Same),
                );
            }
        }
    }
}

/// **Two spans of one line that overlap by more than the band share a
/// run**, however little more: the overlap's length decides it, and its
/// middle is not read against ends that stand in the band of it. Red
/// where the run's middle is placed by those ends, which answers only from
/// about `2Kε`. Facing each other, the run is read the other way round.
#[test]
fn an_overlap_just_longer_than_the_band_is_a_run() {
    let eps = 1e-9;
    for width in [10.5, 12.0, 15.0, 19.5, 25.0, 1e6] {
        let a = ([0.0; 3], [0.5, 0.0, 0.0]);
        let (from, to) = ([0.5 - width * eps, 0.0, 0.0], [1.0, 0.0, 0.0]);
        for (b, sense) in [((from, to), Sense::Same), ((to, from), Sense::Opposite)] {
            reads(
                &format!("{width} ε, {sense:?}"),
                (a, b),
                eps,
                Said::Run(sense),
            );
        }
    }
}

/// **Two spans that leave one point meet there and nowhere else.** One
/// runs on past the other's end bent by `0.3ε`–`60ε` over its length: the
/// bend lies where the two are not beside each other, and says nothing.
/// Folded back, one lies beside the other, and leaves it by `12ε` and
/// more: they part inside the overlap. Red where the tilt is read over the
/// spans' own reach before either is asked.
#[test]
fn two_spans_from_one_point_meet_at_it_alone() {
    let eps = 1e-9;
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    for bend in [1.5, 3.0, 5.0, 8.0, 12.0, 60.0] {
        for len in [0.3, 1.0, 7.0] {
            let on = rising([0.0; 3], -len, bend * eps);
            reads(
                &format!("on, bent {bend} ε over {len} m"),
                (a, on),
                eps,
                Said::Ends,
            );
        }
    }
    for fold in [12.0, 15.0, 60.0] {
        let back = rising([0.0; 3], 1.0, fold * eps);
        reads(&format!("folded {fold} ε"), (a, back), eps, Said::Ends);
    }
}

/// **Two lines that pass beside each other past the band meet nowhere**,
/// though the tilt between them, over their length, would make up the
/// little by which they clear it. Red where the offset at the middle gives
/// up the whole of the tilt's drift, across the offset as well as along
/// it.
#[test]
fn two_lines_passing_past_the_band_meet_nowhere() {
    let eps = 1e-9;
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    for height in [10.1, 10.5, 11.0, 12.0] {
        for drift in [0.9, 1.5, 1.9] {
            let from = [0.0, -drift * eps, height * eps];
            reads(
                &format!("{height} ε apart, drifting {} ε", 2.0 * drift),
                (a, rising(from, 1.0, 2.0 * drift * eps)),
                eps,
                Said::Nowhere,
            );
        }
    }
}

/// **Two lines on each other over a part of their overlap cross**, and a
/// crossing that an end rests beside is that end's: a metre crossing a
/// metre at `20ε` to `1000ε` of rise, once at the middle and once `0.5ε`
/// from the second's start. Red where the part is answered as a run.
#[test]
fn a_shallow_crossing_is_no_run() {
    let eps = 1e-9;
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    for rise in [40.0, 100.0, 1000.0] {
        let middle = rising([0.0, -rise * eps / 2.0, 0.0], 1.0, rise * eps);
        reads(&format!("{rise} ε, middle"), (a, middle), eps, Said::Inside);
        let end = rising([0.25, -0.5 * eps, 0.0], 0.5, rise * eps);
        reads(&format!("{rise} ε, an end"), (a, end), eps, Said::Ends);
    }
}

/// **Two skew lines whose meeting stands beside an end meet there**,
/// though that end itself can stand `√2` zeros off the other span: a metre,
/// and a second line that passes the first's far end by `inside` zeros
/// along it (short of it where positive) and `above` zeros over it, half a
/// metre each way, at `90°`, `60°` and `30°`. Red where lines that meet end
/// to end are answered by their ends alone: the end reads in the band and
/// the pair refuses.
///
/// Swapped, the point is on the other line, past the zero from the end by
/// its chord, so the pair answers only where the end itself is within the
/// zero of that line
/// (`work/onecopy/two-lines-meeting-beside-an-end-answer-in-one-order-and-refuse-in-the-other.md`).
#[test]
fn a_skew_meeting_beside_an_end_is_that_ends() {
    let eps = 1e-9;
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    for k in [K, LOW_K] {
        let band = band_at(eps, k);
        for (inside, above) in [
            (0.9, 0.9),
            (0.2, 0.99),
            (-0.5, 0.9),
            (-0.9, 0.9),
            (0.9, -0.9),
        ] {
            for degrees in [90.0_f64, 60.0, 30.0] {
                let (sin, cos) = degrees.to_radians().sin_cos();
                let at = [1.0 - inside * eps, 0.0, above * eps];
                let along = [cos, sin, 0.0];
                let b = (add(at, along, -0.5), add(at, along, 0.5));
                let what = format!("{inside} ε inside, {above} ε above, {degrees}°, K {k}");
                let swapped = if (inside * sin).hypot(above) < 1.0 {
                    Said::Ends
                } else {
                    Said::Refused
                };
                for (order, (x, y), want) in [
                    ("as given", (a, b), Said::Ends),
                    ("swapped", (b, a), swapped),
                ] {
                    assert_eq!(said::<f64>(x, y, band), want, "{what}, {order}");
                    let boxed = said::<Interval>(x, y, band);
                    assert_eq!(boxed, want, "{what}, {order}, at Interval");
                }
            }
        }
    }
}

/// **The pose offers a corner its crossing**, which reads no end: an L and
/// a T, whose projections on the first line meet end to end or in a point.
#[test]
fn the_pose_offers_a_corners_crossing() {
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    for (what, b) in [
        ("L", ([1.0, 0.0, 0.0], [1.0, 1.0, 0.0])),
        ("T at an end", ([1.0, -0.5, 0.0], [1.0, 0.5, 0.0])),
        ("T inside", ([0.5, 0.0, 0.0], [0.5, 1.0, 0.0])),
    ] {
        let got = on_spans(at_points::<f64>((a, b)), |a, b| pose(a, b, band(1e-9))).unwrap();
        let Pose::Generic(cs) = &got else {
            panic!("{what}: {got:?}")
        };
        let [c] = cs.as_slice() else {
            panic!("{what}: {cs:?}")
        };
        let corner = Point3::from_array(b.0) + Vec3::new(0.0, -b.0[1], 0.0);
        assert!((c.point - corner).norm() < 1e-15, "{what}: {c:?}");
    }
}

/// **A run is told at its middle, by the farther of its ends**: over the
/// overlap the second line rises from `0.2ε` off the first to `0.8ε`, and
/// back in the other order.
#[test]
fn a_run_is_told_at_its_middle_by_its_worse_end() {
    let eps = 1e-9;
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    let up = ([0.4, 0.2 * eps, 0.0], [1.0, 0.8 * eps, 0.0]);
    let down = ([0.4, 0.8 * eps, 0.0], [1.0, 0.2 * eps, 0.0]);
    for (what, pair) in [
        ("up", (a, up)),
        ("down", (a, down)),
        ("up, swapped", (up, a)),
        ("down, swapped", (down, a)),
    ] {
        let m = met(pair, band(eps)).unwrap();
        let [p] = m.points.as_slice() else {
            panic!("{what}: {m:?}")
        };
        assert!((p.point.x - 0.7).abs() < 1e-6, "{what}: {:?}", p.point);
        let (Hit::On { margin: ma, .. }, Hit::On { margin: mb, .. }) = (p.on_a, p.on_b) else {
            panic!("{what}: {m:?}")
        };
        for margin in [ma, mb] {
            let worst = margin_at(margin);
            assert!((worst - 0.8 * eps).abs() < 1e-3 * eps, "{what}: {worst:e}");
        }
    }
}

/// A point margin's value, as it prints.
fn margin_at(m: geom_core::MarginDiag) -> f64 {
    format!("{m:e}").parse().unwrap()
}

/// **Two spans of one line that meet end to end are one curve**, met at the
/// end they share, and two that leave each other past it are not.
#[test]
fn spans_of_one_line_end_to_end_are_one_curve() {
    let eps = 1e-9;
    let a = ([0.0; 3], [1.0, 0.0, 0.0]);
    let (near, far) = ([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    for (b, want) in [
        ((near, far), Some(Sense::Same)),
        ((far, near), Some(Sense::Opposite)),
        ((near, [2.0, 60.0 * eps, 0.0]), None),
    ] {
        let m = met((a, b), band(eps)).unwrap();
        assert_eq!((word(&m), m.shared), (Said::Ends, want), "{b:?}");
    }
}

/// **Two lines in band of each other at one end of their overlap refuse by
/// that end's offset**, which stands on the log with the refusal: `0.5ε`
/// apart at one end and `5ε` at the other, their tilt in band too. Red
/// where the pair refuses by the tilt, or the offset is dropped from the
/// log.
#[test]
fn a_pair_refused_by_an_offset_logs_it() {
    let eps = 1e-9;
    let pair = (
        ([0.0; 3], [1.0, 0.0, 0.0]),
        ([-0.5, -1.75 * eps, 0.0], [1.5, 7.25 * eps, 0.0]),
    );
    let bracket = Bracket::open();
    let got = met(pair, band(eps));
    let log = bracket.finish().escalations;
    let Err(MeetRefusal {
        fault: MeetFault::Escalated(why),
        ..
    }) = got
    else {
        panic!("{got:?}")
    };
    let offset = EdgePairPose::Offset.erased();
    assert_eq!(why.predicate, offset);
    assert!(
        (margin_at(why.margin) - 5.0 * eps).abs() < 1e-3 * eps,
        "{why:?}"
    );
    assert!(log.iter().any(|e| e.predicate() == offset), "{log:?}");
}

/// **An offset in band that the tilt answers past leaves nothing**, no
/// escalation and no verdict of the other end's:
/// `5ε` below at one end of the overlap and `100ε` above at the other, the
/// pose is the crossing.
#[test]
fn an_offset_the_tilt_answers_past_is_off_the_log() {
    let eps = 1e-9;
    let pair = (
        ([0.0; 3], [1.0, 0.0, 0.0]),
        ([0.0, -5.0 * eps, 0.0], [1.0, 100.0 * eps, 0.0]),
    );
    let bracket = Bracket::open();
    let got = on_spans(at_points::<f64>(pair), |a, b| pose(a, b, band(eps)));
    let log = bracket.finish();
    assert!(
        matches!(&got, Ok(Pose::Generic(cs)) if cs.len() == 1),
        "{got:?}"
    );
    let offset = EdgePairPose::Offset.erased();
    assert!(
        log.escalations.iter().all(|e| e.predicate() != offset),
        "{:?}",
        log.escalations
    );
    assert!(
        log.verdicts.iter().all(|v| v.predicate != offset),
        "the tilt crosses the pair however far off either end stands"
    );
}

/// **An overlap within its own rounding of the band is no run**: two spans
/// of one line three kilometres long, `11ε` of them shared at
/// `ε = 10⁻¹²`, where each end is read to about `10ε`.
#[test]
fn an_overlap_inside_its_rounding_is_no_run() {
    let eps = 1e-12;
    let a = ([0.0; 3], [3e3, 0.0, 0.0]);
    let b = ([3e3 - 11.0 * eps, 0.0, 0.0], [6e3, 0.0, 0.0]);
    reads("11 ε of 3 km", (a, b), eps, Said::Refused);
}

/// **Two lines within the zero where they can meet, and past the band of
/// each other further on, are not one curve**: a centimetre, and a metre
/// that starts `5ε` short of its end and leaves its line by `30ε`. The
/// facing ends are in band, so the pair refuses, and claims no shared
/// curve in doing so.
#[test]
fn a_line_that_leaves_another_is_not_one_curve_with_it() {
    let eps = 1e-9;
    let a = ([0.0; 3], [0.01, 0.0, 0.0]);
    let on = |rise: f64| rising([0.01 - 5.0 * eps, 0.0, 0.0], 1.0, rise * eps);
    for (rise, want) in [(30.0, None), (0.0, Some(Sense::Same))] {
        for pair in [(a, on(rise)), (on(rise), a)] {
            let refused = met(pair, band(eps)).unwrap_err();
            assert_eq!(refused.shared, want, "{rise} ε");
        }
    }
}

// ---- The exact oracle.

type Q3 = [Q; 3];

fn exact(v: V) -> Q3 {
    v.map(Q::of)
}

fn sub(a: &Q3, b: &Q3) -> Q3 {
    [0, 1, 2].map(|i| a[i].sub(&b[i]))
}

fn dot(a: &Q3, b: &Q3) -> Q {
    let [x, y, z] = [0, 1, 2].map(|i| a[i].mul(&b[i]));
    x.add(&y).add(&z)
}

fn at(p: &Q3, d: &Q3, t: &Q) -> Q3 {
    [0, 1, 2].map(|i| p[i].add(&d[i].mul(t)))
}

fn least(a: Q, b: Q) -> Q {
    if a.le(&b) { a } else { b }
}

fn most(a: Q, b: Q) -> Q {
    if a.le(&b) { b } else { a }
}

/// A point's fraction along `s`, and its squared distance from `s`'s line.
fn on_line(p: &Q3, (s0, s1): &(Q3, Q3)) -> (Q, Q) {
    let d = sub(s1, s0);
    let t = dot(&sub(p, s0), &d).div(&dot(&d, &d));
    let off = sub(p, &at(s0, &d, &t));
    (t, dot(&off, &off))
}

/// What two stored segments do, measured exactly, in metres.
#[derive(Debug)]
struct Measured {
    /// Their least distance.
    apart: f64,
    /// The length of `b`'s projection on `a` that lies on `a`, negative
    /// where the two part by that much.
    beside: f64,
    /// `a`'s line's distances from `b`'s at the two ends of it.
    offsets: [f64; 2],
    /// Where the two lines pass each other; `None` for parallel ones.
    pass: Option<Pass>,
}

/// Where two lines pass each other, nearest.
#[derive(Debug)]
struct Pass {
    /// Their distance there.
    gap: f64,
    /// How far inside `a` the place is, and inside `b`: the metres to the
    /// nearer end, negative past it.
    inside: [f64; 2],
    /// The sine of their angle.
    sine: f64,
}

impl Pass {
    /// **Whether [`meet`] owes this pass a meeting**: the lines pass each
    /// other well turned and within the zero, at a place that is on either
    /// segment at an end, by its chord to it, or inside, clear of that end
    /// by more than the angle can bring the end into band.
    fn owed(&self, eps: f64, k: f64) -> bool {
        let clear = 1.001 * (k + 1.0) * eps / self.sine;
        let on = |inside: f64, off: f64| inside.hypot(off) < 0.999 * eps || inside > clear;
        self.sine > 0.2
            && self.gap < 0.999 * eps
            && on(self.inside[0], 0.0)
            && on(self.inside[1], self.gap)
    }
}

fn measure(a: Seg, b: Seg) -> Measured {
    let lift = |(p, q): Seg| (exact(p), exact(q));
    let (a, b) = (lift(a), lift(b));
    let (zero, one) = (Q::of(0.0), Q::of(1.0));
    let root = |sq: &Q| sq.ratio(&one).sqrt();
    let (da, db) = (sub(&a.1, &a.0), sub(&b.1, &b.0));
    let ([t0, t1], [s0, s1]) = (
        [&b.0, &b.1].map(|p| on_line(p, &a).0),
        [&a.0, &a.1].map(|p| on_line(p, &b).0),
    );
    let lo = most(zero.clone(), least(t0.clone(), t1.clone()));
    let hi = least(one.clone(), most(t0.clone(), t1.clone()));
    let offsets = [&lo, &hi].map(|t| root(&on_line(&at(&a.0, &da, t), &b).1));
    let beside = hi.sub(&lo).ratio(&one) * root(&dot(&da, &da));
    // The least distance: an end against the other segment, or the two
    // lines' own where they come nearest inside both.
    let held = |p: &Q3, s: &(Q3, Q3), d: &Q3, t: Q| {
        let t = least(one.clone(), most(zero.clone(), t));
        let off = sub(p, &at(&s.0, d, &t));
        dot(&off, &off)
    };
    let mut nearest = [
        held(&b.0, &a, &da, t0),
        held(&b.1, &a, &da, t1),
        held(&a.0, &b, &db, s0),
        held(&a.1, &b, &db, s1),
    ]
    .into_iter()
    .reduce(least)
    .unwrap();
    let w = sub(&b.0, &a.0);
    let (aa, ab, bb) = (dot(&da, &da), dot(&da, &db), dot(&db, &db));
    let det = aa.mul(&bb).sub(&ab.mul(&ab));
    let mut pass = None;
    if !det.le(&zero) {
        let (wa, wb) = (dot(&w, &da), dot(&w, &db));
        let t = wa.mul(&bb).sub(&wb.mul(&ab)).div(&det);
        let s = wa.mul(&ab).sub(&wb.mul(&aa)).div(&det);
        let off = sub(&at(&b.0, &db, &s), &at(&a.0, &da, &t));
        let gap = dot(&off, &off);
        let inside = |t: &Q, sq: &Q| least(t.clone(), one.sub(t)).ratio(&one) * root(sq);
        pass = Some(Pass {
            gap: root(&gap),
            inside: [inside(&t, &aa), inside(&s, &bb)],
            sine: root(&det.div(&aa.mul(&bb))),
        });
        if [&t, &s].into_iter().all(|x| zero.le(x) && x.le(&one)) {
            nearest = least(nearest, gap);
        }
    }
    Measured {
        apart: root(&nearest),
        beside,
        offsets,
        pass,
    }
}

fn add(a: V, b: V, s: f64) -> V {
    [0, 1, 2].map(|i| a[i] + b[i] * s)
}

/// A point and three unit directions square to each other.
fn frame(r: &mut fuzz::Rng) -> (V, V, V, V) {
    let mut unit = || loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        let n = v.norm();
        if n > 0.1 && n < 1.0 {
            return v / n;
        }
    };
    let a = unit();
    let w = loop {
        let w = a.cross(unit());
        if w.norm() > 0.1 {
            break w.normalize();
        }
    };
    let x = [0, 1, 2].map(|_| r.range(-2.0, 2.0));
    (x, a.to_array(), w.to_array(), a.cross(w).to_array())
}

/// Two segments near the band of each other: crossing or passing at any
/// angle, near an end of either half the time; nearly parallel; along one
/// line, overlapping by about the band; leaving one point; or a junction,
/// one line passing the other within about the zero of its end, at a place
/// inside the first (a T) or as near an end of it (an L).
pub(super) fn draw(r: &mut fuzz::Rng, eps: f64) -> (&'static str, Seg, Seg) {
    let (x, a, w, n) = frame(r);
    let (la, lb) = (r.log_uniform(1e-2, 3.0), r.log_uniform(1e-2, 3.0));
    let turned = |phi: f64| add(a.map(|c| c * phi.cos()), w, phi.sin());
    let place = |r: &mut fuzz::Rng, len: f64| {
        let at = if r.unit() < 0.5 {
            r.range(-3.0, 30.0) * eps
        } else {
            r.range(-0.2, 0.5) * len
        };
        if r.unit() < 0.5 { at } else { len - at }
    };
    let gap = if r.unit() < 0.3 {
        0.0
    } else {
        r.range(0.0, 20.0) * eps
    };
    let shallow = r.log_uniform(0.1 * eps / la.max(lb), 1e4 * eps / la.min(lb));
    match r.below(5) {
        kind @ (0 | 1) => {
            let (what, phi) = if kind == 0 {
                ("any angle", r.log_uniform(1e-3, 1.57))
            } else {
                ("shallow", shallow)
            };
            let (sa, sb) = (place(r, la), place(r, lb));
            let (b, y) = (turned(phi), add(x, n, gap));
            (
                what,
                (add(x, a, -sa), add(x, a, la - sa)),
                (add(y, b, -sb), add(y, b, lb - sb)),
            )
        }
        2 => {
            let from = add(add(x, a, la - r.range(-15.0, 40.0) * eps), w, gap);
            let to = add(from, a, lb);
            let b = if r.unit() < 0.5 {
                (from, to)
            } else {
                (to, from)
            };
            ("one line", (x, add(x, a, la)), b)
        }
        3 => {
            let near = |r: &mut fuzz::Rng, len: f64| {
                let at = r.range(-1.5, 1.5) * eps;
                if r.unit() < 0.5 { at } else { len - at }
            };
            let sa = near(r, la);
            let (what, sb) = if r.unit() < 0.5 {
                ("a T", r.range(0.2, 0.8) * lb)
            } else {
                ("an L", near(r, lb))
            };
            let (b, y) = (
                turned(r.range(0.05, 1.57)),
                add(x, n, r.range(0.0, 1.3) * eps),
            );
            (
                what,
                (add(x, a, -sa), add(x, a, la - sa)),
                (add(y, b, -sb), add(y, b, lb - sb)),
            )
        }
        _ => {
            let phi = if r.unit() < 0.5 {
                shallow
            } else {
                std::f64::consts::PI - shallow
            };
            (
                "one point",
                (x, add(x, a, la)),
                (x, add(x, turned(phi), lb)),
            )
        }
    }
}

/// **No answer on two lines is false, and no run is missed**, against the
/// segments measured exactly ([`measure`]), in both orders, at `f64` and at
/// `Interval`, and at both ends of the range of `K`:
/// - a meeting inside both is at segments within `ε`, and no meeting at
///   segments past `ε` of each other;
/// - a meeting at an end is at segments within `2ε`: it is a point of
///   which each span's end stands within `ε` by its chord, or the span
///   itself does (the end rule, `span`'s module docs);
/// - lines within `ε` at both ends of an overlap longer than `Kε` share a
///   run, and a run is read of no others;
/// - lines that pass each other within `ε`, well turned, meet
///   ([`Pass::owed`]).
///
/// A measure within a thousandth of the mark it is held to is left out: a
/// carrier's direction is the segment's, rounded.
#[test]
fn every_reading_of_two_lines_holds_of_the_segments() {
    let mut r = fuzz::start("lines-beside");
    let (under, over) = (
        |m: f64, of: f64| m < 0.999 * of,
        |m: f64, of: f64| m > 1.001 * of,
    );
    for (eps, k) in [(1e-6, K), (1e-9, K), (1e-9, LOW_K)] {
        for _ in 0..fuzz::scaled(30) {
            let (what, a, b) = draw(&mut r, eps);
            for (a, b) in [(a, b), (b, a)] {
                let m = measure(a, b);
                let on = m.offsets.iter().all(|&d| under(d, eps));
                let must_run = on && over(m.beside, k * eps);
                let off = m.offsets.iter().any(|&d| over(d, eps));
                let owed = m.pass.as_ref().is_some_and(|p| p.owed(eps, k));
                let band = band_at(eps, k);
                for got in [said::<f64>(a, b, band), said::<Interval>(a, b, band)] {
                    let why = || {
                        format!(
                            "{what}, ε {eps:e}, K {k}: {got:?} of {m:?}, a {a:?}, b {b:?}; {}",
                            fuzz::replay()
                        )
                    };
                    let ran = matches!(got, Said::Run(_));
                    assert!(!must_run || ran, "a run missed: {}", why());
                    assert!(
                        !ran || !(off || under(m.beside, k * eps)),
                        "no run there: {}",
                        why()
                    );
                    match got {
                        Said::Nowhere => assert!(!under(m.apart, eps), "a miss: {}", why()),
                        Said::Refused => assert!(!owed, "a meeting refused: {}", why()),
                        Said::Ends => {
                            assert!(!over(m.apart, 2.0 * eps), "no meeting there: {}", why());
                        }
                        Said::Run(_) | Said::Inside => {
                            assert!(!over(m.apart, eps), "no meeting there: {}", why());
                        }
                    }
                }
            }
        }
    }
}

/// The second segment's `t` past the first's end along it, `length` of
/// overlap and `off` across, as `f64` or a box.
fn beside_by<T: geom::StoresFoot>(length: T, off: T) -> Option<super::Indeterminate> {
    let f = T::from_f64;
    let line = |from: Point3<T>| Curve3::line(from, UnitVec3::along(Vec3::unit_x()));
    let (a, b) = (
        line(Point3::new(f(0.0), f(0.0), f(0.0))),
        line(Point3::new(f(1.0) - length, off, f(0.0))),
    );
    let whole = (f(0.0), f(1.0));
    super::pose::run_left_open(&Span::new(&a, whole), &Span::new(&b, whole), band(1e-9))
}

/// **A run is open over a box that some members run in and some do not**,
/// each reading asked at the one edge of the band that parts them, and
/// nothing is open at a point scalar, in the gap or out of it.
#[test]
fn a_run_is_open_where_members_part() {
    let on = |lo: f64, hi: f64| Interval::from_bounds(lo * 1e-9, hi * 1e-9);
    for (length, off, open) in [
        ((1e5, 1e5), (0.5, 1.5), true),
        ((1e5, 1e5), (0.2, 0.8), false),
        ((1e5, 1e5), (1.5, 20.0), false),
        ((8.0, 12.0), (0.5, 0.5), true),
        ((2.0, 8.0), (0.5, 0.5), false),
    ] {
        let read = beside_by(on(length.0, length.1), on(off.0, off.1));
        assert_eq!(read.is_some(), open, "{length:?} {off:?}: {read:?}");
        for (length, off) in [(length.0, off.0), (length.1, off.1)] {
            let member = beside_by(length * 1e-9, off * 1e-9);
            assert!(member.is_none(), "{length} {off}: {member:?}");
        }
    }
}

/// **An offset that no member meets leaves no run open**, past an overlap
/// whose length is left undecided ahead of it.
#[test]
fn an_offset_no_member_meets_leaves_no_run_open() {
    let length = Interval::from_bounds(8e-9, 12e-9);
    assert!(beside_by(length, Interval::from_bounds(0.5e-9, 0.5e-9)).is_some());
    assert!(beside_by(length, Interval::from_bounds(5e-9, 5e-9)).is_none());
}

/// **One end of the overlap off the other line at every member leaves no run
/// open**, where the lines meet at the other end, their tilt is slighter than
/// the one that keeps every pair from a run, and the overlap's length is open.
#[test]
fn an_overlap_off_the_line_at_one_end_leaves_no_run_open() {
    let f = <Interval as geom_core::Real>::from_f64;
    let zero = f(0.0);
    let first = Curve3::line(
        Point3::new(zero, zero, zero),
        UnitVec3::along(Vec3::unit_x()),
    );
    let open = |tilt: f64| {
        let start = f(1.0) - Interval::from_bounds(8e-9, 12e-9);
        let along = UnitVec3::along(Vec3::new(f(1.0), f(tilt), zero));
        let second = Curve3::line(Point3::new(start, zero, zero), along);
        let whole = (zero, f(1.0));
        super::pose::run_left_open(
            &Span::new(&first, whole),
            &Span::new(&second, whole),
            band(1e-9),
        )
    };
    // At the first's stop the second stands off by the tilt over 8 to 12 zeros.
    assert!(open(0.16).is_none(), "1.3 to 1.9 zeros off");
    assert!(open(0.01).is_some(), "within the zero at both ends");
}
