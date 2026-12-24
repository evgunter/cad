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
//!   solved by the explicit 2×2 inverse (fixed order, no pivoting). A
//!   coordinate on an edge of the domain rectangle where the distance
//!   falls out of the domain (`−f` points out) is held there, and the
//!   step is taken on the free coordinate alone (the active-set step,
//!   `u ← u − f/J₁₁` or `v ← v − g/J₂₂`); at a corner where both are
//!   held, the step is zero; any step is clamped to the rectangle.
//! - **A seam.** A run ends pressed against a side where the foot is past
//!   it. The surface may go on from the opposite side, so where the two
//!   sides stand no farther apart there than the point is off, or the
//!   opposite one is nearer, the run is run again from that one and the
//!   nearer is kept ([`NurbsSurface::project_across`]). A run that
//!   started on a side is run from the opposite one too, wherever it
//!   ended: at a crease a point beside one side falls into the net from
//!   both. The seeding sweep reads a seam at both its sides and keeps the
//!   first, so without this a point just past a seam's far side has no
//!   foot but the seam.
//! - **The foot returned is the nearest.** The grid and Newton can miss the
//!   near branch: at a creased seam, by a collapsed side, where the
//!   parametrisation's speed changes fast. So [`NurbsSurface::project`] ends
//!   by asking the all-answers inversion ([`NurbsSurface::invert_within`])
//!   for the feet no farther than the one it has, takes the nearest and asks
//!   again, until there is none nearer. The inversion drops a piece of the
//!   surface only where its control hull is farther off, so a point *on* the
//!   surface has its foot at itself, wherever it lies, and a point the
//!   surface comes within some band of has a foot within that band.
//!
//!   That is asked where the foot is near beside the net's size
//!   ([`NEAR_EXTENT`]). Farther off, and round the axis of a thin tube,
//!   where most of the net stands about as far, it is asked within
//!   [`NEARER_SHARE`] of the distance, and the foot is the nearest to that
//!   share. The search is resolved to [`NEAREST_RESOLVED`] of the largest
//!   coordinate. Where the inversion refuses,
//!   [`SurfaceProjectionRun::nearest`] says that nothing was answered.
//! - **The residual** is formed locally, on the net translated by
//!   `−P` (`crate::projection_policy`, "The residual is formed
//!   locally").
//! - **Stops** (`crate::projection_policy`, "Where Newton stops"): an
//!   exact zero step, a repeated iterate, the budget, or a degenerate
//!   step. None of them is a foot.
//! - **What it hands back**: a [`SurfaceProjectionRun`] naming the
//!   stop and carrying the best iterate, the held one whose larger
//!   along-surface residual is least, with its distance and the
//!   residual along each parameter, `S_u·r/|S_u|` and `S_v·r/|S_v|`
//!   ([`crate::Along`]), at the consumer's scalar: both free in the
//!   interior, the one along the edge free at an edge (the other then
//!   says whether the distance rises moving off it), neither at a
//!   corner.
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

use geom_core::{Bounds, CertifiedBounds, Point3, Real};

use crate::projection_policy::{
    Along, Held, PROJECT_MAX_ITERS, PROJECT_SEEDS_PER_SPAN, ProjectionStop, mid, mutant,
};
use crate::surfaces::NurbsSurface;
use crate::surfaces::inversion::INVERT_MAX_CELLS;

/// The share of the distance found within which
/// [`NurbsSurface::project`] looks for a nearer foot, past
/// [`NEAR_EXTENT`] (module docs, D9).
const NEARER_SHARE: f64 = 0.9;

/// The share of the net's extent a foot is near the point within, where the
/// nearest foot of all is looked for (module docs, D9).
const NEAR_EXTENT: f64 = 1.0 / 64.0;

/// The most cells the nearest foot of all is looked for in (D9). More
/// survive only round a point about as far from a long stretch of the net,
/// as on a thin tube's axis, where [`NEARER_SHARE`] answers in a few.
const NEAR_CELLS: usize = 1 << 10;

