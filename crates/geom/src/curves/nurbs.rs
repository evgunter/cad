//! NURBS curves — [`NurbsCurve2`] (the future pcurve substrate; not
//! wired into any enum) and [`NurbsCurve3`] (the [`crate::curves::Curve3::Nurbs`]
//! payload), M5 PR 3.
//!
//! # Data model (binding conventions)
//!
//! Control points, weights and knots are **held in the scalar** `T`
//! (C6): the knots as [`geom_core::spline::Knots`], a breakpoint per
//! run, and the weights as `Vec<T>`. The **structure** (degree, counts,
//! multiplicities, which span a parameter lies in, and every decision
//! the knot algebra takes) is decided in `f64` on the values' value
//! channel: the [`geom_core::spline::KnotVector`] the held knots carry,
//! and the weights' channel read off them at construction. Construction
//! is validated and typed-error: **clamped-v1** knot vectors (the
//! [`KnotVector`] carries the exact invariants), weights that are each
//! one point,
//! **strictly positive weights** (the convex-hull property every C9
//! hull bound stands on), and count coherence. Unlike the analytic
//! variants' public conventional fields, these invariants are
//! *load-bearing for indexing safety*, so fields are private and
//! construction goes through [`NurbsCurve3::new`] /
//! [`NurbsCurve2::new`].
//!
//! ## Control points are EUCLIDEAN, and what follows from it
//!
//! The net stores Euclidean control points with the weights in a
//! channel beside them — never the weighted (homogeneous) `wⱼPⱼ` form.
//! That is a storage decision, and it is the premise of the whole
//! affine-map story on this page and on the surface's:
//!
//! Evaluation normalizes, `sum(Nⱼ wⱼ Pⱼ) / sum(Nⱼ wⱼ)`, so the
//! coefficients sum to one and every evaluated point is an **affine
//! combination** of the control points. An affine map commutes with an
//! affine combination. So for affine `f`, mapping the net **pointwise
//! and leaving knots and weights alone** yields exactly the image of
//! this curve — `f(C(t))` at every `t` — and not an approximation of
//! it. `NurbsCurve3::map_points` and `NurbsSurface::map_points` are
//! that map; `topo::transform_rigid` is its consumer, a rigid map
//! being affine.
//!
//! It reaches the derivatives too, which is why nothing there needs a
//! separate argument: the rational correction is
//! `C′ = (A⁽¹⁾ − C·w⁽¹⁾)/w⁽⁰⁾` with `C` a position, so under
//! `P ↦ RP + t` the translation cancels and `C̃′ = R·C′` exactly.
//!
//! **Were the storage weighted instead, that all fails**: an affine
//! map's translation limb would have to be scaled by `wⱼ` per point,
//! and applying it unscaled bends the geometry rather than moving it.
//! Anyone changing the storage owes this section and both
//! `map_points` doors a revisit.
//!
//! # Evaluation contract
//!
//! - **Core, generic** (`*_in_span`): rational evaluation restricted to
//!   one span — ring ops + `from_f64` only, total for every scalar. For
//!   `t` outside the span's knot interval the result is the span's
//!   **polynomial extension** (documented garbage-out — detecting it
//!   would need the comparison [`Real`] deliberately lacks). These
//!   doors live on [`CurveWindow2`]/[`CurveWindow3`], which **borrow
//!   the curve**: the basis comes from the window's own span of the
//!   held knots ([`KnotSpan`]) and the control points and weights from
//!   the curve that span was drawn from, one borrow, so the window base is an addition that cannot
//!   underflow, the reads are in range by construction, and there is no
//!   pairing to check and no refusal to answer. The two mints are
//!   [`NurbsCurve3::span`] and [`NurbsCurve3::span_at`], both `&self`.
//! - **Full evaluators** (`eval`/`deriv`/`deriv2`, and the jets `ders1`
//!   and `ders`): span selection via the sealed [`SpanLocate`] seam
//!   (per-instantiation semantics documented in
//!   `geom_core::spline::locate`), then the core per overlapped span,
//!   hulled channel-independently for interval-natured scalars.
//! - **The hodograph derivative** (`derivative_at`): the same first
//!   derivative as `ders1`'s, summed as the derivative curve's own
//!   series — the homogeneous net's differences against the degree
//!   `p − 1` basis of the same knots — so the data's differences enter
//!   once and an enclosure of a point parameter stays near the
//!   derivative's own width. It takes its parameter at `f64`, a point
//!   its caller states (a path-sweep station), and reads the one span
//!   [`NurbsCurve3::span_at`] locates rather than the [`SpanLocate`]
//!   seam: a point parameter overlaps one span, so there is nothing to
//!   hull, and no lane value of `t` to locate by.
//!
//! # What does not typecheck
//!
//! Library doctests — they run under `cargo test -p geom --doc`, so
//! these claims redden if the borrow is undone.
//!
//! **A curve's span doors take no curve.** A span located in one
//! curve's knot vector cannot be evaluated against a different curve,
//! because no door takes both:
//!
//! ```compile_fail,E0599
//! use geom::NurbsCurve3;
//! use geom_core::spline::KnotVector;
//! use geom_core::Point3;
//! let long = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0, 4.0], 2).unwrap();
//! let short = NurbsCurve3::<f64>::new(
//!     KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
//!     vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0), Point3::new(2.0, 0.0, 0.0)],
//!     vec![1.0, 1.0, 1.0],
//! ).unwrap();
//! let foreign = long.span(5).unwrap();
//! let _ = short.eval_in_span(foreign, 3.5f64);
//! ```
//!
//! The twin differs in one identifier — the window is minted by the
//! curve it evaluates, so the door exists and the call resolves:
//!
//! ```
//! use geom::NurbsCurve3;
//! use geom_core::spline::KnotVector;
//! use geom_core::Point3;
//! let short = NurbsCurve3::<f64>::new(
//!     KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
//!     vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0), Point3::new(2.0, 0.0, 0.0)],
//!     vec![1.0, 1.0, 1.0],
//! ).unwrap();
//! let own = short.span_at(0.5).unwrap();
//! let p = own.eval_in_span(0.5f64);
//! assert!(p.x.is_finite());
//! ```
//!
//! **Nor can a window outlive its curve**, so it cannot be carried to
//! where another curve is in scope:
//!
//! ```compile_fail,E0597
//! use geom::NurbsCurve3;
//! use geom_core::spline::KnotVector;
//! use geom_core::Point3;
//! let win = {
//!     let c = NurbsCurve3::<f64>::new(
//!         KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
//!         vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0), Point3::new(2.0, 0.0, 0.0)],
//!         vec![1.0, 1.0, 1.0],
//!     ).unwrap();
//!     c.span_at(0.5).unwrap()
//! };
//! let _ = win.eval_in_span(0.5f64);
//! ```
//!
//! The twin differs in one identifier — the curve is bound outside the
//! block, so the borrow lives as long as the window:
//!
//! ```
//! use geom::NurbsCurve3;
//! use geom_core::spline::KnotVector;
//! use geom_core::Point3;
//! let c = NurbsCurve3::<f64>::new(
//!     KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
//!     vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0), Point3::new(2.0, 0.0, 0.0)],
//!     vec![1.0, 1.0, 1.0],
//! ).unwrap();
//! let win = { c.span_at(0.5).unwrap() };
//! let _ = win.eval_in_span(0.5f64);
//! ```
//!
//! **What these rows do and do not check.** Stable rustdoc checks only
//! that a `compile_fail` block fails to build; the `,E0599` / `,E0597`
//! annotation is **not** verified there (a nightly rustdoc feature), so
//! a row could be red for a typo. Each twin is what rules that out: it
//! differs in exactly one respect and it compiles. The codes were read
//! off `rustc` directly on each snippet at the pinned toolchain.
//!
//! # Fixed association (D9)
//!
//! Homogeneous combination is a **single ascending-index pass**: for
//! each basis index `j` (ascending), `cw = N_j · w_j`, then
//! each homogeneous accumulator adds its term in the written order
//! (`acc = acc + cw · coord`), followed by **one division per
//! coordinate** by the accumulated weight. Rational derivative
//! corrections are evaluated exactly as parenthesized at each method.
//! Knot-algebra point combinations are `lerp(x, y, λ) = x + (y − x)·λ`
//! with `λ` and the new weight formed at `T` from the held knots and
//! weights, once per combination
//! ([`geom_core::spline::CurvePlan::apply_rational`]).

use geom_core::lift::{HeldBrackets, HoldsBrackets};
use geom_core::spline::ProjectiveScalar;
use geom_core::spline::algebra::certainly_positive;
use geom_core::spline::{
    self, KnotAlgebraError, KnotSpan, KnotVector, Knots, Span, SpanChannels, SpanLocate,
    SplineError, Weights, derivative_net,
};
use geom_core::{Interval, Point2, Point3, Real, Vec2, Vec3};
use std::collections::BTreeMap;
use std::hash::{Hash as _, Hasher as _};
use std::sync::{Arc, OnceLock};

use crate::cover::{ParamWindow, Pieced};
use crate::memo::{Table, by_digest, kept, session_memo};
use crate::net;
use geom_core::work::{Content, Held};

pub(in crate::curves) mod cut;
mod speeds;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod speeds_rows;

pub use speeds::SpeedsBySpan;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use speeds::speed_cuts;
use speeds::{SpanSpeeds, SpeedCell, SpeedSpans};

/// **A spline's second-order bounds by span**
/// (`accel_upper_bound_over`'s table): each nonempty span's, ascending,
/// and the crease values.
struct AccelSpans<T> {
    spans: Vec<SpanAccel<T>>,
    creases: Vec<T>,
}

/// One nonempty span's second-order bounds.
struct SpanAccel<T> {
    /// The span's knot index.
    span: usize,
    /// Its parameters.
    ends: (T, T),
    /// Its bound on `‖C″‖`, the greatest of `pieces`.
    bound: T,
    /// Each piece's bound on `‖C″‖`, in piece order.
    pieces: Vec<T>,
    /// Its bound on the curvature, once read (`span_curvature`).
    curvature: OnceLock<Held<T>>,
}

/// **The entries of a table of knot spans that `run` is not proved clear
/// of**: `spans` ascending, each entry's parameters read by `ends`, and
/// `run` ascending. Found by bisection, since a walk asks it of every piece
/// it reads and a long net has hundreds of spans.
fn spans_met<S, T: SpanLocate>(spans: &[S], ends: impl Fn(&S) -> (T, T), (a, b): (T, T)) -> &[S] {
    let from = spans.partition_point(|s| proved_below(ends(s).1, a));
    let to = spans.partition_point(|s| !proved_below(b, ends(s).0));
    spans.get(from..to).unwrap_or_default()
}

/// Whether every value of `x` is proved at or below every value of `y`:
/// their brackets' order. An end that does not certify proves nothing.
fn proved_below<T: SpanLocate>(x: T, y: T) -> bool {
    match (x.structure_ends(), y.structure_ends()) {
        (Some(x), Some(y)) => x.hi() <= y.lo(),
        _ => false,
    }
}

/// The speed meter's piece schedule (D9: structure, never a decision):
/// both of `speed_lower_bound`'s piece readings and `speed_upper_bound`
/// read each nonempty span as this many equal pieces, at every degree,
/// halved from the quotient formed once over the span
/// ([`geom_core::spline::derivative::speed_pieces`]).
/// `tests/curves/swaying_corner_meter.rs` pins what it buys on a
/// swaying corner, where each doubling of the count roughly doubles
/// the reach (on other nets a finer schedule can read lower: each
/// piece takes its own direction, so refinement is not monotone), and
/// `tests/curves/piece_coverage_meter.rs` that every piece is read.
// work-bound: unspendable — every piece is read, and the bound turns on how many: more can read lower and lose an answer
const SPEED_PIECE_SPLITS: usize = 32;

/// The rounding an end is read to on its spline ([`NurbsCurve3::cut_to`]),
/// in units of `u` times the terms it is read from: a few for the end's
/// point and a few for the last step of its foot.
const END_ROUNDINGS: f64 = 64.0;

/// **What a curve remembers of itself**: its rate meters, its rounding
/// scale, and its two images at another scalar, each filled on its first
/// read outside a symbolic session ([`session_memo`]).
struct Memo<T: Real> {
    /// The curve's own digest (`content`), which the cells below are known
    /// by.
    // kept-result: free — a digest, which counts nothing
    content: OnceLock<u128>,
    /// `speed_lower_bound`.
    speed: OnceLock<Held<geom_core::InfSpeed<T>>>,
    /// `speed_upper_bound`.
    speed_sup: OnceLock<Held<geom_core::SupSpeed<T>>>,
    /// Each span's speed pieces, read ([`SpeedSpans`]).
    // kept-result: free — the table's rows, whose cells are charged as they are read
    speed_spans: OnceLock<SpeedSpans<T>>,
    /// `accel_upper_bound`.
    accel: OnceLock<Held<T>>,
    /// `accel_upper_bound_over`'s table.
    accel_spans: OnceLock<Held<Arc<AccelSpans<T>>>>,
    /// [`NurbsCurve3::held_scale`]; a 2-D curve's is never read.
    scale: OnceLock<Held<f64>>,
    /// [`NurbsCurve3::held_projection`]; a 2-D curve's is never read.
    projection: OnceLock<Held<Arc<NurbsCurve3<T::Value>>>>,
    /// [`HoldsBrackets::held_brackets`]; a 2-D curve's is never read.
    brackets: OnceLock<Held<HeldBrackets<NurbsCurve3<Interval>>>>,
    /// [`NurbsCurve3::proved_speeds`]; a 2-D curve's is never read.
    proved_speeds: OnceLock<Held<Option<Arc<[PieceSpeed]>>>>,
}

/// The speed bound of one piece of a knot span, proved
/// ([`NurbsCurve3::proved_speeds`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PieceSpeed {
    /// The piece's parameters.
    pub(crate) ends: (f64, f64),
    /// What `‖C′‖` nowhere on the piece exceeds: finite.
    pub(crate) sup: f64,
}

impl<T: Real> Default for Memo<T> {
    fn default() -> Self {
        Self {
            content: OnceLock::new(),
            speed: OnceLock::new(),
            speed_sup: OnceLock::new(),
            speed_spans: OnceLock::new(),
            accel: OnceLock::new(),
            accel_spans: OnceLock::new(),
            scale: OnceLock::new(),
            projection: OnceLock::new(),
            brackets: OnceLock::new(),
            proved_speeds: OnceLock::new(),
        }
    }
}

#[cfg(test)]
impl<T: Real> Memo<T> {
    /// Each cell by name, and whether it is filled: the table of speeds
    /// as one entry a span, so a table filled in part reads as neither.
    fn filled(&self) -> Vec<(&'static str, bool)> {
        let Self {
            content: _,
            speed,
            speed_sup,
            speed_spans,
            accel,
            accel_spans,
            scale,
            projection,
            brackets,
            proved_speeds,
        } = self;
        let mut filled = match speed_spans.get() {
            None => vec![("speed_spans", false)],
            Some(table) => (table.cells.iter())
                .map(|(_, cell)| ("speed_spans", cell.get().is_some()))
                .collect(),
        };
        filled.extend([
            ("speed", speed.get().is_some()),
            ("speed_sup", speed_sup.get().is_some()),
            ("accel", accel.get().is_some()),
            ("accel_spans", accel_spans.get().is_some()),
            ("scale", scale.get().is_some()),
            ("projection", projection.get().is_some()),
            ("brackets", brackets.get().is_some()),
            ("proved_speeds", proved_speeds.get().is_some()),
        ]);
        filled
    }
}

/// What a memoised edge has read, range by range
/// ([`NurbsCurve3::with_span_memo`]), keyed by `[lo, hi]`'s bits.
#[derive(Default)]
pub(crate) struct SpanMemo {
    enclosures: Table<[u64; 2], Option<Point3<Interval>>>,
    derivs: Table<[u64; 2], Option<Vec3<Interval>>>,
    /// The cover over a window, as its nearest from a point is read.
    covers: Table<[EndKey; 2], Arc<Pieced<Interval>>>,
}

/// A window's end as [`SpanMemo`]'s covers are keyed by it: its bounds'
/// bits, and whether it is certified.
type EndKey = (u64, u64, bool);

/// A curve and a plan chain to apply to its net
/// (`apply_plans`, at either half of [`spline::ProjectiveSplit`]).
struct PlanChain<'a, C, T> {
    curve: &'a C,
    plans: &'a [spline::CurvePlan],
    fresh: &'a dyn Fn(f64) -> T,
}

/// Whether two bases are one: one knot structure, and every knot value and
/// weight one value by `same`.
fn all_same<T: Real>(
    knots: &Knots<T>,
    other_knots: &Knots<T>,
    weights: &[T],
    other_weights: &[T],
    same: &impl Fn(T, T) -> bool,
) -> bool {
    let all = |a: &[T], b: &[T]| a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| same(x, y));
    knots.structure() == other_knots.structure()
        && all(knots.values(), other_knots.values())
        && all(weights, other_weights)
}

