# Review B of PR 10486, head `f704d6d0c1`

**Verdict: APPROVE-WITH-FIXES.** The rule, the lever and the run reading held under everything I tried, and I found no wrong finished body. But claim 1 is false as written, claim 13 has a false premise in the P1 row, and claim 12 fails at most doors. The order gap (M1) is wider than reported and regresses ordinary bodies against the base, so I would not take the integration branch to main before it closes.

Tests: `lever/line-hinge-review-b` at `2c4d85c285`, 7 rows, green at ε = 1e-9, 1e-6 and 1e-12, clippy clean. An earlier exploratory commit is under it. I glimpsed nothing of the other review. Numbers are at ε = 1e-9, `f64`, unless said. "Base" is `f6b5e79ea0`, "meter" is `a899e87c35`.

## Findings

**M1 MAJOR. The order gap reaches ordinary sizes, a difference as well as unions, and bodies that the base builds.** `crates/topo/src/boolean/combine.rs`, `graft_solids_impl`. DEMONSTRATED (`the_operand_copied_second_refuses_its_own_tangent_join`; base and meter run with the same probe).
- Body: a leg `w` into an arc of radius `r`, the leg's end off by `k·ε` (what rounding a coordinate leaves), arc length `len`, extruded `depth`. `P` is that body, `far` touches its far wall, `over` lies across the join.
- `P∪far`, `P∪over`, `P∖over` and `P∩over` build, at rest, and their volumes add up.
- `far∪P`, `over∪P` **and `over∖P`** refuse `GraftRecertify` at `TangentParallel`, sample 1. The body, the README and the row speak only of unions; the row says "the profile less the block, and the two intersected, build", and nobody mentions the block less the profile.
- Smallest `k` that refuses, of 0.25, 0.5 and 0.95 tried:

| w, r, len, depth | from k |
|---|---|
| 0.05, 1, 0.05, 1 | 0.25 |
| 0.5, 20, 10, 5 | 0.25 |
| 1, 5, 3, 10 | 0.25 |
| 5, 100, 50, 20 | 0.25 |
| 0.5, 1, 0.5, 1 | 0.5 |
| 2, 5, 3, 10 | 0.5 |
| 10, 5, 3, 10 and 50, 5, 5, 20 | never |

- `k = 0` always builds.
- **Regression against the base:** at (0.5, 20, 10, 5), k = 0.5 and 0.95, the base extrudes and builds `far∪P` and `over∪P`. The head refuses both (margin 1.02e-8 to 2.01e-8). The base refuses `over∖P` and `P∩over` there. In the other refusing cases the base mostly does not extrude the profile at all.

**M2 MAJOR. The P1 row's "Tried" note is vacuous, and would mislead whoever takes the row.** `work/lever/two-doors-read-…-not-yet-on-its-face.md`. DEMONSTRATED (scratch patches, not pushed).
- The note says `.written(SpecEdge::Stored(..))` on the graft's reach leaves all 18 refusing at the same margins. It must: the reader is `unfinished`, and `EdgeReach::bounds` returns `below_only` before it looks at `across`. The runs were never read.
- With a finished reader in the graft, my 48 refusals fall to 32. The rest come from `euler.rs certify_rebased_run` (`RebasedCarrier`, `TangentParallel`). With both doors changed: 0 refusals, every size at rest.
- **That is not the fix.** With the graft alone changed, 15 of the first 26 rows to finish in `a_closed_conic_in_the_partners_face` go red, ordinary bosses among them. Two of the 15 are the pins that ought to change. On the clean head 28 of the 29 pass, and I stopped waiting for the last.
- **The "second door, not traced" looks to be `attach.rs:374`, `set_face_surfaces_certifying`.** With it changed as well, the boss-in-hole pose (s = 1e-6, φ = 0, at the tip) builds `A ∪ B`, where it still refused with the other two changed.

**M3 MAJOR. A stored class goes stale when a door changes a face's width without touching the edge.** This breaks "an edge is not stored under one class and read under another at rest". DEMONSTRATED (`a_far_wall_moved_out_…`, `f64` and `Interval`; `a_corners_strip_cut_down_refuses_at_rest`). Fixture: a strip `w` wide, 3 high, turned 500ε off a unit wall.
- `topo::replace_face_offset` moves the far wall of a 1e-3 strip out by 0.1 or 0.5. It **returns Ok** with the crease stored `OnPair`, tier 3 reads a corner, and the body is refused at rest. On the base the crease is an `Intersection` before and after, and the body is valid.
- `split` and `subtract` cut a strip of width 1 down to 1.9e-3, 1e-3 or 1e-4. Both refuse at rest: stored `Intersection`, read smooth. **The base builds all of these.** The meter refuses them identically, so the meter brings this loss in and this change leaves it.
- Neither the body nor a row names it.

