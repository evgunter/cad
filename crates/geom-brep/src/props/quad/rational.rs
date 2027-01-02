//! **The rational patch lane** ([`rational_patch`]): the same
//! rectangle as [`super::patch`], through the quotient statement
//! `S = A/w`. Where the weights stand still along `v` a cell's flux is read
//! along `u` once ([`Strips`]). Elsewhere, and where a strip has no answer,
//! the high-order rule ([`Rule`]) reads it, and it reads every cell's area.
//! What that declines is read by composite rounds ([`Grid`]).

use core::ops::Range;
use geom_core::work::OnceHere;

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, cross, dot, max_bound};
use geom_core::spline::KnotVector;
use geom_core::{Band, Decide};

use super::area::{
    AREA_CELLS_PER_SPAN, AreaCell, PERIMETER_CHORDS_PER_SPAN, area_midpoint_taylor,
    boundary_chord_perimeter_lo, debug_assert_area_gauge,
};
use super::cells::{
    HULL_BLOCKS_PER_SPAN, MeasureCells, RefinedNet, SpanCell, advance_block, blocks_of, cell_count,
    cell_locator, cell_midpoint, knot_aligned_cuts, remainder_cell_u, remainder_cell_v,
    span_cell_cuts, span_cells,
};
use super::ellipse::{Asked, Cell, Rule};
use super::net::{
    Collapse, GridSlice, PatchGrid, PatchNet, PatchRect, RVec3, grid_slice, grid_slice_at, norm,
    range_spans, widen,
};
use super::run::{CellLane, CellRead, CellRounds, CellsRun, face_extent};
use super::series;
use super::strip::{SpanPart, Strip, cell_of};
use super::trimmed::{exact_inner, w_trimmed_rational};
use crate::props::PropsError;
use crate::props::bracket::{lo_or_refuse, pt};

/// Weight of one cell of the rational lane's composite arm: the unit's ten.
// work-bound: unspendable — no loop: what a cell is charged
const W_RATIONAL_COMPOSITE: usize = 10;

/// The derivative ladder of one polynomial (B-spline) net, built once.
///
/// The ladder bottoms out in `None` exactly where the polynomial
/// degree runs out, which [`grid_vec`](super::net::grid_vec) reads as the identically-zero
/// derivative. Two instantiations: the homogeneous position net
/// `A = w·P` (all three channels) and the weight net `w` (channel 0,
/// the other two structural zeros).
struct Ladder {
    a: PatchGrid,
    au: Option<PatchGrid>,
    av: Option<PatchGrid>,
}

impl Ladder {
    fn build(a: PatchGrid) -> Self {
        let au = a.deriv_u();
        let av = a.deriv_v();
        Self { a, au, av }
    }

    /// The surface point `S = A/w` at an exact parameter pair, read
    /// off the homogeneous net and its weight ladder.
    fn point(&self, w: &Self, u: f64, v: f64) -> RVec3 {
        let (uc, vc) = (Collapse::At(u), Collapse::At(v));
        let p = self.a.vec(uc, vc);
        let wq = w.chan(uc, vc);
        [p[0] / wq, p[1] / wq, p[2] / wq]
    }

    /// The scalar (weight-net) channel reads.
    fn chan(&self, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        self.a.channel(0, u, v)
    }
}

/// One ladder's three grids (`A`, `A_u`, `A_v`) collapsed in u at one
/// column ([`PatchGrid::slice_u`] for why), `None` where the ladder has
/// run out of degree.
type LadderSlice<'g> = [Option<GridSlice<'g>>; 3];

/// **One composite column**: the homogeneous ladder's slice and the
/// weight ladder's, the one u collapse every cell of the column reads,
/// flux and area alike.
struct ColumnSlice<'g> {
    a: LadderSlice<'g>,
    w: LadderSlice<'g>,
}

impl Ladder {
    /// The three grids' slices at one u collapse.
    fn slice(&self, u: Collapse<'_>) -> LadderSlice<'_> {
        self.grids().map(|g| grid_slice(g, u))
    }

    /// The base grid's slice alone, its derivatives left unread.
    fn slice_base(&self, u: Collapse<'_>) -> LadderSlice<'_> {
        [grid_slice(Some(&self.a), u), None, None]
    }

    /// The ladder's three grids, `None` where its degree ran out.
    fn grids(&self) -> [Option<&PatchGrid>; 3] {
        [Some(&self.a), self.au.as_ref(), self.av.as_ref()]
    }

    /// This ladder's and the weight ladder's slices at one u collapse:
    /// the area column, which reads the weight's derivatives.
    fn column<'g>(&'g self, w: &'g Self, u: Collapse<'_>) -> ColumnSlice<'g> {
        ColumnSlice {
            a: self.slice(u),
            w: w.slice(u),
        }
    }

    /// The flux column: the weight ladder's base grid alone, the only
    /// one the flux reads.
    fn flux_column<'g>(&'g self, w: &'g Self, u: Collapse<'_>) -> ColumnSlice<'g> {
        ColumnSlice {
            a: self.slice(u),
            w: w.slice_base(u),
        }
    }
}

impl ColumnSlice<'_> {
    /// A ladder's three grids at one v collapse, the identically-zero
    /// derivative where the ladder has run out.
    fn at(ladder: &LadderSlice<'_>, v: Collapse<'_>) -> [RVec3; 3] {
        ladder.each_ref().map(|sl| grid_slice_at(sl.as_ref(), v))
    }

    /// The weight at one v collapse.
    fn weight(&self, v: Collapse<'_>) -> Interval {
        grid_slice_at(self.w[0].as_ref(), v)[0]
    }

    /// The numerator of `S_u×S_v`,
    /// `w·(A_u×A_v) − w_v·(A_u×A) − w_u·(A×A_v)`, which sits over `w³`
    /// ([`rational_patch`] docs), at one v collapse of a column.
    fn cross_num(&self, v: Collapse<'_>) -> RVec3 {
        let [a, au, av] = Self::at(&self.a, v);
        let [w0, wu, wv] = Self::at(&self.w, v).map(|g| g[0]);
        let base = cross(&au, &av);
        let ta = cross(&au, &a);
        let tb = cross(&a, &av);
        [
            w0 * base[0] - wv * ta[0] - wu * tb[0],
            w0 * base[1] - wv * ta[1] - wu * tb[1],
            w0 * base[2] - wv * ta[2] - wu * tb[2],
        ]
    }

    /// `N/w³` at one v collapse of a column — the composite rule's
    /// per-cell integrand.
    fn integrand(&self, v: Collapse<'_>) -> Interval {
        self.numerator(v) / self.weight(v).powi(3)
    }

    /// `A·(A_u×A_v)` at one v collapse of a column — the flux numerator.
    fn numerator(&self, v: Collapse<'_>) -> Interval {
        let [a, au, av] = Self::at(&self.a, v);
        dot(&a, &cross(&au, &av))
    }
}

/// **The cells of a patch whose weights stand still along `v`, each read
/// along `u` once** ([`Strip`]): the flux over a span cell to about its
/// rounding, the same at every round.
struct Strips {
    a: PatchGrid,
    av: Option<PatchGrid>,
    w: PatchGrid,
    breaks: (Vec<f64>, Vec<f64>),
    /// A closed rule that is exact on `N` along `v`.
    nc: Vec<Interval>,
    /// A `v` to read the weights at.
    v: f64,
    /// The work of a cell beside its panels.
    weight: usize,
}

impl Strips {
    /// `None` where the weights move along `v`, or the rule's window does not
    /// hold the net's `v`-degree.
    fn of(net: &PatchNet<'_>, v: f64) -> Option<Self> {
        let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
        if !net.weights_constant_along_v() {
            return None;
        }
        let nc = exact_inner(kv_v.degree())?;
        let a = PatchGrid::base(&net.homogeneous());
        Some(Self {
            av: a.deriv_v(),
            a,
            w: PatchGrid::base(&net.weight_net()),
            breaks: (kv_u.breakpoints().collect(), kv_v.breakpoints().collect()),
            nc,
            v,
            weight: w_trimmed_rational(kv_u.degree(), kv_v.degree()),
        })
    }

    /// The flux over the cell `su × sv`, a part of one span of the net each
    /// way, and the work spent on it, answered or not: `None` where the
    /// series does not settle ([`Strip::integrals`]), and the cell takes the
    /// rounds.
    fn cell(&self, (su, sv): ((f64, f64), (f64, f64))) -> (Option<Interval>, usize) {
        let strip = Strip {
            position: &self.a,
            slope_v: self.av.as_ref(),
            weight: Some((&self.w, self.v)),
        };
        let span = cell_of(&self.breaks.0, su.0);
        let (lo, hi) = cell_of(&self.breaks.1, sv.0);
        let mut panels = 0;
        let read = strip.integrals(
            (span, &[SpanPart { span, part: su }]),
            &self.nc,
            core::iter::once((pt(sv.0), pt(sv.1), cell_locator(lo, hi))),
            &mut panels,
        );
        let flux = read.and_then(|read| read.first().copied());
        (
            flux.filter(|flux| flux.is_certified()),
            self.weight + panels * series::W_PANEL,
        )
    }
}

/// The work of the grid rules at `round` on the knot-span cell `ends`: its
/// cells ([`span_cell_cuts`]) at [`W_RATIONAL_COMPOSITE`] each.
pub(super) fn grid_cost(
    ends: ((f64, f64), (f64, f64)),
    knots: (&[f64], &[f64]),
    round: usize,
) -> usize {
    W_RATIONAL_COMPOSITE * cell_count(&span_cell_cuts(ends, knots, round))
}

