//! **A face's trim in its spline chart, and a point placed against it**:
//! every loop's chain of rational Bézier pieces, each ring moved into its
//! outer loop's cover by the ring rule, a query read against it by ray
//! parity ([`crate::chain_parity`]), and the chart's Bézier cells that
//! meter the reading. Four doors read it: the containment door's spline
//! arm ([`crate::spline_region`]), which places its feet and cells by
//! [`Trim::place`] and walks the cells for the carrier; the ray test
//! (`solid_contain`'s spline face geometry), which crosses the trim; the
//! ring door ([`crate::Body::face_lift`]), which reads a spline face's
//! ring decks through [`ring_decks`]; and check 6's spline reading
//! ([`chart_side`]), which reads the side the loops' chains encode,
//! metered to a lower bound on the region's metric mean width over tiles
//! of the loops' window ([`Tiling`]).
//!
//! # The trim, in the chart
//!
//! The trim is read in the face's chart from C4's derived pcurves, lifted
//! along each loop past its placeholders
//! ([`crate::pcurves::Lift::read_past_placeholders`]: mid-boolean, the
//! sweep's null edges at the crossing vertices), each half-edge's image
//! taken over its edge's span and in its walk's direction, and the
//! chart-space gap at a joint closed by a segment. A ring that lifts to
//! no row (a lone vertex, or placeholders alone) is a point, bounds no
//! area and is left out; an outer loop that lifts to none is not read. A
//! loop that winds a closed channel bounds no chart polygon and the trim
//! is not read; check 6 reads such a face's side by the strip form
//! instead ([`chart_side`]). Each loop's
//! lift starts on one of its own rows, so on a closed channel a ring is
//! first moved the one whole number of periods that places it in its
//! outer loop's region, decided, or the trim is not read. A query (a
//! foot, or a cell's parameter box) is placed by the ray parity of its
//! centre along `+u`, read off the pieces' control boxes, a piece
//! subdivided until its box is definitely clear of the query. "Clear" is
//! decided in metres, never in chart units: a channel's gap between two
//! boxes crosses the metric door metered by that channel's inf-side arm
//! over a window round the query, and every way out of the window is
//! decided past the band first, since a piece the gap does not hold
//! inside the window is at least that far. So a query within the band of
//! the trim's boundary, along the chart, escalates rather than reading a
//! side. On a chart closed in a channel, the query's copies a period
//! apart are each read in the chart's cover: in where one is in, out
//! where every one is out.
//!
//! # Conditioning
//!
//! The chart's cells and the trim's pieces are cut by blends
//! `x + (y − x)·t` with `t` in `[0, 1]` (Boehm's insertions, whose ratio
//! is a quotient of two differences of sorted knots, and de Casteljau's
//! halves and splits inside a cell's own range), on homogeneous points
//! whose weights are shown positive: each cut point is a convex
//! combination of exact control data, and out of homogeneous form a
//! weighted average of the control points, so it is well conditioned and
//! computed as if exact. Each is held near the datum it is read against:
//! a cell's net about the middle of the chart's control box, so its
//! coordinates are of the patch's size, not its placement, and a trim's
//! pieces, and every query read against them, about the start of the
//! chart's knot domain ([`Trim::origin`]), so a chart whose domain lies
//! far from zero against its width is cut at the domain's own size. A
//! cell's floor is its box gap; a piece's box is the hull of its nodes out
//! of homogeneous form. The pieces are cut, halved, shifted and divided at
//! the chart's value scalar: at `f64` as if exact, and at `Interval` in its
//! own outward arithmetic, where a run's ends are also hulled with the
//! image's enclosure at its span's bracketed ends, so there a box encloses
//! every curve the image stands for. `geom_brep`'s spline incidence test cuts its
//! cells the same way
//! (`work/splice/the-spline-chart-cell-walk-is-written-twice.md`); its
//! floor adds a slab.
//!
//! # The scalar
//!
//! The cells and every reading of them run at a scalar that carries no
//! tangent: the bound `Decide<Value = T>`, which no dual meets. Every
//! exit is a decision (`Side`, a `Shift`, `f64` pieces), so a door
//! holding a body at a dual cuts its cells from the chart's
//! `value_view()` ([`Trim::of`] takes the body at its scalar and the
//! cells at the value's), and the places they are evaluated at (a cell
//! centre, the point a cell is split at) need no tangent.

use geom::surfaces::screw::screw_took_general_route;
use geom::{NurbsCurve2, NurbsSurface, Surface};
use geom_brep::Pcurve;
use geom_core::interval::{certified_hi, certified_lo, max_bound};
use geom_core::spline::{Knots, SpanLocate};
use geom_core::{
    Band, Bounds, Decide, Ends, Indeterminate, InfSpeed, Interval, Margin, Point3, Real, Sign, Vec3,
};
use std::num::NonZeroUsize;
use std::sync::Arc;

use crate::body::Body;
use crate::chain_parity::{
    ChainPiece, ChainSideStop, ChainSideUnread, Gap, Pending, PieceBox, RayQuery, Side, gap,
    ray_parity_as, read_side,
};
use crate::entity::{FaceKey, LoopKey};
use crate::joint::Deck;
use crate::joint::Winding;
use crate::pcurves::{Lift, RingMiss, RingPlacementError, Shift, SplineTrimGap};
use crate::validate::decide;

pub(crate) mod loops;

// The trim's work bounds are the ring rule's, at the crate root
// (`crate::pcurves`): one home for both readers of a point against a
// loop, and the one count for a ring's shifts and a query's copies.
use crate::pcurves::{HALVINGS, PIECE_VISITS, SHIFTS as COPIES, WINDOW_SHARE};

geom_core::decisions! {
    /// Whether a point of a spline face's carrier is clear of the face's
    /// trim.
    pub enum SplineTrimRead {
        /// A chart window has a lever.
        Arm,
        /// The point is clear of the trim.
        Clear,
        /// Which side of the trim a point is on: inside `Negative`,
        /// outside `Positive`.
        Side,
    }
}

/// A rectangle of a chart's parameters, `u` then `v`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub(crate) u: (f64, f64),
    pub(crate) v: (f64, f64),
}

impl Rect {
    pub(crate) fn point(u: f64, v: f64) -> Self {
        Self {
            u: (u, u),
            v: (v, v),
        }
    }

    pub(crate) fn centre(self) -> (f64, f64) {
        (geom::bracket_mid(self.u), geom::bracket_mid(self.v))
    }

    fn size(self) -> (f64, f64) {
        (self.u.1 - self.u.0, self.v.1 - self.v.0)
    }

    /// The overlap with `other`, where it has area.
    fn overlap(self, other: Self) -> Option<Self> {
        let u = (self.u.0.max(other.u.0), self.u.1.min(other.u.1));
        let v = (self.v.0.max(other.v.0), self.v.1.min(other.v.1));
        (u.0 < u.1 && v.0 < v.1).then_some(Self { u, v })
    }

    fn shifted(self, du: f64, dv: f64) -> Self {
        Self {
            u: (self.u.0 + du, self.u.1 + du),
            v: (self.v.0 + dv, self.v.1 + dv),
        }
    }
}

/// Where [`Patch::split`] cuts a cell: its halving, a constant the type
/// says, or a ratio of the cell's own differences, a place the cut
/// chose.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Cut {
    Half,
    At(f64),
}

/// **One Bézier cell of a chart**: its parameter rectangle and its
/// control net in homogeneous form about `centre`, row-major in `u`
/// (*Conditioning*, module docs).
#[derive(Clone, Debug)]
pub(crate) struct Patch<T: geom_core::Real> {
    pub(crate) rect: Rect,
    pub(crate) pu: usize,
    pub(crate) pv: usize,
    pub(crate) net: Vec<Control<T, 4>>,
    /// The middle of the chart's control box, the origin the net is held
    /// about.
    pub(crate) centre: Vec3<T>,
}

impl<T: Decide<Value = T>> Patch<T> {
    fn at(&self, i: usize, j: usize) -> Control<T, 4> {
        self.net[i * (self.pv + 1) + j]
    }

    /// The control points about the centre, out of homogeneous form.
    fn points(&self) -> impl Iterator<Item = Point3<T>> + '_ {
        self.net
            .iter()
            .map(|h| Point3::new(h[0] / h[3], h[1] / h[3], h[2] / h[3]))
    }

    /// **A lower bound on the distance from `q` to the cell**: its
    /// distance to the control net's box, which holds the cell (the
    /// convex-hull property, every weight positive); the poison where a
    /// weight is not shown positive.
    pub(crate) fn floor(&self, q: Point3<T>) -> Margin<T> {
        let poison = Margin::of(T::from_f64(f64::NAN));
        if !self.net.iter().all(|h| h[3].structure_positive()) {
            return poison;
        }
        let moved = q - self.centre;
        let mut points = self.points();
        let Some(first) = points.next() else {
            return poison;
        };
        let (mut lo, mut hi) = (first, first);
        for p in points {
            lo = Point3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Point3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        let axis = |lo: T, hi: T, x: T| (lo - x).max(x - hi).max(T::zero());
        let (gx, gy, gz) = (
            axis(lo.x, hi.x, moved.x),
            axis(lo.y, hi.y, moved.y),
            axis(lo.z, hi.z, moved.z),
        );
        Margin::of((gx.powi(2) + gy.powi(2) + gz.powi(2)).sqrt())
    }

    /// The diagonal of the control net's box, read on its value channel:
    /// a cell narrower than half the band's zero is not quartered again,
    /// since its centre already stands for every point of it. NaN where a
    /// point has no value, which leaves the cell a leaf.
    pub(crate) fn extent(&self) -> f64 {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in self.points() {
            for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                let x = x.value_channel();
                if x.is_nan() {
                    return f64::NAN;
                }
                lo[k] = lo[k].min(x);
                hi[k] = hi[k].max(x);
            }
        }
        (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt()
    }

    /// The cell split at `cut` of its `u` range (`along_u`) or its `v`
    /// range, by de Casteljau on each row: a halving's `½`, or a ratio
    /// of the cell's own differences in `(0, 1)` ([`Patch::restricted`]),
    /// so every step is a convex blend.
    pub(crate) fn split(&self, along_u: bool, cut: Cut) -> (Self, Self) {
        let (n, m) = if along_u {
            (self.pu, self.pv)
        } else {
            (self.pv, self.pu)
        };
        let mut left = self.clone();
        let mut right = self.clone();
        // A halving's `½` is a constant, as its twin `Cell::split_at`'s
        // `Fraction::Half` is; a ratio is a place, stepped here.
        let (s, st) = match cut {
            Cut::Half => (0.5, T::from_f64(0.5)),
            Cut::At(s) => (s, T::from_place(s)),
        };
        for k in 0..=m {
            let mut row: Vec<Control<T, 4>> = (0..=n)
                .map(|i| {
                    if along_u {
                        self.at(i, k)
                    } else {
                        self.at(k, i)
                    }
                })
                .collect();
            let mut lo = Vec::with_capacity(n + 1);
            let mut hi = Vec::with_capacity(n + 1);
            for level in 0..=n {
                lo.push(row[0]);
                hi.push(row[n - level]);
                for i in 0..n - level {
                    row[i] = blend(row[i], row[i + 1], st);
                }
            }
            hi.reverse();
            for i in 0..=n {
                let idx = if along_u {
                    i * (self.pv + 1) + k
                } else {
                    k * (self.pv + 1) + i
                };
                left.net[idx] = lo[i];
                right.net[idx] = hi[i];
            }
        }
        let (r0, r1) = if along_u { self.rect.u } else { self.rect.v };
        let cut = r0 + (r1 - r0) * s;
        if along_u {
            left.rect.u = (r0, cut);
            right.rect.u = (cut, r1);
        } else {
            left.rect.v = (r0, cut);
            right.rect.v = (cut, r1);
        }
        (left, right)
    }

    /// The four quarters, `((u-lo v-lo, u-lo v-hi), (u-hi v-lo, u-hi v-hi))`.
    pub(crate) fn quartered(&self) -> ((Self, Self), (Self, Self)) {
        let (a, b) = self.split(true, Cut::Half);
        (a.split(false, Cut::Half), b.split(false, Cut::Half))
    }

    /// The cell restricted to `rect`, a rectangle inside its own.
    pub(crate) fn restricted(&self, rect: Rect) -> Self {
        let mut cell = self.clone();
        for along_u in [true, false] {
            let ((r0, r1), (w0, w1)) = if along_u {
                (cell.rect.u, rect.u)
            } else {
                (cell.rect.v, rect.v)
            };
            if w0 > r0 {
                cell = cell.split(along_u, Cut::At((w0 - r0) / (r1 - r0))).1;
            }
            let (r0, r1) = if along_u { cell.rect.u } else { cell.rect.v };
            if w1 < r1 {
                cell = cell.split(along_u, Cut::At((w1 - r0) / (r1 - r0))).0;
            }
        }
        cell
    }

    /// The cell as a surface of its own, on its own parameter rectangle,
    /// held about the centre: a translate of the chart's cell, so its
    /// speeds are the chart's.
    fn surface(&self) -> Option<Surface<T>> {
        let knots = |(a, b): (f64, f64), p: usize| {
            let ends = NonZeroUsize::new(p + 1)?;
            // from_computed: owed(f64-data-left-lifted-when-the-built-at-t-unit-closed) — Patch::surface:
            //   a cell's knot, f64 structure (its row closed without it)
            Knots::new(
                vec![(T::from_computed(a), ends), (T::from_computed(b), ends)],
                p,
            )
            .ok()
        };
        let surface = NurbsSurface::new(
            knots(self.rect.u, self.pu)?,
            knots(self.rect.v, self.pv)?,
            self.points().collect(),
            self.net.iter().map(|h| h[3]).collect(),
        )
        .ok()?;
        Some(Surface::Nurbs(Arc::new(surface)))
    }
}

/// A homogeneous control point; the weight is the last channel.
pub(crate) type Control<T, const N: usize> = [T; N];

/// **One blend `x + (y − x)·t`** of two homogeneous control points,
/// each channel by the kernel's one step ([`SpanLocate::homogeneous_step`]).
fn blend<T: Decide, const N: usize>(x: Control<T, N>, y: Control<T, N>, t: T) -> Control<T, N> {
    core::array::from_fn(|c| T::homogeneous_step(x[c], y[c], t))
}

/// The middle of a value's bracket; NaN for the poison.
fn middle<T: Decide>(x: T) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// **A homogeneous row refined along `knots`** by inserting `add`,
/// each step a [`blend`] at a ratio of knots in `[0, 1]`, so an
/// enclosure holds the exact refined row: in place on point knots
/// ([`geom_core::spline::plan_inputs::refine_in_place`]), and otherwise
/// through the kernel's insertion plans
/// ([`geom_core::spline::plan_inputs::refine_plan`]) applied in the
/// scalar ([`geom_core::spline::CurvePlan::apply_homogeneous`]). A value
/// of `add` that is no held break enters as computed. Insertion keeps the
/// knots' breaks. `None` where a knot has no value or an insertion
/// refuses.
fn refined<T: Decide<Value = T>, const N: usize>(
    knots: &Knots<T>,
    row: Vec<Control<T, N>>,
    add: &[f64],
) -> Option<Vec<Control<T, N>>> {
    if add.is_empty() {
        return Some(row);
    }
    let unread =
        |row: Vec<Control<T, N>>| (row.iter().all(|h| !h[N - 1].is_poison())).then_some(row);
    // from_computed: found — refined's inserted cut point where no knot holds it: a span end
    //   that may be an admitted crossing, cut at and never held
    let computed = |v: f64| T::from_computed(v);
    if let Some(row) =
        geom_core::spline::plan_inputs::refine_in_place(knots, &row, add, &computed, blend).ok()?
    {
        return unread(row);
    }
    unread(refined_by_plans(knots, row, add, &computed)?)
}

