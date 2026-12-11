## For Ev

**The question.** Two iterations in `geom_brep` stop on a number that stands for how large float rounding is:
- the intersection march's Newton settle target, which is a fitted count of float spacings (2 or 8 ulps);
- limb 2's refinement stop and its kernel-limit story, which read the carrier net's enclosure width against fitted factors (16, 16 and 64).

Your principle (PR 6329, PR 8299) says no `f64` site holds, reads or decides a rounding bound. The question is what such an iteration should stop on, and what its refusal should say.

**Recommendation (likely; the march numbers below are measured on `origin/main`).** Each iteration stops on what it observes of its own progress. No site holds a count of spacings. A refusal names the stop that ended it, and claims a cause only where an enclosure or an exact comparison shows one. Concretely:

**1. The march.**
- **Stop and keep.** Newton aims at 1% of ε, keeps the best state it reached, and stops at that target, after two corrections in a row that do not improve it, or at its fixed cap of 8.
- **Accept test.** A state is kept when its `f64` residual is within `SSI_SETTLE_MAX`·ε (half of ε). That share is the certificate's budget, not a rounding figure.
- **A state not kept** is read once at `Interval` over its *float cell*, the box between the floats adjacent to each of the state's coordinates:
- zero outside the enclosure: the state is off the curve. Newton failed, as today.
- zero inside: the floats cannot read a better state here. `SettlingUnresolvable`, carrying the enclosure and the coordinate whose spacing is coarsest in metres (an exact comparison).
- **One settle rule** serves Newton, the boundary roots and the crossings. The step test reads ε plus the start state's own residual.
- **Deleted:** `Readout`, both `*_NOISE_ULPS` counts, and the refusal at mint, which refused from a predicted noise before any state was tried.

**2. The certificate's refinement loop** (`ssi::refine::refine_by_certificate`). It stops on the crate's existing stall rule (two rounds in a row that do not improve, from the `descent` module). Today it runs its whole 20 000-step budget while reporting its own trend as "Stalled". It is a third loop of the same kind, and it is what makes the in-box costs below tolerable.

