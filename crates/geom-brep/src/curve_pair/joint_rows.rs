//! **Two splines that run on into each other at a joint** ([`super::meet`]):
//! the corner edges of two lofts stacked on one rim, which share the rim's
//! vertex and part there at an angle `Δ` from nothing up. The walk stops at
//! the pieces beside the joint, whose polish meets tangents parallel to
//! about `Δ` ([`super::polish::pair_held`]): its Gauss–Newton step is a gap
//! over that angle, and the least-norm step is the one that reaches the
//! joint.
//!
//! Beside them, the same curves where the joint is no meeting (they pass
//! beside each other, or cross short of it at a small angle), and every
//! pose read again from polished places drawn at random: a pair is read at
//! its place, by its gap and its window, so **with one meeting or none to
//! find** a wild place leaves a refusal, or the meetings the pair has.
//! With two it does the same, since a place in the ring of a meeting already
//! found is not taken for that meeting where it may stand for another.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/polish.rs",
    "crates/geom-brep/src/curve_pair/walk.rs",
    "crates/geom-brep/src/curve_pair.rs",
];

use std::collections::BTreeSet;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::{Hit, MeetRefusal, Meetings, Span, SpanEnd, meet, polish};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The band's zero, `ε`.
fn eps() -> f64 {
    band().zero()
}

/// The quadratic of three control points over `[0, 1]`.
fn quadratic(net: [[f64; 3]; 3]) -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            net.map(|[x, y, z]| Point3::new(x, y, z)).to_vec(),
            vec![1.0; 3],
        )
        .unwrap(),
    ))
}

/// The lower corner edge: from `(1, 1, 0)` out and back to `(1, 1, 1)`,
/// where it leans in at a slope of `0.8` along each wall.
fn lower() -> [[f64; 3]; 3] {
    [[1.0, 1.0, 0.0], [1.4, 1.4, 0.5], [1.0, 1.0, 1.0]]
}

/// The upper corner edge: from `(1, 1, 1)`, leaning in at `0.8 − Δ` along
/// each wall, back to `(1, 1, 2)`.
fn upper(delta: f64) -> [[f64; 3]; 3] {
    let mid = 0.6 + 0.5 * delta;
    [[1.0, 1.0, 1.0], [mid, mid, 1.5], [1.0, 1.0, 2.0]]
}

fn moved(net: [[f64; 3]; 3], by: [f64; 3]) -> [[f64; 3]; 3] {
    net.map(|p| core::array::from_fn(|k| p[k] + by[k]))
}

fn reversed([p, q, r]: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    [r, q, p]
}

type Met = Result<Meetings<f64>, MeetRefusal<f64>>;

/// `meet` of the two over the whole of each.
fn read(a: &Curve3<f64>, b: &Curve3<f64>) -> Met {
    meet(&Span::new(a, (0.0, 1.0)), &Span::new(b, (0.0, 1.0)), band())
}

/// Every angle the joint is read at, in slope along a wall.
fn angles() -> impl Iterator<Item = f64> {
    [
        0.0, 4e-16, 4e-15, 4e-14, 4e-13, 4e-12, 4e-11, 4e-10, 4e-9, 4e-7, 4e-5, 4e-3,
    ]
    .into_iter()
    .flat_map(|d| [d, -d])
}

/// The two hits of every meeting.
fn hits(met: &Meetings<f64>) -> Vec<(Hit<f64>, Hit<f64>)> {
    met.points.iter().map(|m| (m.on_a, m.on_b)).collect()
}

/// **A joint is one meeting, at the vertex, whatever the angle there**: in
/// either order, and with either curve run the other way. Red where the
/// search ends at a refused Gauss–Newton step.
#[test]
fn two_curves_running_on_into_each_other_meet_once_at_the_joint() {
    use SpanEnd::{Start, Stop};
    for delta in angles() {
        let nets = [
            (lower(), Stop, upper(delta), Start),
            (reversed(lower()), Start, upper(delta), Start),
            (lower(), Stop, reversed(upper(delta)), Stop),
        ];
        for (a, at_a, b, at_b) in nets {
            let (ca, cb) = (quadratic(a), quadratic(b));
            for (met, want) in [
                (read(&ca, &cb), (Hit::End(at_a), Hit::End(at_b))),
                (read(&cb, &ca), (Hit::End(at_b), Hit::End(at_a))),
            ] {
                let met = met.unwrap_or_else(|e| panic!("Δ = {delta:e}, {want:?}: {e:?}"));
                assert_eq!(hits(&met), [want], "Δ = {delta:e}");
            }
        }
    }
}

/// **A joint the curves miss is no meeting**: the upper curve moved
/// sideways, square to both, by a hundred ε and by a thousandth. The
/// least-norm step takes the pair to the two ends, whose own gap is what is
/// read there.
#[test]
fn two_curves_running_past_each_other_do_not_meet_at_the_ends() {
    for delta in angles() {
        for off in [100.0 * eps(), 1e-3] {
            let side = off * core::f64::consts::FRAC_1_SQRT_2;
            let (a, b) = (
                quadratic(lower()),
                quadratic(moved(upper(delta), [side, -side, 0.0])),
            );
            for met in [read(&a, &b), read(&b, &a)] {
                let met = met.unwrap_or_else(|e| panic!("Δ = {delta:e}, {off:e} apart: {e:?}"));
                assert_eq!(hits(&met), [], "Δ = {delta:e}, {off:e} apart");
            }
        }
    }
}