/// **Certified RATIONAL patch contributions** (M8-3) — the same two
/// numbers `nurbs_patch_face` certifies, for a patch whose weights
/// are not all 1.
///
/// # The enclosure, derived
///
/// Write the patch as the quotient of its homogeneous nets,
/// `S = A/w` with `A = Σ N_i N_j w_ij P_ij` and `w = Σ N_i N_j w_ij`
/// — **both polynomial**, so both carry the control-hull convexity
/// facts the integral lane already runs on. The quotient rule gives
///
/// ```text
/// S_u×S_v = [w·(A_u×A_v) − w_v·(A_u×A) − w_u·(A×A_v)] / w³
/// ```
///
/// (the `A×A` term vanishes), and dotting with `S = A/w` kills the two
/// triple products that carry `A` twice, leaving the **flux integrand
/// as one polynomial over one polynomial cube**:
///
/// ```text
/// f = S·(S_u×S_v) = A·(A_u×A_v) / w³ = N / w³
/// ```
///
/// `N` is the integral lane's integrand on the homogeneous net. Weights
/// are `f64` structure and strictly positive (checked exactly, C6), so
/// `w`'s control hull excludes zero on every cell and interval
/// arithmetic division is defined; a hull that does not is refused,
/// and the refusal is typed rather than a wide answer.
///
/// # The strips, where the weights stand still along `v`
///
/// Then the denominator leaves the `v` integral, `f = N(u, v)/w(u)³`, and
/// over a span cell `∫ N dv` is a polynomial in `u`, whose quotient over
/// `w³` is integrated by its Taylor series on the span with the remainder
/// enclosed ([`Strip`]). The cell is read to about its rounding, once: it
/// stands at its floor and no round is asked of it.
///
/// Whether the weights stand still along `v` is exact `f64` structure (C6):
/// it is a premise of the strips and not a tolerance. A skin fit of degree
/// 2 or more that solves for its weights returns them equal only to
/// rounding, and its walls take the rules below.
///
/// # Two rules
///
/// Every other cell's flux, and every cell's area, is read by the
/// high-order rule ([`Rule`]) where it serves, and by the grid rules
/// ([`Grid`]) where it declines: a degree past its window, or a cell that it
/// would read for what the grid costs. All enclose the same numbers, and
/// which of them reads a quantity is a function of that cell alone. The
/// high-order rule's area is no wider than the grid's.
///
/// # Errors
///
/// [`PropsError`] — a non-positive weight (a non-finite one never
/// becomes a [`PatchNet`]), a weight hull that does not exclude zero,
/// an escalated funnel decision, a degenerate face, or the driver's own
/// refusal.
///
/// # The lane, set up once
///
/// The setup above is the face's; `drive` then reads the lane it sets up
/// ([`CellLane`]): every cell at one round for a whole-face caller
/// ([`super::run::drive_rounds`]), or each knot-span cell at its own.
pub(super) fn rational_patch<T: Decide, R>(
    net: &PatchNet<'_>,
    rect: PatchRect,
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    drive: impl FnOnce(&CellLane<'_>) -> Result<R, PropsError>,
) -> Result<R, PropsError> {
    let rule = Rule::of(net);
    read_patch::<T, R>(rule, net, rect, perimeter, boundary_defect, band, drive)
}

/// [`rational_patch`] with the high-order rule left out: the strips and the
/// grid rules alone, which its rows hold it against.
#[cfg(test)]
pub(super) fn grid_patch<T: Decide, R>(
    net: &PatchNet<'_>,
    rect: PatchRect,
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    drive: impl FnOnce(&CellLane<'_>) -> Result<R, PropsError>,
) -> Result<R, PropsError> {
    read_patch::<T, R>(None, net, rect, perimeter, boundary_defect, band, drive)
}

/// [`rational_patch`] by `rule`, and by the grid rules alone where there is
/// none.
#[allow(clippy::too_many_lines)] // one engine: the lane's closures over one set-up
fn read_patch<T: Decide, R>(
    rule: Option<Rule>,
    net: &PatchNet<'_>,
    rect: PatchRect,
    perimeter: f64,
    boundary_defect: f64,
    band: Band,
    drive: impl FnOnce(&CellLane<'_>) -> Result<R, PropsError>,
) -> Result<R, PropsError> {
    net.weights_positive()?;
    let (u0, u1, v0, v1) = rect.corners();
    let (knots_u, knots_v) = (net.knots_u().knots(), net.knots_v().knots());
    let spans = (range_spans(knots_u, u0, u1), range_spans(knots_v, v0, v1));
    let nsv = spans.1.len();
    let count = spans.0.len() * nsv;
    let ends = |k: usize| (spans.0[k / nsv], spans.1[k % nsv]);
    // The grid rules' set-up, the net's own: once a call, for every cell
    // that the rule declines, and never where it declines none.
    let grid = OnceHere::new();
    let grid = || -> Result<&Grid<'_>, PropsError> {
        grid.get_or_init(|| Grid::of(net, rect))
            .as_ref()
            .map_err(Clone::clone)
    };
    let reach = match rule {
        Some(_) => position_bound(net, rect),
        None => grid()?.position_bound,
    };
    let rest = certified_rest(boundary_defect, reach)?;
    let strips = Strips::of(net, v0);
    // What the call has read, each once however many rounds it reads: a
    // cell's strip with the work spent on it, and the high-order rule's
    // reading of the flux that no strip answers and of the area.
    let slots = || 0..count;
    let stood: Vec<OnceHere<(Option<Interval>, usize)>> =
        slots().map(|_| OnceHere::new()).collect();
    let fluxes: Vec<OnceHere<Cell>> = slots().map(|_| OnceHere::new()).collect();
    let areas: Vec<OnceHere<Option<Interval>>> = slots().map(|_| OnceHere::new()).collect();
    let strip =
        |k: usize| *stood[k].get_or_init(|| strips.as_ref().map_or((None, 0), |s| s.cell(ends(k))));
    let by_rule = |k: usize, asked: Asked| {
        let (su, sv) = ends(k);
        (rule.as_ref()).map_or_else(Cell::declined, |rule| rule.cell(net, su, sv, asked))
    };
    // A cell's flux by the rule, its area read beside it where `area` asks.
    let cell = |k: usize, area: bool| {
        fluxes[k].get_or_init(|| {
            let flux = strip(k).0.is_none();
            let read = by_rule(k, Asked { flux, area });
            if area {
                areas[k].get_or_init(|| read.area);
            }
            read
        })
    };
    // A declined cell is charged what it was declined after and the grid's
    // cells.
    let work = |k: usize, area: bool, round: usize| -> usize {
        let (flux, tried) = strip(k);
        if flux.is_some() {
            return tried;
        }
        let cell = cell(k, area);
        let own = |reads: usize| rule.as_ref().map_or(0, |rule| rule.work(reads));
        tried.saturating_add(match &cell.flux {
            Some(flux) => own(flux.reads_at(round)),
            None => {
                let on_grid = grid_cost(ends(k), (knots_u, knots_v), round);
                own(cell.flux_reads).saturating_add(on_grid)
            }
        })
    };
    let area_of = || -> Result<Interval, PropsError> {
        if rule.is_none() {
            return grid()?.area(rect, boundary_defect);
        }
        let mut sum = Interval::zero();
        for (k, held) in areas.iter().enumerate() {
            let own = held.get_or_init(|| {
                let (flux, area) = (false, true);
                by_rule(k, Asked { flux, area }).area
            });
            sum = sum
                + match own {
                    Some(own) => *own,
                    None => {
                        let ((a, b), (c, d)) = ends(k);
                        grid()?.area(PatchRect::new((a, b, c, d))?, 0.0)?
                    }
                };
        }
        Ok(widen(sum, boundary_defect))
    };
    let read = |rounds: CellRounds<'_>| -> Result<CellsRun, PropsError> {
        let whole = rounds.read_the_area();
        let declined: Vec<Option<usize>> = slots()
            .map(|k| {
                let on_grid = |_: &usize| strip(k).0.is_none() && cell(k, whole).flux.is_none();
                rounds.of(k).filter(on_grid)
            })
            .collect();
        let on_grid = if declined.iter().any(Option::is_some) {
            grid()?.flux(&declined)?
        } else {
            vec![None; count]
        };
        let mut cells = vec![None; count];
        for (k, slot) in cells.iter_mut().enumerate() {
            let Some(round) = rounds.of(k) else {
                continue;
            };
            let spent = work(k, whole, round);
            // A strip's flux is the same at every round: none is asked.
            if let Some(flux) = strip(k).0 {
                *slot = Some(CellRead {
                    round,
                    flux,
                    removable: 0.0,
                    spent,
                    next_cost: 0,
                });
                continue;
            }
            let read = cell(k, whole);
            let (flux, removable) = match (&rule, &read.flux, on_grid[k]) {
                (Some(rule), Some(held), _) => rule.flux_at(read, held, round),
                (_, _, Some(on_grid)) => on_grid,
                _ => unreachable!("a declined cell is read on the grid"),
            };
            *slot = Some(CellRead {
                round,
                flux,
                removable,
                spent,
                next_cost: work(k, whole, round + 1),
            });
        }
        Ok(CellsRun {
            cells,
            rest,
            area: if whole { Some(area_of()?) } else { None },
            perimeter,
        })
    };
    let gate = |area: Interval| {
        face_extent::<T>(area, perimeter, band)?;
        debug_assert_area_gauge(net, area, perimeter, &|| {
            let (a, w) = (net.homogeneous(), net.weight_net());
            let (a, w) = (
                Ladder::build(PatchGrid::base(&a)),
                Ladder::build(PatchGrid::base(&w)),
            );
            boundary_chord_perimeter_lo(
                rect.corners(),
                PERIMETER_CHORDS_PER_SPAN,
                (knots_u, knots_v),
                |u, v| a.point(&w, u, v),
            )
        });
        Ok(())
    };
    drive(&CellLane {
        read: &read,
        cost: &|round| slots().fold(0, |sum: usize, k| sum.saturating_add(work(k, true, round))),
        gate: &gate,
    })
}

/// How far the patch over `rect` reaches from the origin, bounded: its
/// weights are positive, so it lies in the hull of the control points of
/// the spans that `rect` meets.
fn position_bound(net: &PatchNet<'_>, rect: PatchRect) -> f64 {
    let window = |kv: &KnotVector, (lo, hi): (f64, f64)| {
        let cut = range_spans(kv.knots(), lo, hi);
        let span = |x: Option<&(f64, f64)>| x.and_then(|(a, _)| kv.span_at(*a));
        match (span(cut.first()), span(cut.last())) {
            (Some(a), Some(b)) => *a.window().start()..=*b.window().end(),
            _ => 0..=kv.control_count() - 1,
        }
    };
    let (u0, u1, v0, v1) = rect.corners();
    window(net.knots_u(), (u0, u1))
        .flat_map(|i| window(net.knots_v(), (v0, v1)).map(move |j| (i, j)))
        .map(|(i, j)| certified_hi(norm(net.at(i, j).0)))
        .fold(0.0, max_bound)
}

/// **The flux's boundary pad** for a face whose boundary leaves its
/// rectangle by `defect`, and which reaches `bound` from the origin.
///
/// # Errors
///
/// The face's flux is its cells' and this pad, so one that does not
/// certify (a bound or a defect that is not finite) refuses the face as a
/// cell that does not certify would.
fn certified_rest(defect: f64, bound: f64) -> Result<Interval, PropsError> {
    let rest = widen(Interval::zero(), defect * bound);
    if rest.is_certified() {
        Ok(rest)
    } else {
        Err(UNCERTIFIED)
    }
}

/// An enclosure of the lane's that does not certify.
const UNCERTIFIED: PropsError = PropsError::QuadratureUnsupported {
    what: "a rational patch enclosure refused (a weight hull straddling zero, or a \
           non-finite net) — refusing rather than answering wide",
};

/// A knot span's two ends.
type Span = (f64, f64);

/// The `(f_uu, f_vv)` of a span cell's hull blocks, row-major in `u`, read
/// when the cell first is.
type BlockHulls = OnceHere<Result<Vec<(Interval, Interval)>, PropsError>>;

/// **The grid rules**: every cell read at a fixed grid a knot span, by the
/// composite midpoint rule, set up on a rectangle of a net.
///
/// # The rule and the remainder
///
/// The composite midpoint enclosure over a per-span cut schedule (pieces
/// per knot span double per round from
/// [`SPAN_INIT_PIECES`](super::cells::SPAN_INIT_PIECES)), with the two 1-D
/// Taylor remainders per cell:
///
/// ```text
/// ∫∫_cell f ∈ A_cell·f(m) + hull(f_uu)·h_u³h_v/24 + hull(f_vv)·h_u h_v³/24
/// ```
///
/// The `f_dd` hulls are the quotient statement's
/// ([`geom_core::spline::cell_measure_quotients`]): `f_dd` is one
/// polynomial over `w⁵`, read per hull block as a convex combination of
/// its coefficient ratios on the block ([`MeasureCells`]); the area
/// pad's `∂_d(S_u×S_v)` is one polynomial over `w⁴`, read the same way
/// per area cell.
///
/// **The cells are cut ON the interior knots**
/// ([`knot_aligned_cuts`]), which is what makes that ONE rule the
/// whole rule: the Taylor remainder needs `f` to be twice
/// differentiable across the cell, and at an interior knot it need not
/// even be continuous. A uniform cut has to fall back to the
/// smoothness-free `A_cell·hull(f)` wherever a knot lands inside a
/// cell, and that hull is a control-net fact — span-granular, so it
/// stops shrinking once cells are finer than a span. Each straddling
/// knot line then contributes Θ(1/pieces): it halves per round while
/// the cell count quadruples, so the enclosure has a FLOOR and the
/// fixed schedule cannot reach a target below it. Aligning the cuts
/// removes the case instead of bounding it — a knot on a cell boundary
/// is in no cell's interior — and the enclosure is O(h²) throughout.
/// (The refinement to [`REFINED_PIECES_PER_SPAN`](super::cells::REFINED_PIECES_PER_SPAN) does not do this on its
/// own: inserted knots do not change smoothness, so the ORIGINAL knot
/// vectors are what the cuts are taken from.) Whether a round is enough
/// is the caller's question ([`super::Accept`]), and the face-extent gate
/// `QuadRead::FaceExtent` is asked of the round it accepts. A call the
/// caller does not accept ends at the lane's floor or its budget and
/// says which ([`LaneEnd`](super::run::LaneEnd)); a wide answer is never returned silently.
///
/// # What is read when
///
/// What is the net's own is built here once: the refined nets with their
/// ladders. What is a span cell's own (its quotients, and its blocks'
/// hulls) is read when a read of the cell first asks for it. So reading
/// some of a face's cells costs one set-up and those cells.
struct Grid<'n> {
    net: &'n PatchNet<'n>,
    /// The homogeneous position net `A = w·P` and the weight net, refined.
    a: Ladder,
    w: Ladder,
    /// How far the patch reaches from the origin over the rectangle:
    /// `S = A/w`, so the homogeneous hull over the weight hull bounds it
    /// (1-norm over-bound of the 2-norm, only an upper bound being
    /// consumed).
    position_bound: f64,
    /// The knot spans that the rectangle meets.
    spans: (Vec<Span>, Vec<Span>),
    measure: MeasureCells<'n>,
    /// The hull blocks' edges and the blocks as span cells.
    ///
    /// The Taylor remainders' `f_dd` hulls are read per coarse block
    /// ([`HULL_BLOCKS_PER_SPAN`]) rather than over one whole-rectangle
    /// hull: sound because a hull over a superset contains every
    /// sub-cell's own, and tighter because the statement's coefficient
    /// ratios converge on the quotient's range as the region shrinks.
    ///
    /// The block edges are KNOT-ALIGNED for the same reason the cells
    /// are ([`knot_aligned_cuts`]), and it is the same defect: `f_dd`
    /// is where the integrand's smoothness actually lives, so a block
    /// spanning an interior knot hulls a function that jumps inside it
    /// and hands every cell in that block the jump's width. Aligning
    /// the blocks keeps each hull inside one smooth piece. The cut list at
    /// every refinement level contains these edges, so each block owns
    /// whole cells.
    edges: (Vec<f64>, Vec<f64>),
    blocks: (Vec<SpanCell>, Vec<SpanCell>),
    /// Each span cell's, row-major in `u`.
    hulls: Vec<BlockHulls>,
}

