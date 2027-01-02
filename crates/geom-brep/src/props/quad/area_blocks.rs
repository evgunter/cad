//! **A spline face's area, block by block** ([`FaceArea`]): the one rule
//! every spline lane reads an area by, and the state that a walk refines
//! it in. The chart is cut into blocks, each inside one knot-span cell,
//! and each block's enclosure of `∫∫ |S_u×S_v|` over its part of the face
//! is a fact of its own: a block can be cut finer, or read against a finer
//! polygon of the trim, whatever the others stand at.

use std::rc::Rc;

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, cross};
use geom_core::spline::{KnotVector, ParamRange, algebra};

use super::cells::{
    HULL_BLOCKS_PER_SPAN, MeasureCells, SpanCell, cell_locator, cell_mean_reach, cell_reach,
    range_cell,
};
use super::net::{
    Collapse, PatchGrid, PatchNet, PatchRect, RVec3, grid_column, grid_vec, norm, norm_hi,
    normal_partials, range_spans, widen,
};
use crate::props::PropsError;
use crate::props::bracket::{AbsEnclosure as _, lo_or_refuse, mid, pt};

/// Cells per knot span, per axis, of an area's first reading, in
/// [`HULL_BLOCKS_PER_SPAN`] blocks.
// work-bound: unspendable — every cell is read, and how wide the area is turns on how many
pub(super) const AREA_CELLS_PER_SPAN: usize = 32;

/// Weight of one area cell in a chart of bidegree `(p, q)`, in the
/// question's unit ([`super::run::KERNEL_QUESTION_WORK`]): one point read of
/// `|S_u×S_v|`. This and [`w_area_hull`] only rank an area's blocks beside the
/// flux's rounds, and bound nothing: a weight off by a factor buys in a worse
/// order, and what is read holds all the same. They are fitted to
/// `the_area_weights_beside_the_clock` (this file's tests), which prints what a
/// cell and a block cost on the machine that runs it. A block is 64 cells and
/// one reading of its bounds.
const fn w_area_cell(rational: bool, p: usize, q: usize) -> usize {
    let row = (q + 1) * (q + 1);
    if rational {
        2 * row + 3 * p.saturating_sub(q) / 2
    } else {
        row / 2 + p.saturating_sub(q) / 2
    }
}

/// Weight of one block's bounds: `|S_u×S_v|`'s range and its slopes', off
/// the quotient statement restricted to the block ([`MeasureCells`]).
const fn w_area_hull(rational: bool, p: usize, q: usize) -> usize {
    let longest = if p > q { p } else { q };
    (if rational { 48 } else { 24 }) * p * q * longest
}

/// Weight of forming the quotient statement of one knot-span cell, as a
/// multiple of one reading of a block's bounds off it. It is charged to the first reading alone, as every entry's
/// set-up is left out of what a round costs.
// work-bound: unspendable — no loop: what a cell is charged
const W_STATEMENT: usize = 16;

/// Weight, a block of a trimmed face, of each piece an image of the polygon
/// it is read against: the pieces' insertions, shared over the blocks along
/// the boundary. The knots the image is stored on are not charged
/// (`docs/DESIGN.md` `[tolerance.measure]`): a build reads each of them a
/// fixed number of times, whatever its pieces, so the charge outgrows them as
/// the pieces double.
// work-bound: unspendable — no loop: what a block is charged
const W_POLYGON_PIECE: usize = 4;

/// What the rule reads of the density `g = |S_u×S_v|` over one block: its
/// range, and upper bounds on its two slopes. `| ∂_d|c| | ≤ |∂_d c|`, so
/// the slopes are Lipschitz constants where `g` itself has a kink.
#[derive(Clone, Copy)]
struct Bounds {
    hull: Interval,
    slope: (f64, f64),
}

/// **A chart's density as the area rule reads it**: at a point, and
/// bounded over a block.
pub(super) struct Density<'a> {
    net: &'a PatchNet<'a>,
    rect: PatchRect,
    grids: Grids<'a>,
    /// The quotient statement over the whole rectangle, where the lane has
    /// formed it for its flux.
    given: Option<&'a MeasureCells<'a>>,
    /// The statement of each knot-span cell a block was bounded in.
    formed: core::cell::RefCell<std::collections::BTreeMap<(usize, usize), Formed<'a>>>,
}

/// One knot-span cell's quotient statement, or why it has none.
type Formed<'a> = Result<Rc<MeasureCells<'a>>, PropsError>;

