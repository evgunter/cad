//! **A face's trim in its spline chart, and a point placed against it**:
//! every loop's chain of rational Bézier pieces, each ring moved into its
//! outer loop's cover by the ring rule, a query read against it by ray
//! parity ([`crate::chain_parity`]), and the chart's Bézier cells that
//! meter the reading. Four doors read it: the containment door's spline
//! arm ([`crate::spline_region`]), which places its feet and cells by
//! [`Trim::place`] and walks the cells for the carrier; the ray test
//! (`solid_contain`'s spline face geometry), which crosses the trim; the
//! ring door ([`crate::Body::face_lift`]), which reads a spline face's
//! ring decks through [`ring_decks`]; and check 6 ([`chart_side`]), which
//! reads the side the loops' chains encode at a point that they wind round
//! and that stands clear of the edges in space ([`side`]), and whether the point
//! a collapsed side is lies in the face ([`holds_collapsed_side`]). It alone reads a
//! cylinder's, a cone's, a sphere's and a spindle sheet's loops too, as
//! their images are stored ([`side::revolved`]).
//!
//! # The trim, in the chart
//!
//! The trim is read in the face's chart from C4's derived pcurves, lifted
//! along each loop past its placeholders
//! ([`crate::pcurves::Lift::read_past_placeholders`]: mid-boolean, the
//! sweep's null edges at the crossing vertices), each half-edge's image
//! taken over its edge's span and in its walk's direction, and the
//! chart-space gap at a joint closed by a segment. The loops
//! are the face's that bound area ([`crate::FaceView::area_loops`]): a
//! point ring is left out, and a face with no outline is not read. A
//! loop that winds a closed channel bounds no chart polygon and the trim
//! is not read; check 6 reads such a face's side across the channel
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
use geom_core::spline::pieces::blossom;
use geom_core::spline::{Knots, SpanLocate};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{
    Band, Decide, Indeterminate, InfSpeed, Interval, Margin, Point3, Real, Sign, Vec3,
};
use std::num::NonZeroUsize;
use std::ops::Range;
use std::sync::Arc;

use geom_core::k_stats::OpenRuns;

use crate::body::Body;
use crate::chain_parity::{
    ChainPiece, ChainSideStop, ChainSideUnread, Gap, PieceBox, RayQuery, Side, gap, in_band,
    ray_parity_as, read_side, stops,
};
use crate::entity::{FaceKey, LoopKey};
use crate::joint::Deck;
use crate::joint::Winding;
use crate::pcurves::{Lift, RingMiss, RingPlacementError, Shift, SplineTrimGap};
use crate::surface_boundary::SurfaceWalk;
use crate::validate::decide;
use geom_brep::chart_singularity::SplineSideUnread;
use geom_brep::recourse::{End, ReadAt, RefusedArm, undecided_at};
use geom_brep::{ChartAxis, ChartEnd, ChartSide};

pub(crate) mod loops;
pub(crate) mod side;

// The trim's work bounds are the ring rule's, at the crate root
// (`crate::pcurves`): one home for both readers of a point against a
// loop, and the one count for a ring's shifts and a query's copies.
use crate::pcurves::{HALVINGS, PIECE_VISITS, SHIFTS as COPIES, WINDOW_SHARE};

/// What [`COPIES`] counts.
const COPIED: Counted = Counted {
    name: "chain_query_copies",
    unit: "copies of a point, a period apart",
};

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
    pub(crate) fn overlap(self, other: Self) -> Option<Self> {
        self.meet(other).filter(|s| s.u.0 < s.u.1 && s.v.0 < s.v.1)
    }

    /// What it shares with `other`, a stretch of a side or a corner included.
    fn meet(self, other: Self) -> Option<Self> {
        let u = (self.u.0.max(other.u.0), self.u.1.min(other.u.1));
        let v = (self.v.0.max(other.v.0), self.v.1.min(other.v.1));
        (u.0 <= u.1 && v.0 <= v.1).then_some(Self { u, v })
    }

    /// The least box that holds both.
    fn hull(self, other: Self) -> Self {
        let hull = |a: (f64, f64), b: (f64, f64)| (a.0.min(b.0), a.1.max(b.1));
        Self {
            u: hull(self.u, other.u),
            v: hull(self.v, other.v),
        }
    }

    /// This window and a [`THIN`]th of it more each way: past every point it
    /// was moved off by rounding.
    pub(crate) fn padded(self) -> Self {
        let (du, dv) = self.size();
        let (du, dv) = (du / THIN, dv / THIN);
        Self {
            u: (self.u.0 - du, self.u.1 + du),
            v: (self.v.0 - dv, self.v.1 + dv),
        }
    }

    /// The part `self` that `window` takes of the cell `of`, widened inside the
    /// cell to a [`THIN`]th of the window where it is thinner. A window that
    /// ends an ulp past a knot cuts the next cell that thin, and the difference
    /// of two control points an ulp apart is rounding and no speed. The least
    /// speed over a larger part is no greater, so an arm read over it holds on
    /// `self`.
    ///
    /// Such a part lies at the cell's end, and grows from there. One as wide as
    /// its window is left as it is, however small: beside an end of the chart
    /// that is a point, a wider one would reach the point, where no arm is.
    fn held_wide(self, window: Self, of: Self) -> Self {
        let wide = |(lo, hi): (f64, f64), (w0, w1): (f64, f64), (r0, r1): (f64, f64)| {
            let least = (w1 - w0) / THIN;
            if hi - lo >= least {
                return (lo, hi);
            }
            let lo = lo.min(r1 - least).max(r0);
            (lo, hi.max(lo + least).min(r1))
        };
        Self {
            u: wide(self.u, window.u, of.u),
            v: wide(self.v, window.v, of.v),
        }
    }

    fn shifted(self, du: f64, dv: f64) -> Self {
        Self {
            u: (self.u.0 + du, self.u.1 + du),
            v: (self.v.0 + dv, self.v.1 + dv),
        }
    }
}

