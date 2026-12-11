## For Ev

**Recommendation (likely; the measured parts are sure).** On the march I have moved to the other reports: the share stays, and a refused state is read at `Interval`. I still differ on two narrower points, both now measured.

- **March.** Newton stops on what it observes. A state is kept when its `f64` residual is within `SSI_SETTLE_MAX`·ε (half of ε). A state that is not kept is read once at `Interval` over its float cell:
- zero outside the enclosure: the state is off the curve, Newton's failure as today;
- zero inside: the floats cannot read a better state here, `SettlingUnresolvable`, carrying the enclosure and the coarse coordinate.

One settle rule serves Newton, the boundary roots and the crossings.
I withdraw my round-2 state (accept within ε, no share, no reading in the march).
- **Limb 2.** The rounds stop on the loop's existing stall and work stops. The story is the stop that fired and claims no cause. No new per-span floor, and no point reading.
- **Sentences.** Two. The refusal "names the stop that ended it, and claims a cause only where an enclosure shows one".

Terms:
- *March*: the `f64` tracer that proposes points of an intersection curve. *Certificate*: the `Interval` check that decides.
- *Limb 2*: the check that an edge's curve lies on its surface within ε, by halving spans in rounds.
- *The box*: the session box, 1e3 m. *ε_min*: the least admitted ε, about 2e-13 m.
- *Cell* of a state: the box between the floats adjacent to each of its coordinates.
- *Observed stop*: Newton keeps the best state it saw, and stops at 1%·ε, after two corrections that do not improve it, or at its fixed cap.

**What I ran.** `origin/main` at `2c357c9f08`, release build of `geom-brep`'s integration suite (1273 tests), with probe code that is never to be merged. The probe has no noise prediction anywhere: Newton, the boundary roots and the crossings all aim at 1%·ε, keep their best state, and accept at a share of ε.

### 1. The march's accept test

**What moved me.**
- **My round-2 evidence was wrong, twice.**
- The wall I moved "far" was moved along x, and its cutting plane's normal has no x part. Its residual never read the far coordinate.
- That probe still used the predicted noise in the boundary settles and the step test.
- **With both fixed, states do stop above ε inside the box at an admitted ε** (the wall moved along y and z, at ε_min). My round-2 state would have told them as `StepRefinementFailed`. Its ending is sign-certain: "the march's own limit". That is the other reports' argument that a Newton failure means two things, and it is right.
- **The share is not inert.** The wall at 300 m at ε_min has 3 states between 0.5 ε and ε.
- Accepted at ε, the body goes on and the certificate refuses after 9.6 s.
- Accepted at 0.5 ε, the march refuses in 12 ms.
- Nothing I ran certified with a state above 0.5 ε.

**Measured, by placement** (observed stop, accept at 0.5 ε; all inside the box except the last row):

| Body | ε | Today | Observed stop |
|---|---|---|---|
| cylinder × sphere at 500 m, 1000 m | 2e-13 | refuses at mint | certifies; worst state within 0.25 ε, within 0.5 ε |
| plane × wall moved 520 m, 1000 m along y, z | 1e-12 | refuses at mint | certifies |
| same wall at 300 m, 1000 m | 2e-13 | refuses at mint | march refuses in about 12 ms |
| wall with knot domain [1000, 1001] | 1e-12 | refuses at mint, names the parameter domain | every state within 0.1 ε; certificate refuses after 4.3 s |
| wall with knot domain [3000, 3001] | 1e-12 | same | every state within 0.25 ε; certificate refuses after 23.5 s |
| wall with knot domain [5000, 5001] and beyond | 1e-12 | exact spacing door | exact spacing door |
| sphere of radius 1e4 m × strip (past the box) | 1e-12 | refuses at mint, names the sphere's reach | a boundary state at 0.5–1 ε is refused in 0.1 s |

**The whole suite under the observed stop:**
- Default ε: 4 tests change. All four pin today's settling refusal.
- ε = 1e-12: 6 tests change. Five pin the settling refusal. The sixth is the 1e4 m sphere, which accepts either a certificate or the settling refusal; the probe has no reading, so it ended as `EndNotOnLocus`.
- No test that passes on a certified result changed.
- States not kept, each owed one reading: 14,624 of 1.2 million at default ε, 10,916 of 4.1 million at 1e-12.

