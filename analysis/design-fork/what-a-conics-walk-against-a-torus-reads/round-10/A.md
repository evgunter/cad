## For Ev

**The decision.** This settles how a walk along a circle or ellipse certifies where it meets a torus, sphere, cylinder wall or cone, now that no `f64` site may hold a rounding bound.

**Recommended:**
- The walk reads the distance at the point. On a torus it steps the surface's polynomial, built from that distance.
- Each root is placed by a near-tangent test on a lever local to the surface.
- Where that test is undecided, the distance is read at `Interval` on either side of the root.
- What neither places is refused as a tangency.

Against main this refuses 51 rows that main answers. That class is yours to accept, and the cone is yours to schedule.

**Terms.**
- A *walk* certifies crossings. It cuts the curve's parameter into cells and, on each cell, bounds a function that vanishes on the surface: its value and three derivatives at the cell's middle, plus a bound on its fourth derivative over the cell.
- A *root step* places each crossing it finds within ε of the true one, or refuses.
- *Main* is the kernel today. Its root step holds an `f64` estimate of rounding (a "charge"), which the README's "Float rounding" text now forbids: "A rounding bound is not a value a site holds … What must account for rounding is evaluated at `Interval`."

**The state.**
- **Read at a point:** the distance from the surface, in metres. On a torus that is `δ = hypot(ρ − R, z) − r`, with `ρ` the distance from the axis and `z` the height over the equator. Signs, bisection, roots and margins all come from it.
- **What the walk steps, on a torus:** `F = G·(G + 4Rρ)`, with `G = δ(δ + 2r)`.
- `F` is the distance times a factor that is positive on every torus the kernel holds, so `F` and `δ` always agree in sign.
- `F`'s jet at a cell's middle comes from the distance's jet by the product rule.
- **The bound over a cell:**
- Along a circle `F` is a trigonometric polynomial of degree two; along an ellipse, of degree four.
- Its values at 16 points round the turn determine it. `Σ k⁴·|Aₖ|` over its amplitudes bounds the fourth derivative for the whole turn.
- The 16 values and their transform are computed in double-double and rounded once, so nothing that cancels is left in `f64`.
- Nothing is expanded about the curve's centre.
- A curve that hugs the surface has every amplitude about as small as its stand-off, so the bound sees what it does.
- **The root step:**
- At each root the walk decides the crossing's steepness against the run's rounding reach, `reach·|δ′|/|C′| − L`.
  - `reach` is read through the one `Tolerance` door.
  - `L`, the lever, is the size of what the point's reading sums: `|c − o|` (the curve's centre from the surface's) plus the curve's larger radius plus R.
  - The point is read about the surface's centre, `(c − o) + a·û cos θ + b·v̂ sin θ`, which is what makes a local lever sound.
- If that is definite, the root is placed.
- If not, the distance is read at `Interval` at the root ± ε/2 along the curve. If both enclosures are definite and opposite in sign, the root is placed. Otherwise the crossing is a near-tangent pose and refuses as a tangency.
- The test is read only in a window of the root ± Kε, so a crossing that lies off the arc does not refuse a miss of the arc.
- **Sphere and wall:** they step the distance, bounded from the amplitudes of the squared distance, with the same root step.

**The crate's figures.** Battery: 2,982 rows at ε 1e-8, 1e-9 and 1e-12, carriers winding round the tube, along it, in a Villarceau circle's plane, and at a constant stand-off. Every root was checked by position against the exact oracle. Main answers 1,856, all placed.

| root step | answered | main answers, now refused | main refuses, now answered | roots off |
|---|---|---|---|---|
| main's charge kept (forbidden) | 1,919 | 6 | 69 | 0 |
| the charge removed, nothing in its place | – | – | – | 180 rows past Kε |
| test with a world-sized lever | 1,821 | 127 | 92 | 0 |
| test with a local lever | 1,891 | 102 | 137 | 0 |
| `Interval` at every root | 1,843 | 94 | 81 | 0 |
| **local lever, `Interval` on the undecided arm** | **1,965** | **51** | **160** | **0** |
| distance re-read in double-double at every step | 2,722 | 0 | 866 | 117 rows past Kε |

- No row in any state is decided differently from main.
- On the 3,426-row battery, which adds two nearly closed rings, the recommended state answers 2,271: 51 of main's answers refused, 225 rows main refuses answered.
- Cost: 29 µs per row at the median, against main's 27.
- With the window narrowed to the root ± Kε, the world-lever test gives back 30 misses of the arc and nothing else moves. That is measured on the world-lever test, not yet on the recommended state.

**What newly refuses against main** (your standing condition): 51 rows, all refused as a tangency, none answered wrongly. Near the origin 34, far from it 17.

| shape (R / r) | carriers | tolerance | rows |
|---|---|---|---|
| 100 / 99.9, a nearly closed ring | in a Villarceau circle's plane | all three | 32 |
| 1 / 0.25 | along the tube | 1e-12 | 6 |
| 600 / 300 | along the tube | 1e-9 | 6 |
| 4 / 1 | along the tube | 1e-9 | 4 |
| 100 / 0.01 | in a Villarceau circle's plane | 1e-9 | 2 |
| a wall of radius 5 | a circle | 1e-9 | 1 |

- Each is a shallow crossing. Main places it through its rounding charge, which is an estimate, not an enclosure.
- The `Interval` reading encloses the actual rounding and cannot place these within ε. This class is the price of certifying the root rather than estimating it.

