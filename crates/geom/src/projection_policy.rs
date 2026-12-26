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
//! span versus over a span cell, how an edge is stepped, and which
//! residuals ride the result.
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
//! The search evaluates at `f64` places, through `geom::places`' two
//! steps: a sweep's sample, a number the code chose, enters through
//! `Real::from_place`, and an iterate, a number it found, through
//! `Real::from_computed`, at `Sym` an unknown and never the constant its
//! bits spell.
//!
//! The bound is `T: CertifiedBounds`: reading a bracket to *select* a
//! parameter is certification/driver code (`geom_core::real`'s scope
//! rule), nothing here decides, and a scalar that carries a tangent has no
//! place to evaluate at. A dual's geometry is searched on its value view.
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
//! tiny along-curve residual and a large distance; and at a
//! degenerate parameterization point (a vanishing partial — a cusp, a
//! collapsed row of control points) the along-curve residual divides by
//! a vanishing speed. **The distance rides the result** beside it: the
//! best iterate is a point of the curve or surface at every stop,
//! boundary clamps included, so
//! its distance bounds the query point's true distance above. A wrong
//! branch or sheet fails the band; nothing reads smaller than the
//! truth. Neither half decides anything; both report. Each half's docs
//! name its own residual set and its planted-fixture rows.
//!
//! # The residual is formed locally
//!
//! Both halves form `S − P` from the control net with `P` subtracted
//! first: they project the origin onto the net translated by `−P`, and
//! never subtract world coordinates. Where a part sits then drops out of
//! the residual: a point a micron off a surface 300 m from the origin
//! reads the same residual, to the net's own rounding, as one beside
//! the origin (the fix PR 9181 made for a crossing's root).
//!
//! # Where Newton stops
//!
//! The projector holds no tolerance. A run stops on its own progress
//! ([`ProjectionStop`]): an exact zero step (a clamp at the domain's
//! edge pins the parameter, or the iterate is Newton's fixed point), an
//! iterate it has held before, its budget, or degenerate arithmetic. A
//! stop says why the run ended and establishes nothing about where: a
//! repeat closes Newton's 2-cycle as readily as a cycle of adjacent
//! floats about a foot, and a zero step pins a clamped edge whether or
//! not the distance is stationary along it.
//!
//! # What a run hands back
//!
//! Its **best iterate** at the consumer's scalar (`T`), the held
//! iterate whose along-curve residual is least, with two residuals:
//! the distance `|r|`, and the residual's component along the curve,
//! `C′·r/|C′|`, taken on a surface per free coordinate and divided by
//! that coordinate's speed ([`Along`]). A coordinate at an end of its
//! domain is not free there: its residual says how fast the distance
//! falls moving into the domain, and a foot needs it not to fall.
//! Nothing here reads either residual against a band; a consumer does,
//! through one reading door (`geom_brep::stopped_foot`), and a foot
//! exists only where the along-curve residual is within its band. The
//! best iterate is a point of the curve or surface, so its distance
//! bounds the query point's distance above whatever the run did, and
//! `|r_tan| ≤ |r|`: a point within the band of the curve reads within
//! the band along it too.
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
//! [`project_seed`](crate::NurbsCurve3::project_seed) is on that bound
//! too. It returns `f64`, so it has no tangent to get wrong, but its
//! samples are places (`geom_core`'s README, DL5.2), which are evaluated
//! only at a scalar that carries no tangent:
//!
//! ```compile_fail,E0599
//! use geom::NurbsCurve3;
//! use geom_core::{Dual64, Point3};
//! fn evicted(c: &NurbsCurve3<Dual64>, p: Point3<Dual64>) -> f64 {
//!     c.project_seed(p)
//! }
//! ```
//!
//! ```compile_fail,E0599
//! use geom::NurbsSurface;
//! use geom_core::{Dual64, Point3};
//! fn evicted(s: &NurbsSurface<Dual64>, p: Point3<Dual64>) -> (f64, f64) {
//!     s.project_seed(p)
//! }
//! ```
//!
//! A dual's geometry seeds a search through its value view:
//!
//! ```
//! use geom::NurbsCurve3;
//! use geom_core::{Dual64, Point3, Real};
//! fn on_its_values(c: &NurbsCurve3<Dual64>, p: Point3<Dual64>) -> f64 {
//!     c.value_view().project_seed(p.map(Real::without_tangent))
//! }
//! ```

use geom_core::Bounds;

/// The site `PROJECT_MUTANT` names at compile time, which then takes
/// the reading the projection's rows hold it against ([`mutant`]).
/// `option_env!` because `scripts/gates/no-ambient-env.sh` forbids a
/// runtime read in `crates/*/src`.
const MUTANT: Option<&str> = option_env!("PROJECT_MUTANT");