/// `a` up the `z` axis to `z = 1`, and `b` from `z = 1 − 2h` up, crossing
/// the axis at `z = 1 − h` so far off square that it stands `off` from
/// `a`'s end there, `h = 0.01`.
fn crossing_short_of_the_end(off: f64) -> (Curve3<f64>, Curve3<f64>) {
    let h = 0.01;
    let straight =
        |p: [f64; 3], q: [f64; 3]| quadratic([p, core::array::from_fn(|k| 0.5 * (p[k] + q[k])), q]);
    let at = |z: f64| [off * (z - 1.0 + h) / h, 0.0, z];
    (
        straight([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        straight(at(1.0 - 2.0 * h), at(2.0)),
    )
}

/// **A crossing at a small angle near an end is not the end's**: where the
/// curves stand a hundred ε or more apart at the end, a meeting is inside
/// both. A pose may refuse: the walk's budget runs out on some.
#[test]
fn a_crossing_at_a_small_angle_near_an_end_is_never_the_ends() {
    let mut answered = 0;
    for off in [100.0 * eps(), 1e4 * eps()] {
        let (a, b) = crossing_short_of_the_end(off);
        for met in [read(&a, &b), read(&b, &a)].into_iter().flatten() {
            answered += 1;
            assert!(
                matches!(hits(&met)[..], [(Hit::On { .. }, Hit::On { .. })]),
                "{off:e} off at the end: {:?}",
                hits(&met)
            );
        }
    }
    assert!(answered > 0, "every pose refused");
}

/// **With at most one meeting to find, a bad polished place costs an
/// answer and makes no wrong one**: with every held polish answering a
/// place drawn at random from its runs, their ends among them, each pose of
/// this file reads the meetings it has or refuses. A pair in the band is
/// read by its own gap and places, and one off it by its window
/// (`super::walk::read_polished`).
///
/// Each pose has one meeting or none. Two are
/// [`a_wild_polished_place_loses_no_second_meeting`]'s.
#[test]
fn a_wild_polished_place_leaves_a_refusal_or_the_pairs_own_meetings() {
    let mut poses: Vec<(String, Curve3<f64>, Curve3<f64>)> = Vec::new();
    for delta in angles() {
        poses.push((
            format!("the joint at {delta:e}"),
            quadratic(lower()),
            quadratic(upper(delta)),
        ));
        for off in [100.0 * eps(), 1e-3] {
            let side = off * core::f64::consts::FRAC_1_SQRT_2;
            poses.push((
                format!("the joint at {delta:e} missed by {off:e}"),
                quadratic(lower()),
                quadratic(moved(upper(delta), [side, -side, 0.0])),
            ));
        }
    }
    for off in [100.0 * eps(), 1e4 * eps(), 1e-2] {
        let (a, b) = crossing_short_of_the_end(off);
        poses.push((format!("a crossing {off:e} off at the end"), a, b));
    }
    let (mut answered, mut refused, mut unread) = (0, 0, 0);
    for (k, (label, a, b)) in poses.iter().enumerate() {
        let Ok(own) = read(a, b) else {
            unread += 1;
            continue;
        };
        assert!(own.points.len() <= 1, "{label}: {own:?}");
        for draw in 0..8 {
            let seed = (8 * k as u64 + draw + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let Ok(met) = polish::wild::during(seed, || read(a, b)) else {
                refused += 1;
                continue;
            };
            answered += 1;
            let same = met.points.len() == own.points.len()
                && met.points.iter().zip(&own.points).all(|(m, n)| {
                    m.point.distance(n.point) <= band().escalate()
                        && matches!(m.on_a, Hit::End(_)) == matches!(n.on_a, Hit::End(_))
                        && matches!(m.on_b, Hit::End(_)) == matches!(n.on_b, Hit::End(_))
                });
            assert!(same, "{label}, draw {draw}: {met:?} against {own:?}");
        }
    }
    let own = poses.len() - unread;
    assert!(own >= 70, "{own} of {} poses read undisturbed", poses.len());
    assert!(
        refused > 0 && answered > 0,
        "the draws reach both: {answered} answered, {refused} refused"
    );
}

/// **A second meeting is not lost to the first's ring**: a line that ends where
/// a quartic starts, and that the quartic crosses again. With held polishes at
/// places drawn at random, one from the crossing's pieces can land at the shared
/// end, which is found already. The pair says nothing of those pieces then: both
/// meetings are read, or the pair of spans refuses. With every polish wild it
/// always refuses, so some draws make a part of them wild alone, and most of those
/// answer. Red where the polished pair stands for the end's meeting unread, which
/// answers with that one alone.
#[test]
fn a_wild_polished_place_loses_no_second_meeting() {
    let along = quadratic([[-1.0, 0.0, 0.0], [-0.5, 0.0, 0.0], [0.0, 0.0, 0.0]]);
    let round = |delta: f64| {
        let net = [
            [0.0, 0.0],
            [0.5, 0.5 * delta],
            [0.5, 0.5],
            [-0.5, 0.3],
            [-0.5, -0.3],
        ];
        let knots = [[0.0; 5], [1.0; 5]].concat();
        Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(knots, 4).unwrap(),
                net.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec(),
                vec![1.0; 5],
            )
            .unwrap(),
        ))
    };
    for delta in [0.0, 1e-12, 1e-6, 1e-2] {
        let round = round(delta);
        for (a, b) in [(&along, &round), (&round, &along)] {
            let own = read(a, b).unwrap();
            assert_eq!(own.points.len(), 2, "{delta:e}: {own:?}");
            let mut told = [0; 3];
            for k in 1..=test_utils::fuzz::scaled(60) as u64 {
                let seed = k.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                for (n, percent) in [30, 90, 100].into_iter().enumerate() {
                    let met = polish::wild::among(seed, percent, || read(a, b));
                    if let Ok(met) = met {
                        assert_eq!(
                            met.points.len(),
                            2,
                            "{delta:e}, {percent}, seed {k}: {met:?}"
                        );
                        told[n] += 1;
                    }
                }
            }
            let draws = test_utils::fuzz::scaled(60);
            assert!(
                2 * told[0] > draws,
                "{delta:e}: {told:?} answered of {draws}"
            );
        }
    }
}