/// [`refined`] through the kernel's insertion plans, each knot's value
/// its held break where it is one and computed otherwise: the path for
/// knots wider than a point, and the spelling the in-place path is held
/// to.
fn refined_by_plans<T: Decide<Value = T>, const N: usize>(
    knots: &Knots<T>,
    row: Vec<Control<T, N>>,
    add: &[f64],
    computed: &dyn Fn(f64) -> T,
) -> Option<Vec<Control<T, N>>> {
    let runs: Vec<(T, usize)> = knots.runs().collect();
    // Every knot an insertion meets is a held break or one of `add`.
    let held = |v: f64| {
        runs.iter()
            .find(|(value, _)| value.value_channel() == v)
            .map_or_else(|| computed(v), |(value, _)| *value)
    };
    let unit = geom_core::spline::Weights::new(vec![T::one(); row.len()]).ok()?;
    let plans = geom_core::spline::plan_inputs::refine_plan(knots, &unit, add).ok()?;
    let mut values: Vec<T> = knots.values().to_vec();
    let poison: Control<T, N> = [T::from_f64(f64::NAN); N];
    let mut row = row;
    for plan in &plans {
        let pairs: Vec<(Control<T, N>, T)> = row.iter().map(|c| (*c, c[N - 1])).collect();
        row = plan
            .apply_homogeneous(&values, &pairs, ((poison, poison[N - 1]), &held), blend)
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        values = plan.knots().knots().iter().map(|&v| held(v)).collect();
    }
    Some(row)
}

/// **The chart's Bézier cells**, ascending in `u` then `v`; `None` where
/// the decomposition does not run. Each is the chart's own net, moved
/// about the middle of its control box and refined to full multiplicity
/// at every break ([`refined`]: along `v`, one row per `u` index, then
/// along `u`, one row per refined `v` index), held at the door's scalar:
/// `geom_brep::patch_bound::patch_cells` reads an `f64` chart and
/// `PatchSpans::decompose` one interval channel, and this door is
/// generic over [`Decide`]. `geom_brep`'s spline incidence test cuts the
/// same way (`work/splice/the-spline-chart-cell-walk-is-written-twice.md`).
pub(crate) fn bezier_cells<T: Decide<Value = T>>(chart: &NurbsSurface<T>) -> Option<Vec<Patch<T>>> {
    cells_over(chart, None)
}

/// **The cells of [`bezier_cells`] whose `v` spans meet `near`**, each cut
/// out of its own span's control points ([`span_points`]) and no other
/// cell cut; empty where none does.
pub(crate) fn bezier_cells_near<T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    near: (f64, f64),
) -> Option<Vec<Patch<T>>> {
    cells_over(chart, Some(near))
}

/// The control points of the Bézier piece of `row` over the knot span
/// `span`, both ends of it among them: point `k` is the row's blossom with
/// `k` of its arguments the span's end and the rest its start, each step a
/// [`blend`] at a ratio of knots in `[0, 1]`.
fn span_points<T: Decide, const N: usize>(
    knots: &Knots<T>,
    row: &[Control<T, N>],
    span: usize,
) -> Vec<Control<T, N>> {
    let (p, t) = (knots.degree(), knots.values());
    let first = span - p;
    (0..=p)
        .map(|k| {
            let mut points = row[first..=span].to_vec();
            for r in 1..=p {
                let at = if r <= p - k { t[span] } else { t[span + 1] };
                for j in (r..=p).rev() {
                    let (lo, hi) = (t[first + j], t[first + j + p + 1 - r]);
                    points[j] = blend(points[j - 1], points[j], (at - lo) / (hi - lo));
                }
            }
            points[p]
        })
        .collect()
}

/// [`bezier_cells`] over every `v` span, or those that meet `near`.
fn cells_over<T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    near: Option<(f64, f64)>,
) -> Option<Vec<Patch<T>>> {
    let (ku, kv) = (chart.knot_values_u(), chart.knot_values_v());
    let (pu, pv) = (ku.degree(), kv.degree());
    let (nu, nv) = chart.control_counts();
    if pu == 0 || pv == 0 || nu == 0 || nv == 0 {
        return None;
    }
    let (control, weights) = (chart.control(), chart.weights());
    // A NaN coordinate drops out of this fold, which only places the
    // centre: the net keeps the NaN, so its cells' floors are the poison
    // and their extents NaN, leaves of the walk.
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in control {
        for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
            lo[k] = lo[k].min(middle(x));
            hi[k] = hi[k].max(middle(x));
        }
    }
    // from_computed: owed(f64-data-left-lifted-when-the-built-at-t-unit-closed) — bezier_cells: the
    //   cell walk's translation origin, data (its row closed without it)
    let centre = Vec3::new(
        T::from_computed(geom::bracket_mid((lo[0], hi[0]))),
        T::from_computed(geom::bracket_mid((lo[1], hi[1]))),
        T::from_computed(geom::bracket_mid((lo[2], hi[2]))),
    );
    // Moved and out to homogeneous form.
    let homogeneous = |k: usize| -> Control<T, 4> {
        let (p, w) = (control[k], weights[k]);
        let at = |x: T, c: T| (x - c) * w;
        [at(p.x, centre.x), at(p.y, centre.y), at(p.z, centre.z), w]
    };
    let (bu, mut bv) = (ku.breakpoint_values()?, kv.breakpoint_values()?);
    let row =
        |i: usize| -> Vec<Control<T, 4>> { (0..nv).map(|j| homogeneous(i * nv + j)).collect() };
    let rows: Vec<Vec<Control<T, 4>>> = match near {
        None => (0..nu)
            .map(|i| refined(kv, row(i), &bezier_insertions(kv)?))
            .collect::<Option<_>>()?,
        Some((lo, hi)) => {
            let t: Vec<f64> = kv.values().iter().map(|x| x.value_channel()).collect();
            let spans: Vec<usize> = (pv..nv)
                .filter(|&k| t[k] < t[k + 1] && t[k] <= hi && lo <= t[k + 1])
                .collect();
            let (Some(&first), Some(&last)) = (spans.first(), spans.last()) else {
                return Some(Vec::new());
            };
            bv.retain(|&b| t[first] <= b && b <= t[last + 1]);
            (0..nu)
                .map(|i| {
                    let row = row(i);
                    let mut points: Vec<Control<T, 4>> = Vec::new();
                    for &span in &spans {
                        // A span starts where the one before it ends.
                        points.truncate(points.len().saturating_sub(1));
                        points.extend(span_points(kv, &row, span));
                    }
                    points
                })
                .collect()
        }
    };
    let nv = rows.first()?.len();
    let add_u = bezier_insertions(ku)?;
    let columns: Vec<Vec<Control<T, 4>>> = (0..nv)
        .map(|j| refined(ku, rows.iter().map(|r| r[j]).collect(), &add_u))
        .collect::<Option<_>>()?;
    let nu = columns.first()?.len();
    // The hull needs every weight shown positive: a net cut through
    // weights not shown so (an enclosure reaching zero) is not read.
    if !columns.iter().flatten().all(|h| h[3].structure_positive()) {
        return None;
    }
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
            cells.push(Patch {
                rect: Rect {
                    u: (bu[i], bu[i + 1]),
                    v: (bv[j], bv[j + 1]),
                },
                pu,
                pv,
                net,
                centre,
            });
        }
    }
    Some(cells)
}

/// Whether the mutant `site` is named at compile time
/// (`SPLINE_TRIM_MUTANT`, `option_env!` because
/// `scripts/gates/no-ambient-env.sh` forbids a runtime read): one
/// reading made wrong at a time, each refused by a row in
/// `spline_region_rows`.
#[cfg(test)]
fn mutant(site: &str) -> bool {
    debug_assert!(MUTANTS.contains(&site), "an unlisted mutant site: {site}");
    option_env!("SPLINE_TRIM_MUTANT") == Some(site)
}

/// Every site [`mutant`] answers for: a piece's box of its nodes'
/// middles, not their enclosures, a halving's step spelled in another
/// order, a fit's boundary read at the unpadded band, a loop's fit
/// dropped from its chain, and a fit's ring in a fit's trim charged one
/// of the two.
#[cfg(test)]
const MUTANTS: [&str; 5] = [
    "spline-trim-node-middle",
    "spline-trim-step-reordered",
    "spline-trim-fit-unpadded",
    "spline-trim-chain-fit-dropped",
    "spline-trim-ring-fits-as-one",
];

/// The interior knots of `knots` to insert so each reaches multiplicity
/// `p`, the breaks of a Bézier decomposition; `None` past `p` or at a
/// knot with no value.
fn bezier_insertions<T: Decide>(knots: &Knots<T>) -> Option<Vec<f64>> {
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
    Some(add)
}

/// **One piece of the trim's chain**: a rational Bézier curve in the
/// chart, about the trim's origin ([`Trim::origin`]), its control points
/// in homogeneous form at the chart's value scalar `S`: points at `f64`,
/// computed as if exact; enclosures at `Interval`, each step in its own
/// arithmetic, so every box read off it holds the curves it stands for.
#[derive(Clone, Debug)]
pub(crate) struct Piece<S> {
    pub(crate) net: Vec<Node<S>>,
}

/// A piece's control point in homogeneous form, `[w·u, w·v, w]`.
pub(crate) type Node<S> = [S; 3];

impl<S: Decide<Value = S>> Piece<S> {
    pub(crate) fn segment(a: Node<S>, b: Node<S>) -> Self {
        Self { net: vec![a, b] }
    }

    /// The chart point `p`, exact.
    #[cfg(test)]
    pub(crate) fn vertex(p: [f64; 2]) -> Node<S> {
        [S::from_f64(p[0]), S::from_f64(p[1]), S::one()]
    }

    /// A node out of homogeneous form, on its bracket's middle: at `f64`
    /// the point itself.
    fn point(h: Node<S>) -> [f64; 2] {
        [h[0] / h[2], h[1] / h[2]].map(middle)
    }

    pub(crate) fn first(&self) -> Node<S> {
        self.net[0]
    }

    pub(crate) fn last(&self) -> Node<S> {
        self.net[self.net.len() - 1]
    }

    fn ends(&self) -> ([f64; 2], [f64; 2]) {
        (Self::point(self.first()), Self::point(self.last()))
    }

    /// Where the piece starts at every member: its first node's box.
    pub(crate) fn start_box(&self) -> Option<Rect> {
        Self::segment(self.first(), self.first()).bbox()
    }

    /// **The hull of the nodes out of homogeneous form**, which holds the
    /// piece (the convex-hull property, every weight positive): each
    /// node's `h/w` at the scalar, read as its bracket. `None` for a
    /// weight not shown positive or a coordinate with no value.
    pub(crate) fn bbox(&self) -> Option<Rect> {
        let mut r = Rect::point(f64::INFINITY, f64::INFINITY);
        r.u.1 = f64::NEG_INFINITY;
        r.v.1 = f64::NEG_INFINITY;
        for &[x, y, w] in &self.net {
            if !w.structure_positive() {
                return None;
            }
            let held = |c: S| -> Option<(f64, f64)> {
                let (lo, hi) = (c / w).structure_ends().map(geom_core::Ends::pair)?;
                #[cfg(test)]
                if mutant("spline-trim-node-middle") {
                    let m = geom::bracket_mid((lo, hi));
                    return Some((m, m));
                }
                (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
            };
            let (u, v) = (held(x)?, held(y)?);
            r.u = (r.u.0.min(u.0), r.u.1.max(u.1));
            r.v = (r.v.0.min(v.0), r.v.1.max(v.1));
        }
        Some(r)
    }

    /// The two halves of the piece's parameter, by de Casteljau, each step
    /// the kernel's one ([`SpanLocate::homogeneous_step`]) at the half.
    pub(crate) fn halves(&self) -> (Self, Self) {
        let half = S::from_f64(0.5);
        let step = |x: S, y: S| {
            #[cfg(test)]
            if mutant("spline-trim-step-reordered") {
                return (x + y) * half;
            }
            S::homogeneous_step(x, y, half)
        };
        let n = self.net.len() - 1;
        let mut row = self.net.clone();
        let (mut lo, mut hi) = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
        for level in 0..=n {
            lo.push(row[0]);
            hi.push(row[n - level]);
            for i in 0..n - level {
                row[i] = core::array::from_fn(|c| step(row[i][c], row[i + 1][c]));
            }
        }
        hi.reverse();
        (Self { net: lo }, Self { net: hi })
    }

    fn reversed(mut self) -> Self {
        self.net.reverse();
        self
    }

    /// The piece moved by `(du, dv)`, each a whole number of its channel's
    /// periods at the scalar: `h_c + d_c·w`.
    pub(crate) fn shifted(&self, [du, dv]: [S; 2]) -> Self {
        Self {
            net: self
                .net
                .iter()
                .map(|&[x, y, w]| [x + du * w, y + dv * w, w])
                .collect(),
        }
    }
}

/// **A face's trim in its spline chart** (module docs): every loop's
/// chain, each ring lifted into the outer loop's cover.
pub(crate) struct Trim<S> {
    /// Every chain's pieces, about [`Self::origin`].
    pieces: Vec<Piece<S>>,
    /// The box of every piece, about the origin.
    reach: Rect,
    /// The chart's knot domain, about the origin.
    domain: Rect,
    /// **The point of the chart the trim is held about**: the start of
    /// its knot domain, `(u₀, v₀)`, read once per chart. A query is moved
    /// by it on entry ([`Self::place`]) and each image's control points
    /// before they are cut, so they are read at the domain's own size
    /// wherever the domain lies: within a factor of two of the start the
    /// move is exact (Sterbenz), and elsewhere it rounds at the point's
    /// distance from the start. The pieces were moved by it at the
    /// scalar; a query, an `f64` place, by its value ([`Self::origin_value`]).
    origin: [S; 2],
    /// The chart's period in each channel it is decided closed in: a
    /// ring's shift is a whole number of them at the scalar, and a query's
    /// copies are read a value apart ([`Self::period_values`]).
    periods: [Option<S>; 2],
    /// The piece visits one query's reading may make.
    piece_visits: usize,
    /// What a reading is charged where a piece is a fit's
    /// ([`geom_brep::Pcurve::Fitted`]): the boundary it stands for is
    /// within the fit's envelope of it, which its check decided within the
    /// band's zero threshold, so a reading at the band, a ring's place in
    /// the cover included, is read at the band padded by that threshold
    /// ([`geom_brep::FitAllowance::clearance_band`]) and is the side every
    /// admitted fit gives (DL5.2, DL5.3). One whose clearance was measured
    /// against the fit itself is not ([`ChartBands::clear`]). Set from the
    /// chains alone ([`Chain`]).
    allowance: Option<geom_brep::FitAllowance>,
    /// The stretch that bounds every window of the chart, where one does
    /// ([`screw_stretch`]).
    stretch: Option<geom_brep::ChartStretchInf<S>>,
}

/// **A loop's chain in a trim's chart** ([`TrimChart::chain`]): its
/// pieces, and the allowance a fit among its rows charges every reading
/// of a trim it bounds: the one place a trim learns it holds a fit.
#[derive(Clone)]
pub(crate) struct Chain<S> {
    /// The pieces, in the loop's walk, about the trim's origin.
    pieces: Vec<Piece<S>>,
    /// [`geom_brep::FitAllowance::of_image`] of a fit among its rows.
    allowance: Option<geom_brep::FitAllowance>,
}

#[cfg(test)]
impl<S> Chain<S> {
    /// A chain of stated pieces, no fit among them.
    pub(crate) fn stated(pieces: Vec<Piece<S>>) -> Self {
        Self {
            pieces,
            allowance: None,
        }
    }
}

/// **The chart a trim is read in**: its periods, its knot domain and
/// the origin its trim is held about ([`Trim::origin`]).
struct TrimChart<T> {
    /// The chart's period in each channel it is decided closed in.
    periods: [Option<T>; 2],
    /// The chart's knot domain.
    domain: Rect,
    /// The domain's start, the knots `(u₀, v₀)`.
    start: [T; 2],
    /// The band the trim is read at, which a fit's allowance is of.
    band: Band,
}

/// A loop's chain and the deck it winds by ([`TrimChart::chain_wound`]).
type WoundChain<S> = (Vec<Piece<S>>, Deck);

impl<T: Decide> TrimChart<T> {
    /// The chart of `surface`, a spline `chart`; [`SplineTrimGap::Periods`]
    /// where a channel the chart is decided closed in states no period or
    /// another one.
    fn of(
        surface: &Surface<T>,
        chart: &NurbsSurface<T>,
        band: Band,
    ) -> Result<Self, SplineTrimGap> {
        // The lift moves a row by the periods the chart STATES
        // ([`crate::pcurves::Lift::read`]), and a copy of a query is read a
        // period apart only on a channel the chart is DECIDED closed in.
        // The two agree wherever an element carries a period, since only
        // a net decided closed carries one; a channel where they part is
        // refused below, row by row.
        let (stated, owned) = (
            crate::pcurves::ChartPeriods::stated(surface),
            crate::pcurves::ChartPeriods::of(surface, band),
        );
        let mut periods = [None, None];
        for (k, (s, o)) in [(stated.u(), owned.u()), (stated.v(), owned.v())]
            .into_iter()
            .enumerate()
        {
            if let Some(o) = o {
                let s = s.ok_or(SplineTrimGap::Periods)?.length();
                #[allow(clippy::float_cmp)] // one knot domain's length, read twice
                let agree = s.value_channel() == o.length().value_channel();
                if !agree {
                    return Err(SplineTrimGap::Periods);
                }
                periods[k] = Some(s);
            }
        }
        let (u0, u1) = chart.knot_values_u().domain();
        let (v0, v1) = chart.knot_values_v().domain();
        let domain = Rect {
            u: (u0.value_channel(), u1.value_channel()),
            v: (v0.value_channel(), v1.value_channel()),
        };
        Ok(Self {
            periods,
            domain,
            start: [u0, v0],
            band,
        })
    }