/// The derivative grids a density's point reads are taken off.
#[derive(Clone, Copy)]
enum Grids<'a> {
    /// `S_u`, `S_v`, `S_uu`, `S_uv`, `S_vv`.
    Polynomial([Option<&'a PatchGrid>; 5]),
    /// `A`, `A_u`, `A_v`, `w`, `w_u`, `w_v` of `S = A/w`.
    Rational([Option<&'a PatchGrid>; 6]),
}

/// `g` along one column of the chart.
pub(super) type ColumnRead<'a> = Box<dyn Fn(f64) -> Interval + 'a>;

/// **The grids a net's density is read off**, for a reader that has none of its
/// own: a lane that forms them for its flux lends those
/// ([`Density::polynomial`], [`Density::rational`]).
pub(super) enum DensityGrids {
    Polynomial([Option<PatchGrid>; 5]),
    Rational([Option<PatchGrid>; 6]),
}

impl DensityGrids {
    pub(super) fn of(net: &PatchNet<'_>) -> Self {
        let both = |g: &PatchGrid| (g.deriv_u(), g.deriv_v());
        if net.is_rational() {
            let (a, w) = (
                PatchGrid::base(&net.homogeneous()),
                PatchGrid::base(&net.weight_net()),
            );
            let ((au, av), (wu, wv)) = (both(&a), both(&w));
            Self::Rational([Some(a), au, av, Some(w), wu, wv])
        } else {
            let (su, sv) = both(&PatchGrid::base(&net.positions()));
            let (suu, suv) = su.as_ref().map_or((None, None), both);
            let svv = sv.as_ref().and_then(PatchGrid::deriv_v);
            Self::Polynomial([su, sv, suu, suv, svv])
        }
    }

    /// The density of `net`, which these are the grids of, over `rect`.
    pub(super) fn density<'a>(&'a self, net: &'a PatchNet<'a>, rect: PatchRect) -> Density<'a> {
        match self {
            Self::Polynomial(grids) => {
                Density::polynomial(net, rect, grids.each_ref().map(Option::as_ref))
            }
            Self::Rational(grids) => {
                Density::rational(net, rect, grids.each_ref().map(Option::as_ref))
            }
        }
    }
}

impl<'a> Density<'a> {
    /// A polynomial chart's, off `[S_u, S_v, S_uu, S_uv, S_vv]`, over
    /// `rect`.
    pub(super) fn polynomial(
        net: &'a PatchNet<'a>,
        rect: PatchRect,
        grids: [Option<&'a PatchGrid>; 5],
    ) -> Self {
        Self {
            net,
            rect,
            grids: Grids::Polynomial(grids),
            given: None,
            formed: core::cell::RefCell::default(),
        }
    }

    /// A rational chart's, off `[A, A_u, A_v, w, w_u, w_v]`.
    pub(super) fn rational(
        net: &'a PatchNet<'a>,
        rect: PatchRect,
        grids: [Option<&'a PatchGrid>; 6],
    ) -> Self {
        Self {
            net,
            rect,
            grids: Grids::Rational(grids),
            given: None,
            formed: core::cell::RefCell::default(),
        }
    }

    /// The same density, its statement the one its flux has formed.
    pub(super) fn measured_by(self, measure: &'a MeasureCells<'a>) -> Self {
        Self {
            given: Some(measure),
            ..self
        }
    }

    /// `g` along the column at `u`, the `u` collapse taken once.
    pub(super) fn column(&self, u: f64) -> ColumnRead<'a> {
        match self.grids {
            Grids::Polynomial([su, sv, ..]) => {
                let at = grid_column([su, sv], Collapse::At(u));
                Box::new(move |v| {
                    let [su, sv] = at(Collapse::At(v));
                    norm(cross(&su, &sv))
                })
            }
            Grids::Rational(grids) => {
                let at = grid_column(grids, Collapse::At(u));
                Box::new(move |v| {
                    let [a, au, av, w, wu, wv] = at(Collapse::At(v));
                    let (w, wu, wv) = (w[0], wu[0], wv[0]);
                    let (base, ta, tb) = (cross(&au, &av), cross(&au, &a), cross(&a, &av));
                    let w3 = w.powi(3);
                    let n: RVec3 =
                        core::array::from_fn(|k| (w * base[k] - wv * ta[k] - wu * tb[k]) / w3);
                    norm(n)
                })
            }
        }
    }

    /// The bounds over each block `u × vs[k]`, each inside one knot-span
    /// cell. A polynomial chart's `first` reading takes them off its control
    /// net, whose hulls are a knot span's however small the block, and once a
    /// span; every other reading takes them off the quotient statement on the
    /// block itself, so they narrow with it.
    fn bounds(
        &self,
        u: (f64, f64),
        vs: &[(f64, f64)],
        first: bool,
        kept: &mut SpanBounds,
    ) -> Result<Vec<Bounds>, PropsError> {
        let row = [range_cell(self.net.knots_u(), u)?];
        let column = (vs.iter())
            .map(|v| range_cell(self.net.knots_v(), *v))
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::with_capacity(vs.len());
        for (cells, vs) in (column.chunk_by(|a, b| a.span == b.span)).scan(0, |at, cells| {
            let from = *at;
            *at += cells.len();
            Some((cells, &vs[from..*at]))
        }) {
            let statement = match self.grids {
                Grids::Polynomial(grids) if first => Err(grids),
                Grids::Polynomial(grids) => self.statement(&row[0], &cells[0]).map_err(|_| grids),
                Grids::Rational(_) => Ok(self.statement(&row[0], &cells[0])?),
            };
            match statement {
                Ok(measure) => {
                    out.extend((measure.get().area_bounds(&row, cells)?.into_iter()).map(
                        |(g_u, g_v, hull)| Bounds {
                            hull,
                            slope: (g_u, g_v),
                        },
                    ));
                }
                Err(grids) => {
                    for v in vs {
                        out.push(self.net_bounds(grids, u, *v, kept)?);
                    }
                }
            }
        }
        Ok(out)
    }

    /// The quotient statement of the knot-span cell that holds `u × v`.
    fn statement(&self, u: &SpanCell, v: &SpanCell) -> Result<Statement<'a>, PropsError> {
        if let Some(measure) = self.given {
            return Ok(Statement::Given(measure));
        }
        let mut formed = self.formed.borrow_mut();
        let held = formed.entry((u.span, v.span)).or_insert_with(|| {
            // Any part of the cell names it.
            let part = PatchRect::new((u.lo, u.hi, v.lo, v.hi))?;
            MeasureCells::build(self.net, part).map(Rc::new)
        });
        held.clone().map(Statement::Formed)
    }

    /// The control net's bounds over the span rectangle holding `u × v`,
    /// `kept` from the last block read there.
    fn net_bounds(
        &self,
        [su, sv, suu, suv, svv]: [Option<&PatchGrid>; 5],
        u: (f64, f64),
        v: (f64, f64),
        kept: &mut SpanBounds,
    ) -> Result<Bounds, PropsError> {
        let (ku, kv) = (self.net.knots_u(), self.net.knots_v());
        let at = (range_cell(ku, u)?.span, range_cell(kv, v)?.span);
        if let Some(bounds) = kept.of.get(&at) {
            return Ok(*bounds);
        }
        // The span's part of the rectangle read.
        let (u0, u1, v0, v1) = self.rect.corners();
        let over = |k: &[f64], s: usize, (lo, hi): (f64, f64)| {
            ParamRange::new(k[s].max(lo), k[s + 1].min(hi)).map(Collapse::Over)
        };
        let (Some(cu), Some(cv)) = (
            over(ku.knots(), at.0, (u0, u1)),
            over(kv.knots(), at.1, (v0, v1)),
        ) else {
            unreachable!("a block's span meets the rectangle it is a block of")
        };
        let read = |g| grid_vec(g, cu, cv);
        let (h_su, h_sv) = (read(su), read(sv));
        let (d_u, d_v) = normal_partials(&h_su, &h_sv, &read(suu), &read(suv), &read(svv));
        let bounds = Bounds {
            hull: norm(cross(&h_su, &h_sv)),
            slope: (norm_hi(d_u), norm_hi(d_v)),
        };
        kept.of.insert(at, bounds);
        Ok(bounds)
    }

    const fn is_polynomial(&self) -> bool {
        matches!(self.grids, Grids::Polynomial(_))
    }

    /// The work of one cell, and of one block's bounds.
    fn weights(&self) -> (usize, usize) {
        let (p, q) = (self.net.knots_u().degree(), self.net.knots_v().degree());
        let rational = matches!(self.grids, Grids::Rational(_));
        (w_area_cell(rational, p, q), w_area_hull(rational, p, q))
    }
}

/// A quotient statement a density reads.
enum Statement<'a> {
    Given(&'a MeasureCells<'a>),
    Formed(Rc<MeasureCells<'a>>),
}

impl Statement<'_> {
    fn get(&self) -> &MeasureCells<'_> {
        match self {
            Self::Given(measure) => measure,
            Self::Formed(measure) => measure,
        }
    }
}

/// The control net's bounds a reading has taken, by span rectangle.
#[derive(Default)]
struct SpanBounds {
    of: std::collections::BTreeMap<(usize, usize), Bounds>,
}

/// **A trimmed face's region as the area rule reads it**, on one polygon of
/// its trim: a closed walk of exact chords, and beside it the boxes that
/// hold every point of the true boundary, each with the most chart area
/// its piece of the boundary and its chord can differ by.
///
/// The region is the points that the trim's loops wind, once and one way,
/// as the lane's caller has shown.
pub(super) struct Region {
    /// The chords, end to end: every loop's closes exactly.
    pub(super) chords: Vec<Chord>,
    pub(super) pieces: Vec<RegionPiece>,
}

/// One piece of a [`Region`]'s boundary.
pub(super) struct RegionPiece {
    /// The box holding the piece and its chord.
    pub(super) u: (f64, f64),
    pub(super) v: (f64, f64),
    /// The chart area between them that a finer polygon narrows: the lune's.
    pub(super) lune: f64,
    /// The rest of it: the brackets of the piece's ends.
    pub(super) fixed: f64,
}

type Chord = ((f64, f64), (f64, f64));

/// Whether a box side `(a, b)` holds a point inside `(c, d)`. A bound that
/// is no number keeps it.
fn meet((a, b): (f64, f64), (c, d): (f64, f64)) -> bool {
    !(b <= c || d <= a)
}

/// The part of a [`Region`] that one block, or one cell, can meet.
struct RegionPart<'r> {
    chords: Vec<Chord>,
    pieces: Vec<&'r RegionPiece>,
}

/// What of a cell the face covers.
#[derive(Clone, Copy)]
enum Covered {
    None,
    /// The whole cell: no point of the boundary lies in it. The polygon
    /// winds it by `wound`.
    Whole {
        wound: Interval,
    },
    Part {
        /// The chart area covered.
        area: Interval,
        /// The integral of the times the polygon winds a point of the cell.
        wound: Interval,
        /// How much of what the boundary and the polygon may differ by here a
        /// finer polygon narrows.
        lune: f64,
    },
}

impl<'r> RegionPart<'r> {
    /// What of `chords` and `pieces` the box `u × v` can meet: the chords
    /// over its columns, but those below it, whose columns stop short of it.
    fn of(
        chords: &[Chord],
        pieces: impl Iterator<Item = &'r RegionPiece>,
        u: (f64, f64),
        v: (f64, f64),
    ) -> Self {
        let over = |c: &&Chord| {
            let ((ua, va), (ub, vb)) = **c;
            meet((ua.min(ub), ua.max(ub)), u) && va.max(vb) > v.0
        };
        Self {
            chords: chords.iter().filter(over).copied().collect(),
            pieces: pieces.filter(|p| meet(p.u, u) && meet(p.v, v)).collect(),
        }
    }

