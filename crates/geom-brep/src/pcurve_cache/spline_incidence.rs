//! **A spline chart's incidence test** (D3): whether a carrier lies on a
//! NURBS chart (a [`geom::Surface::Nurbs`] payload, or an
//! [`geom::Surface::Approx`]'s fit, which is its geometry), read at the
//! samples [`super::incidence_over_span_as`] reads an analytic chart at,
//! and decided one-sidedly as that test is: `Off` only on a lower bound on
//! a sample's distance from the chart past the band (an enclosure at
//! `Interval`; at `f64` the hull gap computed as if exact, *Conditioning*).
//!
//! # The bound
//!
//! The chart is cut into its Bézier cells (every interior knot raised to
//! full multiplicity by Boehm's insertion, exact in ℝ). With every weight
//! positive, a rational Bézier cell lies in the convex hull of its
//! control points out of homogeneous form, so in any convex set holding
//! them. Three such sets are read, and the largest distance to them is the
//! cell's **floor**:
//!
//! - the control points' axis-aligned box;
//! - the slab between the two planes, normal to the cross product of the
//!   net's corner diagonals, that hold every control point. A nearly
//!   flat cell has a slab nearly as thin as itself, whatever its tilt,
//!   where its box is as thick as the cell is wide;
//! - the slab across the cell in its own plane: the one whose normal is
//!   square to that cross product and to the longer diagonal. Where the
//!   chart's two parameter directions run nearly parallel (near a fold) a
//!   cell is a needle, and only this slab is as thin as the needle is:
//!   by the box and the first slab alone, many cells that lie beside the
//!   sample keep a zero floor. (Square to the shorter diagonal the slab
//!   bounds the cell as well; the longer costs fewer visits.)
//!
//! A cell whose floor is decided past the band holds no point near the
//! sample. Any other cell is halved by de Casteljau across its longer way
//! (its control net's longer polyline), and the floor of the chart is the
//! least floor over the cells that cleared. The chart's point at a kept
//! cell's parameter centre bounds the sample's distance from above:
//! decided within the zero band, the sample is on the chart. The walk
//! ends when every cell has cleared (the sample is off), at such a point
//! (on), with every cell's floor past the band's zero and a point read in
//! the band (in band, by the first decision that read so), or at its
//! depth or visit cap with a cell kept, unsettled: the first decision it
//! made in band is the read's cause, or, where every decision was
//! definite, the straddle of the kept cells' least floor (decided zero)
//! and the points' least distance (decided past the band),
//! [`geom_core::k_stats::straddle`].
//!
//! **The foot first.** Before the walk, each sample's foot on the chart
//! is found by Gauss–Newton on `|S(u, v) − q|²`, from the last sample's
//! foot or the nearest cell's centre, in `f64` on the brackets' middles
//! and held inside the patch's parameter rectangle. It decides nothing:
//! the chart's point there, evaluated in the scalar, is one more upper
//! bound, decided as a kept cell's centre is. Within the zero band the
//! sample is on the chart, so a sample on it costs a few evaluations
//! rather than a dive; in band, the walk prunes from its first visit as
//! it does after a centre read in band. A carrier on its chart reads on,
//! sample after sample, from the foot before it. A foot short of the
//! true one (an iteration stopped on a large patch, another local
//! minimum) only leaves the walk to find the point.
//!
//! **A foot the middles stand on.** Over a box the foot can be undecided
//! where the brackets' middles put it on the sample: the enclosures are
//! wider than the band. The walk is not taken there, since no enclosure in
//! it can show the sample off. A cell's floor encloses the floor that the
//! middles have, which is at most their distance at a point of that cell,
//! so the cell that holds the foot never clears. The sample is unsettled,
//! by the foot's decision, after one evaluation in place of thousands of
//! cells. At `f64` a middle is the number itself, and an undecided foot
//! stands past the band's zero, so the walk is taken as ever. What is lost
//! claims nothing: a sample that some cell's centre would have shown on
//! where the foot does not, and one that a symbolic reading of a floor,
//! narrower than its enclosure, would have shown off.
//!
//! **A weight not shown positive** leaves the cell's hull unproven, so
//! its floor is the poison: its decision escalates with an unreadable
//! margin, and the cell is kept as a leaf: halving does not cure the
//! poison, nor a poisoned net or sample. A chart built through
//! [`geom::NurbsSurface::new`] holds positive weights on their value
//! channel; only an enclosure reaching zero meets this.
//!
//! # Conditioning
//!
//! The net is cut about the middle of its box, `c`, so its coordinates
//! are of the patch's size, not its placement. Every cut is a blend
//! `x + (y − x)·t` with `t` in `[0, 1]` (an insertion's ratio of two
//! differences of sorted knots, a split's fraction inside the cell's
//! range) of homogeneous points whose weights are shown positive, so a
//! cut point is a convex combination of exact control data and, out of
//! homogeneous form, a weighted average of the control points: well
//! conditioned, and at `f64` computed as if exact. At an enclosure scalar
//! ([`geom_core::Witness::Exact`]) the move and the cut are in the
//! enclosure's own arithmetic, so each control point's box holds the
//! exact one. A cell's floor is the largest of its box and slab gaps at
//! every scalar.
//!
//! The upper bound is the chart's own evaluation at `f64`, so its
//! rounding errs either way. Toward on, it can read a sample on the
//! chart where its exact distance is a few roundings of a far patch's
//! placement past the zero band. That ends the read as not shown off, a
//! lane gap and never a false `Off`.
//!
//! # The scalar
//!
//! The read's only exit is the decided incidence, so it runs at a
//! scalar that carries no tangent (`Decide<Value = T>`, which no dual
//! meets): the doors take the chart and carrier at any scalar and read
//! them without their tangent (`value_view()`). A scheduled sample is a
//! count's fraction between the held ends; a carrier's own sample, a foot
//! and a cell's centre are places handed to `eval_at`.

use geom::{Curve3, NurbsSurface};
use geom_core::k_stats::{decide, decide_reported, straddle};
use geom_core::spline::plan_inputs::refine_in_place;
use geom_core::spline::{Knots, SpanLocate};
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use super::{
    INCIDENCE_SAMPLES, Incidence, PcurveCertifyError, incidence_escalated, incidence_unsettled,
};

geom_core::decisions! {
    /// How a sample is read against a spline chart, cell by cell.
    pub enum SplineChartRead {
        /// A cell's floor clears the sample.
        Hull,
        /// The chart's point at a kept cell's centre is the sample.
        Foot,
        /// A sample is left with a cell whose floor decided zero and
        /// whose points decided past the band.
        Straddle,
    }
}

#[cfg(test)]
mod rows;