    /// **A loop's chain in this chart**, about its origin: each row of
    /// `lift` as its image's pieces over its edge's span, in its walk's
    /// direction, and the gap at each joint closed by a segment.
    ///
    /// # Errors
    ///
    /// [`SplineTrimGap`]: the lift is empty, lacks a joint element or
    /// winds; a row is moved by a period on a channel the chart is not
    /// decided closed in, or onto the twin sheet; or an image has no
    /// piece reading.
    fn chain(&self, body: &Body<T>, lift: &Lift<T>) -> Result<Chain<T::Value>, SplineTrimGap> {
        if !self.winding(body, lift)?.is_zero() {
            return Err(SplineTrimGap::NoClosedLift);
        }
        // A fit among the rows charges every reading of the trim this
        // loop is part of, read off the arm, here alone.
        let allowance = lift
            .iter()
            .find_map(|row| geom_brep::FitAllowance::of_image(row.image.stored_form(), self.band));
        #[cfg(test)]
        let allowance = allowance.filter(|_| !mutant("spline-trim-chain-fit-dropped"));
        self.chain_wound(body, lift)
            .map(|(pieces, _)| Chain { pieces, allowance })
    }

    /// How far `lift`'s loop winds: its joint elements composed once
    /// around. A skipped placeholder's joints are the identity
    /// (`Lift::read_past_placeholders`), so the members' elements wind
    /// as the whole loop's.
    ///
    /// # Errors
    ///
    /// [`SplineTrimGap::NoClosedLift`]: the lift is empty or lacks a
    /// joint element.
    fn winding(&self, body: &Body<T>, lift: &Lift<T>) -> Result<Winding, SplineTrimGap> {
        if lift.is_empty() {
            return Err(SplineTrimGap::NoClosedLift);
        }
        let elements: Option<Vec<_>> = lift.iter().map(|r| body.joint(r.half_edge)).collect();
        Ok(Winding::of(elements.ok_or(SplineTrimGap::NoClosedLift)?))
    }

    /// **A loop's chain, closed or winding**: [`TrimChart::chain`]'s, and
    /// the deck the loop winds by, its chain closed onto its start moved
    /// by that deck, so a loop that winds a closed channel runs exactly
    /// whole periods along it.
    ///
    /// # Errors
    ///
    /// [`TrimChart::chain`]'s, but a loop that winds a channel the chart
    /// is decided closed in reads; one through the twin sheet, or along a
    /// channel with no period, is [`SplineTrimGap::NoClosedLift`].
    fn chain_wound(
        &self,
        body: &Body<T>,
        lift: &Lift<T>,
    ) -> Result<WoundChain<T::Value>, SplineTrimGap> {
        let deck = self.winding(body, lift)?.deck;
        let period = |k: usize, n: i32| -> Result<T::Value, SplineTrimGap> {
            if n == 0 {
                return Ok(T::Value::zero());
            }
            let p = self.periods[k].ok_or(SplineTrimGap::NoClosedLift)?;
            Ok(T::without_tangent(p) * T::Value::integer(n))
        };
        if deck.twin {
            return Err(SplineTrimGap::NoClosedLift);
        }
        let shift = [period(0, deck.u)?, period(1, deck.v)?];
        let mut chain: Vec<Piece<T::Value>> = Vec::new();
        for (i, row) in lift.iter().enumerate() {
            if (row.lift.u != 0 && self.periods[0].is_none())
                || (row.lift.v != 0 && self.periods[1].is_none())
                || row.lift.twin
            {
                return Err(SplineTrimGap::Moved);
            }
            // An iso image's two ends, in its edge's forward order, as
            // the lift reads its joints: a corner's meet where a row
            // meets a column.
            let (entry, exit) = (lift.joint_point(i), lift.exit_point(i));
            let ends = if row.plus {
                [entry, exit]
            } else {
                [exit, entry]
            };
            let mut run = image_pieces(row.image.stored_form(), row.params(), ends, self.start)
                .ok_or(SplineTrimGap::NoPieces)?;
            // A fit read beside its deck element (DL5.3): the stored fit's
            // pieces moved by the translation the element names, whole
            // periods of channels the chart is decided closed in (refused
            // above otherwise), at the scalar, as a ring's are
            // ([`Piece::shifted`]).
            if let Some((_, by)) = row.image.beside() {
                let d = [T::without_tangent(by.x), T::without_tangent(by.y)];
                run = run.iter().map(|p| p.shifted(d)).collect();
            }
            if !row.plus {
                run = run.into_iter().rev().map(Piece::reversed).collect();
            }
            close_gap(
                &mut chain,
                run.first().ok_or(SplineTrimGap::NoPieces)?.first(),
            );
            chain.extend(run);
        }
        let start = chain.first().ok_or(SplineTrimGap::NoPieces)?.first();
        let start = if deck == Deck::IDENTITY {
            start
        } else {
            Piece::segment(start, start).shifted(shift).first()
        };
        close_gap(&mut chain, start);
        Ok((chain, deck))
    }

    /// The trim the chain `chain`, cut in this chart about its start,
    /// bounds ([`Trim::from_pieces`]), held about that same start, and
    /// charged by a fit among its rows ([`Chain`]).
    fn trim(&self, chain: Chain<T::Value>, piece_visits: usize) -> Option<Trim<T::Value>> {
        Some(
            Trim::from_pieces(
                chain.pieces,
                self.domain,
                self.start.map(T::without_tangent),
                self.periods.map(|p| p.map(T::without_tangent)),
                piece_visits,
            )?
            .charged(chain.allowance),
        )
    }
}

/// **The ring door's spline arm** ([`crate::Body::face_lift`]): the deck
/// that moves each of `rings` (each ring and its lift as read) into the
/// region `outer`, the lift of `face`'s outer loop, bounds, decided by
/// the ring rule against the outer loop's trim alone
/// ([`Trim::ring_shift`]), the one the trim places its own rings by.
///
/// The door's lifts are [`Lift::read`]'s, the trim's own
/// [`Lift::read_past_placeholders`]'s. At rest the two are one lift, so
/// a ring with rows gets the deck here that [`Trim::with_rings`] moves it by. A ring
/// with no row (a lone vertex) bounds no area: the trim leaves it out,
/// and the door answers [`RingPlacementError::RingEmpty`] for it before
/// this arm is reached, a point having no deck to be moved by. A loop
/// through a placeholder has no `Lift::read`, so on such a face the door
/// answers [`RingPlacementError::Gap`] before this arm is reached.
///
/// # Errors
///
/// [`RingPlacementError::SplineTrimUnread`] where the chart, the outer
/// loop's trim or a ring's chain is not read, with its cause; the rule's miss for the first ring it
/// places nowhere, or more than once.
pub(crate) fn ring_decks<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    outer: &Lift<T>,
    rings: &[(LoopKey, &Lift<T>)],
    band: Band,
) -> Result<Vec<Deck>, RingPlacementError> {
    let unread =
        |ring: Option<LoopKey>| move |cause| RingPlacementError::SplineTrimUnread { ring, cause };
    let Ok(surface) = body.proven_face(face).surface() else {
        return Err(unread(None)(SplineTrimGap::Pending));
    };
    let Some(chart) = surface.spline_chart() else {
        unreachable!("the spline arm is reached on a spline chart")
    };
    let cells =
        bezier_cells(&chart.value_view()).ok_or_else(|| unread(None)(SplineTrimGap::NoCells))?;
    let sheet = TrimChart::of(surface, chart, band).map_err(unread(None))?;
    let trim = sheet
        .trim(
            sheet.chain(body, outer).map_err(unread(None))?,
            PIECE_VISITS,
        )
        .ok_or_else(|| unread(None)(SplineTrimGap::NoBox))?;
    rings
        .iter()
        .map(|&(ring, lift)| {
            let chain = sheet.chain(body, lift).map_err(unread(Some(ring)))?;
            let Some(first) = chain.pieces.first() else {
                unreachable!("a chain read is not empty")
            };
            let at = first
                .start_box()
                .ok_or_else(|| unread(Some(ring))(SplineTrimGap::NoBox))?;
            let read = trim.ring_shift(&cells, (at, chain.allowance), band);
            crate::pcurves::placed::<T>(read, ring, band)
        })
        .collect()
}

/// Why [`chart_side`] reads no side off a face's loops: the list
/// `ValidationError::CurvedSenseInverted`'s exemptions cite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ChartSideUnread {
    /// The face is not on a spline chart.
    NotSpline,
    /// A loop's stored rows do not lift ([`Lift::read`]): a row unstored,
    /// or a joint element missing.
    Unlifted,
    /// The chart or a loop's chain is not read ([`TrimChart::of`],
    /// [`TrimChart::chain_wound`]): the face is pending (`Pending`);
    /// the chart is decided closed in a channel it states no period for,
    /// or another (`Periods`); the outer loop lifts to no row, the loops'
    /// windings do not sum to zero, or they wind both channels, through
    /// the twin sheet, or one channel of a chart closed in both
    /// (`NoClosedLift`); a row is moved by a period the chart does not
    /// decide closed, or onto the twin sheet (`Moved`); an image is of a
    /// kind the trim reads no pieces of (`NoPieces`); a node's weight is
    /// not shown positive, or a coordinate has no finite bracket
    /// (`NoBox`); the chart's Bézier cells do not cut, so no tile is read
    /// over them (`NoCells`).
    Chain(SplineTrimGap),
    /// The loops' metric width has no bound ([`Tiling`],
    /// [`chart_winding_by`]): the window overlaps no cell with area; a cell
    /// or a quarter of one is not a surface; a tile's speeds have no
    /// finite upper bound; no tile reads a positive area element by the
    /// finest rung; or a piece of boundary reaches past the domain on a
    /// channel the chart is not closed in, where no tile is.
    NoLever,
    /// **Any `NoLever` cause, or a suspected fold, where the quartering
    /// stopped at [`TILE_READS`]** rather than at the finest rung's depth:
    /// no tile reads a positive element, a piece of boundary has no speed
    /// bound (a box past an open channel's domain among them), or a pair
    /// of tiles reads a fold that may rest on a tile the budget left
    /// whole. The reading ran out of its budget. This is the one home of
    /// which of `NoLever`, `Spent` and `Fold` an unread margin is named;
    /// [`chart_winding_by`] and `ValidationError::CurvedSenseInverted`
    /// point here.
    Spent,
    /// Two tiles that share an edge read `S_u × S_v` against itself where
    /// the element vanishes ([`Tiling::folds`]), with the budget left: the
    /// chart folds over the window, so its orientation is not one over the
    /// region, nor the chart area's sign the face's side
    /// ([`chart_winding_by`]).
    Fold,
    /// The bound on the region's metric mean width is decided `Zero`: in
    /// band, so the traversal encodes no side the gate holds a bit
    /// against. The region itself may be wider; only its bound is in
    /// band.
    Thin,
    /// The metered area's enclosure is still in band at the finest cut
    /// the ladder reaches (its last rung, or the last under
    /// [`AREA_PIECES`]), so the decision escalates.
    Undecided,
}

/// **One rung of the chart ladder** ([`chart_winding_by`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rung {
    /// How many times each curved piece is halved: its own count, not the
    /// planar ladder's pieces per edge, since a rung doubles every curved
    /// piece of every loop at once.
    halvings: usize,
    /// How many times a tile may have been quartered ([`Tiling`]).
    depth: usize,
}

/// The chart ladder's rungs, coarse to fine, the chains as stored and
/// the cells as cut first.
const CHART_RUNGS: [Rung; 7] = [
    Rung {
        halvings: 0,
        depth: 0,
    },
    Rung {
        halvings: 2,
        depth: 1,
    },
    Rung {
        halvings: 4,
        depth: 2,
    },
    Rung {
        halvings: 7,
        depth: 3,
    },
    Rung {
        halvings: 10,
        depth: 4,
    },
    Rung {
        halvings: 12,
        depth: 5,
    },
    Rung {
        halvings: 13,
        depth: 6,
    },
];

/// **The curved pieces one face's reading may cut its chains into**, in
/// all. Straight pieces are never cut and cost nothing. Where a rung
/// would cut past it, the reading stops at the finest cut reached and
/// that cut's enclosure answers that rung and every finer one: its side
/// where it decides, `Undecided` (exempt) only where it is still in
/// band.
const AREA_PIECES: usize = 1 << 12;

/// **The side of a spline face its loops' traversal encodes**: the sign
/// of their signed area in the face's chart, Green's `½∮(u dv − v du)`
/// over every loop's chain ([`TrimChart::chain`]), metered to a lower
/// bound on the region's mean width in metres and decided as the planar
/// arm's winding is
/// ([`crate::loop_winding::winding_refined`], `LoopWindingRead::RingRun`):
/// a `Zero` there is a region thinner than the band, exempt. A loop that
/// runs counterclockwise in `(u, v)` has its interior on the left about
/// the chart normal `S_u × S_v`, so `Positive` claims the face's outward
/// normal is the chart normal: the orientation the spline flux lanes
/// take (`quad_lane`'s rectangle `Turn`, the trimmed lane's chord
/// polygon), which read it uncertified. A face with a ring has each
/// loop's own side read as well before its flux is ([`loops::loops_bound_a_region`]).
///
/// Where every loop closes the area is Green's form. Where loops wind a
/// closed channel (a seamless tube's rims) they bound no chart polygon;
/// where their windings sum to zero along one channel of a chart open
/// across it, the area is the strip form ([`AreaForm::Strip`]), the form
/// a cylinder face's side is read by. Any other winding is exempt
/// ([`strip_channel`]).
///
/// `band` decides two things: whether the chart is closed in a channel
/// ([`TrimChart::of`]), and the side, held against it as that width,
/// read over the tiles of the chains' window ([`Tiling`]).
///
/// # Errors
///
/// [`ChartSideUnread`], each variant its cause.
pub(crate) fn chart_side<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Sign, ChartSideUnread> {
    let view = body.proven_face(face);
    let surface = view
        .surface()
        .map_err(|_| ChartSideUnread::Chain(SplineTrimGap::Pending))?;
    let chart = surface.spline_chart().ok_or(ChartSideUnread::NotSpline)?;
    let sheet = TrimChart::of(surface, chart, band).map_err(ChartSideUnread::Chain)?;
    let (mut pieces, mut decks) = (Vec::new(), Vec::new());
    for (lk, _, role) in view.loops() {
        let lift = Lift::read(body, lk).map_err(|_| ChartSideUnread::Unlifted)?;
        // A ring with no row is a point and bounds no area.
        if lift.is_empty() && !role.is_outer() {
            continue;
        }
        let (chain, deck) = sheet
            .chain_wound(body, &lift)
            .map_err(ChartSideUnread::Chain)?;
        pieces.extend(chain);
        decks.push(deck);
    }
    let strip = strip_channel(&decks, sheet.periods.map(|p| p.is_some()))
        .map_err(ChartSideUnread::Chain)?;
    // A screw's wall has one tile of its own, read off its section; any
    // other chart is cut into its cells.
    let tiles = |window, periods| match Tiling::<T::Value>::of_screw(surface, window, periods) {
        Some(one) => Ok(one),
        None => {
            screw_took_general_route(surface, "the side of a face's chart");
            let cells = bezier_cells(&chart.value_view())
                .ok_or(ChartSideUnread::Chain(SplineTrimGap::NoCells))?;
            Tiling::of(&cells, window, periods)
        }
    };
    loops_side(&sheet, pieces, tiles, strip, band)
}