macro_rules! nurbs_curve {
    ($Curve:ident, $Window:ident, $Point:ident, $Vector:ident, $dim:literal, $($c:ident),+ $(; memo $spans:ident)?) => {
        #[doc = concat!("The control window one knot span selects on **one** [`", stringify!($Curve), "`]")]
        /// — a borrow of the curve, exactly as `geom_core`'s [`Span`] is
        /// a borrow of the knot vector it indexes, and the same shape
        /// [`crate::SurfaceWindow`] has one dimension up.
        ///
        /// It carries the curve and the [`Span`], whose `first_control`
        /// (`index − degree`) was subtracted once at construction — no
        /// use site can underflow it. Evaluation then reads
        /// `first_control + j` for `j ∈ [0, degree]`, which is inside
        /// this curve's control array because the span's own vector IS
        /// this curve's knot vector and `new` pins
        /// `control.len() == knots.control_count()`.
        ///
        /// **Branded to its curve by the borrow.** The only mints are
        #[doc = concat!("[`", stringify!($Curve), "::span`] and [`", stringify!($Curve), "::span_at`],")]
        /// both taking `&self`, and evaluation lives here rather than on
        /// the curve: a door taking `(&curve, span)` has a second
        /// structure for the span to disagree with, and a borrow cannot
        /// make two live references a type error. With no such parameter
        /// there is nothing to disagree — a window evaluates the curve
        /// it names, and the window a curve mints names that curve.
        ///
        /// `Copy`, one reference and one `Span` wide, allocation-free.
        #[derive(Clone, Copy)]
        pub struct $Window<'a, T: Real> {
            curve: &'a $Curve<T>,
            span: KnotSpan<'a, T>,
        }

        /// Equality is address equality on the curve, plus the span
        /// (itself address-equal on its vector): a window is a proof
        /// about *that* control net, and a curve is not [`Eq`] — its
        /// data is held in a scalar that has no equality.
        ///
        /// **This walk and the `Debug` beside it destructure `Self`
        /// exhaustively**, so a field added to the declaration is an
        /// E0027 unbound-pattern error rather than a value silently
        /// outside equality and outside the dump.
        impl<T: Real> PartialEq for $Window<'_, T> {
            fn eq(&self, other: &Self) -> bool {
                let Self { curve, span } = self;
                let Self { curve: other_curve, span: other_span } = other;
                core::ptr::eq(*curve, *other_curve) && span.span() == other_span.span()
            }
        }

        impl<T: Real> Eq for $Window<'_, T> {}

        /// The borrow is printed as an ADDRESS, never followed. A
        /// derived `Debug` would dump the whole control net and knot
        /// vector through the reference at every `{:?}`, which is the
        /// one cost a borrow-carrying token can impose by accident.
        impl<T: Real> core::fmt::Debug for $Window<'_, T> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                let Self { curve, span } = self;
                f.debug_struct(stringify!($Window))
                    .field("curve", &core::ptr::from_ref(*curve))
                    .field("span", &span.span())
                    .finish()
            }
        }

        impl<'a, T: Real> $Window<'a, T> {
            /// The curve this window names — what every door here reads
            /// its knots, control points and weights from.
            pub fn curve(self) -> &'a $Curve<T> {
                self.curve
            }

            /// The knot span this window selects.
            pub fn span(self) -> Span<'a> {
                self.span.span()
            }

            /// The span paired with the curve's held knot values: what
            /// the basis reads.
            pub fn knot_span(self) -> KnotSpan<'a, T> {
                self.span
            }

            /// The span index (`Span::index`).
            pub fn index(self) -> usize {
                self.span().index()
            }

            /// The degree (`Span::degree`).
            pub fn degree(self) -> usize {
                self.span().degree()
            }

            /// The first control point of the window (`Span::first_control`).
            pub fn first_control(self) -> usize {
                self.span().first_control()
            }

            /// The inclusive control-point window, `Span::window`.
            pub fn window(self) -> core::ops::RangeInclusive<usize> {
                self.span().window()
            }
        }

        /// A validated NURBS curve (module docs: data model, evaluation
        /// contract, fixed association orders). Immutable after
        /// construction; every knot-algebra operation returns a new
        /// curve (D9-clean value semantics).
        #[derive(Clone)]
        pub struct $Curve<T: Real> {
            knots: Knots<T>,
            control: Vec<$Point<T>>,
            /// The weights, held in `T`, and as numbers where every one is
            /// a point ([`Weights`]).
            weights: Weights<T>,
            /// What the curve remembers of itself. A function of the
            /// fields above, which nothing mutates after construction,
            /// so it cannot go stale; every door that changes them
            /// builds a new curve with an empty memo of its own. A clone
            /// is the same value and shares the memo, so whichever of
            /// them is read first fills it for all.
            memo: Arc<Memo<T>>,
            $(
                /// Each range's restricted enclosure and derivative, kept
                /// where [`NurbsCurve3::with_span_memo`] asked for them;
                /// `None` keeps nothing.
                $spans: Option<Arc<SpanMemo>>,
            )?
        }

        /// The curve's value, without the speed memo: whether it has
        /// been read yet is not part of what the curve is.
        impl<T: Real> core::fmt::Debug for $Curve<T> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                let Self { knots, control, weights, memo: _, $($spans: _,)? } = self;
                f.debug_struct(stringify!($Curve))
                    .field("knots", knots)
                    .field("control", control)
                    .field("weights", weights)
                    .finish()
            }
        }

        impl<T: Real> $Window<'_, T> {
            /// The point at `t`, evaluated **in the given span** — the
            /// generic core (module docs: the span contract; the fixed
            /// single-ascending-pass association).
            ///
            /// **Total, with no refusal.** The basis comes from this
            /// window's own span and the control points and weights
            /// from the curve that span was drawn from, one borrow, so
            /// `first_control + j` is inside the array by construction.
            ///
            /// `t` outside the span's interval still yields the span's
            /// polynomial extension (documented garbage-out).
            pub fn eval_in_span(self, t: T) -> $Point<T> {
                let basis = spline::basis::basis_funs_in(self.span, t);
                // The window's base is subtracted once inside `Span`,
                // so what remains here is an addition. Indexing (not
                // `zip`) deliberately: `basis` is `degree + 1` long and
                // the window is `degree + 1` wide — one `degree`, the
                // span's — and if that ever ceased to hold this must
                // PANIC rather than silently drop control points.
                let base = self.first_control();
                $(let mut $c = T::zero();)+
                let mut w_acc = T::zero();
                for (j, nj) in basis.iter().enumerate() {
                    let i = base + j;
                    let cw = *nj * self.curve.weights.values()[i];
                    let pt = self.curve.control[i];
                    $($c = $c + cw * pt.$c;)+
                    w_acc = w_acc + cw;
                }
                $Point::new($($c / w_acc),+)
            }

            /// The homogeneous accumulators through order `N − 1` —
            /// per coordinate channel `A⁽ᵏ⁾ = Σⱼ N⁽ᵏ⁾ⱼ·wⱼ·xⱼ` and the
            /// weight channel `w⁽ᵏ⁾ = Σⱼ N⁽ᵏ⁾ⱼ·wⱼ`, `k < N` — from
            /// one basis pass of order `N − 1`, read from this window's
            /// own span and curve. Total: there is no pairing to refuse.
            ///
            /// The one homogeneous pass every derivative-recursion
            /// evaluator reads (the hodograph read, `derivative_at`,
            /// sums the net's differences instead); the ORDER is the
            /// caller's, so a first derivative
            /// runs an order-1 basis and never computes the order-2
            /// row it would discard.
            fn homogeneous<const N: usize>(self, t: T) -> ([[T; N]; $dim], [T; N]) {
                let ders = spline::basis::ders_basis_funs_in(self.span, t, N - 1);
                // Indexed off the window base, exactly as
                // [`Self::eval_in_span`]. A `zip` against a window slice
                // would be the wrong shape here: `ders`' row length and
                // the window's length are two derivations of the same
                // `degree`, and a `zip` would answer a disagreement by
                // silently dropping control points where indexing
                // panics.
                let base = self.first_control();
                $(let mut $c = [T::zero(); N];)+
                let mut w_hom = [T::zero(); N];
                for (k, row) in ders.iter().enumerate() {
                    for (j, nkj) in row.iter().enumerate() {
                        let i = base + j;
                        let cw = *nkj * self.curve.weights.values()[i];
                        let pt = self.curve.control[i];
                        $($c[k] = $c[k] + cw * pt.$c;)+
                        w_hom[k] = w_hom[k] + cw;
                    }
                }
                ([$($c),+], w_hom)
            }

            /// Point, first, and second derivative at `t` in the given
            /// span — one homogeneous pass (orders 0..=2 of the basis),
            /// then the rational corrections
            /// ([`rational_corrections`]), exactly as written:
            /// `C = A⁰/w⁰`, `C′ = (A¹ − C·w¹)/w⁰`,
            /// `C″ = (A² − C·w² − C′·w¹·2)/w⁰`.
            /// Same totality contract as [`Self::eval_in_span`].
            pub fn ders_in_span(self, t: T) -> ($Point<T>, $Vector<T>, $Vector<T>) {
                let ([$($c),+], w_hom) = self.homogeneous::<3>(t);
                $(let $c = rational_corrections($c, w_hom);)+
                (
                    $Point::new($($c[0]),+),
                    $Vector::new($($c[1]),+),
                    $Vector::new($($c[2]),+),
                )
            }

            /// Point and first derivative at `t` in the given span from
            /// ONE order-1 basis pass — the jet door for a consumer that
            /// wants both (a quadrature rule integrating `P × P′`, say)
            /// and would otherwise run [`Self::eval_in_span`] and
            /// [`Self::deriv_in_span`] as two passes, or
            /// [`Self::ders_in_span`] and discard `C″`.
            ///
            /// The point is [`Self::eval_in_span`]'s bit for bit (the
            /// order-0 row of the derivative recursion is the same
            /// recursion, same accumulation order, same division) and
            /// the derivative is [`Self::deriv_in_span`]'s bit for bit
            /// (it IS this, projected). Same totality contract.
            pub fn ders1_in_span(self, t: T) -> ($Point<T>, $Vector<T>) {
                let ([$($c),+], w_hom) = self.homogeneous::<2>(t);
                $(let $c = rational_corrections($c, w_hom);)+
                ($Point::new($($c[0]),+), $Vector::new($($c[1]),+))
            }

            /// First derivative in the given span: the derivative half
            /// of [`Self::ders1_in_span`] — an order-1 basis pass and
            /// the `C′` correction, the same arithmetic
            /// [`Self::ders_in_span`]'s middle component runs, bit for
            /// bit, without the order-2 row that component would
            /// discard. Same totality contract.
            pub fn deriv_in_span(self, t: T) -> $Vector<T> {
                self.ders1_in_span(t).1
            }

            /// Second derivative in the given span (the last component
            /// of [`Self::ders_in_span`] — `C″`'s correction consumes
            /// `C` and `C′`, so nothing the pass computes is surplus to
            /// it; the point and first derivative are only not
            /// returned).
            pub fn deriv2_in_span(self, t: T) -> $Vector<T> {
                self.ders_in_span(t).2
            }

        }

        impl<T: SpanLocate> $Curve<T> {
            /// Validated construction (module docs for the invariants).
            /// The knots are held in `T` ([`Knots`]; at `f64` a
            /// [`KnotVector`] converts), and so are the weights; the
            /// weights as numbers are read off them here where they are.
            ///
            /// # Errors
            ///
            /// [`SplineError`] naming the exact violation: a weight that is
            /// positive for some members and not for others
            /// ([`SplineError::WeightSignUndecided`]), a breakpoint that is no single point
            /// ([`SplineError::CarrierKnotNotAPoint`]), count
            /// mismatches, or a non-positive/non-finite weight.
            /// (Knot vector violations are refused earlier, by
            /// [`KnotVector::clamped`] or [`Knots::new`].)
            pub fn new(
                knots: impl Into<Knots<T>>,
                control: Vec<$Point<T>>,
                weights: Vec<T>,
            ) -> Result<Self, SplineError> {
                let knots = knots.into();
                net::carrier_knots(&knots)?;
                let expected = knots.structure().control_count();
                let weights = net::certified_net_weights(expected, control.len(), weights)?;
                Ok(Self { knots, control, weights, memo: Arc::default(), $($spans: None,)? })
            }

            /// The same curve on another parameter domain: the knots
            /// re-expressed on `[lo, hi]` in `T` by [`Knots::on_domain`]
            /// (ends exact, interior affine over the held values), the
            /// control net and the weights carried over verbatim.
            /// Construction goes through [`Self::from_validated_parts`],
            /// which states why no re-validation is run.
            ///
            /// A reparameterization, not a change of locus: the result
            /// at `lo + (hi − lo)·s` is this curve at `a + (b − a)·s`,
            /// to the rounding of the knot map. The domain's own
            /// validity is the knot door's question, and its `Result`
            /// is that door's and nothing else.
            ///
            /// # Errors
            ///
            /// [`Knots::on_domain`]'s: the domain is not a finite
            /// increasing interval, rounding put two breakpoints on one
            /// value, or (at an enclosure scalar) a re-expressed
            /// interior breakpoint is wider than a point
            /// ([`SplineError::CarrierKnotNotAPoint`]): the map is formed in
            /// the scalar, and an inexact one rounds outward.
            pub fn on_domain(&self, lo: f64, hi: f64) -> Result<Self, SplineError> {
                let knots = self.knots.on_domain(lo, hi)?;
                net::carrier_knots(&knots)?;
                Ok(Self::from_validated_parts(
                    knots,
                    self.control.clone(),
                    self.weights.clone(),
                ))
            }
        }

        impl $Curve<f64> {
            /// The weights. At any other scalar they are
            /// [`Self::held_weights`].
            pub fn weights(&self) -> &[f64] {
                self.weights.values()
            }
        }

        impl<T: Real> $Curve<T> {
            /// **The curve's own numbers, digested** ([`Content`]), once
            /// for each value: its knots with their runs, its control
            /// points and its weights.
            pub(crate) fn content(&self) -> u128 {
                *self.memo.content.get_or_init(|| {
                    Content::digest(concat!("a spline, ", stringify!($dim)), |to| {
                        self.knots.structure().hash(to);
                        to.scalars(self.knots.values().iter().copied());
                        to.scalars(self.weights.values().iter().copied());
                        to.scalars(self.control.iter().flat_map(|p| [$(p.$c),+]));
                    })
                })
            }

            /// **C6's interim**: the `f64` knot vector, where every held
            /// knot is a point ([`Knots::structure_f64_interim`], which
            /// refuses loud, by the reader's location, on a carrier with
            /// a knot wider than a point). A reader inside this macro is
            /// named by the macro's invocation, the location `rustc`
            /// gives every line it expands. Unreachable from a built
            /// carrier, whose knots are points (`net::carrier_knots`).
            /// Counted by `scripts/gates/knots-f64-interim.sh`; it goes
            /// in C6's S5.
            #[track_caller]
            pub fn knots_f64_interim(&self) -> &KnotVector {
                self.knots.structure_f64_interim()
            }

            /// The knots held in `T`, with their structure.
            pub fn knot_values(&self) -> &Knots<T> {
                &self.knots
            }

            /// The control points.
            pub fn control(&self) -> &[$Point<T>] {
                &self.control
            }

            /// Is every control point a finite number, at the scalar's
            /// own finiteness? A net that is not describes nothing: it
            /// is corrupt.
            pub fn is_finite(&self) -> bool {
                crate::net::is_finite(&self.control)
            }

            /// The weights, held in `T`, each certified strictly positive for
            /// every value it stands for. At `f64` they are
            /// [`Self::weights`]' numbers.
            ///
            /// A reader that compares two of them, or one with a number,
            /// has to say what it does where the answer is unsure: over a
            /// box a weight may be an enclosure, and equal enclosures are
            /// not one value. Each file that calls this says so in
            /// `scripts/gates/wide-weight-readers.counts`.
            pub fn held_weights(&self) -> &[T] {
                self.weights.values()
            }

            /// The weights as numbers, where every one is: `None` where a
            /// weight stands for more than one, which a reader that means
            /// something only at numbers refuses.
            pub fn point_weights(&self) -> Option<&[f64]> {
                self.weights.as_points()
            }

            /// The degree `p` (carried by the knot vector).
            pub fn degree(&self) -> usize {
                self.knots.degree()
            }

            /// **Whether `other` is this curve by value**: one knot
            /// structure (degree and runs), and every knot value, control
            /// coordinate and weight one value by `same`. Every field that
            /// states the curve is read; the memos are not part of it.
            pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
                let Self { knots, control, weights, memo: _, $($spans: _,)? } = self;
                let Self {
                    knots: other_knots,
                    control: other_control,
                    weights: other_weights,
                    memo: _,
                    $($spans: _,)?
                } = other;
                all_same(knots, other_knots, weights.values(), other_weights.values(), &same)
                    && control.len() == other_control.len()
                    && control
                        .iter()
                        .zip(other_control)
                        .all(|(p, q)| true $(&& same(p.$c, q.$c))+)
            }

            /// **Whether `other` is on this curve's basis**: one knot
            /// structure, and every knot value and weight one value by
            /// `same`; the control points are not read. Two curves on one
            /// basis differ by the same rational combination of their
            /// control points' differences at every parameter.
            pub fn same_basis(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
                let weights = (self.weights.values(), other.weights.values());
                all_same(&self.knots, &other.knots, weights.0, weights.1, &same)
            }

            /// **How far `other` lies from this curve at any one parameter**,
            /// at most, where the two are on one basis
            /// ([`Self::same_basis`]): as far as their poles do, of which each
            /// point is the same mean on both. `None` on two.
            #[must_use]
            pub fn poles_apart(&self, other: &Self) -> Option<T> {
                if !self.same_basis(other, T::same_value) {
                    return None;
                }
                let gaps = self.control.iter().zip(&other.control);
                gaps.map(|(&p, &q)| (p - q).norm()).reduce(T::max)
            }

            /// The parameter domain (first knot at multiplicity
            /// `p + 1` to last), on the value channel.
            pub fn domain(&self) -> (f64, f64) {
                self.knots_f64_interim().domain()
            }

            /// Construction from parts whose invariants are ALREADY
            /// established — the door a structural map takes instead
            /// of [`Self::new`].
            ///
            /// The invariants are load-bearing for indexing (module
            /// docs), so skipping the check needs an argument. That
            /// argument has ONE home for the whole crate,
            /// `crate::scalar_lift`'s module docs: what a structural
            /// map is, why no shape of it changes a count or a weight
            /// value, and which part of it the `debug_assert` below
            /// cannot check. `knots` and `weights`
            /// here are a validated curve's own (or its knots on
            /// another domain, or all three under a lift that keeps
            /// every point) and `control` is that curve's net under
            /// such a map — or, from [`Self::apply_plans`], a
            /// knot-algebra plan's own knots and weights, whose every
            /// written weight the plan admitted (same module docs).
            fn from_validated_parts(
                knots: Knots<T>,
                control: Vec<$Point<T>>,
                weights: Weights<T>,
            ) -> Self {
                debug_assert!(
                    control.len() == knots.structure().control_count()
                        && weights.len() == control.len(),
                    "from_validated_parts: a structural map changed a count \
                     (control {}, knots want {}, weights {})",
                    control.len(),
                    knots.structure().control_count(),
                    weights.len()
                );
                Self { knots, control, weights, memo: Arc::default(), $($spans: None,)? }
            }

            /// **A test's fixture built at `U`**, every number through `f`, by
            /// the walk its record map takes: test builds only.
            #[cfg(any(test, feature = "test-support"))]
            #[must_use]
            pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> $Curve<U> {
                self.walk_by(&geom_core::lift::Stated(f))
            }

            /// The same curve read at another scalar by a record walk:
            /// every control coordinate through `walk`, the knots and
            /// the weights by their own record walks
            /// ([`geom_core::scalar_map::MapScalar`]), their structure
            /// and value channel carried over. Construction goes
            /// through [`Self::from_validated_parts`], which states why
            /// no re-validation is run.
            ///
            /// A structural map, not an evaluation: the walk is sealed
            /// and keeps every value's point, so the lifted curve
            /// evaluates to the source and its structure is still its
            /// values' value channel. What a poisoned net lifts to is
            /// argued once, in `crate::scalar_lift`'s module docs.
            #[must_use]
            pub(crate) fn walk_by<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> $Curve<W::To> {
                use geom_core::scalar_map::MapScalar;
                $Curve::from_validated_parts(
                    self.knots.walked(walk),
                    self.control.iter().map(|p| p.map(|x| walk.of(x))).collect(),
                    self.weights.walked(walk),
                )
            }

            /// The same curve with every control point carried
            /// through `f`, the knots and the weights verbatim.
            /// Construction goes through
            /// [`Self::from_validated_parts`], which states why no
            /// re-validation is run.
            ///
            /// # What the caller owes
            ///
            /// The result is the POINTWISE IMAGE of this curve —
            /// `f(C(t))` at every `t` — exactly when `f` is
            /// **affine**, and nothing here checks that. Why an affine
            /// `f` suffices, and why the weights are therefore
            /// untouched, is the Euclidean-storage section of this
            /// module's data model, which is the one home for that
            /// rule.
            ///
            /// The consequence worth repeating at the call site: were
            /// the net stored WEIGHTED (`wj Pj`, homogeneous), this
            /// call would be wrong — an affine map's translation limb
            /// has to be scaled by `wj` there, and applying it
            /// unscaled bends the curve. Read the storage before
            /// reaching for this door.
            ///
            /// A non-affine `f` is not refused and not meaningless —
            /// it is a map of the CONTROL NET, whose curve is some
            /// other curve — but it is not this curve's image, and
            /// calling it one is the error this paragraph exists to
            /// name.
            #[must_use]
            pub fn map_points(&self, f: impl Fn($Point<T>) -> $Point<T>) -> Self {
                Self::from_validated_parts(
                    self.knots.clone(),
                    self.control.iter().map(|p| f(*p)).collect(),
                    self.weights.clone(),
                )
            }

            /// The [`Span`] of this curve's knot vector at `index`, as
            /// a window on **this** curve — `None` when the index is out
            /// of range or names an empty span (interior multiplicity).
            /// The emptiness check and the window construction are one
            /// operation.
            pub fn span(&self, index: usize) -> Option<$Window<'_, T>> {
                Some(self.window_of(self.knots.span(index)?))
            }

            /// The window containing `t`, or `None` at NaN, exactly as
            /// [`KnotVector::span_at`] locates it (out-of-domain clamps
            /// to an end span).
            pub fn span_at(&self, t: f64) -> Option<$Window<'_, T>> {
                self.span(self.knots_f64_interim().span_at(t)?.index())
            }

            /// The one primitive constructor, behind [`Self::span`] and
            /// [`Self::span_at`] and the located-span walk behind the
            /// full evaluators. It is private because it is the single
            /// place where a span and a curve are put together, and
            /// every caller draws the span from `self.knots`.
            fn window_of<'a>(&'a self, span: KnotSpan<'a, T>) -> $Window<'a, T> {
                $Window { curve: self, span }
            }

        }

        /// The two halves of the curve's `apply_plans`: the projective
        /// applier at an evaluation scalar, the homogeneous one at an
        /// enclosure scalar (C6 S4).
        impl<T: SpanLocate> spline::ProjectiveSplit<T> for PlanChain<'_, $Curve<T>, T> {
            type Out = Result<$Curve<T>, KnotAlgebraError>;

            /// Each step's coefficient, weight and `λ` formed at `T`
            /// from the held knots and weights
            /// ([`spline::CurvePlan::apply_rational`]), points via
            /// `lerp(x, y, λ)`, the fixed association. The weights are
            /// points at a projective scalar, so their value channel is
            /// read off them ([`Weights::new`]), the plans' own
            /// computed by the same operations; every written weight the
            /// plan admitted
            /// (`geom_core::spline::algebra`'s written-weight check:
            /// strictly positive and finite, or the plan refused). That
            /// holds of reference plans, the only ones a carrier at a
            /// projective scalar makes (its knots and weights are points);
            /// a plan decided against a stand-in refuses
            /// [`KnotAlgebraError::StandInPlan`] rather than leave the
            /// stand-in's unit weights as the channel.
            fn projective(self) -> Self::Out
            where
                T: ProjectiveScalar,
            {
                let PlanChain { curve, plans, fresh } = self;
                if plans.is_empty() {
                    return Ok(curve.clone());
                }
                if !plans.iter().all(spline::CurvePlan::is_reference) {
                    return Err(KnotAlgebraError::StandInPlan);
                }
                let mut knots = curve.knots.clone();
                let (mut control, mut weights) = (curve.control.clone(), curve.weights.values().to_vec());
                for plan in plans {
                    (control, weights) = plan.apply_rational(
                        knots.values(),
                        &control,
                        &weights,
                        (net::poison_point::<T, $Point<T>>(), fresh),
                        |x, y, l: T| x.lerp(y, l),
                    );
                    knots = knots.restructure(plan.knots().clone(), fresh);
                }
                let weights = Weights::new(weights).map_err(KnotAlgebraError::Structure)?;
                Ok($Curve::from_validated_parts(knots, control, weights))
            }

            /// The net as `(w·P, w)` through
            /// [`spline::CurvePlan::apply_homogeneous`], each step's
            /// coefficient formed at `T` from the held knots, then
            /// de-homogenized once. No weight quotient `λ` is formed. The
            /// result enters through the carrier's door: written weights
            /// certified positive for every member
            /// ([`SplineError::WeightSignUndecided`] where some are not).
            /// A polynomial net keeps its unit weights exactly.
            fn enclosure(self) -> Self::Out {
                let PlanChain { curve, plans, fresh } = self;
                if plans.is_empty() {
                    return Ok(curve.clone());
                }
                let origin = $Point::<T>::origin();
                let poison = (
                    net::poison_point::<T, $Point<T>>() - origin,
                    spline::poison_from(T::one()),
                );
                let mut knots = curve.knots.clone();
                let mut hom: Vec<($Vector<T>, T)> = curve
                    .control
                    .iter()
                    .zip(curve.weights.values())
                    .map(|(p, w)| ((*p - origin) * *w, *w))
                    .collect();
                for plan in plans {
                    hom = plan.apply_homogeneous(knots.values(), &hom, (poison, fresh), |x, y, t: T| {
                        $Vector::new($(T::homogeneous_step(x.$c, y.$c, t)),+)
                    });
                    knots = knots.restructure(plan.knots().clone(), fresh);
                }
                let (control, weights): (Vec<$Point<T>>, Vec<T>) =
                    hom.into_iter().map(|(v, w)| (origin + v / w, w)).unzip();
                // A removal's ratio read from knots within rounding of each
                // other can reach 0 or 1, and its unblend divides by it: an
                // unbounded enclosure, which the door's poison test does not
                // see. Refused here, typed; a poison value is the door's.
                let unbounded = |v: &T| !v.is_poison() && !v.is_bounded();
                if let Some(index) = control.iter().zip(&weights).position(|(p, w)| {
                    unbounded(w) $(|| unbounded(&p.$c))+
                }) {
                    return Err(KnotAlgebraError::UnboundedAtEnclosure { index });
                }
                $Curve::new(knots, control, weights).map_err(KnotAlgebraError::Structure)
            }
        }

        /// The knot algebra, at every scalar: projective at an
        /// evaluation scalar, homogeneous at an enclosure scalar
        /// ([`PlanChain`]'s two halves; C6 S4).
        impl<T: SpanLocate> $Curve<T> {
            /// A value a knot operation brings in at the caller's `f64`
            /// parameter, entered as the constant it is.
            fn inserted(v: f64) -> T {
                // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — a
                //   knot at a caller's f64 parameter: a value a knot operation brings in at the
                //   caller's f64 parameter (inserted)
                T::from_f64(v)
            }

            /// Applies a chain of structure plans to this curve's net
            /// held in `T` ([`PlanChain`]: the projective applier at an
            /// evaluation scalar, the homogeneous one at an enclosure
            /// scalar), the held knots carried plan to plan
            /// ([`Knots::restructure`]). A value a plan brings in is
            /// `fresh(v)`: the caller's `f64` parameter entered as the
            /// constant it is ([`Self::inserted`]), or, for a removal's
            /// reinsertion, the held value the removal took out. Empty
            /// chain ⇒ clone.
            ///
            /// # Errors
            ///
            /// At an enclosure scalar, the carrier's door's refusals of
            /// the result ([`KnotAlgebraError::Structure`]); none at an
            /// evaluation scalar.
            fn apply_plans(&self, plans: &[spline::CurvePlan], fresh: &dyn Fn(f64) -> T) -> Result<Self, KnotAlgebraError> {
                T::split_projective(PlanChain { curve: self, plans, fresh })
            }

            /// Knot insertion (§5.2), single value `times`-fold — the
            /// future `split_edge` substrate. Evaluation-invariant in ℝ.
            ///
            /// # Errors
            ///
            /// [`KnotAlgebraError`]: out-of-domain `u`, interior
            /// multiplicity budget (`degree`) exceeded, structure
            /// mismatch, or [`KnotAlgebraError::WeightCollapse`] when an
            /// inserted weight rounds out of the positive regime (both
            /// blend terms underflowing, on subnormal weights).
            pub fn insert_knot(&self, u: f64, times: usize) -> Result<Self, KnotAlgebraError> {
                let plans = spline::plan_inputs::insert_knot_plan(&self.knots, &self.weights, u, times)?;
                self.apply_plans(&plans, &Self::inserted)
            }

            /// Splits the curve at interior parameter `u` into two
            /// clamped curves covering `[t₀, u]` and `[u, t₁]` — each the
            /// curve cut at `u` on its side, by knot insertion to full
            /// multiplicity there ([`cut`]; §5.2; C12.3: the NURBS
            /// `split_edge` substrate, M5 PR 9). Evaluation-invariant
            /// in ℝ, and each child keeps the PARENT's parameter (the
            /// split value is not re-normalized), so a caller's
            /// `[t₀, u]` interval on the child means exactly what it
            /// meant on the parent.
            ///
            /// # Errors
            ///
            /// [`KnotAlgebraError`]: `u` outside the open knot domain
            /// (boundary splits are refused — a clamped end already
            /// has full multiplicity and an empty child is not a
            /// curve) or not in one place for every member of the held
            /// knots; [`KnotAlgebraError::WeightCollapse`] where a blended
            /// weight rounds out of the positive regime;
            /// [`KnotAlgebraError::UnboundedAtEnclosure`] where a written
            /// pole is not bounded; or a half the curve's own door refuses.
            pub fn split_at(&self, u: f64) -> Result<(Self, Self), KnotAlgebraError> {
                // `u`'s place, the domain test included, decided for every
                // member of the held knots (`spline::plan_inputs`).
                spline::plan_inputs::split_multiplicity(&self.knots, u)?;
                // A breakpoint keeps its held value; any other `u` is
                // the constant it is.
                let at = spline::plan_inputs::breakpoint_at(&self.knots, u)?
                    .unwrap_or_else(|| Self::inserted(u));
                let half = |end| {
                    let (knots, control, weights) = self.net().cut(end, at)?.parts()?;
                    Self::new(knots, control, weights).map_err(KnotAlgebraError::Structure)
                };
                Ok((half(cut::End::High)?, half(cut::End::Low)?))
            }

            /// This curve's net, to be cut ([`cut`]).
            fn net(&self) -> cut::Net<T, $Point<T>> {
                cut::Net {
                    degree: self.knots.degree(),
                    runs: self.knots.runs().collect(),
                    control: self.control.clone(),
                    weights: self.weights.values().to_vec(),
                }
            }

            /// Knot refinement (§5.3): inserts every value of `add`
            /// (ascending, ties consecutive). Evaluation-invariant in ℝ.
            ///
            /// # Errors
            ///
            /// As [`Self::insert_knot`], against the cumulative
            /// structure, [`KnotAlgebraError::WeightCollapse`] included.
            pub fn refine_knots(&self, add: &[f64]) -> Result<Self, KnotAlgebraError> {
                let plans = spline::plan_inputs::refine_plan(&self.knots, &self.weights, add)?;
                self.apply_plans(&plans, &Self::inserted)
            }

            /// Knot merging (§5.3): every curve refined onto the UNION
            /// of their knot vectors — each distinct interior value at
            /// the greatest multiplicity any of them gives it — so that
            /// afterwards all share one bit-identical knot vector, and
            /// (at one degree) one control-point count. The structure
            /// half is [`spline::algebra::union_refinements`]; each
            /// curve is then [`Self::refine_knots`], so the result is
            /// evaluation-invariant in ℝ and a curve already on the
            /// union comes back as itself. Same order as the input.
            ///
            /// # Errors
            ///
            /// As [`Self::refine_knots`] — curves at different degrees
            /// or on different domains name insertions their vector
            /// refuses (`MultiplicityOverflow`,
            /// `ParameterOutsideDomain`); a caller that wants them
            /// compatible elevates and checks the domain first.
            pub fn refine_to_union<'a>(
                curves: impl IntoIterator<Item = &'a Self>,
            ) -> Result<Vec<Self>, KnotAlgebraError>
            where
                T: 'a,
            {
                let curves: Vec<&Self> = curves.into_iter().collect();
                let vectors: Vec<&KnotVector> = curves
                    .iter()
                    .map(|c| spline::plan_inputs::point_knots(&c.knots))
                    .collect::<Result<_, _>>()?;
                curves
                    .iter()
                    .zip(spline::algebra::union_refinements(&vectors))
                    .map(|(c, add)| c.refine_knots(&add))
                    .collect()
            }

            /// Bounded knot removal (§5.4): removes `times` copies of
            /// the interior knot `u` and returns the rewritten curve
            /// **with a sup-norm error bound** `B` such that
            /// `|C(t) − Ĉ(t)| ≤ B` over the whole domain — removal is
            /// bounded, never silent. The bound is the Eq. 9.81
            /// mechanism in projective form: each pass reinserts the
            /// removed copy exactly and bounds the polygon perturbation
            /// through partition of unity and the positive-weight
            /// convex hull —
            /// `B_pass = (Cmax·Bw + Bwp) / w̃min`, where `Cmax` bounds
            /// `|C|` by the control hull, `Bw`/`Bwp` are the max weight
            /// and weighted-point perturbations, and `w̃min` lower-bounds
            /// the reinserted weight function; passes add (triangle
            /// inequality). Conservative: the per-basis sup factor is
            /// relaxed to 1. At interval scalars the bound is itself an
            /// enclosure (containment composes).
            ///
            /// # Errors
            ///
            /// [`KnotAlgebraError`]: `u` not an interior knot (exact
            /// f64 identity), removing past its multiplicity, or
            /// [`KnotAlgebraError::WeightCollapse`]: a weight the
            /// removal chain writes, or one its reinsertion writes,
            /// out of the positive regime.
            pub fn remove_knot(&self, u: f64, times: usize) -> Result<(Self, T), KnotAlgebraError> {
                let steps = spline::plan_inputs::remove_knot_plan(&self.knots, &self.weights, u, times)?;
                let mut cur = self.clone();
                let mut bound = T::zero();
                for step in &steps {
                    let removed = cur.apply_plans(core::slice::from_ref(&step.plan), &Self::inserted)?;
                    // The reinsertion puts back the knot the removal took
                    // out: its held value, so the bound reads the curve's
                    // own knot rather than a constant copy of it.
                    // The reinsertion brings in `u` alone.
                    let held_u = spline::plan_inputs::breakpoint_at(&cur.knots, u)?
                        .unwrap_or_else(|| Self::inserted(u));
                    let held = |v: f64| if v.to_bits() == u.to_bits() { held_u } else { Self::inserted(v) };
                    let reinserted =
                        removed.apply_plans(core::slice::from_ref(&step.reinsert), &held)?;
                    bound = bound + net::removal_pass_bound(
                        (&cur.control, cur.weights.values()),
                        (&reinserted.control, reinserted.weights.values()),
                    );
                    cur = removed;
                }
                Ok((cur, bound))
            }

        }

        impl<T: SpanLocate> $Curve<T> {
            /// A **certified lower bound** on `‖C′(t)‖` over the whole
            /// domain, in meters per parameter unit — the "meter" a
            /// parameter-space margin must be multiplied by to become a
            /// length (D4 ¶1). It is an
            /// [`InfSpeed`](geom_core::InfSpeed) by signature: the
            /// bound direction is what every consumer relies on (a
            /// span this meter proves forward IS forward in metres),
            /// and under-stating is what makes that sound.
            ///
            /// This is the rung-3 analogue of the conic lane's
            /// conservative meters (`Circle` ⇒ radius, `Ellipse` ⇒ the
            /// MINOR semi-axis): without it, a fitted SSI carrier
            /// reaching `split_edge` has no honest way to state
            /// "definitely interior in meters", and the parameter gate
            /// would either poison or, far worse, use an *upper* bound
            /// and accept a split that is not clear of the endpoints.
            ///
            /// # How it is certified
            ///
            /// The derivative of a clamped B-spline is a B-spline of
            /// degree `p − 1` over the derivative control points
            /// `Qᵢ = p·(Pᵢ₊₁ − Pᵢ)/(uᵢ₊ₚ₊₁ − uᵢ₊₁)`, so on every span
            /// `C′(t)` is a **convex combination** of the local `Qᵢ`.
            /// Fix any unit direction `d`: then
            /// `‖C′‖ ≥ d·C′ ≥ minᵢ (d·Qᵢ)` over the `Qᵢ` active where
            /// `d` is applied. The arm runs **three independent
            /// assemblies** of that inequality and states their join:
            ///
            /// 1. the **global-chord** assembly — the retired original
            ///    arm, verbatim: one direction (first→last control
            ///    point, the chord a monotone carrier advances along),
            ///    min over ALL `Qᵢ`;
            /// 2. the **per-span** assembly — the M8-2 rational
            ///    template carried over: each nonempty span projects
            ///    its ACTIVE `Qᵢ` (`i ∈ span−p .. span`) on the span's
            ///    own control chord `P_span − P_{span−p}`, and the
            ///    whole domain is the ascending `Real::min` fold over
            ///    spans. A per-span direction is legitimate because
            ///    `‖C′(t)‖ ≥ d_s·C′(t)` holds for *every* unit `d_s`,
            ///    so the min over spans of per-span bounds still
            ///    bounds the whole domain (the M8-2 review's
            ///    soundness argument, unchanged);
            /// 3. the **piece** assembly ([`Self::piece_floor`]):
            ///    each nonempty span cut into
            ///    [`SPEED_PIECE_SPLITS`] pieces, each piece
            ///    projecting the derivative's own Bernstein
            ///    coefficients there on their sum's direction. A curve
            ///    that sways across its control chords — a wavy
            ///    loft's corner — has `Qᵢ` pointing back along every
            ///    chord the first two try, while on a short piece the
            ///    coefficients crowd around `C′` itself, so this
            ///    assembly answers wherever the speed stays clear of
            ///    zero at the piece scale.
            ///
            /// **The join**: an assembly whose direction collapsed
            /// (poison) abstains; if every one abstains the answer is
            /// poison; otherwise it is the `max` of the real ones —
            /// sound because each is independently a lower bound on
            /// the same `inf‖C′‖`, and never below either chord
            /// assembly. Each assembly still decides some carrier: the
            /// pieces a curve that sways across its chords, the
            /// global chord a jagged nearly straight net whose pieces
            /// each lean off it, the per-span chords a few nets
            /// between (`tests/curves/piece_coverage_meter.rs`, which
            /// also pins the floor and the cell where only the pieces
            /// abstain; the chord-assembly cells are pinned in
            /// `lt_r1_probes.rs::r1_join_abstention_logic` and
            /// `r2_lt_probes.rs::the_join_lattice_is_pinned_cell_by_cell`).
            /// A long-turn carrier (a helix past half a revolution, a
            /// closed loop) whose speed never drops does not collapse
            /// the meter merely because its tangent leaves the global
            /// chord's half-space: the per-span and piece assemblies
            /// answer there.
            ///
            /// The result may still be zero or negative — a genuine
            /// stationary point (cusp, turn-around) defeats every
            /// direction on its own span — and that is reported
            /// honestly, so the margin collapses and the caller's
            /// trilean escalates rather than guessing.
            ///
            /// **Rational carriers** — weights not all one plain constant — take the
            /// second arm, [`Self::rational_speed_lower_bound`]. Equal
            /// weights cancel out of every evaluation, so such a curve
            /// is the polynomial one on the same net and this arm's
            /// argument holds for it unchanged — it is the same curve,
            /// which says nothing about which arm bounds it best. The derivative of
            /// a rational spline is *not* a convex combination of any
            /// control net, so the argument above does not apply
            /// directly and a quotient-rule assembly stands in. The
            /// contract (whole domain, m/param, honestly non-positive
            /// when the curve gives the assembly nothing to stand on,
            /// poison when the structure refuses) is the same on both
            /// arms.
            ///
            /// # What the bound does and does not certify
            ///
            /// It certifies **speed**, and through speed, **arc
            /// length**: over any parameter interval `[a, b]` inside
            /// the domain, `(b − a)·bound ≤ ∫ₐᵇ ‖C′‖`. That is exactly
            /// what every consumer asks of it — `geom_brep::IntervalSpan::Forward`
            /// converts a parameter span to metres of arc,
            /// and a span's interior reads it as its inf speed.
            ///
            /// It certifies **nothing about injectivity, turning, or
            /// monotone advance along any direction**. A carrier may
            /// reverse, loop, or return arbitrarily close to a point it
            /// has already visited and still meter positively, provided
            /// its speed never collapses — reversal is not
            /// disqualifying, only a genuine stationary point (a cusp,
            /// a turn-around, a degenerate span) is. Callers that need
            /// non-self-intersection or a bounded turn must obtain it
            /// elsewhere; this number will not supply it, and reading it
            /// as if it did would be reading an arc-length rate as a
            /// chord-distance rate.
            ///
            /// Both arms read local directions — per span, and on the
            /// integral arm per piece too — and both are sound lower
            /// bounds on `‖C′‖`; neither is a claim about the curve's
            /// shape beyond its speed.
            ///
            /// The arm is chosen on the weights' **plain constants**
            /// ([`SpanLocate::plain_constant`]: every `w_j` the same plain
            /// constant, exactly), never on an evaluation scalar and
            /// never on the value channel alone, which would read a
            /// `Dual` or `Sym` weight that moves with a parameter or a
            /// symbol as the constant its value is. That is the
            /// conservative member of the class
            /// `work/inlane/held-value-equalities-decided-on-the-value-channel.md`
            /// names; a `T`-valued equality that `Sym` discharges would
            /// add reach, never soundness.
            ///
            /// # Rounding posture
            ///
            /// The directions are `chord/‖chord‖` — unit only to
            /// rounding at `f64` — and the piece assembly's
            /// coefficients are `q + 1` rounded steps from the stored
            /// net (its blossoms and one exact-weight combination), so
            /// the plain-f64 reading is a bound up to a few relative
            /// ulps of the derivative's scale (the stall rows in
            /// `tests/curves/piece_coverage_meter.rs` hold it to
            /// `1e-12` of that scale). The `Interval` instantiation is
            /// the certified lane, and the bracket row in
            /// `tests/curves/m5_pr7_speed_meter.rs` pins containment.
            ///
            /// # Poison (total, D4 ¶2)
            ///
            /// A zero degree, fewer than two control points, a
            /// non-positive difference of the knots framing any
            /// derivative coefficient (`u_{i+p+1} ≤ u_{i+1}` — a
            /// structural violation the old arm turned into ±∞/NaN
            /// arithmetic instead of naming), a knot vector with no
            /// nonempty span, or EVERY assembly abstaining — each one
            /// yields NaN. A bound is never fabricated. The
            /// knot-difference clause is DEFENSIVE: it needs an
            /// interior multiplicity of `p + 1`, which Clamped-v1
            /// validation forbids (interior multiplicity ≤ `p`, end
            /// multiplicity exactly `p + 1` with nonempty end spans),
            /// so no validated constructor reaches it — it guards
            /// future unvalidated paths, and is an untestable-by-
            /// construction claim, stated as such rather than pinned.
            ///
            /// Structural misses INSIDE the per-span scan (an active
            /// window past the control net, an index underflow) poison
            /// the WHOLE meter rather than abstaining the one
            /// assembly — deliberate asymmetry: chord collapse is a
            /// fact about a well-formed curve, a range miss is a
            /// construction-invariant break, and fail-loud beats
            /// recovering around corrupted structure.
            ///
            /// The join's one-sided recovery is NOT poison
            /// laundering: an assembly abstains only when its own
            /// chord DIRECTION collapsed (`0/0`), a structural fact
            /// about which projections exist, while a poisoned INPUT
            /// (a non-finite control point) poisons the projections
            /// of every assembly whose active set touches it — the
            /// global assembly's min covers all `Qᵢ` and the span
            /// containing the point poisons the per-span fold, so
            /// corrupted data still reaches the caller as poison
            /// through both arms at once. `Real::is_poison` here
            /// discriminates assembly structure, never geometry: the
            /// geometric decision (is the bound positive?) stays with
            /// the caller's trilean.
            ///
            /// **Memoised outside a symbolic session only.** A session's
            /// table holds the nodes it saw built, and a memo served
            /// across that boundary would change what it decides; inside
            /// one the meter is computed afresh and nothing it mints is
            /// kept.
            pub fn speed_lower_bound(&self) -> geom_core::InfSpeed<T> {
                session_memo(&self.memo.speed, "speed", by_digest(|| self.content()), || {
                    self.speed_lower_bound_uncached()
                })
            }

            /// A certified **upper** bound on `‖C′(t)‖` over the whole
            /// domain, in m/param: the max over the meter's pieces
            /// ([`Self::speed_lower_bound`]'s, on the same arm) of
            /// [`geom_core::spline::QuotientPiece::sup_norm`], the
            /// largest coefficient ratio's norm (the
            /// `geom_core::spline::derivative` module docs hold the
            /// derivation). At equal weights it is the max norm of the
            /// derivative's Bernstein coefficients on the pieces. At
            /// `Interval` it is certified; at `f64` it is the same
            /// expression in round-to-nearest. Poison where the
            /// statement refuses.
            ///
            /// Memoised on the same terms as [`Self::speed_lower_bound`].
            pub fn speed_upper_bound(&self) -> geom_core::SupSpeed<T> {
                session_memo(&self.memo.speed_sup, "speed_sup", by_digest(|| self.content()), || {
                    geom_core::SupSpeed::new(
                        self.speed_spans()
                            .cells
                            .iter()
                            .map(|span| self.span_sups(span))
                            .collect::<Option<Vec<_>>>()
                            .and_then(|spans| {
                                spans.iter().flat_map(|sups| sups.iter().copied()).reduce(Real::max)
                            })
                            .unwrap_or_else(|| T::from_f64(f64::NAN)),
                    )
                })
            }

            /// An **upper** bound on the curve's length between `a` and
            /// `b` (either order), in metres: over the meter's pieces
            /// ([`Self::speed_upper_bound`]'s), each piece's
            /// [`geom_core::spline::QuotientPiece::sup_norm`] times the
            /// part of its parameter range the interval covers. A knot
            /// span the interval is proved clear of adds nothing and is
            /// not read, so neither a fast stretch elsewhere on the carrier
            /// nor the length of its net is charged. Certified at
            /// `Interval`, the same expression in round-to-nearest at
            /// `f64`, and poison where the statement refuses on a span the
            /// interval meets, as [`Self::speed_upper_bound`]. A span met at
            /// one knot alone is proved clear, so a poisoned one there
            /// leaves the length as it is.
            ///
            /// At a dual, an end on a knot moves by the speed bound of the
            /// interval's own side of it.
            ///
            /// A span's pieces are held once read
            /// ([`Self::span_speed_upper_bounds`]).
            pub fn length_upper_bound(&self, a: T, b: T) -> T {
                let cells = &self.speed_spans().cells;
                if cells.is_empty() {
                    return T::from_f64(f64::NAN);
                }
                let held = self.knots.values();
                let (lo, hi) = (a.min(b), a.max(b));
                let mut length = T::zero();
                for span in cells.iter() {
                    let (start, end) = (held[span.0], held[span.0 + 1]);
                    if proved_below(end, lo) || proved_below(hi, start) {
                        continue;
                    }
                    let Some(sups) = self.span_sups(span) else {
                        return T::from_f64(f64::NAN);
                    };
                    let at = |j: usize| T::station(start, end, j, sups.len());
                    for (j, &sup) in sups.iter().enumerate() {
                        let covered = hi.min(at(j + 1)) - lo.max(at(j));
                        length = length + sup * covered.max(T::zero());
                    }
                }
                length
            }

            /// A certified **upper** bound on `‖C′(t)‖` over each
            /// nonempty knot span, in m/param: `(ends, bound)` in
            /// ascending span order, one entry per nonempty span, `ends`
            /// the span's two held knots (so consecutive entries share an
            /// end and the entries tile the domain) and `bound` the max
            /// over that span's own pieces
            /// ([`geom_core::spline::speed_pieces_by_span`]) of
            /// [`geom_core::spline::QuotientPiece::sup_norm`]. A span's
            /// bound is at most the whole domain's
            /// ([`Self::speed_upper_bound`], the max of these), so a
            /// reader of one stretch is not charged a fast stretch
            /// elsewhere. Certified at `Interval`, the same expression in
            /// round-to-nearest at `f64`.
            ///
            /// `None` where the statement refuses for the net, as
            /// [`Self::speed_upper_bound`] reads poison. A span whose pieces hold poison reads a poison
            /// bound in its own entry, and the other spans read theirs.
            ///
            /// **Held with the curve, span by span**: a span's pieces are
            /// cut on their first read outside a symbolic session, by
            /// this, [`Self::length_upper_bound`],
            /// [`Self::speed_upper_bound`] or
            /// [`Self::speed_lower_bound`], and served to them all and to
            /// this value's clones from then on, on
            /// [`Self::speed_lower_bound`]'s terms.
            #[allow(clippy::type_complexity)]
            pub fn span_speed_upper_bounds(&self) -> Option<Vec<((T, T), T)>> {
                self.span_speed_upper_bounds_where(|_, _| true)
            }

            /// [`Self::span_speed_upper_bounds`]' entries of the spans
            /// whose ends `asked` keeps, and no other span read.
            #[allow(clippy::type_complexity)]
            pub fn span_speed_upper_bounds_where(
                &self,
                asked: impl Fn(T, T) -> bool,
            ) -> Option<Vec<((T, T), T)>> {
                let held = self.knots.values();
                self.speed_spans()
                    .cells
                    .iter()
                    .map(|span| (span, (held[span.0], held[span.0 + 1])))
                    .filter(|&(_, (start, end))| asked(start, end))
                    .map(|(span, ends)| {
                        let bound = self
                            .span_sups(span)?
                            .iter()
                            .copied()
                            .reduce(Real::max)
                            .unwrap_or_else(|| T::from_f64(f64::NAN));
                        Some((ends, bound))
                    })
                    .collect()
            }

            /// The curve's table of speeds, its cells as far filled as
            /// they have been read.
            fn speed_spans(&self) -> &SpeedSpans<T> {
                self.memo.speed_spans.get_or_init(|| SpeedSpans {
                    rational: self.is_rational(),
                    cells: self.nonempty_spans().map(|i| (i, SpeedCell::default())).collect(),
                })
            }

            /// All that span `k`'s speeds are cut from but the arm: the
            /// `2p` knots of the derivative there, and the window of
            /// weights and control points.
            ///
            /// Every field that states the curve is named, as in
            /// [`Self::same_values`]: one added to the curve does not
            /// compile in either until it is read there or passed over.
            fn window_values(&self, k: usize) -> Option<impl Iterator<Item = T> + '_> {
                let Self { knots, control, weights, memo: _, $($spans: _,)? } = self;
                let p = knots.degree();
                let window = k.checked_sub(p)?..=k;
                let knots = knots.values().get(k + 1 - p..=k + p)?.iter();
                let weights = weights.values().get(window.clone())?.iter();
                let points = control.get(window)?.iter();
                Some((knots.chain(weights).copied()).chain(points.flat_map(|q| [$(q.$c),+])))
            }

            /// The knot indices of the nonempty spans, ascending.
            fn nonempty_spans(&self) -> impl Iterator<Item = usize> + '_ {
                let kv = self.knots.structure();
                (kv.first_span()..=kv.last_span()).filter(|&i| self.knots.span(i).is_some())
            }

            /// Each of `span`'s pieces' [`spline::QuotientPiece::sup_norm`]:
            /// its cell's outside a symbolic session, and inside one cut
            /// for this read ([`session_memo`]'s terms), with nothing
            /// minted that the read does not ask.
            fn span_sups(&self, span: &(usize, SpeedCell<T>)) -> Option<Arc<[T]>> {
                if geom_core::sym::session_installed() {
                    let pieces = self.cut_span(span.0)?;
                    return Some(pieces.iter().map(spline::QuotientPiece::sup_norm).collect());
                }
                Some(self.span_speeds(span)?.sups)
            }

            /// [`Self::span_sups`]' twin below: each piece's
            /// [`spline::QuotientPiece::inf_norm`].
            fn span_infs(&self, span: &(usize, SpeedCell<T>)) -> Option<Arc<[T]>> {
                if geom_core::sym::session_installed() {
                    let pieces = self.cut_span(span.0)?;
                    return Some(pieces.iter().map(spline::QuotientPiece::inf_norm).collect());
                }
                Some(self.span_speeds(span)?.infs)
            }

            /// What `span`'s cell holds ([`SpeedCell`]), cut on its first
            /// read outside a symbolic session. Inside one it is cut for
            /// this read and nothing is kept, and it mints both bounds: a
            /// reader of one half cuts for itself there
            /// ([`Self::span_sups`], [`Self::span_infs`]).
            fn span_speeds(&self, (index, cell): &(usize, SpeedCell<T>)) -> Option<SpanSpeeds<T>> {
                let of = |to: &mut Content| {
                    (self.speed_spans().rational, self.knots.degree()).hash(to);
                    to.scalars(self.window_values(*index).into_iter().flatten());
                };
                session_memo(cell, "span_speeds", of, || {
                    let pieces = self.cut_span(*index)?;
                    Some(SpanSpeeds {
                        sups: pieces.iter().map(spline::QuotientPiece::sup_norm).collect(),
                        infs: pieces.iter().map(spline::QuotientPiece::inf_norm).collect(),
                    })
                })
            }

            /// Counts the cut of the span at `index` on the arm `rational`
            /// ([`speed_cuts`]).
            #[cfg(any(test, feature = "test-support"))]
            fn count_cut(&self, index: usize, rational: bool) {
                let p = self.knots.degree();
                let window = index - p..=index;
                let knots = self.knots.values()[index + 1 - p..=index + p].iter();
                let weights = self.weights.values()[window.clone()].iter();
                let points = self.control[window].iter().flat_map(|q| [$(q.$c),+]);
                speed_cuts::cut(rational, knots.chain(weights).copied().chain(points));
            }

            /// The knot span at `index` cut into its
            /// [`SPEED_PIECE_SPLITS`] pieces, on the curve's own arm.
            fn cut_span(&self, index: usize) -> Option<Vec<spline::QuotientPiece<T, $dim>>> {
                #[cfg(any(test, feature = "test-support"))]
                self.count_cut(index, self.speed_spans().rational);
                let span = self.knots.span(index)?.span();
                let points: Vec<[T; $dim]> =
                    self.control.get(span.window())?.iter().map(|p| [$(p.$c),+]).collect();
                let weights = if self.speed_spans().rational {
                    Some(self.weights.values().get(span.window())?)
                } else {
                    None
                };
                spline::speed_pieces_of_span(&self.knots, span, &points, weights, SPEED_PIECE_SPLITS)
            }

            /// A certified **upper** bound on `‖C″(t)‖` over the whole
            /// domain, in m/param², read as a Lipschitz constant of `C′`
            /// across it: the max over the second-order pieces
            /// ([`spline::accel_pieces`], `C″ = M/W³` on
            /// [`SPEED_PIECE_SPLITS`] pieces per nonempty span) of
            /// [`spline::QuotientPiece::sup_norm`] (the
            /// `geom_core::spline::derivative` module docs, "The second
            /// order"), each a bound on its own open span alone. Infinite
            /// where the knots hold a crease (`KnotStructure::crease_runs`),
            /// where `C′` may jump and no finite bound holds across the
            /// knot (poison at `Interval`, which holds no infinity), so a
            /// creased spline reads no second-order bound here even inside
            /// a smooth span; [`Self::accel_upper_bound_over`] reads one
            /// over a run, and a crease costs only the runs that hold it.
            /// At `Interval` it is certified; at `f64` it is the same
            /// expression in round-to-nearest. Poison where the
            /// statement refuses; at `Interval`, uncertified where a high
            /// degree meets a wide weight spread (the module docs,
            /// "Binomials, and what refuses").
            ///
            /// Memoised on the same terms as [`Self::speed_lower_bound`]:
            /// every reader of a carrier's acceleration bound
            /// (`carrier_speed::accel_hi`, `curvature_hi`) asks it of the
            /// whole curve, once per meeting a walk reads.
            pub fn accel_upper_bound(&self) -> T {
                session_memo(&self.memo.accel, "accel", by_digest(|| self.content()), || {
                    self.accel_upper_bound_uncached()
                })
            }

            /// [`Self::accel_upper_bound`]'s computation: once per curve
            /// outside a symbolic session, at every read inside one.
            fn accel_upper_bound_uncached(&self) -> T {
                if self.knots.structure().crease_runs().next().is_some() {
                    return T::from_f64(f64::INFINITY);
                }
                (self.accel_spans().spans.iter().map(|s| s.bound))
                    .reduce(Real::max)
                    .unwrap_or_else(|| T::from_f64(f64::NAN))
            }

            /// A certified **upper** bound on `‖C″(t)‖` over the
            /// parameters `[t0, t1]`, in m/param²: the greatest of
            /// [`Self::accel_upper_bound`]'s per-span bounds over the
            /// nonempty spans the run is not proved clear of, read as a
            /// Lipschitz constant of `C′` across them, since `C′` is
            /// continuous at every knot short of a crease. Infinite where
            /// the run is not proved clear of a crease
            /// (`Knots::crease_values`): `C′` may jump there, so a crease
            /// costs only the runs that hold it, not the whole carrier.
            /// A run proved clear of every span (wholly outside the
            /// domain) reads the whole domain's bound. "Proved clear"
            /// compares the brackets of the values
            /// ([`geom_core::SpanLocate::structure_ends`]), so at `Interval` a run
            /// whose end may lie on either side of a knot counts that
            /// knot's spans, and one that does not certify clears nothing.
            /// `geom-brep`'s `pcurve_cache::speed::net_stretches` reads
            /// which spans a span meets by another comparison (the held
            /// knots' ends at `f64`), because it cuts each overlap into
            /// parts and so needs its ends, where this keeps a largest
            /// bound alone.
            pub fn accel_upper_bound_over(&self, (t0, t1): (T, T)) -> T {
                let table = self.accel_spans();
                let clear = proved_below::<T>;
                if table.creases.iter().any(|&c| !(clear(c, t0) || clear(t1, c))) {
                    return T::from_f64(f64::INFINITY);
                }
                spans_met(&table.spans, |s| s.ends, (t0, t1))
                    .iter()
                    .map(|s| s.bound)
                    .reduce(Real::max)
                    .unwrap_or_else(|| self.accel_upper_bound())
            }

            /// [`Self::accel_upper_bound_over`]'s table: memoised on the
            /// same terms as [`Self::speed_lower_bound`].
            fn accel_spans(&self) -> Arc<AccelSpans<T>> {
                session_memo(&self.memo.accel_spans, "accel_spans", by_digest(|| self.content()), || {
                    Arc::new(self.accel_spans_uncached())
                })
            }

            /// Each nonempty span's second-order bound (the max of the
            /// [`spline::QuotientPiece::sup_norm`] of its own
            /// [`spline::accel_pieces_by_span`] pieces), and the creases.
            /// Poison on every span where the statement refuses, as
            /// [`Self::accel_upper_bound`] is; a span with no pieces reads
            /// poison.
            fn accel_spans_uncached(&self) -> AccelSpans<T> {
                let points: Vec<[T; $dim]> = self.control.iter().map(|p| [$(p.$c),+]).collect();
                let values = self.knots.values();
                let by_span = spline::accel_pieces_by_span(&self.knots, &points, self.weights.values(), SPEED_PIECE_SPLITS);
                let entry = |i: usize, pieces: Vec<T>| SpanAccel {
                    span: i,
                    ends: (values[i], values[i + 1]),
                    bound: (pieces.iter().copied().reduce(Real::max))
                        .unwrap_or_else(|| T::from_f64(f64::NAN)),
                    pieces,
                    curvature: OnceLock::new(),
                };
                let spans = match by_span {
                    Some(spans) => (spans.iter())
                        .map(|(i, pieces)| {
                            entry(*i, pieces.iter().map(spline::QuotientPiece::sup_norm).collect())
                        })
                        .collect(),
                    None => self.nonempty_spans().map(|i| entry(i, Vec::new())).collect(),
                };
                AccelSpans {
                    spans,
                    creases: self.knots.crease_values(),
                }
            }

            /// **Whether this carrier is polynomial**: the one plain
            /// constant every weight is, or `None`
            /// ([`Weights::constant`]; [`spline::constant_weight`] says
            /// why `Some(c)` is the polynomial on [`Self::control`] for
            /// every `c`).
            pub fn constant_weight(&self) -> Option<f64> {
                self.weights.constant()
            }

            /// Whether the weights are not all one plain constant: the
            /// arm choice of [`Self::speed_lower_bound`] (its docs).
            fn is_rational(&self) -> bool {
                self.constant_weight().is_none()
            }

            /// [`Self::speed_lower_bound`]'s computation: once per curve
            /// outside a symbolic session, at every read inside one.
            fn speed_lower_bound_uncached(&self) -> geom_core::InfSpeed<T> {
                let poison = T::from_f64(f64::NAN);
                // Weights not all one plain constant ⇒ rational: the
                // convexity argument does not hold directly, and the
                // quotient-rule arm takes over. Equal plain constants
                // cancel out of every evaluation, leaving the polynomial
                // curve on the same net, which this arm's argument
                // covers; a weight that carries a derivative or a symbol
                // is no plain constant, whatever its value.
                if self.is_rational() {
                    return geom_core::InfSpeed::new(self.rational_speed_lower_bound());
                }
                let p = self.knots.degree();
                if p == 0 || self.control.len() < 2 {
                    return geom_core::InfSpeed::new(poison);
                }
                let knots = self.knots_f64_interim().knots();
                let held = self.knots.values();
                // Derivative coefficients, once for the curve, with
                // every knot difference checked POSITIVE on f64
                // structure (the totality clause above), so each is
                // finite arithmetic on finite structure.
                let Some(coeffs) = derivative_net(&self.control, knots, held, p, 0) else {
                    return geom_core::InfSpeed::new(poison);
                };
                // ---- Assembly 1: the global chord (the retired
                // original arm, verbatim — same direction, same fold
                // order, bit-identical where it was defined). ----
                let (Some(first), Some(last)) = (self.control.first(), self.control.last()) else {
                    return geom_core::InfSpeed::new(poison);
                };
                let global = {
                    let chord = *last - *first;
                    // A collapsed chord makes this 0/0 ⇒ poison ⇒ the
                    // assembly abstains at the join (the rational
                    // arm's chord treatment).
                    let d = chord.normalize();
                    let mut acc: Option<T> = None;
                    for q in &coeffs {
                        let v = d.dot(*q);
                        acc = Some(match acc {
                            None => v,
                            // `Real::min`/`max` are NaN-propagating
                            // (poison in, poison out) and total — no
                            // comparison here or below.
                            Some(m) => m.min(v),
                        });
                    }
                    acc.unwrap_or(poison)
                };
                // ---- Assembly 2: per-span chords (the M8-2 rational
                // template), fixed ascending span order (D9): the min
                // of `d_span·Qᵢ` over the ACTIVE coefficients
                // (`i ∈ span−p .. span`), folded over spans. ----
                let perspan = {
                    let mut acc: Option<T> = None;
                    for index in self.knots_f64_interim().first_span()..=self.knots_f64_interim().last_span() {
                        // Emptiness check and span validation are one step.
                        let Some(span) = self.knots_f64_interim().span(index) else {
                            continue;
                        };
                        // The window's base, subtracted once inside
                        // `Span` — the `span − p` that used to need a
                        // `checked_sub` here.
                        let (lo_i, span) = (span.first_control(), span.index());
                        // The remaining range miss is the one a `Span`
                        // cannot speak to: it bounds its window by the
                        // KNOT vector's control count, not by this
                        // curve's array. A mismatch poisons the WHOLE
                        // meter (early return), not just this assembly
                        // — a construction-invariant break fails loud
                        // (doc: "Poison", the stated asymmetry with
                        // chord-collapse abstention).
                        if span >= self.control.len() {
                            return geom_core::InfSpeed::new(poison);
                        }
                        let Some(active) = coeffs.get(lo_i..span) else {
                            return geom_core::InfSpeed::new(poison);
                        };
                        // The span's own control chord, as unit
                        // direction; collapse ⇒ 0/0 ⇒ this span
                        // poisons THIS assembly (which then abstains
                        // at the join — the other assembly still
                        // covers the same span soundly).
                        let (Some(a), Some(b)) =
                            (self.control.get(lo_i), self.control.get(span))
                        else {
                            return geom_core::InfSpeed::new(poison);
                        };
                        let chord = *b - *a;
                        let d = chord.normalize();
                        for q in active {
                            let v = d.dot(*q);
                            acc = Some(match acc {
                                None => v,
                                Some(m) => m.min(v),
                            });
                        }
                    }
                    acc.unwrap_or(poison)
                };
                let pieces = if p == 1 { poison } else { self.piece_floor(false) };
                // ---- The join (doc: "The join"). ----
                let joined = [global, perspan, pieces]
                    .into_iter()
                    .filter(|b| !b.is_poison())
                    .reduce(Real::max);
                geom_core::InfSpeed::new(joined.unwrap_or(poison))
            }

            /// The derivative's quotient pieces
            /// ([`geom_core::spline::speed_pieces`]) on
            /// [`SPEED_PIECE_SPLITS`] pieces per nonempty span: `C′`
            /// over one where `rational` is false (the weights all one
            /// plain constant), `N/W²` where it is true. `None` where
            /// the statement refuses: a zero degree or an index past the
            /// net.
            fn speed_pieces(&self, rational: bool) -> Option<Vec<spline::QuotientPiece<T, $dim>>> {
                #[cfg(any(test, feature = "test-support"))]
                self.nonempty_spans().for_each(|i| self.count_cut(i, rational));
                let points: Vec<[T; $dim]> = self.control.iter().map(|p| [$(p.$c),+]).collect();
                spline::speed_pieces(
                    &self.knots,
                    &points,
                    rational.then_some(self.weights.values()),
                    SPEED_PIECE_SPLITS,
                )
            }

            /// The piece reading of [`Self::speed_lower_bound`], one
            /// call on both arms: the min over the pieces of
            /// [`spline::QuotientPiece::inf_norm`], each piece's
            /// coefficient ratios projected on their numerator's sum.
            /// On a piece the quantity is a convex combination of its
            /// ratios (`geom_core::spline::derivative`'s module docs),
            /// so for the unit direction `d` of their sum
            /// `‖C′‖ ≥ minₖ d·aₖ/bₖ`, and the min over pieces and spans
            /// bounds the whole domain. At equal weights `bₖ = 1` and
            /// the ratios are the derivative's own Bernstein
            /// coefficients on the piece: a curve that sways across its
            /// control chords — a wavy loft's corner — has `Qᵢ`
            /// pointing back along every chord, while on a short piece
            /// the coefficients crowd around `C′` itself, so this
            /// reading answers wherever the speed stays clear of zero at
            /// the piece scale. Poison where a piece's numerator sums
            /// to zero or the statement refuses.
            ///
            /// Read off the curve's table of speeds, where `rational` is
            /// the arm it is cut on and no symbolic session is open.
            fn piece_floor(&self, rational: bool) -> T {
                let table = self.speed_spans();
                if table.rational == rational && !geom_core::sym::session_installed() {
                    return (table.cells.iter())
                        .map(|span| self.span_infs(span))
                        .collect::<Option<Vec<_>>>()
                        .and_then(|spans| {
                            spans.iter().flat_map(|infs| infs.iter().copied()).reduce(Real::min)
                        })
                        .unwrap_or_else(|| T::from_f64(f64::NAN));
                }
                self.speed_pieces(rational)
                    .and_then(|ps| ps.iter().map(spline::QuotientPiece::inf_norm).reduce(Real::min))
                    .unwrap_or_else(|| T::from_f64(f64::NAN))
            }

            /// The **rational arm** of [`Self::speed_lower_bound`]: a
            /// certified lower bound on `‖C′(t)‖` over the whole domain
            /// for a carrier whose weights are not all one plain constant,
            /// in m/param. It is [`Self::piece_floor`] on `N/W²` (the
            /// derivation lives there), behind the licence it needs.
            ///
            /// # Licence
            ///
            /// **Strictly positive weights**, checked here on `f64`
            /// structure (never on an evaluation scalar): without them
            /// neither the rational basis nor `w`'s own hull is a convex
            /// combination.
            ///
            /// # Poison (total, D4 ¶2)
            ///
            /// A zero degree, fewer than two control points, any
            /// non-positive or non-finite weight, and every abstention
            /// of the piece reading yield NaN: a knot vector with no
            /// nonempty span, and a piece whose numerator coefficients sum
            /// to zero. A bound is never fabricated.
            ///
            /// # Rounding posture
            ///
            /// At `f64` the reading runs in nearest rounding, like
            /// every other `Real`-generic bound in the kernel, and the
            /// `f64` reading is **not** a bound: its error grows with
            /// the weight ratio. **The `Interval` instantiation is the certified
            /// lane**: every coefficient it reads encloses the exact
            /// one, and `tests/curves/m5_pr7_speed_meter.rs`'s bracket
            /// row pins that the interval answer contains the `f64`
            /// one.
            ///
            /// # Conservatism
            ///
            /// The answer is a bound, not an estimate, and the gap can
            /// be wide. A curve that turns hard can refuse outright
            /// while its true speed is comfortably positive. Refusal is
            /// always sound and only ever a usability cost; the
            /// frontier row in `tests/curves/m5_pr7_speed_meter.rs`
            /// pins where it currently falls, and
            /// `tests/curves/swaying_corner_meter.rs` the reach on a
            /// swaying corner, so the schedule cannot be changed without
            /// the trade-off becoming visible.
            fn rational_speed_lower_bound(&self) -> T {
                let poison = T::from_f64(f64::NAN);
                let p = self.knots.degree();
                if p == 0 || self.control.len() < 2 {
                    return poison;
                }
                if !self.weights.values().iter().all(|w| w.structure_positive() && w.is_bounded()) {
                    return poison;
                }
                self.piece_floor(true)
            }

        }

        impl<T: Real> $Curve<T> {
            /// A certified sup-norm bound on `|C_self − C_other|` for
            /// two curves **sharing one knot vector** (same degree,
            /// same control count; weights may differ): the
            /// `net::removal_pass_bound` formula, which only uses
            /// that sharing — `(Cmax·Bw + Bwp)/w̃min` through partition
            /// of unity and the positive-weight convex hull. Poison
            /// (NaN) when the structures do not match — total, never
            /// a fabricated bound. Crate-internal: the fitting stack's
            /// deviation measurements (M5 PR 4) ride it.
            pub(crate) fn same_structure_deviation_bound(&self, other: &Self) -> T {
                if self.knots_f64_interim() != other.knots_f64_interim() || self.control.len() != other.control.len() {
                    return T::from_f64(f64::NAN);
                }
                net::removal_pass_bound(
                    (&self.control, self.weights.values()),
                    (&other.control, other.weights.values()),
                )
            }

        }

        impl<T: SpanLocate> $Curve<T> {
            /// Degree elevation (§5.5) by `raise` (≥ 1), via the Bézier
            /// route (`geom_core::spline::algebra::elevate_plan`):
            /// decompose, elevate each segment binomially, recompose
            /// with exact removals. Evaluation-invariant in ℝ.
            ///
            /// # Errors
            ///
            /// [`KnotAlgebraError`]: structure refusals, or
            /// [`KnotAlgebraError::WeightCollapse`] when floating point
            /// writes a weight out of the positive regime in any stage
            /// (the Bézier decomposition's insertions, the elevation's
            /// blends, the recomposition's removals); surfaced honestly.
            pub fn elevate_degree(&self, raise: usize) -> Result<Self, KnotAlgebraError> {
                let mut cur = self.clone();
                for _ in 0..raise {
                    let plans = spline::plan_inputs::elevate_plan(&cur.knots, &cur.weights)?;
                    cur = cur.apply_plans(&plans, &Self::inserted)?;
                }
                Ok(cur)
            }
        }

        impl<T: SpanLocate> $Curve<T> {
            /// The located-span walk every full evaluator IS: span
            /// selection through the sealed [`SpanLocate`] seam
            /// (per-instantiation semantics in
            /// `geom_core::spline::locate`), `door` on the first
            /// overlapped span, then for every further overlapped span
            /// `hull` of the running answer with `door` on that span —
            /// channel-independent hulls across spans for
            /// interval-natured scalars, a single call for the point
            /// scalars, whose locator names one span. One body, so the
            /// four doors below differ only in the per-span door they
            /// hand in and the per-channel hull of its answer.
            ///
            /// A poison `t` locates no span, and the walk answers
            /// `poison`: the door's own answer for a poison parameter.
            ///
            /// Empty spans (interior multiplicity) are skipped:
            /// `span_at` assigns every parameter — a repeated knot
            /// value included — to the nonempty span starting at it,
            /// which this loop's range always covers, so nothing is
            /// discarded (containment preserved); an empty span itself
            /// would only contribute poison (zero basis denominators).
            /// The emptiness check and the span's validation are the
            /// same operation.
            fn located_walk<R>(
                &self,
                t: T,
                door: impl Fn($Window<'_, T>, T) -> R,
                hull: impl Fn(R, R) -> R,
                poison: impl FnOnce() -> R,
            ) -> R {
                let Some((first, last)) = self.knots.locate(t) else {
                    return poison();
                };
                // `first` arrives already validated — the locator is
                // where span validity originates, so there is nothing to
                // re-check and no `expect` here.
                let mut acc = door(self.window_of(first), t);
                for s in (first.span().index() + 1)..=last.span().index() {
                    let Some(span) = self.knots.span(s) else { continue };
                    acc = hull(acc, door(self.window_of(span), t));
                }
                acc
            }

            /// The point the poison parameter `t` evaluates to:
            /// [`spline::poison_from`] in every coordinate.
            fn poison_point(t: T) -> $Point<T> {
                $Point::<T>::origin().map(|_| spline::poison_from(t))
            }

            /// The vector the poison parameter `t` evaluates to.
            fn poison_vector(t: T) -> $Vector<T> {
                $Vector::<T>::zero().map(|_| spline::poison_from(t))
            }

            /// The per-channel enclosure hull of two point answers.
            fn hull_point(acc: $Point<T>, q: $Point<T>) -> $Point<T> {
                $Point::new($(acc.$c.enclosure_hull(q.$c)),+)
            }

            /// The per-channel enclosure hull of two vector answers.
            fn hull_vector(acc: $Vector<T>, q: $Vector<T>) -> $Vector<T> {
                $Vector::new($(acc.$c.enclosure_hull(q.$c)),+)
            }

            /// The point at `t` — the located-span walk over the
            /// window's `eval_in_span`.
            pub fn eval(&self, t: T) -> $Point<T> {
                self.located_walk(
                    t,
                    |w, t| w.eval_in_span(t),
                    Self::hull_point,
                    || Self::poison_point(t),
                )
            }

            /// The first derivative at `t` — the located-span walk over
            /// the window's `deriv_in_span`; the `Dual` kink convention
            /// at knots is the seam's — the derivative of the program
            /// as evaluated.
            pub fn deriv(&self, t: T) -> $Vector<T> {
                self.located_walk(
                    t,
                    |w, t| w.deriv_in_span(t),
                    Self::hull_vector,
                    || Self::poison_vector(t),
                )
            }

            /// Point and first derivative at `t` from ONE span
            /// selection and one order-1 basis pass per overlapped span
            /// — the order-1 sibling of [`Self::ders`], for a consumer
            /// that wants a point and a tangent and would otherwise run
            /// [`Self::eval`] and [`Self::deriv`] as two located walks.
            /// The macro mints this door on `NurbsCurve2` too.
            ///
            /// Both halves are what their own evaluators answer, bit
            /// for bit, and the two halves rest on different grounds.
            /// The derivative IS `deriv_in_span`'s per span by
            /// construction (`deriv_in_span` is this door's derivative
            /// half, projected). The point is `eval_in_span`'s because
            /// `ders_basis_funs`'s order-0 row is `basis_funs`'s
            /// recursion (`geom_core::spline::basis`) — a second
            /// spelling of one recursion, pinned by rows rather than by
            /// construction — and `rational_corrections` at order 0 is
            /// `eval_in_span`'s division. Across overlapped spans the
            /// walk is the one every door runs, so each half's hull
            /// folds the same range in the same order as `eval` and
            /// `deriv` fold theirs.
            ///
            /// At `Dual` each half carries its own derivative channel,
            /// the derivative of the program as evaluated (the seam's
            /// kink convention at knots, as [`Self::deriv`]). At
            /// `Interval` the point box and the tangent box are hulled
            /// independently across the overlapped spans: each is its
            /// own evaluator's enclosure, and the pair is not a coupled
            /// jet (no box is a function of the other).
            ///
            /// The return is the tuple `ders1_in_span` and `ders` return
            /// — every consumer destructures it on the spot, and a named
            /// jet type would be a third spelling beside two tuples.
            pub fn ders1(&self, t: T) -> ($Point<T>, $Vector<T>) {
                self.located_walk(
                    t,
                    |w, t| w.ders1_in_span(t),
                    |(p, d1), (q, q1)| (Self::hull_point(p, q), Self::hull_vector(d1, q1)),
                    || (Self::poison_point(t), Self::poison_vector(t)),
                )
            }

            /// **[`Self::ders1`] from one side of `t`**: the point and
            /// first derivative of the nonempty span `t` lies in on
            /// `side`, evaluated at `t` through the span window's
            /// `ders1_in_span`. A reading from below belongs to the span
            /// `(uᵢ, uᵢ₊₁]` that holds it, one from above to
            /// `[uᵢ, uᵢ₊₁)`. At a knot where the curve is only `C⁰` (a
            /// crease) this is the one-sided derivative a reader standing
            /// in that span sees, where [`Self::ders1`] reads the span
            /// above for both sides.
            ///
            /// The spans are [`Self::ders1`]'s own ([`Knots::locate`],
            /// which breaks a tie at a knot toward the span starting
            /// there), with the nonempty span below added where `side`
            /// is below and `t`'s lower end is exactly the first located
            /// span's first knot: the members at that knot belong to the
            /// span below. A point `t` at that knot reads that span
            /// alone. Where `t` may lie in more than one span (an
            /// enclosure astride a knot), no one side holds every member,
            /// and the reading is the hull of every span's, which
            /// encloses each side's derivative. Carriers refuse a knot
            /// that is not a point ([`Self::new`]), so every knot is read
            /// as one. At a domain end read from outside it no span lies
            /// on that side, and the reading is the end span's.
            pub fn ders1_from(&self, t: T, side: crate::ParamSide) -> ($Point<T>, $Vector<T>) {
                let Some((first, last)) = self.knots.locate(t) else {
                    return self.ders1(t);
                };
                let (mut from, mut to) = (first.span().index(), last.span().index());
                let knot = self.knots.values()[from].point_value();
                let low_end = t.structure_ends().map(geom_core::Ends::pair).map(|(lo, _)| lo);
                if side == crate::ParamSide::Below && knot.is_some() && low_end == knot {
                    let kv = self.knots.structure();
                    if let Some(below) = (kv.first_span()..from).rev().find(|&j| self.span(j).is_some()) {
                        if t.point_value() == knot {
                            to = below;
                        }
                        from = below;
                    }
                }
                let mut read = (from..=to).filter_map(|j| self.span(j)).map(|w| w.ders1_in_span(t));
                let Some(first_read) = read.next() else {
                    return self.ders1(t);
                };
                read.fold(first_read, |(p, d1), (q, q1)| {
                    (Self::hull_point(p, q), Self::hull_vector(d1, q1))
                })
            }

            /// **The first derivative at `at`, read through the
            /// hodograph**: the same derivative as [`Self::ders1`]'s,
            /// evaluated as the derivative curve's own sum. The
            /// homogeneous net's differences `p·(Qᵢ₊₁ − Qᵢ)/(uᵢ₊ₚ₊₁ −
            /// uᵢ₊₁)`, `Qᵢ = wᵢPᵢ`, are summed against the degree `p − 1`
            /// basis on the same knots
            /// ([`spline::basis::basis_funs_to_degree_in`]); a rational
            /// curve takes `C′ = (A′ − W′·C)/W`
            /// (`rational_corrections` at order 1). The data's
            /// differences enter once. At an enclosure scalar of a point
            /// parameter that is narrower than the derivative
            /// recursion's, by how much depending on the curve: about 20×
            /// on the three polynomial cubic interpolants of the sweep
            /// rows it was built for, a median of 2.8× over 600 random
            /// curves of degree 1–5 (polynomial 3–5×, rational
            /// 1.1–1.3×), and wider than [`Self::ders1`]'s in 366 of
            /// 13940 components there, by up to 2.3×. `at` is read in
            /// the span [`Self::span_at`] locates (at a knot, the span
            /// starting there; outside the domain, the end span, whose
            /// polynomial extension it returns as [`Self::ders1`]
            /// does); only a NaN `at` poisons.
            pub fn derivative_at(&self, at: f64) -> $Vector<T> {
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: derivative_at's parameter, a point its caller states at f64 (a station's
                //   sample site, as `span_at`'s)
                let t = T::from_f64(at);
                let p = self.knots.degree();
                let Some(window) = self.span_at(at) else {
                    return Self::poison_vector(t);
                };
                if p == 0 {
                    return $Vector::<T>::zero();
                }
                let k = window.index();
                let Some(lower) =
                    spline::basis::basis_funs_to_degree_in(window.knot_span(), t, p - 1)
                else {
                    return Self::poison_vector(t);
                };
                let held = self.knots.values();
                let w = self.weights.values();
                let polynomial = self.constant_weight().is_some();
                let mut a1 = $Vector::<T>::zero();
                let mut w1 = T::zero();
                for (r, n) in lower.iter().enumerate() {
                    let i = k - p + r;
                    let (q0, q1) = (self.control[i], self.control[i + 1]);
                    let step = if polynomial {
                        spline::derivative_pair(q0, q1, held, p, i).map(|d| (d, T::zero()))
                    } else {
                        let lift = |q: $Point<T>, wi: T| $Vector::new($(q.$c * wi),+);
                        spline::derivative_pair(lift(q0, w[i]), lift(q1, w[i + 1]), held, p, i)
                            .zip(spline::derivative_pair(w[i], w[i + 1], held, p, i))
                    };
                    let Some((d, dw)) = step else {
                        return Self::poison_vector(t);
                    };
                    a1 = a1 + d * *n;
                    w1 = w1 + dw * *n;
                }
                if polynomial {
                    return a1;
                }
                // The point's homogeneous sums from the full basis, then
                // the one rational correction at order 1.
                let full = spline::basis::basis_funs_in(window.knot_span(), t);
                let base = window.first_control();
                let mut a0 = $Vector::<T>::zero();
                let mut w0 = T::zero();
                for (j, nj) in full.iter().enumerate() {
                    let cw = *nj * w[base + j];
                    let pt = self.control[base + j];
                    $(a0.$c = a0.$c + cw * pt.$c;)+
                    w0 = w0 + cw;
                }
                $Vector::new($(rational_corrections([a0.$c, a1.$c], [w0, w1])[1]),+)
            }

            /// Point, first and second derivative at `t` — the jet a
            /// consumer that wants more than one of them computes ONCE
            /// (the located-span walk over the window's `ders_in_span`;
            /// each component hulled channel-independently across the
            /// overlapped spans, so every component is exactly what
            /// its own evaluator answers).
            pub fn ders(&self, t: T) -> ($Point<T>, $Vector<T>, $Vector<T>) {
                self.located_walk(
                    t,
                    |w, t| w.ders_in_span(t),
                    |(p, d1, d2), (q, q1, q2)| {
                        (
                            Self::hull_point(p, q),
                            Self::hull_vector(d1, q1),
                            Self::hull_vector(d2, q2),
                        )
                    },
                    || {
                        (
                            Self::poison_point(t),
                            Self::poison_vector(t),
                            Self::poison_vector(t),
                        )
                    },
                )
            }

            /// The second derivative at `t` (contract as
            /// [`Self::deriv`]): the last component of [`Self::ders`].
            /// Per span, that pass computes nothing a second derivative
            /// does not consume; per CALL the point and first-derivative
            /// hulls across the overlapped spans are surplus to it — a
            /// parameter at a knot on an interval-natured scalar hulls
            /// two spans, so this projection pays two extra
            /// `enclosure_hull`s per channel there, and nowhere else.
            pub fn deriv2(&self, t: T) -> $Vector<T> {
                self.ders(t).2
            }
        }
    };
}

