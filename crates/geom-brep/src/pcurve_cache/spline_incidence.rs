//! **A spline chart's incidence test** (D3): whether a carrier lies on a
//! NURBS chart (a [`geom::Surface::Nurbs`] payload, or an
//! [`geom::Surface::Approx`]'s fit, which is its geometry), read at the
//! samples [`super::incidence_over_span_as`] reads an analytic chart at,
//! and decided one-sidedly as that test is: `Off` only on a certified
//! LOWER bound on a sample's distance from the chart past the band.
//!
//! # The bound
//!
//! The chart is cut into its Bézier cells (every interior knot raised to
//! full multiplicity by Boehm's insertion, exact in ℝ). With every weight
//! positive, a rational Bézier cell lies in the convex hull of its
//! control points out of homogeneous form, so in any convex set holding
//! them. Two such sets are read, and the larger distance to them is the
//! cell's **floor**:
//!
//! - the control points' axis-aligned box;
//! - the slab between the two planes, normal to the cross product of the
//!   net's corner diagonals, that hold every control point. A nearly
//!   flat cell has a slab nearly as thin as itself, whatever its tilt,
//!   where its box is as thick as the cell is wide.
//!
//! A cell whose floor is decided past the band holds no point near the
//! sample. Any other cell is halved by de Casteljau across its longer way
//! (its control net's longer polyline), and the floor of
//! the chart is the least floor over the cells that cleared. The chart's
//! point at a kept cell's parameter centre bounds the sample's distance
//! from above: decided within the zero band, the sample is on the
//! chart. The walk ends when every cell has cleared (the sample is off),
//! at such a point (on), or at its depth or visit cap with a cell kept,
//! unsettled: the first decision it made in band is the read's cause, or,
//! where every decision was definite, the straddle of the kept cells'
//! least floor (decided zero) and the points' least distance (decided
//! past the band), [`geom_core::k_stats::straddle`].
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
//! **A weight not shown positive** leaves the cell's hull unproven, so
//! its floor is the poison: its decision escalates with an unreadable
//! margin, and the cell is kept as a leaf: halving does not cure the
//! poison, nor a poisoned net or sample. A chart built through
//! [`geom::NurbsSurface::new`] holds positive weights on their value
//! channel; only an enclosure reaching zero meets this.
//!
//! # Rounding
//!
//! The net is cut about the middle of its box, `c`, so its coordinates
//! are of the patch's size, not its placement. At an enclosure scalar
//! ([`geom_core::Witness::Exact`]) the move and the cut are in the
//! enclosure's own arithmetic, so each control point's box holds the
//! exact one, and the floors are decided as they are.
//!
//! At `f64` each channel of a homogeneous control point carries its
//! rounding ([`geom_core::running::Tracked`]), set where the point is
//! made and carried through every blend `x + (y − x)·t` of the
//! insertions and the halvings ([`Tracked::step`]): an insertion's ratio
//! of knots is formed with its own rounding ([`Tracked::ratio`]), and a
//! halving's exact half rounds nothing. Out of homogeneous form a point
//! is off by its quotient's bound ([`Tracked::dehomogenized`]), and the
//! floor is charged the root sum of the worst per channel
//! ([`cut_rounding`]). Every bound is read at the point it belongs to,
//! so a weight far from the cell's own charges nothing there. The floor
//! is also charged [`geom_core::rounding_charge`] of twice the reach of
//! the points, the sample and `c`, which covers the moves and the read
//! of a box or a slab, as [`super::incidence_at`] charges its read. It
//! is a first-order rounding estimate, the `f64` lane's contract, as
//! [`geom_core::running`]'s is.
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
use geom_core::running::{Rounded, Tracked};
use geom_core::spline::{Knots, SpanLocate};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Point3, Real, Sign, Vec3, rounding_charge,
};

use super::{INCIDENCE_SAMPLES, Incidence, PcurveCertifyError, incidence_escalated};

#[cfg(test)]
mod rows;

