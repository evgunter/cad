//! **The router's parallel margin is read at the offset's own rate** (the
//! pose's module docs, "The router"): two lines' offset moves `s` per
//! metre along the first, so the margin holds no quotient and two lines
//! at right angles read a finite margin that says nothing, at every
//! scalar.
//! The rows read the router's answer (`EdgePairPose::StandsApart`:
//! Positive apart, Zero not) and every escalation off the recorder, at
//! `f64`, `Interval` and `Sym<Interval>`, and at the duals where a row
//! says so. The margin itself is an attempt of that question and is on no
//! log.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_pair::pose::EdgePairPose;
use geom::Curve3;
use geom_core::k_stats::{Bracket, margin_watch};
use geom_core::sym::with_session;
use geom_core::{Dual, Interval, Point3, Real, Sign, Size, Sym, SymBudget, UnitVec3, Vec3};

use super::meet_rows::{ZERO, band, u_for};
use super::pose::{Pose, pose};
use super::span::Span;

/// A carrier, built at each scalar from its stated data (a direction
/// is not carried into a box lane, only built there).
#[derive(Clone, Copy)]
enum Carrier {
    /// A line through a point along a direction.
    Line([f64; 3], [f64; 3]),
    /// A circle: centre, axis, radius.
    Circle([f64; 3], [f64; 3], f64),
    /// An ellipse: centre, axis, major direction, semi-axes.
    Ellipse([f64; 3], [f64; 3], [f64; 3], f64, f64),
}

fn line(o: [f64; 3], d: [f64; 3]) -> Carrier {
    Carrier::Line(o, d)
}

fn circle(c: [f64; 3], axis: [f64; 3], r: f64) -> Carrier {
    Carrier::Circle(c, axis, r)
}

impl Carrier {
    fn at<T: Real>(self) -> Curve3<T> {
        let p = |x: [f64; 3]| Point3::from_array(x).map(T::from_f64);
        let v = |x: [f64; 3]| Vec3::from_array(x).map(T::from_f64);
        match self {
            Carrier::Line(o, d) => Curve3::line(p(o), UnitVec3::squared(v(d))),
            Carrier::Circle(c, axis, r) => {
                let u = u_for(Vec3::from_array(axis).normalize());
                Curve3::circle(
                    p(c),
                    v(axis),
                    Size::fixture(T::from_f64(r)),
                    u.map(T::from_f64),
                )
            }
            Carrier::Ellipse(c, axis, u, a, b) => Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(p(c), v(axis), v(u)),
                Size::fixture(T::from_f64(a)),
                Size::fixture(T::from_f64(b)),
            )),
        }
    }
}

/// What one read of a pair leaves: the pose's kind, how many of its
/// candidates state a window (the polish's), the router's apart answers
/// and the clear screen's verdicts, and every escalation's predicate.
#[derive(Debug, PartialEq)]
struct Read {
    pose: Result<&'static str, String>,
    windows: usize,
    apart: Vec<Sign>,
    clear: Vec<Sign>,
    escalated: Vec<geom_core::Predicate>,
}

fn kind<T: Real>(p: &Pose<T>) -> &'static str {
    match p {
        Pose::Apart => "Apart",
        Pose::Coincident { .. } => "Coincident",
        Pose::Generic(_) => "Generic",
        _ => "other",
    }
}

/// A span: its carrier and its parameters.
type Side = (Carrier, (f64, f64));

/// `pose` of the two spans lifted to `T`, with what the recorder logged.
fn read_at<T: geom::StoresFoot>((a, sa): &Side, (b, sb): &Side) -> Read {
    let i = T::from_f64;
    let (ca, cb) = (a.at::<T>(), b.at::<T>());
    let bracket = Bracket::open();
    let got = pose(
        &Span::new(&ca, (i(sa.0), i(sa.1))),
        &Span::new(&cb, (i(sb.0), i(sb.1))),
        band(),
    );
    let log = bracket.finish();
    let signs = |name| {
        let named = log.verdicts.iter().filter(|v| v.predicate == name);
        named.map(|v| v.sign).collect()
    };
    let windows = match &got {
        Ok(Pose::Generic(found)) => found.iter().filter(|c| c.bound.is_some()).count(),
        _ => 0,
    };
    Read {
        pose: got.as_ref().map(kind).map_err(|f| format!("{f:?}")),
        windows,
        apart: signs(EdgePairPose::StandsApart.erased()),
        clear: signs(EdgePairPose::Clear.erased()),
        escalated: log.escalations.iter().map(|e| e.predicate()).collect(),
    }
}

