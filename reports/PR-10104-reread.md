RE-READ of PR 10104's fix pass, frozen head ea9289ea5b8 against main 9041e5ac76b.

VERDICT: NOT MERGEABLE YET. One MAJOR: the fix still refuses a valid union that main builds. The other parts of the fix hold. The rule for two places, the cylinder wall and the newly built drums all stood up to what I ran.

Rows pushed: 40f616e57359 on scalar/review-folded-run (on top of ea9289ea5, no trailer): one public row, red on the head, and two unit rows, green on it.

## New findings

**1. MAJOR, DEMONSTRATED, sure. Two collinear edges closed by one chord (first finding 1c): main builds two of these scenes and the head refuses them.**
- Where: `folds_back` answers no, then `ring_winding_order`'s Zero refuses `JoinDesync` "a ring run's area reads as nothing, and no record says that it goes back along its chord" (crates/topo/src/boolean/join.rs, both functions).
- Smallest scene (my seed 5564, no slit needed): a plain slab with its top at z = 1, and three wedges with an edge on y = 2, z = 1. One lies under the top and one on it, both over x in [0, 1]. The third is on it over x in [0.5, 1.5] and shares the second's slanted face. `lumps ∪ slab` refuses on the head. On main it builds, tiers 3 and 3′, V = 36.425, which is the closed form. `slab ∪ lumps` and the other four ops build on both.
- Seed 5333 is the same with a slit slab: main 36.1775, true; head refuses.
- Reproduce: row `a_run_out_along_two_edges_and_back_along_one_chord_builds` (both orders, every pose). Green on main and red on the head at 1e-9, 1e-6 and 1e-12. Or FROM=5333 TO=5334 and FROM=5564 TO=5565 of `slit_slabs_against_touching_lumps`.
- How often: 2 ops of the 1,694 lines I compared in that family at the default ε. The author's seeds hold only 5086, which main refuses for another reason (`LineWedges`), so the shape looked refused on both trees.
- What fixes it: sending a Zero run to the record (mutant `zerofolds`) makes the row green and builds seed 5333 with main's answer. That is main's behaviour. It turns red the two planted rows that pin the refusal (`a_run_of_no_area_that_no_record_explains_refuses`, and the "no record of the place" half of `a_run_past_one_place_on_two_point_keys_…`). So the choice is between:
  (a) a Zero run whose end faces a tied germ takes the tie's order, and a Zero run with no tie still refuses; or
  (b) the vertex on the undivided edge is recorded, as the tracker row proposes, and lands before or with this PR.
  I would take (a) here and leave (b) to its row. I ran only the wider mutant (every Zero goes to the record), not (a) itself.

**2. MINOR, DEMONSTRATED, sure. Three texts say the opposite of finding 1, or hide it.**
- PR body: "No op that main builds is refused or changed", and under Choices, "Both trees refuse it".
- work/cleavetail/a-chord-past-a-vertex-of-its-own-line-is-not-divided-there.md: "as both orders did before PR 10104". True of seed 5086 only. The row should name 5333 and 5564, and its P2 was set for a refusal that main shares.
- `folds_back`'s doc ("Neither is a run of two collinear edges closed by one chord") is accurate, but it presents a regression as a limit.

**3. MINOR, DEMONSTRATED, sure. Two readings in the new rule had no row.** Both mutants are green on all 13 rows of `folded_run_rows`, on the three slit-and-tie rows, and on the five keel tests that hold folded runs (146 of them).
- `both straight` weakened to `either straight` in `Leg::undoes`: an edge and an arc between the same two places cancel, so a run that bounds a circle's segment would silently take the tie's order. Row: `a_run_out_along_an_arc_and_back_along_an_edge_winds_by_its_area`.
- `Places::at` following one record and no further. Row: `a_run_past_one_place_held_by_two_records_folds_back`.
Each pushed row is red under its mutant and green on the head, at three ε. Please take them.

**4. NOTE, DEMONSTRATED. The order inside `slit_tip_on` is unpinned.** Dropping the "own point" step, asking `side` before the other operand, dropping `side`'s own place, or matching a tied ring by point key alone each leave the 13 unit rows, the three slit-and-tie rows and the same five keel tests green. Asking `side` alone is red in three of the five keel tests, and green elsewhere. No wrong answer found. Either say that the order does not matter, or drop a step.