    /// **The chart area of the face in the cell `u × v`.**
    ///
    /// Green's theorem over the clamped height `c(v) = clamp(v, v₀, v₁) − v₀`,
    /// whose `v` slope is one in the cell's rows and nothing outside them:
    /// `−∮ c du` over the chords' parts in the cell's columns is the
    /// integral over the cell of the times the polygon winds a point. The
    /// boundary and the polygon differ by no more than the pieces here say,
    /// and the boundary winds each point of the face once and one way, and no
    /// other point, so the face's area here is that integral's magnitude, and
    /// between nothing and the cell's own.
    fn covered(&self, u: (f64, f64), v: (f64, f64)) -> Covered {
        let height = pt(v.1) - pt(v.0);
        let whole = (pt(u.1) - pt(u.0)) * height;
        let mut wound = Interval::zero();
        for &((ua, va), (ub, vb)) in &self.chords {
            let (p, q) = (ua.clamp(u.0, u.1), ub.clamp(u.0, u.1));
            if p == q {
                continue;
            }
            let rise = (va.min(vb), va.max(vb));
            let at = |x: f64| {
                if x == ua {
                    pt(va)
                } else if x == ub {
                    pt(vb)
                } else {
                    let along = (pt(x) - pt(ua)) / (pt(ub) - pt(ua));
                    (pt(va) + (pt(vb) - pt(va)) * along).clamped_to(rise.0, rise.1)
                }
            };
            wound = wound + (pt(p) - pt(q)) * mean_height(at(p), at(q), v, height);
        }
        if self.pieces.is_empty() {
            // One number over the whole cell, a count of windings, read
            // apart from zero by far more than its rounding.
            return if lo_or_refuse(wound.abs_enclosure()) > 0.5 * certified_hi(whole) {
                Covered::Whole { wound }
            } else {
                Covered::None
            };
        }
        let (off, lune) = self.off();
        let area = (widen(wound, off).abs_enclosure()).clamped_to(0.0, certified_hi(whole));
        if certified_hi(area) == 0.0 {
            return Covered::None;
        }
        Covered::Part { area, wound, lune }
    }

    /// The most chart area the boundary's pieces here and their chords differ
    /// by, and how much of it a finer polygon narrows.
    fn off(&self) -> (f64, f64) {
        let (off, lune) = (self.pieces.iter()).fold((Interval::zero(), 0.0), |(off, lune), p| {
            (off + pt(p.lune) + pt(p.fixed), lune + p.lune)
        });
        (certified_hi(off), lune)
    }
}

/// The image of `x` under the clamp to `[lo, hi]`.
fn clamp(x: Interval, lo: f64, hi: f64) -> Interval {
    use geom_core::Bounds as _;
    x.ends().map_or(x, |e| {
        Interval::from_bounds(e.lo().clamp(lo, hi), e.hi().clamp(lo, hi))
    })
}

/// The mean of `clamp(v, v₀, v₁) − v₀` as `v` runs straight from `a` to
/// `b`: the difference of its integral over their distance, held between its
/// values at the two ends, since it rises with `v`.
fn mean_height(a: Interval, b: Interval, (v0, v1): (f64, f64), height: Interval) -> Interval {
    let (lo, hi) = (
        lo_or_refuse(a).min(lo_or_refuse(b)),
        certified_hi(a).max(certified_hi(b)),
    );
    if hi <= v0 {
        return Interval::zero();
    }
    if lo >= v1 {
        return height;
    }
    if lo >= v0 && hi <= v1 {
        return (a + b) * pt(0.5) - pt(v0);
    }
    let top = certified_hi(height);
    let clamped = |x: Interval| clamp(x - pt(v0), 0.0, top);
    let ends = Interval::hull(clamped(a), clamped(b));
    let run = b - a;
    if lo_or_refuse(run.abs_enclosure()) <= 0.0 {
        return ends;
    }
    let integral = |x: Interval| {
        let inside = clamped(x);
        let past = clamp(x - pt(v1), 0.0, f64::MAX);
        inside.sqr() * pt(0.5) + height * past
    };
    let mean = (integral(b) - integral(a)) / run;
    mean.clamped_to(lo_or_refuse(ends), certified_hi(ends))
}

/// **What a finer read of a block would change**: the step that takes the
/// most of its width off for its cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finer {
    /// Cut across `u`.
    U,
    /// Cut across `v`.
    V,
    /// Read against a polygon of twice the pieces.
    Polygon,
}

/// A block's next step: the width it takes off, and its work.
#[derive(Clone, Copy, Debug)]
struct Step {
    finer: Finer,
    gain: f64,
    work: usize,
}

/// One block of a [`FaceArea`].
#[derive(Clone, Copy, Debug)]
struct Block {
    u: (f64, f64),
    v: (f64, f64),
    /// Its cells, across `u` and `v`.
    grid: (usize, usize),
    /// The area of the face's part in it.
    area: Interval,
    /// The parts of `area`'s width that the cells' `u` extent, their `v`
    /// extent and the polygon's pieces make.
    by: [f64; 3],
    /// How much of `area`'s width stands over the area its cells' middles
    /// make, as a share ([`share_above`]).
    above: f64,
    /// The pieces an image that its polygon was read at.
    pieces: usize,
    /// The work of reading it.
    work: usize,
    /// Whether the high-order rule read it ([`AreaSource::served`]), whole.
    /// It is cut in halves that the same rule reads.
    by_rule: bool,
}

impl Block {
    fn halves(&self, across_u: bool) -> Option<[Self; 2]> {
        let (lo, hi) = if across_u { self.u } else { self.v };
        let at = geom::mid_param(lo, hi);
        (lo < at && at < hi).then(|| {
            [(lo, at), (at, hi)].map(|half| {
                let mut block = *self;
                *(if across_u { &mut block.u } else { &mut block.v }) = half;
                block
            })
        })
    }

    /// The step that buys the most, the width it takes off and its work;
    /// `None` where what is left is rounding, by the walk's own floor
    /// ([`super::run::at_floor`]).
    fn finer(&self) -> Option<Step> {
        let [by_u, by_v, by_polygon] = self.by;
        let cut = self.work.saturating_mul(2);
        let steps = [
            // Half the extent, half of what the density's slope makes over it.
            (Finer::U, 0.5 * by_u, cut, self.halves(true).is_some()),
            (Finer::V, 0.5 * by_v, cut, self.halves(false).is_some()),
            // Twice the pieces, a quarter of their lunes.
            (Finer::Polygon, 0.75 * by_polygon, cut, true),
        ];
        steps
            .into_iter()
            .filter(|&(_, gain, _, can)| {
                can && gain > 0.0 && !super::run::at_floor(gain, self.area.width())
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(finer, gain, work, _)| Step { finer, gain, work })
    }
}

/// **A spline face's area as a walk refines it**: the blocks its chart is
/// cut into, each with its own enclosure of its part of the area. The first
/// reading lays them and every later one refines the blocks it is asked
/// ([`Self::open`]), each whichever way narrows it most, so what an area
/// costs follows where its width lies.
///
/// **It is of the face's own numbers**: a face whose points moved, under a
/// rigid motion as under any other, is another face to it, since the points
/// it then stores are rounded anew. Its caller says so ([`Self::moved`]), and
/// the next reading reads the face afresh.
#[derive(Clone, Debug)]
pub struct FaceArea {
    blocks: Vec<Block>,
    /// The metric area beside the blocks: what the stored boundary may
    /// stand off the chart region they cover.
    rest: f64,
    moved: bool,
    spent: usize,
}

/// **How far a step moves each end of an area's enclosure**, about: an
/// answer may wait on one end alone (a resolution is metered at the least
/// area), and a step that moves the other buys it nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndsMove {
    /// How far the least area rises.
    pub least: f64,
    /// How far the greatest comes down.
    pub most: f64,
}

impl EndsMove {
    /// A width of `width` taken off, `above` of it off the greatest end.
    #[must_use]
    pub fn shared(width: f64, above: f64) -> Self {
        if !width.is_finite() {
            return Self {
                least: width,
                most: width,
            };
        }
        let most = above * width;
        Self {
            least: width - most,
            most,
        }
    }

    fn width(self) -> f64 {
        self.least + self.most
    }
}

/// What a rule of its own reads of the area over `u × v`, and the work.
pub(super) type Served<'a> = dyn Fn((f64, f64), (f64, f64)) -> (Option<Interval>, usize) + 'a;

/// Where a [`FaceArea`] is read from.
pub(super) struct AreaSource<'a, 's> {
    pub(super) density: Density<'a>,
    /// **The high-order rule of a rational chart** ([`super::ellipse`]): the
    /// area over a part of one knot-span cell where the rule serves it, and
    /// the work of finding out. `None` where there is none. It reads a cell
    /// that the face covers whole, far narrower than blocks do.
    pub(super) served: Option<&'s Served<'s>>,
    /// The region at a number of pieces an image; `None` for a face that is
    /// its chart rectangle whole.
    #[allow(clippy::type_complexity)]
    pub(super) region: Option<&'s dyn Fn(usize) -> Result<Region, PropsError>>,
    /// The pieces an image of the first reading's polygon.
    pub(super) pieces: usize,
    /// [`FaceArea`]'s `rest`.
    pub(super) rest: f64,
}

/// The regions a reading has built, by their pieces an image.
type Regions = std::collections::BTreeMap<usize, Option<Rc<Region>>>;