/// **An edge that ends on a creased spline's corner meets it there, wherever
/// the spline's parameter puts the corner**: a line that ends at the corner of
/// a polyline, a half radian or more from either leg. The end's meeting is
/// found first, and it is the only one. Red where a piece is cut at its middle
/// alone, which leaves one that holds the corner at every size: nothing bounds
/// how it turns, and the pair stands for its pieces by no proof.
#[test]
fn an_edge_that_ends_on_a_splines_corner_meets_it_there() {
    let out = Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::along(geom_core::Vec3::new(0.3, 1.0, 0.0)),
    );
    for corner in [0.5, 0.3, 0.7123, 1.0 / 3.0] {
        let knots = vec![0.0, 0.0, corner, 1.0, 1.0];
        let net = [[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]].map(Point3::from_array);
        let bent = |z: f64| {
            let net = [net[0], net[1], Point3::new(net[2].x, z, 0.0)];
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(
                    KnotVector::clamped(knots.clone(), 1).unwrap(),
                    net.to_vec(),
                    vec![1.0; 3],
                )
                .unwrap(),
            ))
        };
        for turn in [-1.0, 0.5] {
            let bent = bent(turn);
            let (a, b) = (Span::new(&out, (0.0, 1.0)), Span::new(&bent, (0.0, 1.0)));
            for met in [meet(&a, &b, band()), meet(&b, &a, band())] {
                let met = met.unwrap_or_else(|r| panic!("corner at {corner}, {turn}: {r:?}"));
                assert_eq!(met.points.len(), 1, "corner at {corner}: {met:?}");
            }
        }
    }
}

/// The band the rows below are posed at.
const Z: f64 = 1e-9;
const E: f64 = 1e-8;

fn spline(degree: usize, knots: Vec<f64>, net: &[[f64; 2]], weights: Vec<f64>) -> Curve3<f64> {
    let points = net.iter().map(|&[x, y]| Point3::new(x, y, 0.0)).collect();
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, points, weights).unwrap(),
    ))
}

/// How many meetings each order lists, or why it refuses.
fn counts(a: &Span<'_, f64>, b: &Span<'_, f64>) -> [Result<usize, String>; 2] {
    let band = Band::new(Z, E).unwrap();
    [meet(a, b, band), meet(b, a, band)].map(|met| {
        met.map(|m| m.points.len())
            .map_err(|r| format!("{:?}, {} found", r.fault, r.found.len()))
    })
}

fn along_x(from: [f64; 2]) -> Curve3<f64> {
    Curve3::line(
        Point3::new(from[0], from[1], 0.0),
        UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)),
    )
}