/// How many times a kept cell is halved at most. `topo`'s spline face
/// placement walks the same cells with its own pair (`CELL_DEPTH` 48
/// quarterings, `CELL_VISITS` 8192): one home for both is
/// `work/splice/the-spline-chart-cell-walk-is-written-twice.md`.
// work-bound: cap — the sample is undecided: a certificate refuses, and a mint goes on to the image that it fits either way
const CELL_DEPTH: usize = 96;
/// The levels past the one where the chart's own diagonal, halved at
/// each, is below half the band's zero: a cell's geometric size halves
/// only on average with its parameters'.
const DEPTH_HEADROOM: f64 = 8.0;
/// The kept cells one sample's walk may visit.
// work-bound: cap — the sample is undecided: a certificate refuses, and a mint goes on to the image that it fits either way
const CELL_VISITS: usize = 1 << 12;

/// **The spline chart's incidence test of `carrier` over `[t0, t1]`**
/// (module docs), at [`INCIDENCE_SAMPLES`] + 1 evenly spaced parameters,
/// its ends included, and at a spline carrier's own parameters inside the
/// span ([`own_parameters`]). A chart patch is bounded, so the read is
/// always the edge's span, never a closed conic's turn.
///
/// # Errors
///
/// [`PcurveCertifyError::Incidence`] read in band
/// ([`crate::IncidenceRead::Undecided`]) where no sample is shown off and
/// some sample is unsettled: in band,
/// at a straddle, or with an unreadable floor (the cell structure does
/// not decompose, or a weight not shown positive).
pub(super) fn spline_incidence_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    chart: &NurbsSurface<T>,
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    span_incidence_as(
        name,
        &chart.value_view(),
        &carrier.value_view(),
        (t0.without_tangent(), t1.without_tangent()),
        band,
    )
}

/// [`spline_incidence_as`] without the tangent: its only exit is the
/// incidence decided, so every sample is read at a scalar that carries
/// none (the bound `Decide<Value = T>`).
fn span_incidence_as<N: geom_core::decision::Names, T: Decide<Value = T>>(
    name: N,
    chart: &NurbsSurface<T>,
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    // Each fraction with the even schedule's index, or the carrier's
    // own parameter there, read in order so each sample's foot starts
    // from the last. A scheduled sample is a station between the held
    // ends; an own sample is a place, the parameter the carrier's shape
    // is set at.
    let mut fractions: Vec<(f64, Result<u32, f64>)> = (0..=INCIDENCE_SAMPLES)
        .map(|i| (geom_core::Share::of(i, INCIDENCE_SAMPLES).get(), Ok(i)))
        .chain(
            own_parameters(carrier, (t0, t1))
                .into_iter()
                .map(|(f, t)| (f, Err(t))),
        )
        .collect();
    fractions.sort_by(|a, b| a.0.total_cmp(&b.0));
    fractions.dedup_by(|a, b| a.0 == b.0);
    let samples = fractions.into_iter().map(|(_, at)| match at {
        Ok(i) => carrier.eval(T::station(t0, t1, i, INCIDENCE_SAMPLES)),
        Err(t) => carrier.eval_at(t),
    });
    read_samples_as(name, chart, samples, band)
}

/// **Where a spline carrier's own shape is set**, strictly inside
/// `[t0, t1]`, each as its fraction of the span and its parameter: its
/// breakpoints and its control points' Greville abscissae. A feature of the carrier narrower than the even schedule's
/// step is made by control points close together, and peaks near their
/// abscissae, so the read takes its samples there too. They place
/// samples and decide nothing (each is read as any sample is), so they
/// are taken on the brackets' middles. Empty for any other carrier.
fn own_parameters<T: Decide>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Vec<(f64, f64)> {
    let Curve3::Nurbs(net) = carrier else {
        return Vec::new();
    };
    let knots = net.knot_values();
    let values: Vec<f64> = knots.values().iter().map(|&k| middle(k)).collect();
    let p = knots.degree();
    let greville = (0..values.len().saturating_sub(p + 1))
        .map(|i| values[i + 1..=i + p].iter().sum::<f64>() / p as f64);
    let (a, b) = (middle(t0), middle(t1));
    values
        .iter()
        .copied()
        .chain(greville)
        .map(|t| ((t - a) / (b - a), t))
        .filter(|(f, _)| *f > 0.0 && *f < 1.0)
        .collect()
}

/// **The spline chart's incidence test of one point**: [`spline_incidence_as`]
/// at the one sample, walked once.
///
/// # Errors
///
/// As [`spline_incidence_as`].
pub(super) fn spline_point_incidence_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    chart: &NurbsSurface<T>,
    point: Point3<T>,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    read_samples_as(
        name,
        &chart.value_view(),
        core::iter::once(point.map(Real::without_tangent)),
        band,
    )
}

/// Each sample's walk over the chart's cells, cut once: `Off` at the
/// first sample shown off, else in band at the first sample read there,
/// else unsettled at the first sample not shown on, else `On`.
fn read_samples_as<N: geom_core::decision::Names, T: Decide<Value = T>>(
    name: N,
    chart: &NurbsSurface<T>,
    samples: impl Iterator<Item = Point3<T>>,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    let Some(net) = Net::of(chart, band) else {
        return Err(incidence_unsettled(unreadable(band)));
    };
    let mut pending: Option<Indeterminate> = None;
    let mut in_band: Option<Indeterminate> = None;
    let mut hint = None;
    for sample in samples {
        match net.read_from(sample, band, Some(&mut hint)) {
            Read::On => {}
            Read::Off(floor) => match decide_reported(name, Margin::of(floor), band) {
                Ok(Decided {
                    sign: Sign::Positive,
                    margin,
                    ..
                }) => return Ok(Incidence::Off(margin)),
                Ok(_) => unreachable!(
                    "spline_incidence: the least of floors each decided past the band is past it"
                ),
                Err(cause) => keep(&mut pending, N::erase(cause)),
            },
            Read::InBand(cause) => keep(&mut in_band, cause),
            Read::Unsettled(cause) => keep(&mut pending, cause),
        }
    }
    match (in_band, pending) {
        (Some(cause), _) => Err(incidence_escalated(cause)),
        (None, Some(cause)) => Err(incidence_unsettled(cause)),
        (None, None) => Ok(Incidence::On),
    }
}

/// The first unsettled decision is the one reported.
fn keep(pending: &mut Option<Indeterminate>, cause: Indeterminate) {
    if pending.is_none() {
        *pending = Some(cause);
    }
}

/// The escalation of a floor that could not be read at all: the poison,
/// decided.
pub(super) fn unreadable(band: Band) -> Indeterminate {
    match decide(SplineChartRead::Hull, Margin::of(f64::NAN), band) {
        Err(cause) => cause.erased(),
        Ok(_) => unreachable!("unreadable: the poison decides no sign"),
    }
}

