## For Ev

**Decision.** On a torus, the walk steps the torus's own polynomial, built at each point from the distance. The bound over a cell comes from that polynomial's amplitudes, interpolated from its values at 16 points round the turn and read in double-double. Every value, sign, root and margin is read from the distance at the point, in metres. Nothing at `f64` holds a rounding bound. Sphere and wall stay on the distance as built. The cone follows the torus, but lands later with its own measurements.

**The state.**
- **Read at a point:** the distance from the surface, in metres. On a torus that is `δ = hypot(ρ − R, z) − r`, with `ρ` the distance from the axis and `z` the height over the equator.
- **What the walk steps, on a torus:** `F = G·(G + 4Rρ)`, where `G = δ(δ + 2r)`.
- `F` is the distance times a cofactor that is positive on every torus the kernel holds (it holds only ring tori), so `F` and `δ` always agree in sign.
- `F`'s value and three derivatives at a cell's middle come from the distance's, by the product rule.
- **Where the bound comes from:**
- Along a circle, `F` is a trigonometric polynomial of degree two; along an ellipse, of degree four.
- Its values at 16 points determine it exactly. `Σ k⁴·|Aₖ|` over its amplitudes bounds its fourth derivative for the whole turn.
- The 16 values and their transform are computed in double-double and rounded once. That re-poses the sum: the only error left is the final rounding of the sum itself, however much the terms cancel.
- Nothing is expanded about the curve's centre. Along a curve that hugs the surface, every amplitude shrinks with the stand-off, so the bound sees what the curve does.
- **Placing a root:** the walk brackets each root on the distance. How a root is shown to lie within ε of where it is placed is choice A.
- **Sphere and wall:** the distance, bounded from the amplitudes of the squared distance from the centre or axis, as built.

**Crate figures.** 2,982 carriers against main: nine torus shapes, spheres and walls, three tolerances; circles and ellipses winding round the tube, along it, in a Villarceau circle's plane, and at a constant stand-off. Every root was checked by position against the exact oracle.

| root step under the state | answered | main answers, now refused | main refuses, now answered | roots more than Kε off |
|---|---|---|---|---|
| main | 1,856 | – | – | 0 |
| a rounding charge in the root step, as in main | 1,919 | 6 | 69 | 0 |
| that charge deleted, with nothing in its place | – | – | – | 180 carriers |
| a near-tangent test at the admission floor, at `f64` | 1,821 | 127 | 92 | 0 |
| the root's reading re-posed in double-double, or certified at `Interval` | unbuilt | | | |

- **In all three built rows:** no decided answer changes to another; every Villarceau-like carrier main answers is answered; every constant stand-off is a certified miss (main: 98 of 102). The whole battery takes 0.12 s (main: 0.13 s).
- **Two more nearly closed rings,** R 10 / r 9.9999 and R 495 / r 494.99: the state answers 32 and 16 of their Villarceau-like carriers; the distance walk answers none.
- **Double-double sums, on the five nearly closed rings:** no answer changes, every answer is placed, and the ellipse reader takes 46 to 50 µs per call against 44 to 51 µs.
- **Rejected: the distance stepped on a torus.** It loses 89 of main's answers, and 52 even with a second bound, which fails near a ring's hole.
- **Rejected: main with its centre expansion's charge deleted.** It places roots up to 2e-4 m from the true crossing.

**What newly refuses against main** (your standing condition). This depends on the root step.
- **With the charge kept: 6 carriers.** They are circles winding round the tube of a ring of R 600 m, r 300 m, at ε 1e-8. Main certifies two crossings, correctly; the charge refuses them.
- **With the near-tangent test at the floor: 127 carriers,** all shallow crossings, of which main places 116 correctly.
- By family: 76 along the tube, mostly on thin tori; 42 Villarceau-like, 30 of them on the nearly closed ring R 100 / r 99.9; 9 winding.
- In exchange, 92 carriers main refuses are answered, the 6 above among them.
- **With a re-posed or `Interval` root step:** to be measured. I expect it to refuse about what main refuses.
- **Not new under any root step:** 34 carriers that never leave the band's gap. Main refuses them, and so should every state.
- **Sphere and wall:** none. **Cone:** unknown until it is built.

**Choices that are yours.**

