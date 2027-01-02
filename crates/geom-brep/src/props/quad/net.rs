//! **The patch substrate** every patch lane evaluates on: the checked
//! net ([`PatchNet`]), its derivative grids ([`PatchGrid`]) with the
//! loose knot structures of the derivatives no clamped vector spells,
//! how a direction collapses ([`Collapse`]), span-local de Boor, and the
//! exact Newton–Cotes weights.

use core::cell::OnceCell;

use super::cells::cell_locator;
use geom::ConstantAlong;
use geom_core::Bounds;
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, cross};
use geom_core::spline::net::TensorNet;
use geom_core::spline::{
    Derived, KnotVector, LooseKnots, Param, ParamRange, SplineCoeffs, TensorChannels,
    constant_weight, diagonal_in_span,
};

use crate::props::PropsError;
use crate::props::bracket::pt;

/// **One span's polynomial at an enclosed parameter**: `active` the
/// `p + 1` coefficients of the span whose first control is `first`, over
/// the knot list `u` they are a span of. [`Located::read`], the one caller,
/// forms `active` from the span that `first` names, so every index here is
/// in range.
///
/// A `t` lying whole in the span's closure is the piece's blossom on
/// the diagonal ([`diagonal_in_span`], every level
/// [`Certification::between`]). Any other `t` — a vertex pad's node past
/// the domain, or one straddling a span end — is the polynomial
/// extension: de Boor's recurrence with the affine step
/// `(1 − α)·x + α·y`, sound for any `α`, since a ratio past `[0, 1]` is
/// no combination between its sources.
fn de_boor_on(u: &[f64], p: usize, first: usize, active: &[Interval], t: Interval) -> Interval {
    if let Some(value) = diagonal_in_span(u, p, first, active, t) {
        return value;
    }
    let mut d = active.to_vec();
    for r in 1..=p {
        for j in (r..=p).rev() {
            let i = first + j;
            let denom = pt(u[i + p + 1 - r]) - pt(u[i]);
            let alpha = (t - pt(u[i])) / denom;
            d[j] = (pt(1.0) - alpha) * d[j - 1] + alpha * d[j];
        }
    }
    d[p]
}

/// The pair's value at an exact parameter, in the span containing `t`,
/// refused at a non-finite `t`.
pub(super) fn eval_at(pair: SplineCoeffs<'_, Interval>, t: f64) -> Interval {
    read_line(
        Located::clamped(pair.knots(), Collapse::At(t)),
        pair.coeffs(),
    )
}

/// Hull of a scalar B-spline over `range` ([`Located::read`]).
pub(super) fn range_hull(pair: SplineCoeffs<'_, Interval>, range: ParamRange) -> Interval {
    read_line(
        Located::clamped(pair.knots(), Collapse::Over(range)),
        pair.coeffs(),
    )
}

/// A ring-bracketed 3-vector (a control point, an enclosure).
pub type RVec3 = [Interval; 3];

/// Widens both ends by a nonnegative pad (the honesty-pad fold).
pub(super) fn widen(x: Interval, pad: f64) -> Interval {
    x.ends()
        .map_or(x, |e| Interval::from_bounds(e.lo() - pad, e.hi() + pad))
}

/// How a tensor direction collapses: a thin evaluation, a thin
/// evaluation of THIS SPAN'S polynomial at an enclosed parameter (the
/// exact Newton–Cotes lane — the span is located by a strictly
/// interior point, and the span polynomial is evaluated even at the
/// span's closed endpoints, which is exactly what integrating that
/// polynomial over the span wants), or a range hull.
#[derive(Clone, Copy)]
pub(super) enum Collapse<'a> {
    At(f64),
    AtSpan {
        /// A point strictly inside the target span (locates it in
        /// every derivative knot vector at once — they share
        /// breakpoints).
        mid: f64,
        /// The enclosed evaluation parameter.
        t: &'a Interval,
    },
    Over(ParamRange),
}

/// One direction's knot structure: a real knot vector, or the
/// [`Loose`] structure of a derivative no clamped vector spells.
#[derive(Clone)]
pub(super) enum Dir {
    Kv(KnotVector),
    Loose(Loose),
}

/// A derivative direction whose knot vector is **not representable** as
/// a [`KnotVector`] — shared by the patch lanes' [`Dir`] and the 1-D
/// [`Level`](super::green::Level). Its knots are a [`LooseKnots`], which locates spans as a
/// clamped vector does.
#[derive(Clone)]
pub(super) enum Loose {
    /// A derivative of degree ≥ 1: an interior knot
    /// of multiplicity equal to the parent's degree (the standard
    /// rational-arc structure) makes the derivative genuinely
    /// DISCONTINUOUS there, and the clamped invariant refuses interior
    /// multiplicity above the degree. Evaluated span-locally
    /// on the loose knots; the discontinuity is honest, and no
    /// patch cell spans it — the composite cells are cut on the
    /// interior knots ([`knot_aligned_cuts`](super::cells::knot_aligned_cuts)).
    Raw(LooseKnots),
    /// The degree-0 remnant a derivative ladder bottoms out at:
    /// coefficients are per-span constants over `knots[i]..knots[i+1]`
    /// — the parent's interior knot list, kept so span-LOCAL collapse
    /// stays exact; the 1-D ladder's whole-domain hull would lose the
    /// per-span constancy the Newton–Cotes lane depends on.
    Const(LooseKnots),
}

impl Loose {
    /// A [`Derived`]'s clamped payload, or the structure no clamped
    /// vector spells.
    pub(super) fn from_derived<V>(derived: Derived<V>) -> Result<V, Self> {
        match derived {
            Derived::Vector(v) => Ok(v),
            Derived::SpanConstant(knots) => Err(Self::Const(knots)),
            Derived::Discontinuous(knots) => Err(Self::Raw(knots)),
        }
    }

    /// [`Loose::Raw`] at degree ≥ 1, [`Loose::Const`] at 0.
    fn of(knots: LooseKnots) -> Self {
        if knots.degree() >= 1 {
            Self::Raw(knots)
        } else {
            Self::Const(knots)
        }
    }

    /// The structure one derivative down and the line step onto it, or
    /// `None` at per-span constants (the ladder's outer-None).
    pub(super) fn step(&self) -> Option<(Self, DerivTake)> {
        match self {
            Self::Raw(knots) => {
                let below = knots.derivative()?;
                let knots = knots.clone();
                Some((
                    Self::of(below),
                    Box::new(move |c: &[Interval]| raw_deriv(&knots, c)),
                ))
            }
            Self::Const(_) => None,
        }
    }
}

/// `line` as the coefficients of `knots`: every line a [`Loose`]
/// direction reads is built at its [`LooseKnots::control_count`], so a
/// line of another length is a broken grid, not an input.
fn loose_line<'l>(knots: &LooseKnots, line: &'l [Interval]) -> &'l [Interval] {
    counted_line(knots.control_count(), line)
}

/// `line`, `count` long: every line this module reads is built at its
/// direction's count, so one of another length is a broken grid.
fn counted_line(count: usize, line: &[Interval]) -> &[Interval] {
    if line.len() != count {
        unreachable!(
            "a line is its direction's count long: {} coefficients against {count}",
            line.len(),
        );
    }
    line
}

