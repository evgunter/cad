## For Ev

**The question.** Two loops in `geom_brep` end where float spacing stops their progress:
- the intersection march's Newton settling, in `ssi/march.rs`;
- limb 2's halving rounds, in `pcurve_cache/projected.rs`, which bound how far an edge's curve stands from its surface.

Today each stops on a fitted estimate of rounding:
- the march predicts residual "noise" as a count of ulps (2 or 8) times the float spacing, and refuses before marching if that passes ε/2;
- limb 2 stops once its bound is within 16 times the net's "rounding" width, and its kernel-limit refusal picks a story with factors of 16 and 64.

PR 8299's sentence ("a rounding bound is not a value a site holds") forbids both. The question is what such a loop should stop on, and what a refusal should say.

**Recommendation (likely; the measured parts are sure on their fixtures).**

**1. The march.**
- **How Newton stops.** Newton aims at 1% of ε. It keeps the best state it saw, and stops at that target, after two corrections in a row that do not improve it, or at its fixed cap of 8.
- **What is kept.** A state is kept when its `f64` residual is within `SSI_SETTLE_MAX`·ε, half of ε. That share is the certificate's budget, a share of ε, not a statement about rounding.
- **A state not kept is read once at `Interval`,** over its *cell*: the box between the floats adjacent to each of the state's coordinates.
- Zero outside the enclosure: the state is off the curve. This is Newton's failure, as today.
- Zero inside: the floats cannot name a better state here. The march refuses `SettlingUnresolvable`, carrying the enclosure and the coordinate whose spacing is coarsest in metres. That last comparison is exact.
- One settle rule serves Newton, the boundary roots and the crossings. Each caller can then tell "no curve here" from "unreadable here". Today the slab bisection reads every Newton failure as "outside".
- **Deleted:** `Readout`, both `*_NOISE_ULPS` counts and the refusal at mint.

