## For Ev

**The decision.** I ask you to ratify one sentence for "Float rounding", so that a sign read in double-double counts on the same footing as a sign read in `f64`. With it, the walk below refuses nothing that main answers on either battery and answers 315 carriers that main refuses. Without it, 17 valid carriers that main answers newly refuse.

**The sentence:** "A chain on the stored numbers, read in double-double and rounded once, decides a sign past the double-double admission floor: 16 units of double-double rounding (u², u = 2⁻⁵³) per metre of the run's box, read through the same `Tolerance` door as the `f64` floor."

**Terms.**
- **Main:** the kernel today. Its root step holds an `f64` estimate of rounding, a *charge*, which "Float rounding" now excludes: "at `f64` nothing reads, combines or decides a rounding bound; what must account for rounding is evaluated at `Interval`, whose enclosure is the bound."
- **Admission floor:** the ratified allowance for a short `f64` chain, 16·u per metre of the box. A value is decided only past it.
- **Rounding reach:** that floor restated as a length against the band's headroom (K − 1)·ε.
- **ε:** within ε is the same point; beyond Kε is apart.
- **Double-double:** about 32 digits, carried as a pair of `f64` numbers.
- **`Interval`:** evaluation with outward-rounded enclosures.
- **Walk:** cuts the curve's parameter into cells. On each cell it bounds a function that vanishes on the surface, from its value and three derivatives at the cell's middle plus a bound on its fourth derivative over the cell.
- **Root step:** places each crossing within ε, or refuses.

**The state.**
- **Read at a point:** the distance to the surface, in metres. On a torus, `δ = hypot(ρ − R, z) − r`. Every sign, bisection, root and margin is read from it.
- **Stepped on a torus:** `F = G·(G + 4Rρ)`, where `G = δ(δ + 2r)`. That is the distance times a positive factor, so the two always share a sign.
- **The bound over a cell:**
- `F` has degree two along a circle and four along an ellipse, so its values at 16 points round the turn fix it.
- `Σ k⁴·|Aₖ|` over its amplitudes bounds its fourth derivative.
- The 16 values and their transform are read in double-double and rounded once.
- Nothing is expanded about the curve's centre.
- **Sphere and wall:** the walk steps the distance, with the same root step.
- **The root step, three parts:**
1. **Pose.** Decide `reach·|δ′|/|C′| − L`, where `L = |c − o|` + the curve's larger radius + R. Here `c` is the curve's centre (from its stored point), `o` is the surface's centre, and the point is read about `o`. If this is definite, the root is placed.
2. **Undecided arm.** Read the distance in double-double at the root ± ε/2 along the curve. If both values are past the double-double floor and opposite in sign, the root is placed.
3. **Window.** Otherwise the root refuses, as a tangency, over the narrowest bracket about it whose two ends read definite, opposite signs at `Interval`, doubling out from ε/2. Failing that, it refuses over its whole monotone piece. An arc clear of that window is answered.
- **The cone:** it follows the torus (its form read as the distance times `ρ cos α + z sin α`). It is not built and lands later with its own figures.

**Measured on the crate.** Two batteries: 2,982 carriers, and 3,426 with two more nearly closed rings. They hold nine torus shapes, spheres and walls, at ε 1e-8, 1e-9 and 1e-12; curves winding round the tube, along it, in a Villarceau circle's plane, and at a constant stand-off. Main answers 1,856 and 2,028 of them. Every root was checked by position against an exact oracle.

| root step | answered | main answers, now refused | main refuses, now answered | roots past ε |
|---|---|---|---|---|
| main's charge kept (excluded) | 1,919 | 6 | 69 | 0 |
| charge deleted, nothing in its place | 2,381 | 0 | 525 | 180 carriers past Kε |
| **recommended: double-double arm, floor check** | **2,171 / 2,486** | **0 / 0** | **315 / 389** | **0** |
| alternative: `Interval` arm | 2,032 / 2,338 | 17 / 17 | 193 / 258 | 0 |

- No carrier is decided differently from main under any of these steps.
- The floor check cleared every root the arm placed by at least 2e8 times the floor. It moved no answer.
- The double-double square root, measured on 400 cases, errs by at most 1.6 u² of its result, a tenth of the floor.
- **864 edge carriers**, with the arc starting within 1e-5 m of a true crossing:

| | right | refused | true crossing missed |
|---|---|---|---|
| recommended | 229 | 517 | 0 |
| `Interval` arm | 210 | 576 | 0 |
| a fixed window of root ± Kε (rejected) | | | 34 |

- **Cost:** 37 µs per carrier at the median, against main's 20 µs in the same run.

**What newly refuses against main.**
- **Recommended:** nothing on either battery.
- **Alternative:** 17 carriers, all refused as a tangency, none answered wrongly.
- circles along the tube, at stand-offs of 0.1 to 10 µm: R 1 / r 0.25 at ε 1e-12 (6); R 600 / r 300 at 1e-9 (6); R 4 / r 1 at 1e-9 (4);
- one Villarceau-like circle on R 100 / r 0.01 at 1e-9.
- **One body:** a torus of R 1, r 0.25, and a circle along its tube tilted 2e-4, standing 1e-6 m inside it, at ε 1e-12. Main places two crossings correctly. An `f64` enclosure is wider than the distance's change over ε/2, so the alternative refuses.