/// What one sample's walk found.
#[derive(Debug)]
enum Read<T> {
    /// The chart's point at a kept cell's centre was decided within the
    /// zero band of it.
    On,
    /// Every cell cleared it: the least of their floors.
    Off(T),
    /// In band of it: a point of the chart was read in the band of it, and
    /// every cell's floor past the band's zero, with the point's reading.
    InBand(Indeterminate),
    /// Neither, with the cause: the walk stopped at a cap or a poison with a
    /// cell kept, or no point of the chart was read wholly in the band.
    Unsettled(Indeterminate),
}

/// **The chart's Bézier cells** and what the walk reads them at.
struct Net<'a, T: Real> {
    chart: &'a NurbsSurface<T>,
    /// The middle of the net's box, the origin the cells are held about.
    centre: Vec3<T>,
    cells: Vec<Cell<T>>,
    pu: usize,
    pv: usize,
    /// The halvings a walk may make ([`depth_cap`]).
    depth: usize,
    /// The parameter rectangle the cells cover, `[u0, u1, v0, v1]`, shrunk
    /// so a computed parameter's rounding stays inside it ([`Net::foot`]);
    /// `None` where it is too narrow to ([`inside`]).
    domain: Option<[f64; 4]>,
    /// The chart on its brackets' middles, which the foot's iteration
    /// reads: it decides nothing, so it need not be the scalar's.
    shadow: NurbsSurface<f64>,
}

/// A homogeneous control point, `[w·x, w·y, w·z, w]` about the centre.
pub(crate) type Control<T> = [T; 4];

/// One Bézier cell: its parameter rectangle `[u0, u1] × [v0, v1]`, its
/// control net row-major in `u`, and how many times it was halved.
#[derive(Clone)]
pub(crate) struct Cell<T> {
    pub(crate) rect: [f64; 4],
    pub(crate) net: Vec<Control<T>>,
    pub(crate) depth: usize,
}

/// A cell in the walk's queue, the nearest box (read on the brackets'
/// middles, which order the walk and decide nothing) first, then the
/// nearest corner (among boxes that all hold the sample, a point of the
/// chart near it), then the deepest, then the order it was queued in
/// (D9).
struct Queued<T> {
    key: (f64, f64),
    seq: usize,
    cell: Cell<T>,
}

impl<T> PartialEq for Queued<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == core::cmp::Ordering::Equal
    }
}

impl<T> Eq for Queued<T> {}

impl<T> PartialOrd for Queued<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Queued<T> {
    /// Reversed, so the max-heap pops the nearest first.
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        other
            .key
            .0
            .total_cmp(&self.key.0)
            .then_with(|| other.key.1.total_cmp(&self.key.1))
            .then_with(|| self.cell.depth.cmp(&other.cell.depth))
            .then_with(|| other.seq.cmp(&self.seq))
    }
}

/// **One blend `x + (y − x)·t`** of two homogeneous control points,
/// each channel by the kernel's one step
/// ([`SpanLocate::homogeneous_step`]).
fn blend<T: SpanLocate>(x: Control<T>, y: Control<T>, t: T) -> Control<T> {
    core::array::from_fn(|c| T::homogeneous_step(x[c], y[c], t))
}

/// **The point the walk reads the chart about**, the middle of its
/// control box: a place. The chart and each sample are both read less it,
/// so the distances between them are the same about any.
fn read_about<T: Real>(lo: [f64; 3], hi: [f64; 3]) -> Vec3<T> {
    let at = |k: usize| T::from_place(geom_core::bracket_mid((lo[k], hi[k])));
    Vec3::new(at(0), at(1), at(2))
}

impl<'a, T: Decide<Value = T>> Net<'a, T> {
    fn of(chart: &'a NurbsSurface<T>, band: Band) -> Option<Self> {
        let (lo, hi) = shadow_box(chart.control());
        let centre = read_about(lo, hi);
        let Cut { cells, pu, pv } = Cut::of(chart, centre)?;
        let (ku, kv) = (chart.knot_values_u(), chart.knot_values_v());
        let (bu, bv) = (ku.breakpoint_values()?, kv.breakpoint_values()?);
        let (cu, cv) = (bu.len() - 1, bv.len() - 1);
        Some(Self {
            chart,
            centre,
            cells,
            pu,
            pv,
            depth: depth_cap(lo, hi, band),
            domain: inside(bu[0], bu[cu], bv[0], bv[cv]),
            shadow: geom_core::scalar_map::Reads::bracket_middles(chart),
        })
    }

