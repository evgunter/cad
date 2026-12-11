## For Ev

**The decision.** How a walk along a circle or ellipse certifies where the curve meets a torus, sphere or cylinder wall, now that no `f64` site may hold a rounding bound. The walk is settled and built. One ruling is yours: whether a sign read off a double-double value may place a root, and on what footing. With it, nothing main answers is refused on the batteries; without it, 17 carriers are.

**Terms.**
- *Main* is the kernel today. Its root step holds a *charge*: an `f64` estimate of rounding, which "Float rounding" in `crates/geom-core/README.md` now excludes.
- A *walk* cuts the curve's parameter into cells. On each cell it bounds a function that vanishes on the surface, and so finds stretches with no crossing and *monotone pieces* holding exactly one.
- The *root step* places each crossing within ε of the true one, or refuses.
- ε is the run's tolerance: within ε is the same point, beyond Kε is definitely apart, and the *headroom* is (K − 1)·ε.
- The *rounding reach* is the admission rule read as a length: the longest lever over which a short `f64` chain's rounding still fits the headroom. It is about 5e7 m at ε 1e-8 and 5 km at ε 1e-12.
- A *pose* is a degenerate arrangement decided before a formula divides by something that vanishes there. Here it is a crossing too shallow to place: a near-tangent pose.
- `Interval` evaluates with enclosures. *Double-double* evaluates with about 32 digits and rounds once.

**The state.**
- **Read at a point:** the distance to the surface, in metres. On a torus `δ = hypot(ρ − R, z) − r`. Every sign, bisection, root and margin comes from it.
- **Stepped on a torus:** the torus's polynomial `F = G·(G + 4Rρ)`, `G = δ(δ + 2r)`. It is the distance times a positive factor.
- **The bound:** `F` along a circle has degree two and along an ellipse four, so 16 values round the turn fix it; `Σ k⁴|Aₖ|` over its amplitudes bounds its fourth derivative. The 16 values and their transform are read in double-double. Nothing is expanded about the curve's centre.
- **Sphere and wall:** the walk steps the distance, with the same root step.
- **The root step:**
1. Decide the crossing's pose: `reach · |δ′| / |C′| − L`, positive as an enclosure's sign. `L = |c − o| + the curve's larger radius + R`, with the point read about the surface's centre `o`. Positive: the root is placed, the value read as if exact.
2. Not positive: read the distance at the root ± ε/2 along the curve. Two definite, opposite signs place the root. Recommended: read it in double-double, on the footing in choice 1. Built alternative: read it at `Interval`.
3. Otherwise the root is unplaced. It refuses, as a tangency, any arc that overlaps the *window*: the narrowest bracket about the root whose two ends read definite, opposite signs at `Interval`, doubling outward from ε/2; failing that, the whole monotone piece. An arc clear of the window is answered as missing that crossing.
- **Still charged:** one arm of the sphere and wall doors, the closed-form one for a curve whose squared distance is a single harmonic. Main holds the same charge, so nothing new refuses. It is owed the same root step and lands with its own figures.
- **The cone** follows the torus and is not built.

**The crate's figures.** 2,982 carriers at ε 1e-8, 1e-9 and 1e-12: nine torus shapes, spheres and walls; curves winding round the tube, along it, in a Villarceau circle's plane, and at a constant stand-off. Main answers 1,856, every root within ε of an exact oracle. No row is decided differently from main under any step.

| root step | answered | main answers, now refused | main refuses, now answered | roots past ε |
|---|---|---|---|---|
| main's charge kept | 1,919 | 6 | 69 | 0 |
| charge deleted, nothing in its place | 2,381 | 0 | 525 | 180 carriers past Kε |
| pose alone | 1,891 | 102 | 137 | 0 |
| pose, `Interval` on the undecided arm | 2,032 | 17 | 193 | 0 |
| pose, double-double on the undecided arm | 2,171 | 0 | 315 | 0 with a narrower window; this run's positions are still owed |

- The last two rows include the sphere and wall walk. There, main's answers refused are 0 and 38 more carriers are answered.
- On a 3,426-carrier battery with two more nearly closed rings: 2,338 answered, 17 refused and 258 gained for `Interval`; 2,486, 0 and 389 for double-double.
- **864 edge carriers** have the arc's start set within 1e-5 m of a true crossing.

| arm and window | right | refused | true crossing missed |
|---|---|---|---|
| `Interval` arm, window as in the state | 210 | 576 | 0 |
| double-double arm, window as in the state | 229 | 517 | 0 |
| a fixed window of the root ± Kε | – | – | 34 |

- The fixed window is rejected.
- The remaining edge carriers (78 and 118) answer one meeting more than the oracle counts strictly inside, because the arc starts within the band of the surface.
- Cost: 33 to 38 µs per carrier at the median, against main's 20. The probe's `Interval` read is slow by construction, so this is an upper figure.

**What newly refuses against main.**
- **With the double-double arm:** nothing on either battery.
- **With the `Interval` arm:** 17 carriers, each a circle along the tube 0.1 µm to 10 µm from tangency, each refused as a tangency, none answered wrongly.
- R 1 / r 0.25 at ε 1e-12: 6.
- R 600 / r 300 at ε 1e-9: 6.
- R 4 / r 1 at ε 1e-9: 4.
- R 100 / r 0.01, a Villarceau-like circle at ε 1e-9: 1.
- **One body:** a torus of R 1, r 0.25 at the origin; a circle along its tube tilted 2e-4 and standing 1e-6 m inside tangency; ε 1e-12. Main certifies two crossings, correctly. The distance's enclosure there is wider than its change over ε/2 of the curve, so `Interval` cannot bracket them.