impl AreaSource<'_, '_> {
    /// The region at `pieces`, built once a reading.
    fn region_at(
        &self,
        pieces: usize,
        built: &mut Regions,
    ) -> Result<Option<Rc<Region>>, PropsError> {
        let Some(region) = self.region else {
            return Ok(None);
        };
        if let Some(held) = built.get(&pieces) {
            return Ok(held.clone());
        }
        let region = Some(Rc::new(region(pieces)?));
        built.insert(pieces, region.clone());
        Ok(region)
    }

    /// The block `u × v` of one knot-span cell as the rule reads it, `None`
    /// where it declines it or there is none; the work goes on `spent`.
    fn by_rule(&self, u: (f64, f64), v: (f64, f64), spent: &mut usize) -> Option<Block> {
        let (area, work) = self.served?(u, v);
        *spent = spent.saturating_add(work);
        let area = area?;
        // Cut across the longer side of its chart.
        let along_u = f64::from(u.1 - u.0 >= v.1 - v.0);
        Some(Block {
            u,
            v,
            grid: (1, 1),
            area,
            by: [area.width() * along_u, area.width() * (1.0 - along_u), 0.0],
            above: 0.5,
            pieces: self.pieces,
            work,
            by_rule: true,
        })
    }

    /// **The first reading**: a knot-span cell that the high-order rule serves
    /// by the rule, and every other one that the rectangle meets in
    /// [`AREA_CELLS_PER_SPAN`] cells each way. A trimmed face's chart is
    /// often a fit of many spans, so its spans share twice that many cells
    /// between them, and each has one at least.
    pub(super) fn read(&self) -> Result<FaceArea, PropsError> {
        let (u0, u1, v0, v1) = self.density.rect.corners();
        let (knots_u, knots_v) = (self.density.net.knots_u(), self.density.net.knots_v());
        let mut spent = 0;
        // By where each span starts, which its blocks are found by.
        let (spans_u, spans_v) = (
            range_spans(knots_u.knots(), u0, u1),
            range_spans(knots_v.knots(), v0, v1),
        );
        let mut served: Vec<Block> = Vec::new();
        for &u in &spans_u {
            for &v in &spans_v {
                served.extend(self.by_rule(u, v, &mut spent));
            }
        }
        let is_served = |u: (f64, f64), v: (f64, f64)| {
            let within = |a: (f64, f64), b: (f64, f64)| b.0 <= a.0 && a.1 <= b.1;
            served.iter().any(|b| within(u, b.u) && within(v, b.v))
        };
        let lay = |knots: &[f64], lo: f64, hi: f64| {
            let spans = range_spans(knots, lo, hi);
            let cells = if self.region.is_some() {
                (2 * AREA_CELLS_PER_SPAN / spans.len().max(1))
                    .clamp(1, AREA_CELLS_PER_SPAN)
                    .next_power_of_two()
            } else {
                AREA_CELLS_PER_SPAN
            };
            let blocks = cells.min(HULL_BLOCKS_PER_SPAN);
            let sides: Vec<(f64, f64)> = (spans.into_iter())
                .flat_map(|(a, b)| pairs(&cuts(a, b, blocks)))
                .collect();
            (sides, cells / blocks)
        };
        let (us, nu) = lay(self.density.net.knots_u().knots(), u0, u1);
        let (vs, nv) = lay(self.density.net.knots_v().knots(), v0, v1);
        let asked: Vec<Block> = (us.iter())
            .flat_map(|&u| vs.iter().map(move |&v| (u, v)))
            .filter(|&(u, v)| !is_served(u, v))
            .map(|(u, v)| Block {
                u,
                v,
                grid: (nu, nv),
                area: Interval::zero(),
                by: [0.0; 3],
                above: 0.5,
                pieces: self.pieces,
                work: 0,
                by_rule: false,
            })
            .collect();
        let mut built = Regions::new();
        self.region_at(self.pieces, &mut built)?;
        let mut blocks = self.read_blocks(&asked, true, &built, &mut spent)?;
        if !self.density.is_polynomial() && !asked.is_empty() {
            let spans = |side: &[(f64, f64)], knots: &KnotVector| {
                let cells = side.iter().map(|&s| range_cell(knots, s).map(|c| c.span));
                Ok::<_, PropsError>(
                    cells
                        .collect::<Result<std::collections::BTreeSet<_>, _>>()?
                        .len(),
                )
            };
            let statements = match self.density.formed.borrow().len() {
                0 => {
                    spans(&us, self.density.net.knots_u())?
                        * spans(&vs, self.density.net.knots_v())?
                }
                formed => formed,
            };
            let set_up = W_STATEMENT.saturating_mul(self.density.weights().1);
            spent = spent.saturating_add(statements.saturating_mul(set_up));
        }
        blocks.extend(served);
        Ok(FaceArea {
            blocks,
            rest: self.rest,
            moved: false,
            spent,
        })
    }

    /// **`held` with the blocks `picks` each taken its next step**
    /// ([`Block::finer`]), or the first reading where the face has moved
    /// under it.
    pub(super) fn refine(&self, held: &FaceArea, picks: &[usize]) -> Result<FaceArea, PropsError> {
        if held.moved {
            return self.read();
        }
        let mut picked = vec![false; held.blocks.len()];
        for &k in picks {
            if let Some(p) = picked.get_mut(k) {
                *p = true;
            }
        }
        let mut built = Regions::new();
        let mut blocks: Vec<Block> = Vec::with_capacity(held.blocks.len() + picks.len());
        let mut asked: Vec<Block> = Vec::with_capacity(2 * picks.len());
        let mut spent = 0;
        for (&block, picked) in held.blocks.iter().zip(picked) {
            match block.finer().filter(|_| picked).map(|step| step.finer) {
                None => blocks.push(block),
                Some(Finer::Polygon) => {
                    let pieces = block.pieces.saturating_mul(2);
                    if self.region_at(pieces, &mut built).is_ok() {
                        asked.push(Block { pieces, ..block });
                    } else {
                        // A finer polygon is only a narrower reading: where
                        // the image refuses the cut the block stands, open to
                        // its other steps from then on.
                        let [by_u, by_v, _] = block.by;
                        blocks.push(Block {
                            by: [by_u, by_v, 0.0],
                            ..block
                        });
                    }
                }
                // The halves stand where they are the narrower reading; where
                // they are not, this is as narrow as the rule reads it.
                Some(cut) if block.by_rule => {
                    let halves = block.halves(cut == Finer::U).and_then(|[a, b]| {
                        let a = self.by_rule(a.u, a.v, &mut spent)?;
                        Some([a, self.by_rule(b.u, b.v, &mut spent)?])
                    });
                    match halves {
                        Some([a, b]) if (a.area + b.area).width() < block.area.width() => {
                            blocks.extend([a, b]);
                        }
                        _ => blocks.push(Block {
                            by: [0.0; 3],
                            ..block
                        }),
                    }
                }
                Some(cut) => {
                    self.region_at(block.pieces, &mut built)?;
                    asked.extend(block.halves(cut == Finer::U).into_iter().flatten());
                }
            }
        }
        blocks.extend(self.read_blocks(&asked, false, &built, &mut spent)?);
        Ok(FaceArea {
            blocks,
            rest: held.rest,
            moved: false,
            spent,
        })
    }

    /// The first reading, or `held` with the blocks named read finer.
    pub(super) fn read_from(
        &self,
        held: Option<(&FaceArea, &[usize])>,
    ) -> Result<FaceArea, PropsError> {
        match held {
            None => self.read(),
            Some((held, picks)) => self.refine(held, picks),
        }
    }