/// [`chart_side`]'s reading of the chains `pieces` on `sheet`, whose
/// tiles over a window `tiles` gives: the strip form along the channel `strip`
/// where the loops wind it, Green's where they close.
///
/// # Errors
///
/// [`chart_side`]'s, past the chart's and the chains' own.
fn loops_side<T: Decide>(
    sheet: &TrimChart<T>,
    pieces: Vec<Piece<T::Value>>,
    tiles: impl FnOnce(Rect, [Option<f64>; 2]) -> Result<Tiling<T::Value>, ChartSideUnread>,
    strip: Option<Channel>,
    band: Band,
) -> Result<Sign, ChartSideUnread> {
    // The window the chains reach, in the chart's own coordinates (the
    // pieces are held about its start, moved back outward), and its
    // tiles, read in the chart's cover.
    let gap = ChartSideUnread::Chain(SplineTrimGap::NoBox);
    let reach = Trim::<T::Value>::reach_of(&pieces).ok_or(gap)?;
    let [ou, ov] = sheet.start;
    let origin = [
        ou.structure_ends().map(geom_core::Ends::pair).ok_or(gap)?,
        ov.structure_ends().map(geom_core::Ends::pair).ok_or(gap)?,
    ];
    let window = moved_out(reach, origin);
    let periods = sheet.periods.map(|p| p.map(T::value_channel));
    let tiling = tiles(window, periods)?.held_about(origin);
    // The strip form's anchor: the middle of the levels the chains reach.
    let form = match strip {
        None => AreaForm::Green,
        Some(along) => AreaForm::Strip {
            along,
            anchor: match along {
                Channel::U => geom_core::mid_param(reach.v.0, reach.v.1),
                Channel::V => geom_core::mid_param(reach.u.0, reach.u.1),
            },
        },
    };
    chart_winding_by(pieces, tiling, band, form)
}

/// A chart channel ([`AreaForm::Strip`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    U,
    V,
}

/// **How a face's chains are summed to their area** ([`chart_winding_by`]).
#[derive(Clone, Copy, Debug)]
enum AreaForm {
    /// Every loop closes in the chart: Green's `½∮(u dv − v du)`, each
    /// chord's term its ends' cross product.
    Green,
    /// Some loop winds the closed channel `along`, and the loops' windings
    /// sum to zero: the strip form ([`geom_brep::props::strip_area`]),
    /// `−∮ v du` along `u` and `∮ u dv` along `v`, each chord a run at its
    /// ends' mean level, about `anchor` (in the pieces' held coordinates).
    /// On a closed loop the strip form is Green's area. On a winding chain
    /// closed onto its start moved by its whole periods it is the same
    /// from any start, and over chains whose advances sum to zero it is
    /// the same about any anchor, both exactly in the reals. The moved
    /// start rounds, by up to half an ulp of `u`, so the advances sum to
    /// that and the anchor biases the area by about that times the
    /// window's half-height. Why no guard is owed: at `Interval` the moved
    /// start is an enclosure, so the bias lies inside the area's own
    /// enclosure; at `f64` the module reads its values as exact
    /// (DESIGN `[simple.conditioned]`), and a half-ulp of a stored
    /// coordinate is the rounding the run's admission rule
    /// (`geom_core::tolerance::admissible`) holds under ε.
    Strip { along: Channel, anchor: f64 },
}

/// The channel a face's loops wind, each loop's winding one of `decks`,
/// on a chart decided closed in each channel `closed` says: `None` where
/// every loop closes.
///
/// # Errors
///
/// [`SplineTrimGap::NoClosedLift`]: the windings do not sum to zero, so
/// the loops bound no region of the chart; the loops wind both channels;
/// or the chart is closed across the channel they wind as well, where
/// each loop's lift starts on its own sheet of that channel and which of
/// the two regions between them they bound is not read off their levels.
fn strip_channel(decks: &[Deck], closed: [bool; 2]) -> Result<Option<Channel>, SplineTrimGap> {
    let (u, v) = decks.iter().fold((0_i64, 0_i64), |(u, v), d| {
        (u + i64::from(d.u), v + i64::from(d.v))
    });
    let (along_u, along_v) = (
        decks.iter().any(|d| d.u != 0),
        decks.iter().any(|d| d.v != 0),
    );
    match (along_u, along_v) {
        _ if u != 0 || v != 0 => Err(SplineTrimGap::NoClosedLift),
        (false, false) => Ok(None),
        (true, false) if !closed[1] => Ok(Some(Channel::U)),
        (false, true) if !closed[0] => Ok(Some(Channel::V)),
        _ => Err(SplineTrimGap::NoClosedLift),
    }
}

/// **`r` moved by `origin`, rounded outward**: added (`Toward::Chart`, held
/// coordinates to the chart's) or taken away (`Toward::Held`, the chart's to
/// held), each end by the origin bracket's end that moves it furthest. The
/// one home of the step: the window and the tiles' places in the cover
/// ([`moved_out`]), and the domain and the tiles as the chains are held
/// ([`held_out`]). An unbounded end (a row's stated tile) stays unbounded.
fn shifted_out(r: Rect, origin: [(f64, f64); 2], by: Toward) -> Rect {
    let at = |(a, b): (f64, f64), (o0, o1): (f64, f64)| {
        let point = |x: f64| Interval::from_bounds(x, x);
        let end = |x: f64, o: f64, low: bool| {
            if !x.is_finite() {
                return x;
            }
            let moved = match by {
                Toward::Chart => point(x) + point(o),
                Toward::Held => point(x) - point(o),
            };
            if low {
                certified_lo(moved)
            } else {
                certified_hi(moved)
            }
        };
        match by {
            Toward::Chart => (end(a, o0, true), end(b, o1, false)),
            Toward::Held => (end(a, o1, true), end(b, o0, false)),
        }
    };
    Rect {
        u: at(r.u, origin[0]),
        v: at(r.v, origin[1]),
    }
}

/// Which way [`shifted_out`] moves a rectangle.
#[derive(Clone, Copy)]
enum Toward {
    /// Held coordinates to the chart's: the origin added.
    Chart,
    /// The chart's to held coordinates: the origin taken away.
    Held,
}

/// `r`, a chart rectangle, as the chains are held about `origin`
/// ([`shifted_out`]).
fn held_out(r: Rect, origin: [(f64, f64); 2]) -> Rect {
    shifted_out(r, origin, Toward::Held)
}

/// `held`, a box held about `origin`, in the chart's coordinates
/// ([`shifted_out`]).
fn moved_out(held: Rect, origin: [(f64, f64); 2]) -> Rect {
    shifted_out(held, origin, Toward::Chart)
}

/// **The quarter reads one face's reading may make**, past its first
/// tiling: a work bound on the quartering alone, so the first tiling stays
/// linear in the cells the window meets. Where a quartering would pass
/// it, no tile is quartered again; a reading that then has no floor or no
/// speed bound is `Spent`.
const TILE_READS: usize = 64;

/// A chart rectangle's area, enclosed.
fn rect_area(r: Rect) -> Interval {
    let side = |(a, b): (f64, f64)| Interval::from_bounds(b, b) - Interval::from_bounds(a, a);
    side(r.u) * side(r.v)
}

/// Whether `a` and `b` meet, edges included.
fn touches(a: Rect, b: Rect) -> bool {
    a.u.0 <= b.u.1 && b.u.0 <= a.u.1 && a.v.0 <= b.v.1 && b.v.0 <= a.v.1
}

/// Whether `a` and `b` share a stretch of edge, not a corner alone.
fn borders(a: Rect, b: Rect) -> bool {
    let run = |(a0, a1): (f64, f64), (b0, b1): (f64, f64)| a0.max(b0) < a1.min(b1);
    #[allow(clippy::float_cmp)] // two tiles' sides, each a cut of the same cell's
    let meet = |(a0, a1): (f64, f64), (b0, b1): (f64, f64)| a1 == b0 || b1 == a0;
    (run(a.u, b.u) && meet(a.v, b.v)) || (run(a.v, b.v) && meet(a.u, b.u))
}

/// **One tile of the chains' window** ([`Tiling`]): where it lies in the
/// chart's cover, its chart area, a lower bound on the chart's area
/// element `|S_u × S_v|` over it (zero where none is shown positive),
/// upper bounds on `|S_u|` and `|S_v|` over it, how many times it was
/// quartered, and the direction of `S_u × S_v` at its middle on the value
/// channel (`None` where it is zero or has no value).
#[derive(Clone, Copy, Debug)]
struct Tile {
    rect: Rect,
    area: Interval,
    element: f64,
    sup: [f64; 2],
    depth: usize,
    normal: Option<[f64; 3]>,
}

impl Tile {
    /// A stated tile over `rect`, for a row that states its terms.
    #[cfg(test)]
    fn over(rect: Rect, area: f64, element: f64, sup: [f64; 2]) -> Self {
        Self {
            rect,
            area: Interval::from_bounds(area, area),
            element,
            sup,
            depth: 0,
            normal: None,
        }
    }

    /// [`Self::over`] a rectangle every chain meets.
    #[cfg(test)]
    fn anywhere(area: f64, element: f64, sup: [f64; 2]) -> Self {
        let all = (f64::NEG_INFINITY, f64::INFINITY);
        Self::over(Rect { u: all, v: all }, area, element, sup)
    }
}

/// A tile, and the cell it was read off, a whole number of periods from
/// its place in the cover (`None` for a row's stated tile).
struct Leaf<T: Decide<Value = T>> {
    tile: Tile,
    /// The tile's rect as the chains are held ([`held_out`]), set when the
    /// tiling is held ([`Tiling::held_about`]) and on each quarter after.
    held: Rect,
    cell: Option<(Patch<T>, (f64, f64))>,
}

/// **The chains' window cut into tiles**, each read for its area element
/// and its speeds ([`geom_brep::chart_stretch_inf`]). The window is read
/// in the chart's cover: on a channel the chart is closed in, each part
/// of it is tiled by the cell it wraps onto a whole number of periods
/// away (as [`Trim::copies`] reads a query's copies); on a channel it is
/// not, the part past the domain is no tile's (`uncovered`), and a piece
/// of boundary there has no speed bound. A tile is quartered where it
/// costs the margin ([`chart_winding_by`]), under [`TILE_READS`].
struct Tiling<T: Decide<Value = T>> {
    /// The knot domain, and the period of each channel the chart is
    /// decided closed in.
    domain: Rect,
    periods: [Option<f64>; 2],
    /// Where the chains are held: the chart coordinates of their origin,
    /// bracketed.
    origin: [(f64, f64); 2],
    /// The domain as the chains are held ([`held_out`]): a chain's
    /// coordinate on the domain's end is held by the same step, so it is
    /// inside at `f64` as at `Interval`; the tiles are matched held the
    /// same way.
    held_domain: Rect,
    /// An upper bound on the window's area past the domain on a channel
    /// the chart is not closed in.
    uncovered: f64,
    leaves: Vec<Leaf<T>>,
    /// The quarter reads made, against [`TILE_READS`], and whether a
    /// quartering was refused for want of them.
    spent: usize,
    exhausted: bool,
}

impl<T: Decide<Value = T>> Tiling<T> {
    /// The window `window` of the chart cut into `cells`, closed with
    /// period `periods[k]` along each channel `k` that has one.
    ///
    /// # Errors
    ///
    /// `NoLever` where the window overlaps no cell with area, a cell is
    /// not a surface, or a speed has no finite upper bound.
    fn of(
        cells: &[Patch<T>],
        window: Rect,
        periods: [Option<f64>; 2],
    ) -> Result<Self, ChartSideUnread> {
        let no = ChartSideUnread::NoLever;
        let domain = cells
            .iter()
            .map(|c| c.rect)
            .reduce(|a, b| Rect {
                u: (a.u.0.min(b.u.0), a.u.1.max(b.u.1)),
                v: (a.v.0.min(b.v.0), a.v.1.max(b.v.1)),
            })
            .ok_or(no)?;
        let periods = periods.map(|p| p.filter(|p| p.is_finite() && *p > 0.0));
        // The shifts a cell is read at: every whole number of periods
        // that brings it into the window on a closed channel, as many as
        // a query's copies ([`COPIES`]).
        let shifts = |k: usize, (w0, w1): (f64, f64), (d0, d1): (f64, f64)| -> Vec<f64> {
            let Some(p) = periods[k] else {
                return vec![0.0];
            };
            // The two spare ones beside the most copies a query is read at.
            periods_onto((d0, d1), (w0, w1), p)
                .take(COPIES + 3)
                .map(|n| n * p)
                .collect()
        };
        let (su, sv) = (shifts(0, window.u, domain.u), shifts(1, window.v, domain.v));
        let mut tiling = Self {
            domain,
            periods,
            origin: [(0.0, 0.0); 2],
            held_domain: domain,
            uncovered: 0.0,
            leaves: Vec::new(),
            spent: 0,
            exhausted: false,
        };
        for cell in cells {
            for &du in &su {
                for &dv in &sv {
                    let Some(part) = cell.rect.shifted(du, dv).overlap(window) else {
                        continue;
                    };
                    let own = Rect {
                        u: (
                            (part.u.0 - du).max(cell.rect.u.0),
                            (part.u.1 - du).min(cell.rect.u.1),
                        ),
                        v: (
                            (part.v.0 - dv).max(cell.rect.v.0),
                            (part.v.1 - dv).min(cell.rect.v.1),
                        ),
                    };
                    if own.u.0 >= own.u.1 || own.v.0 >= own.v.1 {
                        continue;
                    }
                    let leaf = Self::read(cell.restricted(own), (du, dv), 0).ok_or(no)?;
                    tiling.leaves.push(leaf);
                }
            }
        }
        if tiling.leaves.is_empty() {
            return Err(no);
        }
        // What of the window lies past the domain on an open channel.
        let open = |k: usize, (w0, w1): (f64, f64), (d0, d1): (f64, f64)| {
            if periods[k].is_some() {
                (w0, w1)
            } else {
                (w0.max(d0), w1.min(d1).max(w0.max(d0)))
            }
        };
        let inside = Rect {
            u: open(0, window.u, domain.u),
            v: open(1, window.v, domain.v),
        };
        tiling.uncovered = max_bound(certified_hi(rect_area(window) - rect_area(inside)), 0.0);
        Ok(tiling)
    }

    /// **A screw's wall as one tile**: its element and its speeds are
    /// bounded alike over every turn ([`geom_brep::chart_stretch_inf`]), so
    /// its chart is not cut. `None` on every other surface, on a chart
    /// closed in a channel, and where the element is not shown positive,
    /// which cutting could show.
    fn of_screw<S: Decide<Value = T>>(
        surface: &Surface<S>,
        window: Rect,
        periods: [Option<f64>; 2],
    ) -> Option<Self> {
        let chart = surface.screw().and_then(|_| surface.spline_chart())?;
        if periods.iter().any(Option::is_some) {
            return None;
        }
        let ends = |x: S| x.structure_ends().map(geom_core::Ends::pair);
        let across = |(a, b): (S, S)| Some((ends(a)?.0, ends(b)?.1));
        let domain = Rect {
            u: across(chart.knot_values_u().domain())?,
            v: across(chart.knot_values_v().domain())?,
        };
        let read = geom_brep::chart_stretch_inf(surface);
        let element = ends(read.area_inf)?.0;
        let sup = [ends(read.sup_u)?.1, ends(read.sup_v)?.1];
        let inside = domain.overlap(window)?;
        if !(element > 0.0 && sup.iter().all(|x| x.is_finite())) {
            return None;
        }
        Some(Self {
            domain,
            periods,
            origin: [(0.0, 0.0); 2],
            held_domain: domain,
            uncovered: max_bound(certified_hi(rect_area(window) - rect_area(inside)), 0.0),
            leaves: vec![Leaf {
                tile: Tile {
                    rect: inside,
                    area: rect_area(inside),
                    element,
                    sup,
                    depth: 0,
                    normal: None,
                },
                held: inside,
                cell: None,
            }],
            spent: 0,
            exhausted: false,
        })
    }