type Pair = (Side, Side);

/// The pair at `f64`, `Interval` and `Sym<Interval>`.
fn three_lanes((a, b): &Pair) -> [(&'static str, Read); 3] {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let (sym, _) = with_session(budget, || read_at::<Sym<Interval>>(a, b));
    [
        ("f64", read_at::<f64>(a, b)),
        ("Interval", read_at::<Interval>(a, b)),
        ("Sym<Interval>", sym),
    ]
}

/// Square corners: two unit edges leaving one point at right angles,
/// along the axes and turned off them. The turned pairs' directions
/// round, so their sine reads `1 ± ulp` and, at the box scalars, the
/// overlap's length an enclosure of width a few ulps about zero.
fn square_corners() -> Vec<(&'static str, Pair)> {
    let (t, u) = (0.3f64, 1.1f64);
    let o = [1.5, -0.7, 2.0];
    vec![
        (
            "x̂ against ŷ",
            (
                (line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0)),
                (line([0.0; 3], [0.0, 1.0, 0.0]), (0.0, 1.0)),
            ),
        ),
        (
            "(1, 1, 0) against (1, −1, 0): the dot exactly zero, off the axes",
            (
                (line([0.2, 0.3, 0.5], [1.0, 1.0, 0.0]), (0.0, 1.0)),
                (line([0.2, 0.3, 0.5], [1.0, -1.0, 0.0]), (0.0, 1.0)),
            ),
        ),
        (
            "turned 0.3 about ẑ and tilted 1.1: the dot ±ulp",
            (
                (line(o, [t.cos(), t.sin(), 0.0]), (0.0, 2.0)),
                (
                    line(o, [-t.sin() * u.cos(), t.cos() * u.cos(), u.sin()]),
                    (0.0, 0.5),
                ),
            ),
        ),
    ]
}

/// A line square to a tilted circle's plane, leaving its rim: the
/// router's other caller, whose rate `|d̂·n̂|` is 1 here.
fn square_to_a_plane() -> Pair {
    (
        (line([1.0, 0.0, 0.0], [0.0, 0.6, 0.8]), (0.0, 1.0)),
        (circle([0.0; 3], [0.0, 0.6, 0.8], 1.0), (-0.5, 0.5)),
    )
}

/// **Two square edges meeting at one point route alike at every scalar,
/// with no escalation left**: each lane reads the crossing, answers that
/// the pair does not stand apart, and logs nothing undecided. Red where
/// the rate is `s/c` (the box scalars read `1/[0,0]`, `Invalid`, on the
/// axes).
#[test]
fn square_edges_meeting_at_a_point_route_alike_with_nothing_escalated() {
    for (label, pair) in square_corners() {
        let lanes = three_lanes(&pair);
        for (lane, read) in &lanes {
            assert_eq!(
                read,
                &Read {
                    pose: Ok("Generic"),
                    windows: 0,
                    apart: vec![Sign::Zero],
                    clear: vec![],
                    escalated: vec![],
                },
                "{label} at {lane}"
            );
        }
    }
}

/// **A line leaving a circle's rim square to its plane reads its
/// parallel margin alike at every scalar**: not apart, never undecided.
/// The polish that places the meeting logs escalations of its own
/// (`geom::CarrierRead::PieceClearBy`), which this row does not read.
/// Red where the rate is a quotient the box scalars cannot read.
#[test]
fn a_line_square_to_a_conics_plane_is_not_apart_from_it_at_any_scalar() {
    for (lane, read) in three_lanes(&square_to_a_plane()) {
        assert_eq!(
            (read.pose, read.apart),
            (Ok("Generic"), vec![Sign::Zero]),
            "at {lane}"
        );
        assert!(
            !read.escalated.contains(&EdgePairPose::StandsApart.erased()),
            "at {lane}: {:?}",
            read.escalated
        );
    }
}