    /// `asked` read, those the face does not reach left out.
    fn read_blocks(
        &self,
        asked: &[Block],
        first: bool,
        built: &Regions,
        spent: &mut usize,
    ) -> Result<Vec<Block>, PropsError> {
        let mut out = Vec::with_capacity(asked.len());
        let mut kept = SpanBounds::default();
        let (w_cell, w_hull) = self.density.weights();
        // Blocks one above another read the same columns.
        for row in asked.chunk_by(|a, b| a.u == b.u && a.grid.0 == b.grid.0) {
            let Some(&Block { u, grid, .. }) = row.first() else {
                continue;
            };
            let mut reads: Vec<(Block, Option<RegionPart<'_>>)> = Vec::with_capacity(row.len());
            for block in row {
                let part = match built.get(&block.pieces).and_then(Option::as_deref) {
                    None => None,
                    Some(region) => {
                        let part =
                            RegionPart::of(&region.chords, region.pieces.iter(), block.u, block.v);
                        match part.covered(block.u, block.v) {
                            Covered::None => continue,
                            Covered::Whole { .. } => None,
                            Covered::Part { .. } => Some(part),
                        }
                    }
                };
                reads.push((*block, part));
            }
            let vs: Vec<(f64, f64)> = reads.iter().map(|(b, _)| b.v).collect();
            let bounds = self.density.bounds(u, &vs, first, &mut kept)?;
            let mut sums: Vec<Sum> = reads.iter().map(|_| Sum::default()).collect();
            for cell_u in pairs(&cuts(u.0, u.1, grid.0)) {
                let column = core::cell::OnceCell::new();
                let at = cell_locator(cell_u.0, cell_u.1);
                for (((block, part), bounds), sum) in reads.iter().zip(&bounds).zip(&mut sums) {
                    for cell_v in pairs(&cuts(block.v.0, block.v.1, block.grid.1)) {
                        let covered = part.as_ref().map_or(
                            Covered::Whole {
                                wound: Interval::zero(),
                            },
                            |part| {
                                let pieces = part.pieces.iter().copied();
                                RegionPart::of(&part.chords, pieces, cell_u, cell_v)
                                    .covered(cell_u, cell_v)
                            },
                        );
                        if matches!(covered, Covered::None) {
                            continue;
                        }
                        let g = column.get_or_init(|| self.density.column(at))(cell_locator(
                            cell_v.0, cell_v.1,
                        ));
                        sum.add(cell_u, cell_v, covered, g, bounds);
                    }
                }
            }
            for (((block, part), bounds), sum) in reads.into_iter().zip(&bounds).zip(sums) {
                // Priced by its grid, whichever of its cells the boundary
                // leaves out: a price that followed them would follow how the
                // trim's curve is stored.
                let cells = block.grid.0 * block.grid.1;
                let polygon = if self.region.is_some() {
                    block.pieces.saturating_mul(W_POLYGON_PIECE)
                } else {
                    0
                };
                let work =
                    (w_hull.saturating_add(polygon)).saturating_add(cells.saturating_mul(w_cell));
                // A polynomial chart's first bounds are its control net's.
                let bounds_read = if first && self.density.is_polynomial() {
                    work - w_hull
                } else {
                    work
                };
                *spent = spent.saturating_add(bounds_read);
                let off = part.as_ref().map(RegionPart::off);
                let middles = sum.middles;
                let (area, by) = sum.read(off, bounds);
                out.push(Block {
                    area,
                    by,
                    above: share_above(area, middles),
                    work,
                    ..block
                });
            }
        }
        Ok(out)
    }
}

/// One block's two sums as its cells are read ([`Self::add`],
/// [`Self::read`]).
#[derive(Default)]
struct Sum {
    /// Each cell's own enclosure of the face's area in it.
    cells: Option<Interval>,
    by_cells: [f64; 3],
    /// The area as the cells' middles make it: a guess at where in the
    /// enclosure the area is, that ranks work and bounds nothing.
    middles: f64,
    /// The density's integral over the polygon, by the times it winds.
    wound: Option<Interval>,
    by_wound: [f64; 2],
}

impl Sum {
    /// Adds the cell `u × v`, of which the face covers `covered`, `g` its
    /// density at the cell's middle and `bounds` over a block that holds it.
    ///
    /// The density's mean over the cell is off `g` by at most each slope times
    /// the mean distance from the middle ([`cell_mean_reach`]), and its range
    /// by each slope times the greatest ([`cell_reach`]). Either is held to
    /// its range over the block, which needs no slope and is never negative.
    /// A whole cell takes its area times the mean; one that the boundary
    /// crosses takes the area covered times the range, and the whole cell less
    /// the area left out times the range, whichever way each is narrower.
    ///
    /// Beside it, the polygon's integral takes the area it winds times the
    /// range's middle, and the range's half-width over that area. The polygon
    /// may wind points both ways, or none that the face has: [`Self::read`]
    /// pays for those.
    fn add(
        &mut self,
        u: (f64, f64),
        v: (f64, f64),
        covered: Covered,
        g: Interval,
        bounds: &Bounds,
    ) {
        let whole = (pt(u.1) - pt(u.0)) * (pt(v.1) - pt(v.0));
        let over = |reach: fn(f64, f64) -> f64| {
            let (off_u, off_v) = (
                certified_hi(pt(reach(u.0, u.1)) * pt(bounds.slope.0)),
                certified_hi(pt(reach(v.0, v.1)) * pt(bounds.slope.1)),
            );
            let off = certified_hi(pt(off_u) + pt(off_v));
            let over =
                widen(g, off).clamped_to(lo_or_refuse(bounds.hull), certified_hi(bounds.hull));
            // The width shared between the axes as their slopes make it, or
            // on the longer side where there is no slope to go by.
            let share = if off > 0.0 && off.is_finite() {
                (off_u / off).min(1.0)
            } else if v.1 - v.0 > u.1 - u.0 {
                0.0
            } else {
                1.0
            };
            (over, share)
        };
        let (mean, along_u) = over(cell_mean_reach);
        let (part, by, wound, wide) = match covered {
            Covered::None => return,
            Covered::Whole { wound } => {
                let wide = certified_hi(whole) * mean.width();
                (whole * mean, (wide, along_u, 0.0), wound * mean, wide)
            }
            Covered::Part { area, wound, lune } => {
                let (range, along_u) = over(cell_reach);
                let most = certified_hi(whole);
                let left = clamp(whole - area, 0.0, most);
                let inside = area * range;
                let outside = whole * mean - left * range;
                let part = if inside.width() <= outside.width() {
                    inside
                } else {
                    outside
                };
                let by_lune = (2.0 * lune).min(area.width()) * certified_hi(range);
                let middle = pt(mid(range));
                let half = (range - middle).abs_enclosure();
                let spread = certified_hi(half * wound.abs_enclosure());
                let wound = wound * middle;
                (
                    part,
                    ((part.width() - by_lune).max(0.0), along_u, by_lune),
                    widen(wound, spread),
                    2.0 * spread,
                )
            }
        };
        let (width, share, by_lune) = by;
        self.middles += mid(g)
            * match covered {
                Covered::None => 0.0,
                Covered::Whole { .. } => mid(whole),
                Covered::Part { area, .. } => mid(area),
            };
        self.cells = Some(self.cells.map_or(part, |sum| sum + part));
        self.by_cells[0] += width * share;
        self.by_cells[1] += width * (1.0 - share);
        self.by_cells[2] += by_lune;
        self.wound = Some(self.wound.map_or(wound, |sum| sum + wound));
        self.by_wound[0] += wide * share;
        self.by_wound[1] += wide * (1.0 - share);
    }

