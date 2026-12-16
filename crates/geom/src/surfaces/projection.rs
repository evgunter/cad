//! Point projection / inversion onto NURBS **surfaces** (The NURBS Book
//! §6.1, pp. 229–234, the surface half) — the C2.1 foot-point machinery
//! for the limb-1 residual of a rung-3 cache whose operand has no
//! implicit form.
//!
//! This is the surface analogue of [`crate::curves::projection`] and
//! implements the same contract: both halves take their iteration
//! budget, seed schedule and acceptance thresholds from
//! `crate::projection_policy`, which is the one place that policy is
//! declared. What differs is dimension — two orthogonality conditions
//! instead of one, solved through a 2×2 Jacobian instead of a scalar
//! derivative — and that is why the iteration is written here rather
//! than shared.
//!
//! # This half's reading of the shared policy
//!
//! `crate::projection_policy` carries the policy itself — the C6 `f64`
//! lane, the `f64`-structure + `T`-payload lift, the honesty contract,
//! and the four constants named below, declared once for both halves.
//! What follows is what that policy means in two parameters.
//!
//! - **Seeding rule**: over every nonempty span **cell** (u-span ×
//!   v-span), in ascending `(span_u, span_v)` order, evaluate the
//!   squared distance to `P` on a
//!   [`PROJECT_SEEDS_PER_SPAN`]² grid placed uniformly across
//!   the cell **including all four edges**; the seed is the first
//!   strict minimum (ascending scan, `<`) — ties keep the earlier
//!   parameter pair, NaN distances never win.
//! - **Newton** on the two orthogonality conditions
//!   `f = S_u·r = 0`, `g = S_v·r = 0` with `r = S(u,v) − P`
//!   (the Book's Eqs. 6.5–6.6), Jacobian
//!
//!   ```text
//!   J = [ |S_u|² + S_uu·r    S_u·S_v + S_uv·r ]
//!       [ S_u·S_v + S_uv·r   |S_v|² + S_vv·r  ]
//!   ```
//!
//!   solved by the explicit 2×2 inverse (fixed order, no pivoting), at
//!   most [`PROJECT_MAX_ITERS`] steps, each clamped to the knot
//!   domain rectangle (clamped-v1 surfaces; periodic wraparound is a
//!   designed absence until the periodic form exists).
//! - **Settling**: the Book's *cosine* condition, **both** directions
//!   `|S_u·r| ≤ ε₂·|S_u|·|r|` **and** `|S_v·r| ≤ ε₂·|S_v|·|r|` with
//!   ε₂ = [`PROJECT_EPS_COSINE`]; or an exact zero step through the
//!   chart, `|Δu·S_u + Δv·S_v| = 0` (a domain-edge foot settles there:
//!   the clamp pins the parameters); or an iterate repeated, at the
//!   best iterate of the cycle it closes.
//! - **Stopping short** (`crate::projection_policy`, "Where Newton
//!   stops"): degenerate arithmetic or the budget end the run in the typed [`SurfaceProjectionInconclusive`], which
//!   carries the best iterate, a distance bound from above and
//!   nothing tighter — never a foot.
//!
//! # Honesty, in two parameters
//!
//! The shared contract is `crate::projection_policy`'s. The residual
//! the [`SurfaceProjection`] carries is `distance`. A foot is a point of
//! the surface at every exit, so `distance` bounds the query point's
//! distance from the surface above: a far sheet, a domain-edge clamp
//! and a degenerate chart point (`|S_u| = 0`, e.g. a collapsed row of
//! control points, where the cosine test meets a trivially-zero
//! residual) each read a distance no smaller than the true one.

use geom_core::{Bounds, CertifiedBounds, Point3, Readable, Real};

use crate::projection_policy::{
    Held, PROJECT_EPS_COSINE, PROJECT_MAX_ITERS, PROJECT_SEEDS_PER_SPAN, ProjectionStop, mid,
};
use crate::surfaces::NurbsSurface;

