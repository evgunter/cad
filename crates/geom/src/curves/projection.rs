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
//! - **Acceptance**: the Book's *cosine* condition
//!   `|g| ≤` [`PROJECT_EPS_COSINE`]`·|C′|·|C − P|`; or the iteration's
//!   own *progress* (`crate::projection_policy`, "Where Newton stops"),
//!   read off the step's length along the curve, `|Δt|·|C′|` (a
//!   domain-end foot stops there: the clamp pins `t` and the step is
//!   zero).
//! - **Non-convergence** is the typed [`ProjectionInconclusive`]
//!   refusal — never a best-effort answer.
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
    PROJECT_EPS_COSINE, PROJECT_MAX_ITERS, PROJECT_SEEDS_PER_SPAN, Progress, mid,
};

/// The typed non-convergence refusal: Newton spent its fixed budget
/// without meeting any acceptance condition (or hit a degenerate
/// `g′`/poisoned arithmetic). Carries the last state honestly — a
/// diagnosing consumer sees where the iteration died, and nothing
/// here can be mistaken for a foot point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectionInconclusive {
    /// Newton steps consumed.
    pub iterations: usize,
    /// The last parameter iterate.
    pub last_t: f64,
    /// `|C′·(C − P)|` at `last_t` (NaN when arithmetic poisoned).
    pub last_orthogonality: f64,
    /// `|C(last_t) − P|` (NaN when arithmetic poisoned).
    pub last_distance: f64,
}

impl core::fmt::Display for ProjectionInconclusive {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "projection inconclusive after {} iterations at t = {} \
             (orthogonality {}, distance {})",
            self.iterations,
            Readable(self.last_t),
            Readable(self.last_orthogonality),
            Readable(self.last_distance)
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
        /// zero. The *progress* exit fires at any foot whose steps stop
        /// falling — domain-end feet land there, and are not the only
        /// ones that do — and holds no orthogonality condition, so there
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
                let mut last_g = f64::NAN;
                let mut last_dist = f64::NAN;
                let mut progress = Progress::new();
                while iterations < PROJECT_MAX_ITERS {
                    // A NaN seed has no span: the projection is
                    // inconclusive.
                    let Some(span) = self.span_at(t) else {
                        break;
                    };
                    // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — project_from_seed:
                    //   Newton's iterate or the foot its progress stopped at, the foot project returns
                    let (c, c1, c2) = span.ders_in_span(T::from_computed(t));
                    let d = c - p;
                    // The iteration reads structure through the
                    // brackets; the T-valued jet above is what the
                    // accepted payload is built from (module docs:
                    // f64 structure, T payload).
                    let dist = mid(d.norm());
                    let g = mid(c1.dot(d));
                    last_g = g;
                    last_dist = dist;
                    let speed = mid(c1.norm());
                    // Acceptance: the cosine.
                    if g.abs() <= PROJECT_EPS_COSINE * speed * dist {
                        return Ok($Projection {
                            t,
                            foot: c,
                            distance: d.norm(),
                            iterations,
                        });
                    }
                    let gp = mid(c2.dot(d)) + mid(c1.dot(c1));
                    let step = g / gp;
                    if !step.is_finite() {
                        break;
                    }
                    let tn = (t - step).clamp(lo, hi);
                    iterations += 1;
                    // Acceptance: the iteration's progress (domain-end
                    // feet land here — module docs).
                    if dist <= 1e-13 || ((tn - t) * speed).abs() <= 1e-13 { if let Ok(path) = std::env::var("LS_MARK") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let a: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with('-')).collect(); let _ = writeln!(f, "proj-old-c\t{}", a.join(" ")); } } }
                    if std::env::var("LS_DBG").is_ok() { eprintln!("DBC it={iterations} t={t:e} dist={dist:e} moved={:e} tn={tn:e}", ((tn - t) * speed).abs()); }
                    if let Some(at) = progress.read(t, dist, ((tn - t) * speed).abs()) {
                        let Some(span) = self.span_at(at) else {
                            break;
                        };
                        // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — project_from_seed:
                        //   Newton's iterate or the foot its progress stopped at, the foot project returns
                        let c = span.eval_in_span(T::from_computed(at));
                        let d = c - p;
                        let dist = d.norm();
                        if !mid(dist).is_nan() {
                            return Ok($Projection {
                                t: at,
                                foot: c,
                                distance: dist,
                                iterations,
                            });
                        }
                        break;
                    }
                    t = tn;
                }
                Err(ProjectionInconclusive {
                    iterations,
                    last_t: t,
                    last_orthogonality: last_g.abs(),
                    last_distance: last_dist,
                })
            }
        }
    };
}

nurbs_project!(NurbsCurve2, Point2, Projection2);
nurbs_project!(NurbsCurve3, Point3, Projection3);
