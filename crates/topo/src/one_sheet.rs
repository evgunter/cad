//! **Whether a spline surface passes through no point of space twice**
//! ([`keeps_to_one_sheet`]).
//!
//! Two faces on one surface touch, and never cross, only where the surface
//! does not cross itself. An analytic carrier is stored so that it does not
//! (`census::one_carrier::may_cross_itself`). A spline may, so it is asked.
//!
//! **The proof.** The chart's domain is cut into cells, and each pair of cells
//! is cleared in one of two ways.
//!
//! - *Two that touch in the chart*, a cell and itself included, are cleared
//!   where the rectangle that holds both has a tangent plane that leads: two
//!   directions `w` and `x`, with every slope of the sheet along `u` leaning
//!   toward both, and every slope along `v` toward `w` and away from `x`. A step
//!   across the rectangle goes up along one of the two: `w` where it goes the
//!   same way along `u` and `v`, `x` where it goes opposite ways. So its two
//!   ends are not one point.
//! - *Two that do not touch* are cleared where a direction parts their nets by a
//!   gap clear of the band.
//!
//! A pair neither clears is cut again. Every pair cleared, no two places of the
//! chart are one point.
//!
//! **Nothing here is read in the world's axes.** Each direction is one that the
//! net gives: its slopes, its normals, and the line between two cells. So the
//! answer is the same however the body is turned, but for rounding.
//!
//! **What the band allows.** The other face's net may stand off this one by the
//! band's zero, which the gap is charged with. A chart whose two sides run
//! within the zero of each other *closes*, and two cells on either side of the
//! seam are read in the rectangle laid across it. Neither can hide a second
//! place: the least that a slope leans is set by the band ([`Asked::lean`]), so
//! two places that those two gaps make one lie on the sheet within the band's
//! escalation of each other.
//!
//! It answers *yes*, or why it is not shown ([`SheetUnshown`]). A surface that
//! crosses or touches itself is never shown.

use std::collections::BTreeMap;
use std::rc::Rc;

use geom::{NurbsSurface, Surface};
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::{Band, Point3, Vec3};

use crate::boolean::SheetUnshown;

/// A cell of the chart: its `u` and its `v` range.
type Cell = [(f64, f64); 2];

/// **The most that is read before the question is left**, in readings of one
/// coefficient along one direction by plain values, or as many of anything
/// slower as take that long. In a release build, about three seconds on the
/// slowest net tried, and under one on a torus.
// work-bound: cap — the surface is not shown to keep to one sheet, and the pair refuses
const WORK: usize = 10_000_000;

/// How often the cells of a pair are halved before it is given up: a crossing's
/// own pair is never cleared, however small.
// work-bound: cap — the surface is not shown to keep to one sheet, and the pair refuses
const HALVINGS: usize = 100;

geom_core::decisions! {
    /// Whether a surface passes through no point twice.
    pub enum OneSheetRead {
        /// Positive where it is shown to.
        Injective,
    }
}

/// **Whether `surface`, a spline, is shown to pass through no point twice**
/// over its whole chart (module docs). One question on the record, whichever
/// cells it took: a box asks it of an enclosure of every member's net, and what
/// is shown of that is shown of each.
///
/// # Errors
///
/// Why it is not shown.
pub(crate) fn keeps_to_one_sheet<T: geom_core::SpanLocate>(
    surface: &Surface<T>,
    band: Band,
) -> Result<(), SheetUnshown> {
    use geom_core::Sign;
    use geom_core::k_stats::{Answered, AttemptEnd, ask};
    ask(
        OneSheetRead::Injective,
        || shown(surface, band).map(|()| Answered::<Sign, ()>::bare(Sign::Positive)),
        // A narrower box, or a finer cut, may settle it.
        |_| AttemptEnd::Unsettled,
    )
    .map(|_| ())
}

fn shown<T: geom_core::SpanLocate>(surface: &Surface<T>, band: Band) -> Result<(), SheetUnshown> {
    let lifted = geom_core::scalar_map::Reads::structure_brackets(surface);
    let lifted: Surface<Interval> = lifted.ok_or(SheetUnshown::Singular)?;
    let net = lifted.spline_chart().ok_or(SheetUnshown::Singular)?;
    Asked::of(net, band)?.shown()
}