/// **The same at a quadrant point of the nine-point circle**, which is smooth:
/// its doubled knots read as creases. A spoke that ends on it there meets it
/// once, over spans of the circle cut at no dyadic place.
#[test]
fn a_spoke_ending_at_a_nine_point_circles_quadrant_meets_it_there() {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let net = [
        [0.0, -1.0],
        [1.0, -1.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [-1.0, 1.0],
        [-1.0, 0.0],
        [-1.0, -1.0],
        [0.0, -1.0],
    ];
    let weights = vec![1.0, h, 1.0, h, 1.0, h, 1.0, h, 1.0];
    let knots = [
        vec![0.0; 3],
        vec![0.25; 2],
        vec![0.5; 2],
        vec![0.75; 2],
        vec![1.0; 3],
    ]
    .concat();
    let round = spline(2, knots, &net, weights);
    let spoke = along_x([1.0, 0.0]);
    let spoke = Span::new(&spoke, (0.0, 0.5));
    for over in [(0.1, 0.4), (0.03, 0.71), (0.2, 0.95), (0.0, 0.45)] {
        let read = counts(&spoke, &Span::new(&round, over));
        assert_eq!(read, [Ok(1), Ok(1)], "the circle over {over:?}");
    }
}

/// **A crossing on a leg shorter than the stop is not dropped with the walk's
/// own steps**: a polyline that starts on the axis, folds back within a tenth of
/// a micron and crosses the axis `6.4E` on, `7.7E` off it between. No polish is
/// drawn at random. Red on main, which answers with the start's meeting alone.
#[test]
fn a_fold_beside_a_shared_start_loses_no_crossing() {
    let h = 0.5_f64.powi(24);
    let fast = 0.955_631_7 * E / h;
    let mid = 0.375 + 0.219_062_25 * h;
    let (top, x, half) = ([4.369_287_4, 7.678_512_9], 6.417_640_8, 0.473_927_35);
    let dt = half * E / fast;
    let leg = f64::hypot(x - top[0], half - top[1]) * E;
    let run = 0.021_023_936 * (0.525 - dt) / f64::hypot(1.0, 0.070_340_202);
    let start = mid - dt - leg / 0.026_851_149;
    let knots = [0.0, 0.0, start, mid - dt, mid + dt, 0.9, 0.9];
    let net = [
        [0.0, 0.0],
        [top[0] * E, top[1] * E],
        [x * E, half * E],
        [x * E, -half * E],
        [x * E + run, -half * E - 0.070_340_202 * run],
    ];
    let fold = spline(1, knots.to_vec(), &net, vec![1.0; 5]);
    let line = along_x([0.0, 0.0]);
    let (line, fold) = (
        Span::new(&line, (0.0, 1e-2)),
        Span::new(&fold, (0.0, 0.875)),
    );
    for read in counts(&line, &fold) {
        assert!(!matches!(read, Ok(n) if n != 2), "{read:?}");
    }
}

/// **Two edges that leave a joint in one direction meet there alone**
/// (`walk::strayed`): an arc and a quartic that starts at the arc's own start,
/// tangent to it. Beside the joint the two part slowly, past the zero and short of
/// the band's far edge for a stretch, and the pieces there polish to the joint.
/// They hold no two points within the zero, so the joint loses none of theirs. Red
/// without that proof: the pieces are cut to the band's size all along the stretch,
/// and the walk runs out.
#[test]
fn two_edges_that_leave_a_joint_in_one_direction_meet_there_once() {
    let center = Point3::new(-0.898_264_485_046_585_5, 0.921_183_253_255_106_7, 0.0);
    let first = Vec3::new(
        1.777_288_249_592_813_7_f64.cos(),
        1.777_288_249_592_813_7_f64.sin(),
        0.0,
    );
    let size = geom_core::Size::fixture(1.313_089_681_997_399_6);
    let arc = Curve3::circle(center, Vec3::unit_z(), size, first);
    let net = [
        [-0.898_264_485_046_585_5, -0.391_906_428_742_292_87],
        [-0.648_264_485_046_585_5, -0.391_907_142_291_017_86],
        [-0.398_264_485_046_585_5, -0.348_602_983_079_748_6],
        [-0.148_264_485_046_585_51, -0.261_993_951_108_484_9],
        [0.101_735_514_953_414_47, -0.132_080_046_377_226_87],
    ];
    let knots = [[0.0; 5], [1.0; 5]].concat();
    let leaves = spline(4, knots, &net, vec![1.0; 5]);
    let arc = Span::new(&arc, (2.935_100_730_791_876, 3.935_100_730_791_876));
    let read = counts(&arc, &Span::new(&leaves, (0.0, 1.0)));
    assert_eq!(read, [Ok(1), Ok(1)]);
}

/// **A pair polished to a rounding past a corner stands at the corner**
/// (`walk::Leg`): an arc that starts on a cubic's corner, at a wide angle
/// to both legs. The polish ends a rounding to one side of the corner, and the
/// pieces on the other side are parted from it by the corner itself. Red where a
/// polish that left its pieces' leg is read where it ended, which refuses one such
/// arc in forty.
#[test]
fn an_arc_that_starts_a_rounding_off_a_splines_corner_meets_it_there() {
    let first = 3.499_877_573_084_376_5_f64;
    let arc = Curve3::circle(
        Point3::new(-0.259_553_507_521_007_03, 0.319_092_363_681_150_9, 0.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.411_324_640_431_474),
        Vec3::new(first.cos(), first.sin(), 0.0),
    );
    let corner = 1.130_854_475_719_414_8;
    let knots = [vec![0.0; 4], vec![corner; 3], vec![2.0; 4]].concat();
    let net = [
        [-1.0, 0.0],
        [-0.666_666_666_666_666_7, 0.0],
        [-0.333_333_333_333_333_37, 0.0],
        [0.0, 0.0],
        [0.299_510_015_763_558_5, 0.146_304_003_938_457],
        [0.599_020_031_527_117, 0.292_608_007_876_914],
        [0.898_530_047_290_675_5, 0.438_912_011_815_371],
    ];
    let bent = spline(3, knots, &net, vec![1.0; 7]);
    let arc = Span::new(&arc, (1.895_376_968_225_727_8, 2.195_376_968_225_727_6));
    let read = counts(&arc, &Span::new(&bent, (0.0, 2.0)));
    assert_eq!(read, [Ok(1), Ok(1)]);
}

/// The `x` axis over 5 mm against a polyline of three legs that crosses it at
/// 0.4 mm and comes back to a corner `h` off it at 1 mm. The last leg leaves the
/// corner at the slope `lean`, for 2.7 mm. The knots go by the legs' lengths, but
/// that the last leg runs `slow` times slower.
fn counts_beside_a_corner(
    degree: usize,
    (lean, slow): (f64, f64),
    h: f64,
) -> [Result<usize, String>; 2] {
    let corners = [
        [3e-4, -8e-4],
        [5e-4, 8e-4],
        [1e-3, h],
        [3.7e-3, h + lean * 2.7e-3],
    ];
    let (first, last) = (1.612e-3 + 9.43e-4, 2.7e-3 * slow);
    let at = [0.0, 1.612e-3, first, first + last];
    let (mut net, mut knots) = (vec![corners[0]], vec![at[0]; degree + 1]);
    for k in 1..4 {
        let [from, to] = [corners[k - 1], corners[k]];
        net.extend((1..degree).map(|s| {
            let f = s as f64 / degree as f64;
            [0, 1].map(|c| from[c] * (1.0 - f) + to[c] * f)
        }));
        net.push(to);
        knots.extend(vec![at[k]; degree]);
    }
    knots.push(at[3]);
    let weights = vec![1.0; net.len()];
    let bent = spline(degree, knots, &net, weights);
    let axis = along_x([0.0, 0.0]);
    counts(
        &Span::new(&axis, (0.0, 5e-3)),
        &Span::new(&bent, (at[0], at[3])),
    )
}

/// **A corner in the band's gap is not answered over**: 0.6 mm from the one
/// crossing, a corner that stands two to eight zeros off the other curve is
/// neither a meeting nor clear, so the pair refuses. Red where a leg's polish
/// runs over the corner to the crossing and the pair is read there: the leg is
/// then settled for holding no two points within the zero.
#[test]
fn a_corner_in_the_gap_of_the_band_is_not_answered_over() {
    for degree in 1..=3 {
        for lean in [2e-6, 2e-5, 2e-3, 0.1] {
            for slow in [1.0, 3.0, 10.0, 1e3, 1e5] {
                for gap in [1.5, 2.0, 3.0, 5.0, 8.0] {
                    let read = counts_beside_a_corner(degree, (lean, slow), gap * Z);
                    let refused = read.iter().all(Result::is_err);
                    assert!(refused, "{degree}, {lean:e}, {slow}, {gap}: {read:?}");
                }
            }
        }
    }
}

/// **A corner within the zero is a second meeting**, listed or refused over: the
/// same pose, the corner on the axis, half a zero off it, or nine tenths. Red
/// where a leg is settled for standing off the axis by less than the zero.
#[test]
fn a_corner_within_the_zero_is_not_lost() {
    for degree in 1..=3 {
        for lean in [2e-5, 2e-4, 2e-3, 0.1] {
            for slow in [3.0, 10.0, 1e2, 1e3, 1e5] {
                for gap in [0.0, 0.5, 0.9] {
                    for read in counts_beside_a_corner(degree, (lean, slow), gap * Z) {
                        let both = read.as_ref().is_ok_and(|&n| n == 2);
                        assert!(
                            both || read.is_err(),
                            "{degree}, {lean:e}, {slow}, {gap}: {read:?}"
                        );
                    }
                }
            }
        }
    }
}

/// A triangle, degree raised, its corner at the origin raised by `h` and its
/// other two above the `x` axis; the spline starts at the corner `seam`, and
/// that corner is the one at the origin where it is 0.
fn triangle(degree: usize, h: f64, [one, two]: [[f64; 2]; 2], seam: usize) -> Curve3<f64> {
    let corners = [[0.0, h], [one[0], one[1] + h], [two[0], two[1] + h]];
    let at = |k: usize| corners[(seam + k) % 3];
    let mut net = vec![at(0)];
    let mut knots = vec![0.0; degree + 1];
    for k in 0..3 {
        let (from, to) = (at(k), at(k + 1));
        net.extend((1..=degree).map(|s| {
            let f = s as f64 / degree as f64;
            [0, 1].map(|c| from[c] * (1.0 - f) + to[c] * f)
        }));
        knots.extend(vec![(k + 1) as f64; degree]);
    }
    knots.push(3.0);
    let weights = vec![1.0; net.len()];
    spline(degree, knots, &net, weights)
}

/// The triangles that a row reads: each degree, the corner at the origin at
/// `off` zeros, and its two legs at a spread of leans and lengths.
fn triangles(off: f64, seam: usize) -> impl Iterator<Item = (usize, Curve3<f64>)> {
    let leg = |lean: f64, long: f64| [long * lean.cos(), long * lean.sin()];
    let legs = [
        [leg(0.1, 0.9), leg(3.0, 0.7)],
        [leg(0.7, 0.02), leg(1.7, 0.5)],
        [leg(1.4, 0.3), leg(2.4, 0.004)],
        [leg(0.3, 0.05), leg(1.9, 0.06)],
    ];
    (1..=3).flat_map(move |degree| {
        legs.map(|others| (degree, triangle(degree, off * Z, others, seam)))
    })
}

/// How each order reads the `x` axis against a triangle with no ends.
fn counts_round(round: &Curve3<f64>) -> [Result<usize, String>; 2] {
    let axis = along_x([-2.0, 0.0]);
    counts(
        &Span::new(&axis, (0.0, 4.0)),
        &Span::new(round, (0.0, 3.0)).endless(),
    )
}

/// **A corner at an endless spline's seam is not answered over**: a closed
/// triangle, its seam at the one corner that stands in the band's gap off a line.
/// Nothing meets there and nothing is clear, so the pair refuses, as it does where
/// the seam is at another corner. Red where the seam ends no leg: the polish runs
/// on past it, along no leg of the triangle, to a meeting.
#[test]
fn a_corner_at_an_endless_splines_seam_is_not_answered_over() {
    for seam in 0..3 {
        for off in [1.5, 2.0, 3.0, 5.0, 8.0] {
            for (degree, round) in triangles(off, seam) {
                let read = counts_round(&round);
                let refused = read.iter().all(Result::is_err);
                assert!(refused, "{degree}, {off}, seam {seam}: {read:?}");
            }
        }
    }
}

/// **One that clears the band is no meeting**, wherever its seam is.
#[test]
fn a_corner_at_an_endless_splines_seam_that_clears_the_band_is_no_meeting() {
    for seam in 0..2 {
        for off in [30.0, 300.0, 1e6] {
            for (degree, round) in triangles(off, seam) {
                let read = counts_round(&round);
                assert_eq!(read, [Ok(0), Ok(0)], "{degree}, {off}, seam {seam}");
            }
        }
    }
}

/// **No reading of an endless spline names a place off it**: lines that cross the
/// triangle within a few zeros of the corner at its seam, or pass it by as much.
/// Each meeting listed, in an answer or a refusal, is at a parameter of the span.
/// Red where the seam ends no leg: one is then named on the first knot span's
/// polynomial, run on past its knot.
#[test]
fn a_meeting_beside_an_endless_splines_seam_is_on_the_spline() {
    let band = Band::new(Z, E).unwrap();
    let mut listed = 0;
    for off in [-300.0, -30.0, -6.0, -3.0, -0.5, 0.0, 0.5, 3.0, 6.0] {
        for (degree, round) in triangles(0.0, 0) {
            for lean in [0.0_f64, 0.03, -0.4] {
                let way = Vec3::new(lean.cos(), lean.sin(), 0.0);
                let up = Vec3::new(0.0, -off * Z, 0.0);
                let line = Curve3::line(Point3::origin() + up - way * 0.43, UnitVec3::along(way));
                let line = Span::new(&line, (0.0, 1.0));
                let round = Span::new(&round, (0.0, 3.0)).endless();
                for (met, first) in [
                    (meet(&line, &round, band), false),
                    (meet(&round, &line, band), true),
                ] {
                    let found = met.map_or_else(|refused| refused.found, |met| met.points);
                    for m in found {
                        listed += 1;
                        let hit = if first { m.on_a } else { m.on_b };
                        let on = matches!(hit, Hit::On { t, .. } if (0.0..=3.0).contains(&t));
                        assert!(on, "{degree}, {off}, {lean}: {hit:?}");
                    }
                }
            }
        }
    }
    assert!(listed > 200, "meetings listed: {listed}");
}

/// A closed oval of two cubic arcs that run on into each other smoothly, at a
/// knot of full multiplicity at the parameter 1, and at the seam. The corner at
/// `from` starts it: 0 has the origin at the seam, and 1 at the knot.
fn oval<T: geom::StoresFoot>(from: usize) -> Curve3<T> {
    let halves = [
        [[0.0, 0.0], [0.9, 0.0], [1.1, 0.8]],
        [[0.1, 0.8], [-0.7, 0.8], [-0.9, 0.0]],
    ];
    let k = T::from_f64;
    let net = [halves[from], halves[1 - from], halves[from]].concat();
    let net = (net[..7].iter())
        .map(|&[x, y]| Point3::new(k(x), k(y), T::zero()))
        .collect();
    let knots = [vec![0.0; 4], vec![0.7; 3], vec![2.0; 4]].concat();
    let knots = geom_core::spline::Knots::from(KnotVector::clamped(knots, 3).unwrap());
    let oval = NurbsCurve3::new(knots.fixture_at(T::from_f64), net, vec![T::one(); 7]);
    Curve3::Nurbs(std::sync::Arc::new(oval.unwrap()))
}

/// The line that crosses the `x` axis `off` from the origin, at the angle `lean`
/// to it, 5 cm either way, and how each order reads it against `round`, in the
/// band about the zero `z`: the kind of each meeting and its parameter on
/// `round`, or `None` where it refuses.
fn crossings(
    round: &Span<'_, f64>,
    (off, lean): (f64, f64),
    z: f64,
) -> [Option<Vec<(bool, f64)>>; 2] {
    let line = leaning(off, lean);
    let line = Span::new(&line, (0.0, 0.1));
    let band = Band::new(z, 10.0 * z).unwrap();
    let on = |m: &super::Meeting<f64>, hit: Hit<f64>| {
        (
            matches!(m.kind, super::MeetingKind::Crossing),
            round.at(hit),
        )
    };
    let (first, second) = (meet(&line, round, band), meet(round, &line, band));
    [
        (first.ok()).map(|met| met.points.iter().map(|m| on(m, m.on_b)).collect()),
        (second.ok()).map(|met| met.points.iter().map(|m| on(m, m.on_a)).collect()),
    ]
}

/// The line of [`crossings`], its start short of the middle by a little.
fn leaning<T: geom::StoresFoot>(off: T, lean: f64) -> Curve3<T> {
    let k = T::from_f64;
    let way = Vec3::new(k(lean.cos()), k(lean.sin()), T::zero());
    let at = Point3::new(off, T::zero(), T::zero());
    Curve3::line(at - way * k(0.0473), UnitVec3::along(way))
}

/// Whether each order found one crossing, on a span of `(0, 2)`.
fn is_one_crossing(read: &[Option<Vec<(bool, f64)>>; 2]) -> bool {
    let one = |met: &Vec<(bool, f64)>| matches!(met[..], [(crossing, t)] if crossing && (0.0..=2.0).contains(&t));
    read.iter().all(|met| met.as_ref().is_some_and(one))
}

/// **A knot of full multiplicity that the net is smooth across costs a crossing
/// nothing**, at the seam of an endless clamped spline or inside of it: a line that
/// crosses the oval at the knot, or up to a thousand zeros to either side, at a wide
/// angle or a slight one. The speed changes at the knot and at the seam. Red where
/// no curvature is bounded across a full knot, at the knot itself; and where a
/// polish is always held to its pieces' leg, some zeros past the seam.
#[test]
fn a_smooth_full_knot_or_seam_costs_a_crossing_nothing() {
    for z in [1e-9, 1e-6, 1.37e-12] {
        for from in 0..2 {
            let round = oval(from);
            let round = Span::new(&round, (0.0, 2.0)).endless();
            for lean in [1.0, 0.3, 0.02] {
                for off in [0.0, 1.0, -1.0, 10.0, -10.0, 1e3, -1e3] {
                    let read = crossings(&round, (off * z, lean), z);
                    let what = format!("{z:e}, {from}, {lean}, {off}: {read:?}");
                    assert!(is_one_crossing(&read), "{what}");
                }
            }
        }
    }
}

/// **A line that crosses twice, once on each side of the knot, is met twice**: it
/// runs level over the oval's lowest point, which is the knot or the seam.
#[test]
fn two_crossings_astride_a_smooth_full_knot_or_seam_are_two() {
    for z in [1e-9, 1e-6, 1.37e-12] {
        for from in 0..2 {
            let round = oval(from);
            let round = Span::new(&round, (0.0, 2.0)).endless();
            for up in [1e-4, 1e-3] {
                let line = along_x([-0.31, up]);
                let line = Span::new(&line, (0.0, 0.6));
                let band = Band::new(z, 10.0 * z).unwrap();
                for met in [meet(&line, &round, band), meet(&round, &line, band)] {
                    let sides = met.map(|met| {
                        let x = met.points.iter().map(|m| m.point.x);
                        (x.clone().filter(|x| *x < 0.0).count(), x.count())
                    });
                    let sides = sides.map_err(|refused| refused.fault);
                    assert!(
                        matches!(sides, Ok((1, 2))),
                        "{z:e}, {from}, {up:e}: {sides:?}"
                    );
                }
            }
        }
    }
}

/// **A joint that bends a little is crossed once, and one that bends too much for
/// the angle of the crossing refuses**: a line at 1 rad to the first of two legs,
/// at their joint or up to a thousand zeros to either side. The jump of the tangent is
/// a term of the bound, and no question. It answers while the jump is short of the
/// sine to the first leg over `√2`, which it passes between bends of 0.58 and 0.62,
/// and names it a crossing while the jump is short of half that sine,
/// whichever leg the pair stands on. Red where the sine is the pair's own leg's: at
/// 0.42 and past, a line to the second leg's side refuses.
#[test]
fn a_joint_is_crossed_once_while_its_bend_is_short_of_the_angle() {
    for z in [1e-9, 1e-6, 1.37e-12] {
        for degree in 1..=3 {
            let read = |turn: f64, off: f64| {
                let bent = bent(degree, turn);
                crossings(&Span::new(&bent, (0.0, 2.0)), (off * z, 1.0), z)
            };
            for turn in [0.0, 1e-9, 1e-5, 0.1, 0.39, 0.45, 0.58] {
                for off in [0.0, 0.1, 1.0, 3.0, 10.0, 20.0, 1e3]
                    .iter()
                    .flat_map(|x| [*x, -x])
                {
                    let read = read(turn, off);
                    let what = format!("{z:e}, {degree}, {turn:e}, {off}: {read:?}");
                    let one = |met: &Vec<_>| met.len() == 1;
                    let met = read.iter().all(|met| met.as_ref().is_some_and(one));
                    assert!(met, "{what}");
                    // Past the half of the sine the window says no kind.
                    assert!(turn > 0.4 || is_one_crossing(&read), "{what}");
                }
            }
            for off in [0.0, 0.1, -0.1, 1.0, -1.0, 3.0, -3.0] {
                for met in read(0.62, off) {
                    let what = format!("{z:e}, {degree}, {off}: {met:?}");
                    assert!(met.is_none(), "a bend past the sine, {what}");
                }
            }
            // The line runs along the second leg, 4 zeros off it.
            for met in read(1.0, 5.0) {
                assert!(met.is_none(), "{z:e}, {degree}: a leg in the gap: {met:?}");
            }
        }
    }
}

/// **A crossing at a joint is proved over all the way that its jump leaves the two
/// curves near each other** ([`super::walk::crosses`]): `4e/(g − 2J)`, here 164 zeros,
/// and a second corner on the way there leaves it unproved. Red where the way is read
/// off the sine alone, `4e/g` or 48 zeros: the corner at 100 zeros is then past it.
#[test]
fn a_second_corner_before_the_curves_part_leaves_a_crossing_unproved() {
    let line = leaning(0.0, 1.0);
    let line = Span::new(&line, (0.0, 0.1));
    for (next, proved) in [(30.0, false), (100.0, false), (400.0, true)] {
        let at = [next * Z * f64::cos(0.3), next * Z * f64::sin(0.3)];
        let net = [[-0.04, 0.0], [0.0, 0.0], at, [at[0] + 0.05, at[1] + 0.02]];
        let knots = vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0];
        let bent = spline(1, knots, &net, vec![1.0; 4]);
        let read = super::walk::crosses(
            &line,
            &Span::new(&bent, (0.0, 3.0)),
            (0.0473, 1.0),
            Band::new(Z, E).unwrap(),
        );
        assert_eq!(read, proved, "a corner {next} zeros on");
    }
}