**5. NOTE, DEMONSTRATED. "Passes no tie and no slit" is reached through the public doors.** Flush family, seed 6436, all six ops. Main refuses the same six in its old words, so nothing is lost, but it is a valid input and worth a tracker row.

**6. NOTE, BY-INSPECTION.** One overlong line in loop_winding.rs's module doc ("([`winding_refined`]). One home is what keeps them …").

## My first findings

- 1a (slit edges): closed. 1b (one place on two keys): closed. The three slit-and-tie rows are green at three ε. **1c: open, see finding 1.**
- 2 (unpinned mutants): closed, apart from finding 3 above.
- 3 (false texts): closed in the code. 4 (dead arms): closed; `FoldedWall`, `SliverLane`, `DEGENERATE_RING_WINDING` and the text comparison are gone. 5 (wall argument): closed.

## The claims

1. **Closed by the rule, for what is recorded.** I found no recorded coincidence that the reader misses, by reading and by fuzz. The unrecorded one is finding 1: a vertex on an undivided edge of its own operand.
2. **Holds in everything I could reach.** No run read as folded enclosed anything.
   - Two lumps in one body, 0.9 to 30 ε apart, are accepted at rest, so your thin region is a legal input. Against a plain slab and two slit slabs: runs fold only at 0.9 ε, where the area reads Zero. From 1.5 ε to 11 ε each op builds with the right volume or refuses loudly; nothing folds.
   - Touching lumps 0 to 3 ε off a slit, one or two slits, ends jittered: 1,335 lines, 34 folded runs, all Zero by area, and no pair of ops with inconsistent volumes. Most of this family refuses `Escalated`, so its reach is thin.
   - Lumps off the slit, each by its own offset: 2,669 lines identical to main.
   - By inspection: a chain of records has no length limit of its own, so the width it could hide grows with the chain. I found no input that builds a long one.
3. **Holds.** Mutants "whichever way it runs" and "closed edges" are red on their rows. By reading, three edges leave one.
4. **Holds.** I swept about 1,540 planes at each of the three ε, each plane holding both ends to ε, in both orders. About 1,200 chords an ε passed more than 10 ε from the ruling, and every one was refused. Of the 343 to 519 that certified, the farthest was 1.0 ε off. The author's row is green at three ε.
5. **Holds.** A drum family of my own: 100 scenes, other azimuths, phases and heights, with an exact polygon-and-disc area as the closed form.
   - All 529 ops that build with a body have the right volume to 1e-6. 51 of them are refused by main with `Join`. None is lost.
   - Faces counted by hand from the cross-section for six newly building scenes, all six ops each: all agree (9 to 12 faces).
   - Tier 3′ is false on 26 of the 51, as the body describes.
6. **Fails, by finding 1.** Fresh seeds at the default ε: 4,108 lines of the author's four families (an op each, but for a few operand steps). 2 built ops are refused, 42 drum ops newly build, 6 refusals change words, the rest are identical. At 1e-6 and 1e-12, 239 lines each: seed 5333 is refused at both, and nothing else is lost.
7. **The words are true of the run, but the row is not complete** (finding 2).
8. Mutants on the 13 unit rows: red for pierce, direction, closed edges, curved pairs, straight pairs, any edge left, any count left, wall never, wall any, tied place, Zero ordered. `no_vv` is green on the unit rows and on those five keel tests, and red on `…from_inside_a_slit_past_its_end_…`, so that public row alone holds it. I think that is enough: it is a real scene, checked by volume, at three ε.
9. **Done.** `cycle_run` is the one walk, and the names and citations are swept. The two merge resolutions are right.
10. **Not judged.** The body still holds no results for the slow set or for the runs on ea9289ea5, so that evidence is outstanding. My sample: 30 keel tests, 27 green and none red from this PR. `asymmetric_keels_subtract_as_a_valid_slit` is red on main as well, on its cell-pair budget. The two `…crossing_its_floor` tests hit my 200 s cap with no verdict. I did not separate the runs ordered by a slit alone, so I cannot say whether they need more rows.

Not run: the `sweep` suite, `topo`'s full fast set, and cones, spheres or splines. Clippy and fmt are clean on the rows branch.

## Before a merge

- Must: finding 1 with its row green, finding 2's texts, and the outstanding runs of claim 10 on the final head.
- Should: finding 3's two rows.
- Can follow: findings 4 to 6.