/// **The clear screen reads a zero gap alike at every scalar, and
/// prunes nothing there**: a line leaving a circle's rim square to its
/// plane, whose reach `ℓ` is the escalation `e` itself and whose
/// clearance is zero. The window's distance from the second carrier is
/// bounded below by nothing, so the screen reads Zero at `f64`,
/// `Interval` and `Sym<Interval>` and escalates at none, and the polish
/// goes on to state its window. Red where the margin is `clear − ℓ`
/// unclamped (`−e`, on the band's edge: Negative at `f64`, in band at the
/// box scalars), and where the screen clears the meeting's window.
#[test]
fn the_clear_screen_reads_a_zero_gap_alike_at_every_scalar() {
    for (lane, read) in three_lanes(&square_to_a_plane()) {
        assert_eq!(read.pose, Ok("Generic"), "at {lane}");
        assert!(read.windows > 0, "at {lane}: no polished window: {read:?}");
        assert!(
            !read.clear.is_empty() && read.clear.iter().all(|s| *s == Sign::Zero),
            "at {lane}: the clear screen's verdicts {:?}",
            read.clear
        );
        assert!(
            !read.escalated.contains(&EdgePairPose::Clear.erased()),
            "at {lane}: the clear screen escalated: {:?}",
            read.escalated
        );
    }
}

/// **`f64` decides no margin through an infinity here**: no margin the
/// funnel classifies while reading the square corners is `±∞`. Red where
/// the rate is `s/c` with `c` reading `0.0`: `f64` takes `+∞` for the
/// rate and decides the margin `−∞` Negative.
#[test]
fn f64_decides_no_square_corner_through_an_infinity() {
    let plane = ("square to a plane", square_to_a_plane());
    for (label, pair) in square_corners().into_iter().chain([plane]) {
        let watch = margin_watch::watch(&[f64::INFINITY, f64::NEG_INFINITY]);
        let read = read_at::<f64>(&pair.0, &pair.1);
        let hits = watch.finish();
        assert!(hits.is_empty(), "{label}: {hits:?} ({read:?})");
    }
}

/// **Pairs apart past the offset's variation read apart at every
/// scalar, with nothing escalated**: two near-parallel unit spans a
/// micrometre apart, tilted `10⁻⁷`; two spans at 45° a metre apart
/// across; and two at 70° half a metre apart across, over a metre of
/// overlap, whose offset at the middle (0.69) is past `s·L/2` (0.47) and
/// short of `(s/c)·L/2` (1.37). Red where the rate is `s/c` (the 70°
/// pair), and where the rate is `1` for every pair.
#[test]
fn near_parallel_and_far_skew_pairs_read_apart() {
    let (c, s70) = (70f64.to_radians().cos(), 70f64.to_radians().sin());
    let pairs: [(&str, Pair); 3] = [
        (
            "near-parallel, a micrometre apart",
            (
                (line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0)),
                (line([0.0, 1e-6, 0.0], [1.0, 1e-7, 0.0]), (0.0, 1.0)),
            ),
        ),
        (
            "at 45°, a metre apart across",
            (
                (line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0)),
                (line([0.0, 0.0, 1.0], [1.0, 1.0, 0.0]), (0.0, 0.5)),
            ),
        ),
        (
            "at 70°, half a metre apart across",
            (
                (line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0)),
                (line([0.0, 0.0, 0.5], [c, s70, 0.0]), (0.0, 1.0 / c)),
            ),
        ),
    ];
    for (label, pair) in pairs {
        for (lane, read) in three_lanes(&pair) {
            assert_eq!(
                read,
                Read {
                    pose: Ok("Apart"),
                    windows: 0,
                    apart: vec![Sign::Positive],
                    clear: vec![],
                    escalated: vec![],
                },
                "{label} at {lane}"
            );
        }
    }
}

