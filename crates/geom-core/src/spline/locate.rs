//! The [`SpanLocate`] seam: per-instantiation span selection for
//! B-spline evaluation.
//!
//! Generic evaluation code cannot compare a scalar `t` against knots —
//! [`Real`] is comparison-free by design (Q1), and C12.8
//! forbids growing its surface. Span selection is therefore a
//! **structure-selection seam implemented per base scalar**, exactly
//! like `floor`/`copysign`'s per-instantiation kink handling in
//! [`crate::dual`]: each scalar answers "which spans does this value
//! overlap?" in its own honest way, and generic evaluation consumes the
//! answer (a validated span range — structure) without branching on
//! values.
//!
//! A **poison** scalar locates nothing: the locator answers `None`, and
//! every caller answers what its type already gives for poison (an
//! evaluator its NaN/NaI point). Poison flows through values, never
//! through the choice of a span.
//!
//! Per-instantiation behavior:
//!
//! - **`f64`**: binary search with the fixed tie-break of
//!   [`KnotVector::span_at`] — at a knot value, the span *starting*
//!   there; last span closed. One span; none at NaN.
//! - **`Probe`**: via its `f64` (it *is* an `f64` with a recorder).
//! - **`Interval`**: the inclusive hull of the
//!   spans overlapped by `[lo, hi]` — sound containment (evaluating
//!   every overlapped span's polynomial extension over the box and
//!   hulling contains the true image; each span's extension agrees
//!   with the curve on the span itself). It reads the **bracket**, not
//!   the certificate: a `Trv` enclosure is sound and still locates, and
//!   its decoration rides through to the reader that certifies. A NaI
//!   or empty enclosure has no bracket and locates nothing.
//! - **`Dual<T>`**: the value channel's spans, verbatim — the ratified
//!   kink convention ("the derivative of the program as evaluated"):
//!   at a knot, `Dual<f64>` differentiates the polynomial of the span
//!   the tie-break selects, exactly as `floor` differentiates the
//!   plateau it evaluates on. `Dual<Interval>` inherits the interval
//!   hull with **channel-independent** hulling (see
//!   [`SpanLocate::enclosure_hull`]) — the derivative channel gets the
//!   hull of the spans' derivative enclosures, never a min/max
//!   selection that could drop a branch.
//! - **`Sym<T>`**: `T`'s, and over a box, for a value that moves, the
//!   spans its ends overlap ([`Bounds::ends`](crate::Bounds::ends)). They
//!   hold every member's real; where an expression cancels to exactly a
//!   knot, a member's rounded value can lie in the span before it, whose
//!   polynomial meets this one's at the knot.
//!
//! The trait is **sealed** (the private supertrait): it exists for the
//! kernel's own scalars, is not a public extension point, and carries
//! no API commitment beyond what the NURBS evaluators need. It is a
//! [`crate::Decide`] supertrait so that decision-capable generic code
//! (`T: Decide`, the topology layer's bound) can evaluate NURBS
//! carriers without naming it; evaluation-only generic code that needs
//! NURBS uses `T: SpanLocate` as the parameter's **sole bound** (the
//! same style rule as [`crate::Bounds`] — it is a `Real` subtrait, so
//! the ring operations come with it).

use super::knots::{KnotVector, Span};
use crate::real::Real;

/// **The ratios of a recurrence's levels at one end**, entry `j` of level
/// `r` for `1 ≤ r ≤ j ≤ p`: they read the knots and the end and nothing of
/// the row, so they are formed once for every row restricted there.
pub(super) struct LevelRatios<T> {
    degree: usize,
    table: Vec<T>,
}

impl<T: Copy> LevelRatios<T> {
    /// The table of `ratio(j, r)`.
    pub(super) fn of(degree: usize, ratio: impl Fn(usize, usize) -> T) -> Self {
        let mut table = Vec::with_capacity(degree * (degree + 1) / 2);
        for r in 1..=degree {
            table.extend((r..=degree).map(|j| ratio(j, r)));
        }
        Self { degree, table }
    }

    /// Entry `j`'s ratio at level `r`.
    pub(super) fn at(&self, j: usize, r: usize) -> T {
        // Level `s` has `p + 1 − s` entries.
        self.table[(r - 1) * (2 * self.degree + 2 - r) / 2 + j - r]
    }
}

