## For Ev

**Recommendation (likely): every one of these readers reads the conic's distance from the surface's spine, at a point of the conic, as plain numbers (exact at `f64`, an enclosure at `Interval`).** The spine is a sphere's centre, a wall's axis, or a torus's core circle (the circle the tube runs round). The walk's remainder over a cell is that same distance's own second-derivative bound, so no harmonic and no quartic decides anything. In the final state:
- **Function (what the sign is read on):** `δ = hypot(ρ − R, h) − r` on a torus (`ρ` the distance from the axis, `h` the height), `|⊥q| − r` on a sphere or wall. Where the linearized residual is wanted it is formed as `(D − r)(D + r)/2r`, `D` that distance. It is read at the cell's middle: value and slope.
- **Remainder (how far that function moves over a cell):** `|δ″| ≤ speed²/ℓ + bend`.
  - `ℓ` is the least, over the cell, of the distance to the spine (and on a torus, to its axis); `speed` and `bend` are the conic's.
  - Where `ℓ` is not positive, the cell is decided on its value alone: clear if `|δ(mid)| − speed·half-width` is definitely past the band.
  - This is a mathematical bound, not a rounding bound.
- **Root count:** at most `2N`, with `N` the degree the surface and conic kinds give (2 or 4). It is never computed.
- **A root's placing:** `|δ(root)| / least slope`, with no rounding term. A crossing too shallow to place is the tangent pose, whose band reaches as far as the run's rounding reach. That is the rule "Float rounding" already gives the least turn's pole, read through the one `Tolerance` door.
- **The half-angle ladder stops running in these doors.** It is the quartic in `tan(θ/2)` built from the harmonics. Its answers are already dropped. It survives only to escalate, in its own metric, behind a rounding meter that decides at `f64`.
- **Whole-turn readings are posed as lengths.**
  - A first harmonic's extremes are the distance read at the two points its phase names, each within the second harmonic's swing. `c₀ ∓ A₁` is never formed.
  - The `A₂` lane is read as the projected carrier's ellipticity, `σ₁ − σ₂` (formed as a difference of lengths).
  - Incidence and whole-turn sups are read over windows.

**Is it a question?** The function has one plainly right answer: "Float rounding" already says a squared residual over a small `2r` "is re-posed (as a distance)". The one real choice, how the walk bounds a cell, I now settle the same way; see Measured below.

**Premise check (sure, measured).**
- The defect is not `f64` in general. It is two specific readings:
  - **Values taken off whole-turn harmonics.** Their condition number is `max|F| / |F|`, which no choice of centre removes once the carrier outsizes the surface.
  - **The torus quartic expanded about the torus's centre.** At `R = 3`, `r = 1e-5`, a pinned grazing row has its value off by 3.2e-10 m (320 bands at `ε = 1e-12`). The same pose read as a distance, or posed about a core point, is off by 8e-16 m.
- **Order hazard:** `conic_torus_jet`'s charge is load-bearing today. With it cut to 0.07×, that row certifies a false miss. Re-pose first, then delete the charge.
- The ellipse × torus walk does not read the jet at all; it reads `F` off the harmonics.
- "No product form for an ellipse" is the wrong thing to want. The distance at any one point has a product form, and an extreme is that reading at the extreme's point.