/// What is read of a cell, once.
struct Held {
    /// Points whose hull holds the cell's piece of the sheet.
    points: Vec<Point3<Interval>>,
    /// Their middles, for choosing a direction with.
    places: Vec<Vec3<f64>>,
    /// The piece's point at the cell's middle, by plain values, and a ball about
    /// it that holds the piece.
    middle: Point3<f64>,
    radius: f64,
    /// At the middle, by plain values: the unit tangents along `u` and `v`, and
    /// the unit normal.
    along: [Vec3<f64>; 2],
    normal: Vec3<f64>,
    /// By plain values, how long the cell is on each axis, and how far its
    /// tangents turn from the middle to its sides there.
    length: [f64; 2],
    turn: [f64; 2],
    /// It holds several knot cells.
    several: bool,
}

impl Held {
    fn most_turn(&self) -> f64 {
        self.turn[0].max(self.turn[1])
    }

    /// The least and the most that the piece reaches along `way` from `origin`.
    fn reach(&self, way: Vec3<Interval>, origin: Point3<Interval>) -> (f64, f64) {
        (self.points.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |r, &p| {
            let x = (p - origin).dot(way);
            (r.0.min(certified_lo(x)), r.1.max(certified_hi(x)))
        })
    }

    /// [`Self::reach`] by plain values.
    fn guessed_reach(&self, way: Vec3<f64>) -> (f64, f64) {
        (self.places.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |r, p| {
            let x = p.dot(way);
            (r.0.min(x), r.1.max(x))
        })
    }
}

fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

fn lift(v: Vec3<f64>) -> Vec3<Interval> {
    Vec3::new(point(v.x), point(v.y), point(v.z))
}

fn middle_of(x: Interval) -> f64 {
    geom::mid_param(certified_lo(x), certified_hi(x))
}

fn middles(v: Vec3<Interval>) -> Vec3<f64> {
    Vec3::new(middle_of(v.x), middle_of(v.y), middle_of(v.z))
}

/// `v` at length one; `None` where it has no direction.
fn unit(v: Vec3<f64>) -> Option<Vec3<f64>> {
    let (way, length) = v.direction_and_length();
    (length > 0.0 && length.is_finite()).then_some(way)
}

/// The question asked of one net.
struct Asked<'a> {
    net: &'a NurbsSurface<Interval>,
    domain: Cell,
    /// The knots inside the domain on each axis; none on an axis whose knots are
    /// not single numbers.
    knots: [Vec<f64>; 2],
    /// Along which axes the chart closes ([`closes`]).
    closed: [bool; 2],
    /// The gap that parts two cells: clear of the band, and as much again as the
    /// other face's net may stand off this one.
    gap: f64,
    /// **The least share of a slope that leans along each leading direction.**
    /// Two places of one rectangle are at least this share of a path between
    /// them apart. So where the other net's offset and the seam's gap, each at
    /// most the band's zero, make one point of the two, the path is no longer
    /// than twice the zero over this: the band's escalation.
    lean: f64,
    cells: BTreeMap<[u64; 4], Option<Rc<Held>>>,
    work: usize,
}

impl<'a> Asked<'a> {
    /// # Errors
    ///
    /// [`SheetUnshown::Singular`] for a net with a side that is a point, and one
    /// whose weights or knots do not read.
    fn of(net: &'a NurbsSurface<Interval>, band: Band) -> Result<Self, SheetUnshown> {
        let (zero, clear) = (band.zero(), band.escalate());
        let (nu, nv) = net.control_counts();
        let control = net.control();
        let positive = |w: &Interval| certified_lo(*w) > 0.0;
        if control.len() != nu * nv || !net.certified_weights().iter().all(positive) {
            return Err(SheetUnshown::Singular);
        }
        // Each side of the chart: its first control point, the step to the next,
        // and how many there are.
        let sides = [
            (0, 1, nv),
            ((nu - 1) * nv, 1, nv),
            (0, nv, nu),
            (nv - 1, nv, nu),
        ];
        let to_a_point = |&(first, step, count): &(usize, usize, usize)| {
            let gap = |i: usize| certified_hi((control[first + i * step] - control[first]).norm());
            (1..count).all(|i| gap(i) <= clear)
        };
        if sides.iter().any(to_a_point) {
            return Err(SheetUnshown::Singular);
        }
        let axes = [net.knot_values_u(), net.knot_values_v()];
        let domain = axes.map(|k| (certified_hi(k.domain().0), certified_lo(k.domain().1)));
        let knots = [0, 1].map(|axis| {
            let values = axes[axis].values();
            if !values.iter().all(|&k| certified_lo(k) == certified_hi(k)) {
                return Vec::new();
            }
            let mut inside: Vec<f64> = (values.iter().map(|&k| certified_lo(k)))
                .filter(|&k| domain[axis].0 < k && k < domain[axis].1)
                .collect();
            inside.dedup();
            inside
        });
        Ok(Self {
            net,
            domain,
            knots,
            closed: closes(net, zero),
            gap: clear + zero,
            lean: 2.0 * zero / clear,
            cells: BTreeMap::new(),
            work: 0,
        })
    }