/// The answer an evaluator gives for the poison parameter `seed`: `seed`
/// times NaN, which is poison in every channel `seed` carries. A bare
/// `T::from_f64(f64::NAN)` is not that at the dual scalar — it is a dual
/// CONSTANT, whose derivative channel is a zero that reads as data.
pub fn poison_from<T: Real>(seed: T) -> T {
    seed * T::from_f64(f64::NAN)
}

/// Seals [`SpanLocate`]: implemented for exactly the kernel scalars.
pub(crate) mod sealed {
    /// The sealing supertrait (pub-in-private: unnameable downstream).
    pub trait Sealed {}
    impl Sealed for f64 {}
    #[cfg(feature = "probe")]
    impl Sealed for crate::k_stats::Probe {}
    impl<T: Sealed, D> Sealed for crate::dual::Dual<T, D> {}
    impl<T: Sealed> Sealed for crate::sym::Sym<T> {}
    impl Sealed for crate::interval::Interval {}
}

/// The inclusive range of knot spans a scalar value overlaps —
/// **structure** output, consumed by span-restricted evaluation.
/// `first == last` for point scalars.
///
/// Both ends are [`Span`]s rather than bare indices: span validity
/// originates *here*, in the locator, and every locator route is
/// [`KnotVector::span_at`] or [`KnotVector::span_range`] over point
/// knots, or [`SpanLocate::locate_held`] over held knots wider than a
/// point. Carrying the proof out means no consumer re-derives
/// *nonemptiness* or the window base — an evaluator taking a `usize`
/// would have to. The set borrows the structure it was located in,
/// through both of its spans, so a consumer has nothing to re-pair
/// either: the structure each end is a proof about travels with it. Iterate the interior with
/// `first.index() + 1 ..= last.index()` and [`KnotVector::span`],
/// which refuses the empty spans in between.
/// `Debug` comes from [`Span`]'s, which prints the borrow as an
/// address rather than following it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanSet<'a> {
    /// The first overlapped span.
    pub first: Span<'a>,
    /// The last overlapped span (inclusive; `≥ first`).
    pub last: Span<'a>,
}

