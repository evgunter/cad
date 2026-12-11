## For Ev

**Where this stands.** Both designs now agree on almost all of the answer. What remains is a trade for you to rule on, not a question a measurement settles.

**Agreed (sure unless marked).**
- Nothing reads a whole-turn expansion's value or its constant term, and nothing charges, pads or estimates rounding at `f64`. These go: `noise`, `terms`, the `Rounded` in the jets, the circle walk's 16× charge, `CEILING_PAD` and `Terms::Harmonics`. Each reader's re-posing lands before its charge is deleted. `conic_torus_jet`'s charge is load-bearing until the torus is re-posed.
- On a torus, the walk's function is never the quartic expanded about the torus's centre. On a thin torus that expansion is off by 3.2e-10 m; read about the core it is off by 8e-16 m.
- Signs, a root's placing and clear margins are stated in metres, from the distance to the tube read at the point.
- A crossing too shallow to place is decided first as a near-tangent pose. Its band reaches to the run's rounding reach (the admission rule restated as a length), read through the one `Tolerance` door. This replaces the root-slack's rounding share.
- Every bound is built from the amplitudes of two simple forms along the conic: a squared distance (from a point or from an axis) and a height. Each amplitude is a short chain on the stored numbers, and a difference of squares is formed as `(a − b)(a + b)`.
- The root count is at most twice the degree the two kinds give.
- The half-angle ladder leaves these doors. (likely)
- The CONIC record of PR 7523 should read "values and derivatives at a point, and the amplitudes of its simple forms round the turn". That replaces "with a rounding bound read at the point", which contradicts PR 8299.
- **Main answers carriers that wind round a tube today, so the answer must keep doing so.** Both designs ran main's door:
  - my run: 45 of 48 winding carriers certified `Miss`;
  - the other run: 57 of 66 answered.

  The distance bounded at second order would newly refuse that class, so both designs reject it. (sure)

**The trade: what the walk steps over a cell.** The walk works at the same order today and in both choices: it reads a jet to the third derivative at a cell's middle and bounds the fourth derivative over the cell.

- **(1) The distance itself.** On a torus `δ = hypot(ρ − R, z) − r`, with `ρ` the distance from the axis and `z` the height above the equator. On a cone it is `ρ cos α − z sin α`, and on a sphere or wall `√S − r`, with `S` the squared distance from the centre or axis.
  - The jet is read as signed values at the middle.
  - The fourth-derivative bound combines the amplitudes of `S` and `z` with the bounded derivatives of a distance to a point in the half-plane through the axis (`≤ 1, 3, 15 / g^(k−1)`).
  - Where a cell may reach the core circle, the axis or the apex, it is decided on its value alone.
  - **Cost:** more cells than (2), and a one-sided bound near the spine that is decided on the value alone.
  - **Buys:** one function in metres for cells, signs and roots; any torus, not only a ring; nothing converts the quartic to metres; no rule on the width of the first cells.
