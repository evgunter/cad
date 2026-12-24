# Review report, PR 10524

**Verdict: NOT-MERGEABLE-AS-IS.** By inspection, I found no body that a parent rightly refused and that now finishes, and nothing falsely certified. What blocks is finding 1: slow-set reds that the merge brings and neither the PR body nor `reds.tsv` lists. The PR body was updated while I worked. I read its latest text at the end, and the head was still e3995c3746.

## Findings

**1. MAJOR: six slow rows are red, undisclosed, and not in `reds.tsv`** (sure, run at default ε). I did not run either parent.

- *From ruling 2.* `crates/topo/src/tier3_tests.rs:2296`, `a_horn_whose_arcs_cross_again_beside_its_vertex_refuses`, expects `EmbeddingUncertified`. It now gets `LoopCrossesItself` on both caps. The refusal is right and the pin is stale. The dumbbell at f64 (`shell_cavity_embedded.rs:348`) is the same class: I reproduced it, and the body now discloses it. Re-pinning only the `Interval` twin was a half-fix.
- *Main's new rows, whose bodies the gate refuses:*
  - `a_closed_spline_wall_cut_across_its_seam`, both rows. The operand itself is refused `BoundaryMeetsItself`, face 4v1 against itself, u = 0 against u = 1, 0 m apart. That calls a closed wall's own seam a crossing. The cause is likely `reds.tsv`'s SEAM-TWO-CELLS.
  - `a_cut_loft_unites_again::a_cut_barrels_halves_hold_its_volume_and_their_union_refuses` and `::a_cut_half_against_a_brick_flush_with_its_cut`: `Uncertified`, `Departure` at an edge.
  - `a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again`: `Uncertified`, `Departure` at a vertex.

  So the table "Bodies main finishes and the gate refuses" is short.

I ran only part of the slow set (see the end), so more may be red.

**2. MINOR: a question stopped by the decision budget past the floor does not say so** (`clearance.rs:3688-3691`, `:3964`; sure, run). I swept `max_decisions` on the 300ε short corner:

| `max_decisions` | answer |
|---|---|
| 1,000 to about 10,300 | `Budget { Decisions }` |
| 10,640 to about 11,600 | `Uncertified { Departure }` |
| 11,976 | `Embedded` |

- In the middle range more work does answer, yet the refusal reads as a limit. DESIGN says a reached cap is named.
- Main chose this for the pair budget and pins it. The merge extends it to a second cap with no row.
- The comment at `:3671-3674` ("the walk's task admission names the work bound alone") is now false, because `overflow` goes through `keep_below`.

**3. MINOR: `crates/topo/README.md:839` is false.** It says the pairs are the question's cap "and the only bound on its work". The decision budget is a second. The merge corrected the same sentence on `FINE_SPLITS` and not here (sure, inspection).

**4. MINOR: a silent merge reads a tied edge on another edge's carrier** (`clearance.rs:7929-7938`).
- Main's trim closure looks a half-edge up in `halves`. The gate now keys that map by tie class, so `*ek` may be another edge.
- `past_line` then measures how far the overrun is using that edge's carrier over this row's own parameters.
- The gate's readers below guard this with `one_parameter` (`:8027`), and `own_edge` is in scope.
- That the wrong carrier is read is sure, by inspection. That it only costs a lost trim, and never a wrong one, is likely: on one curve, a piece near the vertex on either edge is equally short.
- I instrumented the closure. None of the 71 `record_ties` and `census::ties` rows reaches it with a tied edge.