**Your choices.**
1. **The root step.**
 - **(a) Recommended:** local lever plus `Interval` on the undecided arm, refusing the 51 above.
 - **(b)** If the double-double re-reading proves sound once its frame matches the oracle's (one measurement, under way), the undecided arm reads the distance in double-double instead. That would refuse fewer. It would also add one sentence to "Float rounding": a value read in double-double and rounded once decides its sign past its final rounding. Adopting it would be yours.
 - **(c)** Keep main's charge at the root: 6 refused. It is forbidden by the text in force, and only you could grant the exception. Not recommended.
2. **The cone.** It follows the torus (its quadratic form read as the distance times `ρ cos α + z sin α`).
 - It is unbuilt. A model answers 32 of 36 shifted-section carriers, against 15 when the distance is stepped.
 - **Recommended:** it lands later, with its own run, and what it newly refuses comes to you then.
 - **Alternative:** hold this PR until the cone is built.

**PR 9001's decisions.**
1. **Decision 1.**
 - Stands: readers read the distance at the point, in metres, with nothing charged.
 - Stands: it replaces PR 7523's third decision, "read a rounding bound at the point".
 - Widened: on a torus the walk steps the polynomial built from that distance, its amplitudes interpolated in double-double.
 - Rejected:
   - the distance stepped on a torus (89 of main's answers refused);
   - main with its charge deleted (roots misplaced);
   - starting with more pieces on nearly closed rings (still past the floor).
2. **Decision 2:** the cone follows the torus, under choice 2.
3. **Decision 3:** the class of 51 above, replacing every earlier count.
4. **Decision 4, the README sentence:** "What a reader reads at a point is the distance to the surface. On a torus the walk steps the surface's polynomial, formed at the point from that distance; a bound over a cell comes from the amplitudes of a simple form, or of that polynomial interpolated from values at points read in double-double, never from an expansion about a centre. A root is placed where its crossing's pose at the run's rounding reach, on a lever local to the surface, is definite, or where the distance read at `Interval` on its two sides is; otherwise it is a near-tangent pose."

## For the orchestrator

**Recommendation and what moved me.** I recommend local lever plus `Interval` on the undecided arm (the lane's "L + I2"). It is the best sound form the crate measured.
- I had recommended re-posing the reading at the root in double-double (D). It measured unsound: 117 rows past Kε, at 15× the cost. I moved to the `Interval` form, which my round-9 report held as the fallback.
- The other report's round 9 asked for the local lever read about the centre. It measured sound and is part of the state.

**My round-9 conditions.**
- **D: not met as measured, but not closed.**
- The lane's caveat is real. On a crossing with a sine of 1e-6, a frame difference of one ulp moves the root by about u·R/sine, which is the size of the misses. D reads `û` and `n̂ × û`; the oracle reads the polar factor of the stored frame.
- **The single check:** re-run D's 117 with D reading the frame exactly as the oracle does (or the oracle reading D's frame).
- If none is off, D is sound. Run it as the undecided arm only, local lever plus double-double, which avoids its 398 µs cost.
- If any is still off, drop D.
- **`Interval` (my A(a′)): met in part.** It is sound and cheap, at 2 to 10 µs. I asked that the refusals of main's answers come out "close to the 6"; they are 51, half of the pose's 127.
- **The 30 "no crossing" rows:** answered on the world-lever test. They are a window artefact, not geometry, and it is fixed.
- **The "11 main misplaces":** withdrawn. Main places all 127.
- **The six lost gains:** the middle-value ceiling recovers none. Drop it; the six are rows main refuses.

**The one measurement I ask for:** local lever plus double-double on the undecided arm (in place of `Interval`), with D reading the frame as the oracle does and the window at the root ± Kε, by position on v2 and v3.
- It would change my recommendation if it shows 0 roots past ε, fewer than 51 of main's answers refused, and a median under about 40 µs.
- Fold the window fix into the L + I2 re-run in the same pass, so the class Ev reads is final.

**What is left for Ev:**
- accepting the class (51, or what the measurement leaves);
- if D-arm wins, the one sentence about a value read in double-double and rounded once;
- the cone's timing;
- the exception in 1(c), which I do not recommend.

**What the state needs that the tree lacks.**
- A bound-free double-double with sine and cosine, for the amplitude sums (and the D-arm, if adopted).
- It belongs in `geom_core` beside `Real`, or the oracle's `Dd` (`curve_face::conic_oracle::exact`) can be promoted with trigonometry added.
- `ssi::compensated` carries a bound per value, so it is not usable under the rule.
- An `Interval` reading of the distance at a point.
- The probe built it as a separate evaluation of the stored data. It belongs in `geom_brep::conic_distance` as `ConicDistance::value` generic over `Interval`, the carrier mapped to `Interval`.
- The `f64` walk stays.
- The point read about the surface's centre, with the lever, in `conic_distance`'s `value`/`jet`, through the centre door.
- The reach read through the one `Tolerance` door. The probe reads `rounding_reach` off the band; that is plumbing.

**What is from where.**
- From the crate (the lane's figures, probes `74c0d2f45` / `2ea0de4dc`): every number in the table and the class.
- Modelled: the cone.
- Unbuilt: the D-arm, the window fix on the recommended state, the cone.
- I ran nothing this round and made no scratch directory. `/home/user/cad` is untouched.