    /// The tiling held about `origin`: the chains it meters are read at
    /// `origin` plus their own coordinates.
    fn held_about(mut self, origin: [(f64, f64); 2]) -> Self {
        for leaf in &mut self.leaves {
            leaf.held = held_out(leaf.tile.rect, origin);
        }
        Self {
            origin,
            held_domain: held_out(self.domain, origin),
            ..self
        }
    }

    /// The leaf `cell` makes, a whole number of periods `shift` from its
    /// place in the cover; `None` where it is not a surface or a speed
    /// has no finite upper bound.
    fn read(cell: Patch<T>, shift: (f64, f64), depth: usize) -> Option<Leaf<T>> {
        let surface = cell.surface()?;
        let inf = geom_brep::chart_stretch_inf(&surface);
        let element = inf
            .area_inf
            .structure_ends()
            .map(geom_core::Ends::pair)
            .map_or(0.0, |(lo, _)| if lo > 0.0 { lo } else { 0.0 });
        let sup = |x: T| {
            let (_, hi) = x.structure_ends().map(geom_core::Ends::pair)?;
            hi.is_finite().then_some(hi)
        };
        let sup = [sup(inf.sup_u)?, sup(inf.sup_v)?];
        let r = cell.rect;
        let tile = Tile {
            // Its place in the cover, rounded outward: a box that meets
            // it in the reals is read as meeting it.
            rect: moved_out(r, [(shift.0, shift.0), (shift.1, shift.1)]),
            area: rect_area(r),
            element,
            sup,
            depth,
            normal: middle_normal(&surface, r),
        };
        Some(Leaf {
            held: tile.rect,
            tile,
            cell: Some((cell, shift)),
        })
    }

    /// A tiling of stated tiles, none to quarter, over a domain that holds
    /// any chain.
    #[cfg(test)]
    fn of_tiles(tiles: Vec<Tile>) -> Self {
        let all = (f64::NEG_INFINITY, f64::INFINITY);
        Self {
            domain: Rect { u: all, v: all },
            periods: [None, None],
            origin: [(0.0, 0.0); 2],
            held_domain: Rect { u: all, v: all },
            uncovered: 0.0,
            leaves: tiles
                .into_iter()
                .map(|tile| Leaf {
                    held: tile.rect,
                    tile,
                    cell: None,
                })
                .collect(),
            spent: 0,
            exhausted: false,
        }
    }

    /// One tile of a chart whose unit is a metre either way, its element
    /// one, over `window`.
    #[cfg(test)]
    fn isometric(window: Rect) -> Self {
        use geom_core::test_support::RawEnds as _;
        Self::of_tiles(vec![Tile::over(
            window,
            rect_area(window).hi(),
            1.0,
            [1.0, 1.0],
        )])
    }

    /// `cell` read as one tile of its own.
    #[cfg(test)]
    fn read_tile(cell: Patch<T>) -> Option<Tile> {
        Self::read(cell, (0.0, 0.0), 0).map(|leaf| leaf.tile)
    }

    /// The tiles whose element is shown positive.
    #[cfg(test)]
    fn read_tiles(&self) -> Vec<Tile> {
        self.tiles().filter(|t| t.element > 0.0).collect()
    }

    /// The tiles whose element is not.
    #[cfg(test)]
    fn unread_tiles(&self) -> Vec<Tile> {
        self.tiles().filter(|t| t.element <= 0.0).collect()
    }

    fn tiles(&self) -> impl Iterator<Item = Tile> + '_ {
        self.leaves.iter().map(|l| l.tile)
    }

    /// For each element `t` a tile reads, an upper bound on the area of
    /// the window outside the tiles that read `t` or more: the layer-cake
    /// floors ([`chart_winding_by`]).
    fn floors(&self) -> Vec<(f64, f64)> {
        let mut tiles: Vec<Tile> = self.tiles().collect();
        tiles.sort_by(|a, b| a.element.total_cmp(&b.element));
        let (mut floors, mut below) = (
            Vec::new(),
            Interval::from_bounds(self.uncovered, self.uncovered),
        );
        for (k, tile) in tiles.iter().enumerate() {
            let fresh = k == 0 || tiles[k - 1].element < tile.element;
            if fresh && tile.element > 0.0 {
                floors.push((tile.element, certified_hi(below)));
            }
            below = below + tile.area;
        }
        floors
    }

    /// **The speeds a piece whose control box is `held` runs at**: the
    /// greatest `|S_u|` and `|S_v|` over the tiles the box meets, and the
    /// leaves that read them. `None` where the box reaches past the
    /// domain on an open channel, where no tile is: read as the chains
    /// are held, against the domain held by the same step.
    fn speeds_over(&self, held: Rect) -> Option<([f64; 2], [usize; 2])> {
        let d = self.held_domain;
        for (k, (lo, hi), (d0, d1)) in [(0, held.u, d.u), (1, held.v, d.v)] {
            if self.periods[k].is_none() && (lo < d0 || hi > d1) {
                return None;
            }
        }
        // The tiles are held as the domain is, by the one step: a box the
        // domain holds meets the tiles that cover that part of it.
        let (mut sup, mut from) = ([0.0_f64; 2], [usize::MAX; 2]);
        for (i, leaf) in self.leaves.iter().enumerate() {
            if touches(leaf.held, held) {
                for k in 0..2 {
                    if from[k] == usize::MAX || leaf.tile.sup[k] > sup[k] {
                        (sup[k], from[k]) = (leaf.tile.sup[k], i);
                    }
                }
            }
        }
        (from[0] != usize::MAX).then_some((sup, from))
    }

    /// **Whether the chart is seen to fold over the window**: two tiles
    /// that share a stretch of edge, `S_u × S_v` pointing against itself
    /// at their middles, one of them reading no positive element. Across a
    /// fold the chart's orientation turns where its element vanishes, and
    /// beside one, as the tiles are quartered, the two sides read so. A
    /// chart whose element only reaches zero (a collapsed side, a corner)
    /// shows no such pair, nor does a crease that turns the sheet back on
    /// itself, where the element on both sides stays shown positive.
    fn folds(&self) -> bool {
        !self.fold_pairs().is_empty()
    }

    /// Whether a tile with no element is left that the last rung may
    /// quarter, within [`TILE_READS`].
    fn unresolved(&self) -> bool {
        let deepest = CHART_RUNGS.last().map_or(0, |r| r.depth);
        self.spent + 4 <= TILE_READS
            && self
                .leaves
                .iter()
                .any(|l| l.tile.element <= 0.0 && l.cell.is_some() && l.tile.depth < deepest)
    }

    /// The leaves of every pair [`Self::folds`] reads.
    fn fold_pairs(&self) -> Vec<usize> {
        let tiles: Vec<Tile> = self.tiles().collect();
        let mut out = Vec::new();
        for (i, a) in tiles.iter().enumerate() {
            for (j, b) in tiles.iter().enumerate().skip(i + 1) {
                if let (Some(m), Some(n)) = (a.normal, b.normal)
                    && borders(a.rect, b.rect)
                    && a.element.min(b.element) <= 0.0
                    && m[0] * n[0] + m[1] * n[1] + m[2] * n[2] < 0.0
                {
                    out.extend([i, j]);
                }
            }
        }
        out
    }

    /// **Quarter the leaves `costly` names** that are under `depth` and
    /// hold a cell, as many as [`TILE_READS`] leaves room for, in the
    /// order given. A quarter keeps its parent's bounds where its own are
    /// looser: it lies in its parent. Where a quarter does not read, the
    /// tiling is emptied, and reads nothing from there on.
    fn quarter(&mut self, costly: &[usize], depth: usize) {
        let mut chosen: Vec<usize> = Vec::new();
        for &i in costly {
            let leaf = &self.leaves[i];
            if leaf.tile.depth < depth && leaf.cell.is_some() && !chosen.contains(&i) {
                if self.spent + 4 * (chosen.len() + 1) <= TILE_READS {
                    chosen.push(i);
                } else {
                    self.exhausted = true;
                }
            }
        }
        chosen.sort_unstable_by(|a, b| b.cmp(a));
        let mut fresh = Vec::new();
        for i in chosen {
            let leaf = self.leaves.swap_remove(i);
            let Some((cell, shift)) = leaf.cell else {
                unreachable!("a chosen leaf holds a cell")
            };
            let ((a, b), (c, d)) = cell.quartered();
            for q in [a, b, c, d] {
                self.spent += 1;
                let Some(mut l) = Self::read(q, shift, leaf.tile.depth + 1) else {
                    // A quarter that does not read leaves no bound on its
                    // speeds: the tiling reads nothing from here on.
                    self.leaves.clear();
                    return;
                };
                l.held = held_out(l.tile.rect, self.origin);
                let (child, parent) = (&mut l.tile, leaf.tile);
                child.element = child.element.max(parent.element);
                child.sup = [0, 1].map(|k| child.sup[k].min(parent.sup[k]));
                fresh.push(l);
            }
        }
        self.leaves.extend(fresh);
    }
}

/// The direction of `S_u × S_v` at the middle of `r` on the value
/// channel, where it has a length.
fn middle_normal<T: Decide<Value = T>>(surface: &Surface<T>, r: Rect) -> Option<[f64; 3]> {
    let Surface::Nurbs(net) = surface else {
        return None;
    };
    let (cu, cv) = r.centre();
    // from_computed: owed(f64-data-left-lifted-when-the-built-at-t-unit-closed) — middle_normal:
    //   a tile's middle, f64 structure
    let jet = net.ders(T::from_computed(cu), T::from_computed(cv));
    let (a, b) = (jet.du, jet.dv);
    let n = [
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    ]
    .map(T::value_channel);
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (len.is_finite() && len > 0.0).then(|| n.map(|x| x / len))
}

/// A piece's terms ([`chart_winding_by`]), its nodes read out of homogeneous
/// form: its chord's ends; for a curved piece a bound on its
/// lune's magnitude; and bounds on how far it runs along `u` and along
/// `v`, the integrals of `|u'|` and `|v'|`. `None` where a weight is
/// not shown positive or a coordinate has no finite bracket. A piece holds
/// two nodes or more: `Piece::segment` makes two, and `bezier_pieces`
/// refuses an image of degree zero, so a Bézier piece holds its degree
/// plus one.
fn area_terms(piece: &Piece<Interval>) -> Option<AreaTerms> {
    let point = |[x, y, w]: Node<Interval>| -> Option<[Interval; 2]> {
        if !w.structure_positive() {
            return None;
        }
        let held = |c: Interval| {
            let q = (c / w).ends()?;
            (q.lo().is_finite() && q.hi().is_finite()).then_some(c / w)
        };
        Some([held(x)?, held(y)?])
    };
    let points = piece
        .net
        .iter()
        .map(|&h| point(h))
        .collect::<Option<Vec<_>>>()?;
    let [first, .., last] = points.as_slice() else {
        unreachable!("a piece holds two nodes or more (this fn's doc)")
    };
    let ends = (*first, *last);
    let step =
        |[pu, pv]: [Interval; 2], [qu, qv]: [Interval; 2]| [(qu - pu).abs(), (qv - pv).abs()];
    let degree = u32::try_from(points.len() - 1).ok()?;
    if degree < 2 {
        return Some(AreaTerms {
            ends,
            lune: None,
            runs: step(*first, *last),
        });
    }
    // The lune between curve and chord lies in the control box, and a
    // point's winding about it is at most `⌈n/2⌉`: a degree-`n` piece
    // meets a line at most `n` times and its chord once.
    let lune = rect_area(piece.bbox()?) * Interval::integer(degree.div_ceil(2));
    // Its runs: the derivative of a rational Bézier piece of degree `n`
    // with positive weights is a combination of its control legs whose
    // coefficients sum to at most `n·(w_max/w_min)²` (Floater 1992), a
    // polynomial piece's to `n`, so each channel's speed is at most that
    // times the channel's longest leg.
    let mut longest = [Interval::zero(); 2];
    for pair in points.windows(2) {
        let leg = step(pair[0], pair[1]);
        for k in 0..2 {
            longest[k] = Interval::from_bounds(
                0.0,
                max_bound(certified_hi(longest[k]), certified_hi(leg[k])),
            );
        }
    }
    let (mut w_min, mut w_max) = (f64::INFINITY, 0.0_f64);
    for h in &piece.net {
        let (lo, hi) = h[2].ends()?.pair();
        (w_min, w_max) = (w_min.min(lo), w_max.max(hi));
    }
    let ratio = Interval::from_bounds(w_max, w_max) / Interval::from_bounds(w_min, w_min);
    let runs = longest.map(|leg| Interval::integer(degree) * ratio.powi(2) * leg);
    Some(AreaTerms {
        ends,
        lune: Some(lune),
        runs,
    })
}

/// A piece's terms ([`area_terms`]).
struct AreaTerms {
    /// Its first and last nodes, out of homogeneous form: its chord.
    ends: ([Interval; 2], [Interval; 2]),
    /// For a curved piece, a bound on its lune's magnitude.
    lune: Option<Interval>,
    /// Bounds on how far it runs along `u` and along `v`.
    runs: [Interval; 2],
}

/// `pieces` with each node as its scalar's brackets; `None` where one has
/// no value.
fn lifted<S: Decide<Value = S>>(pieces: &[Piece<S>]) -> Option<Vec<Piece<Interval>>> {
    let lift = |c: S| {
        c.structure_ends()
            .map(geom_core::Ends::pair)
            .map(|(lo, hi)| Interval::from_bounds(lo, hi))
    };
    pieces
        .iter()
        .map(|p| {
            p.net
                .iter()
                .map(|h| Some([lift(h[0])?, lift(h[1])?, lift(h[2])?]))
                .collect::<Option<Vec<_>>>()
                .map(|net| Piece { net })
        })
        .collect()
}