/// **The projection's guarantees read wrong again, one site at a
/// time**: each site keeps a one-line hook that asks whether it is
/// named, and answers nothing unless it is. The rows that each one reds
/// name it in their docs (`geom-brep`'s `stopped_foot_rows`, and this
/// module's tests).
pub const MUTANT_SITES: [&str; 12] = [
    // The residual formed in world coordinates, `S − P` subtracted at
    // the point, as before local forming.
    "world-residual",
    // A surface edge clamps the coupled step instead of taking the
    // active-set step.
    "clamped-edge-step",
    // A surface run pressed against a seam stops there.
    "stop-at-the-seam",
    // A run that started on a side and left it is not run from the other.
    "ends-only",
    // The surface is not read for a nearer foot.
    "nearer-unread",
    // The along-curve residual read as Newton's step, `|C′|·g/g′`.
    "along-is-step",
    // The best iterate is the last held.
    "best-last",
    // The best iterate is the least distance.
    "best-least-distance",
    // No repeat ends a run.
    "no-repeat-stop",
    // No zero step ends a run.
    "no-zero-stop",
    // The reading door takes a run stopped on a repeat as a foot.
    "repeat-settles",
    // The reading door takes an end as a foot whatever its sign.
    "edge-unsigned",
];

/// Whether `site` is the one `PROJECT_MUTANT` names (module docs'
/// [`MUTANT_SITES`]). Public so the reading door's hooks in
/// `geom-brep` ask the same name.
#[doc(hidden)]
#[must_use]
pub fn mutant(site: &str) -> bool {
    debug_assert!(
        MUTANT_SITES.contains(&site),
        "an unlisted mutant site: {site}"
    );
    MUTANT == Some(site)
}