    /// The proof (module docs).
    fn shown(&mut self) -> Result<(), SheetUnshown> {
        let mut open = vec![([self.domain, self.domain], 0_usize)];
        while let Some(([a, b], halved)) = open.pop() {
            if self.work > WORK {
                return Err(SheetUnshown::Spent);
            }
            let (Some(x), Some(y)) = (self.held(a), self.held(b)) else {
                return Err(SheetUnshown::Singular);
            };
            let (us, vs) = (self.ways(0, a, b), self.ways(1, a, b));
            let touch = !us.is_empty() && !vs.is_empty();
            let cleared = if touch {
                let along = [0, 1].map(|axis| x.along[axis] + y.along[axis]);
                // Past a right angle no direction leads all of it.
                x.most_turn().max(y.most_turn()) < 1.3
                    && (us.iter()).any(|u| vs.iter().any(|v| self.one_to_one(u, v, along)))
            } else {
                self.parted(&x, &y)
            };
            if cleared {
                continue;
            }
            // Two that touch are cut by their turn, which is what stops the
            // rectangle, until that is little beside the angle between the
            // tangents. What is left is slack in the bound on a rational net's
            // slopes, and that goes with a cell's length on both axes: a cone's
            // tangents do not turn along its rulings. Two that do not touch are
            // cut by their length, which is what stops a parting.
            // `clearance::part_distance` cuts by length alone, off a surface it
            // evaluates again.
            let worst = |h: &Held| {
                let angle = h.along[0].cross(h.along[1]).norm();
                let by = if touch && h.most_turn() > 0.25 * angle {
                    h.turn
                } else {
                    h.length
                };
                let axis = usize::from(by[1] > by[0]);
                (by[axis], axis)
            };
            let ((most_x, axis_x), (most_y, axis_y)) = (worst(&x), worst(&y));
            let (cut, axis, kept) = if most_x >= most_y {
                (a, axis_x, b)
            } else {
                (b, axis_y, a)
            };
            let halves = self.halves(cut, axis).filter(|_| halved < HALVINGS);
            let [low, high] = halves.ok_or(SheetUnshown::ComesNear)?;
            if a == b {
                open.extend([[low, low], [low, high], [high, high]].map(|p| (p, halved + 1)));
            } else {
                open.extend([[low, kept], [high, kept]].map(|p| (p, halved + 1)));
            }
        }
        Ok(())
    }

    fn held(&mut self, cell: Cell) -> Option<Rc<Held>> {
        let key = [cell[0].0, cell[0].1, cell[1].0, cell[1].1].map(f64::to_bits);
        if let Some(held) = self.cells.get(&key) {
            return held.clone();
        }
        let held = self.read(cell).map(Rc::new);
        self.work += 800 + held.as_ref().map_or(0, |h| h.points.len());
        self.cells.insert(key, held.clone());
        held
    }

    /// `None` where the net does not restrict to the cell, or its middle has no
    /// tangent plane.
    fn read(&self, cell: Cell) -> Option<Held> {
        let window = self.window(cell);
        let several = window.is_some();
        let points = window.or_else(|| self.net.rect_net(cell[0], cell[1]))?;
        let mid = cell.map(|(lo, hi)| geom::mid_param(lo, hi));
        let at = |u: f64, v: f64| {
            let jet = self.net.point_ders(u, v);
            let place = Point3::origin() + middles(jet.point - Point3::origin());
            (place, [middles(jet.du), middles(jet.dv)])
        };
        let (middle, [du, dv]) = at(mid[0], mid[1]);
        let along = [unit(du)?, unit(dv)?];
        let normal = unit(along[0].cross(along[1]))?;
        let about = Point3::origin() + lift(middle - Point3::origin());
        let radius = (points.iter())
            .map(|&p| certified_hi((p - about).norm()))
            .fold(0.0, f64::max);
        let sides = [0, 1].map(|axis| {
            let ends = [cell[axis].0, cell[axis].1].map(|t| match axis {
                0 => at(t, mid[1]),
                _ => at(mid[0], t),
            });
            let length: f64 = ends.iter().map(|(p, _)| (*p - middle).norm()).sum();
            let turn = (ends.iter())
                .flat_map(|(_, slopes)| slopes.iter().zip(along))
                .map(|(&slope, w)| unit(slope).map_or(2.0, |d| (d - w).norm()))
                .fold(0.0, f64::max);
            (length, turn)
        });
        radius.is_finite().then(|| Held {
            places: (points.iter().map(|&p| middles(p - Point3::origin()))).collect(),
            points,
            middle,
            radius,
            along,
            normal,
            length: sides.map(|(length, _)| length),
            turn: sides.map(|(_, turn)| turn),
            several,
        })
    }

