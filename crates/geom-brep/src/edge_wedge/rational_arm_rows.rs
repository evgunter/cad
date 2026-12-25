//! **The two cuts of a rational face's arm** ([`crate::EdgeArmCut`]): how
//! many cells a crossing bounds, and that which cut decided it is on no
//! record.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

test_utils::gated_to![
    "crates/geom-brep/src/edge_wedge.rs",
    "crates/geom-brep/src/contact.rs",
    "crates/geom-brep/src/offset_meters.rs",
    "crates/geom-brep/src/curvature_arm.rs",
];

use super::*;
use crate::EdgeArmCut;
use geom::Surface;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Lever, NonzeroSign, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// What one walk answers: the class, its record, and how often it
/// bounded a chart's cells whole and a span cell's.
#[derive(Debug)]
struct Read {
    class: Option<NonzeroSign>,
    record: Vec<(geom_core::Predicate, geom_core::Sign)>,
    escalations: usize,
    bounded: [u64; 2],
    /// How many charts' cells it asked for at their finest.
    arms: u64,
}

/// A unit cylinder's quarter as a rational wall in two spans along its
/// arc, met along its first ruling by a plane tilted by `sine` from the
/// wall's tangent there, handed to `with` as the edge's walk. The wall is
/// sheared to stand steeper by `steeper` at the ruling's two ends, and
/// between them in proportion, so the faces' sine runs from
/// `steeper[0] - sine` to `steeper[1] - sine`, up to its square.
fn walked<T: Decide, R>(
    sine: T,
    steeper: [f64; 2],
    lane: impl crate::NurbsLaneOf<T>,
    with: impl FnOnce(&WedgeWalk<'_, T>) -> R,
) -> R {
    let t = T::from_f64;
    let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    // The quarter's homogeneous net `(y·w, z·w, w)`, the middle knot put
    // in by halving both its legs.
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let net = [[0.0, 0.0, 1.0], [w, 0.0, w], [1.0, 1.0, 1.0]];
    let half = |a: [f64; 3], b: [f64; 3]| core::array::from_fn(|k| 0.5 * (a[k] + b[k]));
    let rows: [[f64; 3]; 4] = [net[0], half(net[0], net[1]), half(net[1], net[2]), net[2]];
    let (mut points, mut weights) = (vec![], vec![]);
    for (x, by) in [(0.0, steeper[0]), (1.0, steeper[1])] {
        for [y, z, w] in rows {
            points.push(Point3::new(x, y / w, (z + by * y) / w));
            weights.push(w);
        }
    }
    let chart = geom::NurbsSurface::new(ku, kv, points, weights)
        .unwrap()
        .fixture_at(t);
    let wall = Surface::Nurbs(std::sync::Arc::new(chart));
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(t(0.0), t(0.0), t(0.0)),
            Vec3::new(t(0.0), -sine, (T::one() - sine * sine).sqrt()),
            Vec3::new(t(1.0), t(0.0), t(0.0)),
        ),
    };
    let edge = geom::Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    )
    .fixture_at(geom_core::lift::Embed);
    let image = crate::Pcurve::iso_row(t(0.0), (t(0.0), t(1.0)), (t(0.0), t(1.0)));
    let side = |surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    };
    let walk = WedgeWalk::along_edge(side(&wall), side(&plane), &edge, t(0.0), t(1.0))
        .on_rows(Some(image), None)
        .bounded_by(Some(lane));
    with(&walk)
}

fn reach<T: Decide>() -> crate::ReachBounds<'static, T> {
    crate::ReachBounds::exact(Lever::curvature_radius(T::one()))
}

fn read<T: Decide>(sine: T, steeper: [f64; 2], lane: impl crate::NurbsLaneOf<T>) -> Read {
    walked(sine, steeper, lane, |walk| {
        let before = crate::offset_meters::cells_bounded();
        let bracket = geom_core::k_stats::Bracket::open();
        let got = walk.contact_class(false, &[], reach(), band());
        let log = bracket.finish();
        let now = crate::offset_meters::cells_bounded();
        Read {
            class: got.ok().flatten().map(|crossed| crossed.sign),
            record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            escalations: log.escalations.len(),
            bounded: [now[0] - before[0], now[1] - before[1]],
            arms: now[2] - before[2],
        }
    })
}

/// The wall's arm along the edge at each cut.
fn arms() -> [f64; 2] {
    walked(
        0.5,
        [0.0; 2],
        crate::NurbsLane::<f64>::certified(),
        |walk| {
            [EdgeArmCut::SpanCells, EdgeArmCut::Finest]
                .map(|cut| walk.crossing_arm(reach(), cut).unwrap().length())
        },
    )
}

