//! **The router's parallel margin is read at the offset's own rate** (the
//! pose's module docs, "The router"): two lines' offset moves `s` per
//! metre along the first, so the margin holds no quotient and two lines
//! at right angles read a finite margin that says nothing, at every
//! scalar.
//! The rows read the parallel verdicts and every escalation off the
//! recorder, at `f64`, `Interval` and `Sym<Interval>`.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::k_stats::{Bracket, margin_watch};
use geom_core::sym::with_session;
use geom_core::{Decide, Interval, Point3, Real, Sign, Size, Sym, SymBudget, UnitVec3, Vec3};

use super::meet_rows::{band, u_for};
use super::pose::{Pose, pose};
use super::span::Span;

const PARALLEL: &str = "curve_pair_pose_parallel";

/// A carrier, built at each scalar from its stated data (a direction
/// is not carried into a box lane, only built there).
#[derive(Clone, Copy)]
enum Carrier {
    /// A line through a point along a direction.
    Line([f64; 3], [f64; 3]),
    /// A circle: centre, axis, radius.
    Circle([f64; 3], [f64; 3], f64),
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
        }
    }
}

/// What one read of a pair leaves: the pose's kind, the parallel
/// verdicts, and every escalation's predicate.
#[derive(Debug, PartialEq)]
struct Read {
    pose: Result<&'static str, String>,
    parallel: Vec<Sign>,
    escalated: Vec<&'static str>,
}

fn kind<T: Real>(p: &Pose<T>) -> &'static str {
    match p {
        Pose::Apart => "Apart",
        Pose::Parallel => "Parallel",
        Pose::Coincident { .. } => "Coincident",
        Pose::Generic(_) => "Generic",
        _ => "other",
    }
}

/// A span: its carrier and its parameters.
type Side = (Carrier, (f64, f64));

/// `pose` of the two spans lifted to `T`, with what the recorder logged.
fn read_at<T: Decide>((a, sa): &Side, (b, sb): &Side) -> Read {
    let i = T::from_f64;
    let (ca, cb) = (a.at::<T>(), b.at::<T>());
    let bracket = Bracket::open();
    let got = pose(
        &Span::new(&ca, (i(sa.0), i(sa.1))),
        &Span::new(&cb, (i(sb.0), i(sb.1))),
        band(),
    );
    let log = bracket.finish();
    Read {
        pose: got.as_ref().map(kind).map_err(|f| format!("{f:?}")),
        parallel: log
            .verdicts
            .iter()
            .filter(|v| v.predicate == PARALLEL)
            .map(|v| v.sign)
            .collect(),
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
/// with no escalation left**: each lane reads the crossing, decides the
/// parallel margin Negative, and logs nothing undecided. Red where the
/// rate is `s/c` (the box scalars read `1/[0,0]`, `Invalid`, on the
/// axes), and where the pad is `e` rather than `2e` (the turned corners'
/// margin, `−s·e` with `s` at `1 ± ulp`, straddles the escalation edge).
#[test]
fn square_edges_meeting_at_a_point_route_alike_with_nothing_escalated() {
    for (label, pair) in square_corners() {
        let lanes = three_lanes(&pair);
        for (lane, read) in &lanes {
            assert_eq!(
                read,
                &Read {
                    pose: Ok("Generic"),
                    parallel: vec![Sign::Negative],
                    escalated: vec![],
                },
                "{label} at {lane}"
            );
        }
    }
}

/// **A line leaving a circle's rim square to its plane reads its
/// parallel margin alike at every scalar**: Negative, never in band. The
/// polish that places the meeting logs escalations of its own
/// (`curve_carrier_piece_clear_by` at every lane, and
/// `curve_pair_pose_clear` at the box lanes), which this row does not
/// read. Red where the pad is `e`: the margin, `−|d̂·n̂|·e` with the dot
/// at `1 ± ulp`, straddles the escalation edge at the box scalars.
#[test]
fn a_line_square_to_a_conics_plane_reads_its_parallel_margin_alike() {
    for (lane, read) in three_lanes(&square_to_a_plane()) {
        assert_eq!(
            (read.pose, read.parallel),
            (Ok("Generic"), vec![Sign::Negative]),
            "at {lane}"
        );
        assert!(
            !read.escalated.contains(&PARALLEL),
            "at {lane}: {:?}",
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

/// **Pairs apart past the offset's variation read Parallel at every
/// scalar, with nothing escalated**: two near-parallel unit spans a
/// micrometre apart, tilted `10⁻⁷`; two spans at 45° a metre apart
/// across; and two at 70° half a metre apart across, over a metre of
/// overlap, whose offset at the middle (0.69) is past `s·L/2` (0.47) and
/// short of `(s/c)·L/2` (1.37). Red where the rate is `s/c` (the 70°
/// pair), and where the rate is `1` for every pair.
#[test]
fn near_parallel_and_far_skew_pairs_read_parallel() {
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
                    pose: Ok("Parallel"),
                    parallel: vec![Sign::Positive],
                    escalated: vec![],
                },
                "{label} at {lane}"
            );
        }
    }
}

/// **A steep pair that meets near the overlap's end is not read
/// Parallel**: a unit span along `x̂` and one at 70° crossing it at 0.95,
/// long enough that its projection covers the whole unit span. The
/// offset at the overlap's middle is `0.45·sin 70°` (0.42), short of
/// `s·L/2` (0.47) by the meeting, so the parallel margin is Negative and
/// the crossing is read, at every scalar. Red where the rate is taken
/// below `s` (at `s/2` the margin reads 0.19, Positive, and the meeting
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
            (read.pose, read.parallel),
            (Ok("Generic"), vec![Sign::Negative]),
            "at {lane}"
        );
    }
}
