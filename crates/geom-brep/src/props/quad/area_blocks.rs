//! **A spline face's area, block by block** ([`FaceArea`]): the one rule
//! every spline lane reads an area by, and the state that a walk refines
//! it in. The chart is cut into blocks, each inside one knot-span cell,
//! and each block's enclosure of `∫∫ |S_u×S_v|` over its part of the face
//! is a fact of its own: a block can be cut finer, or read against a finer
//! polygon of the trim, whatever the others stand at.

use std::rc::Rc;

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, cross};
use geom_core::spline::{ParamRange, algebra};

use super::cells::{
    HULL_BLOCKS_PER_SPAN, MeasureCells, SpanCell, cell_locator, cell_mean_reach, cell_reach, range_cell,
};
use super::net::{
    Collapse, PatchGrid, PatchNet, PatchRect, RVec3, grid_column, grid_vec, norm, norm_hi,
    normal_partials, range_spans, widen,
};
use super::run::FLOOR_SHARE;
use crate::props::PropsError;
use crate::props::bracket::{AbsEnclosure as _, lo_or_refuse, pt};

/// Cells per knot span, per axis, of an area's first reading, in
/// [`HULL_BLOCKS_PER_SPAN`] blocks.
// work-bound: unspendable — every cell is read, and how wide the area is turns on how many
pub(super) const AREA_CELLS_PER_SPAN: usize = 32;

/// Weight of one area cell in a chart of bidegree `(p, q)`, in the
/// question's unit ([`super::run::KERNEL_QUESTION_WORK`]): one point read of
/// `|S_u×S_v|`.
// work-bound: unspendable — no loop: what a cell is charged
const fn w_area_cell(rational: bool, p: usize, q: usize) -> usize {
    let line = if rational { 2 } else { 1 };
    1 + line * (p + q + 2) / 4
}

/// Weight of one block's bounds: `|S_u×S_v|`'s range and its slopes', off
/// the quotient statement restricted to the block ([`MeasureCells`]).
// work-bound: unspendable — no loop: what a block is charged
const fn w_area_hull(p: usize, q: usize) -> usize {
    4 * (4 * p + 1) * (4 * q + 1)
}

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
    given: Option<&'a MeasureCells>,
    /// The statement of each knot-span cell a block was bounded in.
    formed: core::cell::RefCell<std::collections::BTreeMap<(usize, usize), Formed>>,
}

/// One knot-span cell's quotient statement, or why it has none.
type Formed = Result<Rc<MeasureCells>, PropsError>;

