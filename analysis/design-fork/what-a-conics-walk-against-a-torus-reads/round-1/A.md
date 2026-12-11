## For Ev

**Recommendation (likely).** There is essentially one right answer here, plus one real sub-choice. The readers stop reading a conic's form against a surface as one whole-turn harmonic expansion. Each reads that form over a window (a walk cell, an incidence part), set up about a reference point near that window. At `f64` they read it as exact. The walk reads one function, set up one way, in both of its parts:
- **The function whose sign is read**: the torus's `F` set up about a point `k` of the core circle nearest the cell (the setup `geom_core::spline::compose::TorusPose` already uses for spline composites). A sphere's or wall's form is read at the carrier point. In each case `F`, `F′`, `F″`, `F‴` are read at the cell's midpoint.
- **The remainder**: `|F⁗|` over the cell, bounded by the same set-up polynomial's magnitudes over that cell (`|p| ≤ |p(mid)| + speed·half-width`, `|E|, |E′| ≤ speed`). These are sums of non-negative terms, so nothing cancels.
- **The root-count bound** (`2N`) is the degree, which comes from the kinds (circle × torus 2, ellipse × torus 4, conic × quadric 2) and is never computed.

Every whole-turn question that remains is asked as a length, not in squared-residual units. The sub-choice is whether the walk reads `F` (set up as above) or the distance to the surface. I lean to `F`.