/// How finely the nearest foot is looked for (D9): a share of the largest
/// coordinate of the point and the net. A foot nearer to the point than
/// that is not asked about, and may stand by up to that much more than the
/// nearest. It bounds the search, as `INVERT_SAME_FOOT` does the
/// inversion's, and nothing is decided on it.
const NEAREST_RESOLVED: f64 = 1.0 / (1u64 << 46) as f64;

/// The residual along a partial `d`: `d·r/|d|`, or `d·r` itself where
/// the partial vanishes (a collapsed row), where the distance's
/// gradient along it is that product, exactly zero.
fn along<T: CertifiedBounds>(d: geom_core::Vec3<T>, r: geom_core::Vec3<T>) -> T {
    let speed = d.norm();
    if mid(speed) == 0.0 {
        d.dot(r)
    } else {
        d.dot(r) / speed
    }
}

/// [`along`] at `f64`, from the product and the speed.
fn ratio(product: f64, speed: f64) -> f64 {
    if speed == 0.0 {
        product
    } else {
        product / speed
    }
}

/// **A surface run's best iterate** (module docs): its parameters, the
/// surface's point there, and its residuals at the consumer's scalar. It
/// is no foot until a reader has read its along-surface residuals at a
/// band (`geom_brep::stopped_foot`).
///
/// **At `T = Dual` every `T`-valued field here carries a partial
/// derivative rather than a total one — issue #874.** `u` and `v` are
/// selected as `f64` and frozen (`crate::projection_policy::mid`), so each field
/// is differentiated at fixed `(u*, v*)` and is short by the two
/// `∂/∂u × du*/dp` and `∂/∂v × dv*/dp` terms a frozen parameter cannot
/// produce — `S_u`, `S_v` for `foot`; `S_u·r/|r|` and `S_v·r/|r|` for
/// `distance`, which are `|S_u|·r_u/|r|` and `|S_v|·r_v/|r|` with
/// `r_u`, `r_v` the along-surface residuals this type carries. The run
/// bounds nothing; where a reader has read them within its band, the
/// dropped terms are at most `|S_u|·ε/|r|·|du*/dp|` and
/// `|S_v|·ε/|r|·|dv*/dp|` there. Every VALUE channel is the plain-`T`
/// run's bit-identically (D9); only the tangents are at stake;
/// `geom/tests/dual_foot_tangent.rs` pins it. The curve half's type
/// carries the same analysis in one parameter.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceProjection<T: Real> {
    /// The iterate's `u` (inside the u knot domain) — **`f64`
    /// structure**: a selected parameter, not a certified quantity.
    pub u: f64,
    /// The iterate's `v` (inside the v knot domain) — `f64` structure,
    /// same reason.
    pub v: f64,
    /// The surface point `S(u, v)`, evaluated at the consumer's scalar.
    pub foot: Point3<T>,
    /// `|S(u, v) − P|` in meters, formed locally, at `T`.
    pub distance: T,
    /// The residual along `u` and along `v` there ([`Along`]), in
    /// meters, at `T`.
    pub along: [Along<T>; 2],
}

/// **A surface projection run** (module docs): why it stopped, its
/// steps, and its best iterate, `None` where it held none (a NaN point
/// or seed, a poisoned net).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceProjectionRun<T: Real> {
    /// What stopped the run.
    pub stop: ProjectionStop,
    /// Newton steps consumed (diagnostic structure).
    pub iterations: usize,
    /// The best iterate, at the consumer's scalar.
    pub best: Option<SurfaceProjection<T>>,
    /// Whether the surface was read for a nearer foot than `best` and holds
    /// none ([`NurbsSurface::project`], module docs). `false` is no answer:
    /// a run from one seed doesn't ask, and the reading can refuse. Then
    /// `best` bounds the point's distance from above and says nothing of
    /// how far the surface is.
    pub nearest: bool,
}