    /// The block's enclosure, and the parts of its width that the cells' `u`
    /// extent, their `v` extent and the polygon's pieces make: the cells' own
    /// summed, or the polygon's integral with what it and the boundary differ
    /// by paid once over the block, `off` in all and `lune` of it the lunes',
    /// whichever is narrower. The first bounds a face thinner than a lune, and
    /// the second does not count a lune again in each cell it can reach.
    ///
    /// **`off` times the greatest density pays for all that the polygon and the
    /// face differ by.** Over one cell let the density be within `h` of `m`, the
    /// face cover `F`, and the polygon wind `W` in all, where the two differ by
    /// `d`, so that `| |W| − F | ≤ d`. The face's integral is within `h·F` of
    /// `m·F`, and so within `h·|W| + (h + m)·d` of `m·|W|`. The first term is what
    /// [`Self::add`] pays, `h + m` is at most the greatest density, and the `d`
    /// of a block's cells come to at most `off`.
    fn read(self, off: Option<(f64, f64)>, bounds: &Bounds) -> (Interval, [f64; 3]) {
        let cells = self.cells.unwrap_or_else(Interval::zero);
        let Some((off, lune)) = off else {
            return (cells, self.by_cells);
        };
        let most = certified_hi(bounds.hull);
        let wound = widen(
            self.wound.unwrap_or_else(Interval::zero),
            // `h` and `m` are each rounded, by less than this between them.
            certified_hi(pt(off) * pt(most) * pt(1.0 + 4.0 * f64::EPSILON)),
        )
        .abs_enclosure();
        if cells.width() <= wound.width() {
            return (cells, self.by_cells);
        }
        let [by_u, by_v] = self.by_wound;
        (
            Interval::meet(cells, wound),
            [by_u, by_v, 2.0 * lune * most],
        )
    }
}

/// **The share of `area`'s width that stands over `guess`**, in `[0, 1]`: what
/// a finer read takes off the top of it, if the guess is right, and the rest off
/// the bottom. Where a density is steep over a cell its lower bound stops at the
/// block's least value and its upper one stands far over the middle's, so nearly
/// all of the width is over it. One half where there is nothing to go by.
fn share_above(area: Interval, guess: f64) -> f64 {
    let above = (certified_hi(area) - guess) / area.width();
    if above.is_finite() {
        above.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// `[lo, hi]`'s ends and the points that cut it into `pieces` equal parts.
fn cuts(lo: f64, hi: f64, pieces: usize) -> Vec<f64> {
    let mut cuts = vec![lo];
    cuts.extend(algebra::split_points(lo, hi, pieces));
    cuts.push(hi);
    cuts.dedup();
    cuts
}

fn pairs(cuts: &[f64]) -> Vec<(f64, f64)> {
    cuts.windows(2).map(|w| (w[0], w[1])).collect()
}

impl FaceArea {
    /// An area known by another rule, that no step narrows.
    pub(super) fn known(area: Interval) -> Self {
        Self {
            blocks: vec![Block {
                u: (0.0, 1.0),
                v: (0.0, 1.0),
                grid: (1, 1),
                area,
                by: [0.0; 3],
                above: 0.5,
                pieces: 0,
                work: 0,
                by_rule: false,
            }],
            rest: 0.0,
            moved: false,
            spent: 0,
        }
    }

    /// The face's area (m²).
    #[must_use]
    pub fn enclosure(&self) -> Interval {
        widen(
            (self.blocks.iter()).fold(Interval::zero(), |sum, block| sum + block.area),
            self.rest,
        )
    }

    /// **Every block a finer read narrows**: its index, how far the block's
    /// next step moves either end of the area, about, and its work.
    pub fn open(&self) -> impl Iterator<Item = (usize, EndsMove, usize)> + '_ {
        (self.blocks.iter().enumerate()).filter_map(|(k, block)| {
            let step = block.finer()?;
            Some((k, EndsMove::shared(step.gain, block.above), step.work))
        })
    }

    /// How far finer reads may lift the least area, about: a guess that ranks
    /// work, and no bound.
    #[must_use]
    pub fn may_rise(&self) -> f64 {
        (self.blocks.iter())
            .map(|block| block.area.width() * (1.0 - block.above))
            .sum()
    }

    /// The work of the reading that made this one.
    #[must_use]
    pub const fn spent(&self) -> usize {
        self.spent
    }

    /// The blocks it is read in.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub const fn blocks(&self) -> usize {
        self.blocks.len()
    }

    /// Whether the face's stored numbers still are the ones it was read off.
    #[must_use]
    pub const fn is_current(&self) -> bool {
        !self.moved
    }

    /// The same area, of a face whose stored numbers changed under it.
    #[must_use]
    pub fn moved(self) -> Self {
        Self {
            moved: true,
            ..self
        }
    }

    /// The blocks a whole-face call reads finer in one step, as a walk's batch
    /// takes them within `left` ([`super::run::batch_end`]).
    pub(super) fn batch(&self, left: usize) -> Vec<usize> {
        let mut open: Vec<(f64, usize, usize)> = (self.open())
            .map(|(k, moves, work)| (super::run::yield_rank(moves.width(), work), work, k))
            .collect();
        open.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        let ranked: Vec<(f64, usize)> = open.iter().map(|&(y, work, _)| (y, work)).collect();
        let (end, _) = super::run::batch_end(&ranked, left);
        open.truncate(end);
        open.into_iter().map(|(.., k)| k).collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    /// `polygon`'s shoelace.
    fn shoelace(polygon: &[(f64, f64)]) -> f64 {
        let next = polygon.iter().cycle().skip(1);
        (polygon.iter().zip(next))
            .map(|(a, b)| 0.5 * (a.0 * b.1 - b.0 * a.1))
            .sum()
    }

    /// `polygon` clipped to the box `u × v` a side at a time.
    fn clipped(polygon: &[(f64, f64)], u: (f64, f64), v: (f64, f64)) -> Vec<(f64, f64)> {
        // Each side as `sign·coordinate ≤ bound`.
        let sides = [
            (0, -1.0, -u.0),
            (0, 1.0, u.1),
            (1, -1.0, -v.0),
            (1, 1.0, v.1),
        ];
        sides
            .into_iter()
            .fold(polygon.to_vec(), |polygon, (axis, sign, bound)| {
                let past = |p: (f64, f64)| sign * [p.0, p.1][axis] - bound;
                let next = polygon.iter().cycle().skip(1);
                (polygon.iter().zip(next))
                    .flat_map(|(&a, &b)| {
                        let (pa, pb) = (past(a), past(b));
                        let t = pa / (pa - pb);
                        let cross = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                        let keep = (pa <= 0.0).then_some(a);
                        keep.into_iter()
                            .chain((pa * pb < 0.0).then_some(cross))
                            .collect::<Vec<_>>()
                    })
                    .collect()
            })
    }

    /// The region inside `polygon`, whose sides are its whole boundary.
    fn exact(polygon: &[(f64, f64)]) -> Region {
        let next = polygon.iter().copied().cycle().skip(1);
        let chords: Vec<Chord> = polygon.iter().copied().zip(next).collect();
        let pieces = (chords.iter())
            .map(|(a, b)| RegionPiece {
                u: (a.0.min(b.0), a.0.max(b.0)),
                v: (a.1.min(b.1), a.1.max(b.1)),
                lune: 0.0,
                fixed: 0.0,
            })
            .collect();
        Region { chords, pieces }
    }

    /// What of `region` lies in `u × v`, as an area.
    fn covered(region: &Region, u: (f64, f64), v: (f64, f64)) -> Interval {
        let part = RegionPart::of(&region.chords, region.pieces.iter(), u, v);
        match part.covered(u, v) {
            Covered::None => Interval::zero(),
            Covered::Whole { .. } => (pt(u.1) - pt(u.0)) * (pt(v.1) - pt(v.0)),
            Covered::Part { area, .. } => area,
        }
    }

    /// **A cell holds the part of the region in it, to its rounding.** Random
    /// star polygons walked either way against the polygon clipped to the
    /// cell a side at a time, over cells that miss it, cross it, lie in it and
    /// have a side along one of its own.
    #[test]
    fn a_cell_holds_the_regions_part_in_it() {
        let mut rng = test_utils::fuzz::start("area_block_cells");
        let (mut whole, mut none, mut cut) = (0, 0, 0);
        for case in 0..test_utils::fuzz::scaled(60) {
            let corners = 3 + rng.below(9);
            let mut polygon: Vec<(f64, f64)> = (0..corners)
                .map(|k| {
                    #[allow(clippy::cast_precision_loss)]
                    let at = core::f64::consts::TAU * k as f64 / corners as f64;
                    let r = rng.range(0.1, 0.45);
                    (0.5 + r * at.cos(), 0.5 + r * at.sin())
                })
                .collect();
            if rng.below(2) == 0 {
                polygon.reverse();
            }
            let region = exact(&polygon);
            for _ in 0..40 {
                let mut side = |held: f64| {
                    let lo = if rng.below(4) == 0 {
                        held
                    } else {
                        rng.range(0.0, 0.9)
                    };
                    (lo, lo + rng.log_uniform(1e-3, 0.5))
                };
                let (u, v) = (side(polygon[0].0), side(polygon[1].1));
                let truth = shoelace(&clipped(&polygon, u, v)).abs();
                let read = covered(&region, u, v);
                let most = (u.1 - u.0) * (v.1 - v.0);
                match (truth == 0.0, truth > (1.0 - 1e-9) * most) {
                    (true, _) => none += 1,
                    (_, true) => whole += 1,
                    _ => cut += 1,
                }
                let label = format!(
                    "case {case}, {u:?} × {v:?}: {truth} in {read:?}, {}",
                    test_utils::fuzz::replay()
                );
                assert!(
                    read.lo() - 1e-14 <= truth && truth <= read.hi() + 1e-14,
                    "{label}"
                );
                assert!(read.width() <= 1e-13, "{label}");
            }
        }
        assert!(
            whole > 20 && none > 20 && cut > 200,
            "{whole}, {none}, {cut}"
        );
    }

    /// **A chord that hardly crosses its columns keeps its rows.** The
    /// triangle with a side from `(1.1e-28, 0.35)` down to the corner, whose
    /// height rounds past its ends where it is extrapolated.
    #[test]
    fn a_near_vertical_chords_part_is_read_between_its_ends() {
        let top = (1.104_405_267_309_416_5e-28, 0.35);
        let region = exact(&[top, (0.0, 0.0), (1.0, 0.0)]);
        let read = covered(&region, (0.0, 1.0), (0.0, 1.0));
        assert!(read.lo() <= 0.175 && read.hi() >= 0.175, "{read:?}");
        assert!(read.width() <= 1e-14, "{read:?}");
    }

    /// **A piece's lune widens every cell it can reach, and no other.** A
    /// square whose right side may bulge by `lune`: the cells beside that
    /// side hold the square's part widened by it both ways, never past the
    /// cell's own area nor below nothing, and those away from it are exact.
    #[test]
    fn a_lune_widens_the_cells_it_reaches() {
        let lune = 1e-3;
        let mut region = exact(&[(0.2, 0.2), (0.7, 0.2), (0.7, 0.8), (0.2, 0.8)]);
        region.pieces[1].u = (0.69, 0.71);
        region.pieces[1].lune = lune;
        for (u, area, wide) in [
            ((0.3, 0.6), 0.03, 0.0),
            ((0.6, 0.8), 0.01, 2.0 * lune),
            ((0.6, 0.695), 0.0095, lune),
            ((0.705, 0.8), 0.0, lune),
            ((0.8, 0.9), 0.0, 0.0),
        ] {
            let read = covered(&region, u, (0.4, 0.5));
            assert!(
                read.lo() <= area + 1e-15 && area - 1e-15 <= read.hi(),
                "{u:?}: {area} in {read:?}"
            );
            assert!((read.width() - wide).abs() <= 1e-14, "{u:?}: {read:?}");
        }
    }

    /// **A whole cell takes the density's mean, and a cut one its range.** Under
    /// `g = 1 + 8u²` over `[0.4, 0.6]²`, whose slope there is at most 9.6: the
    /// whole cell holds the integral and is `2·9.6·h²/4` wide, and the half
    /// above the diagonal holds its own, twice as loosely a unit area, by
    /// either sum and whichever way the polygon turns.
    ///
    /// Red against dropping the pad, and against charging a cut cell the
    /// mean's.
    #[test]
    fn a_cells_part_holds_a_density_that_bends() {
        let side = (0.4, 0.6);
        let bounds = Bounds {
            hull: Interval::from_bounds(0.0, 9.0),
            slope: (9.6, 0.0),
        };
        let g = pt(1.0 + 8.0 * 0.25);
        let read = |covered: Covered| {
            let mut sum = Sum::default();
            sum.add(side, side, covered, g, &bounds);
            sum
        };
        let cube = |u: f64| u + 8.0 * u.powi(3) / 3.0;
        let whole = read(Covered::Whole { wound: pt(0.04) })
            .read(None, &bounds)
            .0;
        let truth = 0.2 * (cube(0.6) - cube(0.4));
        assert!(whole.lo() <= truth && truth <= whole.hi(), "{whole:?}");
        assert!((whole.width() - 0.04 * 0.96).abs() <= 1e-12, "{whole:?}");
        // `v ≥ u`: `∫(1 + 8u²)(0.6 − u) du`.
        let high = |u: f64| 0.6 * u - u.powi(2) / 2.0 + 1.6 * u.powi(3) - 2.0 * u.powi(4);
        let truth = high(0.6) - high(0.4);
        for way in [1.0, -1.0] {
            let sum = read(Covered::Part {
                area: pt(0.02),
                wound: pt(way * 0.02),
                lune: 0.0,
            });
            let (cells, wound) = (sum.cells.unwrap(), sum.wound.unwrap() * pt(way));
            for half in [cells, wound] {
                assert!(half.lo() <= truth && truth <= half.hi(), "{half:?}");
                assert!((half.width() - 0.02 * 1.92).abs() <= 1e-12, "{half:?}");
            }
        }
    }

    /// The unit square, its density one everywhere.
    fn flat() -> (KnotVector, Vec<super::super::net::RVec3>) {
        let square = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
        (
            KnotVector::bezier(1, (0.0, 1.0)).unwrap(),
            square.map(|(x, y)| [pt(x), pt(y), pt(0.0)]).to_vec(),
        )
    }

    /// The disc of radius 0.4 about the square's middle on a polygon of `4·m`
    /// chords, each piece's box and lune the arc's.
    fn disc(m: usize) -> Region {
        #[allow(clippy::cast_precision_loss)]
        let step = core::f64::consts::TAU / (4 * m) as f64;
        let at = |k: usize| {
            #[allow(clippy::cast_precision_loss)]
            let t = step * (k % (4 * m)) as f64;
            (0.5 + 0.4 * t.cos(), 0.5 + 0.4 * t.sin())
        };
        let sag = 0.4 * (1.0 - (step / 2.0).cos()) + 1e-15;
        let chords: Vec<Chord> = (0..4 * m).map(|k| (at(k), at(k + 1))).collect();
        let pieces = (chords.iter())
            .map(|(a, b)| RegionPiece {
                u: (a.0.min(b.0) - sag, a.0.max(b.0) + sag),
                v: (a.1.min(b.1) - sag, a.1.max(b.1) + sag),
                lune: 0.08 * (step - step.sin()) + 1e-16,
                fixed: 1e-16,
            })
            .collect();
        Region { chords, pieces }
    }

    /// **A finer polygon that refuses is no refusal of the area**: a disc whose
    /// image can be cut into four pieces and no finer. The blocks along its
    /// boundary stand at the polygon they were read against, take no further
    /// step to a finer one, and the area holds the disc's throughout. Where
    /// every polygon can be had, the same walk reads it far narrower.
    #[test]
    fn a_finer_polygon_that_refuses_leaves_the_area_read() {
        let (knots, square) = flat();
        let net = PatchNet::new(&knots, &knots, &square, &[1.0; 4]).unwrap();
        let grids = DensityGrids::of(&net);
        let truth = core::f64::consts::PI * 0.16;
        let walked = |most: usize| {
            let refusing = |m: usize| {
                if m > most {
                    Err(PropsError::QuadratureUnsupported { what: "planted" })
                } else {
                    Ok(disc(m))
                }
            };
            let rect = PatchRect::new((0.0, 1.0, 0.0, 1.0)).unwrap();
            let source = AreaSource {
                density: grids.density(&net, rect),
                served: None,
                region: Some(&refusing),
                pieces: 1,
                rest: 0.0,
            };
            let mut area = source.read().unwrap();
            for step in 0..6 {
                let read = area.enclosure();
                assert!(
                    read.lo() <= truth + 1e-13 && truth - 1e-13 <= read.hi(),
                    "polygons to {most}, step {step}: {read:?}"
                );
                let picks: Vec<usize> = area.open().map(|(k, ..)| k).collect();
                area = source.refine(&area, &picks).unwrap();
            }
            area
        };
        let (held, free) = (walked(1), walked(usize::MAX));
        assert!(held.blocks.iter().all(|b| b.pieces == 1 && b.by[2] == 0.0));
        assert!(
            free.enclosure().width() < 1e-2 * held.enclosure().width(),
            "{:?} beside {:?}",
            free.enclosure(),
            held.enclosure()
        );
    }

    /// The part of `polygon` where `keep` is not negative.
    fn part(polygon: &[(f64, f64)], keep: impl Fn((f64, f64)) -> f64) -> Vec<(f64, f64)> {
        let next = polygon.iter().cycle().skip(1);
        (polygon.iter().zip(next))
            .flat_map(|(&a, &b)| {
                let (fa, fb) = (keep(a), keep(b));
                let t = fa / (fa - fb);
                let cross = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                ((fa >= 0.0).then_some(a).into_iter()).chain((fa * fb < 0.0).then_some(cross))
            })
            .collect()
    }

    /// `∫ g` over `polygon`, `g` linear.
    fn integral(polygon: &[(f64, f64)], g: impl Fn((f64, f64)) -> f64) -> f64 {
        let Some(&o) = polygon.first() else {
            return 0.0;
        };
        (polygon.windows(2))
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let twice = (a.0 - o.0) * (b.1 - o.1) - (b.0 - o.0) * (a.1 - o.1);
                0.5 * twice * (g(o) + g(a) + g(b)) / 3.0
            })
            .sum()
    }