/// The Newton steps a projection takes at most, a fixed number (D9 — never
/// data-dependent).
///
/// A projection that spends them answers with the best iterate it held,
/// stopped as [`ProjectionStop::Budget`], and that iterate is the foot its
/// callers read against the band.
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`).
// work-bound: construction — the best iterate held is the foot
pub const PROJECT_MAX_ITERS: usize = 32;

/// Fixed seed count per span **per parameter direction** (each half's
/// module docs carry its seeding rule): a curve span gets this many
/// seeds, a surface span cell gets this many squared.
// work-bound: unspendable — every seed is read, and which foot the steps reach turns on how many
pub const PROJECT_SEEDS_PER_SPAN: usize = 8;

/// **Why a run stopped** (module docs, "Where Newton stops"). It says
/// nothing about the iterate the run hands back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionStop {
    /// Newton's step was exactly zero: a clamp at the domain's edge, or
    /// a fixed point.
    Zero,
    /// An iterate the run had held came round again.
    Repeat,
    /// The budget, [`PROJECT_MAX_ITERS`] steps, ran out.
    Budget,
    /// The arithmetic degenerated: an iterate with no span, or a step
    /// that is not a number.
    Degenerate,
}

impl core::fmt::Display for ProjectionStop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Zero => "its step was zero",
            Self::Repeat => "an iterate repeated",
            Self::Budget => "its budget ran out",
            Self::Degenerate => "its arithmetic degenerated",
        })
    }
}

/// **The residual along one parameter of a run's best iterate**, a
/// length at the consumer's scalar (module docs, "What a run hands
/// back").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Along<T> {
    /// The parameter is free (inside its domain): `C′·r/|C′|`, signed.
    /// A foot reads it as zero.
    Free(T),
    /// The parameter sits at an end of its domain: how fast the
    /// distance falls moving into the domain, `∓C′·r/|C′|` (negative
    /// where it rises). A foot reads it as zero or negative.
    Edge(T),
}

impl<T> Along<T> {
    /// This parameter's role at `at` in the domain `(lo, hi)`, from the
    /// signed residual `tang = C′·r/|C′|`.
    pub(crate) fn at(at: f64, (lo, hi): (f64, f64), tang: T) -> Self
    where
        T: core::ops::Neg<Output = T>,
    {
        if at == lo {
            Self::Edge(-tang)
        } else if at == hi {
            Self::Edge(tang)
        } else {
            Self::Free(tang)
        }
    }

    /// The residual, whatever the role.
    pub fn value(&self) -> &T {
        match self {
            Self::Free(t) | Self::Edge(t) => t,
        }
    }
}

impl Along<f64> {
    /// How far from a foot this parameter reads, for ranking held
    /// iterates: the free residual's size, or an edge's fall where the
    /// distance falls inward (zero where it rises). NaN stays NaN.
    pub(crate) fn off(self) -> f64 {
        match self {
            Self::Free(t) => t.abs(),
            Self::Edge(t) => {
                if t > 0.0 || t.is_nan() {
                    t
                } else {
                    0.0
                }
            }
        }
    }
}

/// **The iterates a run has held** (module docs, "What a run hands
/// back"): each with how far from a foot it reads along the curve or
/// surface ([`Along::off`], the larger over a surface's two
/// parameters), at most [`PROJECT_MAX_ITERS`]. An iterate whose
/// distance is not a number is not held; one whose residual is not (a
/// vanishing speed) is held and ranks last.
pub(crate) struct Held<P: Copy + PartialEq> {
    held: [Option<(P, f64, f64)>; PROJECT_MAX_ITERS],
    count: usize,
    seen: [Option<P>; PROJECT_MAX_ITERS],
    visited: usize,
}

impl<P: Copy + PartialEq> Held<P> {
    pub(crate) const fn new() -> Self {
        Self {
            held: [None; PROJECT_MAX_ITERS],
            count: 0,
            seen: [None; PROJECT_MAX_ITERS],
            visited: 0,
        }
    }

    /// Holds `at`, reading `off` from a foot along the curve or surface,
    /// `distance` from the point (read only by a mutant). Every iterate
    /// counts as visited for [`Self::visited`], held or not.
    pub(crate) fn hold(&mut self, at: P, off: f64, distance: f64) {
        if let Some(slot) = self.seen.get_mut(self.visited) {
            *slot = Some(at);
            self.visited += 1;
        }
        if distance.is_nan() {
            return;
        }
        // A residual that is not a number (a vanishing speed) ranks last.
        let off = if off.is_nan() { f64::INFINITY } else { off };
        if let Some(slot) = self.held.get_mut(self.count) {
            *slot = Some((at, off, distance));
            self.count += 1;
        }
    }

    /// Whether `next` is an iterate the run has visited.
    pub(crate) fn visited(&self, next: P) -> bool {
        !mutant("no-repeat-stop") && self.seen[..self.visited].contains(&Some(next))
    }

    /// The held iterate reading least far from a foot; the earliest on
    /// a tie.
    pub(crate) fn least(&self) -> Option<P> {
        let held = self.held[..self.count].iter().flatten();
        if mutant("best-last") {
            return held.last().map(|&(at, ..)| at);
        }
        let by = |&(_, off, distance): &(P, f64, f64)| {
            if mutant("best-least-distance") {
                distance
            } else {
                off
            }
        };
        held.fold(None, |best: Option<(P, f64, f64)>, h| match best {
            Some(b) if by(&b) <= by(h) => best,
            _ => Some(*h),
        })
        .map(|(at, ..)| at)
    }
}

/// The bracket midpoint of a scalar — the **structure read** both
/// seeding sweeps and both Newton iterations run on.
///
/// It reads the bracket through [`geom_core::bracket_mid`],
/// `lo + ½(hi − lo)`, and not through `½(lo + hi)`; at `f64` (where `lo`
/// = `hi` = the value) it is then the identity on every finite input.
///
/// **It is not the identity on a non-finite one, and that is
/// load-bearing.** At `x = ±∞` the form is `∞ + 0.5·(∞ − ∞)` = NaN, so
/// an overflowed distance reaches the run as NaN and is never held: the
/// run hands back no iterate rather than one at infinite distance. Poison behaves the same way and for the same reason:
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
    v.middle().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The best iterate is the one reading least far from a foot**,
    /// the earliest on a tie, and not the last held nor the nearest:
    /// red under `PROJECT_MUTANT=best-last` and `best-least-distance`.
    #[test]
    fn the_best_iterate_reads_least_far_from_a_foot() {
        let mut held = Held::new();
        held.hold(1.0, 3e-3, 1e-6);
        held.hold(2.0, 1e-9, 2e-3);
        held.hold(3.0, 1e-9, 3e-3);
        held.hold(4.0, 5e-2, 4e-3);
        held.hold(5.0, f64::NAN, 0.0);
        held.hold(6.0, 1e-12, f64::NAN);
        assert_eq!(held.least(), Some(2.0));
        assert!(held.visited(6.0) && held.visited(1.0) && !held.visited(7.0));
    }

    /// Every named mutant is a listed site.
    #[test]
    fn the_named_mutant_is_a_site() {
        assert!(
            MUTANT.is_none_or(|n| MUTANT_SITES.contains(&n)),
            "{MUTANT:?}"
        );
    }
}
