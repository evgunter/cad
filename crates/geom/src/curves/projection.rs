//! Point projection / inversion onto NURBS curves (The NURBS Book
//! §6.1, pp. 229–234) — the C2.1 foot-point machinery: Newton on the
//! orthogonality condition `g(t) = C′(t)·(C(t) − P)`, with the
//! [`Projection3`]/[`Projection2`] **carrying their own certified
//! distance** so a bad projection cannot launder a bad cache — the
//! consumer re-checks it through its own Decide/band machinery; this
//! module pins its presence and honesty.
//!
//! # This half's reading of the shared policy
//!
//! `crate::projection_policy` carries the policy itself — the C6 `f64`
//! lane, the `f64`-structure + `T`-payload lift, the honesty contract,
//! and the four constants named below, declared once for both halves.
//! What follows is what that policy means in one parameter.
//!
//! - **Seeding rule**: for every nonempty span, in ascending span
//!   order, evaluate the squared distance to `P` at
//!   [`PROJECT_SEEDS_PER_SPAN`] parameters placed uniformly across the
//!   span **including both ends**; the seed is the first strict
//!   minimum (ascending scan, `<`) — ties keep the earlier parameter,
//!   NaN distances never win. Fixed count, fixed placement, fixed
//!   scan order: same curve and point ⇒ same seed, bitwise.
//! - **Newton**: at most [`PROJECT_MAX_ITERS`] steps of
//!   `t ← t − g(t)/g′(t)`, `g′ = C″·(C − P) + |C′|²`, each step
//!   clamped to the knot domain (clamped-v1 curves; periodic
//!   wraparound is a designed absence until the periodic form exists).
//! - **The residual** is formed locally, on the net translated by
//!   `−P` (`crate::projection_policy`, "The residual is formed
//!   locally").
//! - **Stops** (`crate::projection_policy`, "Where Newton stops"): an
//!   exact zero step, a repeated iterate, the budget, or a degenerate
//!   step. None of them is a foot.
//! - **What it hands back**: a [`ProjectionRun3`] (or
//!   [`ProjectionRun2`]) naming the stop and carrying the best iterate,
//!   the held one whose along-curve residual is least, with its
//!   distance and that residual ([`crate::Along`]) at the consumer's
//!   scalar. An end of the domain is a foot only where the distance
//!   rises moving into the domain; the residual there says which.
//!
//! # Honesty, in one parameter
//!
//! The shared contract is `crate::projection_policy`'s. The residual
//! the projection carries is `distance`. A foot is a point of the
//! curve at every exit, so `distance` bounds the query point's
//! distance from the curve above: a far branch of a closed curve, a
//! domain-end clamp and a degenerate parameterization point
//! (`|C′| = 0`, e.g. a cusp or a stationary control layout, where the
//! cosine test meets a trivially-zero residual) each read a distance
//! no smaller than the true one. The planted wrong-branch row in
//! `tests/curves/projection.rs` pins it via
//! [`NurbsCurve3::project_from_seed`], the raw-Newton entry that exists
//! for exactly such fixtures and for warm-started consumers.

use geom_core::{Bounds, CertifiedBounds, Point2, Point3, Real};

use crate::curves::{NurbsCurve2, NurbsCurve3};
use crate::projection_policy::{
    Along, Held, PROJECT_MAX_ITERS, PROJECT_SEEDS_PER_SPAN, ProjectionStop, mid, mutant,
};