/// **A corner of the other curve on that way is charged too** ([`super::walk::crosses`]):
/// both curves pass the origin, the one bends there, and the other 100 zeros on, short
/// of the 164 that the first bend alone leaves them. A slight second bend leaves the
/// crossing proved, and one that takes the way past the 164 does not. Red where nothing
/// asks whether it does.
#[test]
fn a_corner_of_the_other_curve_on_the_way_can_leave_a_crossing_unproved() {
    let bent = bent(1, 0.3);
    let bent = Span::new(&bent, (0.0, 2.0));
    for (next, turn, proved) in [
        (100.0, -0.02, true),
        (100.0, -0.1, false),
        (400.0, -0.1, true),
    ] {
        let way = |angle: f64, long: f64| [long * angle.cos(), long * angle.sin()];
        let (back, at) = (way(1.0, -0.04), way(1.0, next * Z));
        let on = way(1.0 + turn, 0.05);
        let net = [back, at, [at[0] + on[0], at[1] + on[1]]];
        let other = spline(1, vec![0.0, 0.0, 1.0, 2.0, 2.0], &net, vec![1.0; 3]);
        let other = Span::new(&other, (0.0, 2.0));
        let origin = 0.04 / (0.04 + next * Z);
        let band = Band::new(Z, E).unwrap();
        let read = [
            super::walk::crosses(&other, &bent, (origin, 0.7), band),
            super::walk::crosses(&bent, &other, (0.7, origin), band),
        ];
        assert_eq!(read, [proved; 2], "bent by {turn} at {next} zeros");
    }
}

