9669 REVIEW R2
PR 9669 `embed/rest-of-an-edge` @ b1804a8b4eb (net diff vs c06d756d19a). Probe branch: `embed/rest-of-an-edge-review-fac2b0` @ 360d3ce4ff (no PR).

## Verdict: APPROVE-WITH-FIXES
No MAJOR. The reading is sound on every head I measured, and the only wired change (the stall stop) moves no verdict I could find. The fixes are pins: the PR's own rows cannot go red for removing the trim check, for halving the reach, or for any change to Split/NoRest. There are also four doc/claim corrections.

## Claims
1. **Head within head_level from above: HELD** (inspection + probe).
   - Each convex set checks out: a vertex; a straight edge, two points of one segment, by joint convexity; a curved edge's single point; a station placed In; a plane cell decided Inside, whose affine chart keeps it convex. Each is a point set of the trimmed face, not of its carrier.
   - The Lipschitz arm's reach is `hi(separation(enc, mid))` over an enclosure of the piece, so it bounds |c(t)−mid| on curved pieces too.
   - The sum is Interval, outward-rounded. Every reading is in Interval at both body scalars.
   - Probe `review_every_head_point_is_within_the_head_level_by_exact_distance` (rest_rows, both scalars): 768 heads on the cube and the slotted pyramid at s=1e-2…1e-6, 4001 points along each head, exact point-to-polygon distance. Worst excess over the level is 1.7e-15 m, which is my probe's own f64 rebuild of the points (lo ends plus a hi chord). No value past the level.