/// The derivative grids a density's point reads are taken off.
#[derive(Clone, Copy)]
enum Grids<'a> {
    /// `S_u`, `S_v`, `S_uu`, `S_uv`, `S_vv`.
    Polynomial([Option<&'a PatchGrid>; 5]),
    /// `A`, `A_u`, `A_v`, `w`, `w_u`, `w_v` of `S = A/w`.
    Rational([Option<&'a PatchGrid>; 6]),
}

/// `g` along one column of the chart.
type ColumnRead<'a> = Box<dyn Fn(f64) -> Interval + 'a>;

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
    pub(super) fn measured_by(self, measure: &'a MeasureCells) -> Self {
        Self {
            given: Some(measure),
            ..self
        }
    }

    /// `g` along the column at `u`, the `u` collapse taken once.
    fn column(&self, u: f64) -> ColumnRead<'a> {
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
                Grids::Polynomial(grids) => {
                    self.statement(&row[0], &cells[0]).map_err(|_| grids)
                }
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

    /// The work of one cell, and of one block's bounds.
    fn weights(&self) -> (usize, usize) {
        let (p, q) = (self.net.knots_u().degree(), self.net.knots_v().degree());
        let rational = matches!(self.grids, Grids::Rational(_));
        (w_area_cell(rational, p, q), w_area_hull(p, q))
    }
}

/// A quotient statement a density reads.
enum Statement<'a> {
    Given(&'a MeasureCells),
    Formed(Rc<MeasureCells>),
}

impl Statement<'_> {
    fn get(&self) -> &MeasureCells {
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
enum Covered {
    None,
    /// The whole cell: no point of the boundary lies in it.
    Whole,
    /// A chart area, and how much of its width a finer polygon narrows.
    Part(Interval, f64),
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
            pieces: pieces
                .filter(|p| meet(p.u, u) && meet(p.v, v))
                .collect(),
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
                Covered::Whole
            } else {
                Covered::None
            };
        }
        let (lune, fixed) = (self.pieces.iter()).fold((0.0, 0.0), |(l, f), p| {
            (l + p.lune, f + p.fixed)
        });
        let most = certified_hi(whole);
        let area = widen(wound, certified_hi(pt(lune) + pt(fixed)))
            .abs_enclosure()
            .clamped_to(0.0, most);
        if certified_hi(area) == 0.0 {
            return Covered::None;
        }
        Covered::Part(area, (2.0 * lune).min(area.width()))
    }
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
    let clamped = |x: Interval| (x - pt(v0)).clamped_to(0.0, top);
    let ends = Interval::hull(clamped(a), clamped(b));
    let run = b - a;
    if lo_or_refuse(run.abs_enclosure()) <= 0.0 {
        return ends;
    }
    let integral = |x: Interval| {
        let inside = clamped(x);
        let past = (x - pt(v1)).clamped_to(0.0, f64::INFINITY);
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
    /// The pieces an image that its polygon was read at.
    pieces: usize,
    /// The work of reading it.
    work: usize,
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
    /// ([`FLOOR_SHARE`]).
    fn finer(&self) -> Option<(Finer, f64, usize)> {
        let [by_u, by_v, by_polygon] = self.by;
        let cut = self.work.saturating_mul(2);
        let steps = [
            (Finer::U, 0.5 * by_u, cut, self.halves(true).is_some()),
            (Finer::V, 0.5 * by_v, cut, self.halves(false).is_some()),
            // The lunes are second order in the pieces.
            (Finer::Polygon, 0.75 * by_polygon, cut, true),
        ];
        steps
            .into_iter()
            .filter(|&(_, gain, _, can)| can && gain > FLOOR_SHARE * self.area.width())
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(step, gain, work, _)| (step, gain, work))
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

/// Where a [`FaceArea`] is read from.
pub(super) struct AreaSource<'a> {
    pub(super) density: Density<'a>,
    /// The region at a number of pieces an image and the work of building
    /// it; `None` for a face that is its chart rectangle whole.
    #[allow(clippy::type_complexity)]
    pub(super) region: Option<&'a dyn Fn(usize) -> Result<(Region, usize), PropsError>>,
    /// The pieces an image of the first reading's polygon.
    pub(super) pieces: usize,
    /// [`FaceArea`]'s `rest`.
    pub(super) rest: f64,
}

/// The regions a reading has built, by their pieces an image.
type Regions = std::collections::BTreeMap<usize, Option<Rc<Region>>>;

impl AreaSource<'_> {
    /// The region at `pieces`, built once a reading.
    fn region_at(
        &self,
        pieces: usize,
        built: &mut Regions,
        spent: &mut usize,
    ) -> Result<Option<Rc<Region>>, PropsError> {
        let Some(region) = self.region else {
            return Ok(None);
        };
        if let Some(held) = built.get(&pieces) {
            return Ok(held.clone());
        }
        let (region, work) = region(pieces)?;
        *spent = spent.saturating_add(work);
        let region = Some(Rc::new(region));
        built.insert(pieces, region.clone());
        Ok(region)
    }

    /// **The first reading**: every knot span the rectangle meets in
    /// [`AREA_CELLS_PER_SPAN`] cells each way. A trimmed face's chart is
    /// often a fit of many spans, so its spans share twice that many cells
    /// between them, and each has one at least.
    pub(super) fn read(&self) -> Result<FaceArea, PropsError> {
        let (u0, u1, v0, v1) = self.density.rect.corners();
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
            .flat_map(|&u| {
                vs.iter().map(move |&v| Block {
                    u,
                    v,
                    grid: (nu, nv),
                    area: Interval::zero(),
                    by: [0.0; 3],
                    pieces: self.pieces,
                    work: 0,
                })
            })
            .collect();
        let mut spent = 0;
        let mut built = Regions::new();
        self.region_at(self.pieces, &mut built, &mut spent)?;
        let blocks = self.read_blocks(&asked, true, &built, &mut spent)?;
        Ok(FaceArea {
            blocks,
            rest: self.rest,
            moved: false,
            spent,
        })
    }

    /// **`held` with the blocks `picks` read finer**, or the first reading
    /// where the face has moved under it.
    pub(super) fn refine(&self, held: &FaceArea, picks: &[usize]) -> Result<FaceArea, PropsError> {
        if held.moved {
            return self.read();
        }
        let mut spent = 0;
        let mut built = Regions::new();
        // Every block in its place, a refined one as what replaces it.
        let mut out: Vec<Block> = Vec::with_capacity(held.blocks.len() + picks.len());
        let mut asked: Vec<Block> = Vec::new();
        let mut picked = vec![false; held.blocks.len()];
        for &k in picks {
            if let Some(p) = picked.get_mut(k) {
                *p = true;
            }
        }
        for (block, picked) in held.blocks.iter().zip(picked) {
            let step = if picked { block.finer() } else { None };
            match step {
                None => out.push(*block),
                Some((Finer::Polygon, ..)) => {
                    let pieces = block.pieces.saturating_mul(2);
                    match self.region_at(pieces, &mut built, &mut spent) {
                        Ok(_) => asked.push(Block { pieces, ..*block }),
                        // A finer polygon is only a narrower reading: where
                        // the image refuses the cut, the block stands.
                        Err(_) => out.push(Block {
                            by: [block.by[0], block.by[1], 0.0],
                            ..*block
                        }),
                    }
                }
                Some((step, ..)) => {
                    self.region_at(block.pieces, &mut built, &mut spent)?;
                    asked.extend(block.halves(step == Finer::U).into_iter().flatten());
                }
            }
        }
        out.extend(self.read_blocks(&asked, false, &built, &mut spent)?);
        Ok(FaceArea {
            blocks: out,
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
                            Covered::Whole => None,
                            Covered::Part(..) => Some(part),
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
                        let covered = part
                            .as_ref()
                            .map_or(Covered::Whole, |part| {
                                let pieces = part.pieces.iter().copied();
                                RegionPart::of(&part.chords, pieces, cell_u, cell_v)
                                    .covered(cell_u, cell_v)
                            });
                        if matches!(covered, Covered::None) {
                            continue;
                        }
                        let g = column.get_or_init(|| self.density.column(at))(cell_locator(
                            cell_v.0, cell_v.1,
                        ));
                        sum.add(cell_u, cell_v, &covered, g, bounds);
                    }
                }
            }
            for ((block, _), sum) in reads.into_iter().zip(sums) {
                let work = w_hull.saturating_add(sum.cells.saturating_mul(w_cell));
                *spent = spent.saturating_add(work);
                out.push(Block {
                    area: sum.area.unwrap_or_else(Interval::zero),
                    by: sum.by,
                    work,
                    ..block
                });
            }
        }
        Ok(out)
    }
}