macro_rules! nurbs_project {
    ($Curve:ident, $Point:ident, $Projection:ident, $Run:ident) => {
        /// **A run's best iterate** (module docs): its parameter, the
        /// curve's point there, and its two residuals at the consumer's
        /// scalar. It is no foot until a reader has read its along-curve
        /// residual at a band (`geom_brep::stopped_foot`).
        ///
        /// **At `T = Dual` every `T`-valued field here carries a partial
        /// derivative rather than a total one — issue #874.** `t` is
        /// selected as `f64` and frozen (`crate::projection_policy::mid`), so
        /// each field is differentiated at fixed `t*` and each is short
        /// by its own `∂/∂t × dt*/dp` term: the coefficient is `C′(t*)`
        /// for `foot` and `C′·(C − P)/|C − P|` for `distance`, which is
        /// `|C′|·r_tan/|r|` with `r_tan` the along-curve residual this
        /// type carries. The run bounds nothing; where a reader has read
        /// `r_tan` within its band, the dropped term of `distance` is at
        /// most `|C′|·ε/|r|·|dt*/dp|` there. Every VALUE channel is the
        /// plain-`T` run's bit-identically (D9); only the tangents are
        /// at stake, and `geom/tests/dual_foot_tangent.rs` pins both
        /// halves of that so this paragraph cannot quietly go stale.
        #[derive(Clone, Copy, Debug)]
        pub struct $Projection<T: Real> {
            /// The iterate's parameter (inside the knot domain) —
            /// **`f64` structure**: a selected parameter, not a
            /// certified quantity.
            pub t: f64,
            /// The curve point `C(t)`, evaluated at the consumer's
            /// scalar.
            pub foot: $Point<T>,
            /// `|C(t) − P|` in meters, formed locally, at `T`.
            pub distance: T,
            /// The residual along the curve there ([`Along`]), in meters,
            /// at `T`.
            pub along: Along<T>,
        }

        /// **A projection run** (module docs): why it stopped, its
        /// steps, and its best iterate, `None` where it held none (a NaN
        /// point or seed, a poisoned net).
        #[derive(Clone, Copy, Debug)]
        pub struct $Run<T: Real> {
            /// What stopped the run.
            pub stop: ProjectionStop,
            /// Newton steps consumed (diagnostic structure).
            pub iterations: usize,
            /// The best iterate, at the consumer's scalar.
            pub best: Option<$Projection<T>>,
        }

        /// The seeding sweep is not a certification door and keeps the
        /// sole bracket bound — module docs' `# Scalars` for why.
        // sole-bounds: selection — inside the projection macro body: the seed and box doors that
        // keep the sole bound, the ones that freeze a derivative having tightened to
        // CertifiedBounds
        impl<T: Bounds> $Curve<T> {
            /// The fixed-count seeding sweep (module docs: the seeding
            /// rule). Public for warm-start consumers and the planted
            /// wrong-branch fixtures; `project` = this + Newton.
            pub fn project_seed(&self, p: $Point<T>) -> f64 {
                let kv = self.knots_f64_interim();
                let mut best_t = kv.domain().0;
                let mut best_d2 = f64::INFINITY;
                for index in kv.first_span()..=kv.last_span() {
                    // Emptiness check and span validation are one step.
                    let Some(span) = self.span(index) else {
                        continue;
                    };
                    let (u0, u1) = (kv.knots()[index], kv.knots()[index + 1]);
                    for j in 0..PROJECT_SEEDS_PER_SPAN {
                        #[allow(clippy::cast_precision_loss)]
                        let frac = j as f64 / (PROJECT_SEEDS_PER_SPAN - 1) as f64;
                        let t = u0 + (u1 - u0) * frac;
                        // from_computed: owed(project-seed-evaluates-at-computed-places-under-a-bound-that-admits-a-dual) — project_seed:
                        //   a sweep's place under a bound that admits a dual
                        let d = span.eval_in_span(T::from_computed(t)) - p;
                        let d2 = mid(d.dot(d));
                        // Strict `<`: first minimum wins, NaN never does.
                        if d2 < best_d2 {
                            best_d2 = d2;
                            best_t = t;
                        }
                    }
                }
                best_t
            }
        }

        impl<T: CertifiedBounds> $Curve<T> {
            /// Projects `p` onto the curve: the fixed seeding sweep
            /// (module docs) followed by [`Self::project_from_seed`].
            /// Deterministic bit-for-bit per D9.
            #[must_use]
            pub fn project(&self, p: $Point<T>) -> $Run<T> {
                self.project_from_seed(p, self.project_seed(p))
            }

            /// Newton on the orthogonality condition from an explicit
            /// seed — the raw entry behind [`Self::project`] (module
            /// docs). A bad seed ends wherever it ends; the run's best
            /// iterate carries its residuals, which is the point.
            #[must_use]
            pub fn project_from_seed(&self, p: $Point<T>, seed: f64) -> $Run<T> {
                // The net translated by −P, so the residual is formed
                // locally (module docs).
                let (local, from) = if mutant("world-residual") {
                    (self.clone(), p)
                } else {
                    (
                        self.map_points(|q| $Point::origin() + (q - p)),
                        $Point::origin(),
                    )
                };
                let domain = self.domain();
                let (lo, hi) = domain;
                let mut t = seed.clamp(lo, hi);
                let mut iterations = 0usize;
                let mut held = Held::new();
                let stop = loop {
                    if iterations == PROJECT_MAX_ITERS() {
                        break ProjectionStop::Budget;
                    }
                    // A NaN seed has no span.
                    let Some(span) = local.span_at(t) else {
                        break ProjectionStop::Degenerate;
                    };
                    // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — project_from_seed:
                    //   Newton's iterate, the foot project returns
                    let (c, c1, c2) = span.ders_in_span(T::from_computed(t));
                    let r = c - from;
                    // The iteration reads structure through the
                    // brackets; the T-valued jet is what the best
                    // iterate is built from (module docs: f64
                    // structure, T payload).
                    let g = mid(c1.dot(r));
                    let speed = mid(c1.norm());
                    // A vanishing speed (a cusp) leaves the product, the
                    // distance's gradient along the curve, exactly zero.
                    let tang = if speed == 0.0 { g } else { g / speed };
                    held.hold(t, Along::at(t, domain, tang).off(), mid(r.norm()));
                    let gp = mid(c2.dot(r)) + mid(c1.dot(c1));
                    let step = g / gp;
                    if !step.is_finite() {
                        break ProjectionStop::Degenerate;
                    }
                    let tn = (t - step).clamp(lo, hi);
                    iterations += 1;
                    if tn == t && !mutant("no-zero-stop") {
                        break ProjectionStop::Zero;
                    }
                    if held.visited(tn) {
                        break ProjectionStop::Repeat;
                    }
                    t = tn;
                };
                $Run {
                    stop,
                    iterations,
                    best: held.least().and_then(|t| self.iterate_at(&local, from, t)),
                }
            }

            /// The iterate `t` at the consumer's scalar: the curve's
            /// point, the distance and the along-curve residual, both
            /// formed on `local` (this net translated by the query
            /// point's negative); `None`
            /// where `t` has no span.
            fn iterate_at(&self, local: &Self, from: $Point<T>, t: f64) -> Option<$Projection<T>> {
                // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — iterate_at:
                //   an iterate a run held, the best one it returns
                let at = T::from_computed(t);
                let (c, c1, c2) = local.span_at(t)?.ders_in_span(at);
                let r = c - from;
                let tang = if mutant("along-is-step") {
                    c1.norm() * c1.dot(r) / (c2.dot(r) + c1.dot(c1))
                } else if mid(c1.norm()) == 0.0 {
                    c1.dot(r)
                } else {
                    c1.dot(r) / c1.norm()
                };
                Some($Projection {
                    t,
                    foot: self.span_at(t)?.eval_in_span(at),
                    distance: r.norm(),
                    along: Along::at(t, self.domain(), tang),
                })
            }
        }
    };
}

nurbs_project!(NurbsCurve2, Point2, Projection2, ProjectionRun2);
nurbs_project!(NurbsCurve3, Point3, Projection3, ProjectionRun3);