/// The seeding sweep is not a certification door and keeps the sole
/// bracket bound — `crate::projection_policy`'s `# Scalars` for why.
// sole-bounds: selection — the surface half of the projection impl above
impl<T: Bounds> NurbsSurface<T> {
    /// The fixed-count seeding sweep (module docs: the seeding rule).
    /// Public for warm-start consumers (the PR 7 marcher and its
    /// subdivision seeds) and for the planted wrong-sheet fixtures.
    pub fn project_seed(&self, p: Point3<T>) -> (f64, f64) {
        let start = |k: (T, T)| mid(k.0);
        let mut best = (
            start(self.knot_values_u().domain()),
            start(self.knot_values_v().domain()),
        );
        let mut best_d2 = f64::INFINITY;
        self.each_seed(|uv, at| {
            let d = at - p;
            let d2 = mid(d.dot(d));
            // Strict `<`: first minimum wins, NaN never does.
            if d2 < best_d2 {
                best_d2 = d2;
                best = uv;
            }
        });
        best
    }

    /// The seeding sweep's places, in its order, each with the surface's
    /// point there: for a reader that seeds many points of one surface and
    /// evaluates it once.
    pub fn each_seed(&self, mut read: impl FnMut((f64, f64), Point3<T>)) {
        let (ku, kv) = (self.knots_u_f64_interim(), self.knots_v_f64_interim());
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
                        read((u, v), win.eval_in_span(tu, T::from_computed(v)));
                    }
                }
            }
        }
    }
}

impl<T: CertifiedBounds> NurbsSurface<T> {
    /// Projects `p` onto the surface: the fixed seeding sweep (module
    /// docs) followed by [`Self::project_across`] in both channels, and
    /// then the reading that the surface comes no nearer (module docs).
    /// Deterministic bit-for-bit per D9.
    #[must_use]
    pub fn project(&self, p: Point3<T>) -> SurfaceProjectionRun<T> {
        let mut run = self.project_across(p, self.project_seed(p), [true; 2]).0;
        let largest = |q: &Point3<T>| mid(q.x).abs().max(mid(q.y).abs()).max(mid(q.z).abs());
        let size = self
            .control()
            .iter()
            .map(largest)
            .fold(largest(&p), f64::max);
        let from = self.control()[0];
        let across = |q: &Point3<T>| mid(q.distance(from));
        let extent = self.control().iter().map(across).fold(0.0, f64::max);
        while let Some(best) = run.best {
            let off = mid(best.distance);
            if size.is_finite() && off <= NEAREST_RESOLVED * size {
                run.nearest = true;
                break;
            }
            let ask = |within: f64, most| {
                let holds = |b: SurfaceProjection<T>| (mid(b.distance) <= within).then_some(b);
                self.invert_within_cells(p, within, most, |run| run.best.and_then(holds))
            };
            let near = (off <= extent * NEAR_EXTENT).then(|| ask(off, NEAR_CELLS).ok());
            let Some(found) = near
                .flatten()
                .or_else(|| ask(off * NEARER_SHARE, INVERT_MAX_CELLS).ok())
            else {
                break;
            };
            // Newton's runs from the stretches no foot was read on, too.
            let whole = found.unsettled.is_empty();
            let nearer = (found.feet.iter().map(|f| (f.u, f.v)))
                .chain(found.unsettled)
                .map(|(u, v)| self.project_from_seed(p, u, v))
                .filter_map(|run| run.best.map(|b| (mid(b.distance), run)))
                .filter(|(d, _)| *d < off)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            match nearer {
                Some((_, nearer)) if !mutant("nearer-unread") => run = nearer,
                _ => {
                    run.nearest = whole;
                    break;
                }
            }
        }
        run
    }