nurbs_curve!(NurbsCurve2, CurveWindow2, Point2, Vec2, 2, x, y);
nurbs_curve!(NurbsCurve3, CurveWindow3, Point3, Vec3, 3, x, y, z; memo spans);

/// The rational corrections through order `N − 1`, from one channel's
/// homogeneous accumulators `a[k] = A⁽ᵏ⁾` and the weight channel
/// `w[k] = w⁽ᵏ⁾` (The NURBS Book Eq. 4.8, Leibniz form):
/// `C⁽ᵏ⁾ = (A⁽ᵏ⁾ − Σᵢ₌ₖ..₁ C(k, i)·w⁽ⁱ⁾·C⁽ᵏ⁻ⁱ⁾) / w⁽⁰⁾`.
///
/// **The one spelling** of the correction every curve evaluator runs,
/// at whatever order it asked the basis for. Fixed association (D9):
/// the terms are subtracted in DESCENDING `i`, each formed as
/// `C⁽ᵏ⁻ⁱ⁾ · w⁽ⁱ⁾ · C(k, i)` in that order, and the binomial factor is
/// applied only when it is not `1` — so through order 2 this is, bit
/// for bit, `C = A⁰/w⁰`, `C′ = (A¹ − C·w¹)/w⁰`,
/// `C″ = (A² − C·w² − C′·w¹·2)/w⁰`. The binomials are `f64`
/// structure, exact for every order this is asked for.
fn rational_corrections<T: Real, const N: usize>(a: [T; N], w: [T; N]) -> [T; N] {
    let mut c = [T::zero(); N];
    for k in 0..N {
        let mut acc = a[k];
        for i in (1..=k).rev() {
            let term = c[k - i] * w[i];
            let binom = spline::pieces::binomial_rounded(k, i);
            acc = acc
                - if binom == 1.0 {
                    term
                } else {
                    // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a count held
                    //   as f64: a binomial coefficient
                    term * T::from_f64(binom)
                };
        }
        c[k] = acc / w[0];
    }
    c
}

