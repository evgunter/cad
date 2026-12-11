## For Ev

**Recommendation (likely).** These readers stop reading a conic's form against a surface as one expansion about the conic's centre. Every form here is built from two simple forms along the conic. The first is a squared distance from a point or an axis (degree 2). The second is a height above a plane (degree 1). A sphere's or wall's form is the first; the torus is `F = A² + 4R²(z² − r²)`, `A` the squared distance from the torus's centre less `R² + r²`, `z` the height. The walk reads both forms in both of its parts:
- **The function whose sign is read.** `F`, `F′`, `F″`, `F‴` at the middle of the cell (a cell is one piece of the turn the walk decides). These are plain numbers at `f64` and an enclosure at `Interval`. `A` is set up about the point `k` of the tube's core circle nearest that middle, so `R²` cancels before anything is squared. This is the setup `geom_core::spline::compose::TorusPose` already uses for splines; it falls back to the torus's centre where that gives smaller terms.
- **The remainder over the cell** (the bound on `|F⁗|`). Each simple form's own amplitudes round the turn (`|A⁽ʲ⁾| ≤ a₁ + 2ʲa₂`, `|z⁽ʲ⁾| ≤ a_z`) are combined by the product rule with `|A|` and `|z|` read at the middle. Every term is a product of non-negative bounds.
  - A sphere or wall keeps its own form's `Σ k⁴Aₖ`, with no charge added.
  - An amplitude that is a difference of squares is formed as a product of lengths: `(a − b)(a + b)`.
- **Whole-turn questions** (least and greatest residual, `conic_form_sup`): the residual read at the point the phase names, plus or minus the amplitudes. No reader reads an expansion's constant term or its value.
- **The root count** is at most twice the degree, and the degree comes from the two kinds.
- **The root slack's rounding share** becomes the tangent pose (the near-tangent case set aside and decided first). Its band reaches as far as the run's rounding reach, read through the one `Tolerance` door.
- **What goes:** `SubdivisionFrame::noise`, both `terms` fields, the `Rounded` in the jets, the circle walk's 16× charge, `CEILING_PAD`, `Terms::Harmonics`, and the quartic's own expansion. The ratios that turn `F` into metres stay: they are geometry, not rounding.

**Is it a question?** What the function reads has one answer. For the remainder, the two-factor bound (state A below) is clearly better than its rivals on measured cost, and one coherent rival remains. For the half-angle ladder, two coherent states remain; I lean to removing it.

**Premise check (sure, measured).**
1. **The rounding is in one place: the value of an expanded form.** On a torus with `R = 3`, `r = 1e-5`, the pinned grazing row's value about the torus's centre is off by 3.2e-10 m. Set up about the core point, it is off by 8e-16 m.
2. **The derivatives are not the problem.** Their error is the tube's normal read at a rounded point, which the distance's slope has too.
3. **So today's jet charge covers the value alone.** Deleting it without the re-setup certifies the false miss its pinned row describes (`a_thin_torus_is_answered_truly_or_not_at_all_inside_the_box`).
4. **The brief says both walks read the jet; only the circle's does.** The ellipse walk reads the harmonics and charges their `noise`.

**The remainder: final states**

Cells per whole turn, from prototype walks: band 1e-8 m, budget 4096 cells.

| carrier | A two-factor | D distance, second order |
|---|---|---|
| tilted circle crossing | 18 | 28 |
| crossing of a thin torus (`R/r = 3e5`) | 70 | 88 |
| circle along the core, 0.2r off (`R/r` 1e3, 1e5) | 16 | over budget |
| circle round the outer equator, 1e-7 m off | 16 | over budget |
| near-circular ellipse along the core | 16 | 240 |

- **A — the two-factor bound (recommended, likely).**
  - The walk's two parts are the same two forms, so they agree by construction, and the torus has no expansion of its own.
  - It credits a carrier for running along the tube. Along the core of a 1 mm tube, `A` barely varies, and the whole turn clears in 16 cells.
  - It gives no credit where the two forms cancel each other (round a meridian). That still fits inside the budget per the other measurement: 1525 cells at `r = 100 m`.
  - Reversible to B by swapping one bound.
- **B — the quartic's own `Σ k⁴Aₖ`, with no charge.** Tightest, and coherent. But the torus is then stated twice: set up about `k` for the jet, and expanded about the conic's centre for the bound. That bound is a difference of products of size up to size⁴, so its soundness rests on that difference coming out small rather than on its form. Lean against.
- **D — the distance to the tube with a second-order bound** (my previous recommendation). Withdrawn: it runs past the budget on every carrier along the tube. Its bound `speed²/ℓ` (`ℓ` the least distance to the core or the axis) charges the full speed across the tube. In those directions the true bend is small.
- **C — the carrier's speed over the cell.** Against, for the same reason (the other measurement: 255 to 262,143 cells along the tube).
- Keeping the harmonics with a wider band, or leaving it to `Interval`, are excluded by "Float rounding" itself.

