//! **The cuts a spline face's arm is read at**
//! ([`crate::ChartArmCells::beside_edge`]): how many cells a crossing
//! bounds, that the coarse cut's arm is a bound, and that which cut decided
//! a crossing is on no record.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

test_utils::gated_to![
    "crates/geom-brep/src/edge_wedge.rs",
    "crates/geom-brep/src/contact.rs",
    "crates/geom-brep/src/offset_meters.rs",
    "crates/geom-brep/src/curvature_arm.rs",
];

use super::*;
use crate::CellResolution;
use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Interval, Lever, NonzeroSign, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A wall over the edge `y = z = 0`, `x` from 0 to 1, its first row, which
/// it leaves along `y`: clamped on `knots` each way, its net by `u` then
/// `v`.
struct Wall {
    knots: [Vec<f64>; 2],
    net: Vec<([f64; 3], f64)>,
}

/// One span, and two.
const ONE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
const TWO: [f64; 7] = [0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];

impl Wall {
    /// The quadratic graph `z = up(i, j)` over a net spread evenly by its knots, the
    /// weight at `(1, 1)` alone off one.
    fn graph(knots: [&[f64]; 2], up: impl Fn(usize, usize) -> f64) -> Self {
        let along = |k: &[f64]| -> Vec<f64> {
            let k = KnotVector::clamped(k.to_vec(), 2).unwrap();
            k.greville_abscissae().collect()
        };
        let [us, vs] = knots.map(along);
        let mut net = vec![];
        for (i, &x) in us.iter().enumerate() {
            for (j, &y) in vs.iter().enumerate() {
                net.push(([x, y, up(i, j)], if (i, j) == (1, 1) { 1.05 } else { 1.0 }));
            }
        }
        Self {
            knots: knots.map(<[f64]>::to_vec),
            net,
        }
    }

    /// A unit cylinder's quarter, in two spans along its arc.
    fn cylinder() -> Self {
        // The quarter's homogeneous net `(y·w, z·w, w)`, the middle knot put
        // in by halving both its legs.
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let net = [[0.0, 0.0, 1.0], [w, 0.0, w], [1.0, 1.0, 1.0]];
        let half = |a: [f64; 3], b: [f64; 3]| core::array::from_fn(|k| 0.5 * (a[k] + b[k]));
        let rows: [[f64; 3]; 4] = [net[0], half(net[0], net[1]), half(net[1], net[2]), net[2]];
        let at = |x: f64| rows.map(|[y, z, w]| ([x, y / w, z / w], w));
        Self {
            knots: [vec![0.0, 0.0, 1.0, 1.0], TWO.to_vec()],
            net: [0.0, 1.0].into_iter().flat_map(at).collect(),
        }
    }

    /// The wall standing steeper by `by` at the edge's two ends and in
    /// proportion between them, so the sine it leaves the edge at grows by
    /// that.
    fn steeper(mut self, by: [f64; 2]) -> Self {
        for ([x, y, z], _) in &mut self.net {
            *z += (by[0] + (by[1] - by[0]) * *x) * *y;
        }
        self
    }

    fn chart(&self) -> NurbsSurface<f64> {
        let [ku, kv] = self.knots.each_ref().map(|k| {
            let degree = k.iter().filter(|&&x| x == 0.0).count() - 1;
            KnotVector::clamped(k.clone(), degree).unwrap()
        });
        let points = self.net.iter().map(|&([x, y, z], _)| Point3::new(x, y, z));
        let weights = self.net.iter().map(|&(_, w)| w).collect();
        NurbsSurface::new(ku, kv, points.collect(), weights).unwrap()
    }
}

/// What a wall meets along the edge, tilted: the plane, or a parabolic
/// wall that leaves the edge the other way, an integral chart.
#[derive(Clone, Copy, Debug)]
enum Partner {
    Plane,
    Parabola,
}