**What is yours.**
1. **The sentence above.**
 - Recommended: ratify it. It is the `f64` admission rule restated one precision up: a sign decided past a ratified floor, never past a value a site holds.
 - It is true only of a double-double type that holds, as code and tests:
   - add, multiply, divide and square root by the published double-word algorithms (exact two-sum, and two-product through a fused multiply-add), each tested against 50-digit arithmetic within its published bound of a few u²;
   - sine and cosine with a stated error, tested the same way (reduction by π/8, constants rounded once);
   - inputs that are the stored numbers, products formed in double-double, and one rounding at the end.
 - A chain under the floor is one of a dozen such operations, inside the box.
 - **Alternative, keep the text:** the arm reads at `Interval` and the 17 refuse.
 - **Rejected: enclose the double-double read in an `Interval` with double-double ends.** It needs outward-rounded double-double arithmetic with sine, cosine and square root, none of which exists. It would answer what the sentence answers, at more machinery and cost.
2. **The window reads `Interval` at one root, inside the `f64` door,** not by re-running the whole walk at `Interval`. I read the rule as allowing this. Say if you read it otherwise.
3. **The cone:** it lands later with its own run (recommended), or this PR waits for it.

**The curve a placed root belongs to: not decided here.**
- Today the readers take the stored frame differently:
- the `f64` walk computes `n̂ × û` at `f64`;
- the double-double read uses `n̂ × û` exactly;
- the probe's `Interval` read widens the `f64` frame;
- the oracle uses the frame's nearest rotation.
- On a real carrier (R 100 / r 0.01, ε 1e-12) these move a crossing by 2.1e-11 m, about 2 Kε.
- Which curve the stored frame means is your question on PR 9007.
- Here it is a condition on landing: the double-double arm and the window's `Interval` ends read that one curve, so a placed root is a root of it. The `f64` walk may read a rounding of it, because its decisions are past the `f64` floor.

**This PR's four decisions.**
1. **What readers read:** it stands, and still replaces PR 7523's third decision. Every reader reads the distance at the point, with nothing charged. Added: on a torus the walk steps the polynomial formed from that distance, its amplitudes read in double-double, with the root step above.
2. **The cone:** it follows the torus, separately.
3. **What newly refuses:** nothing on the batteries (17 if the sentence is declined). This replaces every earlier count.
4. **The README** gains this sentence: "What a reader reads at a point is the distance to the surface; on a torus the walk steps the surface's polynomial formed from it, bounded from amplitudes of values at points round the turn read in double-double, never from an expansion about a centre. A root is placed on the definite arm of its crossing's pose at the rounding reach, or where the distance read in double-double on its two sides decides opposite signs past the double-double floor; an unplaced root refuses over the narrowest bracket `Interval` shows." It gains the rule sentence in choice 1 as well.

## For the orchestrator

**The rule: where the two reports split.** Measured, the two forms are identical: same answers, and neither moves a root. The split is over which statement is true of what the arm decides.
- **The floor form (mine).** The arm reads two signs. A sign is shown if `|δ|` is past what the chain can err by, which is exactly how every `f64` decision is shown.
- **The second pose at a double-double reach (the other report's).** It shows that rounding moves the root by less than the headroom. That is the pose's question, not the bracket's.
- It does not imply the floor: at the pose's threshold, `|δ(±ε/2)|` is about `0.9·u²·L`, under `16·u²·box`.
- It needs a slope read in double-double that the arm does not otherwise use.
- **How to put it to Ev, if the other report holds its form:** "the arm's signs past a double-double floor" against "the crossing's steepness past a double-double reach". They are measured identical, and I recommend the first.
- **Common ground:** we agree on the type obligations, and we agree to reject both the believed form and the double-double-ended `Interval`.

**What moved me.**
- **The run I conditioned on:** LD with the `Interval`-ended window loses 0 of main's answers, places every root, and misses no edge crossing. That makes the double-double arm the recommendation.
- **The measured square-root error** (1.6 u²) shows the floor is not tight.
- **The curve:** the probe's `Interval` read encloses the `f64` frame, not the nearest rotation that PR 7131 prescribes and PR 9007 recommends. So the window's proven bracket and the arm's placed root are today about different curves, a frame rounding apart. That is a landing condition, not this decision.

**What did not move me.**
- The `Interval`-ended window over the double-double-ended one: the latter's 2 edge flips between frames are what a refusal should catch.
- The first-harmonic arm stays owed.

**Re-run or taken.** I ran nothing. Every figure is the lane's (probes `758d1dfd8`, `89f7b40a1`). The `0.9·u²·L` comparison is my arithmetic.

**What the landing unit owes.**
- **A bound-free double-double in `geom_core`,** promoted from `conic_oracle::exact::Dd` (`ssi::compensated` holds a bound per value, and is excluded):
- add, multiply, divide and square root by the published algorithms;
- sine and cosine by π/8 reduction;
- each tested against 50 digits within its stated bound.
- **The floor in the `Tolerance` door,** if Ev ratifies.
- **`ConicDistance::value` at `T = Interval`,** and the double-double read, both on the curve PR 9007 settles (nearest rotation: its enclosure at `Interval`, and its double-double polar factor in the arm).
- **The lever from the stored point.**
- **The first-harmonic arm of sphere and wall:** its charge goes, routed to the walk arm or re-posed as a geometric pose. Report what it newly refuses before landing.
- **The cone,** as its own unit.
- **For an issue:** on edge carriers, 118 answer one meeting more than the oracle counts strictly inside the arc, because the arc starts within the band. That is the end rule, the same in every window.

**Housekeeping.** No scratch directory. `/home/user/cad` is untouched.
