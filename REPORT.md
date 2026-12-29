# Review H of PR 12078 (head c5dc79e929)

## Verdict: APPROVE-WITH-FIXES

I found no wrong volume, no lost body and no missed crossing. The fixes are to what the PR claims and records: the hex nut shells only when a corner of its hexagon stands at the cone's seam, and the false `OffsetsCross` that the PR says is gone is still there on slimmer cones. No finding is a code error that should block the merge.

Start 04:29:47 UTC, end 07:09 UTC, 2026-12-29.

## MAJOR

None.

## MINOR (the first three matter most)

**M1. A chamfered hex nut shells only in the test's own orientation.** `offset_axial::solve_corner`, the arm for a line profile beside one plane. DEMONSTRATED, sure.
- I took the PR's nut sizes and turned the hexagon against the blank's seam. At 0° it shells (0.38813696 against 0.38813698 at t = 0.03). At 0.001°, 5°, 15° and 29.9° it refuses at every t tried (0.01, 0.03, 0.08; also 0.05 at ε = 1e-6 and 1.37e-12, except that the 0.001° nut does not build at 1e-6).
- The refusal: "a corner where 2 moved surfaces meet has no offset point: a line profile and a plane parallel to the axis meet here off the axis". Chamfered nuts of 4, 5 and 8 sides refuse the same way.
- Cause: when no hexagon corner stands at the seam, the seam ends in the middle of a flat's hyperbola (14 vertices, not 13). That corner has one cone and one flat. The PR adds the arm for two flats only. `nut_operands` puts a hexagon corner at the seam.
- The general door moves every turned nut in correctly (gap at most 1.1e-7).
- A shell of any single cut parallel to the axis through a whole cone also refuses here (one flat, a slab, or two flats meeting at a corner, on four cones), as it does on the base. On frustums the same cuts build.
- The PR body says "A chamfered hex nut also shells now", its "What still refuses" omits this, and `a-chamfered-hex-nut-refuses-to-shell…` is closed. No open row that I found covers it. The refusal is typed and true.

**M2. A reflex wedge of a whole cone is still refused with the false `OffsetsCross`.** `shell::walls_cross`. DEMONSTRATED, sure.
- The PR says "A three-quarter wedge was refused as `OffsetsCross` at every ε, which is false. It now refuses as undecided."
- That holds for the one body pinned (r 1/16, h 1/8). At r 0.2, h 1, t 0.012, turns of 270° and 330° refuse `OffsetsCross`, either way up, at ε = 1e-9, 1e-6 and 1.37e-12. So does r 1/16, h 1/8 at 330°, and a cone of r 0.2, h 1 with a quarter bitten out past its axis, at every t from 0.0002 to 0.016.
- The cavities are sound: with the gate switched off, all 88 bodies of the family build, and their volumes agree with my oracle.
- The other way round, 270° and 330° wedges of r 1, h 1 and r 1, h 0.25 build with the right volume at 1e-9. So "a three-quarter wedge of a whole cone" is not the class that refuses.
- The row `an-arc-that-comes-slantwise…` explains it: the arc runs `10ε·cot θ` beyond the joint. For a slimmer cone that passes the band and becomes a decided crossing. The row's title and text say only "undecided", so it understates the defect: the user is told that the cavity would cross itself.

**M3. The offset doors now return `Ok` with a body that cannot be finished, where they refused before.** `replace_face_offset` and `offset_charts_together`. DEMONSTRATED, sure.
- *Outward (claim 5).* `offset_charts_together`, every chart outward, on a wedge of a whole cone: `Ok` for all 20 wedge bodies of up to 180° that I ran (four cones, one of them tip down, and two bicones), and `finish` then refuses `ChartSingularityNotAVertex { point: Apex, lies: Interior }`. The base refused each with `TogetherEdgeDisagreement`. The moved apex stands inside the cone's face, where the corner used to be. The same happens inward on a wedge-shaped pit or void.
- *Per-chart.* Moving a cut past the axis of a whole cone, so that the apex enters the face, does it too: 28 of 400 random moves at seed 2, 8 of 120 at seed 1, 18 of 300 at seed 5. The base refused every one.
- `replace_face_offset` promises tier 2 only, and `topo::shell` catches it and says why, so nothing false leaves an at-rest door. It is a new outcome of both public doors, and neither the PR nor a row mentions it.

**M4. The gate's change has no row that shows a sound body building at ε = 1e-9.** DEMONSTRATED, sure.
- I ran the PR's rows (37 tests) with one mutant at a time. The old whole-edge speed, the old stop, no gate at all, no pieces kept, and half the true speed each turn the same single row red at 1e-9: `a_reflex_wedge_of_the_whole_cone_is_undecided_at_its_apex_corner`. That row pins a refusal which the PR calls a defect, so whoever fixes the defect removes the guard.
- At 1.37e-12 the old speed also reddens `a_whole_cones_wedge_hollows…`. The old stop reddens nothing there.
- My wedge family has bodies that would do. With the old stop, 270° and 330° at r 1, h 1 and 200° at r 0.2, h 1 refuse. With the old speed, 36 of the 80 that build refuse.

