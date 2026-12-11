## For Ev

**Recommendation (likely; the measured parts are sure on their fixtures).**
- **The march:** keeps a state whose residual is within ε. No share of ε, no `Interval` reading and no settling refusal stay in the march.
- **Limb 2:** stops on the loop's existing stall and work stops, with no new per-span floor. Its kernel-limit story names the stop that fired and claims no cause.
- **"Float rounding":** two sentences, without "reads its cause from an enclosure".

Two of the three reports now hold this. The remaining split, stated as a ruling, is at the end.

**Terms.**
- *March*: the untrusted `f64` tracer whose Newton *settles* each state onto both surfaces.
- *Certificate*: the `Interval` check that decides.
- *Limb 2*: the certificate's bound on an edge's distance from its surface, refined in rounds of halving spans.
- *Box*: the session box, 1e3 m.
- *ε_min*: the least admitted ε, about 2e-13 m at K = 10.
- *Observed stop*: Newton keeps the best state it saw, and stops at 1%·ε, after two corrections in a row that do not improve it, or at its fixed cap.

### 1. The march's accept test

**Final state.**
- A state is kept when its residual is within ε.
- Deleted: `SSI_SETTLE_MAX`, `Readout`, both `*_NOISE_ULPS` counts, the refusal at mint and `SettlingUnresolvable`, which has no producer left.
- The step test reads ε plus the start state's own residual.
- "No locus" stays what Newton failing means. The slab bisection and the step logic read it that way, and missing the 1% target is no longer a failure, so the two meanings no longer collide.

**Why I moved off keeping the share and reading the cell.** The cell reading's refusal arm cannot be reached in an admitted run. That holds by construction as well as by measurement:
- *World coordinates:* the admission rule makes floats at the box edge at most about 0.58·ε_min apart. So a point on the locus has a float neighbour within about 0.3·ε. The other measurement found the worst kept state in the box at 0.28·ε, and 0 of about 170 000 states refused.
- *Chart lane:* the same holds through the exact check that already exists. `SweepFloor::chart` refuses, exactly and with `CHART_SCALE`, any chart whose parameter spacing times its speed passes `SSI_FLOOR`·ε, and `SSI_FLOOR` = 1. Wherever a chart is admitted, a parameter neighbour lies within ε. (likely: I read that the floor is minted on the chart doors, I did not trace every one)
- So "the floats cannot name a state within ε" is never true where the run is admitted. The one scale refusal that is right by construction is the exact spacing door, which already exists.
- The share measured inert: accept shares of 0.5 and of 1.0 gave the same rows.
- A mechanism that never acts is a flaw ([simple]).

**My round-2 objection is answered.** I said deleting the share trades a precise settling story for a vaguer limb-2 escalation. But the precise story is never reached inside the box, and outside it the true story is "past the box", not the march's.

**What refuses inside the box at an admitted ε:**
- **The march:** nothing.
- **The certificate, by placement, near ε_min:** a plane against a spline wall refuses at 600–1000 m at 2e-13 and at 800–1000 m at 4e-13.
- It takes 64–122 s in a debug build. One row runs its whole 20 000-step budget while its own trend reads "Stalled".
- The user reads the certificate's limb: `TubeNotOneArc`, `FootPointInconclusive`, or an escalation on `HullValueChart`. No placement lever is named.
- Today the march refuses these in about 1 ms with "move the geometry nearer the origin", which is true there. That is the real cost.
- No option at the march recovers it, a cell reading included: Newton settles fine there and it is the certificate that fails.
- The only state that refuses early is today's fitted prediction, which is also what refuses wrongly from 520 m at 1e-12, where the observed stop certifies out to 1000 m.
- The cure is the re-posing of the certificate's readings, which is its own row, plus a stall stop in the SSI refinement loop that ran its budget while "Stalled".

### 2. Limb 2's stop and story

**Final state.**
- `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding`, `NetSize.rounding` and both `KERNEL_LIMIT_*` factors go.
- Rounds end on `subdivide_until`'s existing stall (two rounds that do not lower the lowest bound) and its work stops. Which stop fired travels on the result.
- **The story:** a stall says the bound stopped falling. It is the kernel's approximation limit, told as the last resort with the kernel bug it may be. A work wall says the budget ran out.
- The bound, the extent and the uncleared spans stay in the payload.
- "Split the edge into shorter edges" goes.

**Why I dropped the per-span floor (moved).** I proposed it for cost, not outcome.
- My own run, on `origin/main` at ε = 1e-12, ran the whole 1284-test suite of `geom-brep` in release with `round_floored` disabled. The pass, fail and ignore sets were identical. Wall time went from 886 s to 1118 s, but another lane was building at the same time, so that is loose.
- The other targeted measurement found the floor firing on 5 of 64 rows, all at least 6 km out, saving one round each. 141 limb-2 tests passed both ways, and the family-scalar test took 1.9–2.0 s with the floor against 2.1–2.3 s without.
- No measured need, so it is not built. Adding it later is a local, reversible change if a refusing row's wait proves costly.