**A. How a root is shown placed, now that the root step may not hold a charge.**
- **(a) Re-pose the reading at the root** (recommended; unbuilt). Near a root, read the distance in double-double and round it once, then bisect on that reading.
- The error left is relative to the distance itself, so a root's place is decided wherever the geometry allows. It refuses only crossings whose bracket stays in the band's gap.
- It is the same remedy the amplitude sums use, and the crate shows it costs nothing there.
- **(a′) Certify the bracket at `Interval`** (unbuilt).
- Evaluate the distance at `Interval` at the bracket's two ends. Place the root when both enclosures have definite, opposite signs and the bracket spans at most ε of the curve; otherwise refuse as a tangency.
- It refuses where the actual rounding of the distance hides the crossing, which is main's reach.
- Use it if (a) does not hold.
- **(b) The near-tangent test at the admission floor,** as built.
- A crossing shallower than a sine of about 1e-5 on a 200 m lever, at ε 1e-8, refuses.
- That is the 127 above, 116 of them placed correctly by main.
- It is pure `f64` and needs nothing new.
- **(c) Keep the charge in the root step.** It refuses 6. It holds a rounding bound at `f64`, which the principle you affirmed on PR 8299 excludes.
- **Sequencing, also yours:**
- Landing the torus doors with (c) while (a) is built keeps one charge for a while. Main holds that charge today, so landing does not add one.
- The alternative is to land nothing until the root step is replaced.
- **If (a) or (a′) measures as expected, nothing in A is left for you to rule** beyond approving it. If neither does, the choice is (b)'s 127 against (c)'s charge.

**B. Ellipses against a nearly closed ring: no longer a choice.**
- **What was wrong.** With the amplitude sums read at `f64`, an ellipse's sum on a ring with a narrow hole rounded past the admission floor:
- R 300 / r 299.99: 2× to 11× the floor;
- R 495 / r 494.99: 16× to 31×;
- R 10 / r 9.9999: up to 2×.

The circle reader came within 15% of the floor on the largest ring.
- **Read in double-double** (now part of the state, on both readers): every one of those sums falls to its final rounding alone. No answer changes, nothing newly refuses, and the cost is unchanged. It is a re-posing, not a charge.
- **Dropped:**
- *Start with more pieces.* Doubling them leaves R 495 / r 494.99 past the floor, and the count needed grows with ring size times closure.
- *Refuse such ellipses.* It refuses carriers main answers, for no reason left.
- *Accept the past-floor sums.* Excluded by the floor.
- *Read the sum at `Interval`.* Not needed once the sum is well conditioned.

**C. The cone.**
- **(a) Follow the torus** (recommended). Modelled: an ellipse shifted within its own section plane is answered on 32 of 36 carriers.
- **(b) Step the distance.** Modelled: 15 of 36.
- Neither is built. Whatever the cone newly refuses comes to you before it lands.

**This PR's four decisions.**
1. **Decision 1.**
 - Stands: readers read the distance at the conic's point, in metres, with nothing charged.
 - Stands: this replaces PR 7523's third decision.
 - Changes: on a torus the walk steps `F`, formed from that distance and bounded by `F`'s amplitudes, which are interpolated in double-double. Roots are placed under choice A.
 - The bullet "Rejected: the surface's own polynomial" goes. What is rejected now: the distance stepped on a torus under either bound, and main with its charge deleted.
2. **Decision 2** becomes choice C.
3. **Decision 3** becomes the list of what newly refuses, above. It supersedes the earlier counts (3 of 38, then 81).
4. **Decision 4, the README sentence,** changes to say:
 - a reader reads a conic's distance from the surface at the point;
 - a bound over a cell is built from the amplitudes of a simple form, or of the surface's polynomial interpolated from values read at points, where a formula that cancels is re-posed rather than charged;
 - no expansion about a centre gives a decided value or an amplitude.

## For the orchestrator

**What the ellipse measurement moved** (the lane's figures, probe `2ea0de4dc`, battery v3, 3,426 carriers).
- **B is settled, and is no longer Ev's.** Double-double values and transform leave only the final rounding of `Σk⁴Aₖ`, which is relative and well conditioned. It changed 0 verdicts and costs about 0 µs, so it is a re-posing the state simply includes.
- **I drop my B(a), the `Interval` sum.** Once the sum is re-posed, nothing has to account for rounding.
- **More pieces drops:**
- still past the floor on R 495 / r 494.99 (5 of 6);
- its factor depends on ring size times closure, not on closure alone;
- it sizes the cut from an estimated rounding.
- **Refuse drops.**
- **The circle reader takes double-double too:** it was within 15% of the floor on R 495.
- **By the same logic I added A(a), re-posing the reading at the root,** ahead of A(a′), the `Interval` bracket. That is my inference from B's figures; the root step is unmeasured under either.

**What the lane would measure for A** (battery v3, by position, under A(a) and A(a′)). Each holds if:
- 0 misplaced roots;
- every one of the 277 / 180 is refused or placed;
- the carriers main answers that are now refused come close to the 6, setting aside the 11 main itself places past ε;
- most of the 116 are answered;
- the cost stays near 0.12 s.

Drop a form if it lands near (b)'s 127. If both drop, the question returns to Ev as (b) against (c).

**Unchanged from my round-9 report:**
- the reading of the built test (right in what it reads, too strict in its constant);
- my reply to the other report (sequencing is Ev's; more pieces drops, now on the crate);
- the far-corner ceiling behind the 6 lost gains;
- the cone, modelled only.

**What is from where.**
- From the crate (the lane's figures): every figure above.
- Modelled: the cone.
- Unbuilt: A(a), A(a′), the tighter ceiling, the cone.
- I ran nothing this round and made no scratch directory. `/home/user/cad` is untouched.