2. **rests_beside: HELD.** My row `review_rests_both_ends_closed_and_seam` passes: both ends shared → [true,true]; a closed edge → [true,true]; a seam → listed [true,false]. See MINOR-4: the PR's row does not build these cases.
3. **NoRest: HELD** (inspection). NoRest only when start ≥ end, so the two heads' closed stretches cover the span. A touch at one float place is a true cover.
4. **Matches DESIGN: HELD, conservative.**
   - A head that stops early (Floor, RUN_CUTS, or blocker 2) leaves a rest that starts in the band. That rest refuses (InBand or Budget). It never concedes.
   - Wired, this would certify: each such edge has a contiguous stretch from its shared end on which every point is ≤ K·ε+ε from the trimmed face, decided from above, and the rest > K·ε. The stretch may dip back toward the face while staying under the level. That is what `[topology.tiers]` grants ("within the band… to the model's precision"; today's means K·ε+ε) and what PR 9619 approved ("rises above the band by less than ε and comes back").
5. **Stall stop: HELD in what I ran; "idle" PARTLY FALSIFIED by inspection (MINOR-5).**
   - Probe REVIEW_LOG logs every stall. The stall fires only on `share_nothing_rows::a_slit_ring_is_refused_by_the_caps_edge_across_its_slit`, 12 times, low 9.9999998e-9, at cuts 323–1066.
   - Nowhere else in: topo lib fast set (4343 run, `--profile ci`); `near_run_bodies|vertex_alone_rows|share_nothing_rows` slow rows (34 pass); `tongue_rows` slow rows except far_corner (18 pass).
   - Where no stall fires, `distance_to_face` follows main's path step for step. So head = base verdicts on all of these by construction, and I built no base.
   - Observe mode (REVIEW_MUT=observe: record the stall, keep cutting as main does): on the slit ring every observed stall ends `Undecided Cuts` at 4096. Main's RunCuts becomes BandGap. No Clear-after-stall seen.
   - Not run: sweep, the tongue far-corner rows, the rest of topo's slow set, EMBEDCORNER.
6. **Nothing wired moves: HELD.**
   - Outside rest_rows and part_distance, only clearance.rs (test-support `rest_reads`/`rest_census`) and near_run's rows read `rests_beside`/`split`/`within_band_from`.
   - The crates enabling `topo/test-support` do so in [dev-dependencies].
   - The expects are per item and narrowest; their reasons are true, since the unit item stays open.
   - Production does change in two spots: the `ask_times::timed` wrapper in `ask` (a no-op off test), and Read/RunStop widened to pub(crate).
7. **Pins: PARTLY FALSIFIED.** Topo fast set per mutant, rows red by name:
   - Author's mutants. never_stop: 4 rest_rows (neck, walls × f64/Interval). rests_shared: the near_run rests row + neck ×2. rests_off: the near_run row + all 4 rest_rows. All as claimed.
   - Author's no-stall mutant: fast set green; the slow slit row goes red **by assertion in 12.8 s** (Budget RunCuts is no longer accepted), not by a time bar as the body says.
   - carrier (station In check and plane Inside check skipped): **survives all PR rows**. My exact probe goes red: pyramid s=0.01, edge 1v1 vs face 1v1, a head point 1.10029e-8 vs level 1.1e-8 (+2.9e-12 m).
   - reach_half: **survives**. My probe goes red: cube edge 10v1 vs face 3v1, 1.10026e-8 (+2.6e-12 m).
   - level_band (+ε dropped): **survives everything**, my probe included, since both read head_level. Its heads cost 3× (155 s vs 52 s for the probe).
   - touch_rest (start ≤ end → Rest): **survives**. near_norest (NoRest when the gap < 1e-3 of the span): **survives**.
   - stall1: red only `clearance::part_distance::rows::the_witness_search_finds_the_point_over_a_hole` and `share_nothing_rows::a_turned_slab_a_hair_over_the_band_refuses_at_its_caps_across_the_edge`.
8. **Measurement: HELD.** The ignored `the_hand_over_under_placement_at_certified_error` on the head build:
   - f64: pyramid s=1e-6 is 144 rests, 140 Clear + 4 Undecided Cuts (edges 11v1/14v1, carrier rate [-7.8e-16, 6.7e-16]), with fringe cuts [446, 17810]. Neck 0.5 band is 40 Clear + 8 InBand (5.0e-9 and 7.43e-9). Ratio 1.0000 on the pyramid and on the neck at 100 band. From two bands, all Clear. Cube 48, tongue 84, all Clear.
   - Interval: the same outcomes.
9. **Cost: HELD.**
   - Gate profile, each alone, fastest of 3 including process start: near_run rests row 0.007 s; rest_rows neck 0.14/0.16 s; walls 0.12/0.16 s (f64/Interval).
   - `a_slit_ring_reads_its_slit_by_one_bracket_per_pair`: **0.24 s**, in a file the diff edits, so held to the 0.25 bar (NOTE).
   - The slow slit row: 25.8 s with a build running, against the PR's 19.8 s.

## MINOR
1. [test gap, DEMONSTRATED] The rows that claim head soundness cannot see unsoundness of order 1e-12 m. `rest_rows/rows.rs:131` and `:222` allow 1.05× the level (0.55ε), and no row compares against a true distance. Removing the trim checks or halving the reach overshoots the level and every PR row stays green (claim 7). The rows' subject is soundness, so per review policy this gap is on the subject itself.
2. [test gap, DEMONSTRATED] Split/NoRest and the rest reading are asserted by no row; only the two ignored measurements read them. touch_rest and near_norest survive.
3. [test gap, DEMONSTRATED] head_level's +ε is unpinned: rows compare against `head_level()` itself.
4. [test gap/doc] `injective/near_run.rs:355`: the comment says "An edge with both ends on what they share", but the vertices 1 and 3 it builds are opposite, so no edge has both ends shared. Closed edges and seams are not built either. My row covers all three.
5. [code, BY-INSPECTION] The stall's "idle" (`part_distance.rs:794`) counts a cut as idle unless the least low strictly rises or the high strictly falls.
   - Children inherit `floor = pair.low` (`:825`), so a frontier of many pairs at one low reads as idle while being worked through. A frontier of more than 256 such pairs making real progress would be cut off as BandGap.
   - Not observed in any row I ran. The constant has no measurement or guard.
6. [claim] The stall stop does not stop the 4 pyramid s=1e-6 rests: they still run to RUN_CUTS. The unit item's owed "stall stop for rests that end at RUN_CUTS", followed by "the stall stop is in distance_to_face", reads as done for that case.
7. [doc] The P1 item `a-rest-parted-…-beside-the-head.md` cites `part_distance.rs:1774` (ask), `:1821` (the rest read) and `:640`, which are the wiring commit's lines. At this head `ask` is at :1821, no rest is read there, and `distance_to_face` is at :631.
## NOTE
- The PR body's "Removed: the corner-sector prototype" is not in the net diff: base has no sector or 1e-14 text.
- The body says no_stall "misses its time bar"; it actually fails its assertion (claim 7).
- `.config/nextest.toml:39–49` still says 29.8 s for the slit ring.
- head_level is `escalate()+zero()` in round-to-nearest f64, up to half an ulp over. Negligible.

## Style
Questions exercised: Q1 (grep for copies), Q2, Q3 (by mutants), Q4 (light), Q5, Q6, Q7. Q8 only partly: I read part_distance.rs 1–160, 631–1330 and the changed hunks of `ask`, not the whole file, and of clearance.rs only the diff. I read near_run.rs whole, rest_rows/rows.rs whole and mod.rs, and neck.rs 1–150.
- `rest_rows/neck.rs:41–150`: `topology`, `Built`, `Faces` and `P` are a near-verbatim, undisclosed copy of `polyhedron_by_euler_ops::topology`; diff shows only the `made` list and the messages differ. `near_run_bodies/rows.rs:93` holds a third copy. sure.
- `part_distance.rs:43` (module doc): still says "until its low end passes the band or its high end falls inside it, under RUN_CUTS" and "The two asks". It names neither the stall stop nor the head/rest reading the module now holds. sure.
- `part_distance.rs:892–896, 905–990`: production `head_level` reads a thread-local test override, and a `probe` module carries "Designer A's sign check" (`:941`), a lane's name in code. Measurement switches are woven into the code under review. likely.
- `part_distance.rs:203` and `:1630`: a cfg(test) `fringe` field on the production `Pair`, and `ask_times` compiled into production with `let _ = kind`. Both are instrumentation in the hot path's types. likely.
- `clearance.rs:600, 625, 684`: `rest_census`/`RestLine` are `pub` test-support API with no consumer outside topo. `kinds` is the first 8 chars of a `Debug` string. `RestRead` carries `at_two_bands`, `cuts` and `rate`. This reads as scaffolding, not "finished code waiting for its caller". likely.
- `part_distance.rs:1147`: `piece_within` asks the costly `station_near` before trying the cheap vertex/edge arms. unsure.
- `part_distance.rs:1316`: STALL_CUTS' doc calls 256 idle cuts "the evidence that refinement has stopped paying", a measured-sounding claim with no measurement, guard or register (Q6). likely.
- The `cfg_attr(…expect(dead_code, reason="…follow-up"))` block is repeated 9 times with one text. A data copy rather than a defect: per-item is narrowest. unsure.
- `within_band_from`/`split` docs (`:1050–1075`, `:982–1000`): the argument is checkable against the code. The convex claim names each set, and the Lipschitz arm states its inequality. The docs do not say that every set must be of the trimmed face. That is the property the carrier mutant broke, and nothing pins it. likely.

## Spec deviations
- Reported: the ask is unwired; three blockers filed or noted; the stall stop added; two rows' reasons change only with the wiring.
- Unreported: the stall does not catch the owed pyramid budget rests (MINOR-6). The body's no_stall and "Removed" statements (NOTE).

## Rubric
- Idiom and structure 3: the reading is clean and small; a copied builder and instrumentation sit in production types.
- Test quality 2: the rest half is unasserted, the soundness rows have 5% slack, and 5 of my 7 mutant cases survive.
- Doc and comment honesty 3: the site argument is good; stale citations, a false row comment, and two body claims are off.

## Executed vs read
- Executed: the head build (gate profile, opt 1); the probe build with env-switched mutants; the topo lib fast set ×9 (baseline + 8 mutants); 34 + 18 slow rows with the stall logger; the slow slit row ×3 (head, observe, no_stall); the measurement at f64/Interval; 6 rows timed alone.
- Read only: the reverted wiring (to check the body), DESIGN `[topology.tiers]`, PR 9619 body and comments, the work items.
- Not run: sweep, the far-corner rows, EMBEDCORNER; hosted CI not checked.
- Wall clock: about 55 min (16:33–17:28Z).