impl Partner {
    /// The partner standing at slope `tilt` along `y`.
    fn at<T: Decide>(self, tilt: T) -> Surface<T> {
        let t = T::from_f64;
        match self {
            Self::Plane => Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(t(0.0), t(0.0), t(0.0)),
                    Vec3::new(t(0.0), -tilt, T::one()) / (T::one() + tilt * tilt).sqrt(),
                    Vec3::new(t(1.0), t(0.0), t(0.0)),
                ),
            },
            Self::Parabola => {
                let up = |_: usize, j: usize| if j == 2 { 0.2 } else { 0.0 };
                let mut wall = Wall::graph([&ONE, &ONE], up);
                wall.net.iter_mut().for_each(|(_, w)| *w = 1.0);
                let still = wall.chart().fixture_at(t);
                let tilted = |p: Point3<T>| Point3::new(p.x, -p.y, p.z - p.y * tilt);
                Surface::Nurbs(std::sync::Arc::new(still.map_points(tilted)))
            }
        }
    }
}

/// `with` on the walk of the edge between `wall` and `partner` at `tilt`.
fn walked<T: Decide + geom_core::Certifies, R>(
    (wall, partner, tilt): (&Wall, Partner, T),
    lane: crate::NurbsLane<T>,
    with: impl FnOnce(&WedgeWalk<'_, T>) -> R,
) -> R {
    let t = T::from_f64;
    let wall = Surface::Nurbs(std::sync::Arc::new(wall.chart().fixture_at(t)));
    let beside = partner.at(tilt);
    let edge = geom::Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    )
    .fixture_at(geom_core::lift::Embed);
    let image = || crate::Pcurve::iso_row(t(0.0), (t(0.0), t(1.0)), (t(0.0), t(1.0)));
    let side = |surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    };
    let walk = WedgeWalk::along_edge(side(&wall), side(&beside), &edge, t(0.0), t(1.0))
        .on_rows(
            Some(image()),
            matches!(partner, Partner::Parabola).then(image),
        )
        .bounded_by(Some(lane));
    with(&walk)
}

fn reach<T: Decide>(length: f64) -> crate::ReachBounds<'static, T> {
    crate::ReachBounds::exact(Lever::curvature_radius(T::from_f64(length)))
}

/// What one walk answers: the class, its record, and how often it bounded a
/// chart's cells whole and a span cell's.
#[derive(Debug)]
struct Read {
    class: Option<NonzeroSign>,
    record: Vec<(geom_core::Predicate, geom_core::Sign)>,
    escalations: usize,
    bounded: [u64; 2],
    /// How many charts' cells it asked for at their own count.
    whole: u64,
}

impl Read {
    /// What of it a box and its members share.
    fn said(
        &self,
    ) -> (
        Option<NonzeroSign>,
        &[(geom_core::Predicate, geom_core::Sign)],
        usize,
    ) {
        (self.class, &self.record, self.escalations)
    }
}

fn read<T: Decide + geom_core::Certifies>(
    pose: (&Wall, Partner, T),
    length: f64,
    lane: crate::NurbsLane<T>,
) -> Read {
    walked(pose, lane, |walk| {
        let before = crate::offset_meters::cells_bounded();
        let bracket = geom_core::k_stats::Bracket::open();
        let got = walk.contact_read(reach(length), band());
        let log = bracket.finish();
        let now = crate::offset_meters::cells_bounded();
        Read {
            class: match got {
                Some(Ok(Contact::Crossing(crossed))) => Some(crossed.sign),
                _ => None,
            },
            record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            escalations: log.escalations.len(),
            bounded: [now[0] - before[0], now[1] - before[1]],
            whole: now[2] - before[2],
        }
    })
}

fn at_point(wall: &Wall, partner: Partner, tilt: f64, length: f64) -> Read {
    read((wall, partner, tilt), length, crate::NurbsLane::certified())
}

fn over_box(wall: &Wall, partner: Partner, tilt: (f64, f64), length: f64) -> Read {
    let tilt = Interval::from_bounds(tilt.0, tilt.1);
    read((wall, partner, tilt), length, crate::NurbsLane::certified())
}

/// The arms along the edge at the first cut and at the last, within a
/// metre's reach.
fn arms(wall: &Wall, partner: Partner) -> [f64; 2] {
    let lane = crate::NurbsLane::<f64>::certified();
    walked((wall, partner, 0.0), lane, |walk| {
        [CellResolution::Span, CellResolution::Sixteenths].map(|cut| {
            let read =
                walk.contact()
                    .crossing_arm(reach(1.0), &walk.contact().arm_cells(cut), walk.span);
            read.arm.unwrap().length().ends().unwrap().lo()
        })
    })
}

