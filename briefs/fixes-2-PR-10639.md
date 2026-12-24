# PR 10639: the second review's findings, ruled

The report is `reviews/PR-10639-2.md` on this branch (`lever/briefs`). Read it in full. Its rows are on `lever/split-face-review-2` (`09fe464ceb`), and it would keep all three. You may push to `lever/split-face` again. Everything is TAKEN unless it says otherwise. I checked both MAJORs against the code, and the mechanism is as the report says.

## Must be fixed before merge

1. **A lean along the ruling reaches the reading across it** (MAJOR 1). `dihedral` is handed the plane's whole normal, so a lean that is only along the ruling is multiplied by the run across, up to the radius. Read the wedge across the edge off the plane's normal with its component along the ruling taken out, and do it once, where the cut is described, so that `parts_from_above` and `corner_from_below` cannot differ. Two things to settle and say:
   - Which edge the wedge is across. Where the plane leans along the ruling by less than the band over its length, the edge that the cut leaves *is* the ruling, to within the band. `along` is today the line in which the two planes meet, and a small lean across can turn that far from the ruling. The points known, their run and the angle have to be read about one line.
   - What a cone changes, where the surface is not a prism along the ruling.
2. **A point of another ruling answers for this one** (MAJOR 2). `leans_along` needs a length *of the ruling through `at`* that is known to lie in the face. Counting only known points on that ruling is sound, but may refuse long bores that land today and are right (your long bore's rows; the opposite side's point was carrying them). `face_reach::inside_on_ruling` already decides such a point for the apex. Use what decides the ruling's own length, and count what is lost.
3. **`KnifeEdgeUnread` says that no point is known where one is** (MINOR 3). `None` stands for "nothing known" and for "known, and not on this side". Tell the two apart, and give each a refusal whose words are true. Correct the body, and find again whether the mutant "a wedge with no known point passes" survives.

**The evidence for 1 to 3.** Both faults passed tier 3 and your grids, because no grid had a short wide bore, and because a landed half was asked no more than tier 3. So:
- the grid gets the missing half: bores and cones much wider than they are long, walls whose rulings differ in length, slanted cones (not tried by anyone), with leans along, across and both, from under ε to past the band, at the three ε;
- each half that newly lands against the base is asked at tier 3′, and used once more: cut again, and united with a block. Report counts of condemned halves and of halves that cannot be used, and expect none of either. Where the base's own halves fail, say so apart.
- The reviewer's 24 cuts on the 4 × 4 × 1e-3 plate are in it.
- Report landed → refused against `4a535d3f308` too, and what those bodies are.

## Smaller

4. **`SectionError::KnifeEdge` calls the case an error of the user's** (MINOR 4). Pre-existing, one sentence and its standing: do it here.
5. **Rows that pass without asserting** (MINOR 5): `vacuity::stood_down` at the five sites.
6. **`a_plane_tangent_to_a_rounded_end_tilted_off_its_flat_goes_by_the_flat`** asserts what its name says, or is renamed.
7. **The mutants that live and are not in the body.** "A face whose side is in band taken as on that side" (`OffSide::InBand`) gets a row. For the other three (the run from the vertex and not from the edge's line; points *on* the plane counted; `FaceAcrossItsEdge` only on the entry's own sector), a row, or the geometry of why no body can tell. Number 1 may settle the first. Claim 4's filter (only the wedge's side) has now a body that reaches it: the cove of MINOR 3.
8. **`[topo.split-face]` and the module doc agree with the code.** "Where the plane does not lean across the face, it is a tangency" is not what a long bore leant along it does, and the code is right: no ruling is left in the plane there. Reword the sentence so that it says which edge is read and when there is one; the decision stays as approved, and the PR body says that the sentence was corrected and why. The same for "one number all along the ruling" and "shows the part to run at least as far as itself" (NOTE 6).
9. **File, do not leave in the body**: `VERTEX_SECTION_SINE` licensing a division, and the mixed case's `Below` as a convention (check first whether anything reads it as a decision).
10. NOTE 8, the stale title in `work/tang`.
11. The names of the three run readers (Style 4): the name says whether a point must lie on the line.

NOTE 7 needs nothing: it refuses, and the answer is safe. `EdgeEndsAcross` stays at P3, but add to its row the count that the report gives, 1,710 of 25,274 cuts.

## Order

Finish the merge that is under way on `lever/split-face-main` if its fast sets are nearly through, and push it there. Then fix on `lever/split-face`, merge `lever/main-merge` in as you did, and run the fast sets at 1e-9 once, on the merged head, with the split's rows at the other two ε. Reply to me with the evidence above, at most 80 lines. The second reviewer's session is kept open and reads the fix of 1 to 3. The experiment's row is mine to write.