    /// **One sample's walk** (module docs), nearest box first, so a
    /// sample on the chart dives to its cell rather than walking every
    /// cell beside it to the cap.
    ///
    /// A point of the chart read in band of the sample shows it within
    /// the band, so not off it. Past that, only a cell whose floor reads
    /// within the zero band can hold a point within the zero band of the
    /// sample, a floor bounding every point of its cell and so of every
    /// cell cut from it: a cell whose floor reads past the zero band is
    /// dropped unread. A sample in band of the chart is so left with no
    /// cell once its cells are small enough that their floors pass the
    /// zero band.
    ///
    /// Before the walk, the chart's point at the sample's foot
    /// ([`Net::foot`], from `hint`, the last sample's, or the nearest
    /// cell's centre) is read as a kept cell's centre is: within the zero
    /// band the sample is on the chart, and in band it is not off it, so
    /// the walk drops every cell whose floor passes the zero band from its
    /// first visit.
    /// `hint` is `None` for the walk alone (its rows read it so).
    fn read_from(
        &self,
        q: Point3<T>,
        band: Band,
        mut hint: Option<&mut Option<(f64, f64)>>,
    ) -> Read<T> {
        let moved = q - self.centre;
        let key_q = [moved.x, moved.y, moved.z].map(middle);
        let mut foot_cause = None;
        if let Some(hint) = hint.as_deref_mut() {
            // The last sample's foot, or the nearest cell's centre.
            let start = hint.or_else(|| {
                self.cells
                    .iter()
                    .map(|cell| (box_key(cell, key_q, self.pu, self.pv), cell))
                    .min_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
                    .map(|(_, cell)| {
                        let [u0, u1, v0, v1] = cell.rect;
                        (geom::bracket_mid((u0, u1)), geom::bracket_mid((v0, v1)))
                    })
            });
            if let Some(at) = start.and_then(|start| self.foot(q, start)) {
                let distance = (self.chart.eval_at(at.0, at.1) - q).norm();
                match decide(SplineChartRead::Foot, Margin::of(distance), band) {
                    Ok(Sign::Zero) => {
                        *hint = Some(at);
                        return Read::On;
                    }
                    Ok(_) => {}
                    // The cell that holds this foot never clears, so no walk
                    // shows the sample off.
                    Err(cause) if self.middles_meet(at, q, band) => {
                        return Read::Unsettled(cause.erased());
                    }
                    Err(cause) => foot_cause = Some(cause),
                }
            }
        }
        // Best first, not depth first: a queue keyed on each cell's
        // nearness to the sample, so this walk is not
        // `geom_core::bisect`'s, whose order is depth first.
        let mut seq = 0usize;
        let mut queue = std::collections::BinaryHeap::new();
        let mut push = |queue: &mut std::collections::BinaryHeap<Queued<T>>, cell: Cell<T>| {
            seq += 1;
            let key = box_key(&cell, key_q, self.pu, self.pv);
            queue.push(Queued { key, seq, cell });
        };
        for cell in &self.cells {
            push(&mut queue, cell.clone());
        }
        // The least floor over the cells that cleared and over the kept
        // ones, and the least distance of a point past the zero band.
        let (mut floor, mut kept, mut foot) = (None, None, None);
        let mut pending: Option<Indeterminate> =
            foot_cause.map(geom_core::decision::Escalation::erased);
        let mut near = pending.is_some();
        // A point of the chart read wholly in the band of the sample.
        let mut within = pending.filter(Indeterminate::in_band);
        let mut unsettled = false;
        // A cell was kept past its reading: a cap, or a poison.
        let mut stopped = false;
        let mut visits = 0usize;
        #[cfg(test)]
        let mut cut_short = 0usize;
        let least = |acc: Option<T>, x: T| Some(acc.map_or(x, |a| a.min(x)));
        let search = geom_core::work::Search::open();
        while let Some(Queued { cell, .. }) = queue.pop() {
            search.round();
            let gap = self.floor(&cell, moved);
            match decide(SplineChartRead::Hull, Margin::of(gap), band) {
                Ok(Sign::Positive) => {
                    floor = least(floor, gap);
                    continue;
                }
                Ok(Sign::Zero) => kept = least(kept, gap),
                Ok(Sign::Negative) => unreachable!("read: a floor is a distance"),
                Err(cause) => {
                    keep(&mut pending, cause.erased());
                    if near && past_zero(gap, band) {
                        unsettled = true;
                        continue;
                    }
                }
            }
            visits += 1;
            #[cfg(test)]
            if near && super::mutants::spline_on_cut_short() {
                cut_short += 1;
                if cut_short > 4 {
                    (unsettled, stopped) = (true, true);
                    break;
                }
            }
            if visits > CELL_VISITS {
                (unsettled, stopped) = (true, true);
                break;
            }
            let [u0, u1, v0, v1] = cell.rect;
            let centre = self
                .chart
                .eval_at(geom::bracket_mid((u0, u1)), geom::bracket_mid((v0, v1)));
            let distance = (centre - q).norm();

            match decide(SplineChartRead::Foot, Margin::of(distance), band) {
                Ok(Sign::Zero) => {
                    if let Some(hint) = hint.as_deref_mut() {
                        *hint = Some((geom::bracket_mid((u0, u1)), geom::bracket_mid((v0, v1))));
                    }
                    return Read::On;
                }
                Ok(_) => foot = least(foot, distance),
                Err(cause) => {
                    let cause = cause.erased();
                    keep(&mut pending, cause);
                    if within.is_none() && cause.in_band() {
                        within = Some(cause);
                    }
                    near = true;
                }
            }
            // A poisoned floor or point is not cured by halving, since
            // the poison is in the net or the sample: the cell is a leaf.
            if cell.depth >= self.depth || gap.is_poison() || distance.is_poison() {
                (unsettled, stopped) = (true, true);
                continue;
            }
            let (a, b) = cell.split(self.pu, self.pv, cell.longer_along_u(self.pu, self.pv));
            push(&mut queue, a);
            push(&mut queue, b);
        }
        if !unsettled {
            return match floor {
                Some(floor) => Read::Off(floor),
                None => Read::Unsettled(unreadable(band)),
            };
        }
        if let (false, Some(point)) = (stopped, within) {
            return Read::InBand(pending.filter(Indeterminate::in_band).unwrap_or(point));
        }
        Read::Unsettled(pending.unwrap_or_else(|| match (kept, foot) {
            (Some(kept), Some(foot)) => match (
                decide_reported(SplineChartRead::Hull, Margin::of(kept), band),
                decide_reported(SplineChartRead::Foot, Margin::of(foot), band),
            ) {
                (Ok(lower), Ok(upper)) => {
                    straddle(SplineChartRead::Straddle, lower, upper, band).erased()
                }
                (Err(cause), _) | (_, Err(cause)) => cause.erased(),
            },
            _ => unreadable(band),
        }))
    }

    /// Whether the brackets' middles put the chart's point at `at` within
    /// the band's zero of the sample (module docs, *A foot the middles
    /// stand on*).
    fn middles_meet(&self, at: (f64, f64), q: Point3<T>, band: Band) -> bool {
        #[cfg(test)]
        if super::mutants::spline_walk_past_a_met_foot() {
            return false;
        }
        (self.shadow.eval_at(at.0, at.1) - q.map(middle)).norm() <= band.zero()
    }

    /// [`Net::read_from`] by the walk alone, with no foot.
    #[cfg(test)]
    fn read(&self, q: Point3<T>, band: Band) -> Read<T> {
        self.read_from(q, band, None)
    }

    /// **The sample's foot on the chart**: Gauss–Newton on `|S(u, v) − q|²`
    /// from `start`, on the chart's `f64` shadow, held in [`Net::domain`]. It
    /// decides nothing: any parameter of the domain gives a point of the
    /// chart, whose distance from the sample bounds the sample's from
    /// above. `None` where the iteration leaves the reals.
    fn foot(&self, q: Point3<T>, start: (f64, f64)) -> Option<(f64, f64)> {
        // work-bound: cap — the sample is left to the cell walk, which decides the same incidence
        const STEPS: usize = 12;
        let [u0, u1, v0, v1] = self.domain?;
        let q = [middle(q.x), middle(q.y), middle(q.z)];
        let tiny = 1e-12 * (u1 - u0).max(v1 - v0);
        let (mut u, mut v) = (start.0.clamp(u0, u1), start.1.clamp(v0, v1));
        for _ in 0..STEPS {
            let jet = self.shadow.ders(u, v);
            let (su, sv) = (jet.du.to_array(), jet.dv.to_array());
            let p = jet.point.to_array();
            let r = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let (a, b, c) = (dot(su, su), dot(su, sv), dot(sv, sv));
            let (g, h) = (dot(r, su), dot(r, sv));
            let det = a * c - b.powi(2);
            if !(det.is_finite() && det > 0.0) {
                return Some((u, v));
            }
            let (du, dv) = ((c * g - b * h) / det, (a * h - b * g) / det);
            let (nu, nv) = ((u - du).clamp(u0, u1), (v - dv).clamp(v0, v1));
            if !(nu.is_finite() && nv.is_finite()) {
                return None;
            }
            let step = (nu - u).abs().max((nv - v).abs());
            (u, v) = (nu, nv);
            if step <= tiny {
                break;
            }
        }
        Some((u, v))
    }