/// A converged surface foot point with its certified distance (C2.1;
/// the module docs' honesty section).
///
/// **At `T = Dual` every `T`-valued field here carries a partial
/// derivative rather than a total one — issue #874.** `u` and `v` are
/// selected as `f64` and frozen (`crate::projection_policy::mid`), so each field
/// is differentiated at fixed `(u*, v*)` and is short by the two
/// `∂/∂u × du*/dp` and `∂/∂v × dv*/dp` terms a frozen parameter cannot
/// produce — `S_u`, `S_v` for `foot`; `S_u·r/|r|` and `S_v·r/|r|` for
/// `distance`.
///
/// **The iteration bounds `distance`'s dropped terms on ONE of its two
/// exits** — the *cosine* one, where its coefficients
/// are the acceptance quantities in both directions and the dropped terms
/// are at most `ε₂·|S_u|·|du*/dp|` and `ε₂·|S_v|·|dv*/dp|`. The
/// *cycle* exit (a zero step its cycle of one) fires at any foot whose
/// iterates repeat rather than only at a domain edge, and holds no
/// orthogonality condition.
/// Every VALUE channel is the plain-`T` run's bit-identically (D9); only
/// the tangents are at stake; `geom/tests/dual_foot_tangent.rs` pins it.
/// The curve half's type carries the same analysis in one parameter.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceProjection<T: Real> {
    /// The foot parameter `u*` (inside the u knot domain) — **`f64`
    /// structure**: a selected parameter, not a certified quantity.
    pub u: f64,
    /// The foot parameter `v*` (inside the v knot domain) — `f64`
    /// structure, same reason.
    pub v: f64,
    /// The surface point `S(u*, v*)`, evaluated at the consumer's
    /// scalar.
    pub foot: Point3<T>,
    /// `|S(u*,v*) − P|` in meters — the nearness residual, at `T`.
    pub distance: T,
    /// Newton steps consumed (diagnostic structure).
    pub iterations: usize,
}

/// **The typed refusal of a run that stopped short of a foot**
/// (`crate::projection_policy`, "Stopping short"): the stop, and the
/// best iterate the run held, whose distance bounds the query
/// point's distance from the surface above and nothing tighter
/// ([`NurbsSurface::stopped_at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceProjectionInconclusive {
    /// Newton steps consumed.
    pub iterations: usize,
    /// What stopped the run.
    pub stop: ProjectionStop,
    /// The best iterate's `u` (NaN where the run held none).
    pub best_u: f64,
    /// The best iterate's `v` (NaN where the run held none).
    pub best_v: f64,
    /// `|S − P|` there, read at `f64` (NaN where the run held none).
    pub best_distance: f64,
}

impl core::fmt::Display for SurfaceProjectionInconclusive {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "surface projection stopped short after {} iterations, as {}: its best \
             iterate is (u, v) = ({}, {}), at distance {}",
            self.iterations,
            self.stop,
            Readable(self.best_u),
            Readable(self.best_v),
            Readable(self.best_distance)
        )
    }
}

impl core::error::Error for SurfaceProjectionInconclusive {}