/// A cell's floor against the sample: whether the cell clears it.
pub(super) const HULL: &str = "pcurve_spline_chart_hull";
/// The chart's point at a kept cell's centre against the sample:
/// whether the sample is on the chart.
pub(super) const FOOT: &str = "pcurve_spline_chart_foot";
/// A sample left with a kept cell whose floor decided zero and whose
/// points decided past the band.
pub(super) const STRADDLE: &str = "pcurve_spline_chart_straddle";
/// A control point's weight against its own rounding: whether the point
/// out of homogeneous form has a bound.
const WEIGHT: &str = "pcurve_spline_chart_weight";

/// How many times a kept cell is halved at most. `topo`'s spline face
/// placement walks the same cells with its own pair (`CELL_DEPTH` 48
/// quarterings, `CELL_VISITS` 8192): one home for both is
/// `work/splice/the-spline-chart-cell-walk-is-written-twice.md`.
const CELL_DEPTH: usize = 96;
/// The levels past the one where the chart's own diagonal, halved at
/// each, is below half the band's zero: a cell's geometric size halves
/// only on average with its parameters'.
const DEPTH_HEADROOM: f64 = 8.0;
/// The kept cells one sample's walk may visit.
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
pub(super) fn spline_incidence_as<T: Decide>(
    name: &'static str,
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
fn span_incidence_as<T: Decide<Value = T>>(
    name: &'static str,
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
pub(super) fn spline_point_incidence_as<T: Decide>(
    name: &'static str,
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
/// first sample shown off, else unsettled at the first sample not shown
/// on, else `On`.
fn read_samples_as<T: Decide<Value = T>>(
    name: &'static str,
    chart: &NurbsSurface<T>,
    samples: impl Iterator<Item = Point3<T>>,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    let Some(net) = Net::of(chart, band) else {
        return Err(incidence_escalated(unreadable(band)));
    };
    let mut pending: Option<Indeterminate> = None;
    let mut hint = None;
    for sample in samples {
        match net.read_from(sample, band, Some(&mut hint)) {
            Read::On => {}
            Read::Off(floor) => match decide_reported(name, Margin::of(floor), band) {
                Ok(Decided {
                    sign: Sign::Positive,
                    margin,
                }) => return Ok(Incidence::Off(margin)),
                Ok(_) => unreachable!(
                    "spline_incidence: the least of floors each decided past the band is past it"
                ),
                Err(cause) => keep(&mut pending, cause),
            },
            Read::Unsettled(cause) => keep(&mut pending, cause),
        }
    }
    match pending {
        None => Ok(Incidence::On(None)),
        Some(cause) => Err(incidence_escalated(cause)),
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
    match decide(HULL, Margin::of(f64::NAN), band) {
        Err(cause) => cause,
        Ok(_) => unreachable!("unreadable: the poison decides no sign"),
    }
}

/// What one sample's walk found.
enum Read<T> {
    /// The chart's point at a kept cell's centre was decided within the
    /// zero band of it.
    On,
    /// Every cell cleared it: the least of their floors.
    Off(T),
    /// Neither, with the cause.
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

/// **What a cut's control channel carries**: the value alone (`T`), for
/// a reader that decides on values and reads no rounding, or the value
/// beside its rounding ([`Tracked`]), for the incidence walk, which
/// charges it (module docs, *Rounding*). One cut, chosen by type: a
/// reader that carries no rounding states none.
pub(crate) trait Carry<T>:
    Copy + core::ops::Sub<Output = Self> + core::ops::Mul<Output = Self>
{
    /// An input taken as exact.
    fn exact(value: T) -> Self;
    /// A ratio of two differences of exact values ([`Tracked::ratio`]).
    fn ratio(value: T) -> Self;
    /// A value the caller placed from an `f64`, beside what that `f64`
    /// owes ([`Tracked::placed`]).
    fn placed(value: T, rounding: Rounded<f64>) -> Self;
    /// One blend `self + (y − self)·t` ([`Tracked::step`]).
    #[must_use]
    fn step(self, y: Self, t: Self) -> Self;
    /// The value.
    fn value(self) -> T;
}

impl<T: SpanLocate> Carry<T> for T {
    fn exact(value: T) -> Self {
        value
    }

    fn ratio(value: T) -> Self {
        value
    }

    fn placed(value: T, _: Rounded<f64>) -> Self {
        value
    }

    fn step(self, y: Self, t: Self) -> Self {
        T::homogeneous_step(self, y, t)
    }

    fn value(self) -> T {
        self
    }
}

impl<T: SpanLocate> Carry<T> for Tracked<T> {
    fn exact(value: T) -> Self {
        Tracked::exact(value)
    }

    fn ratio(value: T) -> Self {
        Tracked::ratio(value)
    }

    fn placed(value: T, rounding: Rounded<f64>) -> Self {
        Tracked::placed(value, rounding)
    }

    fn step(self, y: Self, t: Self) -> Self {
        Tracked::step(self, y, t)
    }

    fn value(self) -> T {
        Tracked::value(self)
    }
}

/// A homogeneous control point, `[w·x, w·y, w·z, w]` about the centre,
/// each channel carrying `C` ([`Carry`]): `Tracked<T>` for its rounding.
pub(crate) type Control<C> = [C; 4];

/// One Bézier cell: its parameter rectangle `[u0, u1] × [v0, v1]`, its
/// control net row-major in `u`, and how many times it was halved.
#[derive(Clone)]
pub(crate) struct Cell<T, C = Tracked<T>> {
    pub(crate) rect: [f64; 4],
    pub(crate) net: Vec<Control<C>>,
    pub(crate) depth: usize,
    pub(crate) scalar: core::marker::PhantomData<fn() -> T>,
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
/// each channel by [`Carry::step`].
fn blend<T, C: Carry<T>>(x: Control<C>, y: Control<C>, t: C) -> Control<C> {
    core::array::from_fn(|c| x[c].step(y[c], t))
}

impl<'a, T: Decide<Value = T>> Net<'a, T> {
    fn of(chart: &'a NurbsSurface<T>, band: Band) -> Option<Self> {
        let (lo, hi) = shadow_box(chart.control());
        let centre = Vec3::new(
            T::from_computed(geom_core::bracket_mid((lo[0], hi[0]))),
            T::from_computed(geom_core::bracket_mid((lo[1], hi[1]))),
            T::from_computed(geom_core::bracket_mid((lo[2], hi[2]))),
        );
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
            shadow: chart.map_scalar(middle),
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
                match decide(FOOT, Margin::of(distance), band) {
                    Ok(Sign::Zero) => {
                        *hint = Some(at);
                        return Read::On;
                    }
                    Ok(_) => {}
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
        let mut pending: Option<Indeterminate> = foot_cause;
        let mut near = pending.is_some();
        let mut unsettled = false;
        let mut visits = 0usize;
        #[cfg(test)]
        let mut cut_short = 0usize;
        let least = |acc: Option<T>, x: T| Some(acc.map_or(x, |a| a.min(x)));
        while let Some(Queued { cell, .. }) = queue.pop() {
            let gap = self.floor(&cell, moved);
            match decide(HULL, Margin::of(gap), band) {
                Ok(Sign::Positive) => {
                    floor = least(floor, gap);
                    continue;
                }
                Ok(Sign::Zero) => kept = least(kept, gap),
                Ok(Sign::Negative) => unreachable!("read: a floor is a distance"),
                Err(cause) => {
                    keep(&mut pending, cause);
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
                    unsettled = true;
                    break;
                }
            }
            if visits > CELL_VISITS {
                unsettled = true;
                break;
            }
            let [u0, u1, v0, v1] = cell.rect;
            let centre = self
                .chart
                .eval_at(geom::bracket_mid((u0, u1)), geom::bracket_mid((v0, v1)));
            let distance = (centre - q).norm();

            match decide(FOOT, Margin::of(distance), band) {
                Ok(Sign::Zero) => {
                    if let Some(hint) = hint.as_deref_mut() {
                        *hint = Some((geom::bracket_mid((u0, u1)), geom::bracket_mid((v0, v1))));
                    }
                    return Read::On;
                }
                Ok(_) => foot = least(foot, distance),
                Err(cause) => {
                    keep(&mut pending, cause);
                    near = true;
                }
            }
            // A poisoned floor or point is not cured by halving, since
            // the poison is in the net or the sample: the cell is a leaf.
            if cell.depth >= self.depth || gap.is_poison() || distance.is_poison() {
                unsettled = true;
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
        Read::Unsettled(pending.unwrap_or_else(|| match (kept, foot) {
            (Some(kept), Some(foot)) => match (
                decide_reported(HULL, Margin::of(kept), band),
                decide_reported(FOOT, Margin::of(foot), band),
            ) {
                (Ok(lower), Ok(upper)) => straddle(STRADDLE, lower, upper, band),
                (Err(cause), _) | (_, Err(cause)) => cause,
            },
            _ => unreadable(band),
        }))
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
    /// *The bound*): the larger of its distances to the control points'
    /// box and slab, less, at `f64`, the cut's rounding and the read's.
    /// The poison where a weight is not shown positive.
    fn floor(&self, cell: &Cell<T>, q: Point3<T>) -> T {
        if !cell.net.iter().all(|h| h[3].value().structure_positive()) {
            return T::from_f64(f64::NAN);
        }
        let points: Vec<Point3<T>> = cell
            .net
            .iter()
            .map(|h| point(h.map(|c| c.value())))
            .collect();
        #[cfg(test)]
        if super::mutants::spline_floor_net() {
            return points
                .iter()
                .map(|p| (*p - q).norm())
                .reduce(T::min)
                .unwrap_or_else(|| T::from_f64(f64::NAN));
        }
        let gap = box_gap(&points, q);
        let gap = match slab_gap(&points, self.pu, self.pv, q) {
            Some(slab) => gap.max(slab),
            None => gap,
        };
        if T::WITNESS == geom_core::Witness::Exact {
            return gap;
        }
        #[cfg(test)]
        if super::mutants::spline_charge_dropped() {
            return gap;
        }
        let reach = points
            .iter()
            .map(|p| (*p - Point3::origin()).norm())
            .fold(T::zero(), T::max);
        let read = rounding_charge(
            T::from_f64(2.0) * (reach + (q - Point3::origin()).norm() + self.centre.norm()),
        );
        // In step with `topo`'s spline trim floor (`Patch::floor`): the
        // read first, then the cut, then the clamp.
        (gap - read - T::from_computed(cut_rounding(cell))).max(T::zero())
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
        geom_core::k_stats::prove(HULL, Margin::of(gap - band.zero_width().at::<T>())),
        Ok(Sign::Positive)
    )
}

/// **The cut's rounding of a cell's points** at `f64` (module docs,
/// *Rounding*): how far the box or the slab of the computed points can
/// lie from the exact ones', `√(Σ_c ε_c²)` over the channels, `ε_c` the
/// largest over the points of the bound out of homogeneous form
/// ([`Tracked::dehomogenized`]). Any direction holds the hull in its
/// slab, so a slab read on the computed points' direction moves with the
/// points alone. Infinite where a weight's bound reaches the weight,
/// which leaves the cell no floor.
fn cut_rounding<T: SpanLocate>(cell: &Cell<T>) -> f64 {
    #[cfg(test)]
    if super::mutants::spline_cut_uncharged() {
        return 0.0;
    }
    Tracked::net_drift(cell.net.iter().copied(), WEIGHT).unwrap_or(f64::INFINITY)
}

/// Where [`Cell::split_at`] cuts a cell's range: a literal fraction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Fraction {
    /// At its middle.
    Half,
    /// Three eighths along it: off every dyadic cut a halving makes.
    ThreeEighths,
    /// At this fraction of it, strictly between 0 and 1, with what it
    /// owes: a ratio of the range's differences carries its rounding
    /// ([`Rounded::ratio`]).
    At(Rounded<f64>),
}

/// **A chart's Bézier cut** ([`Cut::of`]): its cells, ascending in `u`
/// then `v`, and its degrees.
pub(crate) struct Cut<T, C = Tracked<T>> {
    pub(crate) cells: Vec<Cell<T, C>>,
    pub(crate) pu: usize,
    pub(crate) pv: usize,
}

impl<T: Decide, C: Carry<T>> Cut<T, C> {
    /// **The chart's net cut to its Bézier cells**, each held about
    /// `centre` in homogeneous form and refined to full multiplicity at
    /// every break ([`refined`]: along `v`, one row per `u` index, then
    /// along `u`, one row per refined `v` index), each channel carrying
    /// `C` ([`Carry`]). `None` where the decomposition does not run.
    pub(crate) fn of(chart: &NurbsSurface<T>, centre: Vec3<T>) -> Option<Self> {
        let (ku, kv) = (chart.knot_values_u(), chart.knot_values_v());
        let (pu, pv) = (ku.degree(), kv.degree());
        let (nu, nv) = chart.control_counts();
        if pu == 0 || pv == 0 || nu == 0 || nv == 0 {
            return None;
        }
        let (control, weights) = (chart.control(), chart.weights());
        // Moved about the centre and out to homogeneous form.
        let homogeneous = |k: usize| -> Control<C> {
            let (p, w) = (control[k], C::exact(weights[k]));
            let at = |x: T, c: T| (C::exact(x) - C::exact(c)) * w;
            [at(p.x, centre.x), at(p.y, centre.y), at(p.z, centre.z), w]
        };
        let rows: Vec<Vec<Control<C>>> = (0..nu)
            .map(|i| {
                let row = (0..nv).map(|j| homogeneous(i * nv + j)).collect();
                refined(kv, row)
            })
            .collect::<Option<_>>()?;
        let nv = rows.first()?.len();
        let columns: Vec<Vec<Control<C>>> = (0..nv)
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
                    scalar: core::marker::PhantomData,
                });
            }
        }
        Some(Self { cells, pu, pv })
    }
}

impl<T: Decide, C: Carry<T>> Cell<T, C> {
    /// Whether the cell is longer along `u` than along `v`: each way, the
    /// longest polyline of control points or chord between corners (points
    /// of the chart, which a rational row of equal points but other
    /// weights moves), on the brackets' middles. A cell is halved across
    /// its longer way, so a way along which it does not move (a degree-one
    /// span between equal rows of equal weights) is never cut.
    pub(crate) fn longer_along_u(&self, pu: usize, pv: usize) -> bool {
        let at = |i: usize, j: usize| {
            let h = self.net[i * (pv + 1) + j].map(|c| c.value());
            let w = middle(h[3]);
            [0, 1, 2].map(|k| middle(h[k]) / w)
        };
        let gap =
            |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
        let along_u = (0..=pv)
            .map(|j| (0..pu).map(|i| gap(at(i, j), at(i + 1, j))).sum::<f64>())
            .fold(0.0, f64::max)
            .max(gap(at(0, 0), at(pu, 0)).max(gap(at(0, pv), at(pu, pv))));
        let along_v = (0..=pu)
            .map(|i| (0..pv).map(|j| gap(at(i, j), at(i, j + 1))).sum::<f64>())
            .fold(0.0, f64::max)
            .max(gap(at(0, 0), at(0, pv)).max(gap(at(pu, 0), at(pu, pv))));
        along_v.partial_cmp(&along_u) != Some(core::cmp::Ordering::Greater)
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
            Fraction::Half => (0.5, C::exact(T::from_f64(0.5))),
            Fraction::ThreeEighths => (0.375, C::exact(T::from_f64(0.375))),
            // The cut point is a place: the step to the scalar is this
            // evaluator's own.
            Fraction::At(r) => (r.value, C::placed(T::from_computed(r.value), r)),
        };
        let mut left = self.net.clone();
        let mut right = self.net.clone();
        for k in 0..=m {
            let mut row: Vec<Control<C>> = (0..=n).map(|i| self.net[at_index(i, k)]).collect();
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
                scalar: core::marker::PhantomData,
            },
            Self {
                rect: rect_right,
                net: right,
                depth,
                scalar: core::marker::PhantomData,
            },
        )
    }
}

impl<T: Decide, C: Carry<T>> Cell<T, C> {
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
                    .split_at(
                        pu,
                        pv,
                        along_u,
                        Fraction::At(Rounded::ratio((w0 - r0) / (r1 - r0))),
                    )
                    .1;
            }
            let (r0, r1) = (cell.rect[at], cell.rect[at + 1]);
            if w1 < r1 {
                cell = cell
                    .split_at(
                        pu,
                        pv,
                        along_u,
                        Fraction::At(Rounded::ratio((w1 - r0) / (r1 - r0))),
                    )
                    .0;
            }
        }
        cell.rect = rect;
        cell.depth = self.depth;
        cell
    }
}