/// [`eval_at`] on loose knots.
pub(super) fn raw_eval(knots: &LooseKnots, coeffs: &[Interval], t: f64) -> Interval {
    read_line(Located::loose(knots, Collapse::At(t)), coeffs)
}

/// [`range_hull`] on loose knots.
pub(super) fn raw_range_hull(
    knots: &LooseKnots,
    coeffs: &[Interval],
    range: ParamRange,
) -> Interval {
    read_line(Located::loose(knots, Collapse::Over(range)), coeffs)
}

/// `line` read by a located collapse, refused where none was located.
fn read_line(at: Option<Located<'_>>, line: &[Interval]) -> Interval {
    at.map_or_else(Interval::refused, |at| {
        at.read(&counted_line(at.count(), line)[at.window()])
    })
}

/// **A collapse located on its direction**: the spans it reads, found
/// once for every line along the direction.
struct Located<'a> {
    knots: &'a [f64],
    degree: usize,
    /// The first and last span it reads, both nonempty but for the last of
    /// a range that ends on a repeated knot.
    first: usize,
    last: usize,
    /// The parameter a point collapse evaluates at, in the one span; `None`
    /// for a hull.
    at: Option<Interval>,
}

impl<'a> Located<'a> {
    /// `op` on a clamped vector.
    fn clamped(kv: &'a KnotVector, op: Collapse<'_>) -> Option<Self> {
        Self::on(kv.knots(), kv.degree(), |t| kv.span_of(t).index(), op)
    }

    /// `op` on loose knots.
    fn loose(knots: &'a LooseKnots, op: Collapse<'_>) -> Option<Self> {
        Self::on(knots.knots(), knots.degree(), |t| knots.span_of(t), op)
    }

    /// `op` where `span_of` locates it; `None` where its parameter names no
    /// place: a point that is not finite, or a locator that is NaN.
    ///
    /// **The last span a closed range reads** is the one holding its end,
    /// unless the range ENDS on a knot, where it is the span before. The
    /// locator assigns a knot to the span starting at it, but the cells the
    /// lanes hull are closed cells `[x, k]` lying in ONE smooth piece, and
    /// what a cell's rule reads at `k` is the left piece's one-sided value.
    /// That holds for a derivative too, which may jump at a C⁰ knot: the
    /// cell's own piece's coefficients hull its one-sided values there, and
    /// the next span's describe a function the cell does not contain.
    /// Reading them hulls a neighbour the cell only touches (on a sliver
    /// span, a derivative 1e9 times the cell's own), and reads a cell
    /// ending at a C⁰ knot differently from the same cell of the one-span
    /// tile ending there.
    fn on(
        knots: &'a [f64],
        degree: usize,
        span_of: impl Fn(Param) -> usize,
        op: Collapse<'_>,
    ) -> Option<Self> {
        let (first, last, at) = match op {
            Collapse::At(t) => {
                // An infinite point is refused as well as a NaN one.
                let span = span_of(Param::new(t).filter(|_| t.is_finite())?);
                (span, span, Some(pt(t)))
            }
            Collapse::AtSpan { mid, t } => {
                let span = span_of(Param::new(mid)?);
                (span, span, Some(*t))
            }
            Collapse::Over(range) => {
                let (start, end) = range.ends();
                let (first, last) = (span_of(start), span_of(end));
                let on_a_knot = last > first && knots[last] == end.get();
                (first, if on_a_knot { last - 1 } else { last }, None)
            }
        };
        Some(Self {
            knots,
            degree,
            first,
            last,
            at,
        })
    }

    /// How many coefficients a line of the direction holds.
    fn count(&self) -> usize {
        self.knots.len() - self.degree - 1
    }

    /// The nonempty spans read. An empty one (at a repeated knot) holds no
    /// parameter, so its coefficients describe nothing of the range.
    fn spans(&self) -> impl Iterator<Item = usize> + '_ {
        (self.first..=self.last).filter(|&s| self.knots[s] < self.knots[s + 1])
    }

    /// The part of a line that [`Self::read`] is handed.
    fn window(&self) -> core::ops::Range<usize> {
        self.first - self.degree..self.last + 1
    }

    /// The places of a line that are read, in order: [`Self::window`]
    /// without those that only an empty span holds.
    fn places(&self) -> impl Iterator<Item = usize> + '_ {
        let mut next = 0;
        self.spans().flat_map(move |s| {
            let from = next.max(s - self.degree);
            next = s + 1;
            from..=s
        })
    }

    /// The collapse of a line, from its [`Self::window`]: the one span's
    /// polynomial at a point, or the hull of the spans' coefficients, which
    /// holds a B-spline over them by convexity.
    fn read(&self, window: &[Interval]) -> Interval {
        #[cfg(test)]
        LINES_COLLAPSED.with(|n| n.set(n.get() + 1));
        let first = self.first - self.degree;
        match self.at {
            Some(t) => de_boor_on(self.knots, self.degree, first, window, t),
            None => self
                .places()
                .map(|i| window[i - first])
                .reduce(Interval::hull)
                .unwrap_or_else(Interval::refused),
        }
    }
}

/// Derivative coefficients on loose knots. `degree ≥ 1` and the
/// line holds the direction's `knots.len() − degree − 1 ≥ 2`
/// coefficients, by the construction of [`Loose::Raw`] and [`Level::Loose`](super::green::Level::Loose),
/// so every index below is in range.
fn raw_deriv(loose: &LooseKnots, coeffs: &[Interval]) -> Vec<Interval> {
    let coeffs = loose_line(loose, coeffs);
    let (knots, degree) = (loose.knots(), loose.degree());
    #[allow(clippy::cast_precision_loss)]
    let p = pt(degree as f64);
    (0..coeffs.len() - 1)
        .map(|i| {
            let (a, b) = (knots[i + degree + 1], knots[i + 1]);
            // `knots[i+1] == knots[i+degree+1]` marks a DEGENERATE
            // (empty) span — the derivative has no coefficient there
            // because the function has no value there.
            // `LooseKnots::span_of` never selects an empty span, so this slot is only ever
            // hulled; zero is the safe filler (enlarging a hull can
            // never make a containment claim false).
            if a == b {
                return Interval::zero();
            }
            p * (coeffs[i + 1] - coeffs[i]) / (pt(a) - pt(b))
        })
        .collect()
}

/// One direction's coefficient-differentiation step: the map from a
/// line of the grid to the same line of its derivative grid.
type DerivTake = Box<dyn Fn(&[Interval]) -> Vec<Interval>>;

impl Dir {
    /// The number of coefficients a line along this direction holds —
    /// every net of a [`PatchGrid`] is built at its directions' counts,
    /// and every line a collapse reads is built at this one.
    fn count(&self) -> usize {
        match self {
            Self::Kv(kv) => kv.control_count(),
            Self::Loose(Loose::Raw(knots) | Loose::Const(knots)) => knots.control_count(),
        }
    }