/// The seeding sweep is not a certification door and keeps the sole
/// bracket bound — `crate::projection_policy`'s `# Scalars` for why.
impl<T: Bounds> NurbsSurface<T> {
    /// The fixed-count seeding sweep (module docs: the seeding rule).
    /// Public for warm-start consumers (the PR 7 marcher and its
    /// subdivision seeds) and for the planted wrong-sheet fixtures.
    pub fn project_seed(&self, p: Point3<T>) -> (f64, f64) {
        let (ku, kv) = (self.knots_u_f64_interim(), self.knots_v_f64_interim());
        let mut best = (ku.domain().0, kv.domain().0);
        let mut best_d2 = f64::INFINITY;
        for iu in ku.first_span()..=ku.last_span() {
            let (a0, a1) = (ku.knots()[iu], ku.knots()[iu + 1]);
            for iv in kv.first_span()..=kv.last_span() {
                // Emptiness check, span validation and window
                // construction are one step in both directions; the
                // window is then reused for all `SEEDS_PER_SPAN²`
                // evaluations below.
                let Some(win) = self.window(iu, iv) else {
                    continue;
                };
                let (b0, b1) = (kv.knots()[iv], kv.knots()[iv + 1]);
                for i in 0..PROJECT_SEEDS_PER_SPAN {
                    #[allow(clippy::cast_precision_loss)]
                    let fu = i as f64 / (PROJECT_SEEDS_PER_SPAN - 1) as f64;
                    let u = a0 + (a1 - a0) * fu;
                    // from_computed: owed(project-seed-evaluates-at-computed-places-under-a-bound-that-admits-a-dual) — project_seed:
                    //   a sweep's place under a bound that admits a dual
                    let tu = T::from_computed(u);
                    for j in 0..PROJECT_SEEDS_PER_SPAN {
                        #[allow(clippy::cast_precision_loss)]
                        let fv = j as f64 / (PROJECT_SEEDS_PER_SPAN - 1) as f64;
                        let v = b0 + (b1 - b0) * fv;
                        // from_computed: owed(project-seed-evaluates-at-computed-places-under-a-bound-that-admits-a-dual) — project_seed:
                        //   a sweep's place under a bound that admits a dual
                        let d = win.eval_in_span(tu, T::from_computed(v)) - p;
                        let d2 = mid(d.dot(d));
                        // Strict `<`: first minimum wins, NaN never does.
                        if d2 < best_d2 {
                            best_d2 = d2;
                            best = (u, v);
                        }
                    }
                }
            }
        }
        best
    }
}

impl<T: CertifiedBounds> NurbsSurface<T> {
    /// Projects `p` onto the surface: the fixed seeding sweep (module
    /// docs) followed by [`Self::project_from_seed`]. Deterministic
    /// bit-for-bit per D9.
    ///
    /// # Errors
    ///
    /// [`SurfaceProjectionInconclusive`] when Newton's fixed budget
    /// expires without meeting an acceptance condition (a NaN input
    /// point lands here too — poison converges nowhere).
    pub fn project(
        &self,
        p: Point3<T>,
    ) -> Result<SurfaceProjection<T>, SurfaceProjectionInconclusive> {
        let (u, v) = self.project_seed(p);
        self.project_from_seed(p, u, v)
    }