- **(2) The surface's own form.** On a torus, the quartic set up about the nearest core point (`geom_core::spline::compose::TorusPose`), bounded through its two factors by the product rule. On a quadric or cone, its degree-two form, bounded by its amplitude sum.
  - **Cost:** two functions kept in step (the form for cells; the distance, through the form's cofactor, for metres). It works on a ring torus only. Its bound's rounding sits at the admission floor, measured by the other design at 14 `u·size` against 16, which requires first cells no wider than a quarter turn.
  - **Buys:** the fewest cells; no division; the form's amplitudes credit a carrier that hugs a surface.

**Measured: both choices stay inside the walk's budget** (4096 cells, band 1e-8, whole turn; prototype walks).

| rows | (1) distance, 4th order | (2) form | distance, 2nd order |
|---|---|---|---|
| torus, winding round a meridian (in plane or tilted 1e-3), 1e-5 to 1e-7 m off; R/r = 4, 10, 1e5 | 40–1144 | 16–816 | over budget at R = 1, r = 0.25 |
| torus, Villarceau-like and along the tube | 16–52 | 16–24 | inside budget |
| cone 5°, 30°, 70°, an ellipse along an oblique section, 1e-5 to 1e-7 m off | 16–300 | 16 | 240 to over budget |
| cone, coaxial circles and crossings | 16–28 | 16 | 16–204 |

Both found the same roots on every row both answered. The fourth-order distance bound was checked against sampled fourth derivatives; its worst ratio was 0.47 of the bound.

**My lean: (1), the distance (unsure).**
- What it buys are properties of the code: one function, no conversions, no ring-only restriction, no first-cut rule.
- What (2) buys is cells. (1) needs up to 3× more round a torus and about 19× more along a cone section, all inside the budget.
- If you weigh walk cost on hugging carriers above one function, take (2). Either is sound and keeps what main answers today.

## For the orchestrator

**What moved, what did not, and whether my round-4 argument is answered.**
- **Answered in part.** The other design says no higher-order bound on the distance can avoid bounding the polynomial under its square root, the quartic's factor.
  - That is wrong as a claim of impossibility. My bound never bounds that factor. It bounds `S` (the polynomial under `ρ`'s root), `z`, and the derivative tensors of a two-dimensional distance. The credit comes from reading the jet signed at the middle to third order.
  - It is right about the size of the remainder. Mine stays the size of the amplitudes, where the form's collapses when the carrier hugs. That is why (2) takes fewer cells. It is a difference in cost, not in what is possible.
- **Moved: the distance's order is now four, not three.** On the other design's kinds of row, third order ran past the budget once: a tilted winding row with four crossings 2.5e-8 m deep, which main also refuses. At fourth order nothing ran past the budget.
- **Moved: the cone.** I had not run it, and the second-order distance fails there, as the other design says. At fourth order it passes: 16–300 cells.
- **Moved: my round-4 cell counts (208–1952) are superseded.** That prototype read the speed's bounds more crudely. This round's bounds take the lesser of the whole-turn amplitude and the middle value plus the next amplitude times the half-width.
- **Not moved:** the agreed list above, and the lean to one function.
- **Now a trade, not a fork.** Ev should rule on it; each side's cost is in one line above.

**Measured this round.**
- Python only, in a scratch directory of my own, now removed. No crate run this round; the crate result on winding carriers is from round 4 (main at `b513b6bb`, 45 of 48 `Miss`).
- I did not have the other design's 66 rows. I rebuilt their kinds:
  - torus: 45 rows on three tori (R/r = 4, 10, 1e5) — a meridian in plane and tilted, Villarceau-like, along the outer equator, and a dipping top;
  - cone: 21 rows.

  My Villarceau rows came out as four-root crossings, not stand-offs. The other design's Villarceau stand-off rows are not reproduced.
- I re-implemented the two-factor bound for the torus. My counts (16–816) agree in order with the other design's 19–673.
- The distance constants (3 and 15, against measured maxima of 1.15 and 3.0) are loose and sound.

**Prototype limits.** No near-tangent pose, no root-slack meter, no `Tolerance` door. The cone's distance is read as the distance to one nappe, with no apex handling. Its clear test reads the cofactor at the cell's middle plus a rate, not as a fully derived bound.

**Not checked.**
- The crate's `half_angle::subdivision` under either bound.
- An ellipse against a torus on main.
- `Interval`.
- An ellipse held on its arc with a far centre.
- The cone form's conditioning at needle and flat half-angles, which the other design flags.

**Sequencing (either choice).**
1. Set up the torus value and delete the charges.
2. The walk takes a bound per cell.
3. Retire the ladder (`work/hone/half-angle-ladder-escalates-in-its-own-metric.md`).
4. The quadric and cone doors.
5. The near-tangent reach, with or before the root slack loses its `Rounded`.

Under (2), a quarter-turn first cut is part of step 2. The pads unit (U1) must not take `conic_torus_jet`'s charge before step 1.

**Off the question.** As in earlier rounds:
- `parallel_roots`' `acos` charge;
- `meridian`'s charge measured from the world origin;
- `CircleSphereHarmonic::frame_error`;
- the arc-range readers that nothing calls and U0 does not list.