    /// `op` located on this direction ([`Located`]).
    fn locate(&self, op: Collapse<'_>) -> Option<Located<'_>> {
        match self {
            Self::Kv(kv) => Located::clamped(kv, op),
            Self::Loose(Loose::Raw(knots) | Loose::Const(knots)) => Located::loose(knots, op),
        }
    }
}

/// A patch lane's UV rectangle: finite and of positive extent on each
/// side, held as the two ranges the lanes read over. [`PatchRect::new`]
/// is the lanes' one rectangle refusal.
#[derive(Clone, Copy)]
pub(super) struct PatchRect {
    pub(super) u: ParamRange,
    pub(super) v: ParamRange,
}

impl PatchRect {
    /// `(u0, u1, v0, v1)` as a rectangle, or the refusal for one that is
    /// empty, inverted, NaN or not finite.
    pub(super) fn new((u0, u1, v0, v1): (f64, f64, f64, f64)) -> Result<Self, PropsError> {
        // A finite difference of a strictly ordered pair: both ends are
        // finite and the side has positive extent.
        let side = |a: f64, b: f64| ParamRange::new(a, b).filter(|_| (b - a).is_finite() && a < b);
        match (side(u0, u1), side(v0, v1)) {
            (Some(u), Some(v)) => Ok(Self { u, v }),
            _ => Err(PropsError::QuadratureUnsupported {
                what: "empty or non-finite UV rectangle",
            }),
        }
    }

    /// The corners as `(u0, u1, v0, v1)`.
    pub(super) fn corners(self) -> (f64, f64, f64, f64) {
        (self.u.start(), self.u.end(), self.v.start(), self.v.end())
    }
}

/// The one number a coordinate's or a weight's bracket holds, or `None` where it holds more.
fn one_number(w: Interval) -> Option<f64> {
    w.ends().and_then(geom_core::Ends::point)
}

/// **A patch's bracketed control net over its two knot vectors**, with
/// its weights: one [`TensorChannels`] of four channels — the position
/// `(x, y, z)` and the weight, each its bracket — over the caller's
/// vectors, borrowed. [`PatchNet::new`] checks the counts once, so no
/// door reads a net beside vectors it is related to by count alone.
#[derive(Clone, Debug)]
pub struct PatchNet<'a> {
    net: TensorChannels<'a, 4>,
    /// Along which of `u` and `v` the caller holds the weights not to
    /// change ([`PatchNet::with_constant_weights`]).
    constant: ConstantAlong,
}

impl<'a> PatchNet<'a> {
    /// The net `control` (row-major, `v` fastest) with `weights` over
    /// `kv_u × kv_v`.
    ///
    /// # Errors
    ///
    /// [`PropsError::QuadratureUnsupported`] when `control` is not
    /// `kv_u`'s count by `kv_v`'s, `weights` not one per point, or a
    /// weight not finite.
    pub fn new(
        kv_u: &'a KnotVector,
        kv_v: &'a KnotVector,
        control: &[RVec3],
        weights: &[f64],
    ) -> Result<Self, PropsError> {
        let weights: Vec<Interval> = weights.iter().map(|&w| pt(w)).collect();
        Self::enclosed(kv_u, kv_v, control, &weights)
    }

    /// [`Self::new`] at weights held as enclosures.
    ///
    /// # Errors
    ///
    /// As [`Self::new`], a weight that certifies no two ends being one that
    /// is not finite.
    pub fn enclosed(
        kv_u: &'a KnotVector,
        kv_v: &'a KnotVector,
        control: &[RVec3],
        weights: &[Interval],
    ) -> Result<Self, PropsError> {
        let nv = kv_v.control_count();
        let extent = kv_u.control_count().checked_mul(nv);
        if extent != Some(control.len()) || weights.len() != control.len() {
            return Err(PropsError::QuadratureUnsupported {
                what: "a patch net that does not fill its knot vectors' extent, or whose \
                       weights are not one per control point",
            });
        }
        // A number that is not finite has no bracket to hold it.
        if weights.iter().any(|w| w.ends().is_none()) {
            return Err(PropsError::QuadratureUnsupported {
                what: "a patch net with a non-finite weight",
            });
        }
        Ok(Self {
            net: TensorChannels::from_fn(kv_u, kv_v, |i, j| {
                let k = i * nv + j;
                let c = control[k];
                [c[0], c[1], c[2], weights[k]]
            }),
            constant: ConstantAlong::default(),
        })
    }

    /// This net with what its carrier says of its weights along `u` and
    /// along `v` ([`geom::NurbsSurface::weights_constant`]).
    #[must_use]
    pub fn with_constant_weights(self, constant: ConstantAlong) -> Self {
        Self { constant, ..self }
    }
}

impl PatchNet<'_> {
    /// The `u` direction's knot vector.
    #[must_use]
    pub fn knots_u(&self) -> &KnotVector {
        self.net.knots_u()
    }

    /// The `v` direction's knot vector.
    #[must_use]
    pub fn knots_v(&self) -> &KnotVector {
        self.net.knots_v()
    }

    /// Control point `(i, j)` and its weight.
    pub(super) fn at(&self, i: usize, j: usize) -> (RVec3, Interval) {
        let [x, y, z, w] = self.net.channels().map(|c| c.net().get(i, j));
        ([x, y, z], w)
    }

    /// `f` of the weights, row-major. Two of them are compared as numbers
    /// alone ([`one_number`]): equal brackets may hold two weights.
    pub(super) fn with_weights<R>(&self, f: impl FnOnce(&[Interval]) -> R) -> R {
        let [.., w] = self.net.channels();
        f(w.net().as_flat())
    }

    /// Whether every coordinate and weight is a number.
    pub(super) fn is_of_numbers(&self) -> bool {
        (self.net.channels().iter())
            .all(|c| c.net().as_flat().iter().all(|&x| one_number(x).is_some()))
    }

    /// Whether the weights are not one constant ([`constant_weight`]). A
    /// weight that is not a number leaves that unshown, unless the carrier
    /// says it of both directions, and a net is read as rational then, which
    /// a constant one may be.
    pub(super) fn is_rational(&self) -> bool {
        !(self.constant.u && self.constant.v)
            && self.with_weights(|ws| {
                let values: Option<Vec<f64>> = ws.iter().map(|&w| one_number(w)).collect();
                values.is_none_or(|values| constant_weight(&values).is_none())
            })
    }

    /// The three channels of `f` over the net's vectors, `f` read at
    /// each control point and its weight.
    pub(super) fn map_points(&self, f: impl Fn(RVec3, Interval) -> RVec3) -> TensorChannels<'_, 3> {
        TensorChannels::from_fn(self.knots_u(), self.knots_v(), |i, j| {
            let (c, w) = self.at(i, j);
            f(c, w)
        })
    }

    /// The position channels — the net itself, weights apart.
    pub(super) fn positions(&self) -> TensorChannels<'_, 3> {
        self.map_points(|c, _| c)
    }

    /// The homogeneous net `A = w·P` — the numerator of the quotient
    /// statement `S = A/w` both rational lanes read.
    pub(super) fn homogeneous(&self) -> TensorChannels<'_, 3> {
        self.map_points(|c, w| [w * c[0], w * c[1], w * c[2]])
    }

    /// The weight net `w` as channel 0, the other two structural zeros.
    pub(super) fn weight_net(&self) -> TensorChannels<'_, 3> {
        self.map_points(|_, w| [w, Interval::zero(), Interval::zero()])
    }

    /// The refusal of a rational net with a weight that is not positive for
    /// every member: the rational hull property IS the
    /// positive-weight hypothesis, so it is a refusal, not a tolerance.
    ///
    /// # Errors
    ///
    /// [`PropsError::QuadratureUnsupported`] at a weight not certified
    /// above zero.
    pub(super) fn weights_positive(&self) -> Result<(), PropsError> {
        if self.with_weights(|ws| !ws.iter().all(|&w| certified_lo(w) > 0.0)) {
            return Err(PropsError::QuadratureUnsupported {
                what: "a rational patch with a non-positive weight: the convex-hull \
                       property (and with it every enclosure here) needs strictly \
                       positive weights",
            });
        }
        Ok(())
    }

    /// Whether every row of weights is shown to be one value along `v`:
    /// then `w = w(u)` and `f = N/w(u)³` leaves `v` to a polynomial
    /// numerator, which both rational lanes integrate exactly. A row with a
    /// weight that is not a number is shown so by its carrier alone, and
    /// otherwise takes the lane for weights that vary both ways.
    pub(super) fn weights_constant_along_v(&self) -> bool {
        let nv = self.knots_v().control_count();
        self.constant.v
            || nv > 0
                && self.with_weights(|ws| {
                    ws.chunks_exact(nv).all(|row| {
                        one_number(row[0])
                            .is_some_and(|w| row.iter().all(|&x| one_number(x) == Some(w)))
                    })
                })
    }

    /// Whether every column of weights is shown to be one value along
    /// `u`: [`Self::weights_constant_along_v`] of the
    /// [transposed](Self::transposed) net.
    pub(super) fn weights_constant_along_u(&self) -> bool {
        self.transposed().weights_constant_along_v()
    }

    /// The same patch with `u` and `v` exchanged: control point `(i, j)`
    /// of the result is `(j, i)` of this net, over the two vectors
    /// swapped. It is the same point set; its normal `S_v×S_u` is the
    /// negation of this net's.
    pub(super) fn transposed(&self) -> PatchNet<'_> {
        let [x, y, z, w] = self.net.channels();
        PatchNet {
            net: TensorChannels::from_fn(self.knots_v(), self.knots_u(), |i, j| {
                [
                    x.net().get(j, i),
                    y.net().get(j, i),
                    z.net().get(j, i),
                    w.net().get(j, i),
                ]
            }),
            constant: self.constant.transposed(),
        }
    }
}