    /// The net's own control points over a cell that begins and ends on knots
    /// and holds several knot cells on each axis: fewer than its pieces' own.
    fn window(&self, cell: Cell) -> Option<Vec<Point3<Interval>>> {
        let axes = [self.net.knot_values_u(), self.net.knot_values_v()];
        let rows = |axis: usize| {
            self.knots[axis].first()?;
            let values = axes[axis].values();
            let first = (values.iter()).rposition(|&k| certified_lo(k) == cell[axis].0)?;
            let last = (values.iter()).position(|&k| certified_lo(k) == cell[axis].1)?;
            (last > first + 1).then_some(first - axes[axis].degree()..last)
        };
        let (us, vs) = (rows(0)?, rows(1)?);
        let nv = self.net.control_counts().1;
        let row = |i: usize| self.net.control().get(i * nv + vs.start..i * nv + vs.end);
        us.map(row).collect::<Option<Vec<_>>>().map(|r| r.concat())
    }

    /// Along `axis`, how one range holds both cells: the range that they make up,
    /// and, where the axis closes, the two that run from the end of the domain
    /// on from its start. Empty where they do not touch.
    fn ways(&self, axis: usize, a: Cell, b: Cell) -> Vec<Vec<(f64, f64)>> {
        let (low, high) = if a[axis].0 <= b[axis].0 {
            (a[axis], b[axis])
        } else {
            (b[axis], a[axis])
        };
        let mut ways = Vec::new();
        if high.0 <= low.1 {
            ways.push(vec![(low.0, low.1.max(high.1))]);
        }
        let (start, end) = self.domain[axis];
        if self.closed[axis] && low.0 == start && high.1 == end && low.1 <= high.0 {
            ways.push(vec![(high.0, end), (start, low.1)]);
        }
        ways
    }

    /// **Whether no two places of the rectangle of these pieces, laid side by
    /// side, are one point** (module docs), led by the tangents `along`. Every
    /// piece is read: a step across a seam runs through both.
    fn one_to_one(&mut self, us: &[(f64, f64)], vs: &[(f64, f64)], along: [Vec3<f64>; 2]) -> bool {
        let [Some(u), Some(v)] = along.map(unit) else {
            return false;
        };
        let (Some(both), Some(one)) = (unit(u + v), unit(u - v)) else {
            return false;
        };
        let (both, one, lean) = (lift(both), lift(one), point(self.lean));
        let leans =
            |d: Vec3<Interval>, w: Vec3<Interval>| certified_lo(d.dot(w) - d.norm() * lean) > 0.0;
        // A rational piece's slopes are quotients, twice the work.
        let each = if self.net.constant_weight().is_some() {
            20
        } else {
            40
        };
        us.iter().all(|&u| {
            vs.iter().all(|&v| {
                let Some([du, dv]) = self.net.rect_slopes(u, v) else {
                    return false;
                };
                self.work += each * (du.len() + dv.len());
                du.iter().all(|&d| leans(d, both) && leans(d, one))
                    && dv.iter().all(|&d| leans(d, both) && leans(-d, one))
            })
        })
    }