/// The names of the readings that `meet` left on its record of the leaning line
/// against `round`, each with its sign, those left open, and how many meetings it
/// lists.
fn record<T: geom::StoresFoot>(
    round: &Curve3<T>,
    end: f64,
    off: T,
) -> (Option<usize>, BTreeSet<String>, BTreeSet<String>) {
    let line = leaning(off, 1.0);
    let line = Span::new(&line, (T::zero(), T::from_f64(0.1)));
    let round = Span::new(round, (T::zero(), T::from_f64(end))).endless();
    let bracket = geom_core::k_stats::Bracket::open();
    let met = meet(&line, &round, Band::new(Z, E).unwrap());
    let log = bracket.finish();
    (
        met.ok().map(|met| met.points.len()),
        (log.verdicts
            .iter()
            .map(|v| format!("{}:{:?}", v.predicate, v.sign)))
        .collect(),
        (log.escalations.iter().map(|e| e.predicate().to_string())).collect(),
    )
}

/// **A box whose members cross on either side of a full knot reads as they do**:
/// its record holds no reading that a member's has not, so none that names a side,
/// and leaves open what they leave open. One crossing, at the seam and at a knot
/// inside. Red where the turn across the knot is not bounded.
#[test]
fn a_box_astride_a_smooth_full_knot_or_seam_reads_as_its_members() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Interval, Sym, SymBudget, SymRetry, SymRules};
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 0.3 * Z;
    for from in 0..2 {
        let read = || {
            let p = Interval::from_bounds(-half, half);
            let p = Sym::param_over(ParamSymbol::new(1), p, -half, half);
            record(&oval::<Sym<Interval>>(from), 2.0, p)
        };
        let retry = SymRetry::kept_atom();
        let (count, names, open) = with_session_retry(budget, SymRules::shipped(), retry, read).0;
        assert_eq!(count, Some(1), "{from}");
        for p in [-half, 0.0, half] {
            let member = record(&oval::<f64>(from), 2.0, p);
            assert_eq!(member.0, Some(1), "{from}, {p:e}");
            assert!(names.is_subset(&member.1), "{from}, {p:e}: {names:?}");
            assert_eq!(open, member.2, "{from}, {p:e}");
        }
    }
}

