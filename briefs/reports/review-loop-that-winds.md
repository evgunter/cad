# Review: a loop that winds bounds no region

Under review: `scalar/an-open-loop-bounds-no-chart-region` at `ec9d4ffbad2`, base `9b3929cc23f`.
My rows and probes: `scalar/review-loop-that-winds` at `7d78f06379e`, pushed. It carries instrumentation in `chart_region.rs` and is not for a merge. The main file is `crates/sweep/tests/loop_winds_review.rs`.

## Verdict: APPROVE-WITH-FIXES

The guard does what it is for: in every table I built, no wrong `Empty` comes from a loop that winds. Finding 1 is a wrong answer that is still at the frozen head and on main. This change did not make it and does not touch it, so it need not hold this branch, but it needs its own P0 row now. The fixes I ask for here are 2, 3 and 4.

## Findings

**1. MAJOR · DEMONSTRATED · sure. Not made by this branch; still at the head and on main.** Both doors say `Empty` for faces that share an area, on a cone, a sphere and a torus.
- **Cause.** `seam_gate` (`crates/topo/src/chart_region.rs:3397`) returns `Ok(())` for every surface but a cylinder. Its comment (:3404) says "other kinds refused at the arm gate", but `certified_arms` now gives those kinds positive arms. Two closed loops lifted on different branches are then compared as they stand.
- **Main.** `chart_region.rs` does not differ between the base and the origin/main I fetched last (`3ce352c898`).
- **Table 1.** Same-plane cuts of a wall, every ordered pair of trims, shared cells known by construction:

| wall | pairs sharing an area | read `Empty` |
| --- | --- | --- |
| cylinder, with a seam | 5265 | 0 |
| cone, with a seam | 5265 | 792 |
| torus, one belly wall | 5265 | 516 |
| sphere zone, with a seam | 5265 | 388 |
| whole torus (67 trims) | 4193 | 144 |
| ball with its poles (74 trims) | 5116 | 88 |
| cone to its apex (74 trims) | 5116 | 96 |
| cone band with no seam | not kept | 114 |
| drum with no seam | not kept | 0 |

- No table has a wrong `PositiveArea`.
- I sent you the cone and the sphere earlier. The torus rows, the ball and the apex cone are new.
- Reproduce: the `a_`, `a2_`, `a3_`, `a4_` and `b_` rows of my file. They are red by design.

**2. MINOR · BY-INSPECTION for the text, DEMONSTRATED for the change of variant · sure.** The branch does half of an open row and leaves the text of the other half untrue.
- `work/standing/chart-region-short-loop-mixes-a-periodic-wrap-with-a-collapsed-loop.md` asks for this split: the wrap becomes a limit beside `SeamBranch`, the collapse stays an abort. The branch does the first part and does not cite the row.
- A level rim of one or two edges that winds used to read `ShortLoop`, which is `Err(Aborts)`. It now reads `LoopWinds`, which is `Ok(Refusal::Limit)`.
- Three places still give the wrap to `ShortLoop`: its own doc (`chart_region.rs:417-420`), the `refusal()` doc (:581-582), and the `NOT_SPLIT` entry at `crates/topo/src/finish.rs:3390`.
- The standing changes what a caller does. `ends_the_question` (`crates/topo/src/census.rs:2275`) no longer stops there, so later readings are asked. The branch's work row does not say so.
- I found no harm in it: in my 52 one-record poses that read `LoopWinds`, the census gave `CensusUnsupported` for the pair each time.

**3. MINOR · DEMONSTRATED · sure.** Two mutants of the guard are green on both of the branch's rows.
- **Only a cylinder is guarded:** green. On the cone band with no seam (offset cuts) this gives 530 wrong `Empty` where the head gives 266. No row pins the guard on any wall but a cylinder.
- **The guard after the short-loop and zero-area checks:** green. It turns 3293 of the drum's 7298 `LoopWinds` back into `ShortLoop`. No row pins a level rim, which is the change of standing in finding 2.
- **Only outer loops are guarded:** green, but no table of mine differs under it either, so it may be equivalent on these bodies.

**4. MINOR · DEMONSTRATED · sure.** The work row's "What it reached" leaves out a silent reader.
- With the guard off, the census's one-record arm (`one_record_overlap`, `census.rs:9856`) said nothing of a true contact in 3 of 90 drum poses and 9 of 90 cone-band poses. It takes `Ok(Empty)` as final.
- With the guard on: 0 drum poses and 2 cone poses. Those 2 are finding 1.
- Every one of these bodies still refused, by `CensusUndecidable` on faces nearby, so the row's conclusion stands. What saved it was a neighbouring face and not this reader.