/// **A steep pair that meets near the overlap's end is not read
/// apart**: a unit span along `x̂` and one at 70° crossing it at 0.95,
/// long enough that its projection covers the whole unit span. The
/// offset at the overlap's middle is `0.45·sin 70°` (0.42), short of
/// `s·L/2` (0.47) by the meeting, so the parallel margin is negative and
/// the crossing is read, at every scalar. Red where the rate is taken
/// below `s` (at `s/2` the margin reads 0.19, positive, and the meeting
/// is lost): the row that the parallel argument's soundness rests on.
#[test]
fn a_steep_pair_meeting_near_the_overlaps_end_reads_its_crossing() {
    let (c, s70) = (70f64.to_radians().cos(), 70f64.to_radians().sin());
    let pair: Pair = (
        (line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0)),
        (line([0.95, 0.0, 0.0], [c, s70, 0.0]), (-1.0 / c, 0.1 / c)),
    );
    for (lane, read) in three_lanes(&pair) {
        assert_eq!(
            (read.pose, read.apart),
            (Ok("Generic"), vec![Sign::Zero]),
            "at {lane}"
        );
    }
}

/// **Square corners route alike at the duals too**: a dual decides on
/// its value, so `Dual<f64>` and `Dual<Interval>` read what `f64` and
/// `Interval` read, with nothing escalated. Red where the rate is `s/c`
/// (`Dual<Interval>` reads `1/[0,0]`, `Invalid`).
#[test]
fn square_edges_meeting_at_a_point_route_alike_at_the_duals() {
    for (label, (a, b)) in square_corners() {
        let lanes = [
            ("Dual<f64>", read_at::<Dual<f64>>(&a, &b)),
            ("Dual<Interval>", read_at::<Dual<Interval>>(&a, &b)),
        ];
        for (lane, read) in lanes {
            assert_eq!(
                read,
                Read {
                    pose: Ok("Generic"),
                    windows: 0,
                    apart: vec![Sign::Zero],
                    clear: vec![],
                    escalated: vec![],
                },
                "{label} at {lane}"
            );
        }
    }
}