    /// **The cell's floor against the moved sample `q`** (module docs,
    /// *The bound*): the largest of its distances to the control points'
    /// box and two slabs.
    /// The poison where a weight is not shown positive.
    fn floor(&self, cell: &Cell<T>, q: Point3<T>) -> T {
        if !cell.net.iter().all(|h| h[3].structure_positive()) {
            return T::from_f64(f64::NAN);
        }
        let points: Vec<Point3<T>> = cell.net.iter().map(|h| point(*h)).collect();
        #[cfg(test)]
        if super::mutants::spline_floor_net() {
            return points
                .iter()
                .map(|p| (*p - q).norm())
                .reduce(T::min)
                .unwrap_or_else(|| T::from_f64(f64::NAN));
        }
        slab_normals(&points, self.pu, self.pv)
            .into_iter()
            .filter_map(|n| slab_gap(&points, n, q))
            .fold(box_gap(&points, q), T::max)
    }
}

/// Whether an in-band floor is shown past the band's zero, so its cell
/// holds no point within the zero band of the sample: an exact order
/// ([`geom_core::k_stats::prove`]), since an enclosure straddling the
/// zero is in band too and may hold such a point. Not a reading of the
/// gap against the band: it is asked only where that reading
/// ([`decide`] at `band`) refused, and the band would refuse it again.
fn past_zero<T: Decide>(gap: T, band: Band) -> bool {
    matches!(
        geom_core::k_stats::prove(
            SplineChartRead::Hull,
            Margin::of(gap - band.zero_width().at::<T>())
        ),
        Ok(Sign::Positive)
    )
}

/// Where [`Cell::split_at`] cuts a cell's range: a literal fraction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Fraction {
    /// At its middle.
    Half,
    /// Three eighths along it: off every dyadic cut a halving makes.
    ThreeEighths,
    /// At this fraction of it, strictly between 0 and 1.
    At(f64),
}

/// **A chart's Bézier cut** ([`Cut::of`]): its cells, ascending in `u`
/// then `v`, and its degrees.
pub(crate) struct Cut<T> {
    pub(crate) cells: Vec<Cell<T>>,
    pub(crate) pu: usize,
    pub(crate) pv: usize,
}

impl<T: Decide> Cut<T> {
    /// **The chart's net cut to its Bézier cells**, each held about
    /// `centre` in homogeneous form and refined to full multiplicity at
    /// every break ([`refined`]: along `v`, one row per `u` index, then
    /// along `u`, one row per refined `v` index). `None` where the
    /// decomposition does not run.
    pub(crate) fn of(chart: &NurbsSurface<T>, centre: Vec3<T>) -> Option<Self> {
        let (ku, kv) = (chart.knot_values_u(), chart.knot_values_v());
        let (pu, pv) = (ku.degree(), kv.degree());
        let (nu, nv) = chart.control_counts();
        if pu == 0 || pv == 0 || nu == 0 || nv == 0 {
            return None;
        }
        let (control, weights) = (chart.control(), chart.held_weights());
        // Moved about the centre and out to homogeneous form.
        let homogeneous = |k: usize| -> Control<T> {
            let (p, w) = (control[k], weights[k]);
            let at = |x: T, c: T| (x - c) * w;
            [at(p.x, centre.x), at(p.y, centre.y), at(p.z, centre.z), w]
        };
        let rows: Vec<Vec<Control<T>>> = (0..nu)
            .map(|i| {
                let row = (0..nv).map(|j| homogeneous(i * nv + j)).collect();
                refined(kv, row)
            })
            .collect::<Option<_>>()?;
        let nv = rows.first()?.len();
        let columns: Vec<Vec<Control<T>>> = (0..nv)
            .map(|j| refined(ku, rows.iter().map(|r| r[j]).collect()))
            .collect::<Option<_>>()?;
        let nu = columns.first()?.len();
        let (bu, bv) = (ku.breakpoint_values()?, kv.breakpoint_values()?);
        let (cu, cv) = (bu.len() - 1, bv.len() - 1);
        if nu != cu * pu + 1 || nv != cv * pv + 1 {
            return None;
        }
        let mut cells = Vec::with_capacity(cu * cv);
        for i in 0..cu {
            for j in 0..cv {
                let mut net = Vec::with_capacity((pu + 1) * (pv + 1));
                for a in 0..=pu {
                    for b in 0..=pv {
                        net.push(columns[j * pv + b][i * pu + a]);
                    }
                }
                cells.push(Cell {
                    rect: [bu[i], bu[i + 1], bv[j], bv[j + 1]],
                    net,
                    depth: 0,
                });
            }
        }
        Some(Self { cells, pu, pv })
    }
}

impl<T: Decide> Cell<T> {
    /// **One cell of a chart's cut ([`Cut::of`]), without the rest**: the
    /// one between the `i`-th breakpoint along `u` and the next, and the
    /// `j`-th along `v` and the next. Its control points are the polar
    /// form's values at the cell's own knots. `None` where the chart
    /// has no such cell, or a knot has no value.
    pub(crate) fn of_chart(
        chart: &NurbsSurface<T>,
        centre: Vec3<T>,
        (i, j): (usize, usize),
    ) -> Option<Self> {
        let (ku, kv) = (chart.knot_values_u(), chart.knot_values_v());
        let (pu, pv) = (ku.degree(), kv.degree());
        let (_, nv) = chart.control_counts();
        let (u, v) = (piece(ku, i)?, piece(kv, j)?);
        let homogeneous = |a: usize, b: usize| -> Option<Control<T>> {
            let k = a * nv + b;
            let (p, w) = (*chart.control().get(k)?, *chart.held_weights().get(k)?);
            let at = |x: T, c: T| (x - c) * w;
            Some([at(p.x, centre.x), at(p.y, centre.y), at(p.z, centre.z), w])
        };
        let rows: Vec<Vec<Control<T>>> = (0..=pu)
            .map(|a| {
                let row = (0..=pv).map(|b| homogeneous(u.0 + a, v.0 + b));
                piece_row(kv, v, &row.collect::<Option<Vec<_>>>()?)
            })
            .collect::<Option<_>>()?;
        let mut net = vec![[T::zero(); 4]; (pu + 1) * (pv + 1)];
        for b in 0..=pv {
            let column: Vec<Control<T>> = rows.iter().map(|r| r[b]).collect();
            for (a, h) in piece_row(ku, u, &column)?.into_iter().enumerate() {
                net[a * (pv + 1) + b] = h;
            }
        }
        let ends = |(a, b): (T, T)| (a.value_channel(), b.value_channel());
        let ((u0, u1), (v0, v1)) = (ends(u.1), ends(v.1));
        let sound = pu > 0 && pv > 0 && u0 < u1 && v0 < v1 && net.iter().all(|h| !h[3].is_poison());
        sound.then_some(Self {
            rect: [u0, u1, v0, v1],
            net,
            depth: 0,
        })
    }