    /// Whether some direction that the two cells give parts them by the gap.
    fn parted(&mut self, a: &Held, b: &Held) -> bool {
        self.work += 1;
        let about = |h: &Held| Point3::origin() + lift(h.middle - Point3::origin());
        let balls = (about(b) - about(a)).norm() - point(a.radius) - point(b.radius);
        if certified_lo(balls) > self.gap {
            return true;
        }
        // A wide cell that turns so far has no side that a plane rests on.
        if [a, b].iter().any(|h| h.several && h.most_turn() > 1.0) {
            return false;
        }
        let apart = b.middle - a.middle;
        let less = |w: Vec3<f64>| apart - w * apart.dot(w);
        let ways = [
            apart,
            a.normal,
            b.normal,
            less(a.along[0]),
            less(a.along[1]),
            less(b.along[0]),
            less(b.along[1]),
            a.along[0],
            a.along[1],
            b.along[0],
            b.along[1],
        ];
        // The best of them is chosen by plain values, and is then shown.
        self.work += (a.points.len() + b.points.len()) / 2;
        let gap = |(x, y): ((f64, f64), (f64, f64))| (y.0 - x.1).max(x.0 - y.1);
        let best = (ways.into_iter().filter_map(unit))
            .map(|w| (gap((a.guessed_reach(w), b.guessed_reach(w))), w))
            .max_by(|x, y| x.0.total_cmp(&y.0));
        let Some((_, way)) = best.filter(|&(guess, _)| guess > self.gap) else {
            return false;
        };
        self.work += a.points.len() + b.points.len();
        let (way, origin) = (lift(way), about(a));
        let ((al, ah), (bl, bh)) = (a.reach(way, origin), b.reach(way, origin));
        let shown = |low: f64, high: f64| certified_lo(point(low) - point(high)) > self.gap;
        shown(bl, ah) || shown(al, bh)
    }

    /// A cell's two halves along `axis`, cut at the knot nearest its middle
    /// where one lies inside it; `None` at the last place.
    fn halves(&self, cell: Cell, axis: usize) -> Option<[Cell; 2]> {
        let (lo, hi) = cell[axis];
        let mid = geom::mid_param(lo, hi);
        let at = (self.knots[axis].iter().copied())
            .filter(|&k| lo < k && k < hi)
            .min_by(|a, b| (a - mid).abs().total_cmp(&(b - mid).abs()))
            .unwrap_or(mid);
        let (mut low, mut high) = (cell, cell);
        low[axis].1 = at;
        high[axis].0 = at;
        (lo < at && at < hi).then_some([low, high])
    }
}