/// A pair at `degrees` whose projections on the first line share one
/// point: an obtuse corner, two unit edges leaving one point with the
/// second running back along the first, and a tee, the second leaving the
/// first's interior half-way along and the first cut there.
fn end_meetings(degrees: f64) -> [(&'static str, Pair); 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let p = [0.2, 0.3, 0.5];
    let x = line(p, [1.0, 0.0, 0.0]);
    let (back, on) = (line(p, [-cos, sin, 0.0]), line(p, [cos, sin, 0.0]));
    [
        ("corner", ((x, (0.0, 1.0)), (back, (0.0, 1.0)))),
        ("tee", ((x, (-0.5, 0.5)), (on, (0.0, 1.0)))),
    ]
}

/// **A pair that meets at an end of its overlap reads its crossing at
/// every angle and leaves nothing undecided.** Its parallel margin is
/// `−rate·(ρ + 2e)` whatever the overlap's length, so it is zero up to
/// about 3°, in the band's gap to 30° and past it above, and is short of
/// apart at every one. Red where the margin's own reading is on the log
/// (an escalation from 3° to 30°, and an answer whose sign turns at each
/// end of that).
#[test]
fn a_pair_meeting_at_an_end_of_its_overlap_leaves_nothing_undecided() {
    for degrees in [1.0, 2.8, 3.0, 5.0, 10.0, 20.0, 29.5, 31.0, 45.0, 60.0, 89.0] {
        for (label, pair) in end_meetings(degrees) {
            for (lane, read) in three_lanes(&pair) {
                assert_eq!(
                    read,
                    Read {
                        pose: Ok("Generic"),
                        windows: 0,
                        apart: vec![Sign::Zero],
                        clear: vec![],
                        escalated: vec![],
                    },
                    "{label} at {degrees}°, {lane}"
                );
            }
        }
    }
}

/// The record of [`pose`] on two lines of length `length` leaving the
/// origin: the first along `x̂`, the second along `(1, slope, 0)`, lifted
/// `lift` along `ẑ` at the first's start.
fn corner_record<T: geom::StoresFoot>(
    length: f64,
    slope: T,
    lift: T,
) -> geom_core::k_stats::Recorded {
    let (zero, one) = (T::zero(), T::one());
    let a = Curve3::line(Point3::origin(), UnitVec3::exact_x());
    let along = UnitVec3::squared(Vec3::new(one, slope, zero));
    let b = Curve3::line(Point3::new(zero, zero, lift), along);
    let span = (zero, T::from_f64(length));
    let bracket = Bracket::open();
    let got = pose(&Span::new(&a, span), &Span::new(&b, span), band());
    let log = bracket.finish();
    assert!(got.is_ok(), "{got:?}");
    log
}

/// The router's own entries of a record: its answers, in order, and the
/// escalations under its rows.
fn router(log: &geom_core::k_stats::Recorded) -> (Vec<(geom_core::Predicate, Sign)>, usize) {
    let rows = [
        EdgePairPose::StandsApart,
        EdgePairPose::EndToEnd,
        EdgePairPose::RunsLevel,
        EdgePairPose::StandsOff,
        EdgePairPose::Parallel,
        EdgePairPose::Gap,
        EdgePairPose::Tilt,
        EdgePairPose::Offset,
    ]
    .map(EdgePairPose::erased);
    let answers = log.verdicts.iter().filter(|v| rows.contains(&v.predicate));
    let open = log.escalations.iter().map(|e| e.predicate());
    (
        answers.map(|v| (v.predicate, v.sign)).collect(),
        open.filter(|p| rows.contains(p)).count(),
    )
}

/// **A box over which the router's readings part records what its members
/// do.** A millimetre corner whose sine runs across `0.05`, where the
/// parallel margin leaves the zero for the gap: zero at the shallow end,
/// in the gap at the steep one, and undecided over the box. All answer
/// that the pair does not stand apart, and the record is one. Red where
/// the margin's reading, or its escalation, is on the log.
#[test]
fn a_box_whose_parallel_margin_leaves_the_zero_records_what_its_members_do() {
    let slope = |by: f64| {
        let sine = 0.05 * (1.0 + by);
        (sine / (1.0 - sine * sine).sqrt(), 20.0 * ZERO * sine)
    };
    let ((lo, zero), (hi, gap)) = (slope(-1e-6), slope(1e-6));
    assert!(zero < ZERO && gap > ZERO, "the premise");
    let members = [lo, slope(0.0).0, hi].map(|s| router(&corner_record::<f64>(1e-3, s, 0.0)));
    let boxed = router(&corner_record(
        1e-3,
        Interval::from_bounds(lo, hi),
        Interval::from_f64(0.0),
    ));
    assert_eq!(boxed.1, 0, "nothing undecided over the box: {boxed:?}");
    for member in members {
        assert_eq!(member, boxed);
    }
}

/// **A box that holds a pair apart and a pair that is not is undecided,
/// though its tilt is definite.** A second line lifted off the corner: at
/// `0` the two cross, and at `1` they stand apart past the overlap's
/// variation, which are two answers. Over a box that holds both the tilt is
/// a crossing at every member, and answering by it would record "not
/// apart" where a member records "apart". The question's one escalation
/// stays instead, so a leaf bisects. Red where the tilt answers for a
/// margin some member decides.
#[test]
fn a_box_that_holds_a_pair_apart_is_left_undecided_where_its_tilt_is_definite() {
    let apart = EdgePairPose::StandsApart.erased();
    let said = |log: &geom_core::k_stats::Recorded| {
        let (answers, open) = router(log);
        (answers.first().copied(), open)
    };
    let meeting = corner_record::<f64>(1.0, 1.0, 0.0);
    assert_eq!(said(&meeting), (Some((apart, Sign::Zero)), 0));
    let parted = corner_record::<f64>(1.0, 1.0, 1.0);
    assert_eq!(said(&parted), (Some((apart, Sign::Positive)), 0));
    let boxed = corner_record(
        1.0,
        Interval::from_f64(1.0),
        Interval::from_bounds(0.0, 1.0),
    );
    let named: Vec<_> = boxed
        .escalations
        .iter()
        .map(|e| e.predicate())
        .filter(|&p| p == apart)
        .collect();
    assert_eq!(named, [apart], "{boxed:?}");
}

/// Steps either side of a threshold, in units of the pad's own term
/// `u = rate·e` (floored at `10⁻¹²` m, past the offsets' rounding at
/// these coordinates), and whether the pair is certified there.
const STEPS: [(f64, bool); 4] = [(-1.5, false), (-0.5, false), (0.5, true), (1.5, true)];

/// **Where the parallel argument starts to hold, against the form
/// written out**: a pair is certified from the height
/// `h* = E + rate·(L/2 + 2e)` (`E = e` the escalation, the offset read
/// `h` at the overlap's middle), and not below it, at every scalar.
///
/// - Two lines: a span of length `l` on `x̂` under a line at angle `θ` in
///   the plane `z = h`, crossing over the span's middle and covering it
///   (overlap `l`, offset `h`, rate `sin θ`), over 7 angles and 4 lengths.
///   They stand `h` apart all along, which their offsets at the overlap's
///   ends say too (`held_off`): below `E + 2·rate·e` they are certified
///   nowhere, and from it where the drift over the overlap's half, `D`, is
///   no more than `E`. That reading is along the middle's direction, the
///   sum of two offsets of about `D` that leaves `h`. Its rounding `r`
///   turns the direction by `r/h`, and the least reading by `D·r/h`, which
///   a drift far past `h` makes the larger part of the pad `2·rate·e`:
///   the row asks nothing between the two heights there.
/// - A line and an ellipse (semi-axes 2 and 1, in `z = 0`): a line
///   through `(0, 0, h)` at `θ` out of the plane along the major axis,
///   covering the ellipse's extent (overlap `4·cos θ`, height at the
///   middle `h·cos²θ`, rate `sin θ`), over 5 angles. The router's own
///   answer is read there: the spans' own bounds
///   (`EdgePairPose::SpanClear`) may part a pair below `h*`.
///
/// Below `h*` by half a step no scalar's router reads the pair apart, and
/// from half a step above every scalar's does. Red where the rate is taken below its
/// own (`rate/2`: certified below `h*`), where the ellipse's overlap has
/// its half read as a quarter, where the pad is `e` (below), and where the
/// pad is `3e` (above, at the steeper angles).
#[test]
fn the_parallel_argument_starts_at_the_offsets_own_threshold() {
    let e = 10.0 * ZERO;
    let step = |rate: f64| (rate * e).max(1e-12);
    for theta in [1e-9_f64, 1e-6, 1e-3, 0.1, 0.5, 1.0, 1.4] {
        for l in [1e-3_f64, 0.1, 1.0, 10.0] {
            let (s, c) = theta.sin_cos();
            let (least, starts) = (e + s * 2.0 * e, e + s * (l / 2.0 + 2.0 * e));
            for (k, certified) in STEPS {
                let mut heights = vec![if certified { starts } else { least }];
                // The drift the ends' reading is held to (above).
                if s * l / 2.0 <= e {
                    heights.push(least);
                }
                for start in heights {
                    let h = start + k * step(s);
                    let cover = 2.0 * l / c;
                    let pair = (
                        (line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, l)),
                        (line([l / 2.0, 0.0, h], [c, s, 0.0]), (-cover, cover)),
                    );
                    for (lane, read) in three_lanes(&pair) {
                        assert_eq!(
                            read.pose == Ok("Apart"),
                            certified,
                            "two lines, θ = {theta}, l = {l}, {k} steps from {start:e}, \
                             at {lane}: {read:?}"
                        );
                    }
                }
            }
        }
    }
    for theta in [1e-6_f64, 1e-3, 0.1, 0.5, 1.0] {
        let (s, c) = theta.sin_cos();
        let starts = (e + s * (2.0 * c + 2.0 * e)) / (c * c);
        for (k, certified) in STEPS {
            let h = starts + k * step(s) / (c * c);
            let pair = (
                (line([0.0, 0.0, h], [c, 0.0, s]), (-4.0, 4.0)),
                (
                    Carrier::Ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 2.0, 1.0),
                    (0.0, std::f64::consts::TAU - 0.1),
                ),
            );
            for (lane, read) in three_lanes(&pair) {
                assert_eq!(
                    read.apart == [Sign::Positive],
                    certified,
                    "a line and an ellipse, θ = {theta}, {k} steps from h*, at {lane}: {read:?}"
                );
            }
        }
    }
}
