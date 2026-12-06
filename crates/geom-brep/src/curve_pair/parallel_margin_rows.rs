//! **The router's parallel margin is read without a quotient** (the
//! pose's module docs, "The router"): two lines' rate is `s/c`, and the
//! margin is read multiplied through by `c`, so two lines at right angles
//! (`c` zero) read a finite margin that says nothing, at every scalar.
//! The rows read the parallel verdicts and every escalation off the
//! recorder, at `f64`, `Interval` and `Sym<Interval>`.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::k_stats::{Bracket, margin_watch};
use geom_core::sym::with_session;
use geom_core::{Decide, Interval, Point3, Real, Sign, Sym, SymBudget, UnitVec3, Vec3};

use super::meet_rows::band;
use super::pose::{Pose, pose};
use super::span::Span;

const PARALLEL: &str = "curve_pair_pose_parallel";

/// A line through `o` along `d`, at scalar `T`, over the parameters
/// `(0, len)`.
fn line<T: Real>(o: [f64; 3], d: [f64; 3]) -> Curve3<T> {
    Curve3::line(
        Point3::from_array(o).map(T::from_f64),
        UnitVec3::squared(Vec3::from_array(d).map(T::from_f64)),
    )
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

/// `pose` of `a` over `(0, la)` against `b` over `(0, lb)` at `T`, with
/// what the recorder logged.
fn read_at<T: Decide>(
    (ao, ad, la): ([f64; 3], [f64; 3], f64),
    (bo, bd, lb): ([f64; 3], [f64; 3], f64),
) -> Read {
    let (ca, cb) = (line::<T>(ao, ad), line::<T>(bo, bd));
    let bracket = Bracket::open();
    let got = pose(
        &Span::new(&ca, (T::zero(), T::from_f64(la))),
        &Span::new(&cb, (T::zero(), T::from_f64(lb))),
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

type Pair = (([f64; 3], [f64; 3], f64), ([f64; 3], [f64; 3], f64));

/// The pair at `f64`, `Interval` and `Sym<Interval>`.
fn three_lanes(pair: Pair) -> [(&'static str, Read); 3] {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let (sym, _) = with_session(budget, || read_at::<Sym<Interval>>(pair.0, pair.1));
    [
        ("f64", read_at::<f64>(pair.0, pair.1)),
        ("Interval", read_at::<Interval>(pair.0, pair.1)),
        ("Sym<Interval>", sym),
    ]
}

/// Square corners: two unit edges leaving one point at right angles,
/// along the axes and turned off them. The turned pairs' directions
/// round, so their sine reads `1 ± ulp` and, at the box scalars, the
/// overlap's length an enclosure of width a few ulps about zero.
fn square_corners() -> Vec<(&'static str, Pair)> {
    let (t, u) = (0.3f64, 1.1f64);
    vec![
        (
            "x̂ against ŷ",
            (
                ([0.0; 3], [1.0, 0.0, 0.0], 1.0),
                ([0.0; 3], [0.0, 1.0, 0.0], 1.0),
            ),
        ),
        (
            "(1, 1, 0) against (1, −1, 0): the dot exactly zero, off the axes",
            (
                ([0.2, 0.3, 0.5], [1.0, 1.0, 0.0], 1.0),
                ([0.2, 0.3, 0.5], [1.0, -1.0, 0.0], 1.0),
            ),
        ),
        (
            "turned 0.3 about ẑ and tilted 1.1: the dot ±ulp",
            (
                ([1.5, -0.7, 2.0], [t.cos(), t.sin(), 0.0], 2.0),
                (
                    [1.5, -0.7, 2.0],
                    [-t.sin() * u.cos(), t.cos() * u.cos(), u.sin()],
                    0.5,
                ),
            ),
        ),
    ]
}

/// **Two square edges meeting at one point route alike at every scalar,
/// with no escalation left**: each lane reads the crossing, decides the
/// parallel margin Negative, and logs nothing undecided. Red where the
/// margin divides by the directions' dot (the box scalars read `1/[0,0]`,
/// `Invalid`, on the axes), and where the pad is `e` rather than `2e`
/// (the turned corners' margin, `−s·e` with `s` at `1 ± ulp`, straddles
/// the escalation edge).
#[test]
fn square_edges_meeting_at_a_point_route_alike_with_nothing_escalated() {
    for (label, pair) in square_corners() {
        let lanes = three_lanes(pair);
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

/// **`f64` decides no margin through an infinity here**: no margin the
/// funnel classifies while reading the square corners is `±∞`. Red where
/// the rate is `s/c` with `c` reading `0.0`: `f64` takes `+∞` for the
/// rate and decides the margin `−∞` Negative.
#[test]
fn f64_decides_no_square_corner_through_an_infinity() {
    for (label, pair) in square_corners() {
        let watch = margin_watch::watch(&[f64::INFINITY, f64::NEG_INFINITY]);
        let read = read_at::<f64>(pair.0, pair.1);
        let hits = watch.finish();
        assert!(hits.is_empty(), "{label}: {hits:?} ({read:?})");
    }
}

/// **The parallel argument's own ground is unmoved**: pairs it certifies
/// apart by the quotient form `offset − (s/c)·(L/2 + e)` are certified
/// apart by this one, at every scalar. Two near-parallel unit spans a micrometre apart, tilted
/// `10⁻⁷`; and two spans at 45° a metre apart across. Red where the
/// margin drops `rise`, reading `run·offset − half`, or where `rise` and
/// `run` trade places.
#[test]
fn near_parallel_and_far_skew_pairs_stay_parallel() {
    let pairs: [(&str, Pair); 2] = [
        (
            "near-parallel, a micrometre apart",
            (
                ([0.0; 3], [1.0, 0.0, 0.0], 1.0),
                ([0.0, 1e-6, 0.0], [1.0, 1e-7, 0.0], 1.0),
            ),
        ),
        (
            "at 45°, a metre apart across",
            (
                ([0.0; 3], [1.0, 0.0, 0.0], 1.0),
                ([0.0, 0.0, 1.0], [1.0, 1.0, 0.0], 0.5),
            ),
        ),
    ];
    for (label, pair) in pairs {
        for (lane, read) in three_lanes(pair) {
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