/// Per-instantiation span selection (module docs) — the seam that lets
/// enum-level NURBS evaluators run at every kernel scalar without
/// giving [`Real`] a comparison surface.
pub trait SpanLocate: sealed::Sealed + Real {
    /// The spans of `knots` this value overlaps, or `None` for a poison
    /// value (module docs for the per-scalar semantics;
    /// [`KnotVector::span_at`] for the f64 tie-break).
    ///
    /// The lifetime is on the method, not the trait: the answer
    /// borrows the vector it located in, and the scalar implementing
    /// this holds nothing.
    fn locate_spans<'a>(self, knots: &'a KnotVector) -> Option<SpanSet<'a>>;

    /// Combines two per-span evaluation results into one enclosure.
    /// Through the evaluators it is invoked only when
    /// [`SpanLocate::locate_spans`] returned more than one span
    /// (interval-natured scalars), so a point scalar reaches it there
    /// by no path. **It is not unreachable for a point scalar in
    /// general**, and nothing here may be read as saying so: callers
    /// hull two chart parameters directly, and at
    /// `f64`, `Probe` or `Dual<f64>` the answer is the poison value,
    /// which then propagates through `Real::min`/`max` by the NaN
    /// policy that `crate::real` pins. A hull of two distinct point
    /// results is not a point, and answering one would fabricate data,
    /// so poison is the honest reply at every reachable call.
    ///
    /// For `Interval` this is the convex hull with poison-first
    /// semantics (NaI/empty propagate, matching the tangent-hull
    /// convention in `crate::interval`); for `Dual<T>` it hulls the
    /// value and derivative channels **independently** (a min/max
    /// selection would follow one branch's tangent and drop the
    /// other's — unsound for a straddling enclosure).
    fn enclosure_hull(self, other: Self) -> Self;

    /// The Bernstein coefficients over `[a, b]` of the piece one
    /// coefficient channel defines on `span`, read from `window`, the
    /// channel's `p + 1` coefficients on that span: coefficient `k` is
    /// the blossom at `a` taken `p − k` times and `b` taken `k` times.
    /// `held` is the curve's knot values in the scalar (its
    /// [`Knots::values`](super::Knots::values)), and `held_ends` the ends `ends` in the scalar
    /// (a breakpoint's held value, any other end its constant).
    ///
    /// Per scalar, as the locator is. At `Interval` it is the window's
    /// certified restriction ([`super::SpanRow::restrict`]), whose every
    /// coefficient encloses the true one. It reads the knots' `f64`
    /// vector (C6's interim), so it runs on point knots, which every
    /// carrier's are.
    /// At every other scalar it is de Boor's recurrence over the held
    /// knots and ends, the ratio `α` formed in the scalar and the fixed
    /// association `x·(1 − α) + y·α` (D9), past degree 28 in the order that
    /// costs the degree's square (`pieces::convex_row`).
    ///
    /// **Every scalar refuses the same inputs**, read on the `f64`
    /// structure: a window that is not `p + 1` long, an end outside the
    /// span's closure, and held knots that are not the vector's length
    /// answer poison coefficients — the piece's polynomial past its span
    /// is not the curve, and an extension answered at one scalar and
    /// refused at another hides a caller that crosses a knot. The poison
    /// is the window's own ([`poison_from`] its first entry), or a bare
    /// NaN for an empty window, which has no channel to carry.
    fn restrict_window(
        window: &[Self],
        span: Span<'_>,
        held: &[Self],
        ends: (f64, f64),
        held_ends: (Self, Self),
    ) -> Vec<Self> {
        let [row] = Self::restrict_windows([window], span, held, ends, held_ends);
        row
    }

    /// [`SpanLocate::restrict_window`] of `N` channels of one curve on
    /// one span at one pair of ends, each channel its own window's
    /// answer. The levels' ratios read the knots and the ends alone, so
    /// they are formed once for all of the channels, and each channel's
    /// levels at `a` once for all of its coefficients: neither moves a
    /// bit of any answer.
    fn restrict_windows<const N: usize>(
        windows: [&[Self]; N],
        span: Span<'_>,
        held: &[Self],
        ends: (f64, f64),
        held_ends: (Self, Self),
    ) -> [Vec<Self>; N] {
        #[cfg(any(test, feature = "test-support"))]
        super::restrictions::of(N);
        let p = span.degree();
        let knots = span.knots_f64_interim().knots();
        // Indexing justified: `p ≤ index ≤ last_span() = len − p − 2`.
        let (lo, hi) = (knots[span.index()], knots[span.index() + 1]);
        let inside = |x: f64| lo <= x && x <= hi;
        let poison = |window: &[Self]| {
            let poison = window
                .first()
                .map_or_else(|| Self::from_f64(f64::NAN), |&c| poison_from(c));
            vec![poison; p + 1]
        };
        if held.len() != knots.len() || !inside(ends.0) || !inside(ends.1) {
            return windows.map(poison);
        }
        let first = span.first_control();
        // The levels below cost the degree's cube. The row in its square
        // is another order of the same convex steps, and reads the ends in
        // order with room to their right.
        if p > super::pieces::LEVELS_DEGREE_MAX && ends.0 <= ends.1 && ends.0 < hi {
            return windows.map(|window| {
                (window.len() == p + 1)
                    .then(|| super::pieces::convex_row(window, held, first, held_ends))
                    .flatten()
                    .unwrap_or_else(|| poison(window))
            });
        }
        let ratios = |u: Self| {
            LevelRatios::of(p, |i, r| {
                // `first + i + p + 1 − r ≤ index + p`, inside the vector.
                let (lo, hi) = (held[first + i], held[first + i + p + 1 - r]);
                (u - lo) / (hi - lo)
            })
        };
        let (at_a, at_b) = (ratios(held_ends.0), ratios(held_ends.1));
        let level = |d: &mut [Self], r: usize, ratios: &LevelRatios<Self>| {
            for i in (r..=p).rev() {
                let alpha = ratios.at(i, r);
                d[i] = d[i - 1] * (Self::one() - alpha) + d[i] * alpha;
            }
        };
        windows.map(|window| {
            if window.len() != p + 1 {
                return poison(window);
            }
            // Coefficient `k` is the `a` levels up to `p − k`, then `b`'s.
            let mut from_a = window.to_vec();
            let mut d = Vec::with_capacity(p + 1);
            let mut row = vec![from_a[p]; p + 1];
            for k in (0..=p).rev() {
                let done = p - k;
                if done > 0 {
                    level(&mut from_a, done, &at_a);
                }
                d.clear();
                d.extend_from_slice(&from_a);
                for r in done + 1..=p {
                    level(&mut d, r, &at_b);
                }
                row[k] = d[p];
            }
            row
        })
    }

    /// The one `f64` this value locates by, or `None` when it is no
    /// single point: poison, an enclosure that does not certify (its ends
    /// may meet where the value has none, as `√[−1, 0] = [0, 0]`'s do), or
    /// one wider than a point.
    ///
    /// This is how knot values held in the scalar give the `f64` knot
    /// vector its value channel ([`super::Knots::new`]): the read the
    /// locator itself makes, and nothing else. An interval answers only for a point
    /// bracket, because a wide one names no knot structure, and a
    /// midpoint would invent one.
    fn point_value(self) -> Option<f64>;

    /// The `f64` this value IS, with nothing else carried, or `None`.
    /// Stricter than [`SpanLocate::point_value`], which reads only the
    /// number: a `Sym` answers only when its node is the literal of its
    /// value, so a value that carries a symbol is never read as a
    /// constant. (A value read out to `f64` and entered
    /// again through `from_f64` IS a literal, at `Sym` as everywhere:
    /// what it carried was dropped at that read, not here.) A structure
    /// decision that holds only for genuinely equal values (equal plain
    /// constant NURBS weights cancel out of the curve) reads this, not
    /// the number. `None` is always the conservative answer.
    ///
    /// **A `Dual` answers as its value does**, whatever its tangent:
    /// what this selects is selected on the value (DL5.3). So a reader
    /// that takes a simpler formula here takes it at a dual whose constant
    /// moves, where the formula has the value and may lack the tangent:
    /// it gives the slots that move the general formula's
    /// ([`Self::moving_as`]).
    ///
    /// Declared, never defaulted: a wrapper has to say what it carries
    /// beyond its value.
    fn plain_constant(self) -> Option<f64>;

    /// **Values that are `exact`, moving as `read` moves**: for a
    /// construction selected on its value (DL5.3), whose value a simpler
    /// formula gives and whose tangent that formula does not. A scalar
    /// with no tangent is `exact`, and `read` is not run. A dual takes
    /// `exact`'s value and `read`'s tangent. `Sym` over a dual is `read`
    /// whole, since its node writes what its value is.
    ///
    /// Declared, never defaulted: a default of `exact` would drop a
    /// tangent unseen.
    fn read_exactly<const N: usize>(
        exact: [Self; N],
        read: impl FnOnce() -> [Self; N],
    ) -> [Self; N];

    /// **[`Self::read_exactly`] where only `by` parts the two**: `exact`
    /// and `read` are one function of everything while `by` holds still,
    /// and `read` alone follows `by`. A dual takes `read`'s tangent in
    /// each slot where a member of `by` moves and `exact`'s own in every
    /// other, so a slot of a K-slot build is the one-slot build's bit for
    /// bit, and where none moves `read` is not run.
    ///
    /// Nothing checks that `by` is whole. What `exact` leaves out and `by`
    /// does not name has its tangent dropped, silently: name everything
    /// that the case read as still, whether or not `read` needs it.
    fn moving_as<const N: usize>(
        exact: [Self; N],
        by: &[Self],
        read: impl FnOnce() -> [Self; N],
    ) -> [Self; N];

    /// **The closed bracket of every value this scalar stands for**, or
    /// `None` for poison: `(v, v)` at a point, the enclosure's ends at
    /// `Interval`, the value part's at a dual, and at [`crate::Sym`] what
    /// [`Bounds::ends`](crate::Bounds::ends) reads there: over a box, a
    /// moving value's expression with its interval. A structure
    /// refusal carries it as its margin (C6), so a refinement of the
    /// inputs that narrows the bracket can lift the refusal.
    ///
    /// **It does not ask.** An enclosure whose computation left a domain
    /// (`sqrt([-1, 4])`) keeps ordinary ends, which bound only the part
    /// of the value that was defined, so a comparison of them can grant
    /// what the value does not support. [`Self::structure_ends`] asks.
    /// `clippy.toml` lists this read: each production use says why its
    /// answer is right on such an enclosure.
    fn unasked_ends(self) -> Option<(f64, f64)> {
        self.point_value().map(|v| (v, v))
    }

    /// **The ends of this value's bracket, where it certifies**: the read
    /// of [`Bounds::ends`](crate::Bounds::ends) in a body that decides.
    /// `(v, v)` at a point, the enclosure's ends at `Interval`, the value
    /// part's at a dual, the read door's for a value that moves over a box
    /// at [`crate::Sym`]; `None` at poison and for an enclosure
    /// whose computation left a domain, whose ends bound only the part of
    /// the value that was defined.
    fn structure_ends(self) -> Option<crate::Ends> {
        self.point_value().and_then(|v| crate::Ends::of(v, v))
    }

    /// **A finite middle of this value's bracket**
    /// ([`bracket_mid`](crate::bracket_mid)), or `None` at poison and
    /// where the middle is not finite. A place to start a search, to cut
    /// a box, to choose a direction: any point near the value serves, so
    /// it answers on an enclosure that does not certify, and nothing is
    /// proved by comparing it. A bound is read from
    /// [`Bounds::ends`](crate::Bounds::ends).
    fn middle(self) -> Option<f64> {
        #[expect(
            clippy::disallowed_methods,
            reason = "home: a middle is a place, which any point of the bracket serves"
        )]
        let ends = self.unasked_ends();
        ends.map(crate::param::bracket_mid)
            .filter(|mid| mid.is_finite())
    }

    /// **Whether `other` is this value, on the value channel**: both
    /// one point ([`SpanLocate::point_value`]), the same
    /// real. A structure two records share where they hold one value (a
    /// row both nets of a junction hold) is read here, so it is one
    /// answer at a value scalar and at every wrapper over it; a derivative
    /// or a symbol a wrapper carries beside the value takes no part.
    /// `false` at poison, and for any bracket wider than a point: two
    /// enclosures with the same ends are not proven to hold one real value
    /// (each is computed on its own), so equal wide enclosures are never
    /// read as one.
    fn same_structure(self, other: Self) -> bool {
        // `==` on the values: neither is NaN, and `−0` is `0`, the one
        // real both stand for.
        self.point_value()
            .is_some_and(|v| other.point_value() == Some(v))
    }

    /// **Whether `other` is this value in every channel**: one point on
    /// the value channel ([`SpanLocate::same_structure`]) and, at a dual,
    /// one derivative beside it. At `Sym` it is one symbol, which is one real
    /// whatever its bracket's width. An exact form that
    /// two values share only while they are equal is read here: where they
    /// agree at a point and part as a parameter moves, the shared form
    /// holds the value and not the derivative, so `false` sends its caller
    /// to the form that holds both.
    fn same_in_every_channel(self, other: Self) -> bool;

    /// **The spans of a carrier whose knots are held in the scalar** and
    /// may be wider than a point (C6): every nonempty span some member's
    /// parameter can lie in, for some member's knots, hulled as the
    /// first and the last. Span `i` can hold the parameter when its
    /// lower knot's bracket starts at or below the parameter's top and
    /// the parameter's bottom lies below its upper knot's bracket top;
    /// the first span is closed below and the last above, as
    /// [`KnotVector::span_at`] clamps. At point knots and a point
    /// parameter that is the `f64` tie-break, the span starting at a
    /// knot. `None` for a poison parameter or a poison knot.
    ///
    /// The spans it answers are over `structure` alone, so their
    /// [`Span::knots_f64_interim`] refuses: their positions are `held`.
    fn locate_held<'a>(
        self,
        structure: &'a super::knots::KnotStructure,
        held: &[Self],
    ) -> Option<SpanSet<'a>> {
        #[expect(
            clippy::disallowed_methods,
            reason = "carried: the spans are read at the parameter itself, whose refusal the reading carries"
        )]
        let (t_lo, t_hi) = self.unasked_ends()?;
        let mut brackets = Vec::with_capacity(held.len());
        for k in held {
            #[expect(
                clippy::disallowed_methods,
                reason = "carried: the spans are read over the knots themselves, whose refusal the reading carries"
            )]
            let ends = k.unasked_ends()?;
            brackets.push(ends);
        }
        let (first_span, last_span) = (structure.first_span(), structure.last_span());
        let possible = (first_span..=last_span).filter(|&i| {
            structure.span_is_nonempty(i)
                && (i == first_span || brackets[i].0 <= t_hi)
                && (i == last_span || t_lo < brackets[i + 1].1)
        });
        let (mut first, mut last) = (None, None);
        for i in possible {
            first = first.or(Some(i));
            last = Some(i);
        }
        Some(SpanSet {
            first: structure.span(first?)?,
            last: structure.span(last?)?,
        })
    }

    /// [`SpanLocate::point_value`], or NaN where there is none: the
    /// `f64` a structure decision reads, so that a value with no point
    /// (poison, an enclosure wider than a point) takes every
    /// NaN-catching refusal arm.
    fn value_channel(self) -> f64 {
        self.point_value().unwrap_or(f64::NAN)
    }

    /// Whether every value this scalar stands for is above zero: the
    /// positivity a structure decision asks of a value (C6), such as a
    /// chord that is not empty or a parameter step that ascends. At a
    /// point scalar it is `value_channel() > 0.0`, so poison answers
    /// `false`. At `Interval` a wide value answers by its lower end, and
    /// one that does not certify answers `false`. The wrappers answer by
    /// their value part.
    ///
    /// `false` is "not every value", not "no value": a caller that
    /// branches on it rather than refusing tells a point or poison
    /// apart from a wide value first, since a wide value's members may
    /// take both branches, and an answer it gives on the false branch
    /// carries the value's refusal.
    fn structure_positive(self) -> bool {
        self.value_channel() > 0.0
    }

    /// **The homogeneous knot algebra's step**, `x + (y − x)·t`
    /// ([`CurvePlan::apply_homogeneous`](super::CurvePlan::apply_homogeneous),
    /// C6 S4): `t` is an insertion's or an elevation's blend coefficient,
    /// in `[0, 1]`, or a removal's unblend `1/a` or `1/(1 − a)`, above
    /// `1`. The expression, at every scalar but `Interval`. There, a
    /// blend's `t` inside `[0, 1]` takes the hull of the step at its
    /// box's corners, which meets the inputs' widths, so a chain of
    /// blends does not multiply the widths it inherits (the expression
    /// does: `x` enters twice); an unblend's `t` takes the expression, as
    /// the ring applier does.
    fn homogeneous_step(x: Self, y: Self, t: Self) -> Self {
        x + (y - x) * t
    }

    /// **Which side of the projective partition this scalar is on**,
    /// answered by running one of `arm`'s two halves: its
    /// [`projective`](super::ProjectiveSplit::projective) half, which
    /// may call the projective knot algebra, at `f64`, `Probe`, and
    /// `Dual` and `Sym` over them; its
    /// [`enclosure`](super::ProjectiveSplit::enclosure) half at
    /// `Interval` and the wrappers over it. A wrapper answers by its
    /// base, so the dispatch is the type's and no value is read.
    /// This value narrowed to `[lo, hi]`, where the caller knows every
    /// member it is read for lies there (a parameter on one span of held
    /// knots lies between that span's knots, C6 S5c): an enclosure of
    /// those members no wider than `self`. Its other channels (a
    /// derivative's tangent) are `self`'s, since on those members the
    /// narrowed value is `self`'s value. The default answers `self`,
    /// which encloses them already: a point scalar has nothing to
    /// narrow, and a scalar that cannot narrow soundly gives up only
    /// tightness. At `Interval` it is the intersection, decorated as
    /// `self` is; where `self` is poison or misses `[lo, hi]`, `self`.
    ///
    /// An evaluation-lane narrowing, not the certification lane's clamp,
    /// which refuses an uncertified value and an empty intersection and
    /// takes its endpoints (and its choice between zeros of opposite
    /// sign) from the backend's intersection. Here an uncertified value
    /// stays as uncertified as it came, and a miss, which no caller with
    /// a member on `[lo, hi]` can meet, gives up only tightness.
    fn clip_to(self, _lo: f64, _hi: f64) -> Self {
        self
    }

    /// Declared, never defaulted: a new scalar says which half it runs.
    fn split_projective<A: super::ProjectiveSplit<Self>>(arm: A) -> A::Out;
}

