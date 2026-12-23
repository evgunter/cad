# Re-read: PR 10104's fix pass, at `ea9289ea5b8a21b22726ae6a83d838a7bb202036`

You reviewed this unit at `002fc531f97`. Its lane has since worked `briefs/fix-a-run-that-folds-back-is-known-by-its-edges.md` (on this branch), made from your findings. `briefs/reviewer-common.md` still holds, blinding included.

**What to read.** The lane's own commits: `c134ef18cf5`, `5dd8b7a3062`, `cc4712c464f`, `62f223cff46`, `81081c6a298`, `6fb6a4626bb` (the last two are small: one constructor in a row, one row that reads its ends through the door). The merges between them, of main and of your two rows, are not to be reviewed again. The PR body is updated. It is one read of the fixes, not a second review of the unit.

## The rule now

A place is a vertex up to what the operation has recorded as one place: one point key, a null edge, the other operand's vertex contacts, a pierce whose ring the vertex serves. Two straight edges between the same two places, run opposite ways, bound nothing, whoever minted them. The run folds back where one straight edge is left, between the closing chord's two places. Nothing is measured.

## Claims to falsify

1. **Your finding 1 is closed by the rule and not by the scenes.** 1a and 1b, in every op, both orders, both poses. Look for a coincidence that the operation *has* recorded and the reader of places does not read, and for one that no record holds.
2. **Two places never merge wrongly.** The records are read as one relation, so a chain (key, null edge, contact, pierce) can tie two vertices that no single record ties. Is there a run where that calls two different points one place, and so calls a run that encloses something folded? A thin region of a few ε, whose two long sides each end in contact with the same vertex of the other operand, is the pose I would try first: the loop-turn question of PR 10034 is about such regions, and here the answer would be silent.
3. **Edges run the same way between the same two places** are not left out, and three between them leave one.
4. **On a cylinder wall** the closing chord is not in hand when the run is ordered. The docs of `folds_back` now argue that a run read as folded there builds along its ruling or is refused at its chord: the certificate pins the arc's two ends to the vertices, and along the arc the azimuth goes one way. Check the argument, the exception that it names (the arc round the rest of the wall, for a ruling shorter than `ε·H/r`), and the row `a_walls_chord_off_its_ruling_refuses_at_the_chord` at the three ε. Can a chord off the ruling certify?
5. **What newly builds is right.** The author's drum family, two lumps that touch along a drum's ruling: 96 of 1,200 ops that main refuses with `Join` now build, and tier 3′ is false on 50 of them. By the author's run all 50 fail in the same three census findings (`CensusUndecidable`, `MayOverlap`), which main's own drum results give as well; for 42 of the 50 main builds no op of the scene, so there is nothing of the same scene to compare. So for those 42 the volumes are what speaks. Take several and check the volumes and the faces against a closed form of your own, not by the sums `V∪ + V∩` alone: a pair of ops can be wrong together and still add up.
6. **Nothing that main builds is refused.** Your fuzz, widened as the fix brief asks: sample the author's count, with seeds of your own.
7. **1c**, two collinear edges out and one chord back, answers with words that are true, and its tracker row says what the author found.
8. **The mutants.** The author reports sixteen of sixteen red. Run those that guard claims 2 to 4 and one or two of your own. `no_vv`, the vertex contacts left out, is held by your public row alone: is that enough?
9. **The rest of the list is done**, or the body says why not: the texts of finding 3, the arms of finding 4, the one walk from `h1` to `h2`, the names.
10. **What the author's runs say.** The count over the fast sets of `topo` and `sweep` at the three ε is in the body: no run that folds back has an area that decides, and no run whose area reads Zero is left without a record. The slow set at the default ε, which holds the runs ordered by a slit alone, is still running, and so is the list for the merge on this head. Sample what is there. Say whether a run ordered by a slit alone needs more than the rows that hold it.

The merge of main at the head (`9041e5ac76b`) had two conflicts, both in prose (`loop_winding.rs`' module doc and the predicate audit). Read those two resolutions, and nothing else of the merge.

## Your report

At most 120 lines: a verdict on the fixes, whether each of your first findings is closed, the new findings (severity, DEMONSTRATED or BY-INSPECTION), and the claims. Say which of them must land before a merge. Push rows worth keeping to `scalar/review-folded-run`.
