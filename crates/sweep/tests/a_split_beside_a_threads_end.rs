//! **A plane that misses a thread splits nothing off it** (`topo::split`),
//! however near the thread it stands: the whole rod is on one side of it, and
//! the other side is empty. One that cuts the thread refuses, for want of an
//! arm.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/screw_stand.rs",
    "crates/topo/src/cover.rs",
    "crates/topo/src/splitting/",
];

use core::f64::consts::TAU;

use geom_core::Vec3;
use test_utils::fuzz;
use topo::{AtRestBody, SplitError, SplitPart, SplitReduceError, SplitResult};

use super::screw_walls_cut_square::{Pose, made};
use super::sections_swept_along_a_screw::{DEPTH, P, R, m6_climb, tol};

const START: (f64, f64) = (0.1 * P, 1.0);

/// Splits `body` by the plane through the point `r` off the axis and `h` up
/// it, square to `n`.
fn split(
    pose: &Pose,
    body: &AtRestBody<f64>,
    (r, h): (f64, f64),
    n: Vec3<f64>,
) -> Result<SplitResult<f64>, SplitError> {
    let at = pose.o + pose.u * r + pose.w * h;
    topo::split(body, &topo::test_support::split_plane(at, n, tol()), tol())
}

/// The plane has nothing above it, and below it all of the `turns`.
fn all_below(what: &str, got: Result<SplitResult<f64>, SplitError>, turns: f64) {
    let got = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert!(matches!(got.above, SplitPart::Empty), "{what}");
    let SplitPart::Body(body) = got.below else {
        panic!("{what}: nothing below");
    };
    let at = topo::test_support::pinned_resolution(tol());
    let measured = topo::mass_properties(&body, tol(), at)
        .unwrap_or_else(|e| panic!("{what}: {e}"))
        .met()
        .expect("the resolution is met")
        .enclosure();
    let by = tol().eps() / 3.9 * measured.surface_area;
    let (lo, hi) = measured.volume.expect("a volume").pair();
    let want = turns * m6_climb();
    assert!(lo - by <= want && want <= hi + by, "{what}: {measured:?}");
}

fn refuses_the_wall(what: &str, got: &Result<SplitResult<f64>, SplitError>) {
    let refused = matches!(
        got,
        Err(SplitError::Reduce(
            SplitReduceError::CurvedBooleanUnsupported { .. }
        ))
    );
    assert!(refused, "{what}: {got:?}");
}

/// A rod of 1.4 climbs, as it is swept and as a cut leaves one of two, split by
/// a plane square to it past either end, by 14 µm, a hair past the band and
/// flush with the end, and by one that leans a little clear of its rim. *Red where* the gate
/// or the finish reads the wall by a pad that holds for any kind, or by the
/// heights of a part that a cut took off.
#[test]
fn a_plane_past_an_end_of_a_thread_splits_nothing_off() {
    let (turns, high) = (1.4, 1.4 * P);
    for (what, pose) in [("upright", Pose::upright()), ("leaning", Pose::leaning())] {
        let long = pose.thread(START, (0.0, 2.0 * P));
        let over = pose.plate((high, 3.0 * P));
        let cut = made(what, || topo::subtract(&long, &over, tol()));
        let swept = pose.thread(START, (0.0, high));
        for (how, rod) in [("swept", &swept), ("cut", &cut.body)] {
            let hair = 10.5 * tol().eps();
            for off in [0.0, hair, hair.max(14.0e-6)] {
                let what = format!("{what}, {how}, {off:e} m");
                let past = split(&pose, rod, (0.0, high + off), pose.w);
                all_below(&format!("{what} past"), past, turns);
                let under = split(&pose, rod, (0.0, -off), -pose.w);
                all_below(&format!("{what} under"), under, turns);
            }
            let (s, c) = 0.2_f64.sin_cos();
            let corner = (R, high + (4.0 * hair).max(1.0e-6));
            let leant = split(&pose, rod, corner, pose.w * c + pose.u * s);
            all_below(&format!("{what}, {how}, leant"), leant, turns);
            // In the band, and through the thread.
            for h in [high + 4.0 * tol().eps(), high - 14.0e-6, 0.7 * P] {
                let got = split(&pose, rod, (0.0, h), pose.w);
                refuses_the_wall(&format!("{what}, {how}, at {h:e}"), &got);
            }
        }
    }
}

/// How far from the axis the thread of `turns` climbs reaches at the azimuth
/// `by` and height `h`.
fn reach(by: f64, h: f64) -> f64 {
    let phase = ((h - START.0) / P - by / TAU).rem_euclid(1.0);
    let down = if phase <= 0.125 {
        0.0
    } else if phase <= 0.4375 {
        (phase - 0.125) / 0.3125
    } else if phase <= 0.6875 {
        1.0
    } else {
        (1.0 - phase) / 0.3125
    };
    R - DEPTH * down
}

/// **A plane is never said to miss a thread that it cuts.** Planes turned
/// anyhow are set a known gap past the farthest of the thread's own points, or
/// short of it, of a net over its two ends and its crest's corners that the
/// outline gives. Each such point is the thread's, so a plane short of one has
/// some of it above.
#[test]
fn a_plane_that_cuts_a_thread_is_never_said_to_miss_it() {
    let mut rng = fuzz::start("split");
    let pose = Pose::leaning();
    let high = 1.4 * P;
    let rod = pose.thread(START, (0.0, high));
    let round = |k: u32| f64::from(k) / 7200.0 * TAU;
    let mut of_it = Vec::new();
    for by in (0..7200).map(round) {
        let rims = [0.0, high].map(|h| (by, h));
        let corners = [0.0, 0.125].into_iter().flat_map(|phase| {
            (-2..3).map(move |k| (by, START.0 + P * (by / TAU + phase + f64::from(k))))
        });
        for (by, h) in rims.into_iter().chain(corners) {
            if (0.0..=high).contains(&h) {
                let r = reach(by, h);
                of_it.push(pose.u * (r * by.cos()) + pose.v * (r * by.sin()) + pose.w * h);
            }
        }
    }
    let mut missed = 0;
    for _ in 0..fuzz::scaled(40) {
        // Near square to the axis as often as not.
        let lean = if rng.unit() < 0.5 {
            rng.log_uniform(1.0e-9, 1.0)
        } else {
            rng.range(0.0, TAU / 2.0)
        };
        let by = rng.range(0.0, TAU);
        let n = pose.w * lean.cos() + (pose.u * by.cos() + pose.v * by.sin()) * lean.sin();
        let most = of_it.iter().map(|q| q.dot(n)).fold(f64::MIN, f64::max);
        let size = rng.log_uniform(1.5 * tol().eps(), 1.0e-4);
        let gap = if rng.unit() < 0.5 { -size } else { size };
        let at = pose.o + n * (most + gap);
        let plane = topo::test_support::split_plane(at, n, tol());
        let Ok(got) = topo::split(&rod, &plane, tol()) else {
            continue;
        };
        // What a plane takes off the crest alone may be cut: it is no miss.
        let empty = matches!(got.above, SplitPart::Empty);
        let replay = fuzz::replay();
        assert_eq!(empty, gap > 0.0, "leaning {lean:e}, {gap:e} m. {replay}");
        missed += usize::from(empty);
    }
    println!("missed: {missed}");
}
