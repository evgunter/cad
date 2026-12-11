## For Ev

**The decision.** What a walk along a circle or ellipse reads against a torus, sphere, cylinder wall or cone, and how it places a root with nothing charged at `f64`. Recommended: the state below, whose root step is a near-tangent pose at the run's rounding reach, with the pose's undecided arm read at `Interval`. Measured in the crate, it places every root within ε and refuses 51 carriers main answers; 32 of those should return with one fix that is not yet measured in combination.

**The state.**
- **Read at a point:** the distance to the surface, in metres. On a torus, `δ = hypot(ρ − R, z) − r`. Signs, bisection, roots and margins all come from it.
- **Stepped on a torus:** the torus's polynomial `F = G·(G + 4Rρ)`, `G = δ(δ + 2r)`, formed at the point as distance × a positive cofactor.
- **The bound:** along a circle `F` has degree two, along an ellipse four, so 16 values round the turn fix it; `Σ k⁴|Aₖ|` bounds its fourth derivative. The 16 values and their transform are read in double-double and rounded once. That re-poses a sum that cancels; it is not a charge.
- **Sphere and wall:** the distance, as built on the branch. **Cone:** follows the torus, unbuilt, and lands later with its own figures.
- **The root step** (torus doors):
1. The crossing's pose is decided first: `reach · |δ′| / |C′| − L`, positive as an enclosure's sign. `reach` is the run's rounding reach from the one `Tolerance` door. `L = |c − o| + the conic's larger radius + R`, with the point read about the surface's centre `o` as `(c − o) + a·û cos θ + b·v̂ sin θ`. Positive: the root is placed from the value read as if exact.
2. Not positive: the distance is read at `Interval` at the root ± ε/2 of arc. If both enclosures are definite and of opposite sign, the root is placed.
3. Otherwise the carrier refuses as a tangency.
- On sphere and wall the root step still holds main's charge in every run below. The same step is to replace it there; what that refuses is not measured.

**The crate's figures.** 2,982 carriers at ε 1e-8, 1e-9 and 1e-12: nine torus shapes, spheres and walls; circles and ellipses winding round the tube, along it, in a Villarceau circle's plane, and at a constant stand-off. Main answers 1,856, every root within ε. Every root was checked by position against the exact oracle. No root step changes a decided answer to a different one.

| root step, under the state | answered | main answers, now refused | main refuses, now answered | roots off |
|---|---|---|---|---|
| main's charge kept | 1,919 | 6 | 69 | 0 |
| charge deleted, nothing in its place | 2,381 | 0 | 525 | 180 carriers past Kε |
| distance re-read in double-double, no pose | 2,722 | 0 | 866 | 117 carriers past Kε |
| pose, `L` in world coordinates | 1,821 | 127 | 92 | 0 |
| pose, `L` about the surface | 1,891 | 102 | 137 | 0 |
| `Interval` read at every root, no pose | 1,843 | 94 | 81 | 0 |
| **pose about the surface, undecided arm at `Interval`** | **1,965** | **51** | **160** | **0** |

- On the extended battery (3,426 carriers, two more nearly closed rings) the recommended step answers 2,271, refuses the same 51 and answers 225 that main refuses, with no root off.
- Cost: 29 µs per carrier at the median, against 27 µs with the charge. The whole battery takes 0.15 s.
- The six carriers the charge refuses (circles winding round the tube of R 600 / r 300 at ε 1e-8) are answered and placed.
- The double-double sums change no answer and cost nothing measurable. With the sums at `f64`, ellipses on nearly closed rings rounded up to 31 times past the admission floor, and doubling the starting pieces did not cure the largest ring.
- **Rejected:**
- the distance stepped on a torus: loses 89 of main's answers, or 52 with a second bound;
- main with its charge deleted: roots up to 2e-4 m off;
- the double-double re-read without a pose: roots about 30 Kε off on crossings of sine near 1e-6, and 15 times the cost.

**What newly refuses against main.** 51 carriers, each refused, none answered wrongly. All are circles 0.1 µm to 10 µm from tangency (7 to 10 at each stand-off). 34 are near the origin and 17 far; 25 are at ε 1e-9, 18 at 1e-12 and 8 at 1e-8.

| torus (R / r) | family | ε | count | main's answer |
|---|---|---|---|---|
| 100 / 99.9 | Villarceau-like | all three (8 / 12 / 12) | 32 | the arc misses |
| 1 / 0.25 | along the tube | 1e-12 | 6 | two crossings |
| 600 / 300 | along the tube | 1e-9 | 6 | two crossings |
| 4 / 1 | along the tube | 1e-9 | 4 | two crossings |
| 100 / 0.01 | Villarceau-like | 1e-9 | 2 | one crossing |
| wall, radius 5 | circle | 1e-9 | 1 | four crossings |

- **The 32.** Each carrier crosses twice round the turn, both crossings off the arc. The unplaced root's refusal covers its whole monotone piece, which reaches the arc. With the refusal narrowed to the root's neighbourhood, the pose alone gets all 30 of its such carriers back. The same narrowing under the recommended step is not measured; I expect about 19 carriers to remain.
- **The 18 crossings.** Shallower than a sine of about 1e-3, where the distance's enclosure is wider than its change over ε/2 of arc. Main places them by its charge.
- **The wall circle.** Refused by the charge that remains on the wall door.
- **Sphere and wall under the new root step, and the cone:** unknown until measured, and told to you before they land.

**What is yours to rule.**
1. **The class above.**
 - (a) Recommended: accept it. That is 51 as measured, about 19 expected once the refusal is narrowed, in exchange for 160 carriers main refuses.
 - (b) Keep the charge: 6 refused and 69 gained, but an `f64` site holds a rounding bound, which the text you affirmed on PR 8299 excludes. Only you can grant that.
 - A possible reduction, unbuilt: the `Interval` arm could place a root shown within the headroom (K − 1)·ε, as the pose already allows, instead of within ε/2. It would refuse fewer and certify more loosely.
2. **Where the `Interval` read sits.**
 - As measured, the `f64` door reads the distance at `Interval` at the root only; that adds 2 µs per carrier.
 - The alternative is to re-run the whole walk at `Interval`. It is unbuilt and needs the carrier lifted to `Interval`.
 - I read "What must account for rounding is evaluated at `Interval`" as allowing the first: the enclosure is the bound and no `f64` value holds one. Say if you read it otherwise.
3. **The cone.**
 - Recommended: it follows the torus and lands later with its own run. A model answers 32 of 36 shifted ellipses that way, against 15 with the distance stepped.
 - Alternative: hold this PR for it.

**This PR's four decisions.**
1. **What readers read.** Stands, and still replaces PR 7523's third decision: every reader reads the distance at the conic's point, nothing charged. Added: on a torus the walk steps the polynomial formed from that distance, bounded from amplitudes interpolated in double-double, and roots are placed by the root step above. "Rejected: the surface's own polynomial" goes; the rejected list above replaces it.
2. **The cone.** It follows the torus and lands separately (item 3 above).
3. **What newly refuses.** Replaced by the class above. Every earlier count is superseded.
4. **The README sentence** becomes: "What a reader reads at a point is the distance to the surface. On a torus the walk steps the surface's polynomial, formed at the point from that distance; its amplitudes come from values at points round the turn, read in double-double. A root is placed on the definite arm of its crossing's pose at the run's rounding reach, or where the distance read at `Interval` brackets it; otherwise it is a near-tangent pose."

## For the orchestrator

**Recommendation.** One state: the pose with the local lever and the point read about the surface's centre, its undecided arm read at `Interval` (the lane's L + I2). Both my round-9 conditions are met:
- local lever with the re-posed read: no root beyond ε;
- `Interval` arm: 79 of the 127 back, none wrong, 2 µs per row.

**What moved me.**
- The lever recovers far less than I implied: 28 of the 127. The constant is the larger part, and only `Interval` recovers it.
- `Interval` alone is not the answer either: it refuses 94, the six among them, because its ± ε/2 bracket is stricter than the pose's headroom. The union is what works.

**The double-double re-read without a pose (the other report's recommended form).** Drop it as a root step.
- The lane's caveat leaves the 117 misses formally open; an oracle reading the same stored û and v̂ = n̂ × û would close it.
- Even matched, it fails on conditioning. The caveat itself shows a change of u in the frame moves these roots by about 30 Kε, so no other `f64` reader of the same conic reproduces the root. The README has such a pose decided first.
- The `Interval` arm limits itself to well-conditioned crossings; this form does not. It also costs 15 times as much.

**One measurement I ask for.** It fixes the class Ev is told, not the form. One run of L + I2 on both batteries, by position, with:
- the tangency's window set to the narrowest bracket about the root whose two ends read definite, opposite signs at `Interval`, doubling outward from ε/2;
- the same root step in place of the charged slack on the sphere and wall doors.

Report the rows main answers that are now refused, per door, and any root off. If only one part can be run, run the window.

**Why not the lane's ± Kε window.** It is not sound as a rule. An unplaced root's true position is uncertain by enclosure / sine, which on the R 100 / r 99.9 Villarceau-like rows is about 1e-4 m, far past Kε. The battery shows none off only because those crossings lie far from the arc.

**Not in the tree, and where it goes.**
- A bound-free double-double in `geom_core` beside `Real`, promoted from `geom_brep::curve_face::conic_oracle::exact::Dd`. `ssi::compensated` carries a bound per value and is not usable.
- That double-double needs no sine or cosine: the 16 angles are fixed multiples of π/8 (five constants), and `F` is a polynomial in the point's coordinates, so add and multiply suffice. The lane's sine and cosine served only the dropped re-read.
- An `Interval` reading of the distance. The probe's `interval_delta` is a separate evaluation called through a string round-trip, and it compares enclosure ends raw. For landing it is `ConicDistance`'s own `value` at `T = Interval` in `crates/geom-brep/src/conic_distance.rs`, with the conic and surface lifted, decided through `decide(.., Margin::sign_of(..), Band::enclosure_sign())`.
- The lever's source. The probe reads `conic.center()` under `#[allow(clippy::disallowed_methods)]`. The landing lever must come from the conic's stored point, or a conic held about its arc reads a centre that runs off.

**Checks I ran.** No cargo. I tallied the lane's round-8 rows at probe `74c0d2f45`.
- Every count in the table reproduces on both batteries.
- 32 of L + I2's 51 are rows main answers with no crossing, which is why I expect the window to cut the class to about 19.
- The window run for the pose alone gives 1,851 answered, 97 lost and no main miss among them.
- The sphere and wall rows refuse 105 times by the quadric meter in L + I2, and the pose code sits inside the torus branch only, so the charge remains there.
- The breakdown of the 51 by shape, family, tolerance, placement and main's answer is my count.

**Not checked.**
- Root positions against the oracle: the lane's figures.
- "About 19" is an expectation from the pose-alone window run, not a measurement.
- The "sine about 1e-3" for the 18 crossings is my arithmetic.
- The cone is still a model.

**Where the other report and I now stand.**
- We agree on the walk, the ellipse remedy and the charge being excluded.
- Its fallback (the `Interval` bracket) is half of the state I recommend; its first choice measured unsound.
- Its sequencing choice (land with the charge meanwhile) is moot now that a sound uncharged step is built.

**Housekeeping.** I made no scratch directory this round. `/home/user/cad` is untouched apart from `FETCH_HEAD`.
