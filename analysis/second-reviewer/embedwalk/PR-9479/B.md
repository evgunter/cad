# Review r2 of PR #9479

**Verdict: CHANGES-NEEDED.** One finding blocks the merge: the frozen head turns `closure.yml` red, this PR's closed-end fallback is the cause, and the PR body does not mention it. The chart placement itself held up. A fuzz found no station placed off a face that its door holds. Several checks that carry soundness are not pinned.

Frozen head reviewed: `57d6bcaca0`.

## Findings

**1. MAJOR: closure is red on the head, caused by the closed-end fallback, and not disclosed.** DEMONSTRATED.
- **The failing test:** `sweep::all self_intersection_proves_injectivity::a_revolved_ball_holds_only_after_it_splits`, at `crates/sweep/tests/self_intersection_proves_injectivity.rs:696`.
  - The bot reported closure red on the PR (run 49933171965, head `57d6bcaca0`). That comment is by github-actions, so it is not foreign.
  - Now the two lunes hold with `splits: 0, certified: 1`. The test asserts `splits > 0`.
- **The cause, by bisection** (`probe.yml`, sweep, default ε, this one test):
  - main base `3ca3f2c139`: green (49943422329);
  - `af56488064`, the chain without the fallback: green (49943471474);
  - head: red (49943524927).

  So the cause is the fallback at `injective.rs:4641-4651` (commit `6fb4c3c58b`). It went in after the slow sets and is the change the body says "the unit sets and census cover".
- **Is the new verdict wrong?** `Holds` is the right answer for those lunes, and the fallback station is sound by inspection (finding 3), so most likely not. But the test's stated guard ("Red if the lunes hold without a split … read as holding nothing … on an extent off its sheet") now fires on a reading it was not written for.
- **What the fix pass owes:** trace that the root pair is certified by `one_sphere` and not by the old bug, then re-pin the test with that reason. The body should also report closure.
- Other PRs' closure runs near main are green (e.g. 49931913369).

**2. MINOR: checks that carry soundness in `SphereChain` survive mutation with all 23 of the PR's rows green.** DEMONSTRATED. Each mutant ran on its own branch with the rows filter and my fuzz (finding 3).
- **`meet`** (49939149982): the consecutive-boxes-meet check deleted (`injective.rs:4972`). All rows green.
- **`order`** (49939163711): the halves pushed in reverse (`:4959`). All rows green. Placements drop (tilted lune 13,731 → 10,047, and all 36 placements where the door is undecided are lost), so the halving path is live but has no pin.
- **`ordermeet`** (49940937407): both mutants together. All 23 rows green, and the fuzz goes red with **556, 624 and 774** stations placed off the lune where its door says `In`, at tilts 0.3, 1 and 1.4. So the meet check is what stands between a misordered chain and a wrong `Embedded`, and no row guards it.
- **`apart`** (49940687221): the westmost run's strict-apart check in `runs_ccw` (`:4912`) deleted. Rows and fuzz unchanged.
  - By inspection it carries soundness: a coarse box of a later run reaching west of the true westmost crossing would flip the sense read. That turns a decline into a placement for a face on the unbounded side of its loop.
- **`halv0`** (49940713483): `CHAIN_HALVINGS = 0`. Rows green. It loses the same placements as `order`, including every placement the door did not decide on the curved-row lunes. No row needs halving.
- **`vedge`** (49942451641): `v1 <= qv` read as Below. Rows green, fuzz 0 bad. It survives harmlessly.
- 9355's fix pass pinned every check its reviewers showed surviving. The same is owed here for meet, halving order and halving itself, and apart.

**3. NOTE: soundness of the placement.** DEMONSTRATED within the fuzz's reach; the rest BY INSPECTION. Fuzz runs: 49938913432, 49940667123.
- **The fuzz:** the lune sheet at tilts 0, 0.3, 1 and 1.4, both faces.
  - 13,313 to 25,787 stations per face: a grid, plus stations on, one ulp past, and 1e-9, 1e-6 and 1e-3 off every box edge and corner, at the box's middle and end latitudes, on three turn copies.
  - **Zero placements where the door says `In`.** Up to 13,731 placements per face, of which 166 / 9 / 36 / 36 were stations the door left undecided.
  - The tilted rest face, the unbounded side of its loop, always declines: the sense certificate works as intended.
  - Charts whose pole lies on a row or inside the lune (six frames) yield no chain for either face. They decline.
- **By inspection:**
  - Parity across copies follows from `turn_ladder` (`all` over an empty ladder is sound).
  - The sense certificate's sign is right (`net < 0` is CCW), and `of_face` comes from the face's sense bit, so it is observed and not assumed.
  - Box-edge equality always falls to "holds q" (strict `beside`).
  - Faces with rings (`outer` is `None`) and faces whose lift does not close decline.
- **Q2, door versus chart:** the chart is never consulted where the door says `In` (`clearance.rs:3474-3485`).
- **Q3, the closed-end fallback:** a closed end is a cell end, never a cluster end, so the station is in the column.

