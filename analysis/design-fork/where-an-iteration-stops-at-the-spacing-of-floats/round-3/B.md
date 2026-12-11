## For Ev

**Recommendation (likely; it rests on measurements the other reports made on `origin/main`).**
- Both loops stop on what they observe of themselves.
- The march holds no reading of rounding at all.
- Limb 2 gains no new stop.
- Every refusal names the stop that ended it.

I have moved to the measured position on points 1 and 2, and I drop my wording on point 3. I add one item the measurements expose: a third loop that already reports a stall and runs on regardless.

**Terms.**
- *March*: the untrusted `f64` tracer of an intersection curve. Newton settles each of its states onto both surfaces.
- *Certificate*: the `Interval` check that decides whether the traced curve can be accepted.
- *Limb 2*: the part of the edge certificate that bounds how far the curve stands from its surface. It halves spans in rounds.
- *ε_min*: the least ε a run is admitted at, about 2e-13 m at K = 10.
- *Observed stop*: Newton keeps the best state it saw. It stops at 1% of ε, after two corrections in a row that do not improve that state, or at its fixed cap of 8.
- *The session box*: every coordinate within 1e3 m.

**1. What the march accepts: a state within ε; no share, no `Interval` reading in the march.**
- *Final state:* a state is kept when its residual is within ε. The step test reads ε plus the start state's own residual.
- *Removed:* `SSI_SETTLE_MAX`, `Readout`, both `*_NOISE_ULPS` counts, the refusal at mint, and `SettlingUnresolvable`, which loses its last producer.
- *Why (sure on the arithmetic, measured on the fixtures):*
- In an admitted run, adjacent floats at the box edge are at most about 0.58·ε_min apart. So a point on the curve always has a float neighbour within about 0.3ε. The other report measured 0.28ε at worst, for a cylinder against a sphere at 1000 m and ε_min.
- Under the observed stop, Newton refused none of about 170 000 states.
- A share of 0.5 and a share of 1.0 gave the same certifying and refusing rows.
- The cell reading I argued for is the right construct for "the floats cannot name a better state". But in an admitted run its refusal arm is never reached, and on the pass path it could only lose a branch. A mechanism nothing needs is a flaw, so I withdraw it.
- Newton failure then means one thing, "no point of the curve within ε here". That is what the slab bisection and the step test already assume, so the double meaning is removed at its root.
- *Cost: what refuses inside the box at an admitted ε, where, after how much work, and what it says (measured by the other report, debug build):*
- Plane against a spline wall, at ε = 1e-12: certifies at every placement from 0 to 1000 m. Today it refuses from 520 m.
- Plane against a spline wall, at 4e-13: refuses at 800–1000 m.
- Plane against a spline wall, at 2e-13: refuses at 600–1000 m.
- Those refusals come from the certificate (`TubeNotOneArc`, `FootPointInconclusive`, `RefinementExhausted`) after 64–122 s. One ran its whole 20 000-step budget. They do not name where the wall sits. Today the march refuses these in about 1 ms, with "move nearer the origin", which is true there.
- Cylinder against sphere: certifies at every placement in the box at 1e-12 and at 2e-13.
- *Added to cut that cost:*
- The certificate's refinement loop (`ssi::refine::refine_by_certificate`) stops on the same rule as the others: two rounds in a row that do not improve, as the crate's `descent` module defines it. It already reports "Stalled" and runs on to its budget.
- That turns the wait into a few rounds. It is this same question's rule, applied to a third loop that the brief did not list.
- The cure for those refusals is the certificate's readings re-posed so that placement stops mattering. That is a row of its own (point 5).

**2. Limb 2: stop on the existing stall and work bounds; no per-span floor and no point reading.**
- *Final state:*
- `CarrierNet::rounding` and `NetSize.rounding` are deleted, along with `round_floored`, `ROUND_FLOOR_FACTOR` and both `KERNEL_LIMIT_*` factors.
- The arm "split the edge into shorter edges" is deleted.
- `subdivide_until` returns which stop ended the rounds (stall or work wall), and the kernel-limit story says that and claims no cause. The bound, the extent and the uncleared spans stay in its payload.
- *Why:* both other reports removed `round_floored` and saw identical outcomes:
- all 1284 tests in one report (wall time up 26%, but another build ran alongside);
- 141 limb-2 tests and 64 probe rows in the other, where the stop fired on 5 rows, all at least 6 km out, saving one round each.

A new per-span floor would be machinery bought for a time saving nobody measured cleanly. It can be added later, against a measured row; the change is reversible.
- *The point reading for a cause is dropped.*
- Within the band, it ends at the same last resort as the stop.
- Past ε, it is the existing "a break's value past the band" stop.
- Reaching zero, the only lever it could name is the surface's stored frame, which the user does not hold.
- *Cost:*
- In-box rims (radius 335 m and 500 m at 4e-13, 900 m at 1e-12) refuse at limb 2's kernel limit after a stall or the work wall: one round more than today on the rows measured.
- They are told the last-resort ending instead of "split the edge". Both other reports measured that splitting does not help: a 9 m arc keeps the bound to within about a fifth, and a 10 m end piece of the 12 km fixture keeps the whole edge's bound.