**M5. The gate's extra cost is avoidable.** `ArcPiece::split`. DEMONSTRATED, sure.
- `speed_sup_between` reads whole knot spans, so re-reading it inside one span returns what the parent had. Reading again only where a knot lies strictly inside the parent gave identical results on 4,000 random spline sides, on the 88 wedges and on the PR's 37 rows.
- Time over the 4,000 cuts: 7.84 s as written, 5.64 s with that test, 5.61 s with the old whole-edge speed (single runs). All of the added cost per halving goes away.

**M6. `section_near` changed for STEP import, and the PR does not say so.** BY-INSPECTION for the route, DEMONSTRATED for the results; likely.
- `section_of`'s new arm also serves the public `section_near`, so it now returns an arc for a plane and cone where it returned `Err(OpenConic)`.
- In `step-import/src/build.rs:2330`, the `Err(OpenConic)` arm of `plane_section` is then not reached. It built the arc between the printed ends and trimmed the print to it. Its comment ("the plane is cut once more for it") is stale, and so is `section_near`'s doc, which says a section read off its components is the caller's to carry.
- I saw no change in outcome: base and head refuse the same 13 of 500 random cut cones and the same 31 of my bodies at import, and the bodies that read back have the same volumes.

**M7. Other refusals of sound moves that "What still refuses" leaves out.** DEMONSTRATED, sure.
- `BranchesPart`, on shallow cones moved inward: r 1, h 0.25, the part past x = 0.1 kept, general door at t = 0.03. The moved apex drops by 0.12, and the old edge's quarter points fall on both sides of the two nappes.
- `MovedEdgeOffRegion`, on steep cones moved outward: r 0.2, h 1, the part past x = 0.02 kept, t = 0.002.
- "tangent at the old edge … slides without bound": a cut near the parabola's tilt, `whole/para+`, t = 0.08.
- All are typed, and the base refused these bodies too.

## NOTE

- **N1.** `at_its_apex`'s factor for the chart's axis against the frame's (`up.select_le_zero`) is untested. Replacing it with +1 leaves every row green and changes none of my bodies. A revolve always gives the same axis, so "run each way up" does not reach it. DEMONSTRATED.
- **N2.** `doors-that-read-the-plane-cone-section…` stays `dispatched` at P1, though the PR calls this the last of its four doors.
- **N3.** The three new or kept gaps at P2 look right as verb breadth. I would put M2's row higher if it stays a false statement to the user. Opinion.
- **N4.** `flat/bitepast` read back from STEP refuses at t = 0.03 (shell, general and axial), where the native body builds. The axial door picks the branch by the old edge's middle, and the two carriers have different middles. One random move of 390 also refuses only after STEP, and one builds only after STEP. DEMONSTRATED.
- **N5.** `inside_its_reading` and the corner solve do not test whether the moved face runs into a face that the edge never touched. A cut moved past a cap plane builds the solid its own faces bound, as ellipses already did on the base. That is the door's meaning, not a defect, and I mention it because it looks like a wrong volume at first.

## The 13 claims

1. **Right branch and arc: held.** 1,320 random moves of one cut face over seven cones: tilts from 1e-7 either side of the parabola, up to parallel, near and across the axis, large and small. No wrong body. Every volume matches the oracle, or, where the target loses or gains a face, the solid bounded by the start body's own faces (checked by a second integral on all 21 such cases, to 5e-8). One correction to the brief: an offset keeps a plane's tilt, so no move turns an ellipse into a hyperbola.
2. **Unread way passed over: held.** Same runs, and by reading `continuing_at`: the candidate stays in the list and refuses only as the nearest.
3. **Re-minted arc: held.** The general door on nuts of 4, 5, 6 and 8 sides at five turns, bitten cones and two-cap wedges; volumes agree.
4. **`cap_pair_corner` for every wall profile: held** for lines and circles, on nuts, wedges, bicones and re-entrant bites. M1 is the corner beside it.
5. **Corner at the tip: held inward, either way up, 30° to 200°, and through the gate-off runs to 330°. Fell outward** in the sense of M3: the corner is placed, and the body cannot be finished.
6. **Gate misses nothing: held.** 24,000 random sides (degrees 1–3, weights over two decades, a fast end and a slow one) at three ε against a dense walk: no stretch missed inside an interval, only ends out by about 1e-7, which is the walk's own chord error. The nut's crossing threshold is read rightly from t* − 3e-8 to t* + 1e-8. Halving to the zero width is right, and is needed (M4). Not covered: the speed is a rounded f64 value, not a proven bound, as before.
7. **Cost: fell.** It can be less (M5).
8. **Nothing lost: held.** Base against head on 1,000 bodies and doors native, about 500 through STEP, and 1,197 random moves (377 of them through STEP): none that built on the base refuses now, and no volume changed.
9. **Refusals: fell.** M2 (a false statement remains) and M1, M7 (kinds not listed). The arc's own cause does come through.
10. **Volumes: held.** 840 of the 1,980 lines of my native family are agreements on volume. The oracle integrates disc slices and shares no code with the kernel. The 16 lines that disagreed come from large outward moves, where my oracle cuts the solid short or drops a corner that the door keeps. I recomputed five of them, at least one of each kind, by another integral, and the kernel's value stood each time (for example 1.57322778 against 1.57322767).
11. **STEP bodies: held with exceptions** (N4): 260 build either way, 3 only natively. Several cone bodies, the nut among them, do not read back at all, the same on the base.
12. **Rows go red: held for claim 5** (three of four mutants, N1 the fourth), **weak for claim 6** (M4).
13. **Readers of `SectionVerdict`: held in outcome, with a stale reader** (M6).

