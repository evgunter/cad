//! The §6.1 point-projection policy both halves of the crate
//! implement (The NURBS Book §6.1, pp. 229–234).
//!
//! Projecting a point onto a NURBS **curve** and onto a NURBS
//! **surface** are two Newton iterations of different dimension — one
//! orthogonality condition against two, a scalar derivative against a
//! 2×2 Jacobian — so the iterations themselves live in
//! [`crate::curves::projection`] and [`crate::surfaces::projection`].
//! Everything below is what the two share, and it is stated here
//! once: neither half restates it, and neither may hold a private
//! copy of a constant. Each half's module docs give this policy's
//! dimension-specific *reading* — what "a seed per span" means over a
//! span versus over a span cell, which quantities the acceptance
//! conditions test, and which residuals ride the result.
//!
//! # This is C6's f64 lane — structure machinery, with a lifted payload
//!
//! Projection *selects* a parameter (structure); it decides no
//! topology. The **selection** is `f64` with raw comparisons under
//! C6's pinning rule, deterministic per D9: fixed constants, fixed
//! seeding, fixed iteration policy, no data-dependent iteration order.
//! The certification of whatever a consumer builds from the foot point
//! is the consumer's, at its own scalar (C2).
//!
//! # `f64` structure, `T` payload
//!
//! Both halves follow the ratified **f64-structure + T-lift** pattern:
//!
//! - the seeding sweep and the Newton iteration read the payload
//!   through **bracket midpoints** ([`mid`]) and run in `f64`, so on
//!   finite arithmetic the selected parameter is bitwise what an
//!   `f64`-only iteration produces;
//! - the returned projection is then **evaluated at `T`** at that
//!   selected parameter, so the foot and its distance are the
//!   consumer's own scalar — an enclosure on the
//!   interval lane, which is what makes a rung-3 certificate against a
//!   NURBS operand exist there at all.
//!
//! Every parameter the search hands `T` (a sweep sample, an iterate, a
//! step) enters through `Real::from_computed`: at `Sym` it is an
//! unknown, never the constant its bits spell.
//!
//! The bound is the sole-bound `T: Bounds` the discipline reserves for
//! certification/driver code (`geom_core::real`'s scope rule): reading
//! a bracket to *select* a parameter is the driver half of that rule,
//! and nothing here decides.
//!
//! A note on what the lift does NOT claim: Newton at the interval
//! scalar would be a different algorithm (interval Newton with
//! existence tests), and this is deliberately not that. The iteration
//! is a search for structure; the honesty is entirely in the residuals
//! it reports, which are reported at the consumer's scalar.
//!
//! # Honesty (C2 limb 1): the distance is the residual
//!
//! Newton converges to *stationary points* of the distance, so a
//! deliberately bad seed can converge to a far branch or sheet with a
//! tiny orthogonality residual and a large distance; and at a
//! degenerate parameterization point (a vanishing partial — a cusp, a
//! collapsed row of control points) the cosine condition is met with a
//! trivially-zero orthogonality residual. **The distance rides the
//! result**, and it is the residual a consumer bands: a foot is a point
//! of the curve or surface at every exit, boundary clamps included, so
//! its distance bounds the query point's true distance above. A wrong
//! branch or sheet fails the band; nothing reads smaller than the
//! truth. Neither half decides anything; both report. Each half's docs
//! name its own residual set and its planted-fixture rows.
//!
//! # Where Newton stops
//!
//! An iteration **settles** on the cosine condition, or where its
//! iterates repeat: Newton in `f64` is a deterministic map, so an iterate
//! it has held before is a cycle no further step leaves, and the run has
//! gone as far as the arithmetic takes it. An exact zero step is the
//! cycle of one (a clamp at the domain's edge pins the parameter, or the
//! iterate is Newton's fixed point), and the foot is that iterate; on a
//! longer cycle it is the cycle's iterate whose step is shortest
//! (`Held`). No length is compared
//! with a threshold, so a point off a surface by less than the
//! coordinates can resolve settles where its iterates circle, as a point
//! near the origin does.
//!
//! Otherwise it **stops short** ([`ProjectionStop`]): its arithmetic
//! degenerates, or its budget runs out before an iterate repeats. A run
//! a kilometre out may wander within its rounding for the whole budget
//! without repeating, and cannot tell that from a run still on its way.
//!
//! # Stopping short
//!
//! Never a best-effort answer: each half returns its own typed refusal,
//! naming the stop and carrying the **best iterate** it held, the one
//! whose step is shortest (`Held`). That iterate is a point of
//! the curve or surface, so its distance bounds the query point's
//! distance from the curve or surface above, and nothing tighter: a
//! consumer that reads it ([`crate::NurbsSurface::stopped_at`],
//! `NurbsCurve3::stopped_at`) can show the point within its band of the
//! curve or surface, and nothing else. A larger distance is no miss.
//!
//! # Scalars
//!
//! `::project` and `::project_from_seed` bound
//! `T: `[`geom_core::CertifiedBounds`], so a dual scalar cannot reach
//! them. The reason is not that they certify — it is that they get the
//! ANSWER wrong: [`mid`] selects the foot parameter and the two
//! `Projection` types store it as `f64`, so at a dual the foot and the
//! distance come back as partials at a frozen `t*`,
//! missing the term each type's own docs name. The bound makes that
//! answer unreachable; it does not make it right, and issue **#874**
//! stays open for the fix that would.
//!
//! ```
//! use geom::NurbsCurve3;
//! use geom_core::Point3;
//! fn admitted(c: &NurbsCurve3<f64>, p: Point3<f64>) {
//!     let _ = c.project(p);
//! }
//! ```
//!
//! ```compile_fail,E0599
//! use geom::NurbsCurve3;
//! use geom_core::{Dual64, Point3};
//! fn evicted(c: &NurbsCurve3<Dual64>, p: Point3<Dual64>) {
//!     let _ = c.project(p);
//! }
//! ```
//!
//! ```compile_fail,E0599
//! use geom::NurbsSurface;
//! use geom_core::{Dual64, Point3};
//! fn evicted(s: &NurbsSurface<Dual64>, p: Point3<Dual64>) {
//!     let _ = s.project_from_seed(p, 0.5, 0.5);
//! }
//! ```
//!
//! [`project_seed`](crate::NurbsCurve3::project_seed) is deliberately NOT on
//! that bound. It returns `f64`, so it carries no tangent to be wrong
//! about — and its returning `f64` is what freezes `t*` in the first
//! place.
//!
//! ```
//! use geom::NurbsCurve3;
//! use geom_core::{Dual64, Point3};
//! fn still_admitted(c: &NurbsCurve3<Dual64>, p: Point3<Dual64>) -> f64 {
//!     c.project_seed(p)
//! }
//! ```