impl<T: Real> NurbsCurve3<T> {
    /// The same curve run back, reflected through 0: `C′(t) = C(−t)` on
    /// `[−hi, −lo]`.
    ///
    /// The knots are [negated](Knots::negated) and the control points
    /// and weights reversed, so the map is total and exact at every
    /// scalar: negation does not round. Applied twice it gives the
    /// source, but for a `-0.0` knot, which comes back `+0.0`.
    ///
    /// The reflection that keeps the domain, `t ↦ lo + hi − t`, is not
    /// offered: `lo + hi − k` is not an `f64` for most knots
    /// (`1 − fl(1/3)`), and a curve on rounded knots is not this one run
    /// back. The seam certificate reads either relation
    /// ([`KnotVector::is_reflection_of`]).
    #[must_use]
    pub fn reversed(&self) -> Self {
        let n = self.control.len();
        Self::from_validated_parts(
            self.knots.negated(),
            self.control.iter().rev().copied().collect(),
            self.weights
                .selected((0..n).rev())
                .unwrap_or_else(|| unreachable!("a permutation of the net's own indices")),
        )
    }

    /// **The curve without its tangent, held with it**: its projection
    /// ([`geom_core::scalar_map::MapScalar::projected`]), made once per
    /// curve value outside a symbolic session, so what the projection
    /// remembers of itself lasts as long as the curve. It is a copy at
    /// every scalar: [`crate::Curve3::value_view`] reads it only where the
    /// scalar carries a tangent, and borrows the curve elsewhere.
    pub(crate) fn held_projection(&self) -> Arc<NurbsCurve3<T::Value>> {
        session_memo(
            &self.memo.projection,
            "projection",
            by_digest(|| self.content()),
            || Arc::new(geom_core::scalar_map::MapScalar::projected(self)),
        )
    }
}