impl<'n> Grid<'n> {
    /// The set-up on `rect` of `net`, whose weights are positive.
    fn of(net: &'n PatchNet<'n>, rect: PatchRect) -> Result<Self, PropsError> {
        #[cfg(test)]
        SET_UPS.with(|n| n.set(n.get() + 1));
        const REFUSE_REFINE: PropsError = PropsError::QuadratureUnsupported {
            what: "a rational patch whose bracketed net would not refine (malformed knot \
                   structure) — its weight hull and position bound have no other lever",
        };
        let (u0, u1, v0, v1) = rect.corners();
        let (kv_u, kv_v) = (net.knots_u(), net.knots_v());
        // First, as it refuses a wall that would cost too much to read.
        let measure = MeasureCells::build(net, rect)?;
        // Each net refined FIRST ([`RefinedNet`]): the weight hull and the
        // position bound below are control-net facts.
        let a_net = RefinedNet::of(&net.homogeneous()).ok_or(REFUSE_REFINE)?;
        let w_net = RefinedNet::of(&net.weight_net()).ok_or(REFUSE_REFINE)?;
        let a = Ladder::build(PatchGrid::base(&a_net.channels()));
        let w = Ladder::build(PatchGrid::base(&w_net.channels()));
        let over_all = (Collapse::Over(rect.u), Collapse::Over(rect.v));
        let g_w = w.chan(over_all.0, over_all.1);
        let g_w_lo = lo_or_refuse(g_w);
        if g_w_lo <= 0.0 || !g_w_lo.is_finite() {
            return Err(PropsError::QuadratureUnsupported {
                what: "a rational patch whose weight-function hull does not exclude zero \
                       over the trim rectangle — the quotient's enclosures are undefined",
            });
        }
        let a_hull = a.a.vec(over_all.0, over_all.1);
        // The CUT lists come from the ORIGINAL knot vectors: refinement's
        // inserted knots are artificial (the locus and its smoothness are
        // unchanged), so cutting on them would only cost cells. What the
        // cells must land on is where the smoothness actually breaks.
        let (knots_u, knots_v) = (kv_u.knots(), kv_v.knots());
        let edges = (
            knot_aligned_cuts(u0, u1, HULL_BLOCKS_PER_SPAN, knots_u),
            knot_aligned_cuts(v0, v1, HULL_BLOCKS_PER_SPAN, knots_v),
        );
        let blocks = (span_cells(kv_u, &edges.0)?, span_cells(kv_v, &edges.1)?);
        let spans = (range_spans(knots_u, u0, u1), range_spans(knots_v, v0, v1));
        Ok(Self {
            net,
            position_bound: a_hull.iter().map(|x| (*x / g_w).mag()).sum(),
            hulls: (0..spans.0.len() * spans.1.len())
                .map(|_| OnceHere::new())
                .collect(),
            spans,
            measure,
            edges,
            blocks,
            a,
            w,
        })
    }

    fn knots(&self) -> (&[f64], &[f64]) {
        (self.net.knots_u().knots(), self.net.knots_v().knots())
    }

    /// The hulls of the blocks `on_u × on_v` of the span cell `(i, j)`.
    fn hulls_of(
        &self,
        (i, j): (usize, usize),
        (on_u, on_v): (&Range<usize>, &Range<usize>),
    ) -> Result<&[(Interval, Interval)], PropsError> {
        let (us, vs) = &self.blocks;
        self.hulls[i * self.spans.1.len() + j]
            .get_or_init(|| {
                self.measure
                    .block_hulls(&us[on_u.clone()], &vs[on_v.clone()])
            })
            .as_deref()
            .map_err(Clone::clone)
    }