/// **A plain crossing bounds one cell per span cell, once.** The wall has
/// two span cells: the first reading bounds each whole and no chart at its
/// own count, and the second bounds none. Red where the arm is read off the
/// finest cells first.
#[test]
fn a_plain_crossing_bounds_one_cell_a_span_cell() {
    let ask = || at_point(&Wall::cylinder(), Partner::Plane, 0.5, 1.0);
    let (first, second) = (ask(), ask());
    assert!(first.class.is_some(), "{first:?}");
    assert_eq!((first.bounded, second.bounded), ([0, 2], [0, 0]));
}

/// **An integral wall's span cells are cut only where a crossing needs it.**
/// A twisted wall of weights one, whose cell read whole says a bend many
/// times its own: a plain crossing is decided there and cuts none. A box
/// whose least sine is past the band only at the cut cells' arm cuts it, and
/// reads the class its member reads over the same record. Red where the
/// cells are cut first.
#[test]
fn an_integral_walls_cells_are_cut_only_where_a_crossing_needs_it() {
    let mut wall = Wall::graph([&ONE, &ONE], |i, j| {
        // Level where it leaves the edge.
        [-3.0, 0.0, 3.0][i] * [0.0, 0.0, 1.0][j]
    });
    wall.net.iter_mut().for_each(|(_, w)| *w = 1.0);
    let plain = at_point(&wall, Partner::Plane, 0.5, 1.0);
    assert!(plain.class.is_some(), "{plain:?}");
    assert_eq!(plain.bounded, [1, 0]);
    let [coarse, cut] = arms(&wall, Partner::Plane);
    assert!(1.5 * coarse < cut, "{coarse} against {cut}");
    let least = band().escalate() / (coarse * cut).sqrt();
    let member = 2.0 * band().escalate() / coarse;
    let near = at_point(&wall, Partner::Plane, member, 1.0);
    let boxed = over_box(&wall, Partner::Plane, (least, 2.0 * member), 1.0);
    assert_eq!((near.whole, boxed.whole), (1, 2), "{near:?}, {boxed:?}");
    assert!(near.class.is_some());
    assert_eq!(near.said(), boxed.said());
}

/// **A bend in any one span cell cuts the coarse arm.** A wall of two by two
/// span cells, all but flat, bends hard at one corner at a time: the coarse
/// arm is no longer than the arm sampled there. Red where a span cell is left
/// out of the bound.
#[test]
fn a_bend_in_any_one_span_cell_cuts_the_coarse_arm() {
    for bent in [(0, 0), (0, 3), (3, 0), (3, 3)] {
        let wall = Wall::graph([&TWO, &TWO], |i, j| if (i, j) == bent { 0.4 } else { 0.0 });
        let chart = wall.chart();
        // A corner's point moves its own span cell alone, where the bend is.
        let sampled = (0..61 * 61).fold(10.0_f64, |least, k| {
            let (u, v) = (f64::from(k / 61) / 60.0, f64::from(k % 61) / 60.0);
            let bend = crate::shape_operator::max_principal_curvature(&chart.ders(u, v)).abs();
            let p = chart.eval(u, v);
            let off = Vec3::new(p.x - p.x.clamp(0.0, 1.0), p.y, p.z).norm();
            least.min(off.max(1.0 / bend))
        });
        let edge = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::unit_x()),
        );
        let reader = crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<f64>::certified());
        let coarse = crate::curvature_arm::chart_arm_over(
            &reader(&chart, CellResolution::Span).unwrap(),
            &edge,
            (0.0, 1.0),
            Lever::curvature_radius(10.0),
        );
        let coarse = coarse.arm.unwrap().length();
        assert!(
            coarse <= sampled,
            "bent at {bent:?}: {coarse} past {sampled}"
        );
    }
}

/// **A crossing that only the finest cells' arm decides is still one, and
/// its record is the coarse one's.** The box's least sine is in band at the
/// span cells' arm and past it at the finest, so the box reads both; its
/// member's is past the band at the span cells', so it stops there. Both
/// read one class over one record. Red where the coarse arm's reading is
/// kept undecided, and where what it left stays on the record.
#[test]
fn a_box_that_needs_the_finest_cells_records_as_its_member() {
    let wall = Wall::cylinder();
    let [coarse, finest] = arms(&wall, Partner::Plane);
    assert!(1.5 * coarse < finest, "{coarse} against {finest}");
    let least = band().escalate() / (coarse * finest).sqrt();
    let member = 2.0 * band().escalate() / coarse;
    let near = at_point(&wall, Partner::Plane, member, 1.0);
    let boxed = over_box(&wall, Partner::Plane, (least, 2.0 * member), 1.0);
    assert_eq!((near.whole, boxed.whole), (0, 1), "{near:?}, {boxed:?}");
    assert!(near.class.is_some());
    assert_eq!(near.said(), boxed.said());
}