/// **Along which axes a net closes**: its first and its last row have the same
/// weights, and control points within the band's zero of each other. So the two
/// sides of the chart are one curve to the band, run alike.
fn closes(net: &NurbsSurface<Interval>, zero: f64) -> [bool; 2] {
    let (nu, nv) = net.control_counts();
    let (points, weights) = (net.control(), net.certified_weights());
    let single = |x: Interval| (certified_lo(x) == certified_hi(x)).then(|| certified_lo(x));
    let same = |i: usize, j: usize| {
        certified_hi((points[i] - points[j]).norm()) <= zero
            && single(weights[i]).is_some_and(|w| single(weights[j]) == Some(w))
    };
    [
        (0..nv).all(|j| same(j, (nu - 1) * nv + j)),
        (0..nu).all(|i| same(i * nv, i * nv + nv - 1)),
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::{Asked, keeps_to_one_sheet};
    use crate::boolean::SheetUnshown;
    use crate::test_support::{barrel, straight_barrel};
    use geom::{NurbsSurface, Surface};
    use geom_core::scalar_map::Included;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point3, RigidMotion, UnitVec3, Vec3};
    use std::sync::Arc;

    const SHOWN: Result<(), SheetUnshown> = Ok(());
    const COMES_NEAR: Result<(), SheetUnshown> = Err(SheetUnshown::ComesNear);

    fn asked<T: geom_core::SpanLocate>(net: NurbsSurface<T>) -> Result<(), SheetUnshown> {
        let band = Band::new(1e-9, 1e-8).unwrap();
        keeps_to_one_sheet(&Surface::Nurbs(Arc::new(net)), band)
    }

    /// `net` asked as it stands, and turned two ways that line nothing up with
    /// an axis: one answer.
    fn asked_turned(net: &NurbsSurface<f64>) -> Result<(), SheetUnshown> {
        let about = |x, y, z, angle| {
            let axis = UnitVec3::along(Vec3::new(x, y, z));
            RigidMotion::<f64>::rotation(axis, angle).unwrap()
        };
        let read = asked(net.clone());
        for by in [about(2.0, 3.0, 6.0, 0.7), about(-1.0, 0.5, 0.3, 2.1)] {
            let turned = asked(net.map_points(|p| by.transform_point(p)));
            assert_eq!(turned, read, "turned");
        }
        read
    }

    fn uniform(count: usize, degree: usize) -> KnotVector {
        let spans = count - degree;
        let at = |i: usize| {
            f64::from(u32::try_from(i).unwrap()) / f64::from(u32::try_from(spans).unwrap())
        };
        let mut knots = vec![0.0; degree];
        knots.extend((0..=spans).map(at));
        knots.extend(vec![1.0; degree]);
        KnotVector::clamped(knots, degree).unwrap()
    }

    /// The strip `wide` across over the spline of `degree` with these control
    /// points.
    fn strip(row: &[[f64; 2]], degree: usize, wide: f64) -> NurbsSurface<f64> {
        NurbsSurface::new(
            uniform(row.len(), degree),
            uniform(2, 1),
            (row.iter())
                .flat_map(|&[x, z]| [0.0, wide].map(|y| Point3::new(x, y, z)))
                .collect(),
            vec![1.0; 2 * row.len()],
        )
        .unwrap()
    }

    /// An arch keeps to one sheet, and so do a hairpin whose legs do not meet
    /// and a teardrop, which comes back to its start and crosses itself nowhere.
    /// A loop, whose legs cross, does not.
    #[test]
    fn a_strip_that_crosses_itself_is_not_shown_and_one_that_does_not_is() {
        let cubic = |row: [[f64; 2]; 4]| asked_turned(&strip(&row, 3, 1.0));
        let arch = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        let hairpin = [[0.0, 0.0], [0.2, 3.0], [0.3, 3.0], [0.1, 0.0]];
        let crossed = [[0.0, 0.0], [2.0, 1.0], [-1.0, 1.0], [1.0, 0.0]];
        let teardrop = [[0.0, 0.0], [2.0, 1.0], [-2.0, 1.0], [0.0, 0.0]];
        assert_eq!(cubic(arch), SHOWN);
        assert_eq!(cubic(hairpin), SHOWN);
        assert_eq!(cubic(crossed), COMES_NEAR);
        assert_eq!(cubic(teardrop), SHOWN);
    }

    /// **The pose makes no difference**: walls that turn back beside
    /// themselves, narrow and wide against the gap, ripples and a roll. Legs
    /// within the band of each other are one place, or in band, by the kernel's
    /// own reading, and are not shown.
    #[test]
    fn a_wall_beside_itself_is_read_alike_however_it_is_turned() {
        let legs = |gap: f64, wide: f64| {
            let (g, zs) = (0.5 * gap, [0.0, 1.0, 2.0, 3.0]);
            let up = zs.map(|z| [-g, z]);
            let down = [3.0, 2.0, 1.0, 0.0].map(|z| [g, z]);
            asked_turned(&strip(&[up, down].concat(), 2, wide))
        };
        for (gap, wide) in [(1.0, 0.1), (0.5, 1.0), (0.05, 1.0), (0.2, 4.0)] {
            assert_eq!(legs(gap, wide), SHOWN, "{gap} apart, {wide} wide");
        }
        for gap in [1e-9, 1e-13] {
            assert_eq!(legs(gap, 1.0), COMES_NEAR, "{gap:e} apart");
        }
        let ripples: Vec<[f64; 2]> = (0..13_u32)
            .map(|i| {
                [
                    0.2 * f64::from(i),
                    [0.0, 0.5, 0.5, 0.0, -0.5, -0.5][i as usize % 6],
                ]
            })
            .collect();
        assert_eq!(asked_turned(&strip(&ripples, 3, 1.0)), SHOWN);
        let roll: Vec<[f64; 2]> = (0..25_u32)
            .map(|i| {
                let a = core::f64::consts::FRAC_PI_6 * f64::from(i);
                let r = 0.3 + 0.02 * a;
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        assert_eq!(asked_turned(&strip(&roll, 3, 1.0)), SHOWN);
    }

    /// A round wall on one net is shown across its seam. One whose two sides are
    /// off each other by a rounding closes as well, for the band has them one
    /// place, and so does one known to a rounding only. One whose sides
    /// stand in the band of each other, and not at its zero, is not shown.
    #[test]
    fn a_wall_that_closes_is_shown_across_its_seam() {
        assert_eq!(asked_turned(&straight_barrel()), SHOWN);
        assert_eq!(asked(barrel(1.0, 0.0)), SHOWN);
        assert_eq!(asked(barrel(1.0, 1e-15)), SHOWN);
        assert_eq!(asked(barrel(1.0, 5e-9)), COMES_NEAR);
        let net = straight_barrel().included::<Interval>();
        let wide = |x: Interval| x + Interval::from_bounds(-1e-15, 1e-15);
        let padded = net.map_points(|p| Point3::new(wide(p.x), wide(p.y), wide(p.z)));
        assert_eq!(asked(padded), SHOWN);
    }

    /// **A round wall is shown however long it is for its width**, and however
    /// it tapers. Along its rulings its tangents do not turn, so what is left to
    /// cut there is how loosely a rational net's slopes are read.
    #[test]
    fn a_round_wall_is_shown_however_long_it_is() {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let round = [
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
            [-1.0, 1.0],
            [-1.0, 0.0],
            [-1.0, -1.0],
            [0.0, -1.0],
            [1.0, -1.0],
            [1.0, 0.0],
        ];
        // The ellipse `1` by `flat`, scaled by `tip` over the height `tall`.
        let wall = |count: usize, flat: f64, tip: f64, tall: f64| {
            let mut knots = vec![0.0, 0.0, 0.0];
            for arc in 1..count / 2 {
                knots.extend([f64::from(u32::try_from(arc).unwrap()); 2]);
            }
            knots.extend([f64::from(u32::try_from(count / 2).unwrap()); 3]);
            let points = (round[..count].iter())
                .flat_map(|&[x, y]| {
                    [(1.0, 0.0), (tip, tall)].map(|(r, z)| Point3::new(r * x, r * flat * y, z))
                })
                .collect();
            let weights = (0..count)
                .flat_map(|i| [if i % 2 == 1 { w } else { 1.0 }; 2])
                .collect();
            let across = KnotVector::clamped(knots, 2).unwrap();
            NurbsSurface::new(across, uniform(2, 1), points, weights).unwrap()
        };
        assert_eq!(asked(wall(3, 0.75, 0.5, 1.0)), SHOWN, "a quarter of a cone");
        assert_eq!(asked(wall(5, 0.75, 0.5, 1.0)), SHOWN, "half a cone");
        for tall in [0.01, 1.0, 100.0] {
            assert_eq!(asked(wall(9, 1.0, 1.0, tall)), SHOWN, "a tube {tall} tall");
            assert_eq!(asked(wall(9, 1.0, 0.01, tall)), SHOWN, "a cone {tall} tall");
        }
    }

    /// **Every piece laid over a seam is read.** The strip closes. Its end is
    /// straight, and its start turns back over it, so the end's piece alone would
    /// clear the two.
    #[test]
    fn the_piece_past_a_seam_is_read_with_the_one_before_it() {
        let row = [
            [0.0, 0.0],
            [1.0, 0.0],
            [2.0, 1.0],
            [0.0, 2.0],
            [-1.0, 0.5],
            [-1.5, -1.0],
            [-3.0, -1.0],
            [-3.0, 0.0],
            [-2.0, 0.0],
            [-1.0, 0.0],
            [0.0, 0.0],
        ];
        let net = strip(&row, 2, 0.5);
        assert_eq!(asked(net.clone()), COMES_NEAR);
        let (net, band) = (net.included::<Interval>(), Band::new(1e-9, 1e-8).unwrap());
        let mut asked = Asked::of(&net, band).unwrap();
        assert_eq!(asked.closed, [true, false]);
        let (end, start, wide) = ((0.9, 1.0), (0.0, 0.5), [(0.0, 1.0)]);
        let along = [Vec3::unit_x(), Vec3::unit_y()];
        assert!(asked.one_to_one(&[end], &wide, along), "the end alone");
        assert!(
            !asked.one_to_one(&[end, start], &wide, along),
            "with the start"
        );
    }

    /// A sheet with a side that is a point is told by that.
    #[test]
    fn a_side_that_is_a_point_says_so() {
        let dome = strip(&[[0.0, 0.0], [0.4, 0.4], [1.0, 0.5]], 2, 1.0);
        let first = core::cell::Cell::new(0);
        let pinched = dome.map_points(|p| {
            first.set(first.get() + 1);
            if first.get() <= 2 {
                Point3::origin()
            } else {
                p
            }
        });
        assert_eq!(asked(pinched), Err(SheetUnshown::Singular));
    }
}