use geom_core::Bounds;

/// Fixed Newton iteration cap (D9 — never data-dependent).
pub const PROJECT_MAX_ITERS: usize = 32;

/// Fixed seed count per span **per parameter direction** (each half's
/// module docs carry its seeding rule): a curve span gets this many
/// seeds, a surface span cell gets this many squared.
pub const PROJECT_SEEDS_PER_SPAN: usize = 8;

/// **Why an iteration stopped short of a foot** (module docs, "Where
/// Newton stops").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionStop {
    /// The arithmetic degenerated: an iterate with no span, or a step
    /// that is not a number.
    Degenerate,
    /// The budget, [`PROJECT_MAX_ITERS`] steps, ran out.
    Budget,
}

impl core::fmt::Display for ProjectionStop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Degenerate => "its arithmetic degenerated",
            Self::Budget => "its budget ran out",
        })
    }
}

/// **The iterates a run has held** (module docs, "Where Newton stops"):
/// each with its distance from the query point and the length of the
/// step taken from it, at most [`PROJECT_MAX_ITERS`], one a step. An
/// iterate whose distance or step is not a number is not held.
///
/// Among held iterates, the foot is the one whose step is shortest:
/// Newton's step is its own first-order reading of how far an iterate
/// stands from the foot along the curve or surface, where the distance
/// from the query point moves only to second order.
pub(crate) struct Held<P: Copy + PartialEq> {
    held: [Option<(P, f64, f64)>; PROJECT_MAX_ITERS],
    count: usize,
}