## Deviations

Reported: the stacking, the narrower `OpenConic`, the replaced rows, the known failure `a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge` (I see it too). Silent: M1, M3, M6 and the untouched status in N2. Mis-stated: M2.

## Rubric

- **Idiom and structure: 4.** One pick rule for marched and conic components replaces two, and the arc is minted by the constructor that the split uses.
- **Test quality: 3.** Closed-form volumes are good; the gate rests on one row that pins a refusal, and the nut has one orientation.
- **Doc and comment honesty: 3.** Careful on measurements, but the nut and reflex-wedge sentences claim more than holds.

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q6, Q7. The ones that matter most are marked ★.

- ★ **Q3, `sf2b_r2_probes.rs`, `a_reflex_wedge_of_the_whole_cone_is_undecided_at_its_apex_corner`.** The only guard of the gate's change at the default ε is a row that must be deleted when its defect is fixed (M4). Class: a pinned refusal carrying the proof of an unrelated improvement. Sure.
- ★ **Q5, `cone_join_lane.rs`, `a_chamfered_hex_nut_shells`.** The name and doc state the general fact, and the body tests the one orientation where the seam meets a hexagon corner. The fixture does not say that the alignment matters. Class: a fixture's coincidence read as the rule. Sure.
- ★ **Q4, `step-import/src/build.rs:2328`.** "The verdict names the conic and does not hand it over, so the plane is cut once more" was true until this PR. `section_near`'s doc in `offset_derive.rs:1918` has the same trouble. Class: a verdict narrowed without a visit to each reader. Likely.
- **Q3, `germ_cone_doors.rs:450`.** `a_cap_through_the_apex_moved_off_it_refuses_at_the_corner` asserts only that the error is not `EdgeSection`, so any other refusal passes, including one that never reaches the corner. "Untouched" is read as no spline edges, where the row it replaces compared the whole body. Sure.
- **Q1, `shell.rs:5975` beside `geom::carrier_speed::ProvedSpeed::sup_between`.** The split re-reads the speed from the carrier at each halving, while the crate has a held per-span table that answers the same question. They are two routes to one number, and the slower is in the inner loop. Likely.
- **Q7, `pair_section.rs:2809`.** `silent` names the closure that keeps the components which are *not* refused arcs, and it is used as a `filter`. I had to read the comment twice to see which way it goes. Sure, small.
- **Q5, `offset_axial.rs:1901`, `at_its_apex`.** The name reads as a yes/no question, and the function returns a side as ±1 or `None`. The doc is right. Sure, small.
- **Q6.** The disclosed narrowing of `OpenConic` is an improvement: the verdict now means one thing.

## What ran, and what did not

- **Ran** on this machine: a probe in `crates/step-import/probes/r12078.rs`, built at base, head and with switchable mutants; `sweep`'s test binary with the same mutants at ε = 1e-9 (37 rows), and 5 rows at 1.37e-12 and 1e-6.
- **Did not run:** `topo`'s unit tests. Their build was killed for memory at 13.6 GB, so I measured the gate from inside the library instead, and mutants were not tried against `speed_fuzz` or `a_piece_crossing_answers…`. My probe.yml runs never left the queue in two hours; I cancelled them.
- **Not reached:** scalars other than f64, and drafts (the gate's other caller).
- **Glimpsed by accident:** a `grep` over `docs/` printed one cut-off line each of `docs/DUAL-REVIEW-LOG.md` (about PR 6466) and `docs/DESIGN-FORK-LOG.md`. Neither concerns this PR. A slot listing also showed the name of another agent's scratch directory; I opened nothing in it.
- The branch holds the probe, the mutants and a changed probe.yml. It is not for merging.

## Tokens

Summed from my own transcript, each message id once (87 messages), up to the commit of this report: input 174, output 105978, cache write 2155085, cache read 18035699.
