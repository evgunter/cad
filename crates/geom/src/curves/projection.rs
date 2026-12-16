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
//! - **Settling**: the Book's *cosine* condition
//!   `|g| ≤` [`PROJECT_EPS_COSINE`]`·|C′|·|C − P|`, an exact zero step
//!   along the curve, `|Δt|·|C′| = 0` (a domain-end foot settles there:
//!   the clamp pins `t`), or an iterate repeated, at the best iterate
//!   of the cycle it closes.
//! - **Stopping short** (`crate::projection_policy`, "Where Newton
//!   stops"): degenerate arithmetic or the budget end the run in the typed [`ProjectionInconclusive`], which carries
//!   the best iterate, a distance bound from above and nothing
//!   tighter — never a foot.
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

use geom_core::{Bounds, CertifiedBounds, Point2, Point3, Readable, Real};

use crate::curves::{NurbsCurve2, NurbsCurve3};
use crate::projection_policy::{
    Held, PROJECT_EPS_COSINE, PROJECT_MAX_ITERS, PROJECT_SEEDS_PER_SPAN, ProjectionStop, mid,
};

/// **The typed refusal of a run that stopped short of a foot**
/// (`crate::projection_policy`, "Stopping short"): the stop, and the
/// best iterate the run held, whose distance bounds the query
/// point's distance from the curve above and nothing tighter (each
/// curve's `stopped_at`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectionInconclusive {
    /// Newton steps consumed.
    pub iterations: usize,
    /// What stopped the run.
    pub stop: ProjectionStop,
    /// The best iterate's parameter (NaN where the run held none).
    pub best_t: f64,
    /// `|C(best_t) − P|`, read at `f64` (NaN where the run held none).
    pub best_distance: f64,
}

impl core::fmt::Display for ProjectionInconclusive {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "projection stopped short after {} iterations, as {}: its best iterate is \
             t = {}, at distance {}",
            self.iterations,
            self.stop,
            Readable(self.best_t),
            Readable(self.best_distance)
        )
    }
}

impl core::error::Error for ProjectionInconclusive {}

