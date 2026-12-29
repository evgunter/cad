//! **A moving chart's readings held to its members', by search**: cells,
//! refined cells, a window's turn and an arm read on a net's brackets, each
//! against charts whose nets lie in those brackets.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use super::*;
use geom_core::test_support::RawEnds as _;
use geom_core::{Point3, Vec3};
use test_utils::fuzz::{self, Rng};

/// A clamped knot vector over `[0, 1]` of degree one to three, with up to
/// two interior knots of any multiplicity past degree one: a crease where
/// one repeats as often as the degree.
fn knots(rng: &mut Rng) -> KnotVector {
    let p = 1 + rng.below(3);
    let mut k = vec![0.0; p + 1];
    if p > 1 {
        for j in 0..rng.below(3) {
            let at = (j + 1) as f64 / 3.0 - 0.1 * rng.unit();
            k.extend(vec![at; 1 + rng.below(p)]);
        }
    }
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

/// A net over a box: the chart of its middles and how far each point moves, all
/// together (`sheared`, by its own height times one number) or each
/// coordinate by its own.
struct Moving {
    still: NurbsSurface<f64>,
    half: Vec<[f64; 3]>,
    sheared: bool,
}

impl Moving {
    fn draw(rng: &mut Rng) -> Self {
        let knots = [knots(rng), knots(rng)];
        let (nu, nv) = (knots[0].control_count(), knots[1].control_count());
        let lean = rng.range(-0.8, 0.8);
        let base: Vec<[f64; 3]> = (0..nu * nv)
            .map(|k| {
                let (x, y) = (
                    (k / nv) as f64 / (nu - 1) as f64,
                    (k % nv) as f64 / (nv - 1) as f64,
                );
                [x + lean * y, y, rng.range(-0.2, 0.2)]
            })
            .collect();
        let width = [0.0, rng.log_uniform(1e-9, 0.1)][rng.below(2)];
        let sheared = rng.below(2) == 0;
        let half = base
            .iter()
            .map(|p| {
                if sheared {
                    [width * p[1], 0.0, 0.0]
                } else {
                    [(); 3].map(|()| width * rng.unit())
                }
            })
            .collect();
        let rational = rng.below(2) == 0;
        let weights = base
            .iter()
            .map(|_| if rational { rng.range(0.4, 2.5) } else { 1.0 })
            .collect();
        let [ku, kv] = knots;
        let points = base.iter().map(|&[x, y, z]| Point3::new(x, y, z));
        Self {
            still: NurbsSurface::new(ku, kv, points.collect(), weights).unwrap(),
            half,
            sheared,
        }
    }

    /// The chart of the net `at` names, enclosed.
    fn chart(&self, at: Vec<Point3<Interval>>) -> NurbsSurface<Interval> {
        let shell = self.still.included();
        NurbsSurface::new(
            shell.knot_values_u().clone(),
            shell.knot_values_v().clone(),
            at,
            shell.held_weights().to_vec(),
        )
        .unwrap()
    }

    fn boxed(&self) -> NurbsSurface<Interval> {
        let net = self.still.control().iter().zip(&self.half);
        let bracket = |(p, h): (&Point3<f64>, &[f64; 3])| {
            let p = p.to_array();
            let [x, y, z] =
                core::array::from_fn(|k| Interval::from_bounds(p[k] - h[k], p[k] + h[k]));
            Point3::new(x, y, z)
        };
        self.chart(net.map(bracket).collect())
    }

    /// A chart in the box, half the time at its corners.
    fn member(&self, rng: &mut Rng) -> NurbsSurface<Interval> {
        let corners = rng.below(2) == 0;
        let step = |rng: &mut Rng| {
            if corners {
                [-1.0, 1.0][rng.below(2)]
            } else {
                rng.range(-1.0, 1.0)
            }
        };
        let one = step(rng);
        let net = self.still.control().iter().zip(&self.half);
        let point = net.map(|(p, h)| {
            let p = p.to_array();
            let [x, y, z] = core::array::from_fn(|k| {
                let s = if self.sheared { one } else { step(rng) };
                Interval::point((p[k] + s * h[k]).clamp(p[k] - h[k], p[k] + h[k]))
            });
            Point3::new(x, y, z)
        });
        let point = point.collect();
        self.chart(point)
    }
}

/// `cell` holds `member`'s partials, speeds and area at a point of it: no
/// enclosure of one stands clear of the cell's.
fn holds(cell: &PatchCell, member: &NurbsSurface<Interval>, rng: &mut Rng) {
    let at = |(a, b): (f64, f64), f: f64| Interval::point((a + (b - a) * f).clamp(a, b));
    let u = at(cell.u, rng.range(0.001, 0.999));
    let v = at(cell.v, rng.range(0.001, 0.999));
    let j = member.ders(u, v);
    let partials = [
        (j.du, cell.s_u),
        (j.dv, cell.s_v),
        (j.duu, cell.s_uu),
        (j.duv, cell.s_uv),
        (j.dvv, cell.s_vv),
    ];
    for (k, (d, c)) in partials.iter().enumerate() {
        for (x, c) in d.to_array().iter().zip(c) {
            assert!(
                !c.is_certified() || (x.lo() <= c.hi() && c.lo() <= x.hi()),
                "partial {k}: {x:?} outside {c:?} ({})",
                fuzz::replay()
            );
        }
    }
    let area = j.du.cross(j.dv).norm();
    let past = j.du.norm().lo() > cell.s_u_sup
        || j.dv.norm().lo() > cell.s_v_sup
        || area.lo() > cell.m_sup
        || area.hi() < cell.m_inf;
    assert!(
        !past,
        "a speed or the area {area:?} past {cell:?} ({})",
        fuzz::replay()
    );
}

/// **Every chart in a moving chart's box is held by what is read on its
/// brackets**: its partials, speeds and area by the cells, whole and
/// refined; the angle its normal turns between two points of a window by
/// the window's turn; and within the arm read at a point of it no point
/// of it bends tighter than that arm. The charts are integral and
/// rational, creased and not, of degree one to three, moving together or
/// point by point by up to 0.1. Red where a bracket is read at its middle.
#[test]
fn what_a_moving_chart_reads_holds_every_members() {
    let mut rng = fuzz::start("moving_chart_cells");
    let (mut cells_held, mut turns, mut arms) = (0_usize, 0_usize, 0_usize);
    for _ in 0..fuzz::scaled(16) {
        let moving = Moving::draw(&mut rng);
        let boxed = moving.boxed();
        let members: Vec<_> = (0..4).map(|_| moving.member(&mut rng)).collect();
        for cells in [cells_across_creases(&boxed), cells_refined(&boxed, 4)]
            .iter()
            .flatten()
        {
            for cell in cells {
                for member in &members {
                    holds(cell, member, &mut rng);
                    cells_held += 1;
                }
            }
        }
        let window = [0.1, 0.9, 0.2, 0.8];
        for resolution in crate::CellResolution::LADDER {
            let Some(turn) =
                crate::offset_meters::window_normal_turn(&boxed, &[window], resolution)
            else {
                continue;
            };
            let normal = |member: &NurbsSurface<Interval>, rng: &mut Rng| {
                let at = |a, b, rng: &mut Rng| Interval::point(rng.range(a, b));
                let (u, v) = (at(0.1, 0.9, rng), at(0.2, 0.8, rng));
                let j = member.ders(u, v);
                let [x, y, z] = j.du.cross(j.dv).to_array().map(|x| 0.5 * (x.lo() + x.hi()));
                Vec3::new(x, y, z)
            };
            for member in &members {
                for _ in 0..4 {
                    let (a, b) = (normal(member, &mut rng), normal(member, &mut rng));
                    let turned = a.cross(b).norm().atan2(a.dot(b));
                    assert!(
                        turned <= turn + 1e-9,
                        "turned {turned} past {turn} at {resolution:?} ({})",
                        fuzz::replay()
                    );
                    turns += 1;
                }
            }
        }
        let Ok(cells) = crate::ChartArmCells::at_own_count(&boxed) else {
            continue;
        };
        for member in &members {
            let on = member.eval(Interval::point(rng.unit()), Interval::point(rng.unit()));
            let [x, y, z] = on.to_array().map(|x| 0.5 * (x.lo() + x.hi()));
            let (p, reach) = (Point3::new(x, y, z), rng.range(0.05, 1.0));
            let Ok(read) = cells.arm(p, reach) else {
                continue;
            };
            for k in 0..64 {
                let (u, v) = (f64::from(k % 8) / 7.0, f64::from(k / 8) / 7.0);
                let jet = member.ders(Interval::point(u), Interval::point(v));
                let away = (jet.point - on).norm().lo();
                let bend = crate::shape_operator::max_principal_curvature(&jet).lo();
                assert!(
                    away >= read || bend * read <= 1.0 + 1e-9,
                    "the box reads {read}, its member bends by {bend} {away} away ({})",
                    fuzz::replay()
                );
            }
            arms += 1;
        }
    }
    assert!(cells_held > 0 && turns > 0 && arms > 0);
}