/// Made once per curve value outside a symbolic session, so what the read
/// remembers of itself (its certified meters) lasts as long as the curve.
impl<T: Real> HoldsBrackets<T> for NurbsCurve3<T> {
    fn held_brackets(&self) -> HeldBrackets<NurbsCurve3<Interval>>
    where
        T: geom_core::CertifiedEnclosure,
    {
        session_memo(
            &self.memo.brackets,
            "brackets",
            by_digest(|| self.content()),
            || HeldBrackets::of(self),
        )
    }
}

impl<T: SpanLocate> NurbsCurve3<T> {
    /// **A bound on `|C(t) − M(t)|` over the whole domain**, read off the
    /// control points at their Greville abscissae
    /// ([`spline::linear_precision_hull`], whose module says what it
    /// promises of rounding at each scalar): proved at an enclosure, while
    /// at a point scalar it can fall a few ulps of the coordinates below
    /// the supremum it bounds. `None` for a rational curve
    /// ([`Self::constant_weight`]), which has no such bound.
    pub fn linear_precision_hull(&self, map: &spline::AffineMap<T>) -> Option<T> {
        spline::linear_precision_hull(&self.knots, &self.weights, &self.control, map)
    }

    /// **The curve over `[lo, hi]`, cut from its bits**: split at each end
    /// inside its domain ([`Self::split_at`], which keeps the parameter), so
    /// every reader of the piece reads only that. With it, the ends it was
    /// cut at.
    ///
    /// **An end a rounding off a knot is at that knot**: the curve between
    /// them is no longer than the rounding of the end's own coordinates and
    /// parameter ([`END_ROUNDINGS`]), so they are one point of it, and a cut
    /// between them would leave a span of no length, which no reader can
    /// meter. That length is [`Self::length_upper_bound`]'s: the speed at
    /// the end alone is zero at a cusp, however far the knot. An end meets a
    /// knot so wherever the point it was computed from is one the curve was
    /// built at: an open conic is halved at its vertex, and a cone's seam
    /// can cross it there.
    ///
    /// `None` where an end is no point, or the split refuses.
    #[must_use]
    pub fn cut_to(&self, (lo, hi): (T, T)) -> Option<(Self, (T, T))> {
        let (d0, d1) = self.knots.domain();
        let (e0, e1) = (d0.point_value()?, d1.point_value()?);
        let knots: Vec<(T, f64)> = (self.knots.breakpoints())
            .map(|k| Some((k, k.point_value()?)))
            .collect::<Option<_>>()?;
        // The end, moved onto the knot it is a rounding off, its derivative
        // kept, and its value.
        let at = |end: T| -> Option<(T, f64)> {
            let value = end.point_value()?;
            let (knot, near) = (knots.iter().copied())
                .min_by(|(_, x), (_, y)| (x - value).abs().total_cmp(&(y - value).abs()))?;
            let speed = self.deriv(end).norm().point_value()?;
            let coordinates = (self.eval(end) - Point3::origin()).norm().point_value()?;
            // bare-rounding: re-pose — which knot an end is, read off the end's own rounding, owed
            // the end's own statement of the knot it stands on.
            let rounding = END_ROUNDINGS
                * geom_core::running::UNIT_ROUNDOFF
                * (coordinates + speed * value.abs());
            // The speed first: it is read already, and rules out nearly every end.
            let one_point = speed * (near - value).abs() <= rounding
                && self.length_upper_bound(knot, end).point_value()? <= rounding;
            Some(if one_point {
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                // place: the shift onto the knot, of two f64 parameters.
                (end + T::from_f64(near - value), near)
            } else {
                (end, value)
            })
        };
        let ((lo, a), (hi, b)) = (at(lo)?, at(hi)?);
        let mut piece = self.clone();
        if a > e0 {
            piece = piece.split_at(a).ok()?.1;
        }
        if b < e1 {
            piece = piece.split_at(b).ok()?.0;
        }
        Some((piece, (lo, hi)))
    }