/// One (possibly derivative-exhausted) tensor grid of a vector
/// channel triple, three [`TensorNet`]s over one shared extent — the
/// 2-D counterpart of
/// [`DerivLadder`](super::green::DerivLadder)'s levels: a [`Loose::Const`] direction holds
/// per-span constants, and a grid that differentiates to nothing at
/// all is `Option<PatchGrid> = None`, read as identically zero — sound
/// on a KNOT-FREE cell, where the piece really is one polynomial of
/// exhausted degree, and that is what [`knot_aligned_cuts`](super::cells::knot_aligned_cuts) makes
/// every cell of both patch composites.
///
/// Each net is `du.count() × dv.count()`: the base is built from a
/// [`TensorChannels`] at its two vectors' extents and each derivative
/// shrinks the direction it differences by one, as its `Dir` does. It
/// is not itself a [`TensorChannels`]: a derivative direction may be
/// [`Loose::Raw`] or [`Loose::Const`], which no clamped vector can spell,
/// and the grid carries those beside the nets as the tensor pair
/// carries its vectors.
pub(super) struct PatchGrid {
    du: Dir,
    dv: Dir,
    ch: [TensorNet; 3],
}
impl PatchGrid {
    /// The base grid: the three channels of one bracketed control net
    /// over its one pair of vectors.
    pub(super) fn base(net: &TensorChannels<'_, 3>) -> Self {
        Self {
            du: Dir::Kv(net.knots_u().clone()),
            dv: Dir::Kv(net.knots_v().clone()),
            ch: net.channels().map(|c| c.net().clone()),
        }
    }

    /// This direction's derivative structure and its line step, or
    /// `None` at a per-span constant (the ladder's outer-None).
    fn step(dir: &Dir) -> Option<(Dir, DerivTake)> {
        match dir {
            Dir::Kv(kv) => {
                let below = Loose::from_derived(kv.derived()).map_or_else(Dir::Loose, Dir::Kv);
                let kv = kv.clone();
                // The one knot-vector step (`TensorCoeffs`'s too).
                Some((
                    below,
                    Box::new(move |c: &[Interval]| kv.difference_coeffs(c)),
                ))
            }
            Dir::Loose(loose) => {
                let (below, take) = loose.step()?;
                Some((Dir::Loose(below), take))
            }
        }
    }

    /// The u-partial-derivative grid (`None` = identically zero away
    /// from knots — the ladder's outer-None).
    ///
    /// A step that does not answer `count() - 1` coefficients refuses
    /// its line (`TensorNet::diff_u`). Unreachable from here and kept
    /// as a guard: both steps answer `n - 1`, and `raw_deriv` fills a
    /// DEGENERATE (empty) span with an explicit zero itself rather
    /// than by returning fewer coefficients.
    pub(super) fn deriv_u(&self) -> Option<Self> {
        let (du, take) = Self::step(&self.du)?;
        Some(Self {
            du,
            dv: self.dv.clone(),
            ch: core::array::from_fn(|k| self.ch[k].diff_u(&take)),
        })
    }

    /// The v-partial-derivative grid, per [`PatchGrid::deriv_u`].
    pub(super) fn deriv_v(&self) -> Option<Self> {
        let (dv, take) = Self::step(&self.dv)?;
        Some(Self {
            du: self.du.clone(),
            dv,
            ch: core::array::from_fn(|k| self.ch[k].diff_v(&take)),
        })
    }

    /// Collapses one channel: v first (per u-row), then u. Each direction
    /// is located once, and only the rows that the u collapse reads are
    /// collapsed, so a point costs its span's rows however long the net is.
    pub(super) fn channel(&self, k: usize, u: Collapse<'_>, v: Collapse<'_>) -> Interval {
        let (Some(u), Some(v)) = (self.du.locate(u), self.dv.locate(v)) else {
            return Interval::refused();
        };
        // A row that only an empty span holds is never read, and stands
        // refused.
        let window = u.window();
        let mut rows = vec![Interval::refused(); window.len()];
        for i in u.places() {
            rows[i - window.start] = v.read(&self.ch[k].row(i)[v.window()]);
        }
        u.read(&rows)
    }