**5. NOTE · DEMONSTRATED · sure.** Some right answers are lost. With offset cuts (65 × 65 trims, both orders), 16 pairs on the drum and 20 on the cone band read a true `PositiveArea` with the guard off and refuse now. They were right by the luck of an open loop's polygon, so refusing is the better answer. The PR body should say it, since "nothing read rightly refuses now" is not true of every body.

**6. NOTE · DEMONSTRATED · sure.** The widened `offc_r1` row has nothing to do with this change. The base's copy of that row, without the allowance, is red with the guard on and with it off, by `SplineSideUnread { why: Unlifted }` on the cap. #10970 (check 6) is in the base and is the likely cause (`likely`; I did not build the tree before it). `offc_r1_probes.rs` has no commit on main since the base, so that row should be red there too. The PR body should name it as a repair of main.

## Claims

1. **No wrong `Empty`, `TouchingBoundary` or area is left: FALSIFIED as worded, by finding 1. Held for loops that wind.** By route:
   - *WorldCarrier with no lift:* reached only by planar pairs, and a plane chart has no period. By inspection.
   - *`lift_of_halves` answering `None`:* each half then finds no row and refuses `MissingCache`, or is derived on a plane. `Lift::read` always states a winding (`crates/topo/src/pcurves/lift.rs:845`), so `winding() == None` does not reach the guard. By inspection.
   - *Two-period surfaces:* the whole torus gives the same table with the guard on and off. Its wrong answers are finding 1. No torus loop that winds was built.
   - *Pole and apex loops:* the ball and the apex cone also give the same tables on and off. The pairs that touch a pole or the apex read `ArmUnbounded` or `ShortLoop`, never `LoopWinds`.
   - *Two closed loops across the branch:* `SeamBranch` is said on the cylinder only.
   - *Offset cuts:* drum 54 wrong before, 0 now. Rod in two halves 0 and 0. Cone band 530 before, 266 now, and the 266 are finding 1.
   - *A closed spline wall:* not settled. My probe did not finish in 115 s.
2. **Nothing read rightly refuses now: HELD over the fast sets, FALSIFIED on built bodies (finding 5).**
   - `topo`: 3683 door answers logged, none is `LoopWinds`.
   - `sweep`: 483 logged, 3 are `LoopWinds`, all in the branch's own rows, all a wrong `Empty` before.
3. **What each reader does with the refusal: HELD.** By inspection, `finish.rs` and `confirm_only.rs` list it beside `SeamBranch`, `confirm_only` gives `NotConfirmed`, and no arm I read takes it as "apart". The change from abort to limit is finding 2.
4. **No body passed a gate by it: HELD for what I tried.**
   - On the branch's stepped pair, with the guard on and off: the union builds as 1 solid, both cuts build, the intersection is empty, and none of the results carries a contact record. The answers are the same both ways.
   - Stated records on that pair refuse both ways.
   - One-record poses: 180 over the drum and the cone band. None that shares an area passes.
   - Not tried: mates, and contacts carried through an operation.
5. **The words: HELD for the walls that reach them,** a cylinder and a cone with no seam. "Runs round the surface" is true of both. A pole or apex loop would fit the words badly, but none reached the guard. A sphere zone, torus or spline wall with no seam was not tried.
6. **The rows: HELD in part.** With no guard both rows are red. With `is_zero` negated the pair row is red and the record row green. For the other mutants see finding 3. The widened `offc_r1` allowance names one variant on the stranded cap's own face, so another kind or another face still reds (by inspection).

## Style

Questions exercised: those on names and docs that say what is true, on one spelling for one question, and on whether a row's text matches what it shows. I did not go through all of Q1–Q8 one by one.

- **S1, matters most. `chart_region.rs:3404`** · sure. The comment "other kinds refused at the arm gate" is false, and it hid finding 1. The class is a comment that names another gate as the reason for doing nothing, with no row that holds that gate to it.
- **S2, matters most. `chart_region.rs:417`, `:581`, `finish.rs:3390`** · sure. This is the text of finding 2. A new variant took cases from an old one, and the old one's description was not read again.
- **S3. `chart_region.rs:2989-2992`** · likely. The guard asks `winding().is_some_and(|w| !w.is_zero())`. `Lift::closes_in_chart()` (`lift.rs:412`) already spells that question, and other readers use it (`crates/topo/src/clearance.rs:7205`). The two differ only for an open run, which `Lift::read` never gives.
- **S4. `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`, doc of the pair row** · sure. It says the two pairs would read `Empty`, `TouchingBoundary` or `SeamBranch` "by where the steps stand". Both read `Empty` with the guard off. The other two answers come from bodies that the row does not hold.

## What I executed