**Measured.** Both remainders are sound bounds; the question is whether either can come out low, and what each costs.
- **The amplitude sum `Σ k⁴Aₖ` can come out low.** Over 300 random ellipse × sphere poses (`a` up to 1000, `r` down to 1e-3), the computed sum fell below the exact one by up to 3.5·`u·T/2r` (`u` the unit roundoff, `T` the terms' magnitude). It enters a cell as `×h⁴/24`, `h` the cell's half-width, so it is harmless on small cells. But it is ill-conditioned exactly where the amplitudes cancel. A magnitude bound and the distance's bound cannot come out low.
- **Cells.** I prototyped two torus walks at `ε = 1e-9` and `1e-12` on seven poses: a tilted circle; a circle through the torus's axis; a crossing of a thin torus (`R/r = 3e5`); a degree-4 ellipse; 1 km circles dipping 1e-6 m and 1.6e-8 m; and `R = 100`, `r = 1e-3`.
  - Walk 1: the distance with its second-order bound.
  - Walk 2: the quartic posed about a core point, with a fourth-order magnitude bound.
  - Both found every root. Walk 1 took 28–160 cells, walk 2 16–148.

  Cell count does not choose between them, and the axis costs the distance walk nothing: 28 cells there, decided on value alone.

**Final states.**

**A — the distance, second-order cells (recommended).**
- **Makes true:** one function for signs, cells and roots, in metres. These go:
  - `ConicTorusHarmonics`, `ring_floor` and the floor/ceiling/reach conversions of `F` to metres, `CEILING_PAD`;
  - `conic_torus_jet` and `conic_torus_implicit`;
  - `Terms`, `noise`, and `TrigPoly`'s noise arguments;
  - the ladder in these doors.

  The bound names no kind of conic, so it serves any carrier with a speed and a bend.
- **Leaves:** the shared walk's contract becomes "the door supplies a cell's bounds" (today: a jet plus one global fourth derivative, and `Taylor::over` wants order ≥ 3). The touch path (`certified_subdivision_touching`) has no callers in these doors and keeps its own bounds.
- **Reversible:** yes. A tighter cell bound can be added later.

**B — the torus quartic posed about a point of the core circle (`geom_core::spline::compose::TorusPose`), with a fourth-order magnitude remainder.**
- Sound: no division, no singularity on the axis.
- But it keeps two functions in step: the residual for signs, the quartic for cells, joined by a floor, a ceiling and a reach in `|F|` per metre. Per the measurement it buys nothing in cells.
- Coherent, and my earlier lean. Now second.

**Rejected:**
- Harmonic values with the band sized by the rounding reach: "Float rounding" allows that only where no re-posing exists.
- Leaving it to `Interval`: "it does not certify around" an ill-posed formula, and `f64` would certify the false miss above.
- Keeping `Σ k⁴Aₖ` for the quadrics: it can come out low, and it keeps a second function beside the distance.

**Consequences.**
- Thin tori and large or far conics are answered where today they refuse on noise.
- Verdicts move, and the rows that pin a ladder escalation move to the walk's rows.
- Shallow crossings refuse as a tangency below a sine of about (coordinate scale)/(rounding reach): 2e-7 at metre scale at `ε = 1e-9`, `K = 10`.
- Whether the first-harmonic lane still earns its place is the unit's to check, pose by pose. Its two "required" poses become a walk Miss or a length-posed Lies, and a walk tangency refusal.

**Ratified text.**
1. PR 7523 (agent text you approved, "sounds good") says the conic polynomial answers "values and derivatives with a rounding bound read at the point". That contradicts PR 8299. Proposed wording: *values and derivatives at a point (plain at `f64`, an enclosure at `Interval`), and its magnitudes over a window.*
2. Optionally, one clarifying sentence in "Re-posing, never charging": *a function of a carrier's parameter is read at the carrier's point, as a distance; its expansion about a centre gives amplitudes and phases, never a decided value.*

**Confidence.**
- The function is the distance at the point: **sure**.
- The expanded quartic and harmonic values are ill-conditioned (measured): **sure**.
- A over B: **likely**.
- The tangent-pose meter: **likely**.
- `Interval` on the re-posed forms: **likely**, not run.

## For the orchestrator

**What moved, what did not.**
- **Moved on (1), the torus walk:** from the quartic posed about a core point with a fourth-order magnitude remainder, to the distance with its own second-order remainder. My objections were that the distance's jet needs divisions and a fourth-derivative bound of a distance. Both are answered by the second-order bound plus a value-only test near the spine, and I measured equal cell counts. The other report's objection to keeping `F` (singular on the axis) does not apply to the `TorusPose` form, so B stays coherent; it just keeps two functions and buys nothing.
- **Did not move on (2), the quadric remainder:** I measured that the amplitude sum can come out low, by ≤3.5·`u·T/2r` over 300 poses. "Safe as a sum of bounds" holds only on small cells. For uniformity the quadrics take the distance walk too: the Hessian of a distance to a point or a line is at most `1/distance`.
- **Moved on (3), the ladder:** it now retires in these doors as part of this answer. It was the last reader of `c₀` and of a rounding meter there.
- **Also moved:** the whole-turn extremes are the distance read at the phase's points, not my earlier "nearest/farthest distances generalized from `circle_sphere_harmonic`". The two agree in substance; theirs is simpler.

**Ran.** Python only, in a scratch directory under `~/.local/share/cad-work/`, now removed.
- The first round: the jet's error at two pinned rows, checked exactly with fractions.
- The amplitude deficit, checked exactly over 300 poses.
- The two prototype walks (cell counts and root counts above).

The prototypes are not the kernel's walk: no bisection, no slack meter, a simplified clear test. The quadric distance walk was not prototyped; I assumed it from the torus case.

**Not checked.**
- Who holds a `Tol` at the walk's callers, for the rounding reach.
- The first-harmonic lane's consumers (`Graze`, `kappa`).
- The site counts.

**Cut, agreeing with the other report's order.**
1. The walk's contract: the door supplies a cell's bounds.
2. The quadric doors.
3. The ladder's retirement (`work/hone/half-angle-ladder-escalates-in-its-own-metric.md`).
4. The torus.
5. The tangent-pose reach, landing with or before the unit that drops the root slack's `Rounded`.

`conic_torus_jet` must not be taken by the unit that deletes "pads on well conditioned formulas" (U1).

**Off-question defects** (agree with the other report's list):
- `circle_torus::parallel_roots`' `acos` charge.
- `meridian`'s world-origin charge.
- `CircleSphereHarmonic::frame_error`.
- The uncalled arc-range readers that U0 does not list (`circle_arc_residual_range`, `circle_residual_curvature_bound`, `torus_curvature_bound`, `scan_arc` and kin).