**5. MINOR: "8.3 ε off a face" is wrong** (`props.rs:4797`, the PR body; sure, computed from the row's coordinates).
- The hair's apex stands 1.16 ε off the opposite face and another vertex 1.12 ε. Two opposite edges pass 0.95 ε apart.
- 8.326e-9 is `NearPart::length`, documented as an upper bound on the distance and "not the least itself".
- Refusing the hair is right, more clearly than the text says.

**6. MINOR: a stray `analysis/oneround/line-foot/battery/Cargo.lock`**, 281 lines, came in with `533304f3231`. Main has none there (sure).

**7. MINOR: main's void-pinch assertion is dropped** (`face_face_touch.rs:1447`).
- Main asserted exactly one `FaceFaceTangent` at three poses. The row now checks tier 3's `EdgeEdgeCross`.
- The doc comment explains it, but the tracker row it cites does not list the owed assertion.
- That recorded bridge is another body main finishes and the gate refuses. It is missing from the table (sure, inspection).

**8. NOTE: `leaves_rim` changed contract** (`injective.rs:11057`).
- Main's `bends_onto_face` returned false once the rate was decided. The gate's reads the rate by size.
- So a tied wall with a small decided-negative rate is now accepted where main refused. It is sound (depth ≤ ε, tie required) and `walk_from_vertex` agrees.
- The PR does not mention it, and no `closed_line_rows` row tells the two apart (mutant survives).

**9. NOTE: the new `EdgeFaceOverlap` hand-over has no guard in the topo rows I ran.** Not handing it on, or calling it always recorded, survives `edge_in_corner`, `loop_crossing` and `tier3_tests`. By reading, `step-import`'s `a_blade_over_a_floor` pins it.

## The rulings

1. **One list:** every kind arrives. `Coincidences::holds` runs before check 9's touches are added, so its meaning is unchanged.
2. **Order:** tier 3 and the question both still run, so nothing is lost. The pins are finding 1.
3. **Two corner readings:** their disagreement certifies nothing. `Settled` keeps no fact, and the question refuses without one. The filed issue is accurate.
4. **`leaving_inside`:** equivalent. Its row kills a swapped extent.
5. **`LineCorner`:** each arm keeps its parent's premises, and the sphere's admission is unchanged. Mutants on `Convex` and `Leaning` are both killed.
6. **Budgets:** a kept cell is keyed by rectangle, near cells and window, and depth is not an input. The name fails as in finding 2. `geometric_but_self_near_and` is right.
7. **Release build:** `closed_line_at` is the only source of `leaves_rim`'s rim and returns `None` off a cylinder, so the assertion guards nothing reachable.
8. **The tip's edge:** the refusal is right, and the row still guards both halves.
9. **The hair:** the refusal is right, and the bound is still asserted.

**Claim 10:** the unlisted hunks I read are mechanical (well over a dozen). `Replayable` is safe under the gate's frames that keep nothing, since `detached` opens a frame that keeps everything.

## Ratings

- **Idiom and structure: 4.** `LineCorner::on` and `RecordedPairs::states` are exhaustive matches.
- **Test quality: 3.** The new rows kill their mutants, but the re-pin sweep stopped at the fast set.
- **Honesty of docs and comments: 3.** Unusually full disclosure, but the body table, README:839 and "8.3 ε" are wrong.

## Style

- **Q1** (sure): `leaves_rim` (`injective.rs:11105`) spells out by hand what the gate's `LensVertex::parting` and `parts_toward` now do. `present_vertex_corner` was moved to them and this was not.
- **Q2/Q4** (sure, matters most): `halves` changed what its key means, and only a comment says so. A type for a class name would have made finding 4 a compile error. I would look for other new readers of class-keyed maps in `boundary_of`.
- **Q6** (likely): two refusal orders now decide which name a planar self-crossing gets, and rows pin the name one at a time.
- **Q3, Q5, Q7:** exercised, nothing further.

## Not checked

- Any ε but the default, except as the PR reports.
- `topo::all`'s slow rows, and `editor-core` and `step-import` runs.
- Most slow rows. I ran over 300 of topo's 499, a few hitting my 200 s limit. In sweep I finished about 18 of the 41 slow rows new from main, plus about 40 others.
- Main's and the gate's own builds of the red rows.
- `scope.rs` line by line against main's `k_stats.rs`.
- A body that reaches finding 4.

My scratch edits are reverted and the clone is clean.