impl<P: Copy + PartialEq> Held<P> {
    pub(crate) const fn new() -> Self {
        Self {
            held: [None; PROJECT_MAX_ITERS],
            count: 0,
        }
    }

    /// Holds `at`, standing `distance` from the query point, whose step
    /// is `step` long.
    pub(crate) fn hold(&mut self, at: P, distance: f64, step: f64) {
        if distance.is_nan() || step.is_nan() {
            return;
        }
        if let Some(slot) = self.held.get_mut(self.count) {
            *slot = Some((at, distance, step));
            self.count += 1;
        }
    }

    /// Where `next` is an iterate already held, the foot of the cycle it
    /// closes: its iterate with the shortest step, from that iterate on.
    pub(crate) fn cycle(&self, next: P) -> Option<P> {
        let held = &self.held[..self.count];
        let first = held
            .iter()
            .position(|h| h.is_some_and(|(p, ..)| p == next))?;
        Self::shortest_of(&held[first..]).map(|(at, _)| at)
    }

    /// The held iterate with the shortest step, and its distance.
    pub(crate) fn shortest(&self) -> Option<(P, f64)> {
        Self::shortest_of(&self.held[..self.count])
    }

    fn shortest_of(held: &[Option<(P, f64, f64)>]) -> Option<(P, f64)> {
        held.iter()
            .flatten()
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|&(at, distance, _)| (at, distance))
    }
}

/// Cosine-zero threshold, dimensionless (the Book's ε₂ role):
/// `|g| ≤ ε₂·|C′|·|C − P|` is `|cos ∠(C′, C − P)| ≤ ε₂`, and the
/// surface half tests the same quantity in both parameter directions.
pub const PROJECT_EPS_COSINE: f64 = 1e-12;

/// The bracket midpoint of a scalar — the **structure read** both
/// seeding sweeps and both Newton iterations run on.
///
/// It reads the bracket through [`geom_core::bracket_mid`],
/// `lo + ½(hi − lo)`, and not through `½(lo + hi)`; at `f64` (where `lo`
/// = `hi` = the value) it is then the identity on every finite input.
///
/// **It is not the identity on a non-finite one, and that is
/// load-bearing.** At `x = ±∞` the form is `∞ + 0.5·(∞ − ∞)` = NaN, so
/// an overflowed residual reaches the acceptance tests as NaN, loses
/// every comparison, and falls out to the typed inconclusive refusal
/// rather than being reported as a converged foot at infinite
/// distance. Poison behaves the same way and for the same reason:
/// poison never selects. `crates/geom/tests/curves/projection.rs`'s
/// overflow row pins that exit through the public door, with finite
/// control points.
///
/// The one other departure from the identity is `mid(-0.0) = +0.0`;
/// every consumer here either takes `.abs()` of the result or divides
/// it into a difference that is insensitive to the sign of zero.
///
/// **At a dual scalar this is where the derivative channel leaves, and
/// here that costs something.** `Bounds for Dual` is the value channel's
/// bracket with the tangent discarded, so `mid` hands both halves an
/// `f64` that they then FREEZE — into the iteration, and into the
/// returned foot parameter.
///
/// **Freezing a selection is free exactly while the selected quantity is
/// LOCALLY CONSTANT in the input**, which is why the same move is
/// correct throughout `geom_core`: a span index, `floor`'s plateau
/// factor, a `min`/`max` branch pick and `copysign`'s sign all hold
/// their value over a neighbourhood, so the derivative they would carry
/// is zero anyway. **A Newton foot parameter is the other kind.**
/// `t*(p)` is a smooth implicit function of the input — it moves with
/// every control point and with the query point — so freezing it drops
/// `dt*/dp` and every quantity built on `t*` loses that term. The value
/// channel is unaffected either way (D9). The two `Projection` types say
/// which of their fields this reaches and how far; the defect and its
/// dispositions are issue #874. **Not an as-of-date claim** —
/// `geom/tests/dual_foot_tangent.rs` pins the reported tangents and goes
/// red the day #874 moves them.
// sole-bounds: selection — the freeze site itself, and the home of the locally-constant condition
// DL5(b) turns on (#874)
pub(crate) fn mid<T: Bounds>(v: T) -> f64 {
    geom_core::bracket_mid((v.lo(), v.hi()))
}