    /// **[`Self::project_from_seed`], carried on past a seam** (module docs)
    /// in each channel `across` admits, and how many domain lengths each
    /// coordinate was carried: `-1` from the low side to the high one, `1`
    /// the other way, and `0` where the run kept is the first.
    ///
    /// The side is the one the run ended on, or else the one it started on.
    /// The run is run again from the opposite side, at the iterate's other
    /// coordinate, where the net's point there is nearer to `p` than the
    /// iterate, or stands no farther from this side's than `p` does from the
    /// iterate. That is no reading of whether the net closes: an open net's
    /// two sides pass it for a point far enough off. It chooses where to run
    /// again, and the nearer of the two runs is kept, the first of two as
    /// near.
    ///
    /// **A caller that adds what was carried to a lap answers for the net's
    /// closing** in the channels it admits: on an open net a carried
    /// coordinate names a place a domain length off the surface. A run that
    /// comes back to the side it left has gone round the net and is not
    /// kept, so a foot is never counted a lap from where it is.
    #[must_use]
    pub fn project_across(
        &self,
        p: Point3<T>,
        (u, v): (f64, f64),
        across: [bool; 2],
    ) -> (SurfaceProjectionRun<T>, [i32; 2]) {
        let domains = self.rectangle();
        let mut run = self.project_from_seed(p, u, v);
        let mut carried = [0; 2];
        for axis in 0..2 {
            let Some(here) = run.best.filter(|_| across[axis]) else {
                continue;
            };
            let ((lo, hi), at) = (domains[axis], [here.u, here.v]);
            // The side the run ended on, or else the one it started on.
            let from = [u, v][axis].clamp(lo, hi);
            let on = [at[axis], from].into_iter().find(|&k| k == lo || k == hi);
            let Some(near) = on.filter(|&k| k == at[axis] || !mutant("ends-only")) else {
                continue;
            };
            let (far, step) = if near == lo { (hi, -1) } else { (lo, 1) };
            let (local, origin) = self.about(p);
            let on_side = |k: f64| {
                let mut to = at;
                to[axis] = k;
                let side = self.iterate_at(&local, origin, (domains[0], domains[1]), to.into());
                side.map(|side| (to, side))
            };
            let (Some((_, left)), Some((start, side))) = (on_side(near), on_side(far)) else {
                continue;
            };
            let off = mid(here.distance);
            let meets = mid(side.foot.distance(left.foot)) <= off;
            if !(meets || mid(side.distance) < off) || mutant("stop-at-the-seam") {
                continue;
            }
            let there = self.project_from_seed(p, start[0], start[1]);
            // Where the sides meet, a run that stays on the opposite one is
            // on the seam still, and `here` holds that point. One that
            // reaches this side again went round the net.
            let nearer = there.best.is_some_and(|there| {
                let to = [there.u, there.v][axis];
                to != near && !(meets && to == far) && mid(there.distance) < off
            });
            if nearer {
                run = there;
                carried[axis] = step;
            }
        }
        (run, carried)
    }

    /// The net translated by `−p`, and where `p` is on it: the residual is
    /// formed locally there (module docs).
    fn about(&self, p: Point3<T>) -> (Self, Point3<T>) {
        if mutant("world-residual") {
            return (self.clone(), p);
        }
        (
            self.map_points(|q| Point3::origin() + (q - p)),
            Point3::origin(),
        )
    }

    /// The knot rectangle Newton's steps are clamped to, `u` then `v`.
    fn rectangle(&self) -> [(f64, f64); 2] {
        [
            self.knots_u_f64_interim().domain(),
            self.knots_v_f64_interim().domain(),
        ]
    }