    /// **The u-first collapse**: this grid at one u collapse, to be read at
    /// many v ([`GridSlice::at`]).
    ///
    /// Mathematically identical to [`PatchGrid::channel`]'s v-then-u
    /// order (a tensor collapse commutes). The association differs, so
    /// the outward rounding does, and each order encloses, every step of
    /// either being interval arithmetic on the one polynomial. Its point is
    /// that every read in one column of a rule shares the SAME u collapse,
    /// so hoisting it out of the inner loop turns a per-read de Boor of the
    /// span's rows into a per-column one.
    pub(super) fn slice_u(&self, u: Collapse<'_>) -> GridSlice<'_> {
        let nv = self.dv.count();
        GridSlice {
            grid: self,
            u: self.du.locate(u),
            columns: core::array::from_fn(|_| vec![OnceCell::new(); nv]),
        }
    }

    /// **The grid along `u` at one `v` collapse, as Bernstein rows**: each
    /// channel's on the `u` spans between the breakpoints `lo` and `hi`. `None` on a grid that has been differentiated in `u`, whose
    /// spans no clamped vector may hold, and where the collapse is refused.
    pub(super) fn rows_along_u(
        &self,
        v: Collapse<'_>,
        (lo, hi): (f64, f64),
    ) -> Option<[Vec<Vec<Interval>>; 3]> {
        let Dir::Kv(kv) = &self.du else {
            return None;
        };
        let v = self.dv.locate(v)?;
        let (first, last) = kv.span_range(ParamRange::new(lo, hi)?);
        let read = *first.window().start()..=*last.window().end();
        let rows = |k: usize| {
            let mut line = vec![Interval::refused(); kv.control_count()];
            for i in read.clone() {
                line[i] = v.read(&self.ch[k].row(i)[v.window()]);
            }
            Some(
                kv.with_coeffs(&line)?
                    .bernstein_spans_between((lo, hi), &[])
                    .spans()
                    .to_vec(),
            )
        };
        Some([rows(0)?, rows(1)?, rows(2)?])
    }

    /// The vector value/hull of the whole triple.
    pub(super) fn vec(&self, u: Collapse<'_>, v: Collapse<'_>) -> RVec3 {
        [
            self.channel(0, u, v),
            self.channel(1, u, v),
            self.channel(2, u, v),
        ]
    }
}

#[cfg(test)]
std::thread_local! {
    /// The lines this thread has collapsed ([`lines_collapsed_by`]).
    static LINES_COLLAPSED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// The lines `run` collapses ([`Located::read`]): what reading
/// a grid costs, whatever the machine.
#[cfg(test)]
pub(super) fn lines_collapsed_by(run: impl FnOnce()) -> usize {
    let before = LINES_COLLAPSED.with(core::cell::Cell::get);
    run();
    LINES_COLLAPSED.with(core::cell::Cell::get) - before
}

/// The windows over a bracket box `bu × bv`, or `None` when either side
/// does not certify: a refused bracket names no region, so a hull over
/// it is refused rather than read off a window it does not bound.
pub(super) fn certified_box(
    bu: Interval,
    bv: Interval,
) -> Option<(Collapse<'static>, Collapse<'static>)> {
    Some((
        Collapse::Over(ParamRange::certified(bu)?),
        Collapse::Over(ParamRange::certified(bv)?),
    ))
}

/// The hull a refused window answers, per component.
pub(super) fn refused_vec() -> RVec3 {
    [
        Interval::refused(),
        Interval::refused(),
        Interval::refused(),
    ]
}

/// **A grid at one u collapse** ([`PatchGrid::slice_u`]): each column's
/// value, taken the first time a v collapse reads it. So a slice costs the
/// columns under what it is read at, however long the net is in v.
pub(super) struct GridSlice<'g> {
    grid: &'g PatchGrid,
    u: Option<Located<'g>>,
    columns: [Vec<OnceCell<Interval>>; 3],
}

impl GridSlice<'_> {
    /// The slice at one v collapse.
    pub(super) fn at(&self, v: Collapse<'_>) -> RVec3 {
        let (Some(u), Some(v)) = (&self.u, self.grid.dv.locate(v)) else {
            return refused_vec();
        };
        let (rows, window) = (u.window(), v.window());
        let mut column = vec![Interval::refused(); rows.len()];
        core::array::from_fn(|k| {
            let mut line = vec![Interval::refused(); window.len()];
            for j in v.places() {
                line[j - window.start] = *self.columns[k][j].get_or_init(|| {
                    for i in u.places() {
                        column[i - rows.start] = self.grid.ch[k].get(i, j);
                    }
                    u.read(&column)
                });
            }
            v.read(&line)
        })
    }
}

/// [`PatchGrid::slice_u`] of an optional (derivative) grid, `None` where
/// the derivative ladder has run out. A loop reading many cells of one
/// column collapses u once here and each cell in v alone
/// ([`grid_slice_at`]), so its cost is linear in the cells rather than
/// in cells times rows.
pub(super) fn grid_slice<'g>(g: Option<&'g PatchGrid>, u: Collapse<'_>) -> Option<GridSlice<'g>> {
    g.map(|g| g.slice_u(u))
}

/// A [`grid_slice`] at one v collapse: [`grid_vec`]'s reading, the
/// identically-zero derivative where the ladder has run out.
pub(super) fn grid_slice_at(sl: Option<&GridSlice<'_>>, v: Collapse<'_>) -> RVec3 {
    sl.map_or_else(|| [Interval::zero(); 3], |sl| sl.at(v))
}

/// **`grids` along one column**, as a reader of the column's `v`
/// collapses: each grid collapsed in `u` here, once ([`grid_slice`]). For
/// a `u` that is a point: over a box this order reads wider than
/// [`PatchGrid::channel`]'s, a width for each column of the net.
pub(super) fn grid_column<'g, const N: usize>(
    grids: [Option<&'g PatchGrid>; N],
    u: Collapse<'_>,
) -> impl Fn(Collapse<'_>) -> [RVec3; N] + 'g {
    let slices = grids.map(|g| grid_slice(g, u));
    move |v| core::array::from_fn(|k| grid_slice_at(slices[k].as_ref(), v))
}

/// The zero-or-collapse read of an optional (derivative) grid.
pub(super) fn grid_vec(g: Option<&PatchGrid>, u: Collapse<'_>, v: Collapse<'_>) -> RVec3 {
    match g {
        Some(g) => g.vec(u, v),
        None => [Interval::zero(), Interval::zero(), Interval::zero()],
    }
}

/// `∏ (t − k)` over the nodes `k ≠ j` of `0..=m`, its coefficients in
/// powers of `t`, and `∏ (j − k)`: the numerator and the denominator of the
/// Lagrange polynomial that is one at node `j`. `None` past `i128`.
pub(super) fn lagrange_numerator(m: usize, j: usize) -> Option<(Vec<i128>, i128)> {
    let (mut num, mut den) = (vec![1_i128], 1_i128);
    for k in (0..=m).filter(|k| *k != j) {
        den = den.checked_mul(j as i128 - k as i128)?;
        let mut next = vec![0_i128; num.len() + 1];
        for (i, c) in num.iter().enumerate() {
            next[i + 1] = next[i + 1].checked_add(*c)?;
            next[i] = next[i].checked_sub(c.checked_mul(k as i128)?)?;
        }
        num = next;
    }
    Some((num, den))
}

/// Closed Newton–Cotes weights on `[0, 1]` with `m + 1` equally
/// spaced nodes `j/m`, as EXACT `i128` fractions reduced and then
/// bracketed outward — no Gaussian trust anywhere: the rule's
/// algebraic exactness for polynomials of degree ≤ m (m odd; m + 1
/// for even m) is a theorem, the nodes are rational, and the
/// enclosure carries only interval arithmetic divisions' rounding. `None` when
/// `m` is outside the supported window (the fraction arithmetic's
/// `i128` headroom, m ≤ 12 — callers fall back to the composite
/// rule).
pub(super) fn newton_cotes_weights(m: usize) -> Option<Vec<Interval>> {
    if m == 0 || m > 12 {
        return None;
    }
    fn gcd(a: i128, b: i128) -> i128 {
        let (mut a, mut b) = (a.abs(), b.abs());
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a.max(1)
    }
    let mut out = Vec::with_capacity(m + 1);
    for j in 0..=m {
        let (in_t, den) = lagrange_numerator(m, j)?;
        // At `t = m·x`.
        let num = in_t
            .iter()
            .enumerate()
            .map(|(i, c)| c.checked_mul((m as i128).checked_pow(i as u32)?))
            .collect::<Option<Vec<i128>>>()?;
        // ∫₀¹ Σ cᵢ xⁱ dx = Σ cᵢ/(i+1), accumulated as one fraction.
        let (mut acc_n, mut acc_d): (i128, i128) = (0, 1);
        for (i, c) in num.iter().enumerate() {
            let d = (i as i128) + 1;
            acc_n = acc_n.checked_mul(d)?.checked_add(c.checked_mul(acc_d)?)?;
            acc_d = acc_d.checked_mul(d)?;
            let g = gcd(acc_n, acc_d);
            acc_n /= g;
            acc_d /= g;
        }
        // w_j = acc / den, sign-normalised, bracketed via outward ring
        // division of exactly-representable integers.
        let mut w_n = acc_n;
        let mut w_d = acc_d.checked_mul(den)?;
        if w_d < 0 {
            w_n = -w_n;
            w_d = -w_d;
        }
        let g = gcd(w_n, w_d);
        w_n /= g;
        w_d /= g;
        let exact53 = |x: i128| x.abs() < (1i128 << 53);
        if !exact53(w_n) || !exact53(w_d) {
            return None;
        }
        #[allow(clippy::cast_precision_loss)]
        out.push(pt(w_n as f64) / pt(w_d as f64));
    }
    Some(out)
}

/// The knots strictly inside `(lo, hi)`, in order. A range filter, not
/// `interior_knots`: `(lo, hi)` is a trim rectangle's side or a chord's
/// span, which is the vector's domain only sometimes.
pub(super) fn knots_inside(knots: &[f64], lo: f64, hi: f64) -> impl Iterator<Item = f64> + '_ {
    knots.iter().copied().filter(move |k| *k > lo && *k < hi)
}