macro_rules! nurbs_project {
    ($Curve:ident, $Point:ident, $Projection:ident) => {
        /// A converged foot point with its certified distance (C2.1;
        /// the module docs' honesty section).
        ///
        /// **At `T = Dual` every `T`-valued field here carries a partial
        /// derivative rather than a total one — issue #874.** `t` is
        /// selected as `f64` and frozen (`crate::projection_policy::mid`), so
        /// each field is differentiated at fixed `t*` and each is short
        /// by its own `∂/∂t × dt*/dp` term: the coefficient is `C′(t*)`
        /// for `foot` and `C′·(C − P)/|C − P|` for `distance`.
        ///
        /// **The iteration bounds `distance`'s dropped term on ONE of
        /// its two exits.** Its coefficient is the
        /// cosine acceptance quantity itself, so on the *cosine* exit
        /// the dropped term is at most `ε₂·|C′|·|dt*/dp|` — small, not
        /// zero. The *cycle* exit (a zero step its cycle of one) fires at
        /// any foot whose iterates repeat — domain-end feet land there,
        /// and are not the only ones that do — and holds no
        /// orthogonality condition, so there
        /// the coefficient is bounded only by `|C′|`. Every VALUE channel is
        /// the plain-`T` run's bit-identically (D9); only the tangents
        /// are at stake, and `geom/tests/dual_foot_tangent.rs` pins both
        /// halves of that so this paragraph cannot quietly go stale.
        #[derive(Clone, Copy, Debug)]
        pub struct $Projection<T: Real> {
            /// The foot parameter `t*` (inside the knot domain) —
            /// **`f64` structure**: a selected parameter, not a
            /// certified quantity.
            pub t: f64,
            /// The curve point `C(t*)`, evaluated at the consumer's
            /// scalar.
            pub foot: $Point<T>,
            /// `|C(t*) − P|` in meters — the nearness residual, at `T`.
            pub distance: T,
            /// Newton steps consumed (diagnostic structure).
            pub iterations: usize,
        }

        /// The seeding sweep is not a certification door and keeps the
        /// sole bracket bound — module docs' `# Scalars` for why.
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
            ///
            /// # Errors
            ///
            /// [`ProjectionInconclusive`] when Newton's fixed budget
            /// expires without meeting an acceptance condition (a NaN
            /// input point lands here too — poison converges nowhere).
            pub fn project(&self, p: $Point<T>) -> Result<$Projection<T>, ProjectionInconclusive> {
                self.project_from_seed(p, self.project_seed(p))
            }

            /// Newton on the orthogonality condition from an explicit
            /// seed — the raw entry behind [`Self::project`] (module
            /// docs: iteration policy, acceptance conditions, clamping,
            /// honesty). A bad seed converges to whatever stationary
            /// point it converges to; the carried distance stays
            /// honest, which is the point.
            ///
            /// # Errors
            ///
            /// [`ProjectionInconclusive`] on budget expiry or
            /// degenerate/poisoned Newton arithmetic.
            pub fn project_from_seed(
                &self,
                p: $Point<T>,
                seed: f64,
            ) -> Result<$Projection<T>, ProjectionInconclusive> {
                let (lo, hi) = self.domain();
                let mut t = seed.clamp(lo, hi);
                let mut iterations = 0usize;
                let mut held = Held::new();
                crate::probe_trace::begin(false, (lo, hi), (0.0, 0.0));
                let stop = loop {
                    if iterations == PROJECT_MAX_ITERS {
                        break ProjectionStop::Budget;
                    }
                    // A NaN seed has no span.
                    let Some(span) = self.span_at(t) else {
                        break ProjectionStop::Degenerate;
                    };
                    // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — project_from_seed:
                    //   Newton's iterate, the foot project returns
                    let (c, c1, c2) = span.ders_in_span(T::from_computed(t));
                    let d = c - p;
                    // The iteration reads structure through the
                    // brackets; the T-valued jet above is what the
                    // accepted payload is built from (module docs:
                    // f64 structure, T payload).
                    let dist = mid(d.norm());
                    let g = mid(c1.dot(d));
                    let speed = mid(c1.norm());
                    let settled = $Projection {
                        t,
                        foot: c,
                        distance: d.norm(),
                        iterations,
                    };
                    // Settled: the cosine.
                    if g.abs() <= PROJECT_EPS_COSINE * speed * dist {
                        crate::probe_trace::it(crate::probe_trace::It { u: t, v: 0.0, dist, cos_u: g.abs() / (speed * dist), cos_v: 0.0, un: t, vn: 0.0 });
                        crate::probe_trace::end("cos");
                        return Ok(settled);
                    }
                    let gp = mid(c2.dot(d)) + mid(c1.dot(c1));
                    let step = g / gp;
                    if !step.is_finite() {
                        break ProjectionStop::Degenerate;
                    }
                    let tn = (t - step).clamp(lo, hi);
                    crate::probe_trace::it(crate::probe_trace::It { u: t, v: 0.0, dist, cos_u: g.abs() / (speed * dist), cos_v: 0.0, un: tn, vn: 0.0 });
                    iterations += 1;
                    // Settled: an exact zero step along the curve
                    // (domain-end feet land here — module docs).
                    if (tn - t) * speed == 0.0 {
                        crate::probe_trace::end("zero");
                        return Ok($Projection {
                            iterations,
                            ..settled
                        });
                    }
                    held.hold(t, dist, ((tn - t) * speed).abs());
                    if let Some(ct) = held.cycle(tn) {
                        let wide = crate::probe_trace::cycle_too_wide();
crate::probe_trace::end("cycle");
                        if crate::probe_trace::cycle_stops() || wide {
                            break ProjectionStop::Budget;
                        }
                        if let Some(foot) = self.foot_at(p, ct, iterations) {
                            return Ok(foot);
                        }
                        break ProjectionStop::Degenerate;
                    }
                    t = tn;
                };
                crate::probe_trace::end(match stop { ProjectionStop::Budget => "budget", _ => "degen" });
                let (best_t, best_distance) = held.shortest().unwrap_or((f64::NAN, f64::NAN));
                Err(ProjectionInconclusive {
                    iterations,
                    stop,
                    best_t,
                    best_distance,
                })
            }

            /// **The best iterate of a run that stopped short**,
            /// evaluated at the consumer's scalar
            /// (`crate::projection_policy`, "Stopping short"): a point of
            /// the curve and its distance from `p`, which bounds `p`'s
            /// distance from the curve above and nothing tighter. `None`
            /// where the run held no iterate. `short` is the refusal of a
            /// projection of this `p` onto this curve.
            #[must_use]
            pub fn stopped_at(
                &self,
                p: $Point<T>,
                short: &ProjectionInconclusive,
            ) -> Option<$Projection<T>> {
                self.foot_at(p, short.best_t, short.iterations)
            }

            /// The curve's point at the iterate `t` as a foot of `p`, at
            /// the consumer's scalar; `None` where `t` has no span.
            fn foot_at(&self, p: $Point<T>, t: f64, iterations: usize) -> Option<$Projection<T>> {
                let span = self.span_at(t)?;
                // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — foot_at:
                //   an iterate a run held, the foot it returns
                let foot = span.eval_in_span(T::from_computed(t));
                Some($Projection {
                    t,
                    foot,
                    distance: (foot - p).norm(),
                    iterations,
                })
            }
        }
    };
}

nurbs_project!(NurbsCurve2, Point2, Projection2);
nurbs_project!(NurbsCurve3, Point3, Projection3);