    /// Newton on the two orthogonality conditions from an explicit seed
    /// — the raw entry behind [`Self::project`] (module docs). A bad
    /// seed ends wherever it ends; the run's best iterate carries its
    /// residuals, which is the point.
    #[must_use]
    pub fn project_from_seed(
        &self,
        p: Point3<T>,
        seed_u: f64,
        seed_v: f64,
    ) -> SurfaceProjectionRun<T> {
        let (local, from) = self.about(p);
        let [du_dom, dv_dom] = self.rectangle();
        let (ulo, uhi) = du_dom;
        let (vlo, vhi) = dv_dom;
        // +1 where a coordinate at `at` sits on the high end, −1 on the
        // low end, 0 inside: the outward direction of a step there.
        let outward = |at: f64, (lo, hi): (f64, f64)| {
            if at == hi {
                1.0
            } else if at == lo {
                -1.0
            } else {
                0.0
            }
        };
        let mut u = seed_u.clamp(ulo, uhi);
        let mut v = seed_v.clamp(vlo, vhi);
        let mut iterations = 0usize;
        let mut held = Held::new();
        let stop = loop {
            if iterations == PROJECT_MAX_ITERS {
                break ProjectionStop::Budget;
            }
            // A NaN seed has no window.
            let Some(win) = local.window_at(u, v) else {
                break ProjectionStop::Degenerate;
            };
            // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — project_from_seed:
            //   Newton's iterate, the best one project returns
            let j = win.ders_in_span(T::from_computed(u), T::from_computed(v));
            let r = j.point - from;
            // The iteration reads structure through the brackets; the
            // T-valued jet is what the best iterate is built from
            // (module docs: f64 structure, T payload).
            let fu = mid(j.du.dot(r));
            let fv = mid(j.dv.dot(r));
            let off_u = Along::at(u, du_dom, ratio(fu, mid(j.du.norm()))).off();
            let off_v = Along::at(v, dv_dom, ratio(fv, mid(j.dv.norm()))).off();
            held.hold(
                (u, v),
                if off_u.is_nan() || off_v.is_nan() {
                    f64::NAN
                } else {
                    off_u.max(off_v)
                },
                mid(r.norm()),
            );
            // The 2×2 Newton system, explicit inverse, fixed order.
            let a = mid(j.du.dot(j.du)) + mid(j.duu.dot(r));
            let b = mid(j.du.dot(j.dv)) + mid(j.duv.dot(r));
            let d = mid(j.dv.dot(j.dv)) + mid(j.dvv.dot(r));
            let det = a * d - b.powi(2);
            let mut step_u = -(d * fu - b * fv) / det;
            let mut step_v = -(a * fv - b * fu) / det;
            // The active set: a coordinate on an edge where the distance
            // falls out of the domain (its descent, `−f`, points out) is
            // held there, and the other takes its own step (module docs).
            let (out_u, out_v) = (outward(u, du_dom), outward(v, dv_dom));
            let held_at =
                |f: f64, out: f64| out != 0.0 && -f * out > 0.0 && !mutant("clamped-edge-step");
            match (held_at(fu, out_u), held_at(fv, out_v)) {
                (false, false) => {}
                (true, false) => {
                    step_u = 0.0;
                    step_v = -fv / d;
                }
                (false, true) => {
                    step_u = -fu / a;
                    step_v = 0.0;
                }
                (true, true) => {
                    step_u = 0.0;
                    step_v = 0.0;
                }
            }
            if !step_u.is_finite() || !step_v.is_finite() {
                break ProjectionStop::Degenerate;
            }
            let un = (u + step_u).clamp(ulo, uhi);
            let vn = (v + step_v).clamp(vlo, vhi);
            iterations += 1;
            if un == u && vn == v && !mutant("no-zero-stop") {
                break ProjectionStop::Zero;
            }
            if held.visited((un, vn)) {
                break ProjectionStop::Repeat;
            }
            u = un;
            v = vn;
        };
        SurfaceProjectionRun {
            stop,
            iterations,
            best: held
                .least()
                .and_then(|at| self.iterate_at(&local, from, (du_dom, dv_dom), at)),
            nearest: false,
        }
    }

    /// The iterate `(u, v)` at the consumer's scalar: the surface's
    /// point, the distance and the along-surface residuals, both formed
    /// on `local` (this net translated by the query point's negative);
    /// `None` where the iterate has no window.
    fn iterate_at(
        &self,
        local: &Self,
        from: Point3<T>,
        (du_dom, dv_dom): ((f64, f64), (f64, f64)),
        (u, v): (f64, f64),
    ) -> Option<SurfaceProjection<T>> {
        // from_computed: owed(places-held-at-t-re-enter-through-from-computed) — iterate_at:
        //   an iterate a run held, the best one it returns
        let (tu, tv) = (T::from_computed(u), T::from_computed(v));
        let j = local.window_at(u, v)?.ders_in_span(tu, tv);
        let r = j.point - from;
        Some(SurfaceProjection {
            u,
            v,
            foot: self.window_at(u, v)?.eval_in_span(tu, tv),
            distance: r.norm(),
            along: [
                Along::at(u, du_dom, along(j.du, r)),
                Along::at(v, dv_dom, along(j.dv, r)),
            ],
        })
    }
}