/// One block's sum as its cells are read.
#[derive(Default)]
struct Sum {
    area: Option<Interval>,
    by: [f64; 3],
    cells: usize,
}

impl Sum {
    /// Adds the cell `u × v`, of which the face covers `covered`, `g` its
    /// density at the cell's middle and `bounds` over a block that holds it.
    ///
    /// - **A whole cell** takes its area times the mean of the density,
    ///   which is off `g` by at most each slope times the mean distance from
    ///   the middle ([`cell_mean_reach`]).
    /// - **A cell the boundary crosses** takes the area covered times the
    ///   range of the density there, which is off `g` by at most each slope
    ///   times the greatest distance.
    ///
    /// Either is held to the density's range over the block, which needs no
    /// slope and is never negative.
    fn add(
        &mut self,
        u: (f64, f64),
        v: (f64, f64),
        covered: &Covered,
        g: Interval,
        bounds: &Bounds,
    ) {
        let (reach, area, polygon): (fn(f64, f64) -> f64, _, _) = match covered {
            Covered::None => return,
            Covered::Whole => (cell_mean_reach, (pt(u.1) - pt(u.0)) * (pt(v.1) - pt(v.0)), 0.0),
            Covered::Part(area, polygon) => (cell_reach, *area, *polygon),
        };
        let (off_u, off_v) = (
            pt(reach(u.0, u.1)) * pt(bounds.slope.0),
            pt(reach(v.0, v.1)) * pt(bounds.slope.1),
        );
        let off = certified_hi(off_u + off_v);
        let over = widen(g, off).clamped_to(lo_or_refuse(bounds.hull), certified_hi(bounds.hull));
        let part = area * over;
        self.area = Some(self.area.map_or(part, |sum| sum + part));
        self.cells += 1;
        // The width the density leaves, shared between the axes as their
        // slopes make it.
        let width = certified_hi(area) * over.width();
        if off > 0.0 && off.is_finite() {
            self.by[0] += width * (certified_hi(off_u) / off).min(1.0);
            self.by[1] += width * (certified_hi(off_v) / off).min(1.0);
        } else if off > 0.0 {
            // No slope to go by: the longer side.
            self.by[usize::from(v.1 - v.0 > u.1 - u.0)] += width;
        }
        self.by[2] += polygon * certified_hi(over);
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
    /// The face's area (m²).
    #[must_use]
    pub fn enclosure(&self) -> Interval {
        widen(
            (self.blocks.iter()).fold(Interval::zero(), |sum, block| sum + block.area),
            self.rest,
        )
    }

    /// **Every block a finer read narrows**: its index, the width that read
    /// takes off the area, about, and its work.
    pub fn open(&self) -> impl Iterator<Item = (usize, f64, usize)> + '_ {
        (self.blocks.iter().enumerate())
            .filter_map(|(k, block)| block.finer().map(|(_, gain, work)| (k, gain, work)))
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

    /// The blocks a whole-face call reads finer in one step, the width they
    /// take off for their work most first, about doubling what the area has
    /// cost and within `left` ([`super::run::batch_end`]).
    pub(super) fn batch(&self, left: usize) -> Vec<usize> {
        let mut open: Vec<(f64, usize, usize)> = (self.open())
            .map(|(k, gain, work)| (super::run::yield_rank(gain, work), work, k))
            .collect();
        open.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        let ranked: Vec<(f64, usize)> = open.iter().map(|&(y, work, _)| (y, work)).collect();
        let cost = (self.blocks.iter()).fold(0usize, |sum, b| sum.saturating_add(b.work));
        let (end, _) = super::run::batch_end(&ranked, cost, left);
        open.truncate(end);
        open.into_iter().map(|(.., k)| k).collect()
    }
}