**3. Limb 2.**
- **Stop.** Rounds end on the loop's existing stall and work stops. `subdivide_until` returns which one fired.
- **Story.** The kernel-limit story says which stop fired and claims no cause. The bound, the extent and the uncleared spans stay in the payload.
- **Deleted:** `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors, and the ending "split the edge into shorter edges".
- **Why that ending goes (measured twice):** splitting does not help.
- The far half of the 12 km fixture keeps the whole edge's bound.
- A 9 m arc of an in-box rim keeps its bound to within about a fifth.
- The bound follows distance from the surface's stored frame origin, not the edge's length.
- **Not added:**
- A per-span floor. Put in the shared loop it refuses carriers that certify today.
- A point reading for a cause. The only lever it can name is the surface's own radius or stored origin, which the user does not hold.

**4. Re-posing is a row of its own:** the certificate's readings, limb 2's net built at its own span, and a knot domain far from zero moved to zero exactly. It is the cure for every in-box loss listed below.

**5. Two sentences for "Float rounding"** (`crates/geom-core/README.md`). This is binding text, so it is your call:

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, and claims a cause only where an enclosure or an exact comparison shows one. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

- The cause clause has to admit an exact comparison. `exhaust`'s `SweepFloor` refusal ("a cell finer than the floats can cut") claims its cause from an exact spacing comparison, not an enclosure, and it is the one scale refusal that is right by construction.
- Leaving out "only where" would oblige limb 2's story to claim a cause it does not have.
- The `crates/geom-brep/README.md` limb-2 paragraph changes with the code. Its story shape came from the PR 5728 fork you approved, so dropping "shorter edges" is the design change to confirm.

**Why the share and the reading stay (sure on the measurement).** A re-measurement on a release build of main corrected an earlier one: a wall moved along an axis its cutting plane does not read had looked as if it settled everywhere. Moved along y and z at the least admitted ε (about 2e-13 m at K = 10), states do stop between 0.5ε and ε inside the box.
- **Without the share,** the body goes on to the certificate, which refuses after 9.6 s.
- **With it,** the march refuses in about 12 ms, with a lever that is true: the wall certifies near the origin.
- **Why there is no reading in the march, without the share:** a state stuck by the floats would be told "the march's own limit", which is a false cause.
- **Why the reading only types a refusal and does not decide keeping:** a cylinder against a sphere at 1000 m at that ε certifies with every state within 0.5ε by its `f64` residual. But 3674 of its states have a float neighbour whose residual passes 0.5ε, so a cell enclosure there reaches past it too. Keeping a state only where its enclosure is within the share would refuse that certifying body.

**What this costs inside the session box (1e3 m) at an admitted ε, by body** (measurements on `origin/main`; times are release unless marked):

| Body | ε | Result | Time | What the user reads |
|---|---|---|---|---|
| Cylinder × sphere at 500 and 1000 m | ε_min | certifies (today: refused at mint) | | |
| Plane × spline wall at 520 and 1000 m, along y and z | 1e-12 | certifies (today: refused from 520 m) | | |
| Same wall at 300–1000 m | ε_min | march refuses | about 12 ms | the residual's enclosure and the coarse world coordinate (1.1e-13 m spacing at 1000 m); lever: move the geometry nearer the origin |
| Spline wall with knot domain [1000, 1001] or [3000, 3001] | 1e-12 | certificate refuses | 4–24 s today; a few rounds once item 2 lands | refinement stalled; the parameter domain is not named (today the refusal is instant and names it) |
| Wall far along a direction its residual does not read: past 600 m at ε_min, past 800 m at 4e-13 | | certificate refuses | 64–122 s, debug build, earlier probe; item 2 shortens it | placement is not named |
| In-box rims of radius 335–900 m about the surface's origin | 4e-13, 1e-12 | limb 2 kernel limit | 5–6 rounds, 16–64 ms | the rounds stalled, the bound they reached, and the last resort |

- **The march's refusal (third row).** Whether the enclosure there contains zero is reasoned, not run. If it does not, the refusal reads as Newton's failure instead; the outcome is the same and only the words differ.
- **The knot-domain row** is the main loss, and every option shares it. Its cure is the exact domain shift in the re-posing row.
- **No test that passes on a certified result changes.**
- 4 tests change at the default ε, and 6 at 1e-12. They pin today's settling refusal: the far quadric at 2.2e6 m and the 520 m wall now certify.
- One test at 1e6 m, a thousand boxes out, ends on a cell-budget wall.

**The split that may remain, as a ruling.**
- **State S (recommended):** the share stays, and a state not kept is read once over its cell.
- Makes true: a fast, typed, enclosure-backed refusal with a true lever where the floats bind (the 300 m wall in 12 ms).
- Costs: an `Interval` twin of each march residual, read on about 1% of states.
- **State T:** accept within ε, with no share and no reading.
- Makes true: the least mechanism.
- Costs: the 300 m wall refuses at the certificate after seconds, not milliseconds. A float-stuck state is told "the march's own limit", which is a false cause.
- Both are reversible and local to `ssi`. T rested on measurements their author has since withdrawn.

**Confidence.**
- The march state: likely.
- That the share is not inert, and that the every-short-stop reading refuses a certifying body: sure (measured).
- The limb-2 state: likely. That "shorter edges" is false: sure.
- The refinement loop's stall stop: likely (not run).
- The sentence wording: unsure.

## For the orchestrator

**What moved me.**
- The re-measurement refutes my round-3 basis, which was the admission argument plus the earlier measurement.
- The admission argument is about *representing* a point: a float neighbour within about 0.3ε exists.
- It says nothing about *evaluating* the residual there: a spline sum at 1000 m rounds several spacings, which passes ε_min.
- The admission rule covers a short chain within K's headroom, not a certificate held under ε.
- So the cell reading's refusal arm is reachable, and the share binds. I return to my round-2 state, which is the one the other report now holds.
- Its finding that the every-short-stop reading refuses a certifying body settles that the `f64` residual decides keeping.
- Its per-span-floor run, which lost clears in the shared loop, confirms dropping that floor.
- From the other report I take the refinement loop's stall stop (item 2).

**Is my round-3 argument answered?** Yes, on the march, and against me. On limb 2 and the sentences my position stands, with one amendment: "or an exact comparison", which the other two reports' wording would exclude, because `SweepFloor` claims its cause that way.

**Not measured this round, and why.** Whether the 300 m wall's refused states have a cell enclosure containing zero. Implementing an `Interval` twin of the residual is the implementation itself. The outcome is a refusal at the march either way, and either typing is right by construction for its own enclosure, so it is not decision-relevant. I made no worktree this round and nothing is running. My round-2 run is described in that round.

**For the text.** The other report's lever for the 300 m wall reads "nearer the origin, or a coarser ε". `[tolerance.recourse]` allows advising a looser ε only where no other recourse exists, so drop "or a coarser ε". `PARTNER_SCALE` has the same defect; file it.

**To file** (`geom-brep` program):
- the refinement loop running on through "Stalled";
- "shorter edges", with the rim and 12 km numbers;
- in-box certificate refusals that depend on placement;
- the exact knot-domain shift as part of the re-posing row (`CHART_SCALE` refusals);
- `SSI_SETTLE_MAX`'s doc, which was measured at a raised target;
- the three failures red on main at 1e-12 (`recourse_roster::every_decided_name_is_read`, and `review_r1_rational_probes`' `probe_scale_extremes` and `probe_sphere_octant`), plus the other report's seed-dependent `patch_distance_sup_fuzz` failure.