    /// Whether the cell is longer along `u` than along `v` ([`Self::ways`]).
    /// A cell is halved across its longer way, so a way along which it does
    /// not move (a degree-one span between equal rows of equal weights) is
    /// never cut.
    pub(crate) fn longer_along_u(&self, pu: usize, pv: usize) -> bool {
        let [along_u, along_v] = self.ways(pu, pv, [0.0; 3]);
        along_v.partial_cmp(&along_u) != Some(core::cmp::Ordering::Greater)
    }

    /// How far the cell moves along `u` and along `v`, seen along the unit
    /// direction `d` (from everywhere at zero): each way, the longest polyline
    /// of control points or chord between corners (points of the chart, which
    /// a rational row of equal points but other weights moves), on the
    /// brackets' middles.
    pub(crate) fn ways(&self, pu: usize, pv: usize, d: [f64; 3]) -> [f64; 2] {
        let at = |i: usize, j: usize| {
            let h = self.net[i * (pv + 1) + j];
            let w = middle(h[3]);
            [0, 1, 2].map(|k| middle(h[k]) / w)
        };
        let gap = |a: [f64; 3], b: [f64; 3]| {
            let by = [0, 1, 2].map(|k| b[k] - a[k]);
            let along: f64 = (0..3).map(|k| by[k] * d[k]).sum();
            (0..3)
                .map(|k| (by[k] - along * d[k]).powi(2))
                .sum::<f64>()
                .sqrt()
        };
        let along_u = (0..=pv)
            .map(|j| (0..pu).map(|i| gap(at(i, j), at(i + 1, j))).sum::<f64>())
            .fold(0.0, f64::max)
            .max(gap(at(0, 0), at(pu, 0)).max(gap(at(0, pv), at(pu, pv))));
        let along_v = (0..=pu)
            .map(|i| (0..pv).map(|j| gap(at(i, j), at(i, j + 1))).sum::<f64>())
            .fold(0.0, f64::max)
            .max(gap(at(0, 0), at(0, pv)).max(gap(at(pu, 0), at(pu, pv))));
        [along_u, along_v]
    }

    /// The cell split at the middle of its `u` range (`along_u`) or its
    /// `v` range, by de Casteljau on each row.
    pub(crate) fn split(&self, pu: usize, pv: usize, along_u: bool) -> (Self, Self) {
        self.split_at(pu, pv, along_u, Fraction::Half)
    }

    /// The cell split at `at` of its `u` range (`along_u`) or its `v`
    /// range, by de Casteljau on each row.
    pub(crate) fn split_at(
        &self,
        pu: usize,
        pv: usize,
        along_u: bool,
        fraction: Fraction,
    ) -> (Self, Self) {
        let (n, m) = if along_u { (pu, pv) } else { (pv, pu) };
        let at_index = |i: usize, k: usize| {
            if along_u {
                i * (pv + 1) + k
            } else {
                k * (pv + 1) + i
            }
        };
        let (s, t) = match fraction {
            Fraction::Half => (0.5, T::from_f64(0.5)),
            Fraction::ThreeEighths => (0.375, T::from_f64(0.375)),
            // The cut point is a place: the step to the scalar is this
            // evaluator's own.
            Fraction::At(r) => (r, T::from_place(r)),
        };
        let mut left = self.net.clone();
        let mut right = self.net.clone();
        for k in 0..=m {
            let mut row: Vec<Control<T>> = (0..=n).map(|i| self.net[at_index(i, k)]).collect();
            for level in 0..=n {
                left[at_index(level, k)] = row[0];
                right[at_index(n - level, k)] = row[n - level];
                for i in 0..n - level {
                    row[i] = blend(row[i], row[i + 1], t);
                }
            }
        }
        let [u0, u1, v0, v1] = self.rect;
        let cut = |(a, b): (f64, f64)| match fraction {
            Fraction::Half => geom::bracket_mid((a, b)),
            Fraction::ThreeEighths | Fraction::At(_) => a + (b - a) * s,
        };
        let (rect_left, rect_right) = if along_u {
            let mid = cut((u0, u1));
            ([u0, mid, v0, v1], [mid, u1, v0, v1])
        } else {
            let mid = cut((v0, v1));
            ([u0, u1, v0, mid], [u0, u1, mid, v1])
        };
        let depth = self.depth + 1;
        (
            Self {
                rect: rect_left,
                net: left,
                depth,
            },
            Self {
                rect: rect_right,
                net: right,
                depth,
            },
        )
    }
}

impl<T: Decide> Cell<T> {
    /// **The cell restricted to `rect`**, a rectangle inside its own:
    /// each side cut where it falls short of the cell's.
    ///
    /// Not `geom_core::spline::blossom::split_restrict`, which restricts
    /// one row of `Interval` coefficients and is that crate's own: this
    /// restricts a homogeneous tensor net at the scalar `T`, by the same
    /// de Casteljau splits the walk halves with ([`Self::split_at`]).
    pub(crate) fn restricted(&self, pu: usize, pv: usize, rect: [f64; 4]) -> Self {
        let mut cell = self.clone();
        for along_u in [true, false] {
            let at = if along_u { 0 } else { 2 };
            let (r0, r1) = (cell.rect[at], cell.rect[at + 1]);
            let (w0, w1) = (rect[at], rect[at + 1]);
            if w0 > r0 {
                cell = cell
                    .split_at(pu, pv, along_u, Fraction::At((w0 - r0) / (r1 - r0)))
                    .1;
            }
            let (r0, r1) = (cell.rect[at], cell.rect[at + 1]);
            if w1 < r1 {
                cell = cell
                    .split_at(pu, pv, along_u, Fraction::At((w1 - r0) / (r1 - r0)))
                    .0;
            }
        }
        cell.rect = rect;
        cell.depth = self.depth;
        cell
    }
}

/// The box of the control points, on their brackets' middles. A NaN
/// coordinate drops out of the fold, which only places the centre and the
/// depth cap: the net keeps the NaN, so every floor read off it is the
/// poison.
fn shadow_box<T: SpanLocate>(control: &[Point3<T>]) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in control {
        for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
            let x = middle(x);
            lo[k] = lo[k].min(x);
            hi[k] = hi[k].max(x);
        }
    }
    (lo, hi)
}