    /// **A bound from above on `‖C′‖` over each piece of each knot span,
    /// ascending, proved at every scalar**: [`Self::span_speed_upper_bounds`]
    /// at `Interval`, before it keeps a span's greatest alone, on the
    /// ends of the curve's own numbers
    /// ([`geom_core::scalar_map::Reads::structure_brackets`]). In
    /// round-to-nearest the same expressions bound nothing, since their
    /// error grows with the spread of the weights. `None` where a number of
    /// the curve does not certify, or a span has no finite bound.
    ///
    /// Read on the curve's own brackets where it holds them
    /// ([`HoldsBrackets::held_brackets`]), whose ends are the same: a span
    /// whose speed was bounded there is not cut again. Brackets first asked
    /// for after this cut their own.
    pub(crate) fn proved_speeds(&self) -> Option<Arc<[PieceSpeed]>> {
        session_memo(
            &self.memo.proved_speeds,
            "proved_speeds",
            by_digest(|| self.content()),
            || {
                use geom_core::scalar_map::Reads as _;
                let brackets = self.memo.brackets.get().map(Held::read);
                let c = match brackets.and_then(HeldBrackets::whole) {
                    Some(whole) => Arc::clone(whole),
                    None => Arc::new(self.structure_brackets()?),
                };
                let held = c.knots.values();
                let mut pieces = Vec::new();
                for span in c.speed_spans().cells.iter() {
                    let (a, b) = (held[span.0], held[span.0 + 1]);
                    let (lo, hi) = (a.structure_ends()?.lo(), b.structure_ends()?.hi());
                    let sups = c.span_sups(span)?;
                    for (j, sup) in sups.iter().enumerate() {
                        let at = |j| Interval::station(a, b, j, sups.len()).structure_ends();
                        let sup = sup.structure_ends()?.hi();
                        // Held within the span's own ends, so that the pieces
                        // ascend from one span to the next.
                        pieces.push(sup.is_finite().then_some(PieceSpeed {
                            ends: (at(j)?.lo().max(lo), at(j + 1)?.hi().min(hi)),
                            sup,
                        })?);
                    }
                }
                Some(pieces.into())
            },
        )
    }

    /// **A bound from below on `‖C′‖` over `run`**
    /// ([`crate::carrier_speed::speed_inf_between`]'s on a spline): the
    /// least over the pieces of the spans the run is not proved clear of,
    /// or the whole curve's ([`Self::speed_lower_bound`]) where that is
    /// higher, where a piece states none, and for a run proved clear of
    /// every span. (Past an end no bound holds, this or the whole curve's:
    /// a curve is evaluated there by its end span's own quotient.)
    pub(crate) fn speed_lower_bound_over(&self, run: (T, T)) -> T {
        let whole = self.speed_lower_bound().get();
        let held = self.knots.values();
        let cells = &self.speed_spans().cells;
        let own = (spans_met(cells, |(i, _)| (held[*i], held[*i + 1]), run).iter())
            .map(|span| self.span_infs(span)?.iter().copied().reduce(Real::min))
            .reduce(|x, y| Some(x?.min(y?)));
        match own.flatten() {
            Some(own) if whole.is_poison() => own,
            Some(own) if !own.is_poison() => own.max(whole),
            _ => whole,
        }
    }

    /// [`Self::speed_lower_bound_over`]'s twin above: the greatest of the
    /// bounds over the spans the run is not proved clear of
    /// (`span_sups`), and no other span read; the whole curve's for a run
    /// proved clear of them all.
    pub(crate) fn speed_upper_bound_over(&self, run: (T, T)) -> T {
        let held = self.knots.values();
        let cells = &self.speed_spans().cells;
        (spans_met(cells, |(i, _)| (held[*i], held[*i + 1]), run).iter())
            .map(|span| self.span_sups(span)?.iter().copied().reduce(Real::max))
            .reduce(|x, y| Some(x?.max(y?)))
            .flatten()
            .unwrap_or_else(|| self.speed_upper_bound().get())
    }

    /// **A bound on the curvature over `run`, or over the whole curve**.
    /// The curvature `‖C′ × C″‖/‖C′‖³` is at most `‖C″‖/‖C′‖²`, so on a
    /// piece it is at most the piece's bound on `‖C″‖` over the square of
    /// its floor on `‖C′‖`, and over a run at most the greatest over the
    /// spans it meets ([`Self::span_curvature`]). A fast stretch is then
    /// not read against a slow one elsewhere: a long rational arc whose
    /// speed runs over a factor `q` is overstated by `q²` when it is.
    ///
    /// Never more than the quotient of the run's own two bounds
    /// ([`Self::accel_upper_bound_over`],
    /// [`Self::speed_lower_bound_over`]), which is the reading where a
    /// piece states no floor, and infinite where the run may hold a
    /// crease. A floor not above zero is read as zero, so it bounds
    /// nothing finite.
    pub(crate) fn curvature_upper_bound(&self, run: Option<(T, T)>) -> T {
        let accel = match run {
            None => self.accel_upper_bound(),
            Some(run) => self.accel_upper_bound_over(run),
        };
        let table = self.accel_spans();
        let spans = match run {
            None => &table.spans[..],
            Some(run) => spans_met(&table.spans, |s| s.ends, run),
        };
        let over = |floor: T| accel / floor.max(T::zero()).powi(2);
        let whole = over(self.speed_lower_bound().get());
        match (spans.iter().map(|s| self.span_curvature(s))).reduce(Real::max) {
            // Under the quotient of the run's own floor already, as each
            // of its pieces is, so the whole curve's floor is what is left.
            Some(bound) if geom_core::is_finite_length(accel) && !bound.is_poison() => {
                // That quotient says nothing where the whole curve states no
                // floor, or none above zero for a run that has no bend.
                if whole.is_poison() {
                    bound
                } else {
                    bound.min(whole)
                }
            }
            _ => run.map_or(whole, |run| over(self.speed_lower_bound_over(run))),
        }
    }

    /// The greatest over a span's pieces of the piece's bound on `‖C″‖`
    /// over the square of its floor on `‖C′‖`, the two orders cut into one
    /// schedule of pieces ([`SPEED_PIECE_SPLITS`]). Held with the span's
    /// second-order bounds on their terms; poison where either order's
    /// statement refuses.
    fn span_curvature(&self, accel: &SpanAccel<T>) -> T {
        let of = |to: &mut Content| {
            to.write_u128(self.content());
            to.word(accel.span as u64);
        };
        session_memo(&accel.curvature, "curvature", of, || {
            let cells = &self.speed_spans().cells;
            (cells.binary_search_by_key(&accel.span, |(i, _)| *i).ok())
                .and_then(|at| self.span_infs(&cells[at]))
                .filter(|infs| infs.len() == accel.pieces.len())
                .and_then(|infs| {
                    (accel.pieces.iter().zip(infs.iter()))
                        .map(|(&a, v)| a / v.max(T::zero()).powi(2))
                        .reduce(Real::max)
                })
                .unwrap_or_else(|| T::from_f64(f64::NAN))
        })
    }

    /// **The curve's rounding scale, held with it**: `read`'s answer,
    /// asked once per curve value outside a symbolic session. The caller
    /// owes a `read` that is a function of this curve alone: the one
    /// caller reads its cover over its whole domain
    /// ([`crate::one_foot::with_reads`]).
    pub(crate) fn held_scale(&self, read: impl FnOnce() -> f64) -> f64 {
        session_memo(
            &self.memo.scale,
            "scale",
            by_digest(|| self.content()),
            read,
        )
    }
}

impl<T: geom_core::CertifiedBounds> NurbsCurve3<T> {
    /// The control coordinates lifted to enclosure points — the data-in
    /// shape of `geom_core::spline::compose`: channel `d`, point `i`,
    /// as `[x, y, z]` channels of certification enclosures. Pair with
    /// [`Self::knots_f64_interim`] and [`Self::certified_weights`] to build a `CurveCertData`
    /// for composite bounds. The bracket seam this reads the net
    /// through is the shared one (`net::certified_coords`).
    pub fn certified_coords(&self) -> Vec<Vec<Interval>> {
        net::certified_coords(&self.control)
    }

    /// The weights as certification enclosures, beside
    /// [`Self::certified_coords`].
    pub fn certified_weights(&self) -> Vec<Interval> {
        net::certified_weights(self.weights.values())
    }
}

impl NurbsCurve3<Interval> {
    /// **The same edge, remembering what it restricts**: each range's
    /// [`Self::span_enclosure`] and [`Self::span_deriv`], and its cover's
    /// nearest ([`crate::Curve3::nearest_over`]), is computed on its first
    /// read and served from then on, to this value and its
    /// clones, keyed by the range's exact bits.
    ///
    /// **It also keeps what nobody asked for by name**: a knot span that lies
    /// whole in a longer range is kept under its own two knots, once for its
    /// enclosure and once for its derivative, so a table holds at most an
    /// entry a span beside the ranges asked.
    ///
    /// **What the caller owes**, as [`crate::NurbsSurface::with_rect_memo`]:
    /// the memo is never trimmed, so call this only on an edge owned by
    /// one question and dropped with it. Nothing here enforces that.
    #[must_use]
    pub fn with_span_memo(&self) -> Self {
        Self {
            spans: Some(Arc::default()),
            ..self.clone()
        }
    }

    /// How many readings the memo holds, its whole spans' among them, or
    /// `None` where this edge keeps none ([`Self::with_span_memo`]).
    pub fn memo_entries(&self) -> Option<usize> {
        self.spans
            .as_deref()
            .map(|m| m.enclosures.len() + m.derivs.len() + m.covers.len())
    }

    /// **The curve over the parameter range `lo..hi`**, enclosed: the
    /// hull of the dehomogenized control points of each knot span's
    /// piece restricted to the range, which narrows with the range.
    /// [`Self::eval`] at a wide interval runs the basis recurrence on it
    /// instead and can enclose a span by the whole line.
    ///
    /// `None` as [`Self::span_deriv`].
    pub fn span_enclosure(&self, lo: f64, hi: f64) -> Option<Point3<Interval>> {
        kept(
            self.spans.as_deref(),
            |m| &m.enclosures,
            ("span_enclosure", || self.content()),
            [lo.to_bits(), hi.to_bits()],
            || self.read_span_enclosure(lo, hi),
        )
    }

    /// `read`'s cover of this edge over `window`, through the memo where
    /// the edge keeps one ([`Self::with_span_memo`]).
    pub(crate) fn held_cover(
        &self,
        window: ParamWindow<Interval>,
        read: impl FnOnce() -> Pieced<Interval>,
    ) -> Arc<Pieced<Interval>> {
        // Certification is in the key, so an uncertified window is never
        // served a certified one's cover. The certified levels are not: a
        // cover's reading asks no level.
        let key = |x: Interval| -> EndKey {
            #[expect(
                clippy::disallowed_methods,
                reason = "carried: a key, which says beside the ends whether they certify"
            )]
            let ends = x.unasked_ends();
            let (lo, hi) = ends.unwrap_or((f64::NAN, f64::NAN));
            (lo.to_bits(), hi.to_bits(), x.is_certified())
        };
        kept(
            self.spans.as_deref(),
            |m| &m.covers,
            ("cover", || self.content()),
            [window.lo, window.hi].map(key),
            || Arc::new(read()),
        )
    }

    fn read_span_enclosure(&self, lo: f64, hi: f64) -> Option<Point3<Interval>> {
        self.over_spans(
            (lo, hi),
            ("span_enclosure", |m| &m.enclosures),
            |piece| {
                let net = piece.net(Point3::origin())?;
                net.into_iter()
                    .map(|[x, y, z, w]| Point3::new(x / w, y / w, z / w))
                    .reduce(Self::hull_point)
            },
            Self::hull_point,
        )
    }

    /// **The first derivative over the parameter range `lo..hi`**,
    /// enclosed: `C′(t)` at every `t` in it.
    ///
    /// On each knot span the range meets, the homogeneous coordinates
    /// about a point of the piece, `(w·(P − c), w)`, and their derivative
    /// are restricted to the meet — the Bernstein coefficients of exactly
    /// that piece, the derivative's read off the blossom across the span's
    /// own knots ([`geom_core::spline::SpanRow::restrict_derivative`]) —
    /// and `C′` follows by the quotient rule over their hulls
    /// ([`net::rational_slope`]) with every restricted weight certified
    /// positive. `c` is each piece's own middle, so the width shrinks with
    /// the range and does not move with the curve. [`Self::deriv`] at a
    /// wide interval runs the basis recurrence on it instead and can
    /// enclose a span's derivative by the whole line.
    ///
    /// `None` for a range with no extent, one past the domain, a
    /// restriction the blossom door refuses, a weight not certified
    /// positive, and a piece whose middle evaluates to poison.
    pub fn span_deriv(&self, lo: f64, hi: f64) -> Option<Vec3<Interval>> {
        kept(
            self.spans.as_deref(),
            |m| &m.derivs,
            ("span_deriv", || self.content()),
            [lo.to_bits(), hi.to_bits()],
            || self.read_span_deriv(lo, hi),
        )
    }

    fn read_span_deriv(&self, lo: f64, hi: f64) -> Option<Vec3<Interval>> {
        let fold = |net: Vec<[Interval; 4]>| {
            net.into_iter()
                .reduce(|x, y| [0, 1, 2, 3].map(|c| x[c].enclosure_hull(y[c])))
        };
        self.over_spans(
            (lo, hi),
            ("span_deriv", |m| &m.derivs),
            |piece| {
                let (a, b) = piece.over;
                let m = geom_core::mid_param(a, b);
                let about = net::cell_origin(self.eval(Interval::from_bounds(m, m)))?;
                let (net, slope) = piece.net_and_slope(about)?;
                net::rational_slope(fold(net)?, fold(slope)?)
            },
            Self::hull_vector,
        )
    }

    /// The `hull` of `read` on each knot span's piece of `lo..hi`.
    ///
    /// **With a memo, a whole span inside a longer range is read once**, kept
    /// in `table` under its own two knots, which is where the span asked for
    /// itself is kept: the piece is the same, so the reading is, and `what`
    /// is that reading's name.
    ///
    /// `None` for a range with no extent or past the domain, and where
    /// `read` has none for a piece.
    fn over_spans<V: Clone>(
        &self,
        (lo, hi): (f64, f64),
        (what, table): (
            &'static str,
            impl Fn(&SpanMemo) -> &Table<[u64; 2], Option<V>>,
        ),
        read: impl Fn(&SpanPiece<'_>) -> Option<V>,
        hull: impl Fn(V, V) -> V,
    ) -> Option<V> {
        use geom_core::Bounds as _;
        let (start, end) = self.domain();
        if !(lo < hi && start <= lo && hi <= end) {
            return None;
        }
        let (s0, s1) = self.knot_values().locate(Interval::from_bounds(lo, hi))?;
        let values = self.knot_values().values();
        let mut acc = None;
        for index in s0.span().index()..=s1.span().index() {
            let Some(window) = self.span(index) else {
                continue;
            };
            // The knot ends only clip: the restriction re-admits `a` and
            // `b` to the span's own knots (`blossom`'s `admit`) and
            // refuses one outside it.
            let (k0, k1) = (
                values.get(index)?.ends()?.lo(),
                values.get(index + 1)?.ends()?.hi(),
            );
            let (a, b) = (lo.max(k0), hi.min(k1));
            if a.total_cmp(&b).is_ge() {
                continue;
            }
            let piece = SpanPiece {
                curve: self,
                window,
                over: (a, b),
            };
            // The range that is one span is kept by the caller.
            let whole = lo <= k0 && k1 <= hi && (lo, hi) != (k0, k1);
            let memo = self.spans.as_deref().filter(|_| whole);
            let got = kept(
                memo,
                &table,
                (what, || self.content()),
                [a.to_bits(), b.to_bits()],
                || read(&piece),
            )?;
            acc = Some(match acc {
                None => got,
                Some(acc) => hull(acc, got),
            });
        }
        acc
    }
}