/// **No arm is longer than the reach, so an end closes alike over a box and
/// at its members.** An all but flat wall read at a reach of 0.05, its sine
/// zero at the edge's start within the zero band there: the box and each
/// member record one crossing. Red where the arm is not folded from the
/// reach.
#[test]
fn a_closing_end_of_a_flat_wall_records_alike_at_a_short_reach() {
    let reach = 0.05;
    let slope = 40.0 * band().escalate() / reach;
    let wall =
        Wall::graph([&ONE, &ONE], |_, j| if j == 2 { 0.002 } else { 0.0 }).steeper([0.0, slope]);
    let half = 0.8 * band().zero() / reach;
    let boxed = over_box(&wall, Partner::Plane, (-half, half), reach);
    assert!(boxed.class.is_some(), "{boxed:?}");
    for along in [-1.0, 0.0, 1.0] {
        let member = at_point(&wall, Partner::Plane, along * half, reach);
        assert_eq!(member.said(), boxed.said(), "the member at {along}");
    }
}

/// **A box and its members record one crossing alike, whichever cut each
/// stops at.** Drawn about the sine that the span cells' arm just decides,
/// of either sign, the partner's tilt known to a bracket: walls that bend
/// about one axis and in several span cells, beside a plane and beside a
/// curved wall, their sine the same along the edge or closing at either end.
/// Each member of a box that reads a crossing reads the same one over the
/// same record. A box that reads none is passed over, so this row does not
/// see a crossing left unread.
#[test]
fn a_box_and_its_members_record_a_crossing_alike_at_either_cut() {
    let mut rng = test_utils::fuzz::start("rational_arm_cuts");
    let (zero, escalate) = (band().zero(), band().escalate());
    let bumpy = || {
        Wall::graph([&TWO, &TWO], |i, j| match (i, j) {
            (0, 3) => 0.3,
            (3, 3) => 0.2,
            (3, 2) => 0.05,
            _ => 0.0,
        })
    };
    let (mut undecided, mut members, mut parted) = (0, [0; 2], [0; 2]);
    for _ in 0..test_utils::fuzz::scaled(1) {
        for (wall, partner) in [
            (Wall::cylinder as fn() -> Wall, Partner::Plane),
            (Wall::cylinder, Partner::Parabola),
            (bumpy, Partner::Plane),
            (bumpy, Partner::Parabola),
        ] {
            let [coarse, finest] = arms(&wall(), partner);
            let decides = escalate / coarse;
            let slope = decides * rng.range(0.95, 1.05);
            let closing = if rng.below(2) == 0 {
                [0.0, slope]
            } else {
                [-slope, 0.0]
            };
            for by in [[0.0; 2], closing] {
                let (wall, closes) = (wall().steeper(by), by != [0.0; 2]);
                for _ in 0..16 {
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
                    let boxed = over_box(&wall, partner, (tilt - half, tilt + half), 1.0);
                    if boxed.class.is_none() || boxed.escalations > 0 {
                        undecided += 1;
                        continue;
                    }
                    for along in [-1.0, 0.0, 1.0, rng.range(-1.0, 1.0)] {
                        let member = at_point(&wall, partner, tilt + along * half, 1.0);
                        assert_eq!(
                            member.said(),
                            boxed.said(),
                            "steeper by {by:?} beside {partner:?}, tilted {tilt} within {half}, \
                             the member at {along}\n{}",
                            test_utils::fuzz::replay()
                        );
                        let k = usize::from(closes);
                        members[k] += 1;
                        parted[k] += u32::from(member.whole != boxed.whole);
                    }
                }
            }
        }
    }
    println!(
        "{undecided} boxes undecided; members read [across, closing]: {members:?}, of them at \
         another cut than their box: {parted:?}"
    );
}