**M4 MAJOR (tests). Most doors' new reading is held by no test.** DEMONSTRATED. I put each call site back to the plain reach, one at a time, and ran every fast topo, sweep and step-import row that reaches it, plus 15 rows, most of them slow ones this PR edits. All stayed green for:

| file | lines |
|---|---|
| `attach.rs` | 976, 1565 (`reask_chart_on`; the whole fast topo and sweep set) |
| `split.rs` | 288 |
| `step-import/adopt.rs` | 358 |
| `offset_axial.rs` | 907, 919 |
| `offset_together.rs` | 476, 488 |
| `replace_face.rs` | 3006, 3190, 3349, 3473 |
| `sweep/blend/surgery.rs` | 6766 |

- `replace_face.rs:3382` and `:4498` are reached by no fast row at all.
- Red as they should be: `attach.rs:1520` (one row of yours, two of mine) and `finish.rs:2691` (2).
- The body's mutants act inside the shared reading, so they do not show this. I did not run editor-core.

**m1 MINOR. A cap offset that the base does is refused.** `replace_face_offset` of the cap over the 1e-3 strip, by 0.5, 40 or −0.5: `CarrierLaneUnsupported`, "it is drawn from a sketch arc or sweep". The edge is a straight line, now `OnPair`. The base returns Ok and a valid body. DEMONSTRATED (`a_cap_moved_up_a_smooth_crease_is_refused`).

**m2 MINOR. The body's "Readers left" omits a door.** It names the graft and the rebased run, not `attach.rs:374`. The tracker row and the module's own test (`the_unfinished_doors_read_their_reaches_unfinished`) list all three. The closed item says "at every door that writes an edge". BY-INSPECTION.

**m3 MINOR. A tangent chord is described and certified at two reaches.** `chord_join.rs chord_spec` describes with `.beside()`; the `mef` or `mekr` that stores it certifies as `Minted`, at the plain reach. A chord smooth over the narrower run and past the band over the plain reach would refuse. BY-INSPECTION, no body built.

**n1 NOTE.** `EdgeReach::reads_across` falls back to the plain reach when any boundary edge of either face is uncertified. The code says so, the body does not. Dropping the check leaves the fast topo and sweep sets green.

**n2 NOTE.** `edge_wedge_reach_over` reads the old boundary from the new carrier in the offset doors, so a run can read `hypot(w, d)`. Neither together-offset door let me reach it: both refuse near-parallel corners first.

## Claims

1. **Broken**: M3 and m2 (probes, base and meter compared).
2. **Held** for straight strips at `f64` and `Interval`, and for unions that widen a strip in both orders. Serving no bound from above turns 7 rows red. **Not tested**: a dense oracle on curved edges.
3. **Held** by reading, for the doors that use it. Its effect is mostly untested (M4).
4. **Held as loud, not as "cannot"**: tier 3 catches a class that rest reads otherwise. A minted edge over a narrow strip: by inspection only.
5. **Held** for ordinary joins: swapping the two edges' vertex parameters turns 5 of your rows red, and reading the split's own edge at its end turns 1 red. Closed edges and edges with both ends at one vertex: **not tested**.
6. **Held** by reading. Sending spline walls through the new question changes none of 702 slit and wall rows.
7. **Held** by derivation. For parallel cylinders 1 and 1+d, `sinφ ≈ κ_rel·θ`, so acceptance is `θ ≤ ε·max(1, 1/(κ_rel·R))`. The tube is what the geometry gives. The row allows `K` times that, so it is 10 times looser than the zero threshold.
8. **Broken**: M1 and m1. Splits held: 6 planes, 2 sizes and 4 turns all build, with volumes adding up to 6e-14.
9. **Held** as far as tried: 480 splits of strips, tapered so that the middle station is not the widest, gave no panic. Another 52 strip poses did not build.
10. **Held for what this PR adds. Broken literally** by `section_run.rs`, `ROUNDING = 1/2^40`, which pads readings at `f64`. It is the meter's, and this diff only moves the code around it.
11. **Held** by reading the changed fixtures. Not recomputed one by one.
12. **Broken**: M4.
13. **Broken**: M1 (scope) and M2 (premise). The topo README's stale *Not yet* on check 4 is disclosed.
14. **Not tested** as runs. The body's account of its base, its 285 uncovered slow rows and the older reading comparison is candid. My unmutated fast run of geom-brep, topo, sweep and step-import passed, 12,727 of 12,727.