**What did not move me: reading every state that stops short of 1%, and keeping it only when the enclosure lies within half of ε.**
- The cylinder × sphere at 1000 m at ε_min certifies. Every one of its 12,068 states has an `f64` residual within 0.5 ε.
- For 3,674 of them the residual passes 0.5 ε at some float adjacent to the state. The cell's enclosure contains those values, so it reaches past 0.5 ε too.
- That rule therefore refuses a body that certifies, inside the box, at an admitted ε.
- So the `f64` residual has to decide keeping, and the reading only types a refusal. One of the other reports already says this; the other does not.

**What my final state costs inside the box at an admitted ε:**
- **A patch whose residual reads a far coordinate, ε near ε_min** (the wall from about 300 m at 2e-13).
- Refuses at the march in about 12 ms.
- Tells: the enclosure, and the coarse coordinate (world, 1.1e-13 m spacing at 1000 m against ε = 2e-13). Lever: nearer the origin, or a coarser ε. That lever is true: the wall certifies at the origin.
- Likely, not run: that the enclosure contains zero there. The probe took no `Interval` reading.
- **A spline whose parameter domain sits far from zero** (parameter step 0.1 to 0.5 ε).
- Its `f64` states settle, so it goes on. The certificate refuses after 4 to 24 s, having run its whole 20 000-step budget while reporting its trend as "Stalled".
- Tells: refinement was exhausted. It does not name the parameter domain. Today's refusal is instant and does name it.
- This is the main loss, and all three reports' states share it at [1000, 1001]. The cure is the re-posing row: the kernel can move a knot domain to zero itself, exactly.
- **A wall far along a direction its residual does not read: beyond 600 m at 2e-13, beyond 800 m at 4e-13** (round-2 run, debug build, earlier probe).
- Refuses at the certificate after 64 to 122 s, without naming placement. Same cure.
- Everything else I placed in the box certifies, including bodies today refuses.

### 2. Limb 2's stop and story

**Final state.** `round_floored`, its factor and both `KERNEL_LIMIT_*` factors go. The loop's stall and work stops end the rounds. The stop travels with the result, and the story says which stop fired, with the bound and the uncleared spans. No cause is claimed.