    /// The cells' flux at the rounds asked and the part of its width that a
    /// later round removes, `None` for a cell of which none is.
    ///
    /// # Errors
    ///
    /// A cell whose enclosure does not certify, or a hull with no reading.
    fn flux(&self, rounds: &[Option<usize>]) -> Result<Vec<Option<(Interval, f64)>>, PropsError> {
        let nsv = self.spans.1.len();
        let mut cells = vec![None; self.spans.0.len() * nsv];
        for (i, &su) in self.spans.0.iter().enumerate() {
            // This u span's cells read at each distinct round asked of
            // them: their columns are sliced once per u cell per round.
            let mut asked: Vec<(usize, Vec<usize>)> = Vec::new();
            for j in 0..nsv {
                if let Some(round) = rounds[i * nsv + j] {
                    match asked.iter_mut().find(|(r, _)| *r == round) {
                        Some((_, js)) => js.push(j),
                        None => asked.push((round, vec![j])),
                    }
                }
            }
            let on_u = blocks_of(&self.edges.0, su);
            for (round, js) in asked {
                let cuts: Vec<(Vec<f64>, Vec<f64>)> = js
                    .iter()
                    .map(|&j| span_cell_cuts((su, self.spans.1[j]), self.knots(), round))
                    .collect();
                let hulls = js
                    .iter()
                    .map(|&j| {
                        let on_v = blocks_of(&self.edges.1, self.spans.1[j]);
                        Ok((self.hulls_of((i, j), (&on_u, &on_v))?, on_v))
                    })
                    .collect::<Result<Vec<_>, PropsError>>()?;
                let cuts_u = &cuts[0].0;
                let mut sums = vec![(Interval::zero(), 0.0_f64); js.len()];
                let mut bu = on_u.start;
                for iu in 0..cuts_u.len() - 1 {
                    let (c_ulo, c_uhi) = (cuts_u[iu], cuts_u[iu + 1]);
                    advance_block(&mut bu, c_ulo, &self.edges.0);
                    // The width as an ENCLOSURE of the true cell width, not a
                    // rounded float: the cells tile the rectangle exactly
                    // (consecutive cells share a cut point), and the outward
                    // subtraction is what keeps the tiling's arithmetic
                    // enclosing too.
                    let hu = pt(c_uhi) - pt(c_ulo);
                    let um = cell_midpoint(c_ulo, c_uhi);
                    let slice = self.a.flux_column(
                        &self.w,
                        Collapse::AtSpan {
                            mid: um.0,
                            t: &um.1,
                        },
                    );
                    for (k, (_, cuts_v)) in cuts.iter().enumerate() {
                        let (flux, removable) = &mut sums[k];
                        let (blocks, on_v) = &hulls[k];
                        let mut bv = on_v.start;
                        for iv in 0..cuts_v.len() - 1 {
                            let (c_vlo, c_vhi) = (cuts_v[iv], cuts_v[iv + 1]);
                            advance_block(&mut bv, c_vlo, &self.edges.1);
                            let hv = pt(c_vhi) - pt(c_vlo);
                            let (b_uu, b_vv) =
                                blocks[(bu - on_u.start) * on_v.len() + bv - on_v.start];
                            let vm = cell_midpoint(c_vlo, c_vhi);
                            let fm = slice.integrand(Collapse::AtSpan {
                                mid: vm.0,
                                t: &vm.1,
                            });
                            let r_uu = b_uu * remainder_cell_u(hu, hv);
                            let r_vv = b_vv * remainder_cell_v(hu, hv);
                            *removable += r_uu.width() + r_vv.width();
                            *flux = *flux + hu * hv * fm + r_uu + r_vv;
                        }
                    }
                }
                for (&j, (flux, removable)) in js.iter().zip(sums) {
                    if !flux.is_certified() {
                        return Err(UNCERTIFIED);
                    }
                    cells[i * nsv + j] = Some((flux, removable));
                }
            }
        }
        Ok(cells)
    }