/// Two legs of 4 and 6 cm that meet at the origin, the second turned up from the
/// first by `turn`, at a full knot at 0.7.
fn bent(degree: usize, turn: f64) -> Curve3<f64> {
    let to = [0.06 * turn.cos(), 0.06 * turn.sin()];
    let mut net = vec![[-0.04, 0.0]];
    let mut knots = vec![0.0; degree + 1];
    for (from, to, end) in [([-0.04, 0.0], [0.0, 0.0], 0.7), ([0.0, 0.0], to, 2.0)] {
        net.extend((1..=degree).map(|s| {
            let f = s as f64 / degree as f64;
            [0, 1].map(|c| from[c] * (1.0 - f) + to[c] * f)
        }));
        knots.extend(vec![end; degree]);
    }
    knots.push(2.0);
    let weights = vec![1.0; net.len()];
    spline(degree, knots, &net, weights)
}

/// **Two crossings of a line that leans by 1e-4 are both met, the one a thousand zeros
/// off the seam**: the window about so slight a crossing is not proved, and what joins
/// the pieces across the seam to it is how little the two curves part on the way
/// (`walk::Read::off_chord`). A drawn loop, one of eight in 6,000 readings that refused.
/// Red where that way is read the long way round alone.
#[test]
fn two_slight_crossings_beside_a_smooth_seam_are_two() {
    let radii = [
        0.916_614_401,
        1.096_281_613,
        1.087_496_118,
        0.981_736_840,
        0.930_933_468,
        0.978_189_088,
        1.007_721_056,
        1.050_313_971,
    ];
    let at = |(k, r): (usize, &f64)| {
        let (sin, cos) = (k as f64 * core::f64::consts::FRAC_PI_4).sin_cos();
        Point3::new(r * cos, r * sin, 0.0)
    };
    let ring: Vec<_> = radii.iter().enumerate().map(at).collect();
    let open = geom::PeriodicNurbs3::interpolate(&ring)
        .unwrap()
        .base_opening();
    let (lo, hi) = open.domain();
    let round = Curve3::Nurbs(std::sync::Arc::new(open));
    let (p, d) = round.ders1(lo);
    let along = d.normalize();
    let (sin, cos) = 1e-4_f64.sin_cos();
    let way = along * cos + Vec3::unit_z().cross(along) * sin;
    let line = Curve3::line(p + along * (1e3 * Z) - way * 0.141, UnitVec3::along(way));
    let read = counts(
        &Span::new(&line, (0.0, 0.3)),
        &Span::new(&round, (lo, hi)).endless(),
    );
    assert_eq!(read, [Ok(2), Ok(2)]);
}