**Why a bound that can come out low is acceptable here, and where it stops being so.**
- Every amplitude sum can come out below its exact value, by rounding: up to 6 `u·size` per rad⁴ on a sphere or wall and 33 on the two-factor torus bound (the other measurement; `u` the unit roundoff, `size` = centre offset + semi-axis + `R`). My own 300 sphere poses agree: at most 3.5·`u·T/2r`, `T` the size of the terms.
- Under "Float rounding" the test is conditioning, not whether a value can be low. Each simple form's amplitude is a short chain on the conic's stored numbers: a dot product, a hypot, a product of lengths, with nothing cancelled first. Its rounding is a short chain's rounding at the conic's size, the same thing the admission rule already covers for the point itself.
- The remainder multiplies that rounding by at most `16·h⁴/24`, `h` the cell's half-width: about 4 on a whole-turn cell, and nothing on the small cells near a root.
- The expanded quartic's amplitudes are the opposite kind: terms of size⁴ cancelled to small values, whose rounding in metres grows as size⁴/(rR²). That is the line between A and B.
- **Two limits, sure and owed with the unit:**
  - Whether 4 × 33 `u·size` on a whole-turn cell fits the admission rule's chain count (`SHORT_CHAIN_ULPS = 16`) must be checked. Where it does not, the first cut is finer, not charged.
  - A conic summed from a far centre inflates `size`. That is the existing far-centre debt (`a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex`), not this question's.

**The half-angle ladder.** This is the quartic in `tan(θ/2)` built from the centre coefficients, constant term included. It runs first, only its refusals are kept, and it meters `noise`. Under this answer it has nothing left it may read. Two coherent states:
- **It leaves these doors**, as the open row `half-angle-ladder-escalates-in-its-own-metric` proposes. That row measured it escalating 113 of 600 poses.
- **Its coefficients are rebuilt about an anchor from jets**, as the PR 7523 record provides, with no rounding meter.

I lean to removing it (likely): its answers are already dropped.

**Ratified text.**
- The CONIC record of PR 7523 (agent text you approved) has the conic polynomial answer "values and derivatives with a rounding bound read at the point". That contradicts "Float rounding" (PR 8299), the later principle. Wording: *values and derivatives at a point, and the amplitudes of its simple forms round the turn.* The torus's entry becomes its two simple forms and the formula.
- Optionally, one sentence for "Float rounding": *a form along a carrier is read at the carrier's point, set up about a point near it; its expansion about a centre gives amplitudes, and no value.* (likely)

**Confidence.** The function read set up at the point: sure. A over D and C: sure (measured). A over B: likely. The lowness acceptable within the admission rule's chain count: likely, owed a check. Removing the ladder: likely.

## For the orchestrator

**What moved, what did not.**
- **Moved (difference 1), and my round-2 argument is answered.** I withdraw the distance walk; I now agree with the other report on A. My seven round-2 poses held no carrier running along the tube: all were crossings or transverse dips. Measured this round with my own prototype on the other report's along-tube cases:
  - the distance walk runs past 4096 cells on the circle along the core (`R/r` 1e3 and 1e5) and round the outer equator 1e-7 m off;
  - it takes 240 cells on a near-circular ellipse along the core;
  - the two-factor walk takes 16 cells on each of these, with root counts matching the geometry;
  - on my round-2 crossings, the two-factor walk takes 18 and 70 cells against the distance walk's 28 and 88.

  The cause is the bound itself: `speed²/ℓ` charges the full speed across the tube.
- **Moved (difference 2): I accept amplitude sums, the two-factor bound included.** My round-2 objection ("can come out low") is true but not the test. The line I now draw is cancellation: simple forms' amplitudes are short chains and acceptable; the expanded quartic's are not. That gives a principled reason to prefer A over B, not only a measured one. The whole-turn-cell multiplier is a check owed against `SHORT_CHAIN_ULPS`.
- **Moved (difference 3) from "removed as part of this answer" to a choice of two, leaning removal.** This is the other report's framing, and the PR 7523 record does give the ladder's anchored coefficients.
- **Did not move:** the function is set up at the point; the jet's charge covers the value alone; there is an order hazard (re-pose before U1 deletes the charge); and the PR 7523 conflict.

**Measured this round:** Python only, in a scratch directory of my own, now removed; repository untouched.
- Prototype walk: middle jet at order 4 or 2, clear or monotone, `F`-to-metres via the surface ceiling, value-only test where the distance bound is undefined.
- I did not re-check the two-factor bound against sampled `|F⁗|`. The other report did, on 35 poses (ratio at most 1.00). My implementation follows its product-rule formula.
- Prototype limits: no tangent pose, no slack meter, no `Interval`.

**Not checked:**
- the cone under the two-factor bound;
- an ellipse held on its arc;
- the crate's own `half_angle::subdivision` with these bounds;
- what today's walk answers along the core.

**Sequencing** (agreeing with the other report):
1. Set up the value about `k` and delete the charges, on the torus walk alone.
2. Land the remainder as A; B can be measured on the crate's rows before the quartic's expansion is deleted.
3. Decide the ladder's state.
4. Do the quadric doors, with amplitudes as products of lengths.

The tangent-pose reach lands with or before the root slack's `Rounded` goes.

**Off the question**, as before:
- `parallel_roots`' `acos` charge and `meridian`'s world-origin charge (the re-posing row and U1 respectively);
- `CircleSphereHarmonic::frame_error`;
- uncalled readers in `implicit.rs` that U0 does not list.