- The probe tables above, with a switch for each mutant.
- The branch's two rows under no guard and under each mutant.
- `topo` fast set: 6636 passed, 0 failed, 151 ignored.
- `sweep` fast set: 3127 of 5203 tests; 3007 passed, 4 failed, the rest ignored.
  - `offd_r1_probes::the_curved_fit_reaches_the_floor` fails by sharing a process with other rows. It passed in one of two reruns.
  - Three more fail alone too: `a_wall_row_read_in_band_takes_the_lane_a_miss_takes::a_seam_in_the_band_takes_its_general_image_at_f64` and its `_at_interval` twin, and `a_wall_seam_takes_the_column_it_lies_on::a_seam_inside_a_chart_a_hair_wider_takes_its_interior_column`. The first and the third also fail with the guard off. The `_at_interval` one was not run with it off. I did not look into the cause, nor run them on a clean base.

Not executed: the slow sets, hosted CI, other crates, mates, carried contacts, a sphere zone, torus or spline wall with no seam, and lint.

## Deviations

**Mine:**
- For claim 2 I did not build two trees. One instrumented build of the head logs, for each door call, the answer with the guard and the answer without it. That compares the same call directly, but it would miss a difference from the diff's other lines.
- I ran the test binaries directly in chunks of 60, not through nextest, so rows share a process.

**The branch's:**
- The `offc_r1` repair is outside the subject. It is better than leaving the row red, but owes a line in the PR body (finding 6).
- The `ShortLoop` split is undisclosed. It owes the text of finding 2, and the standing row owes an update or a close.
- The seam on a cone, sphere and torus owes a P0 row of its own (finding 1).

# Addendum to my report, on your message of 07:21 (it crossed the report)

**No body passes a gate by the seam gate's wrong `Empty`, in anything I tried. But `finish` refuses a true contact record as stale because of it, and the census is silent on the pair.** The verdict does not change. All of this ran on the frozen head `ec9d4ffbad2`; the mend is not in it. Probes: `scalar/review-loop-that-winds` at `7b27e08809f`.

## 1. `sweep_conformal_patches`: silent, and then caught · DEMONSTRATED · sure

A second reader hides the wrong answer in most bodies: a curved face near a face on another record refuses. So I built a body with no such face near, a whole ring torus in its matching cavity in a block, with every wall of both on one record and opposed senses. There are 432 poses: tube split in 2 or 3, split and seam positions varied, so both channels move. Which pairs share an area is read off each face's own arc of the tube.

- **390 of the 432 poses have at least one pair that shares an area and reads `Empty`.** The conformal arm says nothing of such a pair.
- **All 432 are still refused by `validate_pseudomanifold`**, and `record_at_rest` writes 0 records. What remains besides the touches is one `CensusUndecidable` between the two solids: "they touch at a curved face or edge, and the check cannot yet tell which side each is on".
- **That finding is the net.** It comes from arm 2 of the cross-solid backstop, and not from anything that read the pair. By inspection (`likely`), a shared patch always has a boundary, so a curved contact always brings it. Whoever builds that reading takes the net away, and these poses could then pass with a face contact missing. The P0 row should say so.
- Bare `finish` on the graft passes in all 432 poses, also where the door reads `PositiveArea`. It says nothing for or against this: with no records it does not run the cross-solid census.

Reproduce: `ring_in_its_cavity::h_ring`.

## 2. A `Contact` by hand: a true record is called stale · DEMONSTRATED · sure

In each of those 390 poses I stated the true face-face record of one misread pair and called `finish`. **All 390 refuse with `StaleContactDeclaration`**, which says the faces do not touch. This is the wrong refusal that the branch's own row describes for the drum, on a torus with ordinary seams.

## 3. The glue: no harm seen · DEMONSTRATED · sure

The union of the block and the ring that fills its cavity gave one solid of 6 faces, with no contact records, in 48 of 48 poses. By inspection the only caller of the region door that I found outside tests is the census. I did not measure the volumes. Reproduce: `h_glue`.

## 4. The torus in both channels

Section 1 covers it with the seam and the tube split both moved. The whole-torus table in the report (144 wrong of 4193) covers trims.

## 5. The closed spline wall: settled for plain cuts, no wrong answer · DEMONSTRATED · sure

This replaces "not settled" in claim 1. One barrel, cut at five pairs of generators, all 25 ordered pairs: the 20 with different cuts read `ChartDivergence` on every face pair, and the 5 with the same cuts read `NonPlanarTrim`. All are refusals. Windows and stepped rims on a spline wall were not tried. Reproduce: `b2_closed_spline_walls_cut_apart`.

## Still not tried

Mates, contacts carried through an operation, and a sphere zone, torus or spline wall with no seam at all.

For the mend: `h_ring`, and the `a_`, `a2_`, `a3_`, `a4_` and `b_` tables, are what I would run against it. The tables go green when no pair that shares an area reads `Empty`. `h_ring` only prints, so read its "wrong Empty" counts. I have nothing running and stop here.