    /// **The area over `rect`**, a union of whole span rectangles of the
    /// set-up's: the shared [`area_midpoint_taylor`] rule with this lane's
    /// quotient integrand `g = |S_u×S_v|`, its hull the area element's
    /// norm range and its pad
    ///
    /// ```text
    /// G_d ⊇ sup |∂_d g| ≤ sup |∂_d(S_u×S_v)|
    /// ```
    ///
    /// (`| ∂_d |c| | ≤ |∂_d c|` — the magnitude is 1-Lipschitz), both
    /// read off the statement on the hull block holding the cell: a bound
    /// over a superset holds on every sub-cell, and one reading per block
    /// rather than per cell keeps the statement's restrictions off the
    /// area grid's cell count.
    ///
    /// # Errors
    ///
    /// An area that does not certify, or a hull with no reading.
    fn area(&self, rect: PatchRect, boundary_defect: f64) -> Result<Interval, PropsError> {
        let (u0, u1, v0, v1) = rect.corners();
        let on_u = blocks_of(&self.edges.0, (u0, u1));
        let on_v = blocks_of(&self.edges.1, (v0, v1));
        let bounds = (self.measure)
            .area_bounds(&self.blocks.0[on_u.clone()], &self.blocks.1[on_v.clone()])?;
        // One u collapse per area column: the pass walks `u` outermost,
        // and each column's cells `v` upward, so the blocks advance in
        // step.
        let mut column: Option<(f64, ColumnSlice<'_>)> = None;
        let (mut bu, mut bv) = (on_u.start, on_v.start);
        let area = area_midpoint_taylor(
            rect,
            AREA_CELLS_PER_SPAN,
            boundary_defect,
            self.knots(),
            |b| -> Result<AreaCell, PropsError> {
                if column.as_ref().is_none_or(|(u, _)| *u != b.umid) {
                    column = Some((b.umid, self.a.column(&self.w, Collapse::At(b.umid))));
                    bv = on_v.start;
                }
                let Some((_, sl)) = column.as_ref() else {
                    unreachable!("the column was just sliced")
                };
                let vm = Collapse::At(b.vmid);
                let g_mid = norm(sl.cross_num(vm)) / sl.weight(vm).powi(3);
                advance_block(&mut bu, b.u.start(), &self.edges.0);
                advance_block(&mut bv, b.v.start(), &self.edges.1);
                let (g_u, g_v, g_hull) = bounds[(bu - on_u.start) * on_v.len() + bv - on_v.start];
                Ok(AreaCell {
                    g_mid,
                    g_u,
                    g_v,
                    g_hull,
                })
            },
        )?;
        if area.is_certified() {
            Ok(area)
        } else {
            Err(UNCERTIFIED)
        }
    }
}

#[cfg(test)]
std::thread_local! {
    /// The grid set-ups that this thread has built ([`grids_set_up_by`]).
    static SET_UPS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// The grid set-ups `run` builds ([`Grid::of`]): each refines the whole net.
#[cfg(test)]
pub(super) fn grids_set_up_by(run: impl FnOnce()) -> usize {
    let before = SET_UPS.with(core::cell::Cell::get);
    run();
    SET_UPS.with(core::cell::Cell::get) - before
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use geom_core::test_support::RawEnds as _;

    use super::super::cells::REFINED_PIECES_PER_SPAN;
    use super::super::cells::areas_bounded_by;
    use super::super::net::knots_inside;
    use super::super::patch::{nurbs_patch_face, nurbs_patch_face_cells, nurbs_patch_face_rounds};
    use super::super::run::{
        FaceCutBounds, LaneEnd, LaneRun, RoundWindow, mean_boundary_displacement,
    };
    use crate::props::bracket::mid;
    use crate::props::quad::test_target::{
        self, bounds_of, encloses, patch, raised_in_u, to_target,
    };
    use geom_core::Tol;
    use geom_core::spline::KnotVector;

    /// The two HONEST outcomes of an ε-coupled convergence row.
    ///
    /// The target is `REPORTING_RESOLUTION_FACTOR·ε` while the lane's floor
    /// and budget do not scale with ε, so the same patch that
    /// certifies at ε = 1e-6 genuinely cannot at ε = 1e-12: the target
    /// is a million times tighter. A row asserting `Ok` unconditionally
    /// is ε-BLIND, not strict — it fails on the hosted ε matrix for a
    /// reason that is the lane working correctly.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum EpsPosture {
        /// The enclosure met the target — it must CONTAIN the truth.
        Certified,
        /// The lane stopped (its floor or its budget) with an
        /// enclosure DEFINITELY wider than the run's target.
        Stopped,
    }

    /// Assert the ε-row posture of one patch outcome and return it.
    ///
    /// Every arm PINS its live signature so a row can never be green
    /// for the wrong reason:
    ///
    /// - certified ⇒ both enclosures contain their truths (this is the
    ///   arm that catches a tight-but-WRONG bracket, the M8-3 MAJOR);
    /// - stopped ⇒ the enclosure contains its truths too, and its width
    ///   really did exceed `1024·ε` for this run.
    ///
    /// Any error is an unsound outcome and panics. Nothing here widens
    /// a target, loosens a schedule, or special-cases ε into
    /// certifying.
    fn eps_posture(
        row: &str,
        out: &Result<LaneRun, PropsError>,
        truth_flux: f64,
        truth_area: f64,
        slack: f64,
    ) -> EpsPosture {
        let target = test_target::REPORTING_RESOLUTION_FACTOR * Tol::witness().get().eps;
        let run = match out {
            Ok(run) => run,
            Err(e) => panic!("{row}: unsound outcome {e:?}"),
        };
        let b = run.bounds;
        for (what, encl, truth) in [("flux", b.flux, truth_flux), ("area", b.area, truth_area)] {
            assert!(
                encl.lo() - slack <= truth && truth <= encl.hi() + slack,
                "{row}: {what} {encl:?} EXCLUDES the truth {truth}"
            );
        }
        match run.end {
            LaneEnd::Accepted(_) => EpsPosture::Certified,
            LaneEnd::Floor | LaneEnd::Wall => {
                let width_len = mean_boundary_displacement(b.flux, b.area).unwrap();
                assert!(
                    width_len > target,
                    "{row}: a stopped lane must carry a width that really missed: \
                     {width_len:e} vs {target:e}"
                );
                EpsPosture::Stopped
            }
            LaneEnd::Window => panic!("{row}: a whole-schedule call ended at a window: {run:?}"),
        }
    }

    /// **A face over a box of weights is answered by its enclosure**, also
    /// where that is wider than the area gauge allows, which is the box's own
    /// width and no defect. A bilinear square a unit wide, its weights `1`
    /// over ± each per cent to 20: the area holds the square's, or the
    /// quotient does not certify. *Breaks if* the gauge is asked over a net
    /// of intervals.
    #[test]
    fn a_face_over_a_wide_box_of_weights_answers_its_enclosure() {
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let square =
            [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].map(|(x, y)| [pt(x), pt(y), pt(0.5)]);
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let mut past_the_gauge = 0;
        for percent in 1..=20 {
            let half = f64::from(percent) / 100.0;
            let w = Interval::from_bounds(1.0 - half, 1.0 + half);
            let net = PatchNet::enclosed(&kv, &kv, &square, &[w; 4]).unwrap();
            let read = crate::props::quad::nurbs_patch_face::<f64>(
                &net,
                (0.0, 1.0, 0.0, 1.0),
                4.0,
                0.0,
                band,
                &mut |_, _| Ok(true),
            );
            let area = match read {
                Ok(face) => face.bounds.area,
                Err(PropsError::QuadratureUnsupported { what }) => {
                    assert!(what.contains("does not certify"), "{percent} %: {what}");
                    continue;
                }
                Err(e) => panic!("{percent} %: {e:?}"),
            };
            assert!(
                area.lo() <= 1.0 && 1.0 <= area.hi(),
                "{percent} %: {area:?}"
            );
            past_the_gauge += usize::from(!crate::props::quad::area::area_gauge_ok(area, 4.0));
        }
        assert!(past_the_gauge > 0, "no box is wide enough to ask");
    }

    /// **The M8-3 flip** of `rational_patch_refuses_typed`: the same
    /// patch — the unit square in the `z = 1` plane, reparameterized
    /// by a non-unit corner weight — now certifies an ENCLOSURE, and
    /// the re-derivation is that the rational bilinear map is a
    /// diffeomorphism of the square onto itself (corners fixed, edges
    /// to edges, positive Jacobian), so the reparameterization cannot
    /// move either number: flux `= ∫∫ 1·J = |Ω| = 1` and area `= 1`,
    /// exactly what the weight-1 patch gives.
    #[test]
    fn rational_patch_encloses_the_reparameterized_square() {
        let band = Band::linear(Tol::witness()).unwrap();
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let p = |x: f64, y: f64, z: f64| [pt(x), pt(y), pt(z)];
        let flat = [
            p(0.0, 0.0, 1.0),
            p(0.0, 1.0, 1.0),
            p(1.0, 0.0, 1.0),
            p(1.0, 1.0, 1.0),
        ];
        let out = nurbs_patch_face::<f64>(
            &patch(&kv, &kv, &flat, &[1.0, 2.0, 1.0, 1.0]),
            (0.0, 1.0, 0.0, 1.0),
            4.0,
            0.0,
            band,
            &mut to_target(Tol::witness().get().eps),
        );
        let posture = eps_posture("reparameterized square", &out, 1.0, 1.0, 0.0);
        eprintln!(
            "EPS-ROW reparameterized square @ eps={:e}: {posture:?}",
            Tol::witness().get().eps
        );
    }

    /// The SAME quarter cylinder built from TWO 45° sub-arcs (an
    /// interior double knot): the multi-span structure an arc wider
    /// than the skin's `MAX_SUB_ARC` has. A quarter arc itself is one
    /// span there (C6's η).
    #[test]
    fn rational_two_span_quarter_cylinder() {
        let band = Band::linear(Tol::witness()).unwrap();
        let kv_u = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let kv_v = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let p = |x: f64, y: f64, z: f64| [pt(x), pt(y), pt(z)];
        let h = 2.0;
        let d = core::f64::consts::FRAC_PI_4;
        let hw = (d / 2.0).cos();
        let on = |a: f64| (a.cos(), a.sin());
        let tg = |a: f64| (a.cos() / hw, a.sin() / hw);
        let mut net = Vec::new();
        let mut weights = Vec::new();
        let pts: Vec<((f64, f64), f64)> = vec![
            (on(0.0), 1.0),
            (tg(d / 2.0), hw),
            (on(d), 1.0),
            (tg(1.5 * d), hw),
            (on(2.0 * d), 1.0),
        ];
        for ((x, y), w) in pts {
            net.push(p(x, y, 0.0));
            net.push(p(x, y, h));
            weights.push(w);
            weights.push(w);
        }
        let out = nurbs_patch_face::<f64>(
            &patch(&kv_u, &kv_v, &net, &weights),
            (0.0, 1.0, 0.0, 1.0),
            2.0f64.mul_add(2.0, core::f64::consts::PI),
            0.0,
            band,
            &mut to_target(Tol::witness().get().eps),
        );
        let truth = core::f64::consts::PI;
        let posture = eps_posture("two-span quarter cylinder", &out, truth, truth, 0.0);
        eprintln!(
            "EPS-ROW two-span quarter cylinder @ eps={:e}: {posture:?}",
            Tol::witness().get().eps
        );
    }

    /// **The multiplicity ladder** (#313, the MAJOR's regression row).
    /// One degree-3 wall, one interior knot at `u = 0.5`, walked over
    /// every multiplicity the clamped invariant admits — `1..degree+1`,
    /// i.e. C² down to the C⁰ kink — through BOTH lanes (non-unit
    /// weights → rational, the unit-weight twin → integral).
    ///
    /// `KnotVector::derivative` cannot represent the derivative knot vector from
    /// multiplicity `degree` upward; before the fix that fell through
    /// to a per-span CONSTANT first derivative, and the lane returned a
    /// thin enclosure that EXCLUDED the truth. The oracle here is
    /// independent — `geom_core`'s Book-A2.3 basis ladder and the
    /// quotient rule, not `net.rs`'s de Boor — and the standing claim
    /// is the one the MAJOR broke: **an answer always contains the
    /// truth; the alternative is a typed refusal, never a wrong
    /// bracket.**
    #[test]
    #[allow(clippy::too_many_lines)] // the ladder plus its own oracle
    fn interior_multiplicity_ladder_never_certifies_a_wrong_enclosure() {
        use geom_core::spline::basis::ders_basis_funs;
        let band = Band::linear(Tol::witness()).unwrap();
        let kv_v = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        // `pv` is gone: the oracle's v-window base is the `Span`'s own
        // `first_control()`, not a re-derived `span − degree`.
        let (pu, nv, height) = (3usize, 2usize, 2.0f64);
        let mut postures: Vec<(String, EpsPosture)> = Vec::new();
        for mult in 1..=pu {
            let mut knots = vec![0.0; pu + 1];
            knots.extend(core::iter::repeat_n(0.5, mult));
            knots.extend(core::iter::repeat_n(1.0, pu + 1));
            let kv_u = KnotVector::clamped(knots, pu).unwrap();
            let count = kv_u.control_count();
            // A curved wall: a flaring quarter-turn profile extruded.
            #[allow(clippy::cast_precision_loss)]
            let profile: Vec<(f64, f64)> = (0..count)
                .map(|i| {
                    let s = i as f64 / (count - 1) as f64;
                    let (a, r) = (s * core::f64::consts::FRAC_PI_2, 0.2f64.mul_add(s, 1.0));
                    (r * a.cos(), r * a.sin())
                })
                .collect();
            #[allow(clippy::cast_precision_loss)]
            let profile_w: Vec<f64> = (0..count)
                .map(|i| 0.06f64.mul_add((i % 3) as f64, 1.0))
                .collect();
            for rational in [false, true] {
                let mut net_f: Vec<[f64; 3]> = Vec::with_capacity(count * nv);
                let mut ws: Vec<f64> = Vec::with_capacity(count * nv);
                for (i, (x, y)) in profile.iter().enumerate() {
                    for z in [0.0, height] {
                        net_f.push([*x, *y, z]);
                        ws.push(if rational { profile_w[i] } else { 1.0 });
                    }
                }
                let net: Vec<RVec3> = net_f
                    .iter()
                    .map(|q| [pt(q[0]), pt(q[1]), pt(q[2])])
                    .collect();
                // The INDEPENDENT oracle: S = A/W through geom-core's
                // basis ladder, S_d by the quotient rule.
                let at = |u: f64, v: f64| -> ([f64; 3], [f64; 3], [f64; 3]) {
                    let (su, sv) = (kv_u.span_at(u).unwrap(), kv_v.span_at(v).unwrap());
                    let bu = ders_basis_funs(su, u, 1);
                    let bv = ders_basis_funs(sv, v, 1);
                    // The `iu * nv + iv` stride stays written out on
                    // purpose: this oracle shares NO derivation with
                    // the code under test, so it does not borrow the
                    // surface window type.
                    let (mut a, mut w) = ([[0.0f64; 3]; 3], [0.0f64; 3]);
                    for (r, (nu0, nu1)) in bu[0].iter().zip(&bu[1]).enumerate() {
                        for (s, (nv0, nv1)) in bv[0].iter().zip(&bv[1]).enumerate() {
                            let idx = (su.first_control() + r) * nv + (sv.first_control() + s);
                            let (ww, q) = (ws[idx], net_f[idx]);
                            let b = [nu0 * nv0, nu1 * nv0, nu0 * nv1];
                            for k in 0..3 {
                                w[k] += b[k] * ww;
                                for (c, aq) in a[k].iter_mut().enumerate() {
                                    *aq += b[k] * ww * q[c];
                                }
                            }
                        }
                    }
                    let quot = |k: usize| -> [f64; 3] {
                        core::array::from_fn(|c| (a[k][c] * w[0] - a[0][c] * w[k]) / (w[0] * w[0]))
                    };
                    (core::array::from_fn(|c| a[0][c] / w[0]), quot(1), quot(2))
                };
                // WHY THE V-GRID IS 4 AND THE U-GRID IS 2048. Not a
                // budget judgement: on THIS net both integrands below
                // are EXACTLY independent of v, so the v-sum adds N
                // copies of one value and divides by N. Two premises,
                // both visible in the construction above — check them
                // before touching the net:
                //   (i)  `kv_v` is `unit_segment(core::num::NonZeroUsize::MIN)`: degree 1, two
                //        control points, no interior knot;
                //   (ii) the weight pushed for BOTH v-rows of profile
                //        point `i` is the same `ws[i]` — the weight is
                //        indexed by the PROFILE index only, so the two
                //        v-rows carry EQUAL weights.
                // Through `at()` those give
                //   W = Σ_r N_r(u)·w_r·Σ_s N_s(v) = Σ_r N_r(u)·w_r
                //       (the v basis is a partition of unity), so `w[0]`
                //       is v-free and `w[2] = Σ_r N_r w_r · Σ_s N'_s`
                //       = 0 — the denominator has NO v-derivative;
                //   S   = (X(u), Y(u), height·v) — x,y repeat down each
                //       v-row, and in z the shared W cancels against
                //       Σ_s N_s(v)·z_s = height·v;
                //   S_u = (X_u, Y_u, 0) — the z component is
                //       (w[1]·h·v·w[0] − w[0]·h·v·w[1])/w[0]² ≡ 0;
                //   S_v = (0, 0, height) — w[2] = 0 leaves a[2]/w[0],
                //       and a[2] vanishes in x,y.
                // So cross = S_u × S_v = (Y_u·h, −X_u·h, 0), and
                //   S·cross = h·(X·Y_u − Y·X_u)  — S's v-dependent z
                //             multiplies cross_z = 0 and drops out;
                //   |cross| = h·√(X_u² + Y_u²).
                // Both are functions of u alone. MEASURED: 64 → 4 moves
                // the oracle by at most 2.3e-13 absolute on these O(3.5)
                // values (pure summation-order rounding) against the
                // 1e-5 slack below — 4e7x of headroom — while cutting
                // this row's runtime from 78 s to 53 s.
                //
                // The 2048 u-samples are the real content and STAY: u is
                // the O(h²) direction the slack is actually sized for.
                let (nu_s, nv_s) = (2048usize, 4usize);
                #[allow(clippy::cast_precision_loss)]
                let (hu, hv) = (1.0 / nu_s as f64, 1.0 / nv_s as f64);
                let (mut o_flux, mut o_area) = (0.0f64, 0.0f64);
                for i in 0..nu_s {
                    for j in 0..nv_s {
                        #[allow(clippy::cast_precision_loss)]
                        let (u, v) = ((i as f64 + 0.5) * hu, (j as f64 + 0.5) * hv);
                        let (s, s_u, s_v) = at(u, v);
                        let cr = [
                            s_u[1] * s_v[2] - s_u[2] * s_v[1],
                            s_u[2] * s_v[0] - s_u[0] * s_v[2],
                            s_u[0] * s_v[1] - s_u[1] * s_v[0],
                        ];
                        o_flux += (s[0] * cr[0] + s[1] * cr[1] + s[2] * cr[2]) * hu * hv;
                        o_area += (cr[0].powi(2) + cr[1].powi(2) + cr[2].powi(2)).sqrt() * hu * hv;
                    }
                }
                let lane = if rational { "rational" } else { "integral" };
                let row = format!("mult {mult} / {lane}");
                let out = nurbs_patch_face::<f64>(
                    &patch(&kv_u, &kv_v, &net, &ws),
                    (0.0, 1.0, 0.0, 1.0),
                    10.0,
                    0.0,
                    band,
                    &mut to_target(Tol::witness().get().eps),
                );
                // The slack is the ORACLE's discretization error, not
                // the lane's: on the polynomial rows the exact
                // Newton–Cotes lane returns the truth to rounding and
                // the dense midpoint sum lands 2.6e-7 off it (O(h²) at
                // 2048 u-samples, measured). 1e-5 is 40x that headroom
                // and still ~900x tighter than the exclusion the MAJOR
                // produced.
                postures.push((row.clone(), eps_posture(&row, &out, o_flux, o_area, 1e-5)));
            }
        }
        eprintln!(
            "EPS-ROW multiplicity ladder @ eps={:e}: {postures:?}",
            Tol::witness().get().eps
        );
        // Anti-vacuity. The INTEGRAL rows ride the exact per-span
        // Newton–Cotes lane, whose width is outward rounding only —
        // ε-independent. The RATIONAL rows' weights stand still along `v`,
        // so they are read once along their strips, to their rounding,
        // and every one certifies. A posture that moves is a finding.
        let certified: Vec<&str> = postures
            .iter()
            .filter(|(_, p)| *p == EpsPosture::Certified)
            .map(|(r, _)| r.as_str())
            .collect();
        let expected: Vec<String> = (1..=pu)
            .flat_map(|mult| {
                [
                    format!("mult {mult} / integral"),
                    format!("mult {mult} / rational"),
                ]
            })
            .collect();
        assert_eq!(
            certified,
            expected,
            "the ladder's ε posture MOVED at eps={:e}: all {postures:?}",
            Tol::witness().get().eps
        );
    }

    /// A **genuinely curved** rational patch against a closed-form
    /// oracle: the quarter cylinder `r = 1`, height 2, as the standard
    /// rational-quadratic arc (weights `1, √2/2, 1`) crossed with a
    /// linear height. On it `S·(S_u×S_v) = (dθ/du)(dz/dv)`, so the
    /// flux is `∫dθ∫dz = (π/2)·2 = π` and the area is
    /// `r·(π/2)·2 = π` — both independent of the parameterization.
    #[test]
    fn rational_quarter_cylinder_brackets_the_closed_form() {
        let band = Band::linear(Tol::witness()).unwrap();
        let kv_u = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv_v = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let p = |x: f64, y: f64, z: f64| [pt(x), pt(y), pt(z)];
        let h = 2.0;
        let net = [
            p(1.0, 0.0, 0.0),
            p(1.0, 0.0, h),
            p(1.0, 1.0, 0.0),
            p(1.0, 1.0, h),
            p(0.0, 1.0, 0.0),
            p(0.0, 1.0, h),
        ];
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let weights = [1.0, 1.0, w, w, 1.0, 1.0];
        let out = nurbs_patch_face::<f64>(
            &patch(&kv_u, &kv_v, &net, &weights),
            (0.0, 1.0, 0.0, 1.0),
            2.0f64.mul_add(2.0, core::f64::consts::PI),
            0.0,
            band,
            &mut to_target(Tol::witness().get().eps),
        );
        let truth = core::f64::consts::PI;
        let posture = eps_posture("quarter cylinder", &out, truth, truth, 0.0);
        eprintln!(
            "EPS-ROW quarter cylinder @ eps={:e}: {posture:?}",
            Tol::witness().get().eps
        );
    }

    /// The quarter cylinder `r = 1`, height 2, its wall raised to bidegree
    /// `(p, q)`: the arc's homogeneous net times a positive polynomial of
    /// degree `p − 2` in `u`, and one of degree `q − 1` in `v`, which move
    /// no point. The product is formed in certification arithmetic and
    /// each point is its enclosure over the weight the net states, so the
    /// net's own rounding is in its points.
    fn raised_quarter_cylinder(p: usize, q: usize) -> Carrier {
        use geom_core::spline::derivative::row_product;
        let mul = |a: &[Interval], b: &[Interval]| row_product(a, b).unwrap();
        let s = pt(0.5).sqrt();
        let (one, zero) = (pt(1.0), pt(0.0));
        let arc = [[one, s, zero], [zero, s, one], [one, s, one]];
        // The factor's coefficients vary, so no elevation alone gives it.
        let factor = |n: usize| -> Vec<Interval> {
            (0..=n).map(|i| pt([1.0, 1.25, 0.875][i % 3])).collect()
        };
        let (gu, gv) = (factor(p - 2), factor(q - 1));
        let [x, y, wu] = arc.map(|r| mul(&r, &gu));
        let (z, wv) = (mul(&[zero, pt(2.0)], &gv), mul(&[one, one], &gv));
        let (mut net, mut weights) = (Vec::new(), Vec::new());
        for i in 0..=p {
            for j in 0..=q {
                let w = wu[i] * wv[j];
                let stated = mid(w);
                let over = |c: Interval| c / pt(stated);
                net.push([over(x[i] * wv[j]), over(y[i] * wv[j]), over(wu[i] * z[j])]);
                weights.push(stated);
            }
        }
        (
            "raised quarter cylinder",
            KnotVector::bezier(p, (0.0, 1.0)).unwrap(),
            KnotVector::bezier(q, (0.0, 1.0)).unwrap(),
            net,
            weights,
        )
    }

    /// **A raised wall's flux and area hold the closed form at every
    /// degree.** The quarter cylinder at bidegrees (13, 1) and (21, 1),
    /// whose flux is read over `W⁵` at degree `5p` in `u`, past the
    /// binomials an `f64` holds from degree 12: at the lane's first round
    /// each holds `π`, and is a reading and not the whole line.
    #[test]
    fn a_raised_quarter_cylinder_brackets_the_closed_form() {
        for (p, q) in [(13, 1), (21, 1)] {
            let (_, ku, kv, net, weights) = raised_quarter_cylinder(p, q);
            let run = nurbs_patch_face::<f64>(
                &patch(&ku, &kv, &net, &weights),
                (0.0, 1.0, 0.0, 1.0),
                2.0f64.mul_add(2.0, core::f64::consts::PI),
                0.0,
                Band::linear(Tol::witness()).unwrap(),
                &mut |_, _| Ok(true),
            )
            .unwrap();
            let truth = core::f64::consts::PI;
            for (what, x) in [("flux", run.bounds.flux), ("area", run.bounds.area)] {
                encloses(x, truth, &format!("({p}, {q}) {what}"));
                assert!(x.hi() - x.lo() < 0.2, "({p}, {q}) {what}: {x:?}");
            }
        }
    }

    /// **A wall too costly to measure is refused by name**, its degrees in
    /// the words, before anything of its cost is formed.
    #[test]
    fn a_wall_too_costly_to_measure_names_its_degrees() {
        let (_, ku, kv, net, weights) = raised_quarter_cylinder(200, 1);
        let refused = nurbs_patch_face::<f64>(
            &patch(&ku, &kv, &net, &weights),
            (0.0, 1.0, 0.0, 1.0),
            2.0f64.mul_add(2.0, core::f64::consts::PI),
            0.0,
            Band::linear(Tol::witness()).unwrap(),
            &mut |_, _| Ok(true),
        )
        .unwrap_err();
        assert!(matches!(refused, PropsError::WallCostly(_)), "{refused:?}");
        assert_eq!(
            refused.to_string(),
            "a rational spline face of degree 200 by 1 takes too long to measure. Recourse: \
             state the face at lower degrees"
        );
    }

    /// A rational carrier: `(name, kv_u, kv_v, net, weights)`.
    type Carrier = (&'static str, KnotVector, KnotVector, Vec<RVec3>, Vec<f64>);

    /// The rational lane's carriers:
    /// the quarter cylinder in one span and in two, the quarter torus,
    /// and the cubic × linear wall at the origin and 100 m out.
    fn rational_carriers() -> Vec<Carrier> {
        let p = |x: f64, y: f64, z: f64| [pt(x), pt(y), pt(z)];
        let w2 = core::f64::consts::FRAC_1_SQRT_2;
        let linear = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let quadratic = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let mut out = Vec::new();
        let ring = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        out.push((
            "quarter cylinder",
            quadratic.clone(),
            linear.clone(),
            ring.iter()
                .flat_map(|(x, y)| [p(*x, *y, 0.0), p(*x, *y, 2.0)])
                .collect(),
            vec![1.0, 1.0, w2, w2, 1.0, 1.0],
        ));
        let d = core::f64::consts::FRAC_PI_4;
        let hw = (d / 2.0).cos();
        let (on, tg) = (
            |a: f64| (a.cos(), a.sin(), 1.0),
            |a: f64| (a.cos() / hw, a.sin() / hw, hw),
        );
        let two = [on(0.0), tg(d / 2.0), on(d), tg(1.5 * d), on(2.0 * d)];
        out.push((
            "two-span quarter cylinder",
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            linear.clone(),
            two.iter()
                .flat_map(|(x, y, _)| [p(*x, *y, 0.0), p(*x, *y, 2.0)])
                .collect(),
            two.iter().flat_map(|(_, _, w)| [*w, *w]).collect(),
        ));
        let (rr, r) = (2.0, 0.5);
        let prof = [(rr + r, 0.0), (rr + r, r), (rr, r)];
        let (mut net, mut weights) = (Vec::new(), Vec::new());
        for (k, (x, z)) in prof.iter().enumerate() {
            for (pp, wj) in [
                (p(*x, 0.0, *z), 1.0),
                (p(*x, *x, *z), w2),
                (p(0.0, *x, *z), 1.0),
            ] {
                net.push(pp);
                weights.push([1.0, w2, 1.0][k] * wj);
            }
        }
        out.push(("quarter torus", quadratic.clone(), quadratic, net, weights));
        let cubic = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        for (name, t) in [("rational wall", 0.0), ("rational wall at 100 m", 100.0)] {
            let net = [(0.0, 0.0), (0.35, 0.14), (0.70, 0.24), (1.05, 0.30)]
                .iter()
                .flat_map(|(x, y)| [p(x + t, y + t, t), p(x + t, y + t, 0.8 + t)])
                .collect();
            let weights = vec![1.0, 1.0, 1.8, 1.8, 0.7, 0.7, 1.0, 1.0];
            out.push((name, cubic.clone(), linear.clone(), net, weights));
        }
        out
    }

    /// **The statement's `f_dd` hulls and area bounds hold the sampled
    /// integrand on every rational carrier** — red if either ever
    /// under-encloses. The truth is the lane's own point evaluation on
    /// the caller's net (`N/w³` and `|S_u×S_v|` through [`Ladder`]),
    /// differenced: a central second difference against each hull block's
    /// `f_uu` and `f_vv`, a central first difference of `g` against each
    /// block's area pads, and `g` itself against its area hull, on a
    /// 3 × 3 sample grid per block. Each check allows 1e-4 of its
    /// bound's magnitude for the difference's truncation, and the
    /// difference's rounding (`1e-13·|f|/h²`, `1e-10·|g|`) beside it.
    /// It guards containment only: a bound that widens and still holds
    /// is the floors' pins' to catch (`review_r1_rational_probes`).
    #[test]
    fn the_statements_hulls_and_pads_hold_the_sampled_integrand_on_every_rational_carrier() {
        for (name, ku, kv, control, weights) in rational_carriers() {
            let rect = PatchRect::new((0.0, 1.0, 0.0, 1.0)).unwrap();
            let net = patch(&ku, &kv, &control, &weights);
            let measure = MeasureCells::build(&net, rect).unwrap();
            let inner =
                |k: &KnotVector| -> Vec<f64> { knots_inside(k.knots(), 0.0, 1.0).collect() };
            let (knots_u, knots_v) = (inner(&ku), inner(&kv));
            let a = Ladder::build(PatchGrid::base(&net.homogeneous()));
            let w = Ladder::build(PatchGrid::base(&net.weight_net()));
            let f = |u: f64, v: f64| mid(a.column(&w, Collapse::At(u)).integrand(Collapse::At(v)));
            let g = |u: f64, v: f64| {
                let (cu, cv) = (Collapse::At(u), Collapse::At(v));
                let c = a.column(&w, cu).cross_num(cv).map(mid);
                (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() / mid(w.chan(cu, cv)).powi(3)
            };
            let inside = |x: f64, hull: Interval, noise: f64| {
                let slack = 1e-4 * hull.mag() + noise;
                hull.lo() - slack <= x && x <= hull.hi() + slack
            };
            let samples =
                |lo: f64, hi: f64| (0..3).map(move |i| lo + (hi - lo) * (f64::from(i) + 0.5) / 3.0);
            let cells = |kv: &KnotVector, knots: &[f64]| {
                span_cells(
                    kv,
                    &knot_aligned_cuts(0.0, 1.0, HULL_BLOCKS_PER_SPAN, knots),
                )
                .unwrap()
            };
            let (cells_u, cells_v) = (cells(&ku, &knots_u), cells(&kv, &knots_v));
            let hulls = measure.block_hulls(&cells_u, &cells_v).unwrap();
            let mut k = 0;
            for bu in &cells_u {
                for bv in &cells_v {
                    let (h_uu, h_vv) = hulls[k];
                    k += 1;
                    let (hu, hv) = (1e-3 * (bu.hi - bu.lo), 1e-3 * (bv.hi - bv.lo));
                    for u in samples(bu.lo, bu.hi) {
                        for v in samples(bv.lo, bv.hi) {
                            let fm = f(u, v);
                            let f_uu = (f(u + hu, v) - 2.0 * fm + f(u - hu, v)) / (hu * hu);
                            let f_vv = (f(u, v + hv) - 2.0 * fm + f(u, v - hv)) / (hv * hv);
                            assert!(
                                inside(f_uu, h_uu, 1e-13 * fm.abs() / (hu * hu))
                                    && inside(f_vv, h_vv, 1e-13 * fm.abs() / (hv * hv)),
                                "{name}: at ({u}, {v}) the sampled (f_uu, f_vv) = ({f_uu}, {f_vv}) \
                                 escape the block hulls {h_uu:?}, {h_vv:?}"
                            );
                        }
                    }
                }
            }
            let bounds = measure.area_bounds(&cells_u, &cells_v).unwrap();
            for (i, cu) in cells_u.iter().enumerate() {
                for (j, cv) in cells_v.iter().enumerate() {
                    let (g_u, g_v, g_hull) = bounds[i * cells_v.len() + j];
                    let (hu, hv) = (1e-4 * (cu.hi - cu.lo), 1e-4 * (cv.hi - cv.lo));
                    for u in samples(cu.lo, cu.hi) {
                        for v in samples(cv.lo, cv.hi) {
                            let gm = g(u, v);
                            let noise = 1e-10 * gm;
                            let d_u = ((g(u + hu, v) - g(u - hu, v)) / (2.0 * hu)).abs();
                            let d_v = ((g(u, v + hv) - g(u, v - hv)) / (2.0 * hv)).abs();
                            assert!(
                                inside(gm, g_hull, noise)
                                    && d_u <= g_u * (1.0 + 1e-4) + noise
                                    && d_v <= g_v * (1.0 + 1e-4) + noise,
                                "{name}: at ({u}, {v}) the sampled g = {gm}, |g_u| = {d_u}, \
                                 |g_v| = {d_v} escape the cell's hull {g_hull:?} or pads \
                                 ({g_u}, {g_v})"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The rational lane's round-0 enclosure of the quarter cylinder
    /// `x² + y² = 1`, `0 ≤ z ≤ 2`, with its `u` arc split at `k` (the
    /// Bézier arc with one knot inserted, so the locus and the truth
    /// `flux = area = π` do not depend on `k`).
    fn quarter_cylinder_split_at(k: f64) -> FaceCutBounds {
        let kv_u = KnotVector::clamped(vec![0.0, 0.0, 0.0, k, 1.0, 1.0, 1.0], 2).unwrap();
        let kv_v = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let bezier = [[1.0, 0.0, 1.0], [w, w, w], [0.0, 1.0, 1.0]];
        let lerp = |a: [f64; 3], b: [f64; 3]| -> [f64; 3] {
            core::array::from_fn(|i| (1.0 - k).mul_add(a[i], k * b[i]))
        };
        let hom = [
            bezier[0],
            lerp(bezier[0], bezier[1]),
            lerp(bezier[1], bezier[2]),
            bezier[2],
        ];
        let mut net = Vec::new();
        let mut weights = Vec::new();
        for [x, y, h] in hom {
            for z in [0.0, 2.0] {
                net.push([pt(x / h), pt(y / h), pt(z)]);
                weights.push(h);
            }
        }
        let out = nurbs_patch_face_rounds::<f64>(
            &patch(&kv_u, &kv_v, &net, &weights),
            (0.0, 1.0, 0.0, 1.0),
            2.0f64.mul_add(2.0, core::f64::consts::PI),
            0.0,
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::at(0),
            &mut to_target(Tol::witness().get().eps),
        )
        .unwrap_or_else(|e| panic!("the quarter cylinder split at {k}: {e:?}"));
        bounds_of(&out)
    }

    /// The rational lane's cells in one read at round `round`, `rect` as it
    /// stands on the net.
    fn cells_at(carrier: &Carrier, rect: (f64, f64, f64, f64), round: usize) -> CellsRun {
        let (_, ku, kv, control, weights) = carrier;
        nurbs_patch_face_cells::<f64>(
            &patch(ku, kv, control, weights),
            rect,
            8.0,
            0.0,
            Band::linear(Tol::witness()).unwrap(),
            CellRounds::Every(round),
        )
        .unwrap()
    }

    /// A wall of bidegree `(p, q)` on knots inside both ways, its weights
    /// `w` along `u` alone, its points off any plane.
    fn wall((p, q): (usize, usize), w: impl Fn(usize) -> f64) -> Carrier {
        let clamped = |d: usize, inner: &[f64]| {
            let mut knots = vec![0.0; d + 1];
            knots.extend(inner);
            knots.extend(vec![1.0; d + 1]);
            KnotVector::clamped(knots, d).unwrap()
        };
        let (ku, kv) = (clamped(p, &[0.31, 0.62]), clamped(q, &[0.45]));
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let (mut net, mut weights) = (Vec::new(), Vec::new());
        #[allow(clippy::cast_precision_loss)]
        for i in 0..nu {
            for j in 0..nv {
                let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                net.push([
                    pt(x + 0.1 * (7.0 * y).sin()),
                    pt(y + 0.1 * (5.0 * x).cos()),
                    pt(1.0 + 0.3 * (4.0 * x + 3.0 * y).sin()),
                ]);
                weights.push(w(i));
            }
        }
        ("wall", ku, kv, net, weights)
    }

    /// `∫∫ f` over `su × sv` by Gauss's rule of five points, off the lane's
    /// own point evaluation: on 160 pieces along `u`, and once along `v`,
    /// where it is exact to degree 9 and `f` has at most 8.
    fn gauss(carrier: &Carrier, su: (f64, f64), sv: (f64, f64)) -> f64 {
        const RULE: [(f64, f64); 5] = [
            (0.0, 0.568_888_888_888_888_9),
            (0.538_469_310_105_683, 0.478_628_670_499_366_47),
            (-0.538_469_310_105_683, 0.478_628_670_499_366_47),
            (0.906_179_845_938_664, 0.236_926_885_056_189_08),
            (-0.906_179_845_938_664, 0.236_926_885_056_189_08),
        ];
        let nodes = |(lo, hi): (f64, f64), pieces: i32| {
            let r = 0.5 * (hi - lo) / f64::from(pieces);
            (0..pieces).flat_map(move |k| {
                let c = lo + f64::from(2 * k + 1) * r;
                RULE.map(|(x, w)| (c + r * x, r * w))
            })
        };
        let (_, ku, kv, control, weights) = carrier;
        let net = patch(ku, kv, control, weights);
        let a = Ladder::build(PatchGrid::base(&net.homogeneous()));
        let w = Ladder::build(PatchGrid::base(&net.weight_net()));
        let mut total = 0.0;
        for (u, wu) in nodes(su, 160) {
            let column = a.column(&w, Collapse::At(u));
            for (v, wv) in nodes(sv, 1) {
                total += wu * wv * mid(column.integrand(Collapse::At(v)));
            }
        }
        total
    }

    /// **A wall whose weights stand still along `v` is read once**: every
    /// span cell holds its integral to about its rounding at round 0, is at
    /// its floor there, and says the same at a later round; over the whole
    /// wall and over a part of it that stands on no knot. Red where a cell is
    /// read on another span, where it is not cut to the part, and where the
    /// weights or the cube are lost.
    #[test]
    fn a_wall_of_weights_along_u_is_read_once_by_its_strips() {
        for degrees in [(1, 1), (2, 1), (3, 2), (5, 2), (2, 3)] {
            #[allow(clippy::cast_precision_loss)]
            let carrier = wall(degrees, |i| 1.0 + 0.7 * (2.3 * i as f64).sin());
            for rect in [(0.0, 1.0, 0.0, 1.0), (0.13, 0.87, 0.21, 0.8)] {
                let read = cells_at(&carrier, rect, 0);
                let again = cells_at(&carrier, rect, 3);
                let spans_u = range_spans(carrier.1.knots(), rect.0, rect.1);
                let spans_v = range_spans(carrier.2.knots(), rect.2, rect.3);
                assert_eq!(read.cells.len(), 6, "three spans by two");
                for (k, (cell, later)) in read.cells.iter().zip(&again.cells).enumerate() {
                    let (cell, later) = (cell.unwrap(), later.unwrap());
                    let what = format!("{degrees:?} {rect:?} cell {k}");
                    let truth = gauss(&carrier, spans_u[k / 2], spans_v[k % 2]);
                    let miss = (cell.flux.lo() - truth).max(truth - cell.flux.hi());
                    assert!(miss <= 1e-13, "{what}: {:?} misses {truth}", cell.flux);
                    assert!(cell.flux.width() <= 2e-12, "{what}: {:?}", cell.flux);
                    assert!(cell.at_floor(), "{what}: {cell:?}");
                    assert_eq!(
                        (cell.flux.lo(), cell.flux.hi()),
                        (later.flux.lo(), later.flux.hi()),
                        "{what}"
                    );
                }
            }
        }
    }

    /// **A cell whose strip has no answer takes the rounds**: weights a
    /// million million apart across one span, whose series settles in no
    /// count of panels. The cell still holds its integral, narrows with the
    /// rounds, and its work holds what the strip spent. Red where such a cell
    /// refuses, and where its strip is not charged.
    #[test]
    fn a_cell_its_strip_does_not_answer_takes_the_rounds() {
        let carrier = wall((1, 1), |i| if i == 2 { 1e-12 } else { 1.0 });
        let rect = (0.0, 1.0, 0.0, 1.0);
        let (first, later) = (cells_at(&carrier, rect, 0), cells_at(&carrier, rect, 4));
        let mut by_rounds = 0;
        for (cell, later) in first.cells.iter().zip(&later.cells) {
            let (cell, later) = (cell.unwrap(), later.unwrap());
            if cell.at_floor() {
                continue;
            }
            by_rounds += 1;
            assert!(later.flux.width() < cell.flux.width(), "{cell:?} {later:?}");
            let rounds = W_RATIONAL_COMPOSITE * 8 * 8;
            assert!(cell.spent > rounds + 100 * series::W_PANEL, "{cell:?}");
        }
        assert!(by_rounds > 0, "no cell took the rounds");
    }

    /// **A face's area is read once in a call**, whatever its rounds, and
    /// again only where a reading asks for it. The quarter torus, whose
    /// weights vary both ways, raised past the high-order rule
    /// ([`raised_in_u`]) and run through four rounds.
    #[test]
    fn a_rational_faces_area_is_read_once_over_its_rounds() {
        let torus = rational_carriers().swap_remove(2);
        let (_, _, kv, control, weights) = &torus;
        let (ku, control, weights) = raised_in_u(3, control, weights);
        let net = patch(&ku, kv, &control, &weights);
        let (rect, band) = ((0.0, 1.0, 0.0, 1.0), Band::linear(Tol::witness()).unwrap());
        let mut rounds = 0;
        let read = areas_bounded_by(|| {
            let window = RoundWindow {
                first: 0,
                last: 3,
                budget: usize::MAX,
            };
            nurbs_patch_face_rounds::<f64>(&net, rect, 8.0, 0.0, band, window, &mut |_, _| {
                rounds += 1;
                Ok(false)
            })
            .unwrap();
        });
        assert_eq!((rounds, read), (4, 1));
        for (rounds, areas) in [
            (CellRounds::Every(1), 1),
            (CellRounds::Each(&[Some(1)]), 0),
            (CellRounds::Again(&[Some(1)]), 1),
        ] {
            let mut run = None;
            let read = areas_bounded_by(|| {
                run = Some(nurbs_patch_face_cells::<f64>(
                    &net, rect, 8.0, 0.0, band, rounds,
                ));
            });
            let area = run.unwrap().unwrap().area;
            assert_eq!((read, area.is_some()), (areas, areas == 1), "{rounds:?}");
        }
    }

    /// `RefinedNet`'s width has no cliff at any distance of a stated
    /// knot from the point the refinement would take without it: with
    /// the quarter cylinder split at every offset of
    /// [`crate::grid_offsets::knot_offsets`] from the midpoint of its
    /// span (the [`REFINED_PIECES_PER_SPAN`] split), the round-0 area
    /// width stays within `1.25×` of the split ON it, and the flux, which
    /// is read along its strips, to a few of its roundings. The
    /// refinement splits each span equally, so a knot beside that point
    /// moves the split points with it rather than leaving a hairline
    /// span whose derivative hulls carry an inserted point's rounding.
    #[test]
    fn the_refine_grid_enclosure_has_no_cliff_at_any_knot_offset() {
        let truth = core::f64::consts::PI;
        let (g, offsets) = crate::grid_offsets::knot_offsets(REFINED_PIECES_PER_SPAN, 1);
        let on = quarter_cylinder_split_at(g);
        let rows: Vec<(String, FaceCutBounds)> = offsets
            .into_iter()
            .map(|(label, k)| (label, quarter_cylinder_split_at(k)))
            .collect();
        let table: String = rows
            .iter()
            .map(|(label, b)| {
                format!(
                    "\n  {label:>26}: flux {:.4e}  area {:.4e}",
                    b.flux.width(),
                    b.area.width()
                )
            })
            .collect();
        for (label, b) in &rows {
            encloses(b.flux, truth, &format!("flux, knot {label}"));
            encloses(b.area, truth, &format!("area, knot {label}"));
            assert!(
                b.flux.width() <= 1e-13 && b.area.width() <= 1.25 * on.area.width(),
                "knot {label}: the width left 1.25x of on-grid{table}"
            );
        }
    }
}