/// **The side the chains `pieces` bound** ([`chart_side`]): their
/// signed area `A` in the chart by `form` (Green's, or the strip form of
/// chains that wind one closed channel: [`AreaForm`]), metered to a lower bound on the region's
/// mean width in metres `2·A_m/P_m` over `tiling`, and decided by the
/// planar winding's ladder ([`crate::loop_winding::winding_refined`]).
/// At each rung ([`CHART_RUNGS`]) the curved pieces are halved and the
/// tiles that cost the last rung's margin quartered once, under the
/// rung's depth and [`TILE_READS`]; short of the last rung only a side
/// decides, since a coarse tiling's `Zero` may be its bound's alone. The nodes are lifted to [`Interval`] as their
/// scalar brackets them and halved there.
///
/// **The area.** The region lies in the window. Where the loops wind it
/// once (an honest face's), its metric area `A_m` is at least the chart
/// area each tile holds of it times that tile's element. For any element
/// `t` a tile reads, the tiles that read `t` or more hold at least
/// `|A| − B_t` of it, `B_t` the area of the rest of the window (the other
/// tiles, and what no tile covers), so `A_m ≥ t·(|A| − B_t)` (the layer
/// cake). Its signed form is `t·(A ± B_t)`, whose sign where decided is
/// `A`'s whatever the winding. Each rung takes the `t` whose floor is
/// largest.
///
/// **The length.** Each piece lies in its control box, and the box in
/// the tiles it meets ([`Tiling::speeds_over`]: the window is tiled in
/// the chart's cover, so a box past a closed channel's domain meets the
/// cells it wraps onto). Along it `|S_u·u' + S_v·v'| ≤ |S_u|·|u'| +
/// |S_v|·|v'|`, so its metric length is at most those tiles' greatest
/// `|S_u|` and `|S_v|` times its runs `∫|u'|` and `∫|v'|` ([`area_terms`]).
/// A box past the domain on an open channel meets no tile and has no speed
/// bound: the rung reads no side (`NoLever`, or `Spent` where the budget
/// ran out first: [`ChartSideUnread::Spent`]).
///
/// **What is quartered.** The tiles that cost a rung's margin: those
/// whose element is not shown positive, those the chosen floor holds back
/// (an element under `t`), and those that set a piece's speed. A quarter
/// keeps its parent's bounds where its own are looser, so quartering
/// only tightens.
///
/// **A fold.** Where two tiles that share an edge read `S_u × S_v`
/// against itself at their middles ([`Tiling::folds`]), the chart's
/// orientation turns over the window, so `A`'s sign need not be the
/// face's side: the reading is `Fold`, or `Spent` where the budget ran
/// out first. A fold the tiles do not resolve
/// (one inside a tile the budget leaves whole) is not seen, and the
/// region reads as if the chart kept its orientation; BOXFINISH's
/// `a-fold-the-tiles-do-not-resolve-reads-a-side` holds that residue.
fn chart_winding_by<S: Decide<Value = S>>(
    pieces: Vec<Piece<S>>,
    mut tiling: Tiling<S>,
    band: Band,
    form: AreaForm,
) -> Result<Sign, ChartSideUnread> {
    let gap = ChartSideUnread::Chain(SplineTrimGap::NoBox);
    let lifted = lifted(&pieces).ok_or(gap)?;
    // The control box holds a piece only where every weight is
    // positive: read on the pieces as given, before a cut blends a
    // weight away.
    if lifted.iter().any(|p| area_terms(p).is_none()) {
        return Err(gap);
    }
    // The cut the ladder last asked for, and the pieces at it.
    let mut cut: Vec<Piece<Interval>> = lifted;
    let mut cut_at = 0;
    let curved = cut.iter().filter(|p| p.net.len() > 2).count();
    // What the last rung's margin was costed by: its floor's element and
    // the leaves that set a piece's speed.
    let mut costly: Option<(f64, Vec<usize>)> = None;
    let margin = |rung: Rung| -> Result<Margin<Interval>, ChartSideUnread> {
        // A rung is cut whole or not at all: one past the cap leaves the
        // finest rung reached to answer it.
        let fits = u32::try_from(rung.halvings)
            .ok()
            .and_then(|r| curved.checked_shl(r))
            .is_some_and(|n| n <= AREA_PIECES);
        while fits && cut_at < rung.halvings {
            cut = cut
                .drain(..)
                .flat_map(|p| {
                    if p.net.len() > 2 {
                        let (a, b) = p.halves();
                        vec![a, b]
                    } else {
                        vec![p]
                    }
                })
                .collect();
            cut_at += 1;
        }
        let (mut area, mut lunes) = (Interval::zero(), Interval::zero());
        let mut terms = Vec::with_capacity(cut.len());
        let mut strips = Vec::new();
        let half = Interval::from_f64(0.5);
        for p in &cut {
            let AreaTerms { ends, lune, runs } = area_terms(p).ok_or(gap)?;
            let ([au, av], [bu, bv]) = ends;
            match form {
                AreaForm::Green => area = area + (au * bv - bu * av) * half,
                AreaForm::Strip {
                    along: Channel::U, ..
                } => strips.push(((av + bv) * half, bu - au)),
                AreaForm::Strip {
                    along: Channel::V, ..
                } => strips.push(((au + bu) * half, bv - av)),
            }
            if let Some(lune) = lune {
                lunes = lunes + lune;
            }
            terms.push((p.bbox().ok_or(gap)?, runs));
        }
        if let AreaForm::Strip { along, anchor } = form {
            // from_f64: concrete — the anchor is an f64 level the chains
            // reach, exact as an interval; the sum leans on it only by the
            // rounding of a wound chain's moved start (`AreaForm::Strip`).
            let strip = geom_brep::props::strip_area(strips, Interval::from_f64(anchor));
            area = match along {
                Channel::U => strip,
                Channel::V => -strip,
            };
        }
        // Each lune lies within `±` its bound, so their sum within `±` the
        // bounds' sum.
        let reach = certified_hi(lunes);
        let area = area + Interval::from_bounds(-reach, reach);
        // The least `|A|` the enclosure allows, which picks the floor.
        let least = area.ends().map_or(0.0, Ends::mig);
        let up = |x: f64| Interval::from_bounds(x, x);
        // The tiles that cost the last rung's margin, quartered once: the
        // ones that read no element first, then the ones its floor held
        // back, then the ones that set a piece's speed.
        if let Some((t, fast)) = costly.take() {
            let mut order: Vec<usize> = (0..tiling.leaves.len())
                .filter(|&i| tiling.leaves[i].tile.element <= 0.0)
                .collect();
            // A pair that reads a fold next: tiles of a chart that only
            // turns fast read nearer each other cut finer.
            order.extend(tiling.fold_pairs());
            order.extend((0..tiling.leaves.len()).filter(|&i| {
                let e = tiling.leaves[i].tile.element;
                e > 0.0 && e < t
            }));
            order.extend(fast);
            tiling.quarter(&order, rung.depth);
        }
        let floors = tiling.floors();
        let chosen = floors
            .iter()
            .copied()
            .max_by(|a, b| (a.0 * (least - a.1)).total_cmp(&(b.0 * (least - b.1))));
        // The length, each piece at the speeds of the tiles it meets, and
        // the leaves that set them.
        let mut length = Interval::zero();
        let mut fast = Vec::new();
        let mut bounded = true;
        for &(held, [ru, rv]) in &terms {
            let Some(([su, sv], from)) = tiling.speeds_over(held) else {
                bounded = false;
                break;
            };
            length = length + up(su) * up(certified_hi(ru)) + up(sv) * up(certified_hi(rv));
            fast.extend(from);
        }
        costly = Some((chosen.map_or(f64::INFINITY, |(t, _)| t), fast));
        if tiling.folds() {
            // A pair read while the budget ran out may rest on a tile the
            // budget left whole: that is the budget's end, not a fold.
            return Err(if tiling.exhausted {
                ChartSideUnread::Spent
            } else {
                ChartSideUnread::Fold
            });
        }
        let (Some((t, below)), true) = (chosen, bounded) else {
            return Err(if tiling.exhausted {
                ChartSideUnread::Spent
            } else {
                ChartSideUnread::NoLever
            });
        };
        // A tile with no element that a finer rung may yet quarter may
        // hide a fold: short of the last rung, no side is read past it.
        if Some(&rung) != CHART_RUNGS.last() && tiling.unresolved() {
            return Err(ChartSideUnread::Undecided);
        }
        let area = area + Interval::from_bounds(-below, below);
        Ok(Margin::over_lever(
            area * Interval::from_f64(2.0) * up(t),
            up(certified_hi(length)),
        ))
    };
    match crate::loop_winding::winding_refined(&CHART_RUNGS, margin, band, false)? {
        Ok(decided) => match decided.sign {
            Sign::Zero => Err(ChartSideUnread::Thin),
            side => Ok(side),
        },
        Err(_) => Err(ChartSideUnread::Undecided),
    }
}

impl<S: Decide<Value = S>> Trim<S> {
    /// The trim of `face` on `chart` (`cells` its Bézier decomposition),
    /// a ring that lifts to no row left out; `None` where a loop's
    /// chain is not read past its placeholders
    /// ([`TrimChart::chain`]), the chart states no period or another one
    /// on a channel it is decided closed in, or a ring's place in the
    /// outer loop's cover is not decided.
    pub(crate) fn of<T: Decide<Value = S>>(
        body: &Body<T>,
        face: FaceKey,
        chart: &NurbsSurface<T>,
        cells: &[Patch<S>],
        piece_visits: usize,
        band: Band,
    ) -> Option<Self> {
        let view = body.proven_face(face);
        let sheet = TrimChart::of(view.surface().ok()?, chart, band).ok()?;
        let mut chains = Vec::new();
        for (lk, _, role) in view.loops() {
            let lift = Lift::read_past_placeholders(body, lk).ok()?;
            // A ring with no row is a point and bounds no area. An outer
            // loop with none bounds nothing to read, and `chain` refuses it.
            if lift.is_empty() && !role.is_outer() {
                continue;
            }
            chains.push(sheet.chain(body, &lift).ok()?);
        }
        let mut chains = chains.into_iter();
        let mut outer = sheet.trim(chains.next()?, piece_visits)?;
        outer.stretch = view.surface().ok().and_then(screw_stretch);
        outer.with_rings(cells, chains.collect(), band)
    }

    /// The trim the stated chain `pieces`, cut about `origin`, bounds, with
    /// no ring and no fit among them, on the knot `domain`: a trim read
    /// from a body's loops is built from their chains
    /// ([`TrimChart::trim`]), which carry a fit's allowance.
    pub(crate) fn from_pieces(
        pieces: Vec<Piece<S>>,
        domain: Rect,
        origin: [S; 2],
        periods: [Option<S>; 2],
        piece_visits: usize,
    ) -> Option<Self> {
        let reach = Self::reach_of(&pieces)?;
        let [ou, ov] = origin.map(S::value_channel);
        Some(Self {
            pieces,
            reach,
            domain: domain.shifted(-ou, -ov),
            origin,
            periods,
            piece_visits,
            allowance: None,
            stretch: None,
        })
    }

    /// This trim charged also by `allowance` (a fit's, [`Chain`]). One
    /// allowance whatever fits bound the trim: a query is read clear of
    /// each piece by itself, and a piece is one image's, so one fit alone
    /// moves any one of those readings. Every allowance here is of the
    /// one band the trim is read at, so any stands for all.
    fn charged(self, allowance: Option<geom_brep::FitAllowance>) -> Self {
        Self {
            allowance: self.allowance.or(allowance),
            ..self
        }
    }

    /// What every reading of this trim is charged for a fit among its
    /// chains ([`Trim::allowance`]).
    #[cfg(test)]
    pub(crate) fn allowance_for_tests(&self) -> Option<geom_brep::FitAllowance> {
        self.allowance
    }

    /// This trim as one a fit bounds, read at `band` ([`Trim::allowance`]).
    #[cfg(test)]
    pub(crate) fn fitted_for_tests(self, band: Band) -> Self {
        self.charged(Some(geom_brep::FitAllowance::of(band)))
    }

    /// The origin as the `f64` place a query is moved by.
    fn origin_value(&self) -> [f64; 2] {
        self.origin.map(S::value_channel)
    }

    /// The periods as the `f64` a query's copies are read apart by.
    fn period_values(&self) -> [Option<f64>; 2] {
        self.periods.map(|p| p.map(S::value_channel))
    }

    /// The box of every piece; `None` where one has none.
    fn reach_of(pieces: &[Piece<S>]) -> Option<Rect> {
        let mut reach = pieces.first()?.bbox()?;
        for p in pieces {
            let b = p.bbox()?;
            reach = Rect {
                u: (reach.u.0.min(b.u.0), reach.u.1.max(b.u.1)),
                v: (reach.v.0.min(b.v.0), reach.v.1.max(b.v.1)),
            };
        }
        Some(reach)
    }

    /// **This outer trim with `rings` in its cover**, each moved by the
    /// ring rule ([`crate::pcurves::place_ring`]) with this trim's own
    /// reading of a point in the cover ([`Self::place_in_cover`]); `None`
    /// where a ring has no place, an undecided one on the record
    /// ([`crate::pcurves::recorded`]).
    pub(crate) fn with_rings(
        self,
        cells: &[Patch<S>],
        rings: Vec<Chain<S>>,
        band: Band,
    ) -> Option<Self> {
        let mut pieces = self.pieces.clone();
        let mut allowance = self.allowance;
        // A box with no value is an unread clearance, the ring's own.
        const NO_BOX: Result<Shift, RingMiss> = Err(RingMiss::Undecided(ChainSideUnread::Stopped(
            ChainSideStop::NoBracket,
        )));
        for ring in rings {
            let Some(first) = ring.pieces.first() else {
                unreachable!("a chain read is not empty")
            };
            let read = first.start_box().map_or(NO_BOX, |start| {
                self.ring_shift(cells, (start, ring.allowance), band)
            });
            let shift = crate::pcurves::recorded::<S>(read, band).ok()?;
            // One, not their sum: a query is read clear of each piece by
            // itself ([`Self::charged`]).
            allowance = allowance.or(ring.allowance);
            // The deck's whole periods at the scalar: at `f64` the product
            // `k·p` the ring rule placed the candidate by (`Shift::offset`).
            let whole = |k: i32, p: Option<S>| p.map_or(S::zero(), |p| S::integer(k) * p);
            let d = [
                whole(shift.deck.u, self.periods[0]),
                whole(shift.deck.v, self.periods[1]),
            ];
            pieces.extend(ring.pieces.iter().map(|p| p.shifted(d)));
        }
        let Some(reach) = Self::reach_of(&pieces) else {
            crate::pcurves::unread::<S>(band).ok()?;
            unreachable!("a clearance nothing read is poison")
        };
        Some(Self {
            pieces,
            reach,
            allowance,
            ..self
        })
    }

    /// **The ring rule over this trim** ([`crate::pcurves::place_ring`]):
    /// the one shift that puts a ring whose chain, held about this trim's
    /// origin, starts in the box `at` in this trim's region, each candidate
    /// read in the cover by [`Self::place_in_cover`]. A fit on the ring
    /// (`ring`, its chain's [`Chain`] allowance) moves where it starts by its
    /// allowance, and a fit on the trim moves the boundary it is read
    /// against by its own, so the cover is read charged by both
    /// ([`geom_brep::FitAllowance::together`]).
    pub(crate) fn ring_shift(
        &self,
        cells: &[Patch<S>],
        (at, ring): (Rect, Option<geom_brep::FitAllowance>),
        band: Band,
    ) -> Result<Shift, RingMiss> {
        let allowance = geom_brep::FitAllowance::together([self.allowance, ring]);
        #[cfg(test)]
        let allowance = if mutant("spline-trim-ring-fits-as-one") {
            self.allowance.or(ring)
        } else {
            allowance
        };
        crate::pcurves::place_ring(
            // One number each: a period is a knot domain's length, and a
            // chart of knots wider than a point cuts to no cells.
            self.period_values().map(|p| p.map(|p| (p, p))),
            [self.reach.u, self.reach.v],
            [at.u, at.v],
            |shift| {
                let [du, dv] = shift.offset;
                self.place_in_cover(cells, at.shifted(du, dv), (band, allowance))
            },
        )
    }

    /// **Where the query `q` lies against the trim** (module docs): `In`
    /// or `Out` only where every piece is decided clear of it, along the
    /// chart, past the band, in every copy of `q` a period apart on each
    /// closed channel. `cells` is the chart's Bézier decomposition, which
    /// the window's arms are read off; `q` is in the chart's own
    /// coordinates, and is read about the trim's origin.
    pub(crate) fn place(&self, cells: &[Patch<S>], q: Rect, band: Band) -> Side {
        self.place_at(
            cells,
            q,
            ChartBands {
                chart: band,
                clear: None,
            },
        )
    }

    /// [`Self::place`] where the two things it decides have a band each
    /// ([`ChartBands`]).
    pub(crate) fn place_at(&self, cells: &[Patch<S>], q: Rect, bands: ChartBands) -> Side {
        let chart = charged((bands.chart, self.allowance));
        let [ou, ov] = self.origin_value();
        let bands = (chart, bands.clear.unwrap_or(chart));
        self.read_window(cells, q.shifted(-ou, -ov), bands, true)
    }

    /// [`Self::place`] of `q`, about the origin, alone, in the cover, with
    /// no copy. `q` is a point's box, whose width says nothing of how far
    /// round it to look, so its window is a point's or wider.
    fn place_in_cover(
        &self,
        cells: &[Patch<S>],
        q: Rect,
        band: (Band, Option<geom_brep::FitAllowance>),
    ) -> Side {
        let band = charged(band);
        self.read_window(cells, q, (band, band), false)
    }

    /// The window round `q` (about the origin) its reading is metered
    /// over: its arms, read off the cells at the window's place in the
    /// chart, then its way out, then the copies (`copies`) or `q` alone.
    /// `clear` is what a piece, and the way out, is decided clear at, and
    /// `chart` what the arms are gated at ([`ChartBands`]).
    fn read_window(&self, cells: &[Patch<S>], at: Rect, bands: (Band, Band), copies: bool) -> Side {
        read_side(SplineTrimRead::Side, || {
            self.window_side(cells, at, bands, copies)
        })
    }