/// The share of a window that the part it takes of a cell is read over, at the
/// least ([`Rect::held_wide`]): a choice, wide enough that a control point's
/// rounding is no part of the difference of two, and a small share of what the
/// window reads beside it.
const THIN: f64 = 1024.0;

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

    /// **How small the cell is at any member of a box**: the diagonal of its
    /// control net's box, no greater than any member's own. Along each axis a
    /// member's coordinates reach at least from the least far end of their
    /// enclosures to the greatest near one, and rounding keeps the steps of the
    /// diagonal in order. At a point scalar it is the cell's own, to the bit.
    ///
    /// A cell narrower than half the band's zero is not quartered again, since
    /// its centre already stands for every point of it. Over a box a walk stops
    /// where some member's may: gone on, it would answer off cells that this
    /// member never reads. NaN where a coordinate has no value or no bound,
    /// which leaves the cell a leaf.
    pub(crate) fn extent(&self) -> f64 {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in self.points() {
            for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                let bounded = |e: &geom_core::Ends| e.lo().is_finite() && e.hi().is_finite();
                let Some(x) = x.structure_ends().filter(bounded) else {
                    return f64::NAN;
                };
                lo[k] = lo[k].min(x.hi());
                hi[k] = hi[k].max(x.lo());
            }
        }
        let side = |k: usize| (hi[k] - lo[k]).max(0.0).powi(2);
        (0..3).map(side).sum::<f64>().sqrt()
    }

    /// The cell split at `cut` of its `u` range (`along_u`) or its `v`
    /// range, by de Casteljau on each row: a halving's `½`, or a ratio
    /// of the cell's own differences in `[0, 1]` ([`Patch::restricted`]),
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
        let cut = place_of((r0, r1), s);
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

    /// The cell restricted to `rect`, a rectangle inside its own: cut no
    /// nearer than `rect`'s sides ([`cut_past`]), so it holds all of it.
    pub(crate) fn restricted(&self, rect: Rect) -> Self {
        let mut cell = self.clone();
        for along_u in [true, false] {
            let own = |cell: &Self| if along_u { cell.rect.u } else { cell.rect.v };
            let (w0, w1) = if along_u { rect.u } else { rect.v };
            if let Some(cut) = cut_past(own(&cell), w0, Past::Low) {
                cell = cell.split(along_u, cut).1;
            }
            if let Some(cut) = cut_past(own(&cell), w1, Past::High) {
                cell = cell.split(along_u, cut).0;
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

/// **The cut of `(r0, r1)` at `w`, or the first past it toward an end**
/// whose place, as [`Patch::split`] computes it, does not round to the
/// near side of `w`. `None` where that is the end itself: nothing to cut.
/// A `w` at the other end cuts there, and leaves that side of the cell.
/// The ratio steps by the least that moves the place, doubling, so it is
/// there in a few.
fn cut_past((r0, r1): (f64, f64), w: f64, toward: Past) -> Option<Cut> {
    let width = r1 - r0;
    let mut s = (w - r0) / width;
    let mut step = ((w.next_up() - w) / width).max(s.next_up() - s);
    let cuts = |s: f64| match toward {
        Past::Low => s > 0.0 && s <= 1.0,
        Past::High => (0.0..1.0).contains(&s),
    };
    while cuts(s) {
        let place = place_of((r0, r1), s);
        match toward {
            Past::Low if place > w => s -= step,
            Past::High if place < w => s += step,
            Past::Low | Past::High => return Some(Cut::At(s)),
        }
        step *= 2.0;
    }
    None
}

/// Where the ratio `s` of `(r0, r1)` stands.
fn place_of((r0, r1): (f64, f64), s: f64) -> f64 {
    r0 + (r1 - r0) * s
}

/// Which end [`cut_past`] looks toward.
#[derive(Clone, Copy)]
enum Past {
    Low,
    High,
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
/// `k` of its arguments the span's end and the rest its start.
fn span_points<T: Decide, const N: usize>(
    knots: &Knots<T>,
    row: &[Control<T, N>],
    span: usize,
) -> Option<Vec<Control<T, N>>> {
    let (p, t) = (knots.degree(), knots.values());
    let first = span - p;
    let channel = |c: usize| {
        let active: Vec<T> = row[first..=span].iter().map(|q| q[c]).collect();
        (0..=p)
            .map(|k| blossom(&active, t, first, |r| t[span + usize::from(r > p - k)]))
            .collect::<Option<Vec<T>>>()
    };
    let channels: Vec<Vec<T>> = (0..N).map(channel).collect::<Option<_>>()?;
    let point = |k: usize| core::array::from_fn(|c| channels[c][k]);
    Some((0..=p).map(point).collect())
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
    let (control, weights) = (chart.control(), chart.held_weights());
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
                        points.extend(span_points(kv, &row, span)?);
                    }
                    Some(points)
                })
                .collect::<Option<_>>()?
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
            r = r.hull(Rect { u, v });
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

    /// The piece moved by `by`, each a whole number of its channel's periods
    /// at the scalar ([`moved`]).
    pub(crate) fn shifted(&self, by: [S; 2]) -> Self {
        Self {
            net: self.net.iter().map(|&node| moved(node, by)).collect(),
        }
    }
}

/// The node moved by `(du, dv)`: `h_c + d_c·w`.
fn moved<S: Real>([x, y, w]: Node<S>, [du, dv]: [S; 2]) -> Node<S> {
    [x + du * w, y + dv * w, w]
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
    /// Which pieces are each row's image, in the lift's order; the others
    /// close the joints.
    rows: Vec<Range<usize>>,
}

#[cfg(test)]
impl<S> Chain<S> {
    /// A chain of stated pieces, no fit among them.
    pub(crate) fn stated(pieces: Vec<Piece<S>>) -> Self {
        Self {
            pieces,
            allowance: None,
            rows: Vec::new(),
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
struct WoundChain<P> {
    pieces: Vec<P>,
    /// [`Chain::rows`].
    rows: Vec<Range<usize>>,
    deck: Deck,
}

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

    /// The chart of an analytic surface of revolution or an elliptic cylinder
    /// (`side::revolved`): closed round the axis, and along it closed on a
    /// torus and open on the others, a sphere's and a spheroid's between its
    /// poles and a sheet's between its apexes. `None`
    /// for any other surface. Its ends are a rounding off the angles' own;
    /// where a sheet's apex has no bracket its latitude is under a half turn.
    fn revolved(surface: &Surface<T>, band: Band) -> Option<Self> {
        let round = surface.angle_periods()?.0?.length();
        let turn: f64 = geom_core::period::Period::angle().length();
        let open = |along: f64| (None, (-along, along));
        let (tube, v) = match surface {
            Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone(_) => {
                open(f64::INFINITY)
            }
            Surface::Sphere { .. } | Surface::Spheroid { .. } => open(core::f64::consts::FRAC_PI_2),
            Surface::Spindle { sheet, .. } => {
                let (major, minor) = sheet.radii();
                let apex = geom::sheet_apex(major, minor).v.structure_ends();
                open(apex.map_or(core::f64::consts::PI, |ends| ends.pair().1))
            }
            Surface::Torus { .. } => (Some(round), (0.0, turn)),
            Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => return None,
        };
        Some(Self {
            periods: [Some(round), tube],
            domain: Rect { u: (0.0, turn), v },
            start: [T::zero(); 2],
            band,
        })
    }

    /// [`Self::chain_wound`] on such a chart. A lift places every image it
    /// has there; only a fit is read beside its sheet
    /// ([`geom_brep::LiftedImage`]), and a fit is a spline chart's.
    ///
    /// # Errors
    ///
    /// [`Self::chain_wound`]'s.
    fn drawn(
        &self,
        lift: &Lift<T>,
    ) -> Result<WoundChain<side::revolved::Drawn<T::Value>>, SplineTrimGap> {
        use side::revolved::{Drawn, Image, Part};
        self.wound(lift, |_, row| {
            let (t0, t1) = row.params();
            let image = Image {
                pcurve: geom_core::scalar_map::MapScalar::projected(row.image.placed()?)?,
                span: (t0.without_tangent(), t1.without_tangent()),
            };
            Some(vec![Drawn::Image(Arc::new(image), Part::WHOLE)])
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
    fn chain(&self, lift: &Lift<T>) -> Result<Chain<T::Value>, SplineTrimGap> {
        if !Self::winding(lift)?.is_zero() {
            return Err(SplineTrimGap::NoClosedLift);
        }
        // A fit among the rows charges every reading of the trim this
        // loop is part of, read off the arm, here alone.
        let allowance = lift
            .iter()
            .find_map(|row| geom_brep::FitAllowance::of_image(row.image.stored_form(), self.band));
        #[cfg(test)]
        let allowance = allowance.filter(|_| !mutant("spline-trim-chain-fit-dropped"));
        self.chain_wound(lift).map(|wound| Chain {
            pieces: wound.pieces,
            allowance,
            rows: wound.rows,
        })
    }

    /// How far `lift`'s loop winds ([`Lift::winding`]). A half-edge that the
    /// lift leaves out, a placeholder's or one between two members of a surface
    /// cycle, has its element in the sum.
    ///
    /// # Errors
    ///
    /// [`SplineTrimGap::NoClosedLift`]: the lift is empty, or an open run.
    fn winding(lift: &Lift<T>) -> Result<Winding, SplineTrimGap> {
        let wound = lift.winding().filter(|_| !lift.is_empty());
        wound.ok_or(SplineTrimGap::NoClosedLift)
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
    fn chain_wound(&self, lift: &Lift<T>) -> Result<WoundChain<Piece<T::Value>>, SplineTrimGap> {
        self.wound(lift, |i, row| {
            // An iso image's two ends, in its edge's forward order, as
            // the lift reads its joints: a corner's meet where a row
            // meets a column.
            let (entry, exit) = (lift.joint_point(i), lift.exit_point(i));
            let ends = if row.plus {
                [entry, exit]
            } else {
                [exit, entry]
            };
            let mut run = image_pieces(row.image.stored_form(), row.params(), ends, self.start)?;
            // A fit read beside its deck element (DL5.3): the stored fit's
            // pieces moved by the translation the element names, whole
            // periods of channels the chart is decided closed in (refused
            // by [`Self::wound`] otherwise), at the scalar, as a ring's are
            // ([`Piece::shifted`]).
            if let Some((_, by)) = row.image.beside() {
                let d = [T::without_tangent(by.x), T::without_tangent(by.y)];
                run = run.iter().map(|p| p.shifted(d)).collect();
            }
            Some(run)
        })
    }

    /// [`Self::chain_wound`] in the stretches `P` of a chart: `image` gives
    /// row `i`'s image over its edge's span, forward, on the sheet that the
    /// lift names, or `None` where it has no such reading.
    ///
    /// # Errors
    ///
    /// [`Self::chain_wound`]'s.
    fn wound<P: side::Stretch<T::Value>>(
        &self,
        lift: &Lift<T>,
        image: impl Fn(usize, &crate::pcurves::LiftedRow<T>) -> Option<Vec<P>>,
    ) -> Result<WoundChain<P>, SplineTrimGap> {
        let deck = Self::winding(lift)?.deck;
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
        let mut chain: Vec<P> = Vec::new();
        let mut rows = Vec::with_capacity(lift.rows().len());
        for (i, row) in lift.iter().enumerate() {
            if (row.lift.u != 0 && self.periods[0].is_none())
                || (row.lift.v != 0 && self.periods[1].is_none())
                || row.lift.twin
            {
                return Err(SplineTrimGap::Moved);
            }
            let mut run = image(i, row).ok_or(SplineTrimGap::NoPieces)?;
            if !row.plus {
                run = run.into_iter().rev().map(P::reversed).collect();
            }
            close_gap(
                &mut chain,
                run.first().ok_or(SplineTrimGap::NoPieces)?.first(),
            );
            let first = chain.len();
            chain.extend(run);
            rows.push(first..chain.len());
        }
        let start = chain.first().ok_or(SplineTrimGap::NoPieces)?.first();
        let start = if deck == Deck::IDENTITY {
            start
        } else {
            moved(start, shift)
        };
        close_gap(&mut chain, start);
        Ok(WoundChain {
            pieces: chain,
            rows,
            deck,
        })
    }

    /// **The edges `lift`'s rows are**, in space, beside the pieces of its
    /// chain that are their images (`rows`, [`Chain::rows`]).
    ///
    /// # Errors
    ///
    /// [`SplineTrimGap::Pending`] for a row whose edge has no curve.
    fn edges(
        body: &Body<T>,
        lift: &Lift<T>,
        rows: &[Range<usize>],
    ) -> Result<Vec<side::Row<T::Value>>, SplineTrimGap> {
        let still = |p: Point3<T>| p.map(T::without_tangent);
        lift.iter()
            .zip(rows)
            .map(|(row, pieces)| {
                let half = body
                    .get_half_edge(row.half_edge)
                    .ok_or(SplineTrimGap::Pending)?;
                let edge = body.get_edge(half.edge).ok_or(SplineTrimGap::Pending)?;
                let curve = body
                    .proven_edge(half.edge)
                    .certified()
                    .ok_or(SplineTrimGap::Pending)?;
                let (t0, t1) = curve.params();
                let vertex = |he| {
                    body.half_edge_start_point(he)
                        .map(still)
                        .ok_or(SplineTrimGap::Pending)
                };
                Ok(side::Row {
                    pieces: pieces.clone(),
                    edge: side::Edge {
                        carrier: (*curve.carrier().value_view()).clone(),
                        span: (t0.without_tangent(), t1.without_tangent()),
                        ends: [vertex(edge.he_plus)?, vertex(edge.he_minus)?],
                    },
                    forward: row.plus,
                })
            })
            .collect()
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
/// that is one point bounds no area: the trim leaves it out,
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
    screw_took_general_route(surface, "the place of a ring in its face");
    let cells =
        bezier_cells(&chart.value_view()).ok_or_else(|| unread(None)(SplineTrimGap::NoCells))?;
    let sheet = TrimChart::of(surface, chart, band).map_err(unread(None))?;
    let trim = sheet
        .trim(sheet.chain(outer).map_err(unread(None))?, PIECE_VISITS)
        .ok_or_else(|| unread(None)(SplineTrimGap::NoBox))?;
    rings
        .iter()
        .map(|&(ring, lift)| {
            let chain = sheet.chain(lift).map_err(unread(Some(ring)))?;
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

/// Why [`chart_side`] reads no side off a face's loops. Check 6 refuses the
/// face on [`Self::Refused`], and leaves the others to who says them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ChartSideUnread {
    /// The face is on a plane, whose loops another reader turns.
    NoChart,
    /// The face has no outline ([`crate::NoOutline`]): it is one point, or a
    /// self-loop with no curve yet, which is tier 2's to refuse.
    NoOutline,
    /// The face has no surface yet, or an edge of it no curve: check 1's.
    Pending,
    /// The loops wind one channel of a chart that is closed across it as
    /// well. They bound two bands of it, and the traversal describes the
    /// one under one sense and the other under the other, so it encodes no
    /// side, and holds nothing against the bit: its flip describes the other
    /// band, another valid face.
    Unencoded,
    /// The face has one surface cycle, with one corner at each of the two
    /// singular points of a sphere, of a spheroid or of a spindle sheet (a
    /// lune, a hemisphere split at its poles): it is one closed curve through
    /// both, and neither side of it holds one, so under either bit it is what
    /// the loops enclose, each time another region. A horn's two are the two
    /// ends of its chart, at one cusp. The neighbours on the surface say which
    /// it is, as its seam region.
    BothPoles,
    /// The side is not read, for a cause that no other check says.
    Refused(CurvedSideWhy),
}

/// **Why a curved face's side is not read**, as check 6 refuses it
/// ([`crate::ValidationError::CurvedSideUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as
/// [`crate::LoopTurnWhy`] is not: `pncad` re-exports `topo` whole, so a Rust
/// caller can match it, and the prelude row and the Python word are the
/// façade crate's to write
/// (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller who must tell loops that bound no one
/// region from a side that the kernel did not find**: the first is a defect
/// and the others are limits, and today that caller reads which out of the
/// sentence. When the façade carries it, delete this paragraph and the
/// disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CurvedSideWhy {
    /// No point was found that the loops wind round and that stands farther
    /// than the tolerance from their every edge, with how far off the
    /// deepest one found stands. The loops may be too thin for one, or the
    /// search may have missed it: it is not proved to find one.
    NotFound(Indeterminate),
    /// The loops bound no one region: one crosses itself or another, two run
    /// alike, or a ring lies outside the outline.
    NoOneRegion,
    /// Showing a point clear cut the edges as often as one reading may.
    /// Which side the loops bound is left open, though one point may have
    /// been shown.
    RanOut(geom_core::work::RanOut),
    /// A loop's stored rows do not lift ([`Lift::read`]): an edge has no
    /// image stored on the face, or a joint of a loop no element.
    Unlifted,
    /// The face has both singular points of a sphere or of a spindle sheet, and
    /// one loop, a corner of which is not told from one of them.
    PoleUntold,
    /// The chart or a loop's chain is not read ([`TrimChart::of`],
    /// [`TrimChart::chain_wound`]): the chart is decided closed in a channel
    /// it states no period for, or another (`Periods`); the outer loop lifts
    /// to no row, the loops' windings do not sum to zero, or they wind both
    /// channels, through the twin sheet (`NoClosedLift`); a row is moved by a
    /// period the chart does not decide closed, or onto the twin sheet
    /// (`Moved`); an image is of a kind the trim reads no pieces of
    /// (`NoPieces`); a node's weight is not shown positive, or a coordinate
    /// has no finite bracket (`NoBox`); a joint is closed by a segment, and
    /// the chart cuts into no Bézier cells to measure it on (`NoCells`).
    /// Never `Pending`, which is another check's.
    Chain(SplineTrimGap),
}

impl CurvedSideWhy {
    /// The ending, and with it the class a finding of it stands in. Only
    /// loops that bound no one region are a defect. A point that is not
    /// found is no size for the user to move: the sentence cannot say that
    /// the face is thin, since the search may have missed the point.
    pub(crate) fn end(&self) -> End<'_> {
        match self {
            Self::NotFound(gap) => End::NotYet(RefusedArm::Undecided(gap)),
            Self::NoOneRegion => End::Defect,
            Self::RanOut(_) => End::last_resort(geom_core::KERNEL_LIMIT_RECOURSE),
            Self::Unlifted | Self::PoleUntold | Self::Chain(_) => End::Text(
                geom_core::NOT_YET_ENDING.into(),
                Ok(geom_core::ladder::Refusal::Limit),
            ),
        }
    }

    /// The refusal's sentence, read at `at`.
    pub(crate) fn written(&self, at: Option<ReadAt>) -> impl core::fmt::Display + '_ {
        core::fmt::from_fn(move |f| {
            let ending = at.map(|at| self.end().render(at));
            let ended = || {
                let ending = ending.as_deref();
                ending.map_or_else(String::new, |ending| format!(". {ending}"))
            };
            const SIDE: &str = "which side of a curved face its boundary encloses";
            match self {
                Self::NotFound(gap) => {
                    let subject =
                        format!("{SIDE}, where no point inside it is found clear of its edges");
                    write!(f, "{}", undecided_at(gap, &subject, ending.clone()))
                }
                Self::NoOneRegion => write!(
                    f,
                    "a curved face's boundary encloses no one region: it crosses itself, or a \
                     hole lies outside the outline or runs the same way round as it{}",
                    ended()
                ),
                Self::RanOut(out) => write!(f, "{SIDE} is not decided: {out}{}", ended()),
                Self::Unlifted => write!(
                    f,
                    "{SIDE} cannot be read: an edge or a corner of it has no image stored on \
                     the face{}",
                    ended()
                ),
                Self::PoleUntold => write!(
                    f,
                    "{SIDE} cannot be read: it reaches both poles of its surface, and a corner \
                     of it is too near one to tell whether it is at it{}",
                    ended()
                ),
                Self::Chain(gap) => {
                    write!(f, "{SIDE} cannot be read: {}{}", chain_said(*gap), ended())
                }
            }
        })
    }
}

/// What keeps a chain from being read, in the sentence of
/// [`CurvedSideWhy::Chain`].
const fn chain_said(gap: SplineTrimGap) -> &'static str {
    match gap {
        SplineTrimGap::Pending => "it has no surface yet, or an edge of it no curve",
        SplineTrimGap::NoCells => {
            "the knots or weights of its surface are of a form that is not read"
        }
        SplineTrimGap::Periods => "its surface closes on itself by another period than it states",
        SplineTrimGap::NoClosedLift => {
            "its boundary winds round its surface, and no other loop of it winds back"
        }
        SplineTrimGap::Moved => {
            "an edge's image lies a period away, where its surface is not shown to close"
        }
        SplineTrimGap::NoPieces => "an edge's image on it is of a kind that is not read",
        SplineTrimGap::NoBox => "an edge's image on it has a weight or a place that is not known",
    }
}

impl ChartSideUnread {
    /// `gap` of the chart or a chain: a pending face is another check's.
    const fn of_chain(gap: SplineTrimGap) -> Self {
        match gap {
            SplineTrimGap::Pending => Self::Pending,
            gap => Self::Refused(CurvedSideWhy::Chain(gap)),
        }
    }

    /// What check 6 refuses the face with; `None` where another says it.
    pub(crate) const fn refused(self) -> Option<CurvedSideWhy> {
        match self {
            Self::Refused(why) => Some(why),
            Self::NoChart | Self::NoOutline | Self::Pending | Self::Unencoded | Self::BothPoles => {
                None
            }
        }
    }
}

impl From<side::SideUnread> for CurvedSideWhy {
    fn from(unread: side::SideUnread) -> Self {
        match unread {
            side::SideUnread::NotFound(gap) => Self::NotFound(gap),
            side::SideUnread::NoOneRegion => Self::NoOneRegion,
            side::SideUnread::RanOut(out) => Self::RanOut(out),
            side::SideUnread::NoBox => Self::Chain(SplineTrimGap::NoBox),
            side::SideUnread::NoCells => Self::Chain(SplineTrimGap::NoCells),
        }
    }
}

/// **The side of a curved face its loops' traversal encodes**: the sign
/// of their winding in the face's chart round a point that stands clear of
/// every edge in space ([`side`]). A loop that runs counterclockwise in
/// `(u, v)` has its interior on the left about the chart normal
/// `S_u × S_v`, so `Positive` claims the face's outward normal is the chart
/// normal: the orientation the spline flux lanes take (`quad_lane`'s
/// rectangle `Turn`, the trimmed lane's chord polygon), which read it
/// uncertified. A face with a ring has each loop's own side read as well
/// before its flux is ([`loops::loops_bound_a_region`]).
///
/// Loops that wind a closed channel (a seamless tube's rims) are read
/// where their windings sum to zero along one channel of a chart open
/// across it ([`strip_channel`]).
///
/// Loops that close under the face's other bit and not under its own encode
/// that one ([`closes_turned`]).
///
/// `band` decides whether a spline chart is closed in a channel
/// ([`TrimChart::of`]), what is at a singular point, and how far clear the
/// point has to stand.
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
    let surface = view.surface().map_err(|_| ChartSideUnread::Pending)?;
    let Some(chart) = surface.spline_chart() else {
        let sheet = TrimChart::revolved(surface, band).ok_or(ChartSideUnread::NoChart)?;
        let on = surface.value_view();
        let chain = |lift: &Lift<T>| sheet.drawn(lift);
        let on = || side::revolved::Revolved(&on);
        let poles = PoleCorners::of(view, surface, band).filter(PoleCorners::both);
        let read = face_side(view, &sheet, on, chain, poles, band);
        let open = ChartSideUnread::of_chain(SplineTrimGap::NoClosedLift);
        return match read {
            Err(unread) if unread == open && closes_turned(view, surface, band) => {
                Ok(if view.sense().same_sense() {
                    Sign::Negative
                } else {
                    Sign::Positive
                })
            }
            read => read,
        };
    };
    let sheet = TrimChart::of(surface, chart, band).map_err(ChartSideUnread::of_chain)?;
    let on = chart.value_view();
    let chain = |lift: &Lift<T>| sheet.chain_wound(lift);
    face_side(view, &sheet, || side::Net::of(&on), chain, None, band)
}

/// **Whether the loops of `face` close in its chart under the other bit, and
/// not under its own**: then they encode the other, by a count alone.
///
/// A lift turns at a singular point by the face's bit ([`Lift::read`]): under
/// the other, each corner at the point above the face in `v` winds one period
/// more, and each at the one below it one less, or the reverse where the face
/// is along the chart normal already. A face holds no such point inside, so
/// its loops close under its own bit (`docs/DESIGN.md` `[topology.tiers]`).
/// `false` where a corner is not told to be at the point or off it.
fn closes_turned<T: Decide>(
    view: crate::FaceView<'_, T>,
    surface: &Surface<T>,
    band: Band,
) -> bool {
    let body = view.body();
    let count = || {
        let (mut winds, mut above) = (0_i64, 0_i64);
        for (lp, _) in view.area_loops().ok()?.cycles() {
            let lift = Lift::read(body, lp.key()).ok()?;
            let deck = TrimChart::winding(&lift).ok()?.deck;
            if deck.v != 0 || deck.twin {
                return None;
            }
            winds += i64::from(deck.u);
            for (i, row) in lift.iter().enumerate() {
                let corner = body.half_edge_start_point(row.half_edge)?;
                let v = || Some(lift.joint_point(i).y);
                above += match surface {
                    Surface::Cone(cone) => {
                        use geom_brep::chart_singularity::vertex_at_singular_point;
                        if vertex_at_singular_point(corner, cone.apex(), band).ok()? {
                            let middle = row
                                .image
                                .placed()?
                                .eval((row.params().0 + row.params().1) / T::integer(2))
                                .y;
                            if (middle - v()?).structure_positive() {
                                -1
                            } else {
                                1
                            }
                        } else {
                            0
                        }
                    }
                    _ => match at_poles(surface, corner, v, band)? {
                        [Some(up), Some(down)] => i64::from(up) - i64::from(down),
                        _ => return None,
                    },
                };
            }
        }
        let turned = if view.sense().same_sense() {
            winds + above
        } else {
            winds - above
        };
        Some(winds != 0 && turned == 0)
    };
    count() == Some(true)
}

/// **Which region of its surface a face is**, against what its loops enclose
/// in its chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceRegion {
    /// What they enclose.
    Enclosed,
    /// The rest of the surface.
    Rest,
}

/// **Which region of its surface `face` is**: the side that its loops encode
/// ([`chart_side`]) held against its bit. Loops that encode none because they
/// pass both of the surface's singular points once enclose the face under
/// either bit, since their lift turned there by it
/// ([`ChartSideUnread::BothPoles`]).
///
/// # Errors
///
/// [`chart_side`]'s others.
pub(crate) fn face_region<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<FaceRegion, ChartSideUnread> {
    let same = body.proven_face(face).sense().same_sense();
    match chart_side(body, face, band) {
        Ok(side) if (side == Sign::Positive) != same => Ok(FaceRegion::Rest),
        Ok(_) | Err(ChartSideUnread::BothPoles) => Ok(FaceRegion::Enclosed),
        Err(unread) => Err(unread),
    }
}

/// Where along a collapsed side the loops' winding is read, in shares of it:
/// any place that no loop's start lies over will do
/// ([`side::Sheet::holds_a_point`]), and where one lies over every place here
/// the point is not placed.
const ALONG_A_SIDE: [f64; 3] = [0.382, 0.618, 0.146];

/// **Whether the loops of `face` hold the point `point` that the side `side`
/// of its spline chart collapses to**, on their left about its outward normal.
///
/// Off the face's boundary the loops wind one number of times round the whole
/// side ([`side::Sheet::holds_a_point`]), and that count is the answer. It can
/// only come to none, since the side is an end of the chart, past which no
/// loop runs. It is counted all the same, so that a chain read wrong refuses.
///
/// Loops that wind the channel along the side, and not back, part the chart
/// into its two ends, and the face is the part on their left
/// ([`end_on_the_left`]): a rim round an egg's pole with nothing at the pole.
///
/// Whether the loops bound a region of the chart at all, and one that the
/// face's normal agrees with, is [`chart_side`]'s to say.
///
/// # Errors
///
/// [`SplineSideUnread`]. The end that winding loops leave on their right is
/// [`SplineSideUnread::NoCount`], since they bound no region to be outside of.
pub(crate) fn holds_collapsed_side<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (side, point): (ChartSide, Point3<T>),
    band: Band,
) -> Result<bool, SplineSideUnread> {
    let unread = SplineSideUnread::NoImage;
    let view = body.proven_face(face);
    let surface = view.surface().map_err(|_| unread)?;
    let chart = surface.spline_chart().ok_or(unread)?;
    let sheet = TrimChart::of(surface, chart, band).map_err(|_| unread)?;
    let chain = |lift: &Lift<T>| sheet.chain_wound(lift);
    let chains = (view.area_loops().map_err(|_| unread)?.cycles())
        .map(|(lp, _)| read_chain(body, Lift::read(body, lp.key()), chain).map_err(|_| unread))
        .collect::<Result<Vec<_>, _>>()?;
    let decks: Vec<_> = chains.iter().map(|(wound, _)| wound.deck).collect();
    let closed = sheet.periods.map(|p| p.is_some());
    let strip = strip_channel(&decks, closed);
    let on = chart.value_view();
    let loops: Vec<_> = chains.iter().map(as_loop).collect();
    let wound = strip.ok().flatten();
    let laid = laid_on(&sheet, side::Net::of(&on), &loops, wound, band).map_err(|_| unread)?;
    let point = point.map(T::without_tangent);
    if !matches!(laid.stands_off(point, band), Ok(true)) {
        return Err(SplineSideUnread::EdgeNear);
    }
    let held = if strip.is_ok() {
        let end = |(lo, hi): (f64, f64)| match side.end {
            ChartEnd::Low => lo,
            ChartEnd::High => hi,
        };
        let share = |(lo, hi): (f64, f64), s: f64| lo + (hi - lo) * s;
        let Rect { u, v } = sheet.domain;
        laid.holds_a_point(ALONG_A_SIDE.map(|s| match side.fixed {
            ChartAxis::U => [end(u), share(v, s)],
            ChartAxis::V => [share(u, s), end(v)],
        }))
    } else {
        (end_on_the_left(&decks, side.fixed, closed, view.sense()) == Some(side.end))
            .then_some(true)
    };
    held.ok_or(SplineSideUnread::NoCount)
}

/// **Which end of the channel `across` a face holds whose loops wind the other
/// channel once in all**, each loop's winding one of `decks`: the end on the
/// left of that turn about the face's outward normal. `None` unless the chart
/// is closed along the turn and open across it.
fn end_on_the_left(
    decks: &[Deck],
    across: ChartAxis,
    closed: [bool; 2],
    sense: geom_brep::FaceSense,
) -> Option<ChartEnd> {
    let [closed_along, closed_across] = match across {
        ChartAxis::U => [closed[1], closed[0]],
        ChartAxis::V => closed,
    };
    if !closed_along || closed_across || decks.iter().any(|d| d.twin) {
        return None;
    }
    let turns = decks.iter().try_fold(0_i64, |sum, d| {
        let (along, past) = match across {
            ChartAxis::U => (d.v, d.u),
            ChartAxis::V => (d.u, d.v),
        };
        (past == 0).then_some(sum + i64::from(along))
    })?;
    // Left of `+u` is `+v`, and left of `+v` is `-u`, about the chart normal.
    let up = match across {
        ChartAxis::U => -turns,
        ChartAxis::V => turns,
    } * if sense.same_sense() { 1 } else { -1 };
    match up {
        1 => Some(ChartEnd::High),
        -1 => Some(ChartEnd::Low),
        _ => None,
    }
}

/// **The corners that a face has at the two singular points of its
/// surface**, cycle by cycle: a sphere's or a spheroid's poles, or a spindle
/// sheet's apexes ([`at_poles`]).
///
/// An edge that the face lies on both sides of bounds nothing, so the cycles
/// are read without it ([`crate::surface_boundary::surface_cycles`]): a seam
/// from a pole to a hole joins the hole to an outline through that pole, and
/// the one loop is two cycles. A singular point that only such edges reach is
/// inside the face.
pub(crate) struct PoleCorners {
    walks: Vec<SurfaceWalk>,
    /// How many corners the face has at each point where each cycle passes it.
    /// An edge that a pass turns through parts it into two.
    corners: Vec<[usize; 2]>,
    /// Whether each point is inside the face.
    inside: [bool; 2],
    /// Whether every corner is told to be at a point or off it. One that is
    /// not counts as at it.
    told: bool,
}

impl PoleCorners {
    /// The corners of the face `view`; `None` on a surface that has not two
    /// singular points, or where the face's boundary does not walk, which is
    /// tier 1's.
    pub(crate) fn of<T: Decide>(
        view: crate::FaceView<'_, T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Option<Self> {
        if !matches!(
            surface,
            Surface::Sphere { .. } | Surface::Spheroid { .. } | Surface::Spindle { .. }
        ) {
            return None;
        }
        let body = view.body();
        let walks = crate::surface_boundary::surface_walks(body, view.key()).ok()?;
        let area = view.area_loops().ok()?;
        let (mut corners, mut told) = (vec![[0; 2]; walks.len()], true);
        let mut met = [false; 2];
        for half_edge in area.cycles().flat_map(|(lp, _)| lp.cycle_loop().cycle()) {
            let corner = body.half_edge_start_point(half_edge)?;
            let v = || {
                let stored = body.pcurve(half_edge)?;
                let (start, end) = stored.params();
                let on = body.get_edge(body.get_half_edge(half_edge)?.edge)?;
                let entry = if on.he_plus == half_edge { start } else { end };
                Some(stored.pcurve().eval(entry).y)
            };
            let at = at_poles(surface, corner, v, band)?;
            told &= !at.contains(&None);
            let at = at.map(|at| at != Some(false));
            let cycle = walks.iter().position(|w| w.entered().contains(&half_edge));
            for pole in 0..2 {
                met[pole] |= at[pole];
                if let Some(cycle) = cycle {
                    corners[cycle][pole] += usize::from(at[pole]);
                }
            }
        }
        let passed = |pole: usize| corners.iter().any(|corners| corners[pole] > 0);
        Some(Self {
            inside: [0, 1].map(|pole| met[pole] && !passed(pole)),
            walks,
            corners,
            told,
        })
    }

    /// Whether the face has both points, on its cycles or inside it.
    fn both(&self) -> bool {
        let on = |pole: usize| self.corners.iter().any(|corners| corners[pole] > 0);
        [0, 1].iter().all(|&pole| self.inside[pole] || on(pole))
    }

    /// Whether the face is one cycle with one corner at each of the points,
    /// each told: neither side of the cycle holds a point, so it encodes no
    /// side.
    pub(crate) fn one_each(&self) -> bool {
        self.told && self.corners == [[1; 2]]
    }
}

/// **Which of `surface`'s two singular points a loop is at where it passes
/// `corner`**, in the order of
/// [`singular_points`](geom_brep::chart_singularity::singular_points):
/// whether it is at each, `None` where that is not told, and no answer on a
/// surface that has not two.
///
/// They are two ends of the chart, and a horn's two are one place, its cusp.
/// So where a sheet's corner is not off either, the chart's own `v` there says
/// which end it is ([`sheet_apex_copy`]).
///
/// [`sheet_apex_copy`]: geom_brep::chart_singularity::sheet_apex_copy
pub(crate) fn at_poles<T: Decide>(
    surface: &Surface<T>,
    corner: Point3<T>,
    v: impl FnOnce() -> Option<T>,
    band: Band,
) -> Option<[Option<bool>; 2]> {
    use geom_brep::chart_singularity::{
        sheet_apex_copy, singular_points, vertex_at_singular_point,
    };
    let [(_, up), (_, down)] = singular_points(surface)[..] else {
        return None;
    };
    let mut at = [up, down].map(|point| vertex_at_singular_point(corner, point, band).ok());
    if let Surface::Spindle { sheet, .. } = surface
        && !at.contains(&Some(false))
    {
        let minor = geom_core::SupSpeed::new(sheet.radii().1);
        match v().map(|v| sheet_apex_copy(v, minor, band)) {
            Some(Ok(Some(geom_core::NonzeroSign::Positive))) => at[1] = Some(false),
            Some(Ok(Some(geom_core::NonzeroSign::Negative))) => at[0] = Some(false),
            _ => at = [None; 2],
        }
    }
    Some(at)
}

/// [`chart_side`]'s reading of the face `view` on `sheet`, whose chart is
/// `on` and whose loops' chains `chain` reads. `poles` where the face has both
/// of its surface's.
///
/// **What tells such a face's bit.** A chain turns at a pole by the face's own
/// bit ([`Lift::read`]). Under the other bit each corner at the upper pole
/// turns one period further and each at the lower one period less, and a pole
/// inside the face, which only edges on both sides of it reach, counts as two
/// corners at the least. So with `up` and `down` corners the loops wind
/// `up − down` periods in all where they should wind none, and
/// [`strip_channel`] refuses them. Where both are `k`, they wind `1 − k` times
/// round the face and `−k` times round what is off it:
///
/// - `k = 1`: neither pole is inside, and what is off the face is as good a
///   region. One cycle encodes no side; more have too many outlines
///   ([`one_outline`]).
/// - `k = 2`: once round the face and twice round the rest. The reader refuses
///   it at any clear point that it finds off the face ([`side`]). That is
///   evidence and no certificate: a lone loop passes whose every remainder is
///   too thin to hold one.
/// - `k > 2`: more than once round every point, and none is read.
///
/// The outlines are counted whatever `k` is. A hole that is a loop of its own
/// runs the same way under either bit, so it counts as an outline under the
/// wrong one however thin it is, and that is no agreement among points.
///
/// # Errors
///
/// [`chart_side`]'s, past the chart's own.
fn face_side<T: Decide, C: side::Chart<T::Value>>(
    view: crate::FaceView<'_, T>,
    sheet: &TrimChart<T>,
    on: impl Fn() -> C,
    chain: impl Fn(&Lift<T>) -> Result<WoundChain<C::Stretch>, SplineTrimGap>,
    poles: Option<PoleCorners>,
    band: Band,
) -> Result<Sign, ChartSideUnread> {
    let body = view.body();
    let area = view.area_loops().map_err(|_| ChartSideUnread::NoOutline)?;
    let read = |lift| read_chain(body, lift, &chain);
    let whole = || {
        let lifts = area.cycles().map(|(lp, _)| Lift::read(body, lp.key()));
        lifts.map(read).collect::<Result<Vec<_>, _>>()
    };
    // What a pole leaves unread is said of loops that are read and close: one
    // that does not is refused for that, as with no pole on it.
    let refused = |why| {
        let decks: Vec<_> = whole()?.iter().map(|(wound, _)| wound.deck).collect();
        strip_channel(&decks, sheet.periods.map(|p| p.is_some()))?;
        Err(why)
    };
    let chains = match poles {
        // Not both poles: nothing turns by the face's bit at two of them.
        None => return Ok(chains_side(sheet, on(), &whole()?, band)?.1),
        Some(poles) if !poles.told && area.cycles().count() == 1 => {
            return refused(ChartSideUnread::Refused(CurvedSideWhy::PoleUntold));
        }
        // `k = 1`, one cycle.
        Some(poles) if poles.corners == [[1; 2]] => {
            return refused(if poles.told {
                ChartSideUnread::BothPoles
            } else {
                ChartSideUnread::Refused(CurvedSideWhy::PoleUntold)
            });
        }
        // Any `k`, neither pole inside.
        Some(poles) if poles.inside == [false; 2] => {
            let walks = poles.walks.iter();
            walks
                .map(|walk| read(Lift::read_surface_cycle(body, view.key(), walk)))
                .collect::<Result<_, _>>()?
        }
        // `k > 1`, a pole inside: the cycles alone do not close about it.
        Some(_) => whole()?,
    };
    let (strip, side) = chains_side(sheet, on(), &chains, band)?;
    // A lone chain is its own outline.
    if chains.len() > 1 {
        let decks: Vec<_> = chains.iter().map(|(wound, _)| wound.deck).collect();
        let alone = |k: usize| loops_side(sheet, on(), &[as_loop(&chains[k])], None, band);
        one_outline(&decks, strip, side, alone).map_err(ChartSideUnread::Refused)?;
    }
    Ok(side)
}

/// A loop's chain, and the edges that its rows are.
type Chained<P, S> = (WoundChain<P>, Vec<side::Row<S>>);

/// The chain that `chain` reads of a loop's `lift`, and the edges that its
/// rows are.
fn read_chain<T: Decide, P>(
    body: &Body<T>,
    lift: Result<Lift<T>, crate::pcurves::LiftGap>,
    chain: impl Fn(&Lift<T>) -> Result<WoundChain<P>, SplineTrimGap>,
) -> Result<Chained<P, T::Value>, ChartSideUnread> {
    let lift = lift.map_err(|_| ChartSideUnread::Refused(CurvedSideWhy::Unlifted))?;
    let wound = chain(&lift).map_err(ChartSideUnread::of_chain)?;
    let rows = TrimChart::edges(body, &lift, &wound.rows).map_err(ChartSideUnread::of_chain)?;
    Ok((wound, rows))
}

fn as_loop<P, S: Real>((wound, rows): &Chained<P, S>) -> side::Loop<'_, S, P> {
    side::Loop {
        pieces: &wound.pieces,
        rows,
    }
}

/// The side that `chains` on `sheet`, whose chart is `on`, bound together, and
/// the channel they wind.
///
/// # Errors
///
/// [`chart_side`]'s, past the chart's and the chains' own.
fn chains_side<T: Decide, C: side::Chart<T::Value>>(
    sheet: &TrimChart<T>,
    on: C,
    chains: &[Chained<C::Stretch, T::Value>],
    band: Band,
) -> Result<(Option<Channel>, Sign), ChartSideUnread> {
    let decks: Vec<_> = chains.iter().map(|(wound, _)| wound.deck).collect();
    let strip = strip_channel(&decks, sheet.periods.map(|p| p.is_some()))?;
    let loops: Vec<_> = chains.iter().map(as_loop).collect();
    let side = loops_side(sheet, on, &loops, strip, band).map_err(ChartSideUnread::Refused)?;
    Ok((strip, side))
}

/// **A face on both poles has one outline**, the side of its chains read as
/// `side`: its surface cycles, or its whole loops where a pole is inside it.
/// Under the wrong bit ([`face_side`]) cycles that have one corner at each pole
/// close on two pieces, each wound as a region is: a lune with a hole becomes
/// the lune beside it and the disc in the hole, and a band between two rims,
/// each through a pole, becomes two discs. So what is asked is how many
/// outlines there are.
///
/// Without a `strip` one loop, read `alone`, runs as the outline and every
/// other against it. With one, the two loops that wind it, one each way
/// (`decks`), are the outline, and every other runs against it.
///
/// # Errors
///
/// [`CurvedSideWhy::NoOneRegion`] where there is another number; and `alone`'s,
/// of a loop whose own way round is not read.
fn one_outline(
    decks: &[Deck],
    strip: Option<Channel>,
    side: Sign,
    alone: impl Fn(usize) -> Result<Sign, CurvedSideWhy>,
) -> Result<(), CurvedSideWhy> {
    let winds = |deck: &Deck| deck.u != 0 || deck.v != 0;
    let mut outlines = 0;
    for (k, deck) in decks.iter().enumerate() {
        if winds(deck) || alone(k)? == side {
            outlines += 1;
        }
    }
    let of_one = if strip.is_some() { 2 } else { 1 };
    if outlines == of_one {
        Ok(())
    } else {
        Err(CurvedSideWhy::NoOneRegion)
    }
}

/// The reader of `loops` on `sheet`, whose chart is `on`, that wind the
/// channel `wound` where they do not close.
///
/// # Errors
///
/// [`side::Sheet::of`]'s.
fn laid_on<'a, T: Decide, C: side::Chart<T::Value>>(
    sheet: &TrimChart<T>,
    on: C,
    loops: &[side::Loop<'a, T::Value, C::Stretch>],
    wound: Option<Channel>,
    band: Band,
) -> Result<side::Sheet<'a, T::Value, C>, side::SideUnread> {
    side::Sheet::of(
        on,
        (sheet.domain, sheet.start.map(T::without_tangent)),
        sheet.periods.map(|p| p.map(T::without_tangent)),
        loops,
        wound,
        band,
    )
}

/// The side that `loops` on `sheet`, whose chart is `on`, bound, winding the
/// channel `strip` where they do not close.
///
/// # Errors
///
/// [`chart_side`]'s, past the chart's and the chains' own.
fn loops_side<T: Decide, C: side::Chart<T::Value>>(
    sheet: &TrimChart<T>,
    on: C,
    loops: &[side::Loop<'_, T::Value, C::Stretch>],
    strip: Option<Channel>,
    band: Band,
) -> Result<Sign, CurvedSideWhy> {
    let sheet = laid_on(sheet, on, loops, strip, band)?;
    Ok(sheet.side(band)?)
}

/// A chart channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    U,
    V,
}

/// The channel a face's loops wind, each loop's winding one of `decks`,
/// on a chart decided closed in each channel `closed` says: `None` where
/// every loop closes.
///
/// # Errors
///
/// [`SplineTrimGap::NoClosedLift`]: the windings do not sum to zero, so
/// the loops bound no region of the chart; or the loops wind both
/// channels. [`ChartSideUnread::Unencoded`]: the chart is closed across
/// the one channel they wind.
fn strip_channel(decks: &[Deck], closed: [bool; 2]) -> Result<Option<Channel>, ChartSideUnread> {
    let unread = Err(ChartSideUnread::of_chain(SplineTrimGap::NoClosedLift));
    let (u, v) = decks.iter().fold((0_i64, 0_i64), |(u, v), d| {
        (u + i64::from(d.u), v + i64::from(d.v))
    });
    let (along_u, along_v) = (
        decks.iter().any(|d| d.u != 0),
        decks.iter().any(|d| d.v != 0),
    );
    match (along_u, along_v) {
        _ if u != 0 || v != 0 => unread,
        (false, false) => Ok(None),
        (true, false) if !closed[1] => Ok(Some(Channel::U)),
        (false, true) if !closed[0] => Ok(Some(Channel::V)),
        (true, true) => unread,
        _ => Err(ChartSideUnread::Unencoded),
    }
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

impl<S: Decide<Value = S>> Trim<S> {
    /// The trim of `face` on `chart` (`cells` its Bézier decomposition),
    /// read from the loops that bound area
    /// ([`crate::FaceView::area_loops`]); `None` where the face has no
    /// outline, a loop's chain is not read past its placeholders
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
        for (lp, _) in view.area_loops().ok()?.cycles() {
            let lift = Lift::read_past_placeholders(body, lp.key()).ok()?;
            chains.push(sheet.chain(&lift).ok()?);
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

    /// **The window of the chart the trim lies in**, in the chart's own
    /// coordinates: the box of its pieces, or the whole domain along a
    /// closed channel where the box leaves it, since the trim's copies a
    /// period apart may then lie anywhere on it. A place to look for its
    /// points, and no bound: it is moved off the origin as rounded.
    pub(crate) fn window(&self) -> Rect {
        let [ou, ov] = self.origin_value();
        let along = |k: usize, reach: (f64, f64), domain: (f64, f64)| {
            let leaves = reach.0 < domain.0 || reach.1 > domain.1;
            if self.periods[k].is_some() && leaves {
                domain
            } else {
                reach
            }
        };
        Rect {
            u: along(0, self.reach.u, self.domain.u),
            v: along(1, self.reach.v, self.domain.v),
        }
        .shifted(ou, ov)
    }

    /// The periods as the `f64` a query's copies are read apart by.
    fn period_values(&self) -> [Option<f64>; 2] {
        self.periods.map(|p| p.map(S::value_channel))
    }

    /// The box of every piece; `None` where one has none.
    fn reach_of(pieces: &[Piece<S>]) -> Option<Rect> {
        let (first, rest) = pieces.split_first()?;
        rest.iter()
            .try_fold(first.bbox()?, |reach, p| Some(reach.hull(p.bbox()?)))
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
    /// chart, then its way out, then the copies (`copies`) or `q` alone. It is
    /// the narrowest of [`Self::windows`] whose way out is past the band, which
    /// is all that a window has to be, and it reads the fewest cells.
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
        let mut pending = OpenRuns::default();
        // The narrowest first, since each reads the cells it overlaps.
        for window in self.windows(q, reach).rev() {
            // Off the chart, a wider one may reach it.
            let Some(window) = window else { continue };
            let arms = pending.hold_on(
                || self.arms_over(cells, window, chart),
                |arms| arms.as_ref().err().copied().flatten(),
            );
            // A wider window's arms are no longer, but for rounding, which
            // may leave this one none: so the next is still asked.
            let Ok(arms) = arms else { continue };
            // A path from `q` out of the window is at least the window's
            // way out long, so every piece's clearance is at most that:
            // it is decided past the band once, here. A wider window has a
            // longer way out, and is asked only where this one's is not.
            let out = pending.hold_on(
                || self.exits_clear(q, window, arms, clear),
                |out| out.err().flatten(),
            );
            if out.is_err() {
                continue;
            }
            pending.passed("this window's arms and its way out are decided");
            return if copies {
                self.copies(at, arms, clear)
            } else {
                self.copy(at, arms, clear)
            };
        }
        stops(pending, ChainSideStop::NoWindow)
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
    /// the last's; `None` where one is empty, or `q` is wider than a closed
    /// channel's period. An open channel's is clipped to the domain. A
    /// closed channel's runs on past the domain's ends, its seam being an
    /// edge of nothing, and is a period wide at most, so that it holds no
    /// point of the chart twice. That is the window's stated shape, and not
    /// what keeps an answer sound: every copy of the query is read.
    ///
    /// **They are read in two orders.** A query's reading takes the narrowest
    /// that will do ([`Self::read_window`]), since a window costs the cells it
    /// overlaps. The gap of two loops takes the widest that has arms
    /// (`Trim::meter_about`, in [`loops`]), since it can show no way longer than
    /// the window's way out. A ring's reading on an analytic chart
    /// (`pcurves_rings`' `Ring::side`) takes its own widest first: arms in closed
    /// form cost the same over any window.
    fn windows(
        &self,
        q: Rect,
        room: (f64, f64),
    ) -> impl DoubleEndedIterator<Item = Option<Rect>> + '_ {
        let side = |(q0, q1): (f64, f64), r: f64, (d0, d1): (f64, f64), p: Option<f64>| {
            let (w0, w1) = match p.filter(|p| *p > 0.0) {
                Some(p) => {
                    let most = 0.5 * (p - (q1 - q0));
                    let r = (most >= 0.0).then(|| r.min(most))?;
                    (q0 - r, q1 + r)
                }
                None => ((q0 - r).max(d0), (q1 + r).min(d1)),
            };
            (w0 < w1).then_some((w0, w1))
        };
        let [pu, pv] = self.period_values();
        (0..HALVINGS).map(move |halving| {
            let scale = f64::from(1u32 << halving);
            Some(Rect {
                u: side(q.u, room.0 / scale, self.domain.u, pu)?,
                v: side(q.v, room.1 / scale, self.domain.v, pv)?,
            })
        })
    }

    /// The arms over `window`, one of [`Self::windows`] or the domain, about
    /// the origin: the least over its parts, each moved by whole periods
    /// into the domain and read from the cells there, so nothing is taken
    /// as smooth across a seam. None where one part has none, whatever the
    /// others read. A closed channel's gap was decided zero when the chart
    /// was read as closed, and a way across the seam is not charged for it
    /// again: it is measured along the chart, and may be up to a zero
    /// shorter in space for each crossing, which leaves a way past the band
    /// past the zero. Where one reading bounds the whole chart
    /// ([`Trim::stretch`]) it is the answer over any window.
    fn arms_over(&self, cells: &[Patch<S>], window: Rect, band: Band) -> Arms<S> {
        if let Some(stretch) = &self.stretch {
            return crate::chart_region::stretch_arms(
                stretch,
                SplineTrimRead::Arm,
                arm_floor,
                band,
            )
            .map_err(arms_refused);
        }
        let mut least: Option<(InfSpeed<S>, InfSpeed<S>)> = None;
        for moved in self.laps_of(window) {
            let (u, v) = window_arms(cells, moved, band)?;
            least = Some(least.map_or((u, v), |(lu, lv)| {
                (
                    InfSpeed::new(lu.get().min(u.get())),
                    InfSpeed::new(lv.get().min(v.get())),
                )
            }));
        }
        least.ok_or(None)
    }

    /// `window`, about the origin, where the chart holds it: moved by each
    /// whole number of periods that brings some of it into the domain. It is
    /// the whole window each time, since a part that its end cuts thin is
    /// read wider by its share of it ([`Rect::held_wide`]).
    fn laps_of(&self, window: Rect) -> impl Iterator<Item = Rect> {
        let [ou, ov] = self.origin_value();
        let [pu, pv] = self.period_values();
        let us = laps_onto(window.u, self.domain.u, pu);
        let vs = laps_onto(window.v, self.domain.v, pv);
        let domain = self.domain;
        (us.into_iter())
            .flat_map(move |du| vs.clone().into_iter().map(move |dv| (du, dv)))
            .map(move |(du, dv)| window.shifted(du, dv))
            .filter(move |moved| moved.overlap(domain).is_some())
            .map(move |moved| moved.shifted(ou, ov))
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
        let [pu, pv] = self.period_values();
        let (us, vs) = (
            laps_onto(q.u, self.reach.u, pu),
            laps_onto(q.v, self.reach.v, pv),
        );
        if us.len() * vs.len() > COPIES {
            let ran_out = Allowed::fixed(Cap::new(&COPIED, COPIES)).ran_out(COPIES);
            return Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work(ran_out)));
        }
        // A copy in band is decided past where another reads in: one copy in
        // is in, whatever the others read. The first in band is reported,
        // ahead of any stop.
        let (mut pending, mut stopped) = (OpenRuns::default(), None);
        for &du in &us {
            for &dv in &vs {
                let side = pending.hold_on(
                    || self.copy(q.shifted(du, dv), arms, band),
                    |side| match side {
                        Side::Near(why) => why.in_band(),
                        Side::In | Side::Out => None,
                    },
                );
                match side {
                    Side::In => {
                        pending.passed("a copy reads in, whatever the others read");
                        return Side::In;
                    }
                    Side::Near(ChainSideUnread::Stopped(stop)) => {
                        stopped = stopped.or(Some(stop));
                    }
                    Side::Out | Side::Near(ChainSideUnread::InBand(_)) => {}
                }
            }
        }
        in_band(pending).unwrap_or(match stopped {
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

/// **What moves the range `q` onto `onto` on a channel of period `p`**, by
/// [`periods_onto`]: no move but none, `0.0`, on an open channel. No more than
/// the two spare ones beside the most copies a query is read at
/// ([`COPIES`]); a range and an `onto` each about a period long have fewer.
fn laps_onto(q: (f64, f64), onto: (f64, f64), p: Option<f64>) -> Vec<f64> {
    match p.filter(|p| *p > 0.0) {
        Some(p) => periods_onto(q, onto, p)
            .take(COPIES + 3)
            .map(|n| n * p)
            .collect(),
        None => vec![0.0],
    }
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

    fn tips(&self) -> [Self; 2] {
        [self.first(), self.last()].map(|h| Piece::segment(h, h))
    }
}

/// Close the chain's gap to `to`: a segment from its last end, where
/// that end is not `to` itself in homogeneous form
/// ([`geom_core::Real::same_number`]), so the chain is continuous. A
/// segment laid between two copies of one point has no length.
fn close_gap<S: Decide<Value = S>, P: side::Stretch<S>>(chain: &mut Vec<P>, to: Node<S>) {
    if let Some(last) = chain.last() {
        let from = last.last();
        if !(0..3).all(|c| from[c].same_number(to[c])) {
            chain.push(P::segment(from, to));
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
        .zip(image.held_weights())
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

/// **The cells of a spline face's chart**, as its readers are handed them:
/// cut, or not cut where the trim asks for none. That none were cut says
/// nothing of the chart, so it is no empty list.
pub(crate) enum ChartCells<S: Real> {
    /// Every cell of the chart.
    Every(Vec<Patch<S>>),
    /// A screw's wall's, one stretch of which bounds every window
    /// ([`screw_stretch`]).
    Uncut,
}

impl<S: Decide<Value = S>> ChartCells<S> {
    /// The cells of `surface`'s `chart`; `None` where they do not cut.
    pub(crate) fn of<T: Decide<Value = S>>(
        surface: &Surface<T>,
        chart: &NurbsSurface<T>,
    ) -> Option<Self> {
        match screw_stretch(surface) {
            Some(_) => Some(Self::Uncut),
            None => bezier_cells(&chart.value_view()).map(Self::Every),
        }
    }

    /// What the trim's readings are handed ([`Trim::of`], [`Trim::place`]).
    pub(crate) fn for_trim(&self) -> &[Patch<S>] {
        match self {
            Self::Every(cells) => cells,
            Self::Uncut => &[],
        }
    }

    /// Cells of `surface`'s chart that hold every point of it within `r` of
    /// `c`, or within the band past that; `None` where they do not cut.
    pub(crate) fn about<T: Decide<Value = S>>(
        &self,
        surface: &Surface<T>,
        (c, r): (geom_core::Point3<S>, S),
        band: Band,
    ) -> Option<std::borrow::Cow<'_, [Patch<S>]>> {
        match self {
            Self::Every(cells) => Some(cells.into()),
            Self::Uncut => {
                let chart = surface.spline_chart()?.value_view();
                match geom_brep::screw_stand::screw_rows_near(surface, (c, r), band) {
                    Some(rows) => bezier_cells_near(&chart, rows),
                    None => bezier_cells(&chart),
                }
                .map(Into::into)
            }
        }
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

/// **What a side of a cell is to the inside of the curve or the face.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellSide {
    /// The chart runs on across it with one derivative.
    Smooth,
    /// The chart runs on across it, or closes on it, with a crease or with no
    /// derivative told.
    Crease,
    /// No inner point lies on it: the end of an edge, or a side of an open
    /// chart.
    End,
}

/// One Bézier cell and what its sides are: `u` low and high, `v` low and
/// high.
#[derive(Clone, Debug)]
pub(crate) struct SidedCell<T: Real> {
    pub(crate) patch: Patch<T>,
    pub(crate) sides: [CellSide; 4],
}

/// The two sides of each Bézier cell along one channel: a crease at a knot
/// of full multiplicity.
pub(crate) fn sides_along<T: Decide>(
    knots: &geom_core::spline::Knots<T>,
    [first, last]: [CellSide; 2],
) -> Vec<[CellSide; 2]> {
    let runs: Vec<usize> = knots.runs().map(|(_, m)| m).collect();
    let mut at = vec![first];
    for &m in runs.iter().skip(1).take(runs.len().saturating_sub(2)) {
        at.push(if m >= knots.degree() {
            CellSide::Crease
        } else {
            CellSide::Smooth
        });
    }
    at.push(last);
    at.windows(2).map(|w| [w[0], w[1]]).collect()
}

/// **The Bézier cells of `curve` over `[a, b]`**, ascending: each a
/// [`Patch`] of degree nought along `v`, cut as [`bezier_cells`] cuts a
/// chart, about the curve's first control point, with what its two ends are
/// to the curve's inside. `None` where the decomposition does not run.
pub(crate) fn curve_cells<T: Decide<Value = T>>(
    curve: &geom::NurbsCurve3<T>,
    (a, b): (f64, f64),
) -> Option<Vec<SidedCell<T>>> {
    let knots = curve.knot_values();
    let (p, origin) = (knots.degree(), *curve.control().first()?);
    let centre = origin - Point3::origin();
    let row = (curve.control().iter())
        .zip(curve.held_weights())
        .map(|(&c, &w)| {
            let d = c - origin;
            [d.x * w, d.y * w, d.z * w, w]
        })
        .collect();
    let control: Vec<Control<T, 4>> = refined(knots, row, &bezier_insertions(knots)?)?;
    let breaks = knots.breakpoint_values()?;
    let sides = sides_along(knots, [CellSide::End; 2]);
    if p == 0
        || sides.len() + 1 != breaks.len()
        || control.len() != sides.len() * p + 1
        || !control.iter().all(|h| h[3].structure_positive())
    {
        return None;
    }
    let (a, b) = (a.min(b), a.max(b));
    let cells: Vec<_> = (sides.into_iter().enumerate())
        .filter_map(|(k, [first, last])| {
            let whole = Patch {
                rect: Rect {
                    u: (breaks[k], breaks[k + 1]),
                    v: (0.0, 0.0),
                },
                pu: p,
                pv: 0,
                net: control[k * p..=k * p + p].to_vec(),
                centre,
            };
            let part = (whole.rect.u.0.max(a), whole.rect.u.1.min(b));
            if part.0 >= part.1 {
                return None;
            }
            // An end of the span is an end of the curve read.
            let side = |own: f64, span: f64, side| if own == span { CellSide::End } else { side };
            let sides = [
                side(part.0, a, first),
                side(part.1, b, last),
                CellSide::End,
                CellSide::End,
            ];
            let patch = whole.restricted(Rect {
                u: part,
                v: whole.rect.v,
            });
            Some(SidedCell { patch, sides })
        })
        .collect();
    (!cells.is_empty()).then_some(cells)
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
    for surface in window_surfaces(cells, window) {
        let surface = surface.ok_or(None)?;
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

/// Each cell that `window` overlaps, restricted to it
/// ([`Rect::held_wide`]); `None` for one that is not a surface.
fn window_surfaces<T: Decide<Value = T>>(
    cells: &[Patch<T>],
    window: Rect,
) -> impl Iterator<Item = Option<Surface<T>>> {
    cells.iter().filter_map(move |cell| {
        let part = cell.rect.overlap(window)?;
        #[cfg(test)]
        probe::cell_read();
        Some(cell.restricted(part.held_wide(window, cell.rect)).surface())
    })
}

/// Counts the cells [`window_surfaces`] restricts, for rows.
#[cfg(test)]
pub(crate) mod probe {
    use std::cell::Cell;

    std::thread_local! {
        static CELLS: Cell<u64> = const { Cell::new(0) };
    }

    /// A cell restricted to a window, counted ([`cells_read_by`]).
    pub(crate) fn cell_read() {
        CELLS.with(|c| c.set(c.get() + 1));
    }

    /// What `f` returns, and the cells its windows restricted on this thread.
    pub(crate) fn cells_read_by<R>(f: impl FnOnce() -> R) -> (R, u64) {
        let before = CELLS.with(Cell::get);
        let r = f();
        (r, CELLS.with(Cell::get) - before)
    }
}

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
mod close_gap_rows {
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Interval, Real as _, Sym};

    use super::{Piece, close_gap};

    /// **A gap is closed between two values that share their ends.** `x`
    /// and `(x + x) − x` over a box have one pair of ends and were
    /// computed two ways, so the segment between them is laid; between
    /// `x` and itself none is. Red where the ends alone are compared.
    #[test]
    fn a_gap_between_two_computed_values_is_closed() {
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (laid, _) = with_session(budget, || {
            let over = Interval::from_bounds(1.0, 2.0);
            let x = Sym::param_over(ParamSymbol::new(0xc105e), over, 1.0, 2.0);
            let node = |u| [u, Sym::zero(), Sym::one()];
            [x, (x + x) - x].map(|to| {
                let mut chain = vec![Piece::segment(node(Sym::zero()), node(x))];
                close_gap(&mut chain, node(to));
                chain.len()
            })
        });
        assert_eq!(laid, [1, 2]);
    }
}