**4. NOTE: premise P is leaned on further, and two docs still describe the old placement.** BY INSPECTION.
- Where the door says `OnEdge` or `OnVertex`, membership is now decided by the rows. In 9355 the door's band absorbed that.
- The error stays inside P's 4ε beside a shared edge, which is already conceded. But it is the opposite stance to the ring door (`pcurves_rings` `Outer::side`, whose module docs say a point within the band of the outer loop "is undecided rather than read on a side"). Worth naming to Ev.
- The concession lists still say placement is the door's alone:
  - `injective.rs` module docs, about line 218: "Its station placement is the point door's";
  - `clearance.rs:135-137`: "the station's placement by the point door".

  Both are stale (MINOR, sure).

**5. NOTE: the body's run provenance is slightly off.** BY INSPECTION.
- "Only a test changed since [`6fb4c3c58b`]" is not quite true: `57d6bcaca0` changed production code. It is the span check, the same in meaning, with no new `.lo()`/`.hi()`, so the census still holds by inspection.
- The first four mutants ran on `af56488064`, whose chain is "identical" to the head's apart from that respelling and rustfmt.
- The unit sets at four ε ran on `081168ce88`, not the head.

**6. Q6, reach.**
- Finding 1 is the concrete answer: the fallback changed a closure result.
- The topo and sweep slow sets were still running on the frozen head when I finished: topo 49939756758, sweep 49939779928.
  - Compare them against the PR's base runs 49896962706 (topo, 6 failures) and 49897076625 (sweep, 24 lines by my grep, 23 by the PR).
  - I deleted their branches; the runs carry on.

**7. Q7, the new P1 row.** Its citations check out: `chart_region.rs:2655` / `:2667`, `exact_pair`, and `a2b3c29250` as the commit that added the point-bracket requirement. The fork as stated is fair. It could add that the requirement came in as a side effect of deduplication in 9355's fix pass, which falsified that body's claim that the fix pass "changes no reading the witnesses reach". No ratified text changes. `work.py lint` passes.

## Style

1. **A third ray-parity reader** (Q1, sure). `SphereChain::winding` / `runs_ccw` (`injective.rs:4818-4999`) stand beside `chain_parity::ray_parity_as`. That module calls itself "the one loop both readers … run", and `pcurves_rings` says "the ray parity is one".
   - It adds its own work bounds, `CHAIN_HALVINGS = 24` and `CHAIN_VISITS = 1<<13`.
   - Those sit beside `PIECE_DEPTH = 52` and `PIECE_VISITS = 1<<14`, which `pcurves_rings` calls "the one home of both readers' bounds".
2. **A third copy of the per-use box dispatch** (Q1, sure). `sphere_chain` repeats the iso-U / closed-form / latitude dispatch after `sphere_frontier` and `pole_boxes`. It also re-cuts pieces inline with a different formula (`t0+(t1-t0)*(i/N)`) instead of `pieces_of` (`:16401`), so chain and frontier pieces have different cut points.
3. **`runs_ccw` declines when any run on the latitude has zero net crossing** (Q7, likely), even far from the westmost one. That is over-conservative.
4. **Chains are built eagerly** in `one_sphere` (`clearance.rs:3470`) before the door is asked (Q7, likely; it is a cost only).
5. **A stale test name** (Q5, sure). `a_station_outside_its_column_or_band_refuses`: its column half now reads instead of refusing.
6. **The fallback row's check is one-sided** (Q3, likely). It records only stations with `u >= 1.0`, so a station placed west of its column would pass.
7. **A row cites a renamed symbol** (Q4, likely). The column row's Finding cites `clearance::station_off`, which this PR renamed to `station_door`.
8. **A redundant band check** (unsure). `places_off`'s band check never decides on the composed path; `meets_on_shared`'s band is narrower.
9. **The parent lunes row's 2026-12-14 table is stale on main** (likely). It still shows `Uncertified{Departure}` at 18,033 splits, and the row has no pointer to the new P1.
10. **Q8 was not exercised.** I read only the PR's region of the 66k-line `injective.rs`, not the whole file.

Exercised: Q1, Q2 (light), Q3, Q4, Q5, Q7.

## Runs

- **Fuzz:** 49938913432, 49940667123.
- **Mutants:** `meet` 49939149982, `order` 49939163711, `ordermeet` 49940937407, `apart` 49940687221, `halv0` 49940713483, `vedge` 49942451641.
- **Closure bisection:** 49943422329, 49943471474, 49943524927.
- **Slow sets, still running:** topo 49939756758, sweep 49939779928.

## Housekeeping

- All `embedwalk/review-9479-r2-*` probe branches are deleted.
- `clean-lanes.sh` deleted the workspace.
- No PR comments other than the bot's; no foreign accounts.
- **An accident early on:** I wrote `pr.diff`, `clearance.rs`, `injective.rs` and `reviewer-style-lane.md` into `/tmp/claude-1000/s/855251115969/scratchpad`, which turned out to be your scratchpad. Same-named files there that were there before may have been overwritten.

Usage: not known.