    /// Newton on the two orthogonality conditions from an explicit seed
    /// — the raw entry behind [`Self::project`] (module docs: iteration
    /// policy, acceptance conditions, clamping, honesty). A bad seed
    /// converges to whatever stationary point it converges to; the
    /// carried distance stays honest, which is the point.
    ///
    /// # Errors
    ///
    /// [`SurfaceProjectionInconclusive`] on budget expiry or a
    /// degenerate/poisoned Newton system.
    pub fn project_from_seed(
        &self,
        p: Point3<T>,
        seed_u: f64,
        seed_v: f64,
    ) -> Result<SurfaceProjection<T>, SurfaceProjectionInconclusive> {
        let (ulo, uhi) = self.knots_u_f64_interim().domain();
        let (vlo, vhi) = self.knots_v_f64_interim().domain();
        let mut u = seed_u.clamp(ulo, uhi);
        let mut v = seed_v.clamp(vlo, vhi);
        let mut iterations = 0usize;
        let mut held = Held::new();
        crate::probe_trace::begin(true, (ulo, uhi), (vlo, vhi));
        let stop = loop {
            if iterations == PROJECT_MAX_ITERS {
                break ProjectionStop::Budget;
            }
            // A NaN seed has no window.
            let Some(win) = self.window_at(u, v) else {
                break ProjectionStop::Degenerate;
            };
            // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — project_from_seed:
            //   Newton's iterate, the foot project returns
            let j = win.ders_in_span(T::from_computed(u), T::from_computed(v));
            let r = j.point - p;
            // The iteration reads structure through the brackets; the
            // T-valued jet above is what the accepted payload is built
            // from (module docs: f64 structure, T payload).
            let dist = mid(r.norm());
            let fu = mid(j.du.dot(r));
            let fv = mid(j.dv.dot(r));
            let speed_u = mid(j.du.norm());
            let speed_v = mid(j.dv.norm());
            let settled = SurfaceProjection {
                u,
                v,
                foot: j.point,
                distance: r.norm(),
                iterations,
            };
            // Settled: the two cosines together.
            if fu.abs() <= PROJECT_EPS_COSINE * speed_u * dist
                && fv.abs() <= PROJECT_EPS_COSINE * speed_v * dist
            {
                crate::probe_trace::it(crate::probe_trace::It { u, v, dist, cos_u: fu.abs() / (speed_u * dist), cos_v: fv.abs() / (speed_v * dist), un: u, vn: v });
                crate::probe_trace::end("cos");
                return Ok(settled);
            }
            // The 2×2 Newton system, explicit inverse, fixed order.
            let a = mid(j.du.dot(j.du)) + mid(j.duu.dot(r));
            let b = mid(j.du.dot(j.dv)) + mid(j.duv.dot(r));
            let d = mid(j.dv.dot(j.dv)) + mid(j.dvv.dot(r));
            let det = a * d - b.powi(2);
            let step_u = -(d * fu - b * fv) / det;
            let step_v = -(a * fv - b * fu) / det;
            if !step_u.is_finite() || !step_v.is_finite() {
                break ProjectionStop::Degenerate;
            }
            let un = (u + step_u).clamp(ulo, uhi);
            let vn = (v + step_v).clamp(vlo, vhi);
            crate::probe_trace::it(crate::probe_trace::It { u, v, dist, cos_u: fu.abs() / (speed_u * dist), cos_v: fv.abs() / (speed_v * dist), un, vn });
            iterations += 1;
            // Settled: an exact zero step, measured in metres through the
            // chart (domain-edge feet land here), read at `f64` on the
            // speeds' brackets, as the curve's is.
            let moved = (j.du.map(mid) * (un - u) + j.dv.map(mid) * (vn - v)).norm();
            if moved == 0.0 {
                crate::probe_trace::end("zero");
                return Ok(SurfaceProjection {
                    iterations,
                    ..settled
                });
            }
            held.hold((u, v), dist, moved);
            if let Some((cu, cv)) = held.cycle((un, vn)) {
                let wide = crate::probe_trace::cycle_too_wide();
crate::probe_trace::end("cycle");
                if crate::probe_trace::cycle_stops() || wide {
                    break ProjectionStop::Budget;
                }
                if let Some(foot) = self.foot_at(p, (cu, cv), iterations) {
                    return Ok(foot);
                }
                break ProjectionStop::Degenerate;
            }
            u = un;
            v = vn;
        };
        crate::probe_trace::end(match stop { ProjectionStop::Budget => "budget", _ => "degen" });
        let ((best_u, best_v), best_distance) =
            held.shortest().unwrap_or(((f64::NAN, f64::NAN), f64::NAN));
        Err(SurfaceProjectionInconclusive {
            iterations,
            stop,
            best_u,
            best_v,
            best_distance,
        })
    }

    /// **The best iterate of a run that stopped short**, evaluated at
    /// the consumer's scalar (`crate::projection_policy`, "Stopping
    /// short"): a point of the surface and its distance from `p`, which
    /// bounds `p`'s distance from the surface above and nothing tighter.
    /// `None` where the run held no iterate. `short` is the refusal of a
    /// projection of this `p` onto this surface.
    #[must_use]
    pub fn stopped_at(
        &self,
        p: Point3<T>,
        short: &SurfaceProjectionInconclusive,
    ) -> Option<SurfaceProjection<T>> {
        self.foot_at(p, (short.best_u, short.best_v), short.iterations)
    }

    /// The surface's point at the iterate `(u, v)` as a foot of `p`, at
    /// the consumer's scalar; `None` where the iterate has no window.
    fn foot_at(
        &self,
        p: Point3<T>,
        (u, v): (f64, f64),
        iterations: usize,
    ) -> Option<SurfaceProjection<T>> {
        let win = self.window_at(u, v)?;
        // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — foot_at:
        //   an iterate a run held, the foot it returns
        let foot = win.eval_in_span(T::from_computed(u), T::from_computed(v));
        Some(SurfaceProjection {
            u,
            v,
            foot,
            distance: (foot - p).norm(),
            iterations,
        })
    }
}