/// The knot-span intervals of a vector clipped to `[lo, hi]`, each
/// with its [`cell_locator`].
pub(super) fn clipped_spans(kv: &KnotVector, lo: f64, hi: f64) -> Vec<(f64, f64, f64)> {
    range_spans(kv.knots(), lo, hi)
        .into_iter()
        .map(|(a, b)| (a, b, cell_locator(a, b)))
        .collect()
}

/// **The knot spans a range meets**, clipped to it: the nonempty
/// intervals between `lo`, each distinct knot of the sorted slice
/// `knots` strictly inside `(lo, hi)`, and `hi`, in order. `hi` is the
/// last end as ITSELF, so the spans tile `[lo, hi]` exactly. The one
/// home of the span walk the cut lists, the exact rules and the
/// quotient statement's cells all read.
pub(super) fn range_spans(knots: &[f64], lo: f64, hi: f64) -> Vec<(f64, f64)> {
    let mut ends: Vec<f64> = vec![lo];
    for k in knots_inside(knots, lo, hi) {
        if ends.last().is_none_or(|e| *e != k) {
            ends.push(k);
        }
    }
    ends.push(hi);
    ends.windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| (w[0], w[1]))
        .collect()
}

/// `∂_u(S_u×S_v) = S_uu×S_v + S_u×S_uv` and `∂_v(S_u×S_v) =
/// S_uv×S_v + S_u×S_vv`, from the partials' readings.
pub(super) fn normal_partials(
    h_su: &RVec3,
    h_sv: &RVec3,
    h_suu: &RVec3,
    h_suv: &RVec3,
    h_svv: &RVec3,
) -> (RVec3, RVec3) {
    (
        normal_partial([h_su, h_sv], [h_suu, h_suv]),
        normal_partial([h_su, h_sv], [h_suv, h_svv]),
    )
}

/// `|v|` (2-norm) of a bracketed 3-vector.
pub(super) fn norm(v: RVec3) -> Interval {
    (v[0].sqr() + v[1].sqr() + v[2].sqr()).sqrt()
}

/// `∂_d(S_u×S_v) = S_ud×S_v + S_u×S_vd`, from `[S_u, S_v]` and their
/// partials in `d`.
pub(super) fn normal_partial([su, sv]: [&RVec3; 2], [sud, svd]: [&RVec3; 2]) -> RVec3 {
    rv_add(cross(sud, sv), cross(su, svd))
}

/// An upper bound on `|v|` (2-norm) of a bracketed 3-vector.
pub(super) fn norm_hi(v: RVec3) -> f64 {
    certified_hi(norm(v))
}