/// The rectangle `[u0, u1] × [v0, v1]` shrunk by two representable
/// steps at each side, so a parameter held in it and computed into the
/// scalar ([`Real::from_computed`], which widens it by at most a step)
/// stays on the patch. `None` where a side is too narrow to shrink: the
/// foot is not read there.
fn inside(u0: f64, u1: f64, v0: f64, v1: f64) -> Option<[f64; 4]> {
    let shrink = |lo: f64, hi: f64| {
        let (a, b) = (lo.next_up().next_up(), hi.next_down().next_down());
        (a < b).then_some((a, b))
    };
    let ((a, b), (c, d)) = (shrink(u0, u1)?, shrink(v0, v1)?);
    Some([a, b, c, d])
}

/// The middle of a value's bracket, the walk's order. NaN for the
/// poison.
fn middle<T: SpanLocate>(x: T) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// The squared gap from the sample to the cell's box and its squared
/// distance from the nearest of the cell's four corners, points of the
/// chart, on the brackets' middles: the walk's order. NaN orders last.
fn box_key<T: SpanLocate>(cell: &Cell<T>, q: [f64; 3], pu: usize, pv: usize) -> (f64, f64) {
    let at = |h: &Control<T>| {
        let w = middle(h[3]);
        [0, 1, 2].map(|k| middle(h[k]) / w)
    };
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for control in &cell.net {
        let p = at(control);
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let gap = (0..3)
        .map(|k| (lo[k] - q[k]).max(q[k] - hi[k]).max(0.0).powi(2))
        .sum::<f64>();
    let corner = [(0, 0), (0, pv), (pu, 0), (pu, pv)]
        .map(|(a, b)| {
            let p = at(&cell.net[a * (pv + 1) + b]);
            (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>()
        })
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    let last = |d: f64| if d.is_nan() { f64::INFINITY } else { d };
    (last(gap), last(corner))
}

/// **A homogeneous row refined to a Bézier cut along `knots`**: every
/// interior knot raised to the degree by Boehm's insertion, each ratio
/// formed from the held knots and each step a [`blend`], so an enclosure
/// holds the exact refined row. On point knots the insertions run in place
/// ([`refine_in_place`]); knots wider than a point take the kernel's
/// insertion plans ([`geom_core::spline::plan_inputs::refine_plan`])
/// applied in the scalar
/// ([`geom_core::spline::CurvePlan::apply_homogeneous`]). Not
/// [`geom_core::spline::RingRefinement`]: it refines one `Interval`
/// channel ([`geom_core::spline::CurvePlan::apply_certified`]), and this
/// cut runs at every scalar.
/// `None` where a knot has no value or an insertion refuses.
pub(crate) fn refined<T: Decide>(
    knots: &Knots<T>,
    row: Vec<Control<T>>,
) -> Option<Vec<Control<T>>> {
    let p = knots.degree();
    let runs: Vec<(T, usize)> = knots.runs().collect();
    let mut add = Vec::new();
    for &(value, m) in runs.iter().skip(1).take(runs.len().saturating_sub(2)) {
        let x = value.value_channel();
        if m > p || x.is_nan() {
            return None;
        }
        add.extend(core::iter::repeat_n(x, p - m));
    }
    if add.is_empty() {
        return Some(row);
    }
    let poison: Control<T> = [T::from_f64(f64::NAN); 4];
    let unread = |row: Vec<Control<T>>| (row.iter().all(|h| !h[3].is_poison())).then_some(row);
    // Every knot an insertion meets is one of the held breakpoints.
    let none = |_: f64| T::from_f64(f64::NAN);
    if let Some(row) = refine_in_place(knots, &row, &add, &none, |x, y, t| blend(x, y, t)).ok()? {
        return unread(row);
    }
    let held = Held::of(&runs);
    let fresh = |v: f64| held.at(v);
    let unit = geom_core::spline::Weights::new(vec![T::one(); row.len()]).ok()?;
    let plans = geom_core::spline::plan_inputs::refine_plan(knots, &unit, &add).ok()?;
    let mut values: Vec<T> = knots.values().to_vec();
    // The `f64` knots `values` was read from through `held`, once it has been.
    let mut read: &[f64] = &[];
    let mut row = row;
    for plan in &plans {
        let pairs: Vec<(Control<T>, T)> = row.iter().map(|c| (*c, c[3])).collect();
        row = plan
            .apply_homogeneous(&values, &pairs, ((poison, poison[3]), &fresh), |x, y, t| {
                blend(x, y, t)
            })
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        let next = plan.knots().knots();
        values = held.carried(read, &values, next);
        read = next;
    }
    unread(row)
}

/// A spline's `i`-th nonempty piece: the index of its first pole, and the
/// two knots that it stands between.
fn piece<T: Decide>(knots: &Knots<T>, i: usize) -> Option<(usize, (T, T))> {
    // The last knot of the breakpoint's run starts the piece.
    let next: usize = knots.runs().take(i + 1).map(|(_, m)| m).sum();
    let first = next.checked_sub(knots.degree() + 1)?;
    let ends = (*knots.values().get(next - 1)?, *knots.values().get(next)?);
    Some((first, ends))
}

/// The control points of that piece as a Bézier curve, from its own
/// `poles` ([`geom_core::spline::pieces::span_row`], channel by channel).
fn piece_row<T: Decide>(
    knots: &Knots<T>,
    (first, ends): (usize, (T, T)),
    poles: &[Control<T>],
) -> Option<Vec<Control<T>>> {
    let channels: Vec<Vec<T>> = (0..4)
        .map(|c| {
            let row: Vec<T> = poles.iter().map(|h| h[c]).collect();
            geom_core::spline::pieces::span_row(&row, knots.values(), first, ends)
        })
        .collect::<Option<_>>()?;
    Some(
        (0..poles.len())
            .map(|k| core::array::from_fn(|c| channels[c][k]))
            .collect(),
    )
}

/// **The held breakpoint for a knot's `f64` value**: the first run, in
/// the order given, whose value channel equals it (`==`, so the two
/// zeros are one value and NaN is none), or NaN where there is none.
struct Held<T> {
    /// The runs that have a value channel, ordered by it; equal channels
    /// keep the order they were given in.
    by_channel: Vec<(f64, T)>,
}

impl<T: SpanLocate> Held<T> {
    fn of(runs: &[(T, usize)]) -> Self {
        // `+ 0.0` reads both zeros as the positive one, so the total
        // order agrees with `==` on what is kept.
        let mut by_channel: Vec<(f64, T)> = runs
            .iter()
            .map(|&(value, _)| (value.value_channel() + 0.0, value))
            .filter(|(channel, _)| !channel.is_nan())
            .collect();
        by_channel.sort_by(|x, y| x.0.total_cmp(&y.0));
        Self { by_channel }
    }

    fn at(&self, v: f64) -> T {
        let v = v + 0.0;
        let first = self
            .by_channel
            .partition_point(|(channel, _)| channel.total_cmp(&v).is_lt());
        #[cfg(test)]
        if super::mutants::spline_refine_neighbour_run() {
            return self.by_channel.get(first + 1).map_or(T::zero(), |x| x.1);
        }
        match self.by_channel.get(first) {
            Some(&(channel, value)) if channel == v => value,
            _ => T::from_f64(f64::NAN),
        }
    }

    /// [`Self::at`] of every knot of `next`, where `values` is
    /// [`Self::at`] of every knot of `read`: a knot the two vectors share
    /// in order, bit for bit, keeps the value it has, and any other is
    /// looked up.
    fn carried(&self, read: &[f64], values: &[T], next: &[f64]) -> Vec<T> {
        let mut kept = read.iter().zip(values).peekable();
        next.iter()
            .map(|&v| match kept.peek() {
                Some(&(&was, &value)) if was.to_bits() == v.to_bits() => {
                    kept.next();
                    value
                }
                _ => self.at(v),
            })
            .collect()
    }
}

/// [`refined`] with each knot's held value found by a scan of the runs
/// and every knot re-read after every plan: the spelling [`refined`]'s
/// answers are held to.
#[cfg(test)]
pub(crate) fn refined_by_scan<T: Decide>(
    knots: &Knots<T>,
    row: Vec<Control<T>>,
) -> Option<Vec<Control<T>>> {
    let p = knots.degree();
    let runs: Vec<(T, usize)> = knots.runs().collect();
    let mut add = Vec::new();
    for &(value, m) in runs.iter().skip(1).take(runs.len().saturating_sub(2)) {
        let x = value.value_channel();
        if m > p || x.is_nan() {
            return None;
        }
        add.extend(core::iter::repeat_n(x, p - m));
    }
    if add.is_empty() {
        return Some(row);
    }
    // Every knot an insertion meets is one of the held breakpoints.
    let held = |v: f64| {
        runs.iter()
            .find(|(value, _)| value.value_channel() == v)
            .map_or_else(|| T::from_f64(f64::NAN), |(value, _)| *value)
    };
    let unit = geom_core::spline::Weights::new(vec![T::one(); row.len()]).ok()?;
    let plans = geom_core::spline::plan_inputs::refine_plan(knots, &unit, &add).ok()?;
    let mut values: Vec<T> = knots.values().to_vec();
    let poison: Control<T> = [T::from_f64(f64::NAN); 4];
    let mut row = row;
    for plan in &plans {
        let pairs: Vec<(Control<T>, T)> = row.iter().map(|c| (*c, c[3])).collect();
        row = plan
            .apply_homogeneous(&values, &pairs, ((poison, poison[3]), &held), |x, y, t| {
                blend(x, y, t)
            })
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        values = plan.knots().knots().iter().map(|&v| held(v)).collect();
    }
    (row.iter().all(|h| !h[3].is_poison())).then_some(row)
}

/// A homogeneous control point out of homogeneous form.
fn point<T: Real>(h: [T; 4]) -> Point3<T> {
    Point3::new(h[0] / h[3], h[1] / h[3], h[2] / h[3])
}

/// The distance from `q` to the box of `points`, which holds their
/// hull.
fn box_gap<T: Real>(points: &[Point3<T>], q: Point3<T>) -> T {
    let Some((&first, rest)) = points.split_first() else {
        return T::from_f64(f64::NAN);
    };
    let (mut lo, mut hi) = (first, first);
    for p in rest {
        lo = Point3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Point3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    let axis = |lo: T, hi: T, x: T| (lo - x).max(x - hi).max(T::zero());
    (axis(lo.x, hi.x, q.x).powi(2) + axis(lo.y, hi.y, q.y).powi(2) + axis(lo.z, hi.z, q.z).powi(2))
        .sqrt()
}

/// The directions a cell's slabs are normal to (module docs, *The
/// bound*): the cross product of the net's corner diagonals, and the
/// direction square to it and to the longer diagonal, chosen on the
/// brackets' middles.
fn slab_normals<T: SpanLocate>(points: &[Point3<T>], pu: usize, pv: usize) -> [Vec3<T>; 2] {
    let corner = |a: usize, b: usize| points[a * (pv + 1) + b];
    let (d, e) = (corner(pu, pv) - corner(0, 0), corner(0, pv) - corner(pu, 0));
    let n = d.cross(e);
    #[cfg(test)]
    if super::mutants::spline_one_slab() {
        return [n, n];
    }
    let longer = if middle(d.norm()) >= middle(e.norm()) {
        d
    } else {
        e
    };
    [n, n.cross(longer)]
}

/// The least length of a slab's normal that is read: below it the squared
/// length is subnormal at `f64`, and dividing by a root rounded that
/// coarsely can put a gap past the distance it bounds.
const NORMAL_FLOOR: f64 = 1.5e-154;

/// The distance from `q` to the slab of `points` normal to `n`, which
/// holds their hull for any direction of a length past [`NORMAL_FLOOR`].
/// `None` where `n` is shorter (a cell whose diagonals are parallel or a
/// point) or its length's enclosure reaches zero. Heights are taken from
/// `q`, so an enclosure of `n` widens them by the cell's distance from the
/// sample, not by its place on the patch.
fn slab_gap<T: SpanLocate>(points: &[Point3<T>], n: Vec3<T>, q: Point3<T>) -> Option<T> {
    let length = n.norm();
    if middle(length) < NORMAL_FLOOR {
        return None;
    }
    #[cfg(test)]
    let from = |p: Point3<T>| {
        if super::mutants::spline_heights_from_origin() {
            (p - Point3::origin()).dot(n) - (q - Point3::origin()).dot(n)
        } else {
            (p - q).dot(n)
        }
    };
    #[cfg(not(test))]
    let from = |p: Point3<T>| (p - q).dot(n);
    let mut heights = points.iter().map(|&p| from(p));
    let first = heights.next()?;
    let (lo, hi) = heights.fold((first, first), |(lo, hi), h| (lo.min(h), hi.max(h)));
    let gap = lo.max(-hi).max(T::zero()) / length;
    gap.is_bounded().then_some(gap)
}

/// The halvings a walk may make: [`CELL_DEPTH`], or fewer where the
/// net's diagonal, halved at every second halving, falls below half the
/// band's zero [`DEPTH_HEADROOM`] levels sooner. Read off the shadow's box, a
/// bound on the work alone: a poisoned point caps nothing.
fn depth_cap(lo: [f64; 3], hi: [f64; 3], band: Band) -> usize {
    let diagonal = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
    let levels = libm::log2(2.0 * diagonal / band.zero()) + DEPTH_HEADROOM;
    if levels.is_finite() && levels >= 0.0 {
        (2 * levels.ceil() as usize).min(CELL_DEPTH)
    } else {
        CELL_DEPTH
    }
}
