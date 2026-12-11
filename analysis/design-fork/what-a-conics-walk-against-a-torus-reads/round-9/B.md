## For Ev

**The decision.** What a walk along a circle or ellipse reads against a torus, sphere, cylinder wall or cone, and how it places a root with nothing charged at `f64`. The walk is settled by the crate. The root step is settled in kind (a near-tangent pose at the run's rounding reach, no charge), but as built it refuses 127 rows main answers, and the two forms that would refuse fewer are unbuilt. That is choice 1, and it is yours.

**The state.**
- At a point, every reader reads the distance to the surface (on a torus `hypot(ρ − R, z) − r`). Signs, bisection, roots and margins all come from it.
- On a torus the walk steps the surface's polynomial, formed at the point as distance × cofactor. Its fourth-derivative bound comes from amplitudes interpolated from 16 point values round the turn.
- Those 16 values and their transform are read in double-double and rounded once. This is an error-free transformation and holds no bound.
- Sphere and wall step the distance, as built on the branch.
- The cone follows the torus (distance × `(ρ cos α + z sin α)`). It is unbuilt and lands later with its own run.
- At each root the crossing's pose is decided first: `reach · |δ′| / |C′| − L`, positive as an enclosure's sign. `reach` is the run's rounding reach from the one `Tolerance` door; `L` is the length the read sums.
- Definite: the root is placed from the value read as if exact.
- Not definite: a near-tangent pose, today a tangency refusal.

**The crate's figures.** The battery is 2,982 rows at ε 1e-8, 1e-9 and 1e-12; main answers 1,856. No state decides any row differently from main.

| state | answered | main answers, now refused | main refuses, now answered | roots off a true crossing |
|---|---|---|---|---|
| main (root charged) | 1,856 | – | – | – |
| distance stepped, as first built | 1,826 | 89 | 59 | 0 |
| state above, root still charged | 1,919 | 6 | 69 | 0 |
| charge removed, nothing in its place | 2,381 | 0 | 525 | 180 rows hold a root more than Kε off |
| pose, `L` in world coordinates (built) | 1,821 | 127 | 92 | 0; every root within ε |
| pose, `L` from the torus's centre (probe) | 1,890 | 97 | 131 | 5 roots between ε and Kε off |

- The charge was doing real work: with it removed and nothing in its place, 180 rows certify a misplaced root.
- The six rows the charged state loses (winding circles on R 600 / r 300 at ε 1e-8) refuse because of the charge. Under the pose they are answered and placed.
- Nearly closed rings, on the extended 3,426-row battery, with the sum read in `f64`:
- Ellipses pass the admission floor of 16 u·1000 m: 33–180 on R 300 / r 299.99, 250–500 on R 495 / r 494.99, up to 31.6 on R 10 / r 9.9999.
- Circles reach 13.9 on the largest ring the box holds.
- Read in double-double, the sum's error is the final rounding only, on every row. No verdict changes, all 2,201 answers are within ε, and the cost is unchanged (46–50 µs against 44–51 µs).
- Twice the starting pieces does not fix it: R 495 / r 494.99 still reads 15.6–31.3.

**What newly refuses against main.** With the pose as built, 127 rows, every one refused as a tangency and none answered wrongly.
- All are circles 0.1 µm to 10 µm in or out of tangency, 19–24 rows at each stand-off.
- By family: along the tube 76, Villarceau-like 42, winding 9.
- By tolerance: ε 1e-9 55, ε 1e-8 49, ε 1e-12 23.
- By placement: near the origin 69, far from it 58.
- By shape: thin-tube tori 60, the nearly closed R 100 / r 99.9 ring 30, the rest 37.
- Main's answer on them: two crossings 84, none 30, four 7, one 6. The run reports 116 as rows main places correctly.
- The rule in numbers: a crossing is placed where its sine exceeds `L / reach`.
- At ε 1e-8, K 10, `reach` is about 5e7 m, so a 200 m read needs a sine above 4e-6.
- At ε 1e-12, `reach` is about 5 km, so a 600 m read needs a sine above 0.12 (about 7°).
- It refuses more than main for two reasons:
- It reads the admission rule's rounding (16 u per metre of `L`), where main's charge bounded the actual chain (a few u per metre). No site may hold its own constant, so this stays.
- `L` is `|C| + |centre| + R` in world coordinates, because the point is read there.
- Nothing newly refuses for the nearly closed rings: the double-double read changes no row.

**The choices that are yours.**

1. *The root step.*
 - **(a) Recommended: the pose, with the two less-refusing forms measured before it lands.** Land the least-refusing sound one and state the class that is left.
   - *`L` from the surface's centre, with the point read about that centre.* Unbuilt in its sound form.
     - The probe with only `L` changed answers 30 more of the 127 (all far from the origin, leaving 97) and 39 more rows main refuses.
     - It also puts 5 roots between ε and Kε off, because the point is still read in world coordinates.
     - The sound form reads the point as `(c − o) + a·û cos θ + b·v̂ sin θ`, with `L` the sum of `|c − o|`, the conic's radii and `R`.
     - To show: the same battery with no root beyond ε.
   - *The undecided arm passes to the `Interval` lane instead of ending as a tangency.* Unbuilt; this walk has never been run at `Interval`.
     - There the distance's enclosure at the root, over the least slope, is the slack.
     - This is what "What must account for rounding is evaluated at `Interval`" prescribes.
     - It refuses only what the actual chain cannot place.
     - To show: how many of the 127 come back placed, none wrong, and the cost per escalated row.
 - **(b) Land the pose as built now.** Sound and conforming. It refuses the 127 and answers 92 rows main refuses.
 - **(c) Keep the charge at the root.** 6 refused, 69 gained, none wrong. But an `f64` site then holds a rounding bound, which the README text in force forbids. Only you can grant that exception. Not recommended.
 - Yours alone: (c) at all, and under (a) or (b) accepting the class that is left. Some class stays at `f64` whatever `L` is, because the constant is the admission rule's.

2. *The cone.*
 - **Recommended: it follows the torus and lands later with its own run.** A model of the form answers 32 of 36 shifted-section rows against 15 for the distance stepped as built. It is not in the crate.
 - Alternative: hold this PR until the cone is built. That delays the torus gain and changes no figure above.

The ellipses on a nearly closed ring are no longer a choice: the measurement decides for the double-double read.

**Decisions 1 to 4.**
1. Stands, widened: readers read the distance at the point, and on a torus the walk steps the polynomial formed from it at the point. It still replaces PR 7523's third decision.
2. The cone follows the torus and lands separately with its own figures.
3. Replaced by the class above: 127 rows as built, or what choice 1 leaves. The six-row class of the charged state is gone.
4. The README sentence becomes: "What a reader reads at a point is the distance to the surface. On a torus the walk steps the surface's polynomial, formed at the point from that distance; its amplitudes come from values at points round the turn, read in double-double. A root is placed on the definite arm of its crossing's pose at the run's rounding reach; the other arm is a near-tangent pose." The last clause is an instance of "Re-posing, never charging" and adds only this site.

## For the orchestrator

**Recommendation.** Choice 1(a): the uncharged pose, with the local-lever form and the `Interval` arm measured before landing. The reports no longer split on the root step; what is left is Ev's acceptance of the remaining class, or the exception in 1(c).

**Is the built pose the right reading?** Yes in kind, and it refuses more than the geometry requires in two ways.
- It is the README's rule on main: a pose decided first, its band reaching as far as the lever passes the rounding reach, read through the one `Tolerance` door.
- The constant (16 u per metre against a chain of a few u) is not the site's to change; only `Interval` recovers it.
- The lever is the site's, and it is world-sized only because `value` and `jet` form `conic.point_at(θ) − anchor`. Reordering that read makes a local lever sound.
- With the reorder the lever must include the conic's radii, or a large conic passing close to the torus rounds at `u·a`, not `u·|q|`.

**What moves me in the other report.**
- Root step: it was right in round 8 that the uncharged root step is a condition of landing, not a debt to land around. My "land now with the charged meter" is withdrawn.
- Ellipses: it was right, and my finer cut is withdrawn. The measurement shows 32 pieces leave R 495 / r 494.99 past the floor, and that size × ratio, not the ratio, orders the rounding, so no gate in the stored radii I proposed would have been right.
- Its "leaving it as built is not on offer" also holds for the circle door, which is within 15% of the floor on the largest ring. Read both doors in double-double.

**What it leaves unanswered.**
- Its three landing conditions cannot all hold with the pose as built: no misplaced root and the six rows answered are met, but "no carrier main answers newly refused beyond the six" fails by 127.
- It names neither the lever nor what the undecided arm does.
- It does not say whether the charged state may land as an interim.

**Questions for the lane before the PR states the class.**
- 30 of the 127 are rows main answers "no crossing". The pose is a statement about a crossing. If it is read at an extremum of the distance (the sub-root slack), `|δ′|` is the wrong quantity there and those 30 are refused by the form, not the geometry. A clear miss should be decided by the clear margin alone.
- The 11 of the 127 that are not among the 116: what does main do on them? If main misplaces a root, main's column in the table needs the figure.

**Checks I ran.** No cargo and no build slot. I tallied the lane's rows at probe `2ea0de4dc`, under `analysis/oneround/conic-distance-walk/round6/`.
- Reproduced: pose 1,821 answered, 127 lost, 92 gained, 0 decided differently; charged 1,919 / 6 / 69; charge zeroed 2,381 / 0 / 525.
- Local lever: 1,890 answered, 97 lost, 131 gained; it recovers 30 of the 127 and adds 39 gains, all far placement; no row the world lever answers is refused.
- The breakdowns of the 127 by family, tolerance, placement, shape and main's answer are my counts.
- I read the pose in `crates/geom-brep/src/conic_distance.rs` (about lines 640–700), `rounding_reach` in `crates/geom-core/src/tolerance.rs`, and "Float rounding" in `crates/geom-core/README.md` on main.

**Not checked.**
- Root positions against the oracle: the 180 misplaced, "every root within ε", the 5 roots past ε and the 116 are the lane's figures.
- The round-7 ellipse rows: I read only `lane-ellipse.md`.
- Whether the walk runs at `Interval` at all. The door is generic over the lane, but an interval run may widen through the trig and `hypot` and place fewer than hoped. That is why 1(a) is a measurement, not a promise.
- The thresholds `L / reach` are my arithmetic from `rounding_reach`, not a run.
- The cone figure is still a model.

**Caveats.**
- The battery is built from near-tangent stand-offs, so 127 of 1,856 overstates the share of ordinary carriers affected. But at ε 1e-12 the pose reaches ordinary crossings (7° on a 600 m read), and Ev should see that number.
- The shape names in the rows (thin, thin300, t1, t4, fat) I grouped as "thin-tube" and "the rest" without their radii; the PR should give them.

**Housekeeping.** My scratch directory is removed and `git status` in `/home/user/cad` is clean. I changed nothing I did not create; my fetches wrote only `FETCH_HEAD`.