/// **A loop reads alike whichever way its span is given**: a line crosses this one at
/// its seam and 3 mm before it. A drawn loop at a coarse band. Red where the place
/// halfway between the two over the seam is told off a span given backwards as off one
/// given forwards: it is then before the loop's start, on the polynomial of its first
/// knot span, which there runs 7 zeros off the line.
#[test]
fn two_crossings_across_the_seam_of_a_span_given_backwards_are_two() {
    let z = 1e-6;
    let net = [
        [-0.929_840_141_563, 0.959_707_108_543],
        [-1.017_565_523_660, 0.869_017_745_484],
        [-0.858_294_602_972, 0.684_469_943_282],
        [-0.755_336_481_894, 0.790_906_714_479],
        [-0.657_311_934_445, 0.892_243_221_198],
        [-0.842_161_753_868, 1.050_347_889_399],
        [-0.929_840_141_563, 0.959_707_108_543],
    ];
    let (mid, end) = (0.981_741_830_949, 1.272_757_835_952);
    let knots = [vec![0.0; 4], vec![mid; 3], vec![end; 4]].concat();
    let round = spline(3, knots, &net, vec![1.0; 7]);
    let seam = Point3::new(net[0][0], net[0][1], 0.0);
    let before = Point3::new(-0.927_547_895_897, 0.961_999_176_742, 0.0);
    let way = (before - seam).normalize();
    let line = Curve3::line(seam - way * 0.05, UnitVec3::along(way));
    let line = Span::new(&line, (0.0, 0.2));
    let band = Band::new(z, 10.0 * z).unwrap();
    for ends in [(0.0, end), (end, 0.0)] {
        let round = Span::new(&round, ends).endless();
        for met in [meet(&line, &round, band), meet(&round, &line, band)] {
            let met = met.map(|met| met.points.len()).map_err(|no| no.fault);
            assert!(matches!(met, Ok(2)), "{ends:?}: {met:?}");
        }
    }
}

/// **A small loop whose speed alone jumps at its seam is read like any other**: at a
/// coarse band a line crosses it some zeros off the seam, whose two sides run at speeds
/// a hundred to one. Red where the way over the seam is charged for that jump: the
/// pieces beyond the seam are then no part of the crossing's stretch, and they stand
/// off the line by a few zeros.
#[test]
fn a_jump_of_the_speed_alone_at_a_seam_costs_nothing() {
    let z = 1e-6;
    let net = [
        [0.0, 0.0],
        [6e-3, 0.0],
        [1.5e-2, 6e-3],
        [1.5e-2, 1.2e-2],
        [1.5e-2, 1.8e-2],
        [-4e-3, 0.0],
        [0.0, 0.0],
    ];
    let (before, after) = ([-16.0, -12.0, -10.0], [10.0, 16.0, 24.0]);
    for (first, second, offs) in [
        (1.0, 1.0, before),
        (1.0, 1.0, after),
        (1.0, 100.0, before),
        (100.0, 1.0, after),
    ] {
        let end = first + second;
        let knots = [vec![0.0; 4], vec![first; 3], vec![end; 4]].concat();
        let round = spline(3, knots, &net, vec![1.0; 7]);
        let round = Span::new(&round, (0.0, end)).endless();
        for off in offs {
            let line = leaning(off * z, 0.4);
            let line = Span::new(&line, (0.04, 0.0546));
            let band = Band::new(z, 10.0 * z).unwrap();
            for met in [meet(&line, &round, band), meet(&round, &line, band)] {
                let met = met.map(|met| met.points.len()).map_err(|no| no.fault);
                assert!(met.is_ok(), "{first} {second}, {off}: {met:?}");
            }
        }
    }
}

/// **A line that passes a bent joint clear of the band is no meeting**, in space: 15 to
/// 100 zeros above the plane of the two cubic legs, whose bend is up to near what the
/// bound bears. Red where the polish that ran on over the joint is the only one tried:
/// the window about its pair is wide by the jump, and does not show the two apart.
#[test]
fn a_line_clear_of_a_bent_joint_is_no_meeting() {
    for turn in [0.3, 0.45, 0.58] {
        let bent = bent(3, turn);
        for lean in [0.4, 1.0, 1.57, -0.66] {
            for up in [15.0, 30.0, 100.0] {
                for off in [0.0, 240.0] {
                    let way = Vec3::new(f64::cos(lean), f64::sin(lean), 0.0);
                    let at = Point3::new(off * Z, 0.0, up * Z);
                    let line = Curve3::line(at - way * 0.0473, UnitVec3::along(way));
                    let read = counts(&Span::new(&line, (0.0, 0.1)), &Span::new(&bent, (0.0, 2.0)));
                    assert_eq!(read, [Ok(0), Ok(0)], "{turn}, {lean}, {up}, {off} zeros");
                }
            }
        }
    }
}

/// **An endless spline whose two ends are shown apart is no loop**, and refuses: two
/// zeros is what an edge's certificate leaves them. Red where nothing asks: the line
/// is then answered at a place in the gap between the two ends.
#[test]
fn an_endless_spline_with_an_open_seam_refuses() {
    for (apart, shut) in [(0.0, true), (1.9, true), (2.1, false), (9.0, false)] {
        let net = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, apart * Z]];
        let knots = vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0];
        let round = spline(1, knots, &net, vec![1.0; 4]);
        let far = along_x([-0.2, 0.3]);
        let read = counts(
            &Span::new(&far, (0.0, 0.3)),
            &Span::new(&round, (0.0, 3.0)).endless(),
        );
        assert_eq!(read.iter().all(Result::is_ok), shut, "{apart}: {read:?}");
    }
}