**Premise check (sure, measured).**
1. The rounding is not in "`f64` arithmetic" generally. It is in two specific places:
   - **Whole-turn harmonics.** Evaluating them near the surface has condition number `max|F| / |F|`. Whenever the carrier is larger than the surface, that is intrinsic to the whole-turn expansion. No choice of reference point (the conic's centre, its stored point, the torus centre) fixes it, because the large amplitude is real.
   - **The torus's expanded value `P² − 4R²(S − h²)`**, which cancels terms of size `R⁴` down to values of size `rR²·distance`. Its error in metres is about `u·R²/r`, which outgrows the admission floor on thin tori.
2. The torus walk's derivatives are not the problem. On the pinned row "a 2.4 m circle grazing a 10 µm tube 19 m out" (`R = 3`, `ε = 1e-12`), with every product checked exactly against fractions at the true root:
   - the expanded value is off by **3.2e-10 m** (320 bands);
   - the same `F` set up about the core point, or in today's factored form, is off by **8e-16 m**;
   - `F′`, `F″`, `F‴` in today's expanded chain-rule form are off by at most 1e-9 m/rad^k, about 1e-16 m in the monotone test's metric.

   So today's jet charge exists for its value alone. That row's own doc says that cutting the charge to 0.07× certifies a false miss. **Deleting the charge without the re-posing is wrong; with it, the charge has nothing left to cover.**
3. The remainder `Σ k⁴Aₖ` is ill-conditioned wherever the true amplitudes are small next to their terms (near-coaxial poses, a circle's "dropped" third and fourth harmonics). It is an upper bound that can come out low, so it must go. A bound by magnitudes over the cell cannot come out low and stays well conditioned.
4. For the quadrics, reading at the point is already well conditioned. The error in `q·q − r²` is about `u·r²` near the surface, and the frame-far datum costs `u·|d|`, a short chain the admission rule covers. What is ill-conditioned are **whole-turn decisions in the linearized residual's units**, which swell as `|q|/r` away from the surface: the `A₂` lane, `c₀ ± A₁ ± A₂`, `conic_form_sup`. For a big ellipse near a small sphere, the error in `A₂` is about `u·a²/r` *by the question itself*: the formula is answering the wrong question.
5. The brief says both walks read `conic_torus_jet`. Only the circle's does. The ellipse walk still reads the harmonics with `noise` (an open germ row).

**Ratified text to change (§2).** PR 7523 (you, "sounds good", 2026-11-23, on agent-written text) says the conic polynomial in `geom` "answers values and derivatives with a rounding bound read at the point, … the magnitude its rounding is metered against". That contradicts PR 8299, which is the later principle. Proposed wording: *values and derivatives at a point (plain at `f64`, an enclosure at `Interval`), and its derivatives' magnitudes over a window.* The window magnitudes are what the remainder reads, not a rounding meter. The re-posing row says this was asked on PR 8299 on 2026-12-11. This answer needs it. (sure on the conflict; likely on the wording)

**The final states.**

**A — set-up windowed reading (recommended).**
- **Makes true:** no walk and no decision reads whole-turn harmonics. `Terms::Harmonics`, `SubdivisionFrame::noise`, `TrigPoly::{fourth_bound, taylor_at}`'s `noise`, `ConicTorusHarmonics::terms`, the circle walk's 16× "dropped" charge, the `Rounded` in the jets and `CEILING_PAD` all go. `Local::fourth` becomes a bound over the cell rather than over the turn.
- **The two parts agree by construction:** they are one polynomial in one setup. The bisection and `side` still read the surface residual at the point, which shares `F`'s sign on a ring. The `F`-to-metres ratios stay, because they are geometry rather than rounding: the floor `2r(R−r)(R+r)` and the surface ceiling, both unpadded.
- **The root slack's rounding share** is a quotient by the crossing slope. Under "Float rounding" it becomes a tangency setup decided first, its band reaching by the rounding reach `R` through the `Tolerance` door. The value share needs nothing at `f64`, because the bracket is two adjacent scalars.
- **Whole-turn questions, re-posed as lengths:**
  - the `A₂` lane becomes the projected carrier's ellipticity `σ₁ − σ₂`, formed as a difference of lengths (on a sphere, `|a − b|`);
  - first-harmonic extremes become the nearest and farthest distances `(D∓ − r)(D∓ + r)/2r`, generalising `circle_sphere_harmonic` to any carrier whose projection is a circle;
  - the general extremes, the arc range and `conic_form_sup` read windows (sample or cell, set up locally) with a magnitude curvature bound, as `torus_curvature_bound` already does for the torus.
- **At `Interval`:** the same code, with the enclosure as the bound, tight because the forms are well conditioned. Today `Interval` also adds the `noise` and the `Rounded` error on top of the enclosure.
- **Consequences:** finer cells far out (a magnitude bound is looser than `Σk⁴Aₖ` where the latter is sound), verdicts that move, and the first-harmonic arm's reasons for existing to re-check. Reversible: yes. Confidence: **likely**.

**B — read the distance δ = g − r (the surface residual as a distance) instead of `F`.**
- **Gains:** one function for clear, monotone, bisection and slack. Every `F`-to-metres ratio is deleted.
- **Costs:**
  - δ's jet divides by the distance to the core circle and to the axis. That makes each cell a setup decided first: clear it with a Lipschitz test, or split until it is posed well away from the core circle and the axis.
  - The fourth-derivative bound of a distance function has no polynomial form.
  - The walk's shared order-4 Taylor machinery (`piece::Taylor`) fits it poorly.
- A coherent final state, but more special cases than A. Lean against. **unsure** whether the ratios A keeps cost more than these setups.

**C — keep whole-turn harmonics and let the setup's band reach by the rounding reach (rejected).** "Float rounding" allows that form only where no re-posing removes the singularity, and here one does. **sure**

**D — leave it to `Interval` (rejected).** "Float rounding": the `Interval` lane "makes an ill-posed formula loud … it does not certify around it". And `f64` would certify the false miss above. **sure**

**Is this a fork?** Mostly no: A follows from the principle once the conditioning is located. The open sub-choice is A vs B. The open consequence is whether the first-harmonic lane (needed today for a constant residual and for a tangency the ladder misreads) still earns its place:
- a definite constant residual becomes "every cell clear", so a miss;
- an in-band constant becomes a lies-on decision, which the length-shaped setup checks or the within-band reader make;
- a tangency becomes the walk's own refusal.

I would have the unit check each of those setups before deleting the lane (**unsure**).

## For the orchestrator

- **Measured** with an exact-fractions script on two `JET_CHARGE_POSES` rows, at the true root, 1e-3 rad off and 0.1 rad off. The script ran from a scratch directory I created and removed afterwards; the numbers are above. Nothing was measured on the walk's cell counts under a magnitude remainder (`Unsettled::Exhausted` risk on big carriers), on the ellipse × torus sweep, or on `Interval`.
- **Errors in the brief:**
  - `ellipse_torus::torus_walk_metered` does not read `conic_torus_jet`. It reads `Terms::Harmonics` with `noise`; see `work/germ/conic-doors-walk-their-taylor-terms-through-the-harmonics-noise.md`.
  - `TorusPose` is `geom_core::spline::compose::TorusPose` (PR 8520), not in `curve_face/pose.rs`.
  - The torus jet already reads at the point, so its "rounding noise" is the expanded value alone.
- **Sequencing:** this answer lands most cleanly as part of the CONIC track's polynomial (`work/conic/the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre.md`, PR 7523), once its rounding-bound clause is changed. The polynomial then needs:
  - a window-magnitude door;
  - a torus value read in the `TorusPose` setup;
  - no whole-turn rounding meter.

  The torus walk (about 35 sites) can go first on its own: re-set-up the value, swap the remainder, delete the charges. The ~80 harmonic-reader sites are mostly the whole-turn questions in premise item 4 and need the length re-posings.
- **Ladder:** `half_angle_roots_past` reads the harmonics only for escalations, and meters their `noise` (`circle_torus_noise`, the `conic_quadric_*` ladder rows). That meter is a rounding charge this answer leaves stranded. PR 7523 sets the ladder's coefficients up about its anchor, but whether the ladder earns its place at all is `work/hone/half-angle-ladder-escalates-in-its-own-metric.md`. Decide that before re-posing its meter.
- **Off-question defects (already filed or covered):**
  - `CEILING_PAD` (`ring_floor`, `f_per_metre_*`) is a pad on well-conditioned products: unit U1.
  - `conic_form_sup` on a rim circle of a torus cannot use one `TorusPose` for the whole turn, so it needs per-part setups, as PR 8520 did for nets. Belongs with the re-posing row's `implicit` entry.
  - `implicit_residual`'s quadric forms are fine at the point. The README's "squared residual over a small `2r`" bites only through expansions, which matches the U-cut's framing.
- **Not checked:** the census branch, which I was told not to read; PR 7523's and PR 6329's comment threads (I relied on the row texts and PR 8299's body); and whether `certified_subdivision_touching` readers outside these doors take `Terms::Harmonics`.
- Repository untouched.