**What is yours to decide.**

1. **What a sign read off a double-double value is.**
 - Under the rule as written it is an `f64`-kind value, computed as if exact. Nothing in it bounds its own rounding, so a root placed by it is believed placed, not shown.
 - **(a) Recommended: admit double-double as `f64` is admitted, one precision up.**
   - "Float rounding" gains one sentence: a double-double chain has its own rounding reach, the run's with u² in place of u, read through the same `Tolerance` door.
   - A sign is read off a double-double value only on the definite arm of a pose at that reach, with the slope read in double-double too.
   - Then the root is shown on the same footing as every `f64` value in the kernel. The pose is unbuilt; it should refuse nothing on these batteries.
 - **(b) Keep the text.** The undecided arm reads at `Interval`, as built. The 17 above refuse.
 - **(c) Keep the text and enclose the double-double read.** An `Interval` with double-double ends, unbuilt, with its own sine and cosine. It should answer what (a) answers, at more machinery and cost.
2. **The window reads `Interval` inside the `f64` door,** at one root, instead of re-running the whole walk at `Interval`. I read the rule as allowing it: the enclosure is the bound. Say if you read it otherwise.
3. **The cone.** Recommended: it lands later with its own run. Alternative: hold this PR for it.

**This PR's four decisions.**
1. Stands and still replaces PR 7523's third decision: every reader reads the distance at the point, nothing charged. Added: the torus's polynomial, its amplitudes in double-double, and the root step above.
2. The cone follows the torus, separately.
3. What newly refuses is the list above, replacing every earlier count.
4. The README sentence: "What a reader reads at a point is the distance to the surface. On a torus the walk steps the surface's polynomial, formed at the point from that distance; its amplitudes come from values at points round the turn, read in double-double. A root is placed on the definite arm of its crossing's pose at the run's rounding reach, or where the distance read on its two sides brackets it; an unplaced root refuses within the bracket `Interval` can show."

## For the orchestrator

**Final state of the root step.** The local-lever pose; the undecided arm reading the distance in double-double at the root ± ε/2, behind a second pose at a double-double reach; the window with ends read at `Interval`; the sphere and wall walk arm on the same step; the first-harmonic arm left as main has it in this unit.

**The owed run, both branches.** Its rows are already on the lane's branch (commit `758d1dfd8`); I counted them, and the lane's report by position settles it.
- **Double-double arm stands** if, for LD with the window's ends read at `Interval`:
- no root is past ε on either battery;
- no row is decided differently;
- no crossing is missed on the edge rows;
- each "one more" row has its arc's start within ε of the surface.
My count of its rows: 0 of main's answers refused, 315 and 389 gained, edge rows 229 right, 517 refused, 118 one more, 0 missed.
- **Otherwise** the arm is `Interval`: class 17, and choice 1 drops out.
- If Ev declines 1(a) and 1(c), the arm is `Interval` whatever the figure.
- **Window with double-double ends:** not in the state. My count of its edge rows shows 2 true crossings missed (ε 1e-12, R 100 / r 0.01, arc starting Kε before the crossing).
- These may be the oracle's frame, not the read: at that tolerance u·R/sine exceeds Kε.
- Even if re-judging on the matched oracle clears them, the `Interval`-ended window is shown and refuses only 24 more edge rows.

**A double-double sign under the rule.** It is the rule's first half (computed as if exact), not its second (an enclosure). For a root to be shown, the code must hold one of:
- the pose at a double-double reach, from the `Tolerance` door, decided with the slope read in double-double (an `f64` slope is noise below about 1e-16);
- an enclosure of the two reads.

Either way the read must take the stored û, the exact n̂ × û and exact products a·û. The lane's first probe did not, and was 3e-7 m off. An unstated "double-double rounding is negligible" is a rounding bound held nowhere.

**What moved me.**
- The re-judged double-double read places every root of the stored curve. My round-10 "drop it" was wrong about misplacement.
- LD answers all 17 and 122 more carriers than the `Interval` arm. The gap is large enough to ask Ev for.
- The fixed ± Kε window missing 34 crossings confirms my round-10 objection. The window I asked for is built and sound on the edge rows.
- The lever from the stored point and the double-double needing no trigonometry for the sums are both confirmed.

**What did not move.**
- My conditioning argument stands against the double-double read as the whole reader with no pose. The lane confirms that a u-sized frame difference moves a sine-1e-7 crossing by tens of Kε.
- LD answers that argument: it places only where the `f64` root and the double-double root agree within ε/2.
- The other report's sentence ("a value read in double-double and rounded once decides its sign past its final rounding") is the believed form. I would not put it to Ev without the pose.

**Open for the lane.**
- Which curve is the conic: the stored û with exact n̂ × û, the `f64` `v_ref`, or the oracle's polar factor? The oracle should read the first, and the README's "the curve its stored numbers state" should name it.
- The first-harmonic arm's end form: its "harmonic is constant" decided as a geometric pose (axis through the sphere's centre, or coaxial with the wall), its roots through the same step. Unmeasured.

**Re-run or taken.**
- I ran no cargo. I recounted the lane's rows for the landing state (2,032 / 17 / 193 and 2,338 / 17 / 258, the 17 by shape), LD under both windows, and all five edge-row files. These match the lane's figures where it reported them.
- I am taking from the lane: every root position, D's re-judging on the matched frame, and the sphere and wall split.
- "Should refuse nothing" for the double-double pose is my arithmetic (sines down to about 1e-22 pass), not a run.
- The cone is still a model.

**Housekeeping.** No scratch directory this round. `/home/user/cad` is untouched apart from `FETCH_HEAD`.