    /// [`Self::read_window`]'s reading, its steps on the open frame.
    fn window_side(
        &self,
        cells: &[Patch<S>],
        at: Rect,
        (chart, clear): (Band, Band),
        copies: bool,
    ) -> Side {
        // The window is the chart's, read at the query's copy in the
        // domain; the parity is the cover's, read at the query itself.
        let q = self.principal(at);
        let (du, dv) = self.domain.size();
        let (su, sv) = q.size();
        // A cell's window is of its own size; a point's a share of the
        // domain, or its box's size where that is more.
        let room = |s: f64, d: f64| {
            if copies && s > 0.0 {
                s
            } else {
                s.max(d / WINDOW_SHARE)
            }
        };
        let reach = (room(su, du), room(sv, dv));
        let mut pending = Pending::default();
        for window in self.windows(q, reach) {
            let Some(window) = window else {
                return pending.stops(ChainSideStop::NoWindow);
            };
            let arms = pending.read(
                || self.arms_over(cells, window, chart),
                |arms| arms.as_ref().err().copied().flatten(),
            );
            let Ok(arms) = arms else { continue };
            // A path from `q` out of the window is at least the window's
            // way out long, so every piece's clearance is at most that:
            // it is decided past the band once, here. A narrower window
            // only shortens it, so past here a halving is for an arm
            // alone.
            match self.exits_clear(q, window, arms, clear) {
                // This window's arms are decided, so no wider one's is asked.
                Ok(()) => pending.past(),
                // A wider window's arm in band may have left the room.
                Err(None) => return pending.stops(ChainSideStop::NoWindow),
                Err(Some(diag)) => {
                    pending.past();
                    return Side::Near(ChainSideUnread::InBand(diag));
                }
            }
            return if copies {
                self.copies(at, arms, clear)
            } else {
                self.copy(at, arms, clear)
            };
        }
        pending.stops(ChainSideStop::NoWindow)
    }

    /// `q`'s copy whose centre lies in the domain, a whole number of
    /// periods along each closed channel.
    fn principal(&self, q: Rect) -> Rect {
        let (cu, cv) = q.centre();
        let shift = |k: usize, c: f64, (d0, _): (f64, f64)| {
            self.period_values()[k]
                .filter(|p| *p > 0.0)
                .map_or(0.0, |p| ((c - d0) / p).floor() * p)
        };
        q.shifted(-shift(0, cu, self.domain.u), -shift(1, cv, self.domain.v))
    }

    /// The windows about `q`, the widest `room` past it a side, each half
    /// the last's and clipped to the domain; `None` where one misses it.
    fn windows(&self, q: Rect, room: (f64, f64)) -> impl Iterator<Item = Option<Rect>> + '_ {
        (0..HALVINGS).map(move |halving| {
            let scale = f64::from(1u32 << halving);
            let (ru, rv) = (room.0 / scale, room.1 / scale);
            Rect {
                u: (q.u.0 - ru, q.u.1 + ru),
                v: (q.v.0 - rv, q.v.1 + rv),
            }
            .overlap(self.domain)
        })
    }

    /// The ways from `q` out of `window`, a window of [`Self::windows`]:
    /// each side's room and the channel it runs along. A side on an open
    /// channel's own domain end is no way out; one on a closed channel's
    /// is.
    fn ways_out(&self, q: Rect, window: Rect) -> impl Iterator<Item = (f64, Channel)> {
        let periods = self.period_values();
        #[allow(clippy::float_cmp)] // the clip left the window on the domain's own side
        [
            (window.u.0, self.domain.u.0, q.u.0 - window.u.0, Channel::U),
            (window.u.1, self.domain.u.1, window.u.1 - q.u.1, Channel::U),
            (window.v.0, self.domain.v.0, q.v.0 - window.v.0, Channel::V),
            (window.v.1, self.domain.v.1, window.v.1 - q.v.1, Channel::V),
        ]
        .into_iter()
        .filter(move |&(side, end, _, channel)| {
            side != end || periods[usize::from(channel == Channel::V)].is_some()
        })
        .map(|(_, _, room, channel)| (room.max(0.0), channel))
    }

    /// Whether every way from `q` out of `window` ([`Self::ways_out`]) is
    /// decided longer than the band along the chart, metered by its
    /// channel's arm. `Err` with the in-band side, if any.
    fn exits_clear<T: Decide>(
        &self,
        q: Rect,
        window: Rect,
        (au, av): (InfSpeed<T>, InfSpeed<T>),
        band: Band,
    ) -> Result<(), Option<Indeterminate>> {
        for (room, channel) in self.ways_out(q, window) {
            let arm = match channel {
                Channel::U => au,
                Channel::V => av,
            };
            match decide(
                SplineTrimRead::Clear,
                Margin::metered_bound(room, arm),
                band,
            ) {
                Ok(Sign::Positive) => {}
                Ok(_) => return Err(None),
                Err(diag) => return Err(Some(diag.erased())),
            }
        }
        Ok(())
    }

    /// [`Self::place`] over the query's copies a period apart on each
    /// closed channel: in where one is in, out where every one is out.
    fn copies<T: Decide>(&self, q: Rect, arms: (InfSpeed<T>, InfSpeed<T>), band: Band) -> Side {
        let shifts = |channel: usize, (q0, q1): (f64, f64), (r0, r1): (f64, f64)| -> Vec<f64> {
            let Some(p) = self.period_values()[channel].filter(|p| *p > 0.0) else {
                return vec![0.0];
            };
            periods_onto((q0, q1), (r0, r1), p)
                .take(COPIES + 1)
                .map(|k| k * p)
                .collect()
        };
        let (us, vs) = (shifts(0, q.u, self.reach.u), shifts(1, q.v, self.reach.v));
        if us.len() * vs.len() > COPIES {
            return Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work));
        }
        // A copy in band is decided past where another reads in: one copy in
        // is in, whatever the others read. The first in band is reported,
        // ahead of any stop.
        let (mut pending, mut stopped) = (Pending::default(), None);
        for &du in &us {
            for &dv in &vs {
                let side = pending.read(
                    || self.copy(q.shifted(du, dv), arms, band),
                    |side| match side {
                        Side::Near(why) => why.in_band(),
                        Side::In | Side::Out => None,
                    },
                );
                match side {
                    Side::In => {
                        pending.past();
                        return Side::In;
                    }
                    Side::Near(ChainSideUnread::Stopped(stop)) => {
                        stopped = stopped.or(Some(stop));
                    }
                    Side::Out | Side::Near(ChainSideUnread::InBand(_)) => {}
                }
            }
        }
        pending.in_band().unwrap_or(match stopped {
            Some(stop) => Side::Near(ChainSideUnread::Stopped(stop)),
            None => Side::Out,
        })
    }

    /// One copy of the query in the cover: the ray parity of its centre
    /// along `+u` ([`ray_parity_as`]), every piece decided clear of it
    /// first.
    fn copy<T: Decide>(&self, q: Rect, arms: (InfSpeed<T>, InfSpeed<T>), band: Band) -> Side {
        ray_parity_as(
            SplineTrimRead::Clear,
            &self.pieces,
            q,
            arms,
            self.piece_visits,
            band,
        )
    }
}

/// **What a chart point of a spline face is placed at**: two questions,
/// each with its own band.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChartBands {
    /// What the chart and its trim are decided at: which channels close,
    /// where a ring lies in the cover, whether an arm meters. The body's.
    pub(crate) chart: Band,
    /// How far from the trim's images a place must lie to have a side.
    /// `None` reads `chart`, padded for a fit ([`Trim::allowance`]). A
    /// caller that has shown the place off every image, each image's
    /// distance from its edge measured, hands the reading's own rounding,
    /// which is padded by nothing: a fit's miss is among those measured.
    pub(crate) clear: Option<Band>,
}

/// A band padded by a fit's allowance, where there is one
/// ([`Trim::allowance`]).
fn charged((band, allowance): (Band, Option<geom_brep::FitAllowance>)) -> Band {
    match allowance {
        #[cfg(test)]
        Some(_) if mutant("spline-trim-fit-unpadded") => band,
        Some(a) => a.clearance_band(band),
        None => band,
    }
}

/// **The whole numbers of periods `p` that can move the range `q` onto a
/// point of the range `onto`**, ascending, and one more at each end, so
/// that none is lost to the quotients' rounding.
pub(crate) fn periods_onto(q: (f64, f64), onto: (f64, f64), p: f64) -> impl Iterator<Item = f64> {
    let first = ((onto.0 - q.1) / p).floor() - 1.0;
    let last = ((onto.1 - q.0) / p).ceil() + 1.0;
    core::iter::successors(Some(first), |k| Some(k + 1.0)).take_while(move |k| *k <= last)
}

impl<T: Decide, S: Decide<Value = S>> ChainPiece<T> for Piece<S> {
    type Query = Rect;

    /// A foot's point, or a cell's parameter box, its ray leaving from
    /// the box's centre.
    fn ray(q: Rect) -> RayQuery {
        let (cu, cv) = q.centre();
        RayQuery {
            centre: [cu, cv],
            rect: [q.u, q.v],
        }
    }

    fn boxed(&self, q: Rect) -> Option<PieceBox<T>> {
        let b = self.bbox()?;
        Some(PieceBox {
            gap: [Gap::Bound(gap(q.u, b.u)), Gap::Bound(gap(q.v, b.v))],
            extent: [Some(b.u), Some(b.v)],
        })
    }

    /// A shared end is bit-identical: the Bézier pieces of one image
    /// share the control point of the one refined row between them, the
    /// halves the one de Casteljau midpoint, a joint's segment copies the
    /// ends either side ([`close_gap`]), and a ring's shift moves each
    /// copy by the one arithmetic.
    fn ends(&self) -> ([f64; 2], [f64; 2]) {
        Piece::ends(self)
    }

    fn halves(&self) -> (Self, Self) {
        Piece::halves(self)
    }
}

/// Close the chain's gap to `to`: a segment from its last end, where
/// that end is not `to` itself in homogeneous form, so the chain is
/// continuous.
fn close_gap<S: Decide<Value = S>>(chain: &mut Vec<Piece<S>>, to: Node<S>) {
    if let Some(last) = chain.last() {
        let from = last.last();
        let same = |a: S, b: S| {
            let bits = |x: S| {
                x.structure_ends()
                    .map(|x| (x.lo().to_bits(), x.hi().to_bits()))
            };
            bits(a).is_some_and(|a| bits(b) == Some(a))
        };
        if !(0..3).all(|c| same(from[c], to[c])) {
            chain.push(Piece::segment(from, to));
        }
    }
}

/// **An image's pieces over its edge's span `[t0, t1]`**, forward, held
/// about `origin` ([`Trim::origin`]) at the chart's value scalar: an iso
/// line or an iso arc is the segment between its two `ends` (its image is
/// that segment, whatever its parameterization; `ends` are the joints the
/// loop's lift reads at its edge's start and end,
/// [`crate::pcurves::Lift::joint_point`]); a fitted or general image its
/// Bézier pieces over the span ([`bezier_pieces`]). At an enclosure scalar
/// the span's ends are brackets and the run is cut at their value, so each
/// end of the run is also hulled with the image's enclosure over its
/// bracket. `None` for any other kind, or where the decomposition does not
/// run.
pub(crate) fn image_pieces<T: Decide>(
    pcurve: &Pcurve<T>,
    (t0, t1): (T, T),
    [a, b]: [geom_core::Point2<T>; 2],
    origin: [T; 2],
) -> Option<Vec<Piece<T::Value>>> {
    let [ou, ov] = origin.map(T::without_tangent);
    let moved = |p: geom_core::Point2<T>| [p.x.without_tangent() - ou, p.y.without_tangent() - ov];
    match pcurve {
        Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } => {
            let end = |p| {
                let [x, y] = moved(p);
                [x, y, <T::Value as geom_core::Real>::one()]
            };
            Some(vec![Piece::segment(end(a), end(b))])
        }
        // A stated net as stated, a fit read through the net its door
        // admitted (`Pcurve::net`), a reading held in no `Admits`.
        Pcurve::Fitted(_) | Pcurve::General(_) => {
            let image = pcurve.net()?;
            let mut run = bezier_pieces(
                &image.value_view(),
                t0.value_channel(),
                t1.value_channel(),
                [ou, ov],
            )?;
            if T::WITNESS == geom_core::Witness::Inexact {
                return Some(run);
            }
            let hold = |h: &mut Node<T::Value>, at: geom_core::Point2<T>| {
                let w = h[2];
                for (c, x) in moved(at).into_iter().enumerate() {
                    h[c] = h[c].enclosure_hull(x * w);
                }
            };
            hold(run.first_mut()?.net.first_mut()?, image.eval(t0));
            hold(run.last_mut()?.net.last_mut()?, image.eval(t1));
            Some(run)
        }
        _ => None,
    }
}

/// **The Bézier pieces of `image` over `[a, b]`**, ascending, held about
/// `origin`: each control point moved by it before it is weighted
/// (`(x − o)·w`; a move of the curve's affine points, which leaves its
/// weights as they are), then cut at the image's scalar.
pub(crate) fn bezier_pieces<T: Decide<Value = T>>(
    image: &NurbsCurve2<T>,
    a: f64,
    b: f64,
    [ou, ov]: [T; 2],
) -> Option<Vec<Piece<T>>> {
    let p = image.degree();
    let (lo, hi) = image.domain();
    if p == 0 || !(lo <= a && a < b && b <= hi) {
        return None;
    }
    let runs: Vec<(f64, usize)> = image
        .knot_values()
        .runs()
        .map(|(v, m)| (v.value_channel(), m))
        .collect();
    let have = |x: f64| runs.iter().find(|(v, _)| *v == x).map_or(0, |&(_, m)| m);
    let mut at: Vec<f64> = runs
        .iter()
        .map(|&(v, _)| v)
        .chain([a, b])
        .filter(|&v| v > lo && v < hi)
        .collect();
    at.sort_by(f64::total_cmp);
    at.dedup();
    let mut add = Vec::new();
    for x in at {
        let m = have(x);
        if m > p {
            return None;
        }
        add.extend(core::iter::repeat_n(x, p - m));
    }
    // Insertion keeps every break and adds `a` and `b`.
    let mut bk: Vec<f64> = runs.iter().map(|&(v, _)| v).chain([a, b]).collect();
    bk.sort_by(f64::total_cmp);
    bk.dedup();
    let row = image
        .control()
        .iter()
        .zip(image.weights())
        .map(|(c, &w)| [(c.x - ou) * w, (c.y - ov) * w, w])
        .collect();
    let control = refined(image.knot_values(), row, &add)?;
    if control.len() != (bk.len() - 1) * p + 1 {
        return None;
    }
    let mut out = Vec::new();
    for k in 0..bk.len() - 1 {
        if bk[k] < a || bk[k + 1] > b {
            continue;
        }
        out.push(Piece {
            net: control[k * p..=k * p + p].to_vec(),
        });
    }
    (!out.is_empty()).then_some(out)
}

/// A screw's wall's stretch, which bounds every window of its chart
/// ([`geom_brep::chart_stretch_inf`]); `None` on every other surface.
fn screw_stretch<T: Decide>(surface: &Surface<T>) -> Option<geom_brep::ChartStretchInf<T::Value>> {
    surface.screw()?;
    let read = geom_brep::chart_stretch_inf(surface);
    Some(geom_brep::ChartStretchInf {
        inf_u: read.inf_u.without_tangent(),
        inf_v: read.inf_v.without_tangent(),
        sup_u: read.sup_u.without_tangent(),
        sup_v: read.sup_v.without_tangent(),
        area_inf: read.area_inf.without_tangent(),
    })
}

/// **The cells that a trim's readings of `surface` are handed**
/// ([`Trim::of`], [`Trim::place`]), on its `chart`: every one, or none
/// where one stretch bounds every window and no reading asks for a cell
/// ([`screw_stretch`]).
pub(crate) fn trim_cells<T: Decide>(
    surface: &Surface<T>,
    chart: &NurbsSurface<T>,
) -> Option<Vec<Patch<T::Value>>> {
    match screw_stretch(surface) {
        Some(_) => Some(Vec::new()),
        None => bezier_cells(&chart.value_view()),
    }
}

/// What a window's arms are ([`window_arms`]), the in-band one where one
/// is.
type Arms<T> = Result<(InfSpeed<T>, InfSpeed<T>), Option<Indeterminate>>;