**Measured:**
- **Today's floor stop is nearly dead.** In the whole suite it fires on 2 of the edge certificate's 172 limb-2 runs at default ε, and on 2 of 191 at 1e-12. Without it at default ε, results are identical and hull work is 264,788 against 264,780. A stop that fires twice cannot be the other report's +26% wall time; a build was running beside that run.
- **A per-span floor of two failed halvings, put in the shared loop, refuses carriers that certify today.**
- Default ε: 5 runs that clear today stop uncleared, and one test goes red.
- ε = 1e-12: 4 runs.
- The loop has three callers; the lost clears are in the two that are not the edge certificate.
- **Confined to the edge certificate's limb 2, it loses nothing in the suite** (0 of 91 clears at default ε, 0 of 94 at 1e-12). It saves about 2% and 0.3% of that limb's hull work, counted from where its rounds would end.
- **On an in-box rim that refuses** (radius 335 to 900 m about the surface's own origin, ε = 4e-13 or 1e-12):
- today: 5 or 6 rounds, 16 to 64 ms;
- with the per-span floor: 4 rounds, 8 to 22 ms;
- same bound and same refusal both ways.

**So I still would not add the per-span floor.** The gain is a few tens of milliseconds on an edge that refuses either way. The hazard is real one caller away. If it is added, it must stay out of the shared loop. One other report's run supports removing today's stop; neither ran the per-span floor.

**I still would not add the point reading** (my own round-1 idea; one other report's case against it stands). Where it reaches zero, the coarse coordinate it names is the surface's own radius or stored origin. The user holds no lever on that, so the story ends at the last resort either way.

**What this costs inside the box:** a rim or ruling far from its surface's stored origin refuses after 5 or 6 rounds, tens of milliseconds, as `KernelLimit`. It is told that the rounds stalled, the bound they reached, and the last resort.

### 3. The sentences

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, and claims a cause only where an enclosure shows one. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

- "Reads its cause from an enclosure", unqualified, obliges every refusal to have a cause. Limb 2's has none.
- Naming "the cell its state can name" in this text would ratify one mechanism. I would leave it out.
- No clause on enclosure builders. The gate's existing reason covers `ssi/compensated.rs`.

### If the reports still differ: three rulings

1. **What decides that a state is kept.**
 - *The `f64` residual within half of ε; a reading only for a state not kept* (mine, and one other report's).
   - Makes true: no reading refuses a state that settled.
   - Costs: a kept state carries an `f64` number, not an enclosure.
 - *A reading at every short stop, kept only if the enclosure is within half of ε.*
   - Makes true: every kept short state carries an enclosure, and the [3000, 3001] wall refuses early.
   - Costs: it refuses the cylinder × sphere at 1000 m at ε_min, which certifies.
2. **A per-span floor on the edge certificate's limb 2.**
 - *Without:* nothing new to hold. Costs 8 to 48 ms more on a refusing rim.
 - *With:* that time back. Costs a second stop rule, and it must never reach the shared loop.
3. **A point reading to name limb 2's cause.**
 - *Without:* the story never names a lever that is not the user's.
 - *With:* an enclosure behind "the point cannot be read here". Costs a reading whose lever the user cannot pull.

**Confidence.** Point 1: likely, and sure that the every-short-stop rule refuses that body. Point 2: sure of the counts, likely on the choice. Point 3: likely.

## For the orchestrator

- **Clean-up is done.** The worktree, four target directories, logs and scripts are removed, nothing is running, the build slots are free, and `/home/user/cad` is untouched.
- **Runs** (release, `origin/main` at `2c357c9f08`, through `with-build-slot.sh`):
- Whole suite at default ε, six runs: baseline; floor stop off; observed stop at 0.5 ε; per-span floor in the shared loop; baseline with a shadow count (twice).
- Whole suite at 1e-12, three runs: baseline with the shadow count (twice); observed stop at 0.5 ε.
- Three ladders at baseline and at accept shares 0.5 and 1.0: the cylinder × sphere on the R3 lane; the plane × wall moved along y and z; the same wall with its knot domain moved.
- A rim and ruling probe in three limb-2 modes.
- **How the shadow count works.** In an unchanged run it marks each span whose bound failed to halve twice in a row, and counts the runs that later clear with such a span still uncleared. Run for real at default ε, the per-span floor lost the same 5 clears.
- **Limits:**
- No `Interval` reading was implemented. "The enclosure contains zero" for the refused in-box states is reasoned. For the every-short-stop rule I sampled the residual at the floats adjacent to the state, which bounds the enclosure's reach from below.
- The per-span floor was not run for real at 1e-12; the lost clears there are the shadow count.
- Wall times are loose: my own builds ran beside some suite runs.
- The far-along-x wall rows are from round 2 (debug, earlier probe). I did not rerun them.
- **Tests that change under the observed stop:**
- `m5_pr7_ssi`: `a_domain_no_operand_bounds_refuses_naming_the_domain`, `a_far_plane_wall_pair_certifies_or_refuses_by_scale`, `a_far_quadric_pair_past_what_its_coordinates_resolve_refuses_by_scale`, `a_wall_too_large_for_its_coordinates_refuses_by_its_scale`.
- At 1e-12 also `plane_nurbs_readings::the_plane_reads_the_section_its_lane_read` (pins the refusal at 520 m) and `implicit_chart_section::a_very_large_sphere_cuts_the_strip_in_two_arcs`.
- **The test the per-span floor turns red in the shared loop:** `ssi_limb3_one_arc::a_side_whose_hull_is_loose_reads_clear_over_the_grid`.
- **Findings to file** (I am read-only; `geom-brep` program):
1. Red on main at baseline: `recourse_roster::every_decided_name_is_read` at both ε; `review_r1_rational_probes::probe_scale_extremes` and `probe_sphere_octant` at 1e-12. The other report saw the same three.
2. `patch_distance_sup_fuzz::near_locus_patches_of_every_kind_are_bounded` went red once in six default-ε runs, on a fixture torus whose ring is "not decided positive" (`crates/geom/src/surfaces/ring.rs:292`). It looks seed-dependent.
3. The SSI refinement runs its whole 20 000-step budget while its own trend reads "Stalled" (the two knot-domain rows above).
4. A spline with a knot domain far from zero is an input the kernel could re-pose exactly. Today it refuses it (`CHART_SCALE`).
5. `SSI_SETTLE_MAX`'s doc ("0.47 ε certifies, 0.93 ε escalates") describes states stopped early at a raised target. Under the observed stop the same arithmetic reaches 0.01 ε on the plane × wall fixture.
- **Correction to my round-2 report.** "Newton refused no state" and "the share is inert" do not stand, for the two reasons in section 1. "The march settles everywhere in the box" does not stand at ε_min.