impl SpanLocate for f64 {
    fn locate_spans<'a>(self, knots: &'a KnotVector) -> Option<SpanSet<'a>> {
        let span = knots.span_at(self)?;
        Some(SpanSet {
            first: span,
            last: span,
        })
    }

    fn enclosure_hull(self, _other: Self) -> Self {
        // Unreachable through the evaluators (single-span locator);
        // total anyway — poison, never a fabricated point value.
        f64::NAN
    }

    fn point_value(self) -> Option<f64> {
        (!self.is_nan()).then_some(self)
    }

    fn same_in_every_channel(self, other: Self) -> bool {
        self.same_structure(other)
    }

    fn plain_constant(self) -> Option<f64> {
        self.point_value()
    }

    fn read_exactly<const N: usize>(exact: [Self; N], _: impl FnOnce() -> [Self; N]) -> [Self; N] {
        exact
    }

    fn moving_as<const N: usize>(
        exact: [Self; N],
        _: &[Self],
        _: impl FnOnce() -> [Self; N],
    ) -> [Self; N] {
        exact
    }

    fn split_projective<A: super::ProjectiveSplit<Self>>(arm: A) -> A::Out {
        arm.projective()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::dual::{Dual, Dual64};

    fn kv() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0], 2).unwrap()
    }

    /// **One value only where both brackets are one point**: equal
    /// points agree, two equal wide enclosures do not (each may hold a
    /// different real), and a dual's derivative takes no part.
    #[test]
    fn same_structure_reads_one_point_and_no_wide_enclosure() {
        use crate::Interval;
        assert!(0.25_f64.same_structure(0.25));
        assert!(!0.25_f64.same_structure(0.5));
        let point = Interval::from_bounds(0.25, 0.25);
        assert!(point.same_structure(Interval::from_bounds(0.25, 0.25)));
        let wide = Interval::from_bounds(0.25, 0.5);
        assert!(!wide.same_structure(Interval::from_bounds(0.25, 0.5)));
        assert!(!wide.same_structure(point));
        assert!(Dual64::new(0.25, 1.0).same_structure(Dual64::new(0.25, -3.0)));
        assert!(!Dual64::new(0.25, 1.0).same_structure(Dual64::new(0.5, 1.0)));
        // Every channel: the derivative takes part.
        assert!(Dual64::new(0.25, 1.0).same_in_every_channel(Dual64::new(0.25, 1.0)));
        assert!(!Dual64::new(0.25, 1.0).same_in_every_channel(Dual64::new(0.25, -3.0)));
        assert!(!wide.same_in_every_channel(wide));
        assert!(!f64::NAN.same_structure(f64::NAN));
        assert!(Interval::from_bounds(-0.0, 0.0).same_structure(Interval::from_bounds(0.0, 0.0)));
    }

    /// `Span`'s fields are private (that is the point), so the
    /// locator's answer is compared as the pair of indices it names.
    fn indices(set: Option<SpanSet<'_>>) -> (usize, usize) {
        let set = set.expect("a numeric value locates");
        (set.first.index(), set.last.index())
    }

    #[test]
    fn f64_locates_one_span_with_the_span_at_tie_break() {
        let k = kv();
        assert_eq!(indices(0.5.locate_spans(&k)), (2, 2));
        assert_eq!(indices(1.0.locate_spans(&k)), (3, 3));
        assert_eq!(indices(2.0.locate_spans(&k)), (3, 3));
        assert!(f64::NAN.locate_spans(&k).is_none(), "NaN located a span");
        assert!(0.5f64.enclosure_hull(0.6).is_nan());
        assert_eq!(0.5f64.point_value(), Some(0.5));
        assert_eq!(f64::NAN.point_value(), None, "NaN read as a point");
    }

    /// A structure positivity holds of every value a scalar stands for:
    /// a point by its value channel, an enclosure only when its whole
    /// bracket is above zero, and a wrapper by its value part.
    #[test]
    fn structure_positive_holds_of_every_value_the_scalar_stands_for() {
        use crate::{Interval, Sym};
        let wide = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let cases = [
            ("a positive point", 0.5f64.structure_positive(), true),
            ("zero", 0.0f64.structure_positive(), false),
            ("NaN", f64::NAN.structure_positive(), false),
            (
                "a wide positive",
                wide(0.25, 0.75).structure_positive(),
                true,
            ),
            (
                "a straddling bracket",
                wide(-0.25, 0.75).structure_positive(),
                false,
            ),
            (
                "a bracket touching zero",
                wide(0.0, 0.75).structure_positive(),
                false,
            ),
            (
                "NaI",
                Interval::from_f64(f64::NAN).structure_positive(),
                false,
            ),
            (
                "a dual over a wide positive",
                Dual::new(wide(0.25, 0.75), wide(-1.0, 1.0)).structure_positive(),
                true,
            ),
            (
                "a dual over a straddling bracket",
                Dual::new(wide(-0.25, 0.75), wide(1.0, 1.0)).structure_positive(),
                false,
            ),
            (
                "a sym over a wide positive",
                Sym::<Interval>::from_f64(0.5).structure_positive(),
                true,
            ),
            (
                "a negative dual point",
                Dual64::variable(-1.0).structure_positive(),
                false,
            ),
        ];
        for (what, got, want) in cases {
            assert_eq!(got, want, "{what}");
        }
    }

    /// The `Probe` half is behind the `probe` feature (the recording
    /// scalar is opt-in); the `Dual` half is not, so this test keeps
    /// asserting the dual value-channel in a default build rather than
    /// disappearing with the feature.
    #[test]
    fn probe_and_dual_follow_their_value_channels() {
        let k = kv();
        #[cfg(feature = "probe")]
        {
            let p = crate::k_stats::Probe(1.5);
            assert_eq!(indices(p.locate_spans(&k)), (3, 3));
        }
        let d = Dual64::variable(1.0);
        assert_eq!(indices(d.locate_spans(&k)), (3, 3));
        assert_eq!(d.point_value(), Some(1.0), "the dual's value channel");
        assert_eq!(Dual::new(f64::NAN, 1.0).point_value(), None);
        assert!(
            Dual::new(f64::NAN, 1.0).locate_spans(&k).is_none(),
            "a poisoned value channel located a span"
        );
        // Dual hulls channel-wise: over f64 channels that is poison.
        let h = Dual::new(0.25, 1.0).enclosure_hull(Dual::new(0.75, -1.0));
        assert!(h.value.is_nan() && h.deriv.is_nan());
    }

    /// `plain_constant` at each scalar: a constant answers its value;
    /// poison, a wide enclosure and a non-literal symbol each answer
    /// `None`; a dual answers as its value does.
    #[test]
    fn plain_constant_reads_only_what_is_carried_as_a_constant() {
        use crate::interval::Interval;
        use crate::sym::Sym;
        assert_eq!(2.5f64.plain_constant(), Some(2.5));
        assert_eq!(f64::NAN.plain_constant(), None);
        assert_eq!(
            <Interval as Real>::from_f64(2.5).plain_constant(),
            Some(2.5)
        );
        assert_eq!(Interval::from_bounds(1.0, 2.0).plain_constant(), None);
        assert_eq!(Dual64::constant(2.5).plain_constant(), Some(2.5));
        assert_eq!(Dual::new(2.5, 1.0).point_value(), Some(2.5));
        assert_eq!(Dual::new(2.5, 1.0).plain_constant(), Some(2.5));
        let lit = <Sym<f64> as Real>::from_f64;
        assert_eq!(lit(2.5).plain_constant(), Some(2.5));
        assert_eq!(<Sym<f64> as Real>::one().plain_constant(), Some(1.0));
        let computed = lit(1.25) + lit(1.25);
        assert_eq!(computed.point_value(), Some(2.5));
        assert_eq!(computed.plain_constant(), None);
    }
}