/// **A plain crossing bounds one cell per span cell, once.** The wall
/// has two span cells: the first reading bounds each whole and no chart
/// at its finest cells, and the second bounds none. Red where the arm is
/// read off the finest cells first.
#[test]
fn a_plain_crossing_bounds_one_cell_a_span_cell() {
    let ask = || read(0.5, [0.0; 2], crate::NurbsLane::<f64>::certified());
    let (first, second) = (ask(), ask());
    assert!(first.class.is_some(), "{first:?}");
    assert_eq!((first.bounded, second.bounded), ([0, 2], [0, 0]));
}

/// **A crossing that only the finest cells' arm decides is still one,
/// and its record is the coarse one's.** The box's least sine is in band
/// at the span cells' arm and past it at the finest, so the box reads
/// both; its member's is past the band at the span cells', so it stops
/// there. Both read one class over one record. Red where the coarse
/// arm's reading is kept undecided, and where what it left stays on the
/// record.
#[test]
fn a_box_that_needs_the_finest_cells_records_as_its_member() {
    let [coarse, finest] = arms();
    assert!(1.5 * coarse < finest, "{coarse} against {finest}");
    let least = band().escalate() / (coarse * finest).sqrt();
    let member = 2.0 * band().escalate() / coarse;
    let near = read(member, [0.0; 2], crate::NurbsLane::<f64>::certified());
    assert_eq!(near.arms, 0, "the member stops: {near:?}");
    let boxed = read(
        Interval::from_bounds(least, 2.0 * member),
        [0.0; 2],
        crate::NurbsLane::certified(),
    );
    assert_eq!(boxed.arms, 1, "the box goes on: {boxed:?}");
    assert!(near.class.is_some());
    assert_eq!(
        (near.class, near.record, near.escalations),
        (boxed.class, boxed.record, boxed.escalations)
    );
}

/// **A box and its members record one crossing alike, whichever arm each
/// stops at.** Drawn about the sine that the span cells' arm just decides,
/// of either sign, the plane's tilt known to a bracket: along the wall that
/// does not turn, from the sine the finest arm decides up, and along walls
/// whose sine closes at one end or the other. Where the box reads a
/// crossing, each member reads the same one over the same record.
#[test]
fn a_box_and_its_members_record_a_crossing_alike_at_either_arm() {
    let mut rng = test_utils::fuzz::start("rational_arm_rungs");
    let [coarse, finest] = arms();
    let (zero, escalate) = (band().zero(), band().escalate());
    let decides = escalate / coarse;
    let (mut undecided, mut members, mut parted) = (0, [0; 2], [0; 2]);
    for _ in 0..test_utils::fuzz::scaled(1) {
        let mut slope = || decides * rng.range(0.95, 1.05);
        let walls = [[0.0; 2], [0.0, slope()], [-slope(), 0.0]];
        for steeper in walls {
            let closes = steeper != [0.0; 2];
            for _ in 0..40 {
                let (tilt, half) = if closes {
                    // The end's sine stays about the zero band.
                    (
                        rng.range(-0.8, 0.8) * zero,
                        zero * rng.log_uniform(1e-2, 1.0),
                    )
                } else {
                    let least = rng.range(0.9 * escalate / finest, 1.1 * decides);
                    let half = decides * rng.log_uniform(1e-2, 1.0);
                    let sign = if rng.below(2) == 0 { -1.0 } else { 1.0 };
                    (sign * (least + half), half)
                };
                let boxed = read(
                    Interval::from_bounds(tilt - half, tilt + half),
                    steeper,
                    crate::NurbsLane::certified(),
                );
                if boxed.class.is_none() || boxed.escalations > 0 {
                    undecided += 1;
                    continue;
                }
                for along in [-1.0, 0.0, 1.0, rng.range(-1.0, 1.0)] {
                    let member = read(
                        tilt + along * half,
                        steeper,
                        crate::NurbsLane::<f64>::certified(),
                    );
                    assert_eq!(
                        (member.class, &member.record, member.escalations),
                        (boxed.class, &boxed.record, boxed.escalations),
                        "steeper by {steeper:?}, tilted {tilt} within {half}, the member at \
                         {along}: {member:?} against {boxed:?}\n{}",
                        test_utils::fuzz::replay()
                    );
                    let k = usize::from(closes);
                    members[k] += 1;
                    parted[k] += u32::from(member.arms != boxed.arms);
                }
            }
        }
    }
    println!(
        "{undecided} boxes undecided; members read [across, closing]: {members:?}, of them on \
         another arm than their box: {parted:?}"
    );
}