    /// **Either sum holds the density over the face, wherever its boundary
    /// stands off the polygon.** Drawn stars whose sides bow by up to a
    /// twentieth, and strips thinner than their own lunes, whose polygons the
    /// face may miss altogether; under the magnitude of a drawn linear density,
    /// whose integral over the bowed sides is exact.
    ///
    /// Red where the polygon's sum does not pay `off` at the greatest density,
    /// and where a cut cell is charged the density's mean.
    #[test]
    fn a_blocks_sums_hold_a_face_that_bows_off_its_polygon() {
        let mut rng = test_utils::fuzz::start("area_block_sums");
        let (mut cut, mut by_polygon) = (0, 0);
        for case in 0..test_utils::fuzz::scaled(1500) {
            let thin = case % 3 == 0;
            let coarse: Vec<(f64, f64)> = if thin {
                let w = rng.log_uniform(1e-4, 1e-2);
                vec![(0.1, 0.5), (0.9, 0.5), (0.9, 0.5 + w), (0.1, 0.5 + w)]
            } else {
                let corners = 3 + rng.below(5);
                (0..corners)
                    .map(|k| {
                        #[allow(clippy::cast_precision_loss)]
                        let t = core::f64::consts::TAU * (k as f64 + 0.3) / corners as f64;
                        let r = rng.range(0.1, 0.45);
                        (0.5 + r * t.cos(), 0.5 + r * t.sin())
                    })
                    .collect()
            };
            let bow = rng.log_uniform(1e-4, 0.05);
            let (mut face, mut region) = (Vec::new(), exact(&coarse));
            for (k, piece) in region.pieces.iter_mut().enumerate() {
                let (a, b) = (coarse[k], coarse[(k + 1) % coarse.len()]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let long = dx.hypot(dy);
                // A strip's long sides bow alike, so that it stays a face.
                let sag = if thin {
                    [1.0, 0.0, -1.0, 0.0][k] * bow
                } else {
                    rng.range(-1.0, 1.0) * bow * long
                };
                let mut side: Vec<(f64, f64)> = (0..6)
                    .map(|i| {
                        let t = f64::from(i) / 6.0;
                        let h = sag * 4.0 * t * (1.0 - t) / long;
                        (a.0 + t * dx - dy * h, a.1 + t * dy + dx * h)
                    })
                    .collect();
                face.extend(side.iter().copied());
                side.push(b);
                piece.lune = shoelace(&side).abs() * (1.0 + 1e-12);
                for p in side {
                    piece.u = (piece.u.0.min(p.0), piece.u.1.max(p.0));
                    piece.v = (piece.v.0.min(p.1), piece.v.1.max(p.1));
                }
            }
            if rng.below(2) == 0 {
                region.chords.iter_mut().for_each(|c| *c = (c.1, c.0));
            }
            let (du, dv) = (rng.range(-3.0, 3.0), rng.range(-3.0, 3.0));
            let zero = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
            let g = |p: (f64, f64)| du * (p.0 - zero.0) + dv * (p.1 - zero.1);
            let mut side = || {
                let lo = rng.range(0.0, 0.8);
                (lo, lo + rng.log_uniform(0.02, 0.9))
            };
            let (u, v) = (side(), side());
            let grid = 1 << rng.below(4);
            let at_corners = [(u.0, v.0), (u.1, v.0), (u.0, v.1), (u.1, v.1)].map(g);
            let (lo, hi) = (at_corners.iter())
                .fold((f64::MAX, f64::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)));
            let least = if lo <= 0.0 && hi >= 0.0 {
                0.0
            } else {
                lo.abs().min(hi.abs())
            };
            let bounds = Bounds {
                hull: Interval::from_bounds(
                    (least - 1e-15).max(0.0),
                    lo.abs().max(hi.abs()) + 1e-15,
                ),
                slope: (du.abs(), dv.abs()),
            };
            let on = RegionPart::of(&region.chords, region.pieces.iter(), u, v);
            if !matches!(on.covered(u, v), Covered::Part { .. }) {
                continue;
            }
            cut += 1;
            let mut sum = Sum::default();
            for cell_u in pairs(&cuts(u.0, u.1, grid)) {
                for cell_v in pairs(&cuts(v.0, v.1, grid)) {
                    let covered =
                        RegionPart::of(&on.chords, on.pieces.iter().copied(), cell_u, cell_v)
                            .covered(cell_u, cell_v);
                    let middle = (
                        cell_locator(cell_u.0, cell_u.1),
                        cell_locator(cell_v.0, cell_v.1),
                    );
                    if !matches!(covered, Covered::None) {
                        sum.add(cell_u, cell_v, covered, pt(g(middle).abs()), &bounds);
                    }
                }
            }
            let here = clipped(&face, u, v);
            let truth =
                integral(&part(&here, g), g).abs() + integral(&part(&here, |p| -g(p)), g).abs();
            let label = format!("case {case}, {}", test_utils::fuzz::replay());
            let (off, lune) = on.off();
            let cells = sum.cells.unwrap_or_else(Interval::zero);
            // The polygon's sum alone: no cell's to be narrower.
            let polygon = Sum {
                cells: Some(Interval::from_bounds(0.0, f64::MAX)),
                wound: sum.wound,
                ..Sum::default()
            }
            .read(Some((off, lune)), &bounds)
            .0;
            by_polygon += u32::from(polygon.width() < cells.width());
            for read in [cells, polygon] {
                assert!(
                    read.lo() - 1e-13 <= truth && truth <= read.hi() + 1e-13,
                    "{label}: {truth} in {read:?}"
                );
            }
        }
        assert!(cut > 200 && by_polygon > 20, "{cut}, {by_polygon}");
    }