**3. The sentences for "Float rounding" (`crates/geom-core/README.md`). Binding text, so your call.**

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates, and its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings is an estimate of rounding, which no site holds."

- I drop "reads its cause from an enclosure". Under this final state no iteration reads one. Only the certificate's own verdicts carry enclosures, and PR 8299's sentence already says so.
- The second sentence should be said. The one refusal that is right by construction, `exhaust`'s `SweepFloor` (a cell finer than the floats can cut), would otherwise read as a violation.
- The paragraph in `crates/geom-brep/README.md` that names the factors changes with the code. Its kernel-limit story shape came from the PR 5728 fork you approved. Removing "shorter edges" is the design change to confirm.

**4. Re-posing: a row of its own, aimed at the certificate and at limb 2's net, not at the march.**
- The march already settles everywhere in the box, so re-posing its residual buys nothing measurable.
- What fails by placement is a reading taken far from its frame's origin: the certificate's readings, and limb 2's net, which is written in the surface's stored chart frame (`chart_frame`). The open row `work/shell/the-closed-form-net-builder-rounds-at-a-km-radius-not-at-the-span.md` is its home.

**The one split left, as a ruling.** On every structural point the reports now agree. What is left is a trade-off at the edge of the admitted range.
- **State X (recommended):** no prediction anywhere.
- Makes true: no site holds a rounding estimate, kept states settle to 0.01ε instead of up to 0.45ε, and the wall certifies to 1000 m at 1e-12.
- Costs: near ε_min, for geometry 600–1000 m from the origin, a refusal arrives late (seconds once refinement stops on its stall; minutes today) and says nothing about placement, until the re-posing row lands.
- **State Y:** keep a fast placement refusal before the march.
- Makes true: an instant refusal with a true lever, "move nearer the origin".
- Costs: it must predict rounding from a count, which is what you reaffirmed against on PR 8299. It also refused 520–1000 m at 1e-12, which state X certifies.
- I lean X: Y's prediction was wrong in both directions on the measured ladders.

**Confidence:**
- Point 1: likely.
- The admission argument on its own: sure.
- Point 2: likely.
- "Shorter edges" being false: sure, measured twice.
- The refinement loop's stall stop as the cure for the wait: likely, not measured.
- Point 4 as a separate row: likely.

## For the orchestrator

**What moved me:**
- **Point 1.** The other report's measurements: no Newton refusal in about 170 000 states, the share inert, and the admission rule's spacing argument. That answers my round-2 argument. The cell reading is right in form but has no reachable refusal in an admitted run, so it is a mechanism nothing needs. I had already conceded `SSI_SETTLE_MAX` to the share argument in round 2. The inert measurement now answers that the other way: the share does no work.
- **Point 2.** The two `round_floored`-off runs with identical outcomes. My round-2 claim that the per-span floor answers a wall-time cost rested on a doc comment (0.3–1.2 s), not a measurement. The first report's +26% for the whole suite was taken with another build running alongside, and the second report's limb-2 timing barely moved.
- **Point 3.** Nothing in this final state reads an enclosure inside an iteration, so the clause would bind work that does not exist.

**What did not move me:** nothing on the structure.

**Added beyond the brief, from the second report's finding 3:** `refine_by_certificate` runs its step budget while reporting "Stalled". Folding it under the `descent` stall is part of this question's answer. It is also what makes state X's cost tolerable, so it should be sequenced with the march change, not after it.

**Measurement:** I ran nothing in any round. Every number above is from the other two reports: `origin/main` at `79d8fdee8b` (debug) and a release run of the whole suite. No worktree of mine exists.

**Not established:**
- whether any body outside the measured ladders has a Newton refusal caused by the floats in an admitted run;
- the cost of rounds without `round_floored` on the sweep's `review_4781` rows;
- whether a refinement stop on its stall preserves every certifying row (it should: it reads the same certificate).

**Suggested order:**
1. The limb-2 deletions, with `subdivide_until` returning which stop fired.
2. The march change, together with the refinement loop's stall stop. Re-baseline the 4 tests in `m5_pr7_ssi.rs` that pin `SettlingUnresolvable`.
3. The re-posing rows (certificate readings; the net built at the span).

**To file** (`geom-brep` program; most already in the other reports):
- the "shorter edges" arm, with the in-box rim numbers;
- the refinement loop running on through "Stalled";
- placement-dependent certificate refusals in the box;
- no session-box check at the raw `ssi::*_ssi` doors;
- `PARTNER_SCALE` offering a coarser tolerance beside other levers;
- the three pre-existing failures the first report saw at 1e-12, which should be checked against the tracker.