**2. Limb 2.**
- **Deleted:** `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors, and the ending "split the edge into shorter edges".
- **How the rounds stop:** on the loop's existing stall (two rounds that do not lower the lowest bound) and its work bounds.
- **The story:** which stop fired. A stall gives the last resort, stated together with the possibility of a kernel bug; the work bound gives "the budget ran out". It carries the bound, the extent and the uncleared spans, and claims no cause.
- No per-span floor and no point reading are added.

**3. Two sentences for "Float rounding"** in `crates/geom-core/README.md`. Text that binds future work, so your call:
> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, and claims a cause only where an enclosure shows one. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

- The qualifier "only where an enclosure shows one" is needed: the march's settling refusal has an enclosure behind it, and limb 2's stall has none.
- The second sentence lets `exhaust`'s `SweepFloor` stand as written. It refuses exactly a cell finer than floats can cut, and is the one scale refusal that is right by construction.
- The limb-2 paragraph in `crates/geom-brep/README.md` is reworded with the code. Its kernel-limit shape came from the PR 5728 fork you approved, and dropping "shorter edges" is the design change to confirm.

**Also recommended, as a row of its own:** the certificate's refinement loop (`ssi::refine`) should stop on the same stall rule. Today it runs its whole 20 000-step budget while its own trend reads "Stalled", which is where the long waits below come from. Re-posing far-stated inputs (readings held about the piece being read, a knot domain moved to zero) is a further row of its own.

**Why the share and the reading stay (sure, measured on release `origin/main`).**
- **States stop above ε inside the box at the least admitted ε,** about 2e-13 m.
- The case: a spline wall moved 300 m along y and z, where its residual reads the far coordinate.
- Why: the admission rule bounds how far apart floats are. It does not bound the rounding of evaluating a spline at 300 m.
- With no reading, such a state is told "the march's own limit", which is false.
- **The share does work.**
- The same wall has 3 states between 0.5ε and ε.
- Accepted at ε, the certificate refuses after 9.6 s. Accepted at 0.5ε, the march refuses in about 12 ms.
- Nothing measured certified with a state above 0.5ε.
- **The `f64` residual, not the enclosure, must decide what is kept.**
- A cylinder against a sphere at 1000 m and ε_min certifies. All of its 12 068 states read within 0.5ε, but for 3 674 of them the residual passes 0.5ε at an adjacent float.
- A rule of "keep only if the cell's enclosure is within 0.5ε" would refuse a body that certifies.
- **Whole suite:** only tests that pin today's settling refusal change: 4 at the default ε, 6 at 1e-12. No test that passes on a certified result changes.

**Why no per-span floor (sure on the counts).**
- Today's floor fires on 2 of about 180 limb-2 runs. Without it, outcomes are identical and hull work moves by about 0.003%.
- A floor of two failed halvings in the shared loop loses clears that pass today: 5 runs, and one test turns red (`ssi_limb3_one_arc`).
- Confined to the edge certificate, it saves 8 to 48 ms on rims that refuse anyway.

**What this costs: refusals inside the box at an admitted ε, by body.**
- **Certifies:**
- cylinder × sphere at 500 m and 1000 m, at 2e-13;
- plane × wall moved 520 m to 1000 m along y and z, at 1e-12. Today all of these refuse at mint.
- **Spline wall at about 300 m to 1000 m (along y, z), at 2e-13:**
- The march refuses `SettlingUnresolvable` in about 12 ms.
- It is told the enclosure and the world coordinate's spacing (1.1e-13 m at 1000 m, against ε = 2e-13).
- Lever: move it nearer the origin. That is true; the wall certifies at the origin. A coarser ε is the last resort.
- Not run: whether the enclosure contains zero there (reasoned).
- **Wall whose knot domain is [1000, 1001] or [3000, 3001], at 1e-12:**
- States settle (within 0.1 to 0.25ε), so the march goes on. The certificate refuses after 4 to 24 s on an exhausted budget.
- It does not name the parameter domain, which today's instant refusal does. This is the main loss.
- The cures: the refinement stall stop above, and re-posing the knot domain.
- **Wall far along a direction its residual does not read** (beyond 600 m at 2e-13, beyond 800 m at 4e-13):
- The certificate refuses after 64 to 122 s (debug build), without naming where the wall sits.
- Same cures.
- **Rims of radius 335 m to 900 m about their surface's stored origin** (at 4e-13 and 1e-12):
- Limb 2's kernel limit, after 5 or 6 rounds (tens of milliseconds).
- Told that the rounds stalled, the bound they reached, and the last resort.
- Today's "split the edge" is false here: a 9 m arc keeps most of the bound.

**The ruling still open.**
- **State Q (recommended):** keep `SSI_SETTLE_MAX`, let the `f64` residual decide what is kept, and read a state not kept once at `Interval` over its cell.
- Makes true: a refusal at the march is typed by an enclosure, "no curve here" and "unreadable here" are apart, and a body that cannot settle inside the box refuses in milliseconds with a true lever.
- Costs: an `Interval` version of each march residual, read for about 1 state in 100 to 1 in 400 (the share not kept in the suite runs).
- **State P:** keep any state within ε, with no share and no reading.
- Makes true: the least mechanism, and nothing in the march speaks about rounding.
- Costs: the in-box wall above refuses at the certificate after seconds instead of milliseconds, without the true lever. Any state the floats hold back is told as Newton failing, or as "no curve" in the slab bisection, which is a wrong story.
- P rested on the claims "Newton refuses no state" and "the share is inert". The report that measured them withdrew both on re-measurement.

**Confidence.**
- Q over P: likely.
- That the share and the `f64` deciding rule are needed: sure, on the fixtures.
- Limb 2's state: likely.
- The wording of the sentences: your call.

## For the orchestrator

**What moved me.**
- The second report's re-measurement answers my round-3 argument. I had reasoned from the admission rule that a float neighbour always lies within about 0.3ε, so the refusal arm could not be reached. That bounds how a state is represented, not how its residual is evaluated, and states do stop above ε inside the box at ε_min.
- I am back to my round-2 accept test: `f64` residual within `SSI_SETTLE_MAX`·ε, and a cell reading only for a state not kept. The every-short-stop rule its measurement refutes is my round-1 form. I had already left it.
- On the sentences I adopt the qualified clause. My round-3 reason for dropping it ("no iteration reads an enclosure") no longer holds once the march reads one to type its refusal.

**Not moved.** The first report's argument extending admission to the chart lane through `SweepFloor::chart`. It covers parameter spacing times speed, not evaluation rounding at a far placement. The knot-domain rows show states settling and the certificate failing, which no march rule recovers.

**I ran nothing in any round.** The second report's runs (release, `origin/main` at `2c357c9f08`) settle the point, and a further number would not change the ruling. One thing is worth measuring when it is built: whether the `Interval` cell enclosure contains zero at the wall's refused states at 300 m and 2e-13. Both reports reason that it does, and neither ran it.

**Off-question findings** (all from the other reports; check the tracker before filing):
- `ssi::refine` runs its budget while its trend reads "Stalled". This is the relief for every long wait above.
- The far knot domain is an input the kernel could re-pose exactly; today `CHART_SCALE` refuses it.
- `PARTNER_SCALE`, and the settling refusal's "coarser ε", must be last-resort only, per `[tolerance.recourse]`.
- The `closed_form_limb2.rs` 12 km fixture pins a false lever, and lies outside admission.
- Red on main: `recourse_roster::every_decided_name_is_read`; and at 1e-12, `review_r1_rational_probes::probe_scale_extremes` and `probe_sphere_octant`.
- A possibly seed-dependent failure: `patch_distance_sup_fuzz` (`geom/src/surfaces/ring.rs:292`).
- No session-box check at the raw `ssi::*_ssi` doors.

**Tests that re-baseline** under the march change: the four in `m5_pr7_ssi` that pin `SettlingUnresolvable`; at 1e-12 also `plane_nurbs_readings::the_plane_reads_the_section_its_lane_read` and `implicit_chart_section::a_very_large_sphere_cuts_the_strip_in_two_arcs` (the latter should end typed, as `SettlingUnresolvable`, under Q).

**Suggested order:**
1. Limb-2 deletions, with `subdivide_until` returning which stop fired.
2. The march's observed stop plus cell typing, with `ssi::refine`'s stall stop.
3. The re-posing rows.