/// **A knot span's piece of a curve over a range inside the span**, as
/// homogeneous Bernstein nets about a point ([`net::homogeneous_about`]).
/// `None` for a restriction the blossom door refuses.
struct SpanPiece<'c> {
    curve: &'c NurbsCurve3<Interval>,
    window: CurveWindow3<'c, Interval>,
    over: (f64, f64),
}

impl SpanPiece<'_> {
    /// The piece's net about `origin`, every weight certified positive;
    /// `None` where one is not.
    fn net(&self, origin: Point3<f64>) -> Option<Vec<[Interval; 4]>> {
        let rows = self.rows(origin);
        let channels = self.channels(&rows)?;
        weighed(points(channels.restrict(self.ends()).ok()?))
    }

    /// [`Self::net`], and its derivative's
    /// ([`geom_core::spline::SpanChannels::restrict_with_derivative`]).
    #[allow(clippy::type_complexity)]
    fn net_and_slope(
        &self,
        origin: Point3<f64>,
    ) -> Option<(Vec<[Interval; 4]>, Vec<[Interval; 4]>)> {
        let rows = self.rows(origin);
        let channels = self.channels(&rows)?;
        let (net, slope) = channels.restrict_with_derivative(self.ends()).ok()?;
        Some((weighed(points(net))?, points(slope)))
    }

    /// The whole span's net about `origin`, channel by channel.
    fn rows(&self, origin: Point3<f64>) -> [Vec<Interval>; 4] {
        let mut rows = [const { Vec::new() }; 4];
        for i in self.window.window() {
            let (weight, control) = (self.curve.held_weights()[i], self.curve.control()[i]);
            for (row, x) in rows
                .iter_mut()
                .zip(net::homogeneous_about(weight, control, origin))
            {
                row.push(x);
            }
        }
        rows
    }

    fn channels<'r>(&'r self, rows: &'r [Vec<Interval>; 4]) -> Option<SpanChannels<'r, 4>> {
        (self.window.span()).with_channels(rows.each_ref().map(Vec::as_slice))
    }

    fn ends(&self) -> (Interval, Interval) {
        let at = |x: f64| Interval::from_bounds(x, x);
        (at(self.over.0), at(self.over.1))
    }
}

/// A net's points of its four channels.
fn points([x, y, z, w]: [Vec<Interval>; 4]) -> Vec<[Interval; 4]> {
    let xyz = x.into_iter().zip(y).zip(z);
    xyz.zip(w).map(|(((x, y), z), w)| [x, y, z, w]).collect()
}

/// `net` where every weight of it is certified positive.
fn weighed(net: Vec<[Interval; 4]>) -> Option<Vec<[Interval; 4]>> {
    net.iter()
        .all(|h| certainly_positive(&[h[3]]))
        .then_some(net)
}

/// **A curve's first three derivatives over any parameter range**, each
/// enclosed, read from rows derived once a span ([`Self::over`]).
///
/// [`NurbsCurve3::span_deriv`] reads one range at the first order; a reader
/// of many ranges at three orders reads them here. A span's homogeneous
/// Bernstein net, about a point of the span, and the nets of its first three
/// derivatives are formed on the span whole, each past the first by
/// differencing the one below over the span, so a range a few ulps wide is
/// as tight as the span. A range's nets are cut from them by de Casteljau,
/// and `C′`, `C″` and `C‴` follow from the hulls by the evaluators' own
/// quotient recursion.
#[derive(Debug)]
pub struct SpanDers {
    curve: NurbsCurve3<Interval>,
    /// Each nonempty knot span's rows, by its index, formed when first read.
    spans: BTreeMap<usize, SpanNets>,
}

/// The nets of a span's piece and its first three derivatives, `[x, y, z, w]`
/// homogeneous, on the whole span; a net with no controls is zero.
#[derive(Clone, Debug)]
struct SpanNets {
    over: (f64, f64),
    nets: [Vec<[Interval; 4]>; 4],
}

impl SpanDers {
    /// The reader of `curve`.
    #[must_use]
    pub fn of(curve: NurbsCurve3<Interval>) -> Self {
        Self {
            curve,
            spans: BTreeMap::new(),
        }
    }

    /// `C′(t)`, `C″(t)` and `C‴(t)` at every `t` of `lo..hi`, and at a knot
    /// each one-sided value the range holds.
    ///
    /// `None` for a range with no extent or past the domain, a span the
    /// blossom door refuses, and a weight not certified positive.
    pub fn over(&mut self, lo: f64, hi: f64) -> Option<[Vec3<Interval>; 3]> {
        let (start, end) = self.curve.domain();
        if !(lo < hi && start <= lo && hi <= end) {
            return None;
        }
        let range = Interval::from_bounds(lo, hi);
        let (first, last) = self.curve.knot_values().locate(range)?;
        let (first, last) = (first.span().index(), last.span().index());
        let mut acc: Option<[Vec3<Interval>; 3]> = None;
        for index in first..=last {
            if self.curve.span(index).is_none() {
                continue;
            }
            if !self.spans.contains_key(&index) {
                let nets = SpanNets::of(&self.curve, index)?;
                self.spans.insert(index, nets);
            }
            let nets = self.spans.get(&index)?;
            let (a, b) = (lo.max(nets.over.0), hi.min(nets.over.1));
            if a.total_cmp(&b).is_ge() {
                continue;
            }
            let piece = nets.ders((a, b))?;
            acc = Some(acc.map_or(piece, |held| {
                core::array::from_fn(|k| {
                    Vec3::new(
                        held[k].x.enclosure_hull(piece[k].x),
                        held[k].y.enclosure_hull(piece[k].y),
                        held[k].z.enclosure_hull(piece[k].z),
                    )
                })
            }));
        }
        acc
    }
}

impl SpanNets {
    fn of(curve: &NurbsCurve3<Interval>, index: usize) -> Option<Self> {
        use geom_core::Bounds as _;
        let win = curve.span(index)?;
        let values = curve.knot_values().values();
        let (from, to) = (*values.get(index)?, *values.get(index + 1)?);
        let over = (from.ends()?.lo(), to.ends()?.hi());
        let m = geom_core::mid_param(over.0, over.1);
        let origin = net::cell_origin(curve.eval(Interval::from_bounds(m, m)))?;
        let p = win.degree();
        let mut nets: [Vec<[Interval; 4]>; 4] =
            core::array::from_fn(|k| vec![[Interval::zero(); 4]; (p + 1).saturating_sub(k)]);
        for c in 0..4 {
            let row: Vec<Interval> = win
                .window()
                .map(|i| {
                    net::homogeneous_about(curve.held_weights()[i], curve.control()[i], origin)[c]
                })
                .collect();
            let row = win.span().with_window(&row)?;
            let mut derived = row.restrict((from, to)).ok()?;
            for (k, net) in nets.iter_mut().enumerate() {
                derived = match k {
                    0 => derived,
                    1 => row.restrict_derivative((from, to)).ok()?,
                    _ => {
                        let rate = Interval::integer(derived.len().saturating_sub(1)) / (to - from);
                        derived.windows(2).map(|w| (w[1] - w[0]) * rate).collect()
                    }
                };
                for (slot, &x) in net.iter_mut().zip(&derived) {
                    slot[c] = x;
                }
            }
        }
        Some(Self { over, nets })
    }

    /// The three derivatives over `[a, b]`, a part of the span.
    fn ders(&self, (a, b): (f64, f64)) -> Option<[Vec3<Interval>; 3]> {
        let at = |x: f64| Interval::from_bounds(x, x);
        let (from, to) = (at(self.over.0), at(self.over.1));
        let upto = (at(b) - from) / (to - from);
        let past = (at(a) - from) / (at(b) - from);
        let mut nets = self.nets.clone();
        for net in &mut nets {
            // The part below `b`, then the part of that past `a`.
            if b < self.over.1 {
                keep_below(net, upto);
            }
            if a > self.over.0 {
                net.reverse();
                keep_below(net, Interval::one() - past);
                net.reverse();
            }
        }
        // About a point of the part, so the hulls are the part's own size.
        let [first, .., last] = nets[0][..] else {
            return self.constant();
        };
        let mid = |c: usize| {
            let end = |h: [Interval; 4]| geom_core::interval::middle_of(h[c] / h[3]);
            geom_core::mid_param(end(first), end(last))
        };
        let about = [mid(0), mid(1), mid(2)].map(at);
        let rows = nets.map(|net| {
            net.into_iter()
                .map(|h| {
                    let on = |c: usize| h[c] - about[c] * h[3];
                    [on(0), on(1), on(2), h[3]]
                })
                .reduce(|x, y| [0, 1, 2, 3].map(|c| x[c].enclosure_hull(y[c])))
                .unwrap_or([Interval::zero(); 4])
        });
        let weight = rows.map(|row| row[3]);
        if !certainly_positive(&weight[..1]) {
            return None;
        }
        let channel = |c: usize| rational_corrections(rows.map(|row| row[c]), weight);
        let (x, y, z) = (channel(0), channel(1), channel(2));
        Some([1, 2, 3].map(|k| Vec3::new(x[k], y[k], z[k])))
    }

    /// A degree-zero piece's: it stands still.
    fn constant(&self) -> Option<[Vec3<Interval>; 3]> {
        certainly_positive(&[self.nets[0].first()?[3]]).then_some([Vec3::zero(); 3])
    }
}

/// The Bernstein net of the part below the share `at` of the stretch `net`
/// is on, by de Casteljau.
fn keep_below(net: &mut [[Interval; 4]], at: Interval) {
    for level in 1..net.len() {
        for k in (level..net.len()).rev() {
            net[k] = [0, 1, 2, 3].map(|c| net[k - 1][c] + (net[k][c] - net[k - 1][c]) * at);
        }
    }
}

impl<T: geom_core::CertifiedBounds> NurbsCurve2<T> {
    /// [`NurbsCurve3::certified_coords`] at two channels: `[x, y]` channels
    /// of certification enclosures, through the same bracket seam and the same
    /// body.
    pub fn certified_coords(&self) -> Vec<Vec<Interval>> {
        net::certified_coords(&self.control)
    }

    /// The weights as certification enclosures, beside
    /// [`Self::certified_coords`].
    pub fn certified_weights(&self) -> Vec<Interval> {
        net::certified_weights(self.weights.values())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::NurbsCurve3;
    use geom_core::lift::HoldsBrackets as _;
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Dual, Point3, Real, Sym};
    use test_utils::fuzz;