/// An arm's floor, not a number where it has none.
fn arm_floor<T: Decide>(x: T) -> f64 {
    x.structure_ends()
        .map(geom_core::Ends::pair)
        .map_or(f64::NAN, |(lo, _)| lo)
}

/// A gate's refusal as the window's reading keeps it.
fn arms_refused(gate: crate::chart_region::ArmGate) -> Option<Indeterminate> {
    match gate {
        crate::chart_region::ArmGate::Unbounded => None,
        crate::chart_region::ArmGate::Escalated(diag) => Some(diag),
    }
}

impl<S: Decide<Value = S>> Trim<S> {
    /// The arms over `window`, about the origin: the whole chart's where
    /// one reading bounds it ([`Trim::stretch`]), and otherwise the cells'
    /// ([`window_arms`]).
    fn arms_over(&self, cells: &[Patch<S>], window: Rect, band: Band) -> Arms<S> {
        let Some(stretch) = &self.stretch else {
            let [ou, ov] = self.origin_value();
            return window_arms(cells, window.shifted(ou, ov), band);
        };
        crate::chart_region::stretch_arms(stretch, SplineTrimRead::Arm, arm_floor, band)
            .map_err(arms_refused)
    }
}

/// **The chart's inf-side lever arms over `window`**: the least, over the
/// Bézier cells the window overlaps, of each cell's arms restricted to
/// the window ([`crate::chart_region::spline_chart_arms`], gated as the
/// chart region gates its own). `Err` carries the in-band arm, if any.
pub(crate) fn window_arms<T: Decide<Value = T>>(
    cells: &[Patch<T>],
    window: Rect,
    band: Band,
) -> Arms<T> {
    let mut least: Option<(T, T)> = None;
    for cell in cells {
        let Some(part) = cell.rect.overlap(window) else {
            continue;
        };
        let surface = cell.restricted(part).surface().ok_or(None)?;
        let (au, av) =
            crate::chart_region::spline_chart_arms(&surface, SplineTrimRead::Arm, arm_floor, band)
                .map_err(arms_refused)?;
        let (au, av) = (au.get(), av.get());
        least = Some(least.map_or((au, av), |(lu, lv)| (lu.min(au), lv.min(av))));
    }
    least
        .map(|(u, v)| (InfSpeed::new(u), InfSpeed::new(v)))
        .ok_or(None)
}

#[cfg(test)]
#[path = "spline_trim_area_rows.rs"]
mod area_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod refine_rows {
    use core::num::NonZeroUsize;

    use geom_core::spline::Knots;
    use geom_core::{Decide, Interval, Real};

    use super::{Control, refined, refined_by_plans};

    /// Whether [`refined`] and [`refined_by_plans`] answer one row alike,
    /// every channel bit for bit (`Debug` spells each
    /// `f64` to its last bit); `true` where it refines.
    fn agrees<T: Decide<Value = T>>(
        knots: &Knots<T>,
        row: &[Control<T, 3>],
        add: &[f64],
        label: &str,
    ) -> bool {
        let ours = refined(knots, row.to_vec(), add);
        let theirs = refined_by_plans(knots, row.to_vec(), add, &|v| T::from_computed(v))
            .filter(|r| r.iter().all(|h| !h[2].is_poison()));
        assert_eq!(format!("{ours:?}"), format!("{theirs:?}"), "{label}");
        ours.is_some()
    }

    /// **The trim door's refinement is the plan chain's, bit for bit**, at
    /// `f64` and `Interval`: the Bézier cut [`super::bezier_cells`] asks
    /// for, and the cut [`super::bezier_pieces`] asks for, which brings in
    /// two values no knot holds, each to the degree, in seeded nets of
    /// degree one to four.
    ///
    /// *Breaks if* the in-place path lands an insertion a place off,
    /// reads a knot from a neighbouring run, or enters a new value other
    /// than as computed.
    #[test]
    fn a_trim_row_refines_as_the_plans_do() {
        let m = |n: usize| NonZeroUsize::new(n).unwrap();
        let mut rng = test_utils::fuzz::start("spline-trim-refine-in-place");
        let replay = test_utils::fuzz::replay();
        let mut answered = 0;
        for case in 0..test_utils::fuzz::scaled(40) {
            let p = 1 + rng.below(4);
            let mut breaks: Vec<f64> = (0..rng.below(20)).map(|_| rng.range(0.01, 0.99)).collect();
            breaks.sort_by(f64::total_cmp);
            breaks.dedup();
            let runs: Vec<(f64, NonZeroUsize)> = core::iter::once((0.0, m(p + 1)))
                .chain(breaks.iter().map(|&v| (v, m(1 + rng.below(p)))))
                .chain(core::iter::once((1.0, m(p + 1))))
                .collect();
            let knots = Knots::new(runs.clone(), p).unwrap();
            let cut = super::bezier_insertions(&knots).unwrap();
            let (a, b) = (rng.range(0.0, 0.5), rng.range(0.5, 1.0));
            let mut pieces = cut.clone();
            pieces.extend(core::iter::repeat_n(a, p));
            pieces.extend(core::iter::repeat_n(b, p));
            let n = knots.values().len() - p - 1;
            let label = format!(
                "case {case}, degree {p}, {} breakpoints, {replay}",
                breaks.len()
            );
            for (what, add) in [("the cells' cut", &cut), ("the pieces' cut", &pieces)] {
                let row: Vec<[f64; 3]> = (0..n)
                    .map(|_| {
                        let w = rng.range(0.3, 3.0);
                        [w * rng.range(-2.0, 2.0), w * rng.range(-2.0, 2.0), w]
                    })
                    .collect();
                let at_f64: Vec<Control<f64, 3>> = row.clone();
                if agrees(&knots, &at_f64, add, &format!("{label}: {what}, f64")) {
                    answered += 1;
                }
                let lifted = knots.fixture_at(Interval::from_f64);
                let at_interval: Vec<Control<Interval, 3>> = row
                    .iter()
                    .map(|c| c.map(|x| Interval::from_bounds(x, x + 1e-12)))
                    .collect();
                agrees(
                    &lifted,
                    &at_interval,
                    add,
                    &format!("{label}: {what}, Interval"),
                );
            }
        }
        assert!(answered > 0, "the search refined no row");
    }

    /// **The cells near a run of `v` are the whole cut's own there**, and
    /// no other: in seeded rational nets, whose inner knots repeat up to
    /// the degree, over runs inside the domain, across an end and past it.
    #[test]
    fn the_cells_near_a_run_are_the_whole_cuts_own() {
        let mut rng = test_utils::fuzz::start("spline-trim-cells-near");
        let replay = test_utils::fuzz::replay();
        let (mut some, mut none) = (0, 0);
        for case in 0..test_utils::fuzz::scaled(40) {
            let mut knots = || {
                let p = 1 + rng.below(5);
                let mut breaks: Vec<f64> =
                    (0..rng.below(9)).map(|_| rng.range(0.01, 0.99)).collect();
                breaks.sort_by(f64::total_cmp);
                breaks.dedup();
                let mut held = vec![0.0; p + 1];
                for b in breaks {
                    held.extend(core::iter::repeat_n(b, 1 + rng.below(p)));
                }
                held.extend(core::iter::repeat_n(1.0, p + 1));
                geom_core::spline::KnotVector::clamped(held, p).unwrap()
            };
            let (ku, kv) = (knots(), knots());
            let count = |k: &geom_core::spline::KnotVector| k.knots().len() - k.degree() - 1;
            let n = count(&ku) * count(&kv);
            let mut at = || rng.range(-2.0, 2.0);
            let net = (0..n)
                .map(|_| geom_core::Point3::new(at(), at(), at()))
                .collect();
            let weights = (0..n).map(|_| rng.range(0.3, 3.0)).collect();
            let chart = geom::NurbsSurface::new(ku, kv, net, weights).unwrap();
            let whole = super::bezier_cells(&chart).unwrap();
            let lo = rng.range(-0.3, 1.2);
            let near = (lo, lo + rng.range(0.0, 0.3));
            let cut = super::bezier_cells_near(&chart, near).unwrap();
            let want: Vec<_> = (whole.iter())
                .filter(|c| c.rect.v.0 <= near.1 && near.0 <= c.rect.v.1)
                .collect();
            let label = format!("case {case}, {near:?}, {replay}");
            assert_eq!(cut.len(), want.len(), "{label}");
            for (c, w) in cut.iter().zip(want) {
                assert_eq!((c.rect.u, c.rect.v), (w.rect.u, w.rect.v), "{label}");
                for (a, b) in c.net.iter().zip(&w.net) {
                    let off = a.iter().zip(b).map(|(x, y)| (x - y).abs());
                    assert!(off.fold(0.0, f64::max) <= 1e-12, "{label}: {a:?}, {b:?}");
                }
            }
            if cut.is_empty() {
                none += 1;
            } else {
                some += 1;
            }
        }
        assert!(some > 0 && none > 0, "{some} near, {none} past");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod chart_side_rows {
    use geom_core::{Interval, Sign};

    use super::{ChartSideUnread, Node, Piece};
    use geom_core::Decide;

    /// [`super::chart_winding_by`] on a chart whose unit is a metre, at the
    /// witness band.
    fn signed_area_sign<S: Decide<Value = S>>(
        chain: Vec<Piece<S>>,
    ) -> Result<Sign, ChartSideUnread> {
        // A chain with no box reads none before the tiles are asked.
        let window = super::Trim::reach_of(&chain).unwrap_or(super::Rect::point(0.0, 0.0));
        super::chart_winding_by(
            chain,
            super::Tiling::isometric(window),
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            super::AreaForm::Green,
        )
    }

    type P = [f64; 2];

    fn node(p: P, w: f64) -> Node<f64> {
        [p[0] * w, p[1] * w, w]
    }

    fn seg(a: P, b: P) -> Piece<f64> {
        Piece::segment(node(a, 1.0), node(b, 1.0))
    }

    /// The rational quadratic from `a` to `b` with the middle control
    /// point `c` at weight `w`.
    fn conic(a: P, c: P, b: P, w: f64) -> Piece<f64> {
        Piece {
            net: vec![node(a, 1.0), node(c, w), node(b, 1.0)],
        }
    }

    /// The chain run the other way.
    fn reversed(chain: &[Piece<f64>]) -> Vec<Piece<f64>> {
        chain.iter().rev().cloned().map(Piece::reversed).collect()
    }

    /// The same chain with every node an enclosure a hair wide.
    fn widened(chain: &[Piece<f64>]) -> Vec<Piece<Interval>> {
        chain
            .iter()
            .map(|p| Piece {
                net: p
                    .net
                    .iter()
                    .map(|h| h.map(|x| Interval::from_bounds(x - 1e-12, x + 1e-12)))
                    .collect(),
            })
            .collect()
    }

    /// The unit circle about `(cx, cy)`, counterclockwise, as four
    /// rational quadratic quarter arcs.
    fn disc(cx: f64, cy: f64, r: f64) -> Vec<Piece<f64>> {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let at = |x: f64, y: f64| [cx + r * x, cy + r * y];
        vec![
            conic(at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0), w),
            conic(at(0.0, 1.0), at(-1.0, 1.0), at(-1.0, 0.0), w),
            conic(at(-1.0, 0.0), at(-1.0, -1.0), at(0.0, -1.0), w),
            conic(at(0.0, -1.0), at(1.0, -1.0), at(1.0, 0.0), w),
        ]
    }

    /// **A chain's side is its signed area's sign, counterclockwise
    /// positive, at both scalars**: a square of segments, and a disc of
    /// four rational quarter arcs whose lune bounds (four unit boxes)
    /// outweigh its chord polygon (the inscribed square, area 2) until
    /// the arcs are halved.
    ///
    /// *Breaks if* the convention is turned round, or a curved chain is
    /// answered off its first enclosure rather than halved.
    #[test]
    fn a_counterclockwise_chain_reads_positive_and_its_reverse_negative() {
        let square = vec![
            seg([0.0, 0.0], [1.0, 0.0]),
            seg([1.0, 0.0], [1.0, 1.0]),
            seg([1.0, 1.0], [0.0, 1.0]),
            seg([0.0, 1.0], [0.0, 0.0]),
        ];
        for (name, chain) in [("square", square), ("disc", disc(0.25, -0.5, 1.0))] {
            assert_eq!(
                signed_area_sign(chain.clone()),
                Ok(Sign::Positive),
                "{name}, f64"
            );
            assert_eq!(
                signed_area_sign(reversed(&chain)),
                Ok(Sign::Negative),
                "{name} reversed, f64"
            );
            assert_eq!(
                signed_area_sign(widened(&chain)),
                Ok(Sign::Positive),
                "{name}, Interval"
            );
            assert_eq!(
                signed_area_sign(widened(&reversed(&chain))),
                Ok(Sign::Negative),
                "{name} reversed, Interval"
            );
        }
    }

    /// **The lune is read, not only the chords.** A chain whose chord
    /// polygon is a clockwise sliver (area `−0.05`) and whose one curved
    /// piece bulges `2/3` of area the other way: the chain is
    /// counterclockwise (area `+0.617`), and its reverse clockwise.
    ///
    /// *Breaks if* the sign is read off the chord polygon with no lune
    /// term, which answers `Negative` on the first enclosure.
    #[test]
    fn a_chain_whose_chords_wind_against_its_area_reads_its_area() {
        let chain = vec![
            conic([0.0, 0.0], [2.0, 0.5], [0.0, 1.0], 1.0),
            seg([0.0, 1.0], [0.1, 0.5]),
            seg([0.1, 0.5], [0.0, 0.0]),
        ];
        assert_eq!(signed_area_sign(chain.clone()), Ok(Sign::Positive));
        assert_eq!(signed_area_sign(reversed(&chain)), Ok(Sign::Negative));
        assert_eq!(signed_area_sign(widened(&chain)), Ok(Sign::Positive));
    }

    /// **A hole is subtracted once.** A counterclockwise disc of area
    /// `4π` with a clockwise disc of area `π·1.9²` inside it (net
    /// `+0.39π`) reads the outer chain's side, and the same two chains
    /// both reversed read the other.
    ///
    /// *Breaks if* a ring's chain enters the sum twice (the net turns
    /// negative).
    #[test]
    fn a_ring_enters_the_area_once_with_its_own_winding() {
        let mut face = disc(0.0, 0.0, 2.0);
        face.extend(reversed(&disc(0.0, 0.0, 1.9)));
        assert_eq!(signed_area_sign(face.clone()), Ok(Sign::Positive));
        assert_eq!(signed_area_sign(widened(&face)), Ok(Sign::Positive));
        // The same two chains with the outer one reversed too is the
        // inverted face.
        let mut inverted = reversed(&disc(0.0, 0.0, 2.0));
        inverted.extend(disc(0.0, 0.0, 1.9));
        assert_eq!(signed_area_sign(inverted), Ok(Sign::Negative));
    }

    /// **What reads no side says why, and is never a sign**: a chain
    /// that bounds no area is thinner than the band where it is straight
    /// (out and back, or collinear), and undecided where it is curved (an
    /// arc and its reverse, halved to the finest cut). A weight not shown
    /// positive is `area_rows`' row.
    ///
    /// *Breaks if* an enclosure holding zero is answered as a sign.
    #[test]
    fn a_chain_bounding_no_area_reads_no_side() {
        let back = vec![seg([0.0, 0.0], [1.0, 0.5]), seg([1.0, 0.5], [0.0, 0.0])];
        assert_eq!(signed_area_sign(back), Err(ChartSideUnread::Thin));
        let arc = conic([0.0, 0.0], [1.0, 1.0], [2.0, 0.0], 0.75);
        let there_and_back = vec![arc.clone(), arc.clone().reversed()];
        assert_eq!(
            signed_area_sign(there_and_back),
            Err(ChartSideUnread::Undecided)
        );
        let collinear = vec![
            seg([0.0, 0.0], [1.0, 1.0]),
            seg([1.0, 1.0], [2.0, 2.0]),
            seg([2.0, 2.0], [0.0, 0.0]),
        ];
        assert_eq!(signed_area_sign(collinear), Err(ChartSideUnread::Thin));
    }
}

#[cfg(test)]
#[path = "spline_trim_review_rows.rs"]
mod review_rows;

#[cfg(test)]
#[path = "spline_trim_csl4_rows.rs"]
mod csl4_rows;