**Why no point reading for a cause.**
- On the in-box rims, the coarse coordinate it would name is the surface's radius or stored origin, which is not a user's lever.
- A point definitely past ε is already the loop's "break's value past the band" stop.
- So it adds a reading and no outcome.

**What refuses inside the box at an admitted ε:**
- In-box rims refuse at limb 2's kernel limit: radius 335 m and 500 m at 4e-13, radius 900 m at 1e-12, as the other measurement found.
- They refuse after today's rounds plus at most about one more.
- The user reads the last-resort ending instead of today's false "split the edge".
- Measured on the 12 km fixture, on `origin/main` at 1e-12:
- the far half [6000, 12000] keeps the whole's bound, 9.09e-12;
- [0, 3000] still refuses, at 2.50e-12;
- only [0, 1000], near the frame's origin, certifies.
- The bound follows distance from the surface's stored origin (`Limb2Net::of`'s `chart_frame(&twin)`), which is the open row on the closed-form net builder.

### 3. The sentences ("Float rounding", `crates/geom-core/README.md`; your call)

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates, and its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings is an estimate of rounding, which no site holds."

- I would drop "reads its cause from an enclosure". Under this final state neither loop reads an enclosure for its story. The only enclosure that speaks is the certificate's own, which the principle already covers.
- The second sentence matters. It is what makes `SweepFloor`'s exact refusal, the one scale story that is right by construction, read as allowed.
- The `crates/geom-brep/README.md` limb-2 paragraph is reworded with the code. Its kernel-limit shape came from the PR 5728 fork you approved, and dropping the "shorter edges" arm is the design change to confirm.

### The split, as a ruling

- **State P (two reports).** Delete the share, the march's `Interval` readings and the per-span floor, as above.
- *Makes true:* the least mechanism. Nothing in the march speaks about rounding. The exact spacing door is the only scale refusal.
- *Costs:* none measured inside the box beyond what Q also pays. If an unadmitted or untested body ever has Newton stuck by floats, it reads as "no locus" or reaches the certificate, never as a named scale refusal.
- **State Q (one report).** Keep `SSI_SETTLE_MAX`. Read a short-stopped state at `Interval` over its float cell (kept, `SettlingUnresolvable`, or no locus). Add the per-span floor and a point reading at the worst span to name a cause.
- *Makes true:* a typed, enclosure-backed scale story if a float-bound Newton ever occurs. Possibly fewer limb-2 rounds.
- *Costs:* an `Interval` twin of every march residual, per-span tracking in `subdivide_until`, and a mechanism whose refusal arm is unreachable in an admitted run, by the admission rule and `SweepFloor`. Inside the box it refuses the same bodies as P, with the same stories.
- **Both:** reversible and local, and both leave the in-box certificate refusals near ε_min to the re-posing row.
- **I lean P (likely).**

## For the orchestrator

- **What moved me:**
- The other measurement: 0 of about 170 000 states refused, the share inert, the floor firing on 5 of 64 rows.
- The admission argument. I extended it to the chart lane through `SweepFloor::chart` with `SSI_FLOOR` = 1, read at `ssi/exhaust.rs`. I did not trace that every chart door mints its accounting floor before it marches; worth one check.
- **Not moved:**
- The other report's case of a state stuck one float off the curve. Under the observed stop and accept-within-ε, that state's residual is at most a spacing times the rate, about 0.3·ε or less, so it is kept.
- **What I ran, in round 2, on `origin/main` (the fetch of 2026-12-11):**
- A release build of `geom-brep`'s `all` test binary, two changes in the scratch copy only: an env switch that disabled `round_floored`, and a 12 km split probe.
- The whole suite at ε = 1e-12, both ways.
- Worktree and target removed and the registration pruned. No new runs this round.
- Another lane's build ran alongside, so my timings are noisy.
- **Pre-existing failures at 1e-12, the same both ways:**
- `recourse_roster::every_decided_name_is_read` (`WALL_FRAME` in `curve_face/carrier_distance.rs`);
- `review_r1_rational_probes::probe_scale_extremes`;
- `review_r1_rational_probes::probe_sphere_octant`.

Check whether they are filed.
- **Rows to file or attach:**
- (a) `kernel_limit_end`'s false "shorter edges" arm, with both reports' numbers. Its fixture, `a_twelve_kilometre_edge_refuses_as_the_kernel_limit_at_its_extent`, is outside admission.
- (b) The SSI refinement loop spends its whole step budget while its trend reads "Stalled". That is a third loop of this kind and likely the cheapest relief for the in-box certificate waits.
- (c) The certificate's placement dependence inside the box near ε_min, which belongs on the re-posing row.
- (d) No session-box predicate at the raw `ssi::*_ssi` doors (the other report searched; I did not confirm).
- (e) The four `m5_pr7_ssi.rs` pins of today's settling refusal change under point 1.