    /// A cubic whose net sways `±2` across its axis, at `f64`.
    fn swaying() -> NurbsCurve3<f64> {
        let control = [-2.0, 2.0, -2.0, 2.0, -2.0]
            .into_iter()
            .zip(0..)
            .map(|(x, z)| Point3::new(x, 0.0, f64::from(z)))
            .collect();
        let knots =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0], 3).unwrap();
        NurbsCurve3::new(knots, control, vec![1.0; 5]).unwrap()
    }

    /// **A carrier holds a weight wider than a point (C6), once its sign is
    /// certified**: the curve's door and the surface's hold `[0.5, 2]` as it
    /// is, no number standing for it, and refuse `[−0.5, 2]`, positive for
    /// some members alone, as undecided at its index. A point weight builds,
    /// and is a number. Red where the door refuses a wide weight, holds a
    /// member of it, or holds one whose sign is open.
    #[test]
    fn a_carrier_door_holds_a_weight_wider_than_a_point_once_its_sign_is_certified() {
        use crate::surfaces::NurbsSurface;
        use geom_core::Interval;
        use geom_core::spline::SplineError;
        use geom_core::test_support::RawEnds as _;
        let pt = Interval::from_f64;
        let knots = |n: usize| {
            let mut k = vec![0.0, 0.0];
            k.extend((1..n - 1).map(|i| f64::from(u32::try_from(i).unwrap())));
            k.extend([f64::from(u32::try_from(n - 1).unwrap()); 2]);
            Knots::fixture_at(
                &Knots::from(KnotVector::clamped(k, 1).unwrap()),
                Interval::from_f64,
            )
        };
        let net = |n: usize| -> Vec<Point3<Interval>> {
            (0..n)
                .map(|i| Point3::new(pt(f64::from(u32::try_from(i).unwrap())), pt(0.0), pt(0.0)))
                .collect()
        };
        let curve = |w: Interval| {
            NurbsCurve3::new(knots(3), net(3), vec![pt(1.0), w, pt(1.0)])
                .map(|c| (c.held_weights()[1], c.point_weights().is_some()))
        };
        let surface = |w: Interval| {
            let mut ws = vec![pt(1.0); 9];
            ws[4] = w;
            NurbsSurface::new(knots(3), knots(3), net(9), ws)
                .map(|s| (s.held_weights()[4], s.point_weights().is_some()))
        };
        for (door, got) in [
            ("curve", curve(Interval::from_bounds(0.5, 2.0))),
            ("surface", surface(Interval::from_bounds(0.5, 2.0))),
        ] {
            let (held, numbers) = got.unwrap_or_else(|e| panic!("{door}: a wide weight: {e:?}"));
            assert_eq!((held.lo(), held.hi(), numbers), (0.5, 2.0, false), "{door}");
        }
        for (door, at, got) in [
            ("curve", 1, curve(Interval::from_bounds(-0.5, 2.0))),
            ("surface", 4, surface(Interval::from_bounds(-0.5, 2.0))),
        ] {
            match got {
                Err(SplineError::WeightSignUndecided { index, .. }) => {
                    assert_eq!(index, at, "{door}")
                }
                other => panic!("{door}: a straddling weight: {other:?}"),
            }
        }
        for (door, got) in [("curve", curve(pt(2.0))), ("surface", surface(pt(2.0)))] {
            assert!(
                got.unwrap().1,
                "{door}: a point weight builds, and is a number"
            );
        }
    }

    /// **A carrier's breakpoints are points (C6 S1).** The held knots
    /// take a breakpoint wider than a point, but a curve or surface
    /// reads its knots through their `f64` vector, so each door that
    /// makes a carrier's knots refuses one typed, at its run: the
    /// curve's `new`, its `on_domain` (a breakpoint a third of the way
    /// along maps through `1/3`, which rounds outward at `Interval`;
    /// one halfway maps exactly), and the surface's `new` in
    /// either direction. The point carriers beside each build.
    #[test]
    fn a_carrier_door_refuses_a_breakpoint_wider_than_a_point() {
        use crate::surfaces::NurbsSurface;
        use core::num::NonZeroUsize;
        use geom_core::Interval;
        use geom_core::spline::SplineError;
        let m = |k: usize| NonZeroUsize::new(k).unwrap();
        let pt = Interval::from_f64;
        let knots = |mid: Interval| {
            Knots::new(vec![(pt(0.0), m(2)), (mid, m(1)), (pt(3.0), m(2))], 1).unwrap()
        };
        let wide = knots(Interval::from_bounds(0.9, 1.1));
        let point = knots(pt(1.0));
        let net = |n: usize| -> Vec<Point3<Interval>> {
            (0..n)
                .map(|i| Point3::new(pt(f64::from(u32::try_from(i).unwrap())), pt(0.0), pt(0.0)))
                .collect()
        };
        let refuses_at_1 = |r: Result<(), SplineError>, door: &str| match r {
            Err(SplineError::CarrierKnotNotAPoint { index: 1 }) => {}
            other => panic!("{door}: expected run 1's carrier refusal, got {other:?}"),
        };
        refuses_at_1(
            NurbsCurve3::new(wide.clone(), net(3), vec![pt(1.0); 3]).map(|_| ()),
            "curve new",
        );
        let curve = |k: Knots<Interval>| NurbsCurve3::new(k, net(3), vec![pt(1.0); 3]).unwrap();
        assert!(
            curve(knots(pt(1.5))).on_domain(0.0, 1.0).is_ok(),
            "an exact re-expression (a half) builds"
        );
        refuses_at_1(
            curve(point.clone()).on_domain(0.0, 1.0).map(|_| ()),
            "curve on_domain",
        );
        let surface = |u: &Knots<Interval>, v: &Knots<Interval>| {
            NurbsSurface::new(u.clone(), v.clone(), net(9), vec![pt(1.0); 9]).map(|_| ())
        };
        refuses_at_1(surface(&wide, &point), "surface new, u");
        refuses_at_1(surface(&point, &wide), "surface new, v");
        assert!(surface(&point, &point).is_ok(), "a point surface builds");
    }

    /// `c` read at the scalar `U`, every value lifted by `lift` except
    /// the weights, which are `weights(j)`.
    fn at<U: geom_core::spline::SpanLocate>(
        c: &NurbsCurve3<f64>,
        lift: impl Fn(f64) -> U,
        weights: impl Fn(usize) -> U,
    ) -> NurbsCurve3<U> {
        NurbsCurve3::new(
            Knots::fixture_at(c.knot_values(), &lift),
            c.control().iter().map(|p| p.map(&lift)).collect(),
            (0..c.control().len()).map(weights).collect(),
        )
        .unwrap()
    }

    /// **A weight that moves with the parameter makes the curve
    /// rational**, though every weight's value is `1`: at `Dual` the
    /// meter is the rational arm's (its value channel bit for bit the
    /// `f64` rational arm on the same values), and its derivative
    /// channel reads the weight's tangent rather than the constant net.
    #[test]
    fn a_dual_weight_with_a_tangent_takes_the_rational_arm() {
        let c = swaying();
        let cd = at(&c, Dual::constant, |j| {
            Dual::new(1.0, if j == 1 { 0.5 } else { 0.0 })
        });
        let m = cd.speed_lower_bound().get();
        let rational = c.rational_speed_lower_bound();
        let integral = c.speed_lower_bound().get();
        assert!(
            rational.to_bits() != integral.to_bits(),
            "the fixture must tell the arms apart: {rational} / {integral}"
        );
        assert!(
            m.value.to_bits() == rational.to_bits(),
            "Dual meter {} against the rational arm {rational} (integral {integral})",
            m.value
        );
        assert!(
            m.deriv != 0.0,
            "the weight's tangent never reached the meter"
        );
        let constant = at(&c, Dual::constant, |_| Dual::constant(1.0));
        assert!(
            constant.speed_lower_bound().get().value.to_bits() == integral.to_bits(),
            "constant Dual weights keep the integral arm"
        );
    }

    /// **A weight that is not a literal makes the curve rational** at
    /// `Sym`, though its value is `1`: a computed weight may carry a
    /// symbol, so the meter is the rational arm's; literal weights keep
    /// the integral arm. Both bit for bit the `f64` arm on the same
    /// values.
    #[test]
    fn a_computed_sym_weight_takes_the_rational_arm() {
        let c = swaying();
        let lit = <Sym<f64> as Real>::from_f64;
        let computed = at(&c, lit, |j| {
            if j == 1 {
                lit(0.5) + lit(0.5)
            } else {
                lit(1.0)
            }
        });
        let literal = at(&c, lit, |_| lit(1.0));
        let rational = c.rational_speed_lower_bound();
        let integral = c.speed_lower_bound().get();
        let (mc, ml) = (
            computed.speed_lower_bound().get().value(),
            literal.speed_lower_bound().get().value(),
        );
        assert!(
            mc.to_bits() == rational.to_bits() && ml.to_bits() == integral.to_bits(),
            "computed weight {mc} (rational {rational}), literal weights {ml} (integral {integral})"
        );
    }

    /// **On a polynomial net the rational piece reading is the integral
    /// one degree-elevated** (counterexample search). With `w ≡ 1` the
    /// rational quotient's piece coefficients are the derivative's
    /// raised from degree `p − 1` to `2p` over ones: the same mean, so the same
    /// direction, and every raised coefficient a convex combination of
    /// the originals, so the rational reading is never the lower. On
    /// random integral nets, degree 2–6, it is at least the integral
    /// arm's piece reading, to `1e-9` relative.
    #[test]
    fn the_rational_piece_reading_is_the_elevated_integral_one() {
        let mut rng = fuzz::start("nurbs::arms_piece_readings");
        let cases = fuzz::scaled(60);
        for case in 0..cases {
            let p = 2 + case % 5;
            let n = p + 1 + rng.below(8);
            let control: Vec<Point3<f64>> = (0..n)
                .map(|_| {
                    Point3::new(
                        rng.range(-2.0, 2.0),
                        rng.range(-2.0, 2.0),
                        rng.range(-2.0, 2.0),
                    )
                })
                .collect();
            let mut knots = vec![0.0; p + 1];
            let mut u = 0.0;
            for _ in 0..n - p - 1 {
                u += rng.range(0.2, 1.2);
                knots.push(u);
            }
            u += rng.range(0.2, 1.2);
            knots.extend(std::iter::repeat_n(u, p + 1));
            let kv = KnotVector::clamped(knots, p).unwrap();
            let c = NurbsCurve3::<f64>::new(kv, control, vec![1.0; n]).unwrap();
            let (pieces, rational) = (c.piece_floor(false), c.piece_floor(true));
            assert!(
                rational >= pieces - 1e-9 * pieces.abs(),
                "case {case} (deg {p}, {n} pts): integral pieces {pieces}, rational pieces {rational} — {}",
                fuzz::replay()
            );
        }
    }

    /// **An end a rounding off a knot is cut at the knot**: the parabola
    /// on `[0, 1]` with a knot at its middle, cut at an end one float
    /// short of that knot and one past it, from either side, ends on it
    /// and has a speed floor; an end a thousandth off it is cut where it
    /// is. Red where the cut is always at the end: the floor is then zero.
    #[test]
    fn an_arc_is_cut_at_the_knot_its_end_is_a_rounding_off() {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
        let whole = NurbsCurve3::new(
            knots.unwrap(),
            vec![
                Point3::new(-1.0, 1.0, 0.0),
                Point3::new(0.0, -1.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
            ],
            vec![1.0; 3],
        )
        .unwrap();
        let net = whole.refine_knots(&[0.5]).unwrap();
        let (under, over) = (0.5_f64.next_down(), 0.5_f64.next_up());
        for (ends, cut) in [
            ((under, 1.0), (0.5, 1.0)),
            ((over, 1.0), (0.5, 1.0)),
            ((0.0, under), (0.0, 0.5)),
            ((0.0, over), (0.0, 0.5)),
            ((0.499, 1.0), (0.499, 1.0)),
        ] {
            let (arc, at) = net.cut_to(ends).unwrap();
            assert_eq!((arc.knot_values().domain(), at), (cut, cut), "{ends:?}");
            assert!(arc.speed_lower_bound().get() > 0.5, "{ends:?}");
        }
    }

    /// **An end at a cusp is cut where it is**: its speed is zero, so by
    /// the speed alone it is a rounding off every knot, and the cut would
    /// answer the whole curve from a start 0.17 m away.
    #[test]
    fn an_arc_is_cut_at_a_cusp_and_not_at_a_knot_far_from_it() {
        // `(1 + (t - 0.4)^2, (t - 0.4)^3)` on `[0, 1]`, by its blossom.
        let blossom = |[a, b, c]: [f64; 3]| {
            let [a, b, c] = [a - 0.4, b - 0.4, c - 0.4];
            Point3::new(1.0 + (a * b + b * c + c * a) / 3.0, a * b * c, 0.0)
        };
        let whole = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
            [[0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0; 3]]
                .map(blossom)
                .to_vec(),
            vec![1.0; 4],
        )
        .unwrap();
        assert!(whole.deriv(0.4).norm() < 1e-15, "a cusp");
        for ends in [(0.4, 1.0), (0.0, 0.4)] {
            let (arc, at) = whole.cut_to(ends).unwrap();
            assert_eq!((arc.knot_values().domain(), at), (ends, ends));
        }
    }

    /// Reads every cell of `c`'s memo.
    fn read_all(c: &NurbsCurve3<Sym<f64>>) {
        let _ = (c.speed_lower_bound(), c.speed_upper_bound());
        let _ = (c.accel_upper_bound(), c.accel_spans());
        let _ = (c.held_scale(|| 2.0), c.held_projection(), c.held_brackets());
        let _ = c.proved_speeds();
    }

    /// A read inside a symbolic session leaves every cell of the memo
    /// empty: what the session minted is not kept for a later read, in or
    /// out of a session. A read outside one fills it.
    #[test]
    fn a_session_never_fills_the_memo() {
        use geom_core::SymBudget;
        use geom_core::sym::with_session;
        let c = swaying().fixture_at(Sym::<f64>::from_f64);
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let _ = with_session(budget, || read_all(&c));
        for (cell, filled) in c.memo.filled() {
            assert!(!filled, "a session's read filled {cell}");
        }
        read_all(&c);
        for (cell, filled) in c.memo.filled() {
            assert!(filled, "a read outside a session left {cell} empty");
        }
    }

    /// **Clones share one cell for each meter**: a read of a clone taken
    /// before any read fills the curve's own, and the other way round,
    /// for every meter the curve holds; a curve built anew by a map or by
    /// the knot algebra has a memo of its own. Red under a memo held
    /// by value.
    #[test]
    fn a_clone_taken_before_the_first_read_shares_every_meter() {
        let c = swaying();
        let early = c.clone();
        let _ = (early.speed_lower_bound(), early.accel_upper_bound());
        let _ = (c.speed_upper_bound(), c.accel_spans());
        let _ = (c.held_projection(), early.held_scale(|| 2.0));
        let _ = (early.held_brackets(), early.proved_speeds());
        for of in [&c, &early] {
            for (cell, filled) in of.memo.filled() {
                assert!(filled, "{cell} is not shared");
            }
            assert_eq!(
                of.held_scale(|| 3.0).to_bits(),
                2.0f64.to_bits(),
                "the scale"
            );
        }
        let projected = c.held_projection();
        assert!(
            projected.memo.speed.get().is_none(),
            "a projection's own meter"
        );
        let raised = c.elevate_degree(1).unwrap();
        for (made, of) in [("raised", raised), ("run back", c.reversed())] {
            for (cell, filled) in of.memo.filled() {
                assert!(!filled, "a curve {made} holds the first one's {cell}");
            }
        }
    }

    /// **A curve's proved speeds are read off the brackets it holds**: after a
    /// certified reader has bounded every span there, they cut none, and they
    /// are the bits that a curve holding no brackets gives. Red where they lift
    /// a copy of the curve for themselves.
    #[test]
    fn proved_speeds_cut_no_span_that_the_held_brackets_have() {
        let said = |c: &NurbsCurve3<f64>| format!("{:?}", c.proved_speeds().unwrap());
        let c = swaying();
        let (first, _) = super::speed_cuts::taken_by(|| {
            let bounds = c.held_brackets().read().span_speed_upper_bounds();
            bounds.unwrap().len()
        });
        assert_eq!(first, 2, "each span, for the brackets' reader");
        let (cut, got) = super::speed_cuts::taken_by(|| said(&c));
        assert_eq!((cut, got), (0, said(&swaying())));
    }

    /// **A curve's readings cost the same whatever it was asked before**: a
    /// range over two spans after each span alone, and the proved speeds
    /// after the brackets. Red where a span kept for itself and one kept for
    /// a longer range come to different costs under one name.
    #[test]
    fn a_reading_costs_the_same_whatever_was_asked_first() {
        use geom_core::Interval;
        use geom_core::scalar_map::Included as _;
        use geom_core::work::work_of;
        let edge = || swaying().included::<Interval>().with_span_memo();
        let range = |c: &NurbsCurve3<Interval>| {
            work_of(|| (c.span_enclosure(0.0, 2.0), c.span_deriv(0.0, 2.0)))
        };
        let (read, fresh) = range(&edge());
        assert!(read.0.is_some() && read.1.is_some() && fresh > 0);
        let after = edge();
        for (lo, hi) in [(0.0, 1.0), (1.0, 2.0)] {
            let _ = (after.span_enclosure(lo, hi), after.span_deriv(lo, hi));
        }
        let (again, cost) = range(&after);
        assert_eq!(format!("{again:?}"), format!("{read:?}"));
        assert_eq!(cost, fresh);

        let speeds = |c: &NurbsCurve3<f64>| work_of(|| c.proved_speeds().unwrap().len());
        let held = swaying();
        let _ = held.held_brackets().read().span_speed_upper_bounds();
        assert_eq!(speeds(&held), speeds(&swaying()));
        assert!(speeds(&held).1 > 0);
    }

    /// **A net is cut once for both its speed bounds**: each half of
    /// [`crate::carrier_speed::speed_range`], over the whole curve or over
    /// a stretch, cuts each span once on a curve read for the first time,
    /// on a clamped spline and on a loop, and the pair after it cuts none
    /// and has its bits. Red where either half cuts the net for itself.
    #[test]
    fn both_speed_bounds_cut_the_curve_once() {
        use crate::Curve3;
        use crate::carrier_speed as speed;
        use crate::curves::nurbs::speed_cuts;
        use std::sync::Arc;
        let anew = || {
            let around = (0..8).map(|i| {
                let (s, c) = (f64::from(i) * core::f64::consts::FRAC_PI_4).sin_cos();
                Point3::new(2.0 * c, s, 0.0)
            });
            let knots = (0..8).map(f64::from).collect();
            let lap = crate::PeriodicNurbs3::new(3, knots, around.collect(), 8.0).unwrap();
            let clamped = swaying();
            let spans = clamped.nonempty_spans().count() as u64;
            [
                (Curve3::Nurbs(Arc::new(clamped)), spans),
                (Curve3::Periodic(Arc::new(lap)), 8),
            ]
        };
        type Half = fn(&Curve3<f64>) -> f64;
        let halves: [(&str, Half, Half); 4] = [
            (
                "sup",
                |c| speed::speed_sup(c).get(),
                |c| speed::speed_range(c).1.get(),
            ),
            (
                "inf",
                |c| speed::speed_inf(c).get(),
                |c| speed::speed_range(c).0.get(),
            ),
            (
                "sup over a stretch",
                |c| speed::speed_sup_between(c, 0.0, 1.0).get(),
                |c| speed::speed_range(c).1.get(),
            ),
            (
                "inf over a stretch",
                |c| speed::speed_inf_between(c, 0.0, 1.0).get(),
                |c| speed::speed_range(c).0.get(),
            ),
        ];
        for (name, half, of_the_pair) in halves {
            for (carrier, spans) in anew() {
                let (cuts, read) = speed_cuts::taken_by(|| half(&carrier));
                assert_eq!(cuts, spans, "{name}, {:?}", carrier.kind());
                let (cuts, pair) = speed_cuts::taken_by(|| of_the_pair(&carrier));
                assert_eq!(cuts, 0, "the pair after {name}, {:?}", carrier.kind());
                assert_eq!(read.to_bits(), pair.to_bits(), "{name}");
            }
        }
    }

    /// **The acceleration bound's memo serves the computation's bits**,
    /// on the speed memo's terms: empty until read, empty after a read
    /// inside a symbolic session, filled by a read outside one with the
    /// fresh computation's bits, and a read of a filled memo is served
    /// from it (a memo planted with another value is what a read
    /// answers, so nothing recomputes).
    #[test]
    fn the_accel_memo_serves_the_computations_bits_on_the_speed_memos_terms() {
        use geom_core::SymBudget;
        use geom_core::sym::with_session;
        let c = swaying();
        assert!(c.memo.accel.get().is_none(), "a new curve's memo is filled");
        let fresh = c.accel_upper_bound_uncached();
        let first = c.accel_upper_bound();
        assert_eq!(first.to_bits(), fresh.to_bits(), "the memo moved the bound");
        assert_eq!(
            c.memo.accel.get().map(|a| a.read().to_bits()),
            Some(fresh.to_bits()),
            "the first read left the memo empty or holding another value"
        );
        // A read of a filled memo is the memo's: planted with another
        // value, a fresh curve answers that value, so nothing recomputes.
        let planted = swaying();
        let sentinel = f64::from_bits(fresh.to_bits() ^ 1);
        planted
            .memo
            .accel
            .set(geom_core::work::Held::here(|| sentinel))
            .unwrap();
        assert_eq!(
            planted.accel_upper_bound().to_bits(),
            sentinel.to_bits(),
            "a filled memo's read recomputed the bound"
        );
        let held = c.clone();
        assert_eq!(
            held.memo.accel.get().map(|a| a.read().to_bits()),
            Some(fresh.to_bits()),
            "a clone carries the memo of the same value"
        );
        let s = swaying().fixture_at(Sym::<f64>::from_f64);
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let _ = with_session(budget, || s.accel_upper_bound());
        assert!(
            s.memo.accel.get().is_none(),
            "a session's read filled the memo"
        );
    }
}

/// Rows for the speed bounds read over a stretch
/// ([`crate::carrier_speed::speed_inf_between`] and its twin on a spline).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod stretch_speed {
    use super::{KnotVector, NurbsCurve3};
    use crate::Curve3;
    use crate::carrier_speed::{
        curvature_hi, curvature_hi_over, speed_inf_between, speed_range, speed_sup_between,
    };
    use geom_core::{Point3, Real, spline::Knots};
    use std::sync::Arc;

    /// The hyperbola `(b·cosh t, b·sinh t)` over `e^t ∈ [1/ρ, ρ]`: one
    /// quadratic on simple knots at the powers of four, slow along its far
    /// limb and fast at its start.
    fn hyperbola(b: f64, half: i32) -> Curve3<f64> {
        let breaks: Vec<f64> = (-half..=half).map(|i| 4.0_f64.powi(i)).collect();
        let (first, last) = (breaks[0], breaks[breaks.len() - 1]);
        let flat: Vec<f64> = [first; 2]
            .into_iter()
            .chain(breaks)
            .chain([last; 2])
            .collect();
        let (control, weights) = flat[1..flat.len() - 1]
            .windows(2)
            .map(|w| {
                let (p, q) = (w[0], w[1]);
                let sum = p + q;
                (
                    Point3::new(b * (p * q + 1.0) / sum, b * (p * q - 1.0) / sum, 0.0),
                    sum / 2.0,
                )
            })
            .unzip();
        let knots = Knots::from(KnotVector::clamped(flat, 2).unwrap());
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots.fixture_at(f64::from_f64), control, weights).unwrap(),
        ))
    }

    /// **A stretch is read at its own spans' speed**: on a hyperbola whose
    /// speed ranges over ten orders, the bounds over each span hold the
    /// speed at every sample of it and stand within the ratio of its own
    /// ends' speeds, where the whole carrier's stand orders apart. A run
    /// that starts before the domain reads the spans it meets. The
    /// curvature bound over a span holds the curvature there and is
    /// finite metres where the whole carrier's floor would read it under
    /// a nanometre of radius. A stretch over several spans holds the speed
    /// at every sample of all of them, and the whole carrier's curvature
    /// bound is its sharpest span's, within the span's own ratio. Red where
    /// a stretch reads the whole carrier's bounds, where the spans met are
    /// joined by the least of the upper bounds or the greatest of the
    /// lower, and where the curvature is read off the whole carrier's
    /// greatest `‖C″‖` and least speed.
    #[test]
    fn a_stretch_is_read_at_its_own_spans_speed() {
        let (b, half) = (1e-4, 7);
        let carrier = hyperbola(b, half);
        let (inf, sup) = speed_range(&carrier);
        assert!(sup.get() / inf.get() > 1e7, "{inf:?} {sup:?}");
        for i in -half..half {
            let (lo, hi) = (4.0_f64.powi(i), 4.0_f64.powi(i + 1));
            let run = (lo + (hi - lo) * 1e-3, hi - (hi - lo) * 1e-3);
            let (inf, sup) = (
                speed_inf_between(&carrier, run.0, run.1),
                speed_sup_between(&carrier, run.0, run.1),
            );
            let kappa = curvature_hi_over(&carrier, run);
            for k in 0..=16 {
                let s = run.0 + (run.1 - run.0) * f64::from(k) / 16.0;
                let speed = carrier.deriv(s).norm();
                assert!(
                    inf.get() <= speed * (1.0 + 1e-9) && speed <= sup.get() * (1.0 + 1e-9),
                    "span {i} at {s}: {speed} outside {inf:?} {sup:?}"
                );
                // On `(b·cosh t, b·sinh t)` the curvature is
                // `1/(b·cosh(2t)^{3/2})`.
                let cosh2t = (s * s + 1.0 / (s * s)) / 2.0;
                let true_kappa = 1.0 / (b * cosh2t.powf(1.5));
                assert!(
                    true_kappa <= kappa * (1.0 + 1e-9) && 1.0 / kappa > 1e-8,
                    "span {i} at {s}: curvature {true_kappa} against {kappa}"
                );
            }
            assert!(
                sup.get() / inf.get() < 17.0,
                "span {i}: {inf:?} {sup:?} stand past its own ends' ratio"
            );
        }
        for i in -half..half - 2 {
            let run = (4.0_f64.powi(i) * 1.5, 4.0_f64.powi(i + 3) * 0.75);
            let (inf, sup) = (
                speed_inf_between(&carrier, run.0, run.1),
                speed_sup_between(&carrier, run.0, run.1),
            );
            for k in 0..=64 {
                let s = run.0 * (run.1 / run.0).powf(f64::from(k) / 64.0);
                let speed = carrier.deriv(s).norm();
                assert!(
                    inf.get() <= speed * (1.0 + 1e-9) && speed <= sup.get() * (1.0 + 1e-9),
                    "three spans from {i} at {s}: {speed} outside {inf:?} {sup:?}"
                );
            }
        }
        // The curvature is greatest at the vertex, `1/b`.
        let kappa = curvature_hi(&carrier);
        assert!(
            (1.0..40.0).contains(&(kappa * b)),
            "the whole carrier's curvature {kappa} against {}",
            1.0 / b
        );
        let start = 4.0_f64.powi(-half);
        let within = speed_inf_between(&carrier, start, start * 2.0).get();
        let before = speed_inf_between(&carrier, -start, start * 2.0).get();
        assert_eq!(before.to_bits(), within.to_bits(), "a run past the start");
    }

    /// **A straight run turns nowhere, whatever the curve does elsewhere**:
    /// a polyline that stands still over its middle leg states no least
    /// speed over the whole, and each moving leg, which does not bend, a
    /// curvature of zero. Over the still leg nothing is stated. At
    /// `Interval` too.
    #[test]
    fn a_straight_run_states_no_bend_beside_a_still_leg() {
        fn row<T: geom_core::SpanLocate>(label: &str) {
            let knots =
                Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap());
            let at = |x: f64| Point3::new(T::from_f64(x), T::zero(), T::zero());
            let carrier = Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(
                    knots.fixture_at(T::from_f64),
                    vec![at(0.0), at(1.0), at(1.0), at(2.0)],
                    vec![T::one(); 4],
                )
                .unwrap(),
            ));
            let bend =
                |a: f64, b: f64| curvature_hi_over(&carrier, (T::from_f64(a), T::from_f64(b)));
            for (a, b) in [(0.2, 0.8), (2.2, 2.8)] {
                let ends = bend(a, b).structure_ends().map(|e| (e.lo(), e.hi()));
                assert_eq!(ends, Some((0.0, 0.0)), "{label}: over ({a}, {b})");
            }
            let still = bend(1.2, 1.8);
            assert!(!geom_core::is_finite_length(still), "{label}: {still:?}");
        }
        row::<f64>("f64");
        row::<geom_core::Interval>("Interval");
    }
}