    /// **A steep block's width stands over its middles**, and a resolution that
    /// waits on the least area is told so.
    #[test]
    fn a_steps_width_is_shared_between_the_ends_as_the_middles_say() {
        let read = Interval::from_bounds(1.0, 101.0);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
        assert!(near(share_above(read, 1.0), 1.0));
        assert!(near(share_above(read, 51.0), 0.5));
        assert_eq!(share_above(read, 500.0), 0.0, "held to the enclosure");
        let endless = Interval::from_bounds(1.0, f64::INFINITY);
        assert_eq!(share_above(endless, 2.0), 0.5, "nothing to go by");
        let moves = EndsMove::shared(8.0, 0.75);
        assert_eq!((moves.least, moves.most), (2.0, 6.0));
        let endless = EndsMove::shared(f64::INFINITY, 1.0);
        assert_eq!(
            (endless.least, endless.most),
            (f64::INFINITY, f64::INFINITY)
        );
    }

    /// **What a cell and a block cost beside their weights**, on the machine
    /// that runs it: what [`w_area_cell`] and [`w_area_hull`] were fitted to.
    ///
    /// ```text
    /// cargo test --release -p geom-brep the_area_weights_beside_the_clock -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "a probe: it times the reads and asserts nothing"]
    fn the_area_weights_beside_the_clock() {
        const READS: u32 = 400;
        for (rational, p, q) in [
            (false, 1, 1),
            (false, 3, 1),
            (false, 2, 2),
            (false, 3, 3),
            (false, 4, 4),
            (true, 1, 1),
            (true, 3, 1),
            (true, 8, 1),
            (true, 11, 1),
            (true, 2, 2),
            (true, 4, 4),
        ] {
            let [ku, kv] = [p, q].map(|p| KnotVector::bezier(p, (0.0, 1.0)).unwrap());
            let (mut control, mut weights) = (Vec::new(), Vec::new());
            for i in 0..=p {
                for j in 0..=q {
                    #[allow(clippy::cast_precision_loss)]
                    let (x, y) = (i as f64 / p as f64, j as f64 / q as f64);
                    control.push([pt(x), pt(y), pt((2.0 * x + y).sin())]);
                    weights.push(if rational && (i + j) % 2 == 1 {
                        1.5
                    } else {
                        1.0
                    });
                }
            }
            let net = PatchNet::new(&ku, &kv, &control, &weights).unwrap();
            let rect = PatchRect::new((0.0, 1.0, 0.0, 1.0)).unwrap();
            let grids = DensityGrids::of(&net);
            let density = grids.density(&net, rect);
            let micros = |read: &mut dyn FnMut(f64)| {
                let start = std::time::Instant::now();
                (0..READS).for_each(|k| read(f64::from(k) / f64::from(READS)));
                start.elapsed().as_secs_f64() * 1e6 / f64::from(READS)
            };
            // A block's cells, eight columns of eight.
            let cells = micros(&mut |u| {
                for i in 0..8 {
                    let column = density.column(0.99 * u + f64::from(i) * 1e-3);
                    for j in 0..8 {
                        core::hint::black_box(column(f64::from(j) / 8.0));
                    }
                }
            }) / 64.0;
            let hull = micros(&mut |u| {
                let side = (0.9 * u, 0.9 * u + 0.1);
                let mut kept = SpanBounds::default();
                let read = density.bounds(side, &[(0.25, 0.5)], false, &mut kept);
                core::hint::black_box(read.unwrap());
            });
            let (w_cell, w_hull) = density.weights();
            #[allow(clippy::cast_precision_loss)]
            let of = |us: f64, w: usize| us / w as f64;
            println!(
                "({p}, {q}) {}: a cell {cells:.2} µs at weight {w_cell} ({:.2} µs a unit), a block's \
                 bounds {hull:.0} µs at weight {w_hull} ({:.2})",
                if rational { "rational" } else { "polynomial" },
                of(cells, w_cell),
                of(hull, w_hull),
            );
        }
    }
}