/// The box of the control points, on their brackets' middles.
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

/// The middle of a value's bracket: the walk's order, and the value an
/// `f64` rounding bound is read at. NaN for the poison.
fn middle<T: SpanLocate>(x: T) -> f64 {
    x.structure_bracket().map_or(f64::NAN, geom::bracket_mid)
}

/// The squared gap from the sample to the cell's box and its squared
/// distance from the nearest of the cell's four corners, points of the
/// chart, on the brackets' middles: the walk's order. NaN orders last.
fn box_key<T: SpanLocate>(cell: &Cell<T>, q: [f64; 3], pu: usize, pv: usize) -> (f64, f64) {
    let at = |h: &Control<Tracked<T>>| {
        let w = middle(h[3].value());
        [0, 1, 2].map(|k| middle(h[k].value()) / w)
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
/// interior knot raised to the degree by Boehm's insertion, ascending,
/// one copy at a time: each ratio formed from the held knots, each step a
/// [`blend`], so an enclosure holds the exact refined row and the `f64`
/// bound follows the arithmetic. On point knots the insertions run in
/// place ([`raised`]); otherwise through the kernel's insertion plans
/// ([`geom_core::spline::plan_inputs::refine_plan`]) applied in the scalar
/// ([`geom_core::spline::CurvePlan::apply_homogeneous`]), whose schedule
/// [`raised`] takes step for step. Not
/// [`geom_core::spline::RingRefinement`]: it refines one `Interval`
/// channel ([`geom_core::spline::CurvePlan::apply_certified`]), and this
/// cut runs at every scalar, carrying the `f64` bound beside each point.
/// `None` where a knot has no value or a plan refuses.
pub(crate) fn refined<T: Decide, C: Carry<T>>(
    knots: &Knots<T>,
    row: Vec<Control<C>>,
) -> Option<Vec<Control<C>>> {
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
    if knots.is_point() && row.len() + p + 1 == knots.values().len() {
        return raised(p, &runs, row);
    }
    // Every knot an insertion meets is one of the held breakpoints.
    let held = Held::of(&runs);
    let fresh = |v: f64| held.at(v);
    let unit = geom_core::spline::Weights::new(vec![T::one(); row.len()]).ok()?;
    let plans = geom_core::spline::plan_inputs::refine_plan(knots, &unit, &add).ok()?;
    let mut values: Vec<T> = knots.values().to_vec();
    // The `f64` knots `values` was read from through `held`, once it has been.
    let mut read: &[f64] = &[];
    let poison: Control<C> = [C::exact(T::from_f64(f64::NAN)); 4];
    let mut row = row;
    for plan in &plans {
        let pairs: Vec<(Control<C>, T)> = row.iter().map(|c| (*c, c[3].value())).collect();
        row = plan
            .apply_homogeneous(
                &values,
                &pairs,
                ((poison, poison[3].value()), &fresh),
                |x, y, t| blend(x, y, C::ratio(t)),
            )
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        let next = plan.knots().knots();
        values = held.carried(read, &values, next);
        read = next;
    }
    (row.iter().all(|h| !h[3].value().is_poison())).then_some(row)
}

/// [`refined`] on point knots, in place: the plans' schedule step for
/// step, one copy of an interior run at a time, ascending, each new
/// control the [`blend`] of the two below it at the ratio
/// `(u − U[j])/(U[j+p] − U[j])` formed in `T`, so the row is the plans'
/// bit for bit. The row is a gap buffer at the run being raised (`front`
/// below it, `back` above it, reversed), so an insertion costs `O(p)`
/// where a plan costs a whole vector. A knot's value is its run's: every
/// knot is a copy of its run's breakpoint.
fn raised<T: Decide, C: Carry<T>>(
    p: usize,
    runs: &[(T, usize)],
    row: Vec<Control<C>>,
) -> Option<Vec<Control<C>>> {
    let mut mult: Vec<usize> = runs.iter().map(|&(_, m)| m).collect();
    // The value of knot `i`, walking out from run `r`, whose first knot
    // is at `first`.
    let at = |mult: &[usize], r: usize, first: usize, i: usize| -> Option<T> {
        let (mut q, mut lo) = (r, first);
        while i < lo {
            q = q.checked_sub(1)?;
            lo = lo.checked_sub(mult[q])?;
        }
        while i >= lo + *mult.get(q)? {
            lo += mult[q];
            q += 1;
        }
        #[cfg(test)]
        if super::mutants::spline_refine_neighbour_run() {
            return Some(runs.get(q + 1).map_or(T::zero(), |x| x.0));
        }
        runs.get(q).map(|x| x.0)
    };
    let inserted: usize = mult[1..mult.len() - 1].iter().map(|&m| p - m).sum();
    let mut front = Vec::with_capacity(row.len() + inserted);
    let mut back = row;
    back.reverse();
    let mut first = mult[0];
    for r in 1..runs.len() - 1 {
        let u = runs[r].0;
        while mult[r] < p {
            let s = mult[r];
            while front.len() < first {
                front.push(back.pop()?);
            }
            while front.len() > first {
                back.push(front.pop()?);
            }
            // Past the band every control moves up one: the new one at
            // `first` is the old one below it.
            front.push(*front.get(first - 1)?);
            for j in (first + s - p..first).rev() {
                let (lo, hi) = (at(&mult, r, first, j)?, at(&mult, r, first, j + p)?);
                front[j] = blend(front[j - 1], front[j], C::ratio((u - lo) / (hi - lo)));
            }
            mult[r] += 1;
        }
        first += mult[r];
    }
    front.extend(back.into_iter().rev());
    (front.iter().all(|h| !h[3].value().is_poison())).then_some(front)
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
pub(crate) fn refined_by_scan<T: Decide, C: Carry<T>>(
    knots: &Knots<T>,
    row: Vec<Control<C>>,
) -> Option<Vec<Control<C>>> {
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
    let poison: Control<C> = [C::exact(T::from_f64(f64::NAN)); 4];
    let mut row = row;
    for plan in &plans {
        let pairs: Vec<(Control<C>, T)> = row.iter().map(|c| (*c, c[3].value())).collect();
        row = plan
            .apply_homogeneous(
                &values,
                &pairs,
                ((poison, poison[3].value()), &held),
                |x, y, t| blend(x, y, C::ratio(t)),
            )
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        values = plan.knots().knots().iter().map(|&v| held(v)).collect();
    }
    (row.iter().all(|h| !h[3].value().is_poison())).then_some(row)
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

/// The distance from `q` to the slab of `points` normal to the cross
/// product of the net's corner diagonals, which holds their hull for any
/// direction; `None` where that direction has no length (a cell whose
/// diagonals are parallel or a point).
fn slab_gap<T: Real>(points: &[Point3<T>], pu: usize, pv: usize, q: Point3<T>) -> Option<T> {
    let corner = |a: usize, b: usize| points[a * (pv + 1) + b];
    let n = (corner(pu, pv) - corner(0, 0)).cross(corner(0, pv) - corner(pu, 0));
    let height = |p: Point3<T>| (p - Point3::origin()).dot(n);
    let mut heights = points.iter().map(|&p| height(p));
    let first = heights.next()?;
    let (lo, hi) = heights.fold((first, first), |(lo, hi), h| (lo.min(h), hi.max(h)));
    let at = height(q);
    let gap = (lo - at).max(at - hi).max(T::zero()) / n.norm();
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