/// Componentwise sum of two bracketed 3-vectors.
pub(super) fn rv_add(a: RVec3, b: RVec3) -> RVec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use geom_core::test_support::RawEnds as _;

    /// **Equal brackets are no one weight.** Rows of one number along `v`
    /// are constant there. Rows of one bracket are not shown to be, since a
    /// member may take two weights in it, and a net of them is rational.
    #[test]
    fn a_row_of_equal_brackets_is_not_constant_along_it() {
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let control =
            [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]].map(|[x, y]| [x, y, 0.0].map(pt));
        let read = |a: Interval, b: Interval| {
            let net = PatchNet::enclosed(&kv, &kv, &control, &[a, a, b, b]).unwrap();
            net.weights_positive().unwrap();
            let along = (
                net.weights_constant_along_v(),
                net.weights_constant_along_u(),
            );
            (net.is_rational(), along)
        };
        let wide = Interval::from_bounds(0.9, 1.1);
        assert_eq!(read(pt(1.0), pt(1.0)), (false, (true, true)));
        assert_eq!(read(pt(1.0), pt(0.7)), (true, (true, false)));
        assert_eq!(read(pt(1.0), wide), (true, (false, false)));
        assert_eq!(read(wide, wide), (true, (false, false)));
        let reaches_zero = Interval::from_bounds(0.0, 1.0);
        let net = PatchNet::enclosed(&kv, &kv, &control, &[reaches_zero; 4]).unwrap();
        assert!(net.weights_positive().is_err());
    }

    /// **What a carrier says of its weights is read along the direction that
    /// it says it of**, and along the other of the net with `u` and `v`
    /// exchanged. *Breaks if* an exchanged net keeps its two answers where
    /// they stood.
    #[test]
    fn an_exchanged_net_exchanges_what_it_says_of_its_weights() {
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let control =
            [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]].map(|[x, y]| [x, y, 0.0].map(pt));
        let [a, b] = [(0.7, 0.8), (0.9, 1.1)].map(|(lo, hi)| Interval::from_bounds(lo, hi));
        let net = PatchNet::enclosed(&kv, &kv, &control, &[a, a, b, b])
            .unwrap()
            .with_constant_weights(ConstantAlong { u: false, v: true });
        let says = |net: &PatchNet<'_>| {
            (
                net.weights_constant_along_u(),
                net.weights_constant_along_v(),
            )
        };
        let turned = net.transposed();
        assert_eq!(says(&net), (false, true));
        assert_eq!(says(&turned), (true, false));
        assert_eq!(says(&turned.transposed()), (false, true));
    }

    /// `dir`'s knots and degree.
    fn structure(dir: &Dir) -> (&[f64], usize) {
        match dir {
            Dir::Kv(kv) => (kv.knots(), kv.degree()),
            Dir::Loose(Loose::Raw(k) | Loose::Const(k)) => (k.knots(), k.degree()),
        }
    }

    /// The nonempty spans that `op` reads, from its definition: the one
    /// that holds a point (at a knot the one that starts there, past an end
    /// the last one there), and every one that a range meets in more than
    /// its end. Independent of [`Located`], which the rows below hold to it.
    fn spans_by_hand(dir: &Dir, op: Collapse<'_>) -> Vec<usize> {
        let (knots, degree) = structure(dir);
        let nonempty: Vec<usize> = (degree..knots.len() - degree - 1)
            .filter(|&s| knots[s] < knots[s + 1])
            .collect();
        let holding = |t: f64| {
            let below = nonempty.iter().rev().find(|&&s| knots[s] <= t);
            *below.unwrap_or(&nonempty[0])
        };
        match op {
            Collapse::At(t) if t.is_finite() => vec![holding(t)],
            Collapse::AtSpan { mid, .. } if !mid.is_nan() => vec![holding(mid)],
            Collapse::At(_) | Collapse::AtSpan { .. } => Vec::new(),
            Collapse::Over(range) => {
                let first = holding(range.start());
                let met = |s: usize| s == first || (s > first && knots[s] < range.end());
                nonempty.into_iter().filter(|&s| met(s)).collect()
            }
        }
    }

    /// The coefficients those spans hold.
    fn rows_by_hand(dir: &Dir, op: Collapse<'_>) -> Vec<usize> {
        let degree = structure(dir).1;
        let spans = spans_by_hand(dir, op);
        (0..dir.count())
            .filter(|&i| spans.iter().any(|&s| s - degree <= i && i <= s))
            .collect()
    }

    /// The collapse of a whole line, from [`rows_by_hand`].
    fn by_hand(dir: &Dir, line: &[Interval], op: Collapse<'_>) -> Interval {
        let rows: Vec<Interval> = rows_by_hand(dir, op).iter().map(|&i| line[i]).collect();
        let point = match op {
            Collapse::At(t) => pt(t),
            Collapse::AtSpan { t, .. } => *t,
            Collapse::Over(_) => {
                return rows
                    .into_iter()
                    .reduce(Interval::hull)
                    .unwrap_or_else(Interval::refused);
            }
        };
        let (knots, degree) = structure(dir);
        match spans_by_hand(dir, op)[..] {
            [s] => de_boor_on(knots, degree, s - degree, &rows, point),
            _ => Interval::refused(),
        }
    }

    /// **A node straddling its span's end, whose true value lies past
    /// it, is enclosed by the extension.** On `t − 1` over `[0, 1]` (the
    /// degree-1 piece with coefficients `−1, 0`), the node
    /// `[1⁻, 1⁺]` may be `1 + 2⁻⁵²`, where the piece reads `2⁻⁵²`. A node
    /// not whole in the span's closure takes the affine extension, which
    /// encloses it; the blossom would meet it with the sources' hull
    /// `[−1, 0]` and lose it. Red when the closure test is loosened to
    /// an overlap.
    #[test]
    fn a_node_straddling_its_span_end_is_enclosed_by_the_extension() {
        let past = 1.0f64.next_up();
        let t = Interval::from_bounds(1.0f64.next_down(), past);
        let got = de_boor_on(&[0.0, 0.0, 1.0, 1.0], 1, 0, &[pt(-1.0), pt(0.0)], t);
        assert!(
            got.contains(past - 1.0),
            "{got:?} misses the extension's value {:e} at {past}",
            past - 1.0
        );
        let inside = de_boor_on(&[0.0, 0.0, 1.0, 1.0], 1, 0, &[pt(-1.0), pt(0.0)], pt(0.5));
        assert!(inside.contains(-0.5), "{inside:?}");
    }

    /// **A channel and a slice read what they would read of every row**, to
    /// the bit: on a grid and its partials, over a vector with a repeated
    /// interior knot, whose second partial is discontinuous and whose
    /// third is constant a span, at points, at knots, at the domain's
    /// ends, past them, at a node that straddles a knot, and over ranges.
    /// And each costs the rows it reads and no more: four of the net's
    /// eight at a point of the cubic, and of the partials those of the
    /// range's nonempty spans. Red when [`Located::places`] leaves out a row
    /// or names one more.
    #[test]
    fn a_channel_reads_as_if_every_row_were_collapsed() {
        let kv = |interior: &[f64]| {
            let mut knots = vec![0.0; 4];
            knots.extend(interior);
            knots.extend([1.0; 4]);
            KnotVector::clamped(knots, 3).unwrap()
        };
        let (ku, kw) = (kv(&[0.2, 0.5, 0.5, 0.7]), kv(&[0.3, 0.6]));
        let net = TensorChannels::from_fn(&ku, &kw, |i, j| {
            let (x, y) = (i as f64, j as f64);
            [
                pt(x),
                pt((1.3 * x + 0.7 * y).sin()),
                pt((x * y * 0.9).cos()),
            ]
        });
        let base = PatchGrid::base(&net);
        let mut grids = vec![base];
        for order in 0..3 {
            let next = grids[order].deriv_u().unwrap();
            grids.push(next);
        }
        grids.push(grids[0].deriv_v().unwrap());
        assert!(matches!(grids[2].du, Dir::Loose(Loose::Raw(_))));
        assert!(matches!(grids[3].du, Dir::Loose(Loose::Const(_))));
        let straddling = Interval::from_bounds(0.5f64.next_down(), 0.5f64.next_up());
        let inside = pt(0.31);
        let over = |a, b| Collapse::Over(ParamRange::new(a, b).unwrap());
        let ops = [
            Collapse::At(0.1),
            Collapse::At(0.5),
            Collapse::At(0.0),
            Collapse::At(1.0),
            Collapse::At(-0.1),
            Collapse::At(1.1),
            Collapse::At(f64::NAN),
            Collapse::At(f64::INFINITY),
            Collapse::AtSpan {
                mid: 0.6,
                t: &straddling,
            },
            Collapse::AtSpan {
                mid: 0.31,
                t: &inside,
            },
            Collapse::AtSpan {
                mid: f64::NAN,
                t: &inside,
            },
            over(0.0, 1.0),
            over(0.2, 0.5),
            over(0.45, 0.55),
            over(0.5, 0.5),
            over(0.9, 1.0),
        ];
        let v = Collapse::At(0.4);
        let mut certified = 0;
        for (g, grid) in grids.iter().enumerate() {
            for (o, op) in ops.iter().enumerate() {
                let every: Vec<Interval> = (0..grid.du.count())
                    .map(|i| by_hand(&grid.dv, grid.ch[1].row(i), v))
                    .collect();
                let want = by_hand(&grid.du, &every, *op);
                let mut got = Interval::refused();
                let cost = lines_collapsed_by(|| got = grid.channel(1, *op, v));
                let rows = rows_by_hand(&grid.du, *op).len();
                let expected = if rows == 0 { 0 } else { rows + 1 };
                assert_eq!(cost, expected, "grid {g}, collapse {o}: lines");
                assert_eq!(
                    got.is_certified(),
                    want.is_certified(),
                    "grid {g}, collapse {o}"
                );
                if want.is_certified() {
                    certified += 1;
                    assert_eq!(
                        (got.lo().to_bits(), got.hi().to_bits()),
                        (want.lo().to_bits(), want.hi().to_bits()),
                        "grid {g}, collapse {o}: {got:?} against {want:?}"
                    );
                }
                let sliced = grid.slice_u(*op);
                let columns: Vec<Interval> = (0..grid.dv.count())
                    .map(|j| by_hand(&grid.du, &grid.ch[1].column(j), *op))
                    .collect();
                for (w, at) in [v, over(0.1, 0.5), over(0.0, 1.0)].into_iter().enumerate() {
                    let bits = |x: Interval| x.ends().map(|e| (e.lo().to_bits(), e.hi().to_bits()));
                    let (got, want) = (sliced.at(at)[1], by_hand(&grid.dv, &columns, at));
                    assert_eq!(bits(got), bits(want), "grid {g}, slice {o}, read {w}");
                }
            }
        }
        assert_eq!(certified, 5 * 13, "every number and range reads");
        let point = rows_by_hand(&grids[0].du, Collapse::At(0.1));
        assert_eq!(point, [0, 1, 2, 3], "a point of a cubic");
        // The span between the two knots at 0.5 is empty: the row that it
        // alone holds is no row of the range.
        let gap = rows_by_hand(&grids[3].du, over(0.45, 0.55));
        assert_eq!(gap, [1, 3], "a step function either side of a double knot");
    }

    /// **A refused bracket mints no window, so no hull is read over
    /// one.** The designers' worked example: knots `[0,0,0,1,2,3,3,3]`,
    /// degree 2, coefficients `c_i = i`. A refused bracket's ends were
    /// NaN, and the locator landed NaN on the first span, so the hull
    /// came back as that span's, `[0, 2]`, certified, over a region
    /// nobody asked about. Now the producer has no window to build, and
    /// the reading it would have fed answers refused.
    #[test]
    fn a_refused_bracket_mints_no_window_and_its_reading_refuses() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0], 2).unwrap();
        let coeffs: Vec<Interval> = (0..5).map(|i| pt(f64::from(i))).collect();
        let first = ParamRange::certified(Interval::from_bounds(0.25, 0.5)).unwrap();
        let pair = kv.with_coeffs(&coeffs).unwrap();
        let h = range_hull(pair, first);
        assert_eq!(
            (h.lo(), h.hi()),
            (0.0, 2.0),
            "CONTROL: the first span's hull"
        );
        let whole = ParamRange::certified(Interval::from_bounds(0.0, 3.0)).unwrap();
        let h = range_hull(pair, whole);
        assert_eq!(
            (h.lo(), h.hi()),
            (0.0, 4.0),
            "CONTROL: the whole domain's hull"
        );
        let good = Interval::from_bounds(0.0, 3.0);
        for (name, bad) in [
            ("refused", Interval::refused()),
            ("Trv", Interval::from_bounds(-1.0, 4.0).sqrt()),
        ] {
            assert!(
                ParamRange::certified(bad).is_none(),
                "{name}: minted a window"
            );
            assert!(certified_box(bad, good).is_none(), "{name} u: minted a box");
            assert!(certified_box(good, bad).is_none(), "{name} v: minted a box");
        }
    }

    /// **A NaN point locates no span on any `Dir`**: the `Const` point
    /// arm used to answer `coeffs[0]` for a NaN `t` and now refuses a
    /// non-finite one, as the `Kv` and `Raw` arms do; the span-located
    /// arms refuse a NaN `mid`.
    #[test]
    fn a_nan_point_collapses_to_a_refusal_on_every_dir() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0], 2).unwrap();
        let coeffs: Vec<Interval> = (0..5).map(|i| pt(f64::from(i))).collect();
        let raw = LooseKnots::new(kv.knots().to_vec(), 2).unwrap();
        let constant = LooseKnots::new(vec![0.0, 1.0, 2.0, 3.0], 0).unwrap();
        let dirs = [
            ("Kv", Dir::Kv(kv)),
            ("Raw", Dir::Loose(Loose::Raw(raw))),
            ("Const", Dir::Loose(Loose::Const(constant))),
        ];
        let t = pt(0.5);
        for (name, dir) in &dirs {
            let line: Vec<Interval> = (0..dir.count())
                .map(|i| coeffs.get(i).copied().unwrap_or_else(Interval::refused))
                .collect();
            let at = |op| read_line(dir.locate(op), &line);
            assert!(
                at(Collapse::At(0.5)).is_certified(),
                "CONTROL {name}: a point certifies"
            );
            for bad in [f64::NAN, f64::INFINITY] {
                assert!(
                    !at(Collapse::At(bad)).is_certified(),
                    "{name}: At({bad}) certified"
                );
            }
            assert!(
                !at(Collapse::AtSpan {
                    mid: f64::NAN,
                    t: &t
                })
                .is_certified(),
                "{name}: AtSpan at a NaN mid certified"
            );
        }
    }

    /// **A cell reads its degree's rows and no more, and reads them as the
    /// whole net would**: at a point and at a span's own point `degree + 1`
    /// of them, over a range those of the spans it meets, on a net of 40
    /// spans and on both its derivatives. *Breaks if* a collapse at a cell
    /// walks the net's rows (a face's cost then grows as its cells times its
    /// spans), or a row it reads is left out (the reading refuses).
    #[test]
    fn a_cell_reads_the_rows_of_its_own_spans() {
        let knots = (0..=40_i32).flat_map(|k| {
            let run = if k == 0 || k == 40 { 4 } else { 1 + k % 3 };
            core::iter::repeat_n(f64::from(k), run as usize)
        });
        let kv = KnotVector::clamped(knots.collect(), 3).unwrap();
        let across = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = TensorChannels::from_fn(&kv, &across, |i, j| {
            [1.0, 7.0, 11.0].map(|w| pt((w * (i * 3 + j) as f64).sin()))
        });
        let base = PatchGrid::base(&net);
        let once = base.deriv_u().unwrap();
        let grids = [once.deriv_u().unwrap(), once, base];
        let over =
            |a, b| Collapse::Over(ParamRange::certified(Interval::from_bounds(a, b)).unwrap());
        for g in &grids {
            let degree = match &g.du {
                Dir::Kv(kv) => kv.degree(),
                Dir::Loose(Loose::Raw(k) | Loose::Const(k)) => k.degree(),
            };
            for k in 0..40 {
                let k = f64::from(k);
                let t = Interval::from_bounds(k, k + 0.25);
                let at_span = Collapse::AtSpan {
                    mid: k + 0.5,
                    t: &t,
                };
                for (u, spans) in [
                    (Collapse::At(k), 1),
                    (at_span, 1),
                    (over(k + 0.25, k + 0.75), 1),
                    (over(k + 0.25, (k + 1.5).min(40.0)), 2),
                ] {
                    let read = g.du.locate(u).unwrap().places().count();
                    assert!(
                        read <= degree + 1 + (spans - 1) * 3,
                        "degree {degree}, {k}: {read} read"
                    );
                    let v = Collapse::At(0.3);
                    let whole: Vec<Interval> = (0..g.du.count())
                        .map(|i| by_hand(&g.dv, g.ch[1].row(i), v))
                        .collect();
                    let whole = by_hand(&g.du, &whole, u);
                    let got = g.channel(1, u, v);
                    assert!(got.is_certified(), "degree {degree}, {k}: refused");
                    assert_eq!((got.lo(), got.hi()), (whole.lo(), whole.hi()));
                }
            }
        }
    }
}
