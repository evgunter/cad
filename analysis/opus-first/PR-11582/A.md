# Review of PR 11582 at 89ed7a2ae88 against e929596f3d2

**Verdict: APPROVE-WITH-FIXES.** No wrong body found and no loss against base found. No MAJOR. The fixes are test coverage (the gathering over several face pairs and the guard's refusal are pinned by unit rows only; the seven sweep rows pass with the gathering switched off) and corrections to the PR body (its time figure, its refusal table, poses its table does not define).

## What I read and what I ran

Read: the whole diff (25 files); the PR body; the module docs of `section_table.rs` and `spline_known.rs`; geom-brep README C3–C5; the DESIGN clauses the diff cites; `reviewer-style-lane.md`, `implementer-discipline.md`. Of the tracker, only the diff of `two-crossing-lofts-refuse-every-boolean.md`. No commit messages, no blame text. I came upon nothing of the other reader (no sessions, branches, scratch files or comments looked for or seen). Nothing pushed, nothing written to GitHub; my probes are `crates/sweep/tests/rev_probe.rs` plus one `mod` line in `tests/all.rs`, local only.

Ran (dev profile, target dirs outside the repo):
- My probe file: 32 poses and 4 chains of lofts, each with a volume I integrate from the lofts' own definitions (columns in a frame turned off every axis; good to about 1e-3 absolute). Per pose: A∪B, B∪A, A∩B, B∩A, A∖B, B∖A; per body: `mass_properties`, `validate_geometric`, tessellate + closed-mesh check, 40 `point_in_solid` reads against the definition. Head at ε 1e-9: all of it. Head at 1e-6 and 1.37e-12: six poses (square rod, cylinders, twist, ends inside, corner through, all walls bent). Base at 1e-9: only the five shared-side/stacked poses.
- Author's rows on head: topo `spline_known::`, `section_table::`, `section_cert_spline_pair_rows::`, `glue::face_read_rows` 35/35; the seven sweep rows 7/7 at 1e-9 (in my mutant tree with mutants off).
- Base against head on existing rows: sweep's fast rows named loft/spline/skin/barrel/nurbs, 171/171 both; of 273 slow loft/spline Boolean rows, the first 55 before my 1700 s limit cut both runs (the census row was cut by my limit on both, not a result).
- Seven mutants against the 35 topo rows; four of them against the seven sweep rows.

Not run: geom-brep's own rows, clippy, doc gate, `run-gates.sh`, release times, the author's three stood-down rows at the other two ε (they return at once there), base on the crossing poses (I took the body's word that base refuses them).

## Findings

**MINOR 1 — the seven sweep rows do not pin the gathering, the door's answer or the landings.** DEMONSTRATED, sure. `crates/sweep/tests/two_crossing_lofts_build.rs` (all rows) against `crates/topo/src/boolean/section_table.rs:430-460, 493-520`. With `hold_splines` skipping `add_shared` for the first face pair of each wall pair, the seven rows pass 7/7; with the door answering `Clear` instead of `Stands`, 7/7; with `hold_landings` returning at once, 7/7. Their poses share no row, corner or stand, so `Known` is empty in every one. What they pin is "the table holds a spline pair and the join reads it". The body's first rule ("what two walls share is a fact of the walls") is held only by topo unit rows.

**MINOR 2 — no row asserts `KnownRowUncertified` out of a whole operation.** DEMONSTRATED for the accessor, BY INSPECTION for the guard line; likely. `ops.rs:3288` is the only reader of `SectionTable::uncertified` (`section_table.rs:591`). A mutant making the accessor answer `None` reds only `a_row_that_does_not_certify_refuses_its_own_face_pair` and `what_the_door_decides_of_two_walls_stays_on_its_record`, both of which call the accessor directly. Deleting the read at 3288 would leave the accessor right and, as far as I can see, every row green; the pair would then be read with that row missing, which the module doc at `spline_known.rs:26` says never happens.

**MINOR 3 — the body's time figure does not describe what a user meets.** DEMONSTRATED, sure on the numbers, unsure on how much is my load. Body: "up to 11.4 s for one operation". Mine at 1e-9, three tests in parallel on this box: square rod 7.5–8.6 s; cylinders A∪B 41 s; barrels 26 s; cubic walls and two round barrels 66–71 s; one wall pierced twice 51–57 s; `(A∖B)∖C` 77–89 s. The author's own rows took 55–373 s per row here. I did not take an unloaded timing, so the ratio to 11.4 s is not established; the body itself says three rows take 48–62 s each.

**MINOR 4 — refusals not in the body's table**, all typed, none a wrong body. DEMONSTRATED, sure.
- Two lofted cylinders of radius 1 and 1 − 1e-5, axes meeting at right angles: every operation `Escalated(AskedReading{decision: Coincidence(Section, Moot)..})` after 231–278 s. Equal radii refuse `SplineCrossingUnsettled{Floor}` in 0.1–1.4 s.
- A result met with its own tool: `(A∖B)∪(A∩B)` either order `Join(SectionLoopUndecided)` after 80–119 s; `(A∖B)∖B` `CurvedBooleanUnsupported{kind: Nurbs}`; `(A∖B)∪B`, `(A∪B)∖B`, `(A∪B)∩A` `EdgeCarrierUnsupported{site: GermFrame}`; with cylinders, `Escalated(Coincidence(SectorSide..))`.
- A loft and its own copy: `ShellWitnessExhausted` after 70–83 s (base: the same name, 67 s).
I did not find tracker rows for the first two by file name; unsure whether they are filed under other names.

**NOTE 5 — `one_run` reads two runs with the same two end points as one.** BY INSPECTION, likely. `spline_known.rs:555`. It compares 3-D ends only, either way round. Base applied it to B's edges; head applies it among A's own rows and across face pairs. Two complementary arcs of a closed side with common ends would be read as one, and one row not handed in. That leads to a refusal later, not a wrong body, as far as I can follow; I built no closed-wall fixture for it.

**NOTE 6 — "the order of asking decides nothing" is true of the set of rows and not of everything kept.** BY INSPECTION, likely. `spline_known.rs:190-345`. Which image of the other wall is kept for a row, and which refusal is kept when two face pairs fail, are first-found. The row `corners_on_a_side_are_held_once_whatever_order_they_are_asked_in` and the sort rows pin the lists; nothing pins the kept image. Operand order in my runs: counts equal in both orders in every pose, volumes within 5.1e-7.

**NOTE 7 — `hold_landings`' early-read check looks unreached in production.** BY INSPECTION, likely. `section_table.rs:506`, called at `mod.rs:9264`. I found no reader of a spline pair's section between the door and that call (`node::bisectors` reaches the table in the sweep, for cylinder walls only). Its row makes the early read by calling `table.held` itself. The check also fires for every spline pair when any landing exists, on whatever face.

**NOTE 8 — `sweep_traces_with_pad` builds the table and never calls `hold_landings`.** BY INSPECTION, sure. `mod.rs:8861-8886`. A testing door, so a pose with a corner on a side reads a section there that the real door would not.

**NOTE 9 — a pose "turned off the axes" builds here.** DEMONSTRATED, sure. The square rod and the crossing cylinders, both operands turned by one rotation off every axis: all six operations build with the same volumes and counts as on the axes (9.1851465 / 1.3748535 / 6.6251465 / 1.1851465; 14.9486789 / 2.1415881 / 10.4247855 / 2.3823054). The body's table row "a pair turned off the axes: the search runs out of cells" is then about some poses, not all; the body does not say which.

## Deviations from the body

- Time (MINOR 3): not reported.
- Unlisted refusals (MINOR 4): not reported.
- The table's "two barrels", "walls of unlike degree", "rod through a corner" and "the report's pose 1/4/5/6" are not defined in the PR, so those rows of the table cannot be checked. My barrels (the test row's pose) give A∪B 9.0936931 (13/33/22), not the table's 11.978; that is another pose, not a contradiction. Not reported as such.
- Three rows assert at 1e-9 only: reported.
- "Still running" list at the foot: reported as open.

## The ten questions

1. **Wrong body: none found.** 243 bodies at 1e-9 (operands included), 48 at each other ε: all `validate_geometric` clean, mesh closed, 40/40 points right, volume within my integral's 1e-3 (worst +2.1e-3 on a chain with round walls, where my integral is biased low), and the kernel's sums inside its pads: |A∪B|+|A∩B|−|A|−|B| at most 1.1e-5 against pads 1.7e-5 (notched pose), exact to 1e-15 on flat-walled poses. The body's square-rod and cylinder rows reproduce to the last digit printed, counts included. Volumes at 1e-6 and 1.37e-12 equal those at 1e-9 to 1e-7 (cylinders A∪B 14.9486789 at all three). Chains agree with each other: 6.1195192 + 0.5056273 = 6.6251465; 6.2899106 + 0.1392961 = 6.4292067 against 6.4292070.
2. **Several faces per wall:** holds by inspection, and in unit rows; mutants `first_only`/`skip_first` are caught only by the refusal row and the record row, not by any row that reads the gathered rows (MINOR 1). Faces-turned variants of the square rod and cylinders give the same bodies.
3. **Carrier-less row components:** by inspection every reader I traced either skips `Unminted(RowRegion)` or refuses by name; `builds()` includes the arm. Not exercised end to end: the poses that share a side refuse earlier (`GermSectionUnbuilt{Pinched Boundary}`, `SplineCrossingUnsettled{Floor}`), same names as base.
4. **Uncertified row refuses its own face pair:** the map is keyed by face pair and the unit row holds it; the guard-side read is unpinned (MINOR 2).
5. **Order / reads before `hold_landings`:** row set order-independent by inspection and by the sort mutant (reds `corners_on_a_side_are_listed_where_they_stand_in_either_order` and `rows_handed_in_are_listed_where_they_lie_in_either_order`); NOTE 6 and 7 for the rest. No `JoinDesync` in any run.
6. **Record at the door:** `Stands` or `Unread`, never `Clear`, by inspection; the `door_clear` mutant reds `what_the_door_decides_of_two_walls_stays_on_its_record` only.
7. **`pair_limbs` single call:** by inspection the same limbs, closures and pcurves are certified as by the two former calls, so pass/fail is equal and only the record and the kept refusal differ. Likely; geom-brep rows not run.
8. **Loss and cost against base:** none found. 171 fast rows equal, summed 35.4 s head against 40.4 s base; 55 slow rows equal, 4155 s against 4211 s summed over the common rows; the five shared-side poses give the same answers and refusal names on both.
9. **Refusals in the body:** rims on a common plane, a shared edge, a corner on or under a rim: `GermSectionUnbuilt`, `PairTangency::Boundary`, as listed. Stacked turned: `CurvedPairUnsupported` / `FallbackExtentUnsupported`, as listed. Unlisted ones in MINOR 4; the off-axes row in NOTE 9.
10. **Mutants:** against the 35 topo rows, each of seven reds one or two rows (named above; `no_landings` and `read_before_ok` red `corners_on_a_side_are_held_once_whatever_order_they_are_asked_in`). Against the seven sweep rows, `skip_first`, `door_clear`, `no_landings`: 7/7 green each (`first_only` still running when this was sent). "7/7 at three ε" is true only in that three rows say nothing at two of them; my own poses of those kinds (cubic walls, corner through) do build at 1e-6 and 1.37e-12.

## Ratings

- Idiom and structure: 3. The table is the one home for what two walls share, but `spline_known::shared` stays as a second path for the unheld arm and `SplineSettled` is still threaded to sites that no longer read it.
- Test quality: 3. Unit rows are sharp (every planted mutant reds a named row); the end-to-end rows cover only the empty-`Known` case and three stand down at two ε.
- Honesty of docs and comments: 3. The rules are stated plainly and mostly hold; the time figure, the undefined poses and "decides nothing" overstate.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **(matters most) Q3, `two_crossing_lofts_build.rs:298-307`.** `asked_here` stands a row down for cost. `test-utils/src/vacuity.rs:75` says a stand-down is for a mode unreachable in this configuration, never for one that did not come up. These rows can build at the other ε (mine did), so this is a use the helper's doc rules out. Probably one of several cost stand-downs in sweep's slow rows. Sure.
- **(matters most) Q3, the seven sweep rows.** They cannot go red on the gathering, the door's answer or the landings (MINOR 1). The row that could would share a side and cross elsewhere, which refuses today. Sure.
- **Q1, `spline_known.rs` `shared` beside `add_shared`/`add_stands`, called at `ops.rs:3327`.** Two entries to the same finding of rows, one per face pair for the unheld arm and one gathered. They share the inner functions, but the unheld arm is a second spelling of what the pair shares. Likely.
- **Q1, `section_table.rs:430` and `glue.rs:701`.** The door's `one_carrier` list and the guard's coincident list both come from `verified.one_carrier`; I checked they are the same set. Nothing in the types says so. Likely.
- **Q2, `section_table.rs:425-429` and `spline_known.rs:26`.** "never a row left out" is an invariant held by one early return at `ops.rs:3288` that no row pins. Likely.
- **Q2, `section_table.rs:493-520`.** The comment on `hold_landings` says it runs before any reader of the pair; that is kept by call order in `mod.rs:9217-9264` and checked by `is_taken`, which no production path reaches as far as I found. Likely.
- **Q4, `ops.rs` guard arms that take `SplineSettled`.** Only the `None` arm reads it now. Prose near those parameters still speaks as if the guard finds the rows. Unsure; I did not sweep every doc line.
- **Q5, body and module doc: "the order of asking decides nothing".** See NOTE 6. Likely.
- **Q6, body "Time".** A measured claim (11.4 s) with nothing that takes it again, and a promise of a P1 row "over about 5 s" that I did not find filed. Likely.
- **Q6, body "walls that share a whole bottom side and cross above: not traced".** A disclosed gap with no row. Sure that it is disclosed, unsure whether a row exists under another name.
- **Q7, `spline_known.rs:555` `one_run`.** Identity of a run by its two end points is a convention where the edge key or the side and parameter span are at hand. Likely.
- **Q7, `Shared.faces: Vec<(FaceKey, FaceKey)>` beside `uncertified: BTreeMap<(FaceKey, FaceKey), _>` (`section_table.rs`).** Two collections over the same key, one a list that can hold a pair twice. Unsure.
- **Q8.** `mod.rs` is past 14 000 lines and gained another door-side call; `hold_landings` is called from one of the Boolean entries and not from the testing door (NOTE 8). Likely.

## Not covered

Closed (periodic) walls sharing a side; poses that actually hand in a row and then build (none exists yet that I found); geom-brep rows and the `pair_limbs` change under test; release timings and an unloaded dev timing; base on crossing poses; 218 of the 273 slow rows; clippy, doc gate, `run-gates.sh`, `work.py lint`; the tracker files other than the one named. My tree is kept at `/tmp/claude-0/s/715472764307/scratchpad` (worktrees `base`, `mut`; outputs `head-1e-9.txt`, `head2-1e-9.txt`, `head-1e-6.txt`, `head-least.txt`, `base-1e-9.txt`).