## Deviations from the spec
- Reported: the order gap, the three plain-reach readings, `describe_edges` kept over the meter's, the looser jet tube.
- Unreported: `block ∖ profile`, the ordinary sizes and the base regression in M1; M3; m1; `attach.rs:374`; n1.

## Scope and ergonomics
- Profiles with rounded coordinates now extrude where they did not, which is a real gain. The next Boolean then depends on operand order, and the refusal names the kernel's copy, so a user cannot tell that swapping operands helps.
- The class now depends on a face's far side, so any door that trims or widens a face owes a re-read of edges it never touches. No door has that step today. This is a design consequence, not a missed call site.

## Tests to keep
- **Keep as they are**: `a_smooth_strip_widened_by_a_union_is_stored_a_corner`, `a_split_about_a_join_off_tangent_adds_up`.
- **Keep as pins, to turn when fixed**: `the_operand_copied_second_…` (M1), `a_far_wall_moved_out_…` twice and `a_corners_strip_cut_down_…` (M3), `a_cap_moved_up_…` (m1).

## Rubric
- Idiom and structure: **4**. One reading behind `written`, and `run_across` folded into it. The unfinished reader silently ignores what the caller says.
- Test quality: **3**. The shared reading is well held, but 13 door call sites can be reverted unnoticed.
- Doc and comment honesty: **3**. The body is unusually candid; the "Tried" note and "every door" are not true.

## Style
Exercised: Q1 to Q8. The three that matter most are marked **★**.

1. **★ `crates/topo/src/wedge_reach.rs:673`, `written`** (sure). It accepts an unfinished reader and has no effect there, because `bounds` tests `unfinished` first. Nothing in its doc or type says so. The author's own experiment fell into this (M2).
2. **★ `crates/topo/src/wedge_reach.rs:597`, `Across`, beside `crates/topo/src/euler.rs:885`, `SpecEdge`** (likely). Two enums say what an edge is to its faces, and `written` maps one to the other by hand through an `[edge, edge]` array that two arms then take apart. A reader has to hold both vocabularies. Class: parallel types with a hand-written map.
3. **★ `work/honeone/the-wedge-reach-counts-…` and `work/lever/a-dihedral-along-a-line-edge-…`, closing notes** (sure). "At the doors as at rest" and "at every door that writes an edge" are contradicted by the three unfinished doors, and by the P1 row in the same diff. Class: a universal claim with known exceptions.
4. `crates/topo/src/euler.rs:885`, `SpecEdge::stored` (sure). It is `unreachable!` for `Minted`, so `reask_on` and its siblings take a type wider than they accept. The invariant lives in a sentence.
5. `crates/topo/src/boolean/ops.rs:3959`, `splitting/finish.rs:2691`, `test_support_fixtures.rs:1229` (sure). Each spells out `wedge_reach(body, edge_faces(..), ..).written(Stored(edge))`, which is exactly `edge_wedge_reach_over`. Class: a helper that three of its own cases do not call.
6. `crates/geom-brep/src/dihedral.rs:411`, `:430`, `:449` (sure). `classify_dihedral`, `_at` and `_across` differ in how the station is passed. The last has only test callers left; the body says so, and no row schedules its removal.
7. `crates/topo/src/wedge_reach.rs:849`, `Across::Through` (likely). `runs_at(station)` ignores its station for this variant, and `EndOf` replaces it with the middle. The signature promises a reading at the station given.
8. `crates/topo/src/wedge_reach.rs:705`, `at_an_end` (likely). On anything but `Edge` it silently does nothing, so a caller with a piece or a join gets the reading it did not ask for. Same class as 1.
9. `crates/topo/src/boolean/slit.rs`, `walls_inside` (likely). It passes `.across(e)` for the floor `f`, on whose boundary `e` does not lie. That works because a missing edge falls back to the carrier's run. `beside()` is the name for that case.
10. `crates/geom-brep/tests/review_m5_pr9_jet_probe.rs:100`, `:130` (sure). `eprintln!` output from a probe stays in a standing row, and the file is named after the review and not after what it holds. Class: probe leftovers.
11. `crates/topo/src/attach.rs`, doc of `reask_on` (sure). The edited paragraph breaks mid-clause ("which lever its wedge, `declared` / riding an under-determined answer: the one"), and reads as a patch over the old sentence.
12. `crates/sweep/tests/a_closed_conic_in_the_partners_face.rs`, the short-arc rows (likely). Two tests build the same poses through closures duplicated between them, after the shared helper was removed.
